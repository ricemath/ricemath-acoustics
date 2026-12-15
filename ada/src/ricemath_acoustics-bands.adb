with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Bands
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: compensated arithmetic preserves exact boundary decisions.
   use type Fraction_Type;
   use type Index_Type;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Dd is record
      Hi, Lo : Real;
   end record;
   function Two_Sum (A, B : Real) return Dd;
   function Two_Sum (A, B : Real) return Dd is
      S  : constant Real := A + B;
      Bb : constant Real := S - A;
   begin
      return (S, (A - (S - Bb)) + (B - Bb));
   end Two_Sum;
   function Split (A : Real) return Dd;
   function Split (A : Real) return Dd is
      Factor : constant Real :=
        Real (2**((Real'Machine_Mantissa + 1) / 2)) + 1.0;
      T      : constant Real := Factor * A;
      Hi     : constant Real := T - (T - A);
   begin
      return (Hi, A - Hi);
   end Split;
   function Product (A, B : Real) return Dd;
   function Product (A, B : Real) return Dd is
      P : constant Real := A * B;
      X : constant Dd := Split (A);
      Y : constant Dd := Split (B);
   begin
      return
        (P, ((X.Hi * Y.Hi - P) + X.Hi * Y.Lo + X.Lo * Y.Hi) + X.Lo * Y.Lo);
   end Product;
   function "+" (A, B : Dd) return Dd;
   function "+" (A, B : Dd) return Dd is
      S : constant Dd := Two_Sum (A.Hi, B.Hi);
   begin
      return Two_Sum (S.Hi, S.Lo + A.Lo + B.Lo);
   end "+";
   function "*" (A, B : Dd) return Dd;
   function "*" (A, B : Dd) return Dd is
      P : constant Dd := Product (A.Hi, B.Hi);
   begin
      return Two_Sum (P.Hi, P.Lo + (A.Hi * B.Lo + A.Lo * B.Hi));
   end "*";
   function "/" (A : Dd; D : Real) return Dd;
   function "/" (A : Dd; D : Real) return Dd is
      Q : constant Real := A.Hi / D;
      P : constant Dd := Product (Q, D);
   begin
      return Two_Sum (Q, (((A.Hi - P.Hi) - P.Lo) + A.Lo) / D);
   end "/";
   function Exp_Series (R : Dd) return Dd;
   function Exp_Series (R : Dd) return Dd is
      Sum, Term : Dd := (1.0, 0.0);
   begin
      for K in 1 .. 40 loop
         Term := (Term * R) / Real (K);
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Exp_Series;
   function Log_Constant (Hi, C : Real) return Dd;
   function Log_Constant (Hi, C : Real) return Dd is
      V : constant Dd := Exp_Series ((Hi, 0.0));
      D : constant Dd := Dd'(C, 0.0) + Dd'(-V.Hi, -V.Lo);
   begin
      return Two_Sum (Hi, (D.Hi + D.Lo) / C);
   end Log_Constant;
   C64_Ln10 : constant Long_Float := 2.302_585_092_994_046;
   C64_Ln2  : constant Long_Float := 0.693_147_180_559_945_3;
   Ln10     : constant Dd := Log_Constant (Real (C64_Ln10), 10.0);
   Ln2      : constant Dd := Log_Constant (Real (C64_Ln2), 2.0);
   function From_Integer (V : Long_Long_Integer) return Dd;
   function From_Integer (V : Long_Long_Integer) return Dd is
      Shift : constant Long_Long_Integer := 2**32;
   begin
      return Two_Sum (Real (V / Shift) * Real (Shift), Real (V rem Shift));
   end From_Integer;
   procedure Power
     (Fraction : Fraction_Type;
      Index    : Index_Type;
      Edge     : Boolean;
      K        : out Integer;
      Y        : out Dd);
   procedure Power
     (Fraction : Fraction_Type;
      Index    : Index_Type;
      Edge     : Boolean;
      K        : out Integer;
      Y        : out Dd)
   is
      B           : constant Long_Long_Integer := Long_Long_Integer (Fraction);
      Numerator   : constant Long_Long_Integer :=
        6
        * Long_Long_Integer (Index)
        + (if Fraction mod 2 = 0 then 3 else 0)
        - (if Edge then 3 else 0)
        + 60 * B;
      Denominator : constant Long_Long_Integer := 20 * B;
      N           : constant Long_Long_Integer :=
        (Numerator - Numerator mod Denominator) / Denominator;
      M           : constant Long_Long_Integer := Numerator mod Denominator;
      D           : constant Dd := From_Integer (Denominator);
      Z, Kl, R    : Dd;
   begin
      if abs N > 400 then
         K := (if N > 0 then 2000 else -2000);
         Y := (1.0, 0.0);
         return;
      end if;
      Z := (Dd'(Real (N), 0.0) + From_Integer (M) / (D.Hi + D.Lo)) * Ln10;
      K := Integer (Real'Floor (Z.Hi / Ln2.Hi + 0.5));
      Kl := Dd'(Real (K), 0.0) * Ln2;
      R := Z + Dd'(-Kl.Hi, -Kl.Lo);
      Y := Exp_Series (R);
   end Power;
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Failure (E : Error) return Result
   is (if E.Kind = Invalid_Input
       then (Kind => Invalid_Input, Err => E)
       else (Kind => No_Value, Err => E));
   function Normal (X : Real) return Result;
   function Normal (X : Real) return Result is
   begin
      if not Finite (X) then
         return
           Failure
             (No_Value_Error ("the result is not a finite value of the type"));
      elsif X < Real'Model_Small then
         return
           Failure
             (No_Value_Error
                ("the frequency is below the smallest normal value of the type"));
      end if;
      return (Kind => Ok, Value => X, others => <>);
   end Normal;
   function Exact_Centre_Frequency
     (Fraction : Fraction_Type; Index : Index_Type) return Result
   is
      K : Integer;
      Y : Dd;
   begin
      if Fraction = 0 then
         return Failure (Invalid ("fraction", "must be at least 1"));
      end if;
      Power (Fraction, Index, False, K, Y);
      if K > Real'Machine_Emax then
         return
           Failure
             (No_Value_Error ("the result is not a finite value of the type"));
      elsif K < Real'Machine_Emin - Real'Machine_Mantissa then
         return Normal (0.0);
      end if;
      return Normal (Real'Scaling (Y.Hi + Y.Lo, K));
   end Exact_Centre_Frequency;
   function Band_Edges
     (Fraction : Fraction_Type; Index : Index_Type) return Result
   is
      P, H   : Real;
      Values : array (0 .. 2) of Real;
   begin
      if Fraction = 0 then
         return Failure (Invalid ("fraction", "must be at least 1"));
      end if;
      P :=
        (if Fraction mod 2 = 1
         then (3.0 * Real (Index)) / (10.0 * Real (Fraction))
         else (3.0 * (2.0 * Real (Index) + 1.0)) / (20.0 * Real (Fraction)));
      H := 3.0 / (20.0 * Real (Fraction));
      for I in Values'Range loop
         declare
            V : constant Real := P + Real (I - 1) * H;
         begin
            if V > Real (Real'Machine_Emax)
              or else V < Real (Real'Machine_Emin)
            then
               return
                 (if V > 0.0
                  then
                    Failure
                      (No_Value_Error
                         ("the result is not a finite value of the type"))
                  else Normal (0.0));
            end if;
            --  Ada power can flush subnormal outputs. Two half powers retain them.
            if V < Real (Real'Machine_Emin) * 0.3 then
               Values (I) := Fn."**" (10.0, V * 0.5);
               Values (I) := 1000.0 * (Values (I) * Values (I));
            else
               Values (I) := 1000.0 * Fn."**" (10.0, V);
            end if;
            if Normal (Values (I)).Kind /= Ok then
               return Normal (Values (I));
            end if;
         end;
      end loop;
      return
        (Kind        => Ok,
         Frequencies => (Values (0), Values (1), Values (2)),
         others      => <>);
   end Band_Edges;
   function Below
     (Fraction : Fraction_Type; Index : Index_Type; Frequency : Real)
      return Boolean;
   function Below
     (Fraction : Fraction_Type; Index : Index_Type; Frequency : Real)
      return Boolean
   is
      K : Integer;
      Y : Dd;
   begin
      Power (Fraction, Index, True, K, Y);
      return (Real'Scaling (Frequency, -K) - Y.Hi) - Y.Lo < 0.0;
   end Below;
   function Band_Index
     (Fraction : Fraction_Type; Frequency : Real) return Result
   is
      T           : Real;
      I           : Index_Type;
      R           : Result;
      Range_Error : constant Result :=
        Failure
          (No_Value_Error ("the band index is outside the range of i32"));
   begin
      if Fraction = 0 then
         return Failure (Invalid ("fraction", "must be at least 1"));
      end if;
      if not Finite (Frequency) or else Frequency <= 0.0 then
         return
           Failure
             (Invalid ("frequency", "must be finite and greater than 0"));
      end if;
      if Frequency / 1000.0 <= 0.0 then
         return Range_Error;
      end if;
      T :=
        ((10.0 * Real (Fraction)) / 3.0) * Fn.Log (Frequency / 1000.0, 10.0);
      T := Real'Floor (T + (if Fraction mod 2 = 1 then 0.5 else 0.0));
      if not Finite (T)
        or else Long_Float (T) < Long_Float (Index_Type'First)
        or else Long_Float (T) >= Long_Float (Index_Type'Last)
      then
         return Range_Error;
      end if;
      I := Index_Type (T);
      R := Band_Edges (Fraction, I);
      if R.Kind /= Ok then
         return R;
      end if;
      R := Band_Edges (Fraction, I + 1);
      if R.Kind /= Ok then
         return R;
      end if;
      if Below (Fraction, I, Frequency) then
         if I = Index_Type'First then
            return Range_Error;
         end if;
         I := I - 1;
      elsif not Below (Fraction, I + 1, Frequency) then
         I := I + 1;
      end if;
      return (Kind => Ok, Index => I, others => <>);
   end Band_Index;
   type Cx is record
      Re, Im : Real;
   end record;
   function "*" (A, B : Cx) return Cx
   is (A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re);
   function "/" (A, B : Cx) return Cx;
   function "/" (A, B : Cx) return Cx is
      D : constant Real := B.Re * B.Re + B.Im * B.Im;
   begin
      return
        ((A.Re * B.Re + A.Im * B.Im) / D, (A.Im * B.Re - A.Re * B.Im) / D);
   end "/";
   function Root (A : Cx) return Cx;
   function Root (A : Cx) return Cx is
      M : constant Real := Fn.Sqrt (A.Re * A.Re + A.Im * A.Im);
      V : Real;
   begin
      if M <= 0.0 then
         return (0.0, 0.0);
      elsif A.Re >= 0.0 then
         V := Fn.Sqrt ((M + A.Re) * 0.5);
         return (V, A.Im / (2.0 * V));
      else
         V := Fn.Sqrt ((M - A.Re) * 0.5);
         return (A.Im / (2.0 * V), V);
      end if;
   end Root;
   function Band_Filter
     (Fraction    : Fraction_Type;
      Index       : Index_Type;
      Order       : Fraction_Type;
      Sample_Rate : Real;
      Sos         : in out Sections) return Result
   is
      R                                                                 :
        Result;
      C64_Pi                                                            :
        constant Long_Float := 3.141_592_653_589_793;
      Pi                                                                :
        constant Real := Real (C64_Pi);
      Two_Fs, W1, W2, W0, Half_Bw, T, C, S, Gain, Angle, A1, A2, Re, Im : Real;
      Q, D, V, S1, S2, Pole, Z                                          : Cx;
      function Warp (F : Real) return Real;
      function Warp (F : Real) return Real is
         X : constant Real := Pi * (F / Sample_Rate);
      begin
         return Two_Fs * Fn.Sin (X) / Fn.Cos (X);
      end Warp;
   begin
      if Fraction = 0 then
         return Failure (Invalid ("fraction", "must be at least 1"));
      end if;
      if Order not in 1 .. 4 then
         return Failure (Invalid ("order", "must be 1 to 4"));
      end if;
      if not Finite (Sample_Rate) or else Sample_Rate <= 0.0 then
         return
           Failure
             (Invalid ("sample_rate", "must be finite and greater than 0"));
      end if;
      R := Band_Edges (Fraction, Index);
      if R.Kind /= Ok then
         return R;
      end if;
      if R.Frequencies.Upper >= Sample_Rate * 0.5 then
         return
           Failure
             (Invalid
                ("sample_rate", "must exceed twice the upper band edge"));
      end if;
      if Sos'Length < Natural (Order) then
         return Failure (Invalid ("sos", "must hold order sections"));
      end if;
      Two_Fs := 2.0 * Sample_Rate;
      W1 := Warp (R.Frequencies.Lower);
      W2 := Warp (R.Frequencies.Upper);
      W0 := Fn.Sqrt (W1 * W2);
      Half_Bw := (W2 - W1) * 0.5;
      T := W0 / Two_Fs;
      C := (1.0 - T * T) / (1.0 + T * T);
      S := 2.0 * T / (1.0 + T * T);
      Gain := 1.0;
      for K in 1 .. Natural (Order) loop
         Angle :=
           Pi * Real (2 * K + Natural (Order) - 1) / (2.0 * Real (Order));
         Q := (Fn.Cos (Angle) * Half_Bw, Fn.Sin (Angle) * Half_Bw);
         D := Q * Q;
         V := Root ((D.Re - W0 * W0, D.Im));
         S1 := (Q.Re + V.Re, Q.Im + V.Im);
         S2 := (Q.Re - V.Re, Q.Im - V.Im);
         Pole := (if S1.Im > S2.Im then S1 else S2);
         Z := Cx'(Two_Fs + Pole.Re, Pole.Im) / Cx'(Two_Fs - Pole.Re, -Pole.Im);
         A1 := -2.0 * Z.Re;
         A2 := Z.Re * Z.Re + Z.Im * Z.Im;
         Re := (1.0 + A2) * C + A1;
         Im := (1.0 - A2) * S;
         Gain := Gain * Fn.Sqrt (Re * Re + Im * Im) / (2.0 * S);
         Sos (Sos'First + K - 1) := [1.0, 0.0, -1.0, 1.0, A1, A2];
      end loop;
      Sos (Sos'First) (0) := Gain;
      Sos (Sos'First) (2) := -Gain;
      for Row of Sos (Sos'First .. Sos'First + Natural (Order) - 1) loop
         for V of Row loop
            if not Finite (V) then
               return
                 Failure
                   (No_Value_Error
                      ("the result is not a finite value of the type"));
            end if;
         end loop;
      end loop;
      return (Kind => Ok, Count => Natural (Order), others => <>);
   end Band_Filter;
end Ricemath_Acoustics.Bands;
