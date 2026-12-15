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

      function Pole (F : Long_Float) return Real
      is (declare
            Q : constant Real := Pi * Real (F) / Sample_Rate;
          begin
            (1.0 - Q) / (1.0 + Q));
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
         P1   : constant Real := Pole (C64_F1);
         P2   : constant Real := Pole (C64_F2);
         P3   : constant Real := Pole (C64_F3);
         P4   : constant Real := Pole (C64_F4);
         Rows : Sections (1 .. 3) := [others => Section_Of (P4, P4, 2.0)];
      begin
         Rows (1) := Section_Of (P1, P1, -2.0);
         if N = 3 then
            Rows (2) := Section_Of (P2, P3, -2.0);
         end if;
         declare
            Reference : constant Real := 1000.0;
            Fw        : constant Result :=
              Frequency_Weighting (Kind, Reference);
            Srd       : Result;
         begin
            if Fw.Kind /= Ok then
               Err := Fw.Err;
               return;
            end if;
            Srd := Sos_Response_Db (Rows (1 .. N), Reference, Sample_Rate);
            if Srd.Kind /= Ok then
               Err := Srd.Err;
               return;
            end if;
            declare
               Db : constant Real := Fw.Value - Srd.Value;
               X  : constant Real := Db / 20.0;
               G  : Result;
            begin
               if abs X > Real (LF.Log (Long_Float (Real'Last), 10.0)) / 2.0
               then
                  G := Missing;
               else
                  G := Make (Fn."**" (10.0, X));
               end if;
               if G.Kind /= Ok then
                  Err := G.Err;
                  return;
               end if;
               for J in 1 .. 3 loop
                  declare
                     B : constant Result := Make (Rows (1) (J) * G.Value);
                  begin
                     if B.Kind /= Ok then
                        Err := B.Err;
                        return;
                     end if;
                     Rows (1) (J) := B.Value;
                  end;
               end loop;
            end;
         end;
         for J in 1 .. N loop
            Sos (Sos'First + J - 1) := Rows (J);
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
end Ricemath_Acoustics.Weighting_Curves;
