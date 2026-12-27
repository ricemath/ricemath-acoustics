with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Acoustics.Weighting_Curves
  with SPARK_Mode => Off
is
   use Math;
   use type Band_Math.Fraction_Type;
   package Math64 is new Ricemath_Acoustics.Numeric (Long_Float);
   package LF renames Ada.Numerics.Long_Elementary_Functions;

   function L_Term (X : Long_Float) return Long_Float;
   function Round (X : Long_Float) return Result;
   function Check_Frequency (Frequency : Real) return Error;
   function Section_Of (P, Q, Z : Real) return Section;
   function Bad_Rows (Sos : Sections) return Error;
   function Band_Value
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      I           : Natural;
      Level       : Real;
      Raw         : out Real) return Error;
   function Spectrum_Error
     (Fraction : Band_Math.Fraction_Type; Band_Levels : Vector) return Error;

   --  The f64 values nearest to the exact poles, as in src/weighting.rs.
   C64_F1 : constant Long_Float := 20.598_997_057_568_145;
   C64_F2 : constant Long_Float := 107.652_648_643_046_28;
   C64_F3 : constant Long_Float := 737.862_230_736_289_9;
   C64_F4 : constant Long_Float := 12_194.217_147_998_01;

   --  L(x) = 10 log10(1 + x^2) without overflow; keep the branch and the order.
   function L_Term (X : Long_Float) return Long_Float is
      K : constant Long_Float := 10.0 / Math64.C64_Ln10;
   begin
      if not Math64.Finite (X) then
         return Long_Float'Last;
      elsif X <= 1.0 then
         return K * Math64.Log1p (X * X);
      else
         declare
            Y : constant Long_Float := 1.0 / X;
         begin
            return 20.0 * LF.Log (X, 10.0) + K * Math64.Log1p (Y * Y);
         end;
      end if;
   end L_Term;

   --  Round once to Real; No_Value when the value is not finite in Real.
   function Round (X : Long_Float) return Result is
   begin
      if not Math64.Finite (X) or else abs X > Long_Float (Real'Last) then
         return Math.Missing;
      end if;
      return Math.Make (Real (X));
   end Round;

   function Check_Frequency (Frequency : Real) return Error is
      E : Error;
   begin
      Check ("frequency", Frequency, E);
      return E;
   end Check_Frequency;

   function A_Weighting (Frequency : Real) return Result is
      E : constant Error := Check_Frequency (Frequency);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         F  : constant Long_Float := Long_Float (Frequency);
         L1 : constant Long_Float := L_Term (C64_F1 / F);
         L2 : constant Long_Float := L_Term (C64_F2 / F);
         L3 : constant Long_Float := L_Term (C64_F3 / F);
         L4 : constant Long_Float := L_Term (F / C64_F4);
      begin
         return Round ((((2.0 - 2.0 * L1) - L2) - L3) - 2.0 * L4);
      end;
   end A_Weighting;

   function C_Weighting (Frequency : Real) return Result is
      E : constant Error := Check_Frequency (Frequency);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         F  : constant Long_Float := Long_Float (Frequency);
         L1 : constant Long_Float := L_Term (C64_F1 / F);
         L4 : constant Long_Float := L_Term (F / C64_F4);
      begin
         return Round ((0.062 - 2.0 * L1) - 2.0 * L4);
      end;
   end C_Weighting;

   function Frequency_Weighting
     (Kind : Weighting; Frequency : Real) return Result is
   begin
      case Kind is
         when A =>
            return A_Weighting (Frequency);

         when C =>
            return C_Weighting (Frequency);

         when Z =>
            declare
               E : constant Error := Check_Frequency (Frequency);
            begin
               return (if E.Kind /= Ok then Failure (E) else Make (0.0));
            end;
      end case;
   end Frequency_Weighting;

   function Section_Of (P, Q, Z : Real) return Section
   is ([1.0, Z, 1.0, 1.0, -(P + Q), P * Q]);

   function Bad_Rows (Sos : Sections) return Error is
   begin
      for R of Sos loop
         for V of R loop
            if not Finite (V) then
               return Invalid ("sos", "must be finite");
            end if;
         end loop;
         if abs (R (4) - 1.0) > 0.0 then
            return Invalid ("sos", "a0 must be 1");
         end if;
      end loop;
      return (Kind => Ok);
   end Bad_Rows;

   function Sos_Response_Db
     (Sos : Sections; Frequency, Sample_Rate : Real) return Result
   is
      E : Error := Bad_Rows (Sos);
   begin
      Check ("frequency", Frequency, E);
      Check ("sample_rate", Sample_Rate, E);
      if E.Kind = Ok and then Frequency >= Sample_Rate * 0.5 then
         E := Invalid ("frequency", "must be below Nyquist");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         W  : constant Real := 2.0 * Pi * (Frequency / Sample_Rate);
         C  : constant Real := Fn.Cos (W);
         S  : constant Real := Fn.Sin (W);
         Db : Real := 0.0;

         function Norm (B0, B1, B2 : Real) return Real;
         function Norm (B0, B1, B2 : Real) return Real is
            Re : constant Real := (B0 + B2) * C + B1;
            Im : constant Real := (B0 - B2) * S;
         begin
            return Re * Re + Im * Im;
         end Norm;
      begin
         for R of Sos loop
            declare
               N1 : constant Real := Norm (R (1), R (2), R (3));
               N2 : constant Real := Norm (R (4), R (5), R (6));
            begin
               --  Rust gives a nonfinite sum for a zero or nonfinite norm.
               if not Finite (N1)
                 or else not Finite (N2)
                 or else N1 <= 0.0
                 or else N2 <= 0.0
               then
                  return Missing;
               end if;
               Db := Db + 10.0 * (Fn.Log (N1, 10.0) - Fn.Log (N2, 10.0));
            end;
         end loop;
         return Make (Db);
      end;
   end Sos_Response_Db;

   procedure Weighting_Filter
     (Kind        : Weighting;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error)
   is
      N : constant Natural :=
        (case Kind is
           when A => 3,
           when C => 2,
           when Z => 0);
      E : Error;

      type Quad is array (1 .. 3) of Long_Float;
      type Row64 is array (1 .. 6) of Long_Float;
      type Rows64 is array (1 .. 3) of Row64;

      Fs : constant Long_Float := Long_Float (Sample_Rate);
      Pi : constant Long_Float := Math64.C64_Pi;

      function Sq (V : Long_Float) return Long_Float
      is (V * V);

      function Pole (F : Long_Float) return Long_Float
      is (LF.Exp (-2.0 * Pi * F / Fs));

      --  Squared size of d0 + d1 z + d2 z^2 at s = sin^2 (pi f / fs).
      function Power (D : Quad; S : Long_Float) return Long_Float;
      function Power (D : Quad; S : Long_Float) return Long_Float is
         P : constant Long_Float := D (1) + D (2) + D (3);
         M : constant Long_Float := D (1) - D (2) + D (3);
      begin
         return
           P
           * P
           * (1.0 - S)
           + M * M * S
           - 16.0 * D (1) * D (3) * S * (1.0 - S);
      end Power;

      function Sin_Power (F : Long_Float) return Long_Float
      is (Sq (LF.Sin (Pi * F / Fs)));

      Low  : constant Quad := [1.0, -2.0, 1.0];
      Is_A : constant Boolean := Kind = A;

      --  Design of the three rows (rows 2 and 3 as for C when Kind = C).
      function Design return Rows64;
      function Design return Rows64 is
         P1 : constant Long_Float := Pole (C64_F1);
         P2 : constant Long_Float := Pole (C64_F2);
         P3 : constant Long_Float := Pole (C64_F3);
         P4 : constant Long_Float := Pole (C64_F4);
         D1 : constant Quad := [1.0, -2.0 * P1, P1 * P1];
         D2 : constant Quad := [1.0, -(P2 + P3), P2 * P3];
         D4 : constant Quad := [1.0, -2.0 * P4, P4 * P4];

         function H (F, C : Long_Float) return Long_Float
         is (F * F / (F * F + C * C));

         function Y (F : Long_Float) return Long_Float;
         function Y (F : Long_Float) return Long_Float is
            S : constant Long_Float := Sin_Power (F);
            C : Long_Float := Sq (H (F, C64_F1)) / Sq (1.0 + Sq (F / C64_F4));
            L : Long_Float := Power (Low, S) / Power (D1, S);
         begin
            if Is_A then
               C := C * H (F, C64_F2) * H (F, C64_F3);
               L := L * (Power (Low, S) / Power (D2, S));
            end if;
            return C / L * Power (D4, S);
         end Y;

         Lim : Long_Float :=
           Sq (Fs * Fs * Sq (1.0 - P1) / (4.0 * Sq (Pi) * C64_F1 * C64_F1));
         M   : constant Long_Float := Long_Float'Min (Fs, 48_000.0);
         Fa  : constant Long_Float := 0.32 * M;
         Fb  : constant Long_Float := 0.45 * M;
         Sa  : constant Long_Float := Sin_Power (Fa);
         Sb  : constant Long_Float := Sin_Power (Fb);
         Y0  : Long_Float;
         Ra  : Long_Float;
         Rb  : Long_Float;
         B2c : Long_Float;
         B1c : Long_Float;
         W   : Long_Float;
         B0  : Long_Float;
         B1  : Long_Float;
         B2  : Long_Float;
         Res : Rows64;
      begin
         if Is_A then
            Lim :=
              Lim
              * Sq
                  (Fs
                   * Fs
                   * (1.0 - P2)
                   * (1.0 - P3)
                   / (4.0 * Sq (Pi) * C64_F2 * C64_F3));
         end if;
         Y0 := Lim * Sq (Sq (1.0 - P4));
         Ra := (Y (Fa) - Y0 * (1.0 - Sa)) / Sa;
         Rb := (Y (Fb) - Y0 * (1.0 - Sb)) / Sb;
         B2c := (Ra - Rb) / (4.0 * (Sb - Sa));
         B1c := Long_Float'Max (0.0, Ra - 4.0 * B2c * (1.0 - Sa));
         W := (LF.Sqrt (Y0) + LF.Sqrt (B1c)) / 2.0;
         B0 := (W + LF.Sqrt (Long_Float'Max (0.0, W * W + B2c))) / 2.0;
         B1 := (LF.Sqrt (Y0) - LF.Sqrt (B1c)) / 2.0;
         B2 := -B2c / (4.0 * B0);
         Res (1) := [Low (1), Low (2), Low (3), D1 (1), D1 (2), D1 (3)];
         if Is_A then
            Res (2) := [Low (1), Low (2), Low (3), D2 (1), D2 (2), D2 (3)];
            Res (3) := [B0, B1, B2, D4 (1), D4 (2), D4 (3)];
         else
            Res (2) := [B0, B1, B2, D4 (1), D4 (2), D4 (3)];
            Res (3) := Res (2);
         end if;
         return Res;
      end Design;
   begin
      Count := 0;
      Check ("sample_rate", Sample_Rate, E);
      if E.Kind = Ok and then Kind /= Z then
         if Sample_Rate <= 2000.0 then
            E := Invalid ("sample_rate", "must exceed 2000 Hz");
         elsif Sos'Length < N then
            E := Invalid ("sos", "too short");
         end if;
      end if;
      Err := E;
      if E.Kind /= Ok or else Kind = Z then
         return;
      end if;
      declare
         Rows      : Rows64 := Design;
         Reference : constant Real := 1000.0;
         Fw        : constant Result := Frequency_Weighting (Kind, Reference);
         W         : constant Long_Float := 2.0 * Pi * (1000.0 / Fs);
         Cw        : constant Long_Float := LF.Cos (W);
         Sw        : constant Long_Float := LF.Sin (W);
         Pw        : Long_Float := 1.0;
         G         : Result;

         function Norm (B0, B1, B2 : Long_Float) return Long_Float;
         function Norm (B0, B1, B2 : Long_Float) return Long_Float is
            Re : constant Long_Float := (B0 + B2) * Cw + B1;
            Im : constant Long_Float := (B0 - B2) * Sw;
         begin
            return Re * Re + Im * Im;
         end Norm;
      begin
         if Fw.Kind /= Ok then
            Err := Fw.Err;
            return;
         end if;
         for J in 1 .. N loop
            Pw :=
              Pw
              * (Norm (Rows (J) (1), Rows (J) (2), Rows (J) (3))
                 / Norm (Rows (J) (4), Rows (J) (5), Rows (J) (6)));
         end loop;
         G :=
           Round (LF."**" (10.0, Long_Float (Fw.Value) / 20.0) / LF.Sqrt (Pw));
         if G.Kind /= Ok then
            Err := G.Err;
            return;
         end if;
         for J in 1 .. 3 loop
            Rows (1) (J) := Rows (1) (J) * Long_Float (G.Value);
         end loop;
         for J in 1 .. N loop
            for K in 1 .. 6 loop
               declare
                  V : constant Result := Round (Rows (J) (K));
               begin
                  if V.Kind /= Ok then
                     Err := V.Err;
                     return;
                  end if;
                  Sos (Sos'First + J - 1) (K) := V.Value;
               end;
            end loop;
         end loop;
         Count := N;
      end;
   end Weighting_Filter;

   procedure Sos_Filter
     (Sos      : Sections;
      State    : in out States;
      Input    : Vector;
      Out_Data : in out Vector;
      Err      : out Error) is
   begin
      Err := Bad_Rows (Sos);
      if Err.Kind /= Ok then
         return;
      end if;
      if State'Length < Sos'Length then
         Err := Invalid ("state", "too short or nonfinite");
         return;
      end if;
      for J in 1 .. Sos'Length loop
         for V of State (State'First + J - 1) loop
            if not Finite (V) then
               Err := Invalid ("state", "too short or nonfinite");
               return;
            end if;
         end loop;
      end loop;
      for V of Input loop
         if not Finite (V) then
            Err := Invalid ("input", "must be finite");
            return;
         end if;
      end loop;
      if Out_Data'Length < Input'Length then
         Err := Invalid ("out", "too short");
         return;
      end if;
      for I in 0 .. Input'Length - 1 loop
         declare
            X : Real := Input (Input'First + I);
         begin
            for J in 0 .. Sos'Length - 1 loop
               declare
                  R  : Section renames Sos (Sos'First + J);
                  St : State_Pair renames State (State'First + J);
                  Y  : constant Real := R (1) * X + St (1);
                  S0 : constant Real := R (2) * X - R (5) * Y + St (2);
                  S1 : constant Real := R (3) * X - R (6) * Y;
               begin
                  if not (Finite (Y) and then Finite (S0) and then Finite (S1))
                  then
                     Err :=
                       No_Value_Error
                         ("the result is not a finite value of the type");
                     return;
                  end if;
                  St := [S0, S1];
                  X := Y;
               end;
            end loop;
            Out_Data (Out_Data'First + I) := X;
         end;
      end loop;
   end Sos_Filter;

   --  Weighted level of band Index: level + weighting at the exact centre.
   function Band_Value
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      I           : Natural;
      Level       : Real;
      Raw         : out Real) return Error
   is
      Index : constant Long_Long_Integer :=
        Long_Long_Integer (First_Index) + Long_Long_Integer (I);
   begin
      Raw := 0.0;
      if Index > Long_Long_Integer (Band_Math.Index_Type'Last) then
         return No_Value_Error ("band index overflow");
      end if;
      declare
         Centre : constant Band_Math.Result :=
           Band_Math.Exact_Centre_Frequency
             (Fraction, Band_Math.Index_Type (Index));
      begin
         if Centre.Kind /= Ok then
            return Centre.Err;
         end if;
         declare
            W : constant Result := Frequency_Weighting (Kind, Centre.Value);
         begin
            if W.Kind /= Ok then
               return W.Err;
            end if;
            Raw := Level + W.Value;
            return (Kind => Ok);
         end;
      end;
   end Band_Value;

   function Spectrum_Error
     (Fraction : Band_Math.Fraction_Type; Band_Levels : Vector) return Error is
   begin
      if Fraction = 0 then
         return Invalid ("fraction", "must be at least 1");
      end if;
      return Slice_Error ("band_levels", Band_Levels);
   end Spectrum_Error;

   procedure Weighted_Band_Levels
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Band_Levels : Vector;
      Out_Data    : in out Vector;
      Err         : out Error) is
   begin
      Err := Spectrum_Error (Fraction, Band_Levels);
      if Err.Kind = Ok and then Out_Data'Length < Band_Levels'Length then
         Err := Invalid ("out", "must be at least as long as band_levels");
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Band_Levels'Length - 1 loop
         declare
            Raw : Real;
         begin
            Err :=
              Band_Value
                (Kind,
                 Fraction,
                 First_Index,
                 I,
                 Band_Levels (Band_Levels'First + I),
                 Raw);
            if Err.Kind = Ok and then not Finite (Raw) then
               Err :=
                 No_Value_Error
                   ("the result is not a finite value of the type");
            end if;
            if Err.Kind /= Ok then
               return;
            end if;
            Out_Data (Out_Data'First + I) := Raw;
         end;
      end loop;
   end Weighted_Band_Levels;

   function Weighted_Total_Level
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Band_Levels : Vector) return Result
   is
      E       : constant Error := Spectrum_Error (Fraction, Band_Levels);
      Maximum : Real := Real'First;
      Sum     : Real := 0.0;
      Raw     : Real;
      Bad     : Boolean := False;
      Err     : Error;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for I in 0 .. Band_Levels'Length - 1 loop
         Err :=
           Band_Value
             (Kind,
              Fraction,
              First_Index,
              I,
              Band_Levels (Band_Levels'First + I),
              Raw);
         if Err.Kind /= Ok then
            return Failure (Err);
         end if;
         --  A weighted level that is not finite makes the Rust sum not finite.
         Bad := Bad or else not Finite (Raw);
         if Finite (Raw) and then Raw > Maximum then
            Maximum := Raw;
         end if;
      end loop;
      if Bad then
         return Missing;
      end if;
      for I in 0 .. Band_Levels'Length - 1 loop
         Err :=
           Band_Value
             (Kind,
              Fraction,
              First_Index,
              I,
              Band_Levels (Band_Levels'First + I),
              Raw);
         Sum := Sum + Fn."**" (10.0, (Raw - Maximum) / 10.0);
      end loop;
      return Make (Maximum + 10.0 * Fn.Log (Sum, 10.0));
   end Weighted_Total_Level;

   type Cx is record
      Re, Im : Real;
   end record;
   function Cmul (A, B : Cx) return Cx
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));
   function Cdiv (A, B : Cx) return Cx;
   function Cdiv (A, B : Cx) return Cx is
      D : constant Real := B.Re * B.Re + B.Im * B.Im;
   begin
      return
        ((A.Re * B.Re + A.Im * B.Im) / D, (A.Im * B.Re - A.Re * B.Im) / D);
   end Cdiv;
   function Csqrt (A : Cx) return Cx;
   function Csqrt (A : Cx) return Cx is
      M : constant Real := Fn.Sqrt (A.Re * A.Re + A.Im * A.Im);
   begin
      if M <= 0.0 then
         return (0.0, 0.0);
      elsif A.Re >= 0.0 then
         declare
            R : constant Real := Fn.Sqrt ((M + A.Re) * 0.5);
         begin
            return (R, A.Im / (2.0 * R));
         end;
      else
         declare
            I : constant Real := Fn.Sqrt ((M - A.Re) * 0.5);
         begin
            return (A.Im / (2.0 * I), I);
         end;
      end if;
   end Csqrt;

   procedure Band_Filter
     (Fraction    : Band_Math.Fraction_Type;
      Index       : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error)
   is
      Band                                           : Band_Math.Result;
      N                                              : Natural;
      Two_Fs, W1, W2, W0, Half_Bw, Nf, T, C, S, Gain : Real;
      function Warp (F : Real) return Real;
      function Warp (F : Real) return Real is
         X : constant Real := Pi * (F / Sample_Rate);
      begin
         return Two_Fs * Fn.Sin (X) / Fn.Cos (X);
      end Warp;
   begin
      Count := 0;
      Err := (Kind => Ok);
      if Fraction = 0 then
         Err := Invalid ("fraction", "must be at least 1");
         return;
      end if;
      if Order < 1 or else Order > 4 then
         Err := Invalid ("order", "must be 1 to 4");
         return;
      end if;
      if not (Finite (Sample_Rate) and then Sample_Rate > 0.0) then
         Err := Invalid ("sample_rate", "must be finite and greater than 0");
         return;
      end if;
      Band := Band_Math.Band_Edges (Fraction, Index);
      if Band.Kind /= Ok then
         Err := Band.Err;
         return;
      end if;
      if Band.Frequencies.Upper >= Sample_Rate * 0.5 then
         Err :=
           Invalid ("sample_rate", "must exceed twice the upper band edge");
         return;
      end if;
      N := Natural (Order);
      if Sos'Length < N then
         Err := Invalid ("sos", "must hold order sections");
         return;
      end if;
      Two_Fs := 2.0 * Sample_Rate;
      W1 := Warp (Band.Frequencies.Lower);
      W2 := Warp (Band.Frequencies.Upper);
      W0 := Fn.Sqrt (W1 * W2);
      Half_Bw := (W2 - W1) * 0.5;
      Nf := Real (Order);
      T := W0 / Two_Fs;
      C := (1.0 - T * T) / (1.0 + T * T);
      S := 2.0 * T / (1.0 + T * T);
      Gain := 1.0;
      for K in 1 .. N loop
         declare
            Angle : constant Real := Pi * Real (2 * K + N - 1) / (2.0 * Nf);
            Q     : constant Cx :=
              (Fn.Cos (Angle) * Half_Bw, Fn.Sin (Angle) * Half_Bw);
            D     : constant Cx := Cmul (Q, Q);
            R     : constant Cx := Csqrt ((D.Re - W0 * W0, D.Im));
            S1    : constant Cx := (Q.Re + R.Re, Q.Im + R.Im);
            S2    : constant Cx := (Q.Re - R.Re, Q.Im - R.Im);
            Pole  : constant Cx := (if S1.Im > S2.Im then S1 else S2);
            Z     : constant Cx :=
              Cdiv ((Two_Fs + Pole.Re, Pole.Im), (Two_Fs - Pole.Re, -Pole.Im));
            A1    : constant Real := -2.0 * Z.Re;
            A2    : constant Real := Z.Re * Z.Re + Z.Im * Z.Im;
            Re    : constant Real := (1.0 + A2) * C + A1;
            Im    : constant Real := (1.0 - A2) * S;
         begin
            Gain := Gain * Fn.Sqrt (Re * Re + Im * Im) / (2.0 * S);
            Sos (Sos'First + K - 1) := [1.0, 0.0, -1.0, 1.0, A1, A2];
         end;
      end loop;
      Sos (Sos'First) (1) := Gain;
      Sos (Sos'First) (3) := -Gain;
      for K in 1 .. N loop
         for V of Sos (Sos'First + K - 1) loop
            if not Finite (V) then
               Err := No_Value_Error ("the result is not a finite value");
               return;
            end if;
         end loop;
      end loop;
      Count := N;
   end Band_Filter;

   --  x*x / (1 + x*x) without overflow: the weight of one pole in the slope of the curve.
   function Pole_Weight (X : Real) return Real;
   function Slope (F : Real; A : Boolean) return Real;
   function Weigh
     (Plain : Result; Frequency : Measured; A : Boolean; R : Matrix)
      return Measured_Result;
   function Pole_Weight (X : Real) return Real is
      XX : constant Real := X * X;
   begin
      return (if X <= 1.0 then XX / (1.0 + XX) else 1.0 / (1.0 + 1.0 / XX));
   end Pole_Weight;

   function Slope (F : Real; A : Boolean) return Real is
      K  : constant Real := 2.0 * 10.0 / Ln10;
      P1 : constant Real := Pole_Weight (Real (C64_F1) / F);
      P4 : constant Real := Pole_Weight (F / Real (C64_F4));
   begin
      if A then
         return
           (K / F)
           * (2.0
              * P1
              + Pole_Weight (Real (C64_F2) / F)
              + Pole_Weight (Real (C64_F3) / F)
              - 2.0 * P4);
      end if;
      return (K / F) * (2.0 * P1 - 2.0 * P4);
   end Slope;

   function Weigh
     (Plain : Result; Frequency : Measured; A : Boolean; R : Matrix)
      return Measured_Result
   is
      G : U.Gradient (1 .. 1) := [others => 0.0];
   begin
      if Plain.Kind = Ok then
         G := [Slope (Frequency.Value, A)];
      end if;
      return
        Prop.Finish
          (Plain,
           [Frequency.Value],
           [Frequency.Std_Dev],
           G,
           R,
           [U.Bound ("frequency", 0.0, 0.0, True, False)]);
   exception
      when Constraint_Error =>
         return Prop.Missing (1);
   end Weigh;

   function A_Weighting
     (Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is (Weigh (A_Weighting (Frequency.Value), Frequency, True, R));

   function C_Weighting
     (Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is (Weigh (C_Weighting (Frequency.Value), Frequency, False, R));

   function Frequency_Weighting
     (Kind : Weighting; Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result is
   begin
      case Kind is
         when A =>
            return A_Weighting (Frequency, R);

         when C =>
            return C_Weighting (Frequency, R);

         when Z =>
            --  Z is exactly 0 dB: the gradient is 0 and the standard deviation is 0.
            return
              Prop.Finish
                (Frequency_Weighting (Z, Frequency.Value),
                 [Frequency.Value],
                 [Frequency.Std_Dev],
                 U.Gradient'(1 => 0.0),
                 R,
                 [U.Bound ("frequency", 0.0, 0.0, True, False)]);
      end case;
   exception
      when Constraint_Error =>
         return Prop.Missing (1);
   end Frequency_Weighting;
end Ricemath_Acoustics.Weighting_Curves;
