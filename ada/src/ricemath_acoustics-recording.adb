package body Ricemath_Acoustics.Recording
  with SPARK_Mode => Off
is
   use Math;
   use type Band_Math.Fraction_Type;
   use type Band_Math.Index_Type;

   function Order_Error (Order : Interfaces.Unsigned_32) return Error;
   function Positive_Error (Name : String; X : Real) return Error;
   function Negative_Infinity return Real;
   function Minus_Expm1 (X : Real) return Real;
   function Log10 (X : Real) return Real;
   function As_Index (E : Error) return Index_Result;
   procedure Design_Weighting
     (Kind        : Weighting;
      Sample_Rate : Real;
      Sos         : in out Sections;
      State       : in out States;
      Count       : out Natural;
      Err         : out Error);

   function As_Index (E : Error) return Index_Result
   is (if E.Kind = Invalid_Input
       then (Kind => Invalid_Input, Err => E)
       else (Kind => No_Value, Err => E));

   function Order_Error (Order : Interfaces.Unsigned_32) return Error
   is (if Order in 1 .. 4
       then (Kind => Ok)
       else Invalid ("order", "must be 1 to 4"));

   function Positive_Error (Name : String; X : Real) return Error is
      E : Error;
   begin
      Check (Name, X, E);
      return E;
   end Positive_Error;

   function Negative_Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := -Big;
      return Big * 2.0;
   end Negative_Infinity;

   --  -expm1(x) without cancellation.
   function Minus_Expm1 (X : Real) return Real is
      U : constant Real := Fn.Exp (X);
   begin
      if U = 1.0 then
         return -X;
      elsif U - 1.0 = -1.0 then
         return 1.0;
      else
         return -((U - 1.0) * X / Fn.Log (U));
      end if;
   end Minus_Expm1;

   function Log10 (X : Real) return Real
   is (Fn.Log (X, 10.0));

   function Highest_Band_Index
     (Fraction : Band_Math.Fraction_Type; Sample_Rate : Real)
      return Index_Result
   is
      E : Error;
   begin
      if Fraction = 0 then
         return As_Index (Invalid ("fraction", "must be at least 1"));
      end if;
      E := Positive_Error ("sample_rate", Sample_Rate);
      if E.Kind /= Ok then
         return As_Index (E);
      end if;
      declare
         Nyquist : constant Real := Sample_Rate * 0.5;
         First   : constant Band_Math.Result :=
           Band_Math.Band_Index (Fraction, Nyquist);
         I       : Band_Math.Index_Type;
      begin
         if First.Kind /= Ok then
            return As_Index (First.Err);
         end if;
         I := First.Index;
         loop
            declare
               B : constant Band_Math.Result :=
                 Band_Math.Band_Edges (Fraction, I);
            begin
               if B.Kind /= Ok then
                  return As_Index (B.Err);
               end if;
               if B.Frequencies.Upper < Nyquist then
                  return (Kind => Ok, Index => I);
               end if;
            end;
            I := I - 1;
            if I < -200 then
               return
                 As_Index
                   (No_Value_Error ("no band below the Nyquist frequency"));
            end if;
         end loop;
      end;
   end Highest_Band_Index;

   function Calibration_Factor
     (Samples : Vector; Known_Rms : Real) return Result
   is
      E         : Error := Slice_Error ("samples", Samples);
      M, Sum, R : Real := 0.0;
   begin
      Check ("known_rms", Known_Rms, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for S of Samples loop
         M := Real'Max (M, abs S);
      end loop;
      if M = 0.0 then
         return Failure (No_Value_Error ("all samples are zero"));
      end if;
      for S of Samples loop
         R := S / M;
         Sum := R * R + Sum;
      end loop;
      return Make (Known_Rms / (M * Fn.Sqrt (Sum / Real (Samples'Length))));
   end Calibration_Factor;

   function Calibration_Level_U
     (Calibration, Calibration_U : Real) return Result
   is
      E : Error;
   begin
      Check ("calibration", Calibration, E);
      Check ("calibration_u", Calibration_U, E, Positive => False);
      if E.Kind = Ok and then Calibration_U < 0.0 then
         E := Invalid ("calibration_u", "must not be negative");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make ((20.0 / Fn.Log (10.0)) * (Calibration_U / Calibration));
   end Calibration_Level_U;

   procedure Band_Bank_Design
     (Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error)
   is
      N     : Natural;
      Bands : Natural;
      Used  : Natural;
   begin
      Count := 0;
      Err := Order_Error (Order);
      if Err.Kind /= Ok then
         return;
      end if;
      N := Natural (Order);
      if Sos'Length < N then
         Err := Invalid ("sos", "must hold order sections");
         return;
      end if;
      Bands := Sos'Length / N;
      for K in 0 .. Bands - 1 loop
         W.Band_Filter
           (Fraction,
            First_Index + Band_Math.Index_Type (K),
            Order,
            Sample_Rate,
            Sos (Sos'First + K * N .. Sos'First + (K + 1) * N - 1),
            Used,
            Err);
         if Err.Kind /= Ok then
            return;
         end if;
      end loop;
      Count := Bands;
   end Band_Bank_Design;

   procedure Weighted_Energy_Accumulate
     (Sos         : Sections;
      State       : in out States;
      Samples     : Vector;
      Calibration : Real;
      Energy      : in out Real;
      Err         : out Error)
   is
      Acc : Real;
      P   : Real;
      Y   : Vector (1 .. 1);
   begin
      Err := (Kind => Ok);
      Check ("calibration", Calibration, Err);
      Check ("energy", Energy, Err, Positive => False);
      if Err.Kind /= Ok then
         return;
      end if;
      Acc := Energy;
      for X of Samples loop
         W.Sos_Filter (Sos, State, [1 => X], Y, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         P := Y (1) * Calibration;
         if not Finite (P) then
            Err := Missing.Err;
            return;
         end if;
         Acc := P * P + Acc;
         if not Finite (Acc) then
            Err := Missing.Err;
            return;
         end if;
      end loop;
      Energy := Acc;
   end Weighted_Energy_Accumulate;

   procedure Band_Bank_Accumulate
     (Order       : Interfaces.Unsigned_32;
      Sos         : Sections;
      State       : in out States;
      Samples     : Vector;
      Calibration : Real;
      Energy      : in out Vector;
      Err         : out Error)
   is
      N     : Natural;
      Bands : Natural;
   begin
      Err := Order_Error (Order);
      if Err.Kind /= Ok then
         return;
      end if;
      N := Natural (Order);
      if Sos'Length mod N /= 0 then
         Err := Invalid ("sos", "must hold a multiple of order sections");
         return;
      end if;
      Bands := Sos'Length / N;
      if State'Length < Sos'Length then
         Err := Invalid ("state", "must hold one entry for each section");
         return;
      end if;
      if Energy'Length < Bands then
         Err := Invalid ("energy", "must hold one value for each band");
         return;
      end if;
      Check ("calibration", Calibration, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Bands - 1 loop
         Weighted_Energy_Accumulate
           (Sos (Sos'First + K * N .. Sos'First + (K + 1) * N - 1),
            State (State'First + K * N .. State'First + (K + 1) * N - 1),
            Samples,
            Calibration,
            Energy (Energy'First + K),
            Err);
         if Err.Kind /= Ok then
            return;
         end if;
      end loop;
   end Band_Bank_Accumulate;

   procedure Band_Bank_Levels
     (Energy    : Vector;
      Count     : Natural;
      Reference : Real;
      Out_Data  : in out Vector;
      Err       : out Error)
   is
      N : constant Real := Real (Count);
      Q : Real;
      V : Result;
   begin
      Err := Slice_Error ("energy", Energy);
      if Err.Kind = Ok and then Count < 1 then
         Err := Invalid ("count", "must be at least 1");
      end if;
      Check ("reference", Reference, Err);
      if Err.Kind = Ok and then Out_Data'Length < Energy'Length then
         Err := Invalid ("out", "must not be shorter than energy");
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Energy'Length - 1 loop
         if Energy (Energy'First + I) <= 0.0 then
            Err := No_Value_Error ("a band has no energy");
            return;
         end if;
         Q := (Energy (Energy'First + I) / N) / (Reference * Reference);
         V := Make (10.0 * Log10 (Q));
         if V.Kind /= Ok then
            Err := V.Err;
            return;
         end if;
         Out_Data (Out_Data'First + I) := V.Value;
      end loop;
   end Band_Bank_Levels;

   procedure Recording_Band_Levels
     (Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Samples     : Vector;
      Config      : Setup;
      Sos         : in out Sections;
      State       : in out States;
      Out_Data    : in out Vector;
      Err         : out Error)
   is
      N, Need, Used : Natural;
      Cnt           : constant Real := Real (Samples'Length);
      R2            : constant Real := Config.Reference * Config.Reference;
      V             : Result;
      O             : Natural;
   begin
      Err := Slice_Error ("samples", Samples);
      Check ("calibration", Config.Calibration, Err);
      Check ("reference", Config.Reference, Err);
      if Err.Kind = Ok then
         Err := Order_Error (Order);
      end if;
      if Err.Kind = Ok and then Out_Data'Length = 0 then
         Err := Invalid ("out", "must hold at least one band");
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      N := Natural (Order);
      Need := Out_Data'Length * N;
      if Sos'Length < Need then
         Err := Invalid ("sos", "must hold out.len() * order");
         return;
      end if;
      if State'Length < Need then
         Err := Invalid ("state", "must hold out.len() * order");
         return;
      end if;
      declare
         S  : Sections renames Sos (Sos'First .. Sos'First + Need - 1);
         St : States renames State (State'First .. State'First + Need - 1);
      begin
         Band_Bank_Design
           (Fraction, First_Index, Order, Config.Sample_Rate, S, Used, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         St := [others => [0.0, 0.0]];
         Out_Data := [others => 0.0];
         Band_Bank_Accumulate
           (Order, S, St, Samples, Config.Calibration, Out_Data, Err);
         if Err.Kind /= Ok then
            return;
         end if;
      end;
      for I in 0 .. Out_Data'Length - 1 loop
         O := Out_Data'First + I;
         Out_Data (O) := Out_Data (O) / Cnt;
         if Out_Data (O) <= 0.0 then
            Err := No_Value_Error ("a band has no energy");
            return;
         end if;
         V := Make (10.0 * Log10 (Out_Data (O) / R2));
         if V.Kind /= Ok then
            Err := V.Err;
            return;
         end if;
         Out_Data (O) := V.Value;
      end loop;
   end Recording_Band_Levels;

   procedure Design_Weighting
     (Kind        : Weighting;
      Sample_Rate : Real;
      Sos         : in out Sections;
      State       : in out States;
      Count       : out Natural;
      Err         : out Error) is
   begin
      Count := 0;
      Err := (Kind => Ok);
      if Sos'Length < 3 then
         Err := Invalid ("sos", "must hold 3 sections");
      elsif State'Length < 3 then
         Err := Invalid ("state", "must hold 3 entries");
      else
         W.Weighting_Filter (Kind, Sample_Rate, Sos, Count, Err);
         if Err.Kind = Ok then
            State := [others => [0.0, 0.0]];
         end if;
      end if;
   end Design_Weighting;

   function Recording_Total_Level
     (Kind    : Weighting;
      Samples : Vector;
      Config  : Setup;
      Sos     : in out Sections;
      State   : in out States) return Result
   is
      E      : Error := Slice_Error ("samples", Samples);
      N      : Natural;
      Energy : Real := 0.0;
   begin
      Check ("reference", Config.Reference, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Design_Weighting (Kind, Config.Sample_Rate, Sos, State, N, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Weighted_Energy_Accumulate
        (Sos (Sos'First .. Sos'First + N - 1),
         State,
         Samples,
         Config.Calibration,
         Energy,
         E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Energy <= 0.0 then
         return Failure (No_Value_Error ("the recording has no energy"));
      end if;
      return
        Make
          (10.0
           * Log10
               ((Energy / Real (Samples'Length))
                / (Config.Reference * Config.Reference)));
   end Recording_Total_Level;

   procedure Recording_Level_Series
     (Kind          : Weighting;
      Samples       : Vector;
      Config        : Setup;
      Time_Constant : Real;
      Sos           : in out Sections;
      State         : in out States;
      Out_Data      : in out Vector;
      Err           : out Error)
   is
      N           : Natural;
      G, M, P, R2 : Real;
      Y           : Vector (1 .. 1);
      V           : Result;
   begin
      Err := Slice_Error ("samples", Samples);
      Check ("calibration", Config.Calibration, Err);
      Check ("time_constant", Time_Constant, Err);
      Check ("reference", Config.Reference, Err);
      if Err.Kind = Ok and then Out_Data'Length < Samples'Length then
         Err := Invalid ("out", "must not be shorter than samples");
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      Design_Weighting (Kind, Config.Sample_Rate, Sos, State, N, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      G := Minus_Expm1 (-1.0 / (Config.Sample_Rate * Time_Constant));
      R2 := Config.Reference * Config.Reference;
      M := 0.0;
      for I in 0 .. Samples'Length - 1 loop
         W.Sos_Filter
           (Sos (Sos'First .. Sos'First + N - 1),
            State,
            [1 => Samples (Samples'First + I)],
            Y,
            Err);
         if Err.Kind /= Ok then
            return;
         end if;
         P := Y (1) * Config.Calibration;
         if not Finite (P) then
            Err := Missing.Err;
            return;
         end if;
         M := G * (P * P - M) + M;
         if not Finite (M) then
            Err := Missing.Err;
            return;
         end if;
         if M = 0.0 then
            Out_Data (Out_Data'First + I) := Negative_Infinity;
         else
            V := Make (10.0 * Log10 (M / R2));
            if V.Kind /= Ok then
               Err := V.Err;
               return;
            end if;
            Out_Data (Out_Data'First + I) := V.Value;
         end if;
      end loop;
   end Recording_Level_Series;
end Ricemath_Acoustics.Recording;
