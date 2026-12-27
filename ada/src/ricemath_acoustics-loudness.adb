with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Loudness
  with SPARK_Mode => Off
is
   use Math;

   type Table6 is array (1 .. 6) of Long_Float;
   C64_Shelf     : constant Table6 :=
     [1.53512485958697,
      -2.69169618940638,
      1.19839281085285,
      1.0,
      -1.69065929318241,
      0.73248077421585];
   C64_High_Pass : constant Table6 :=
     [1.0, -2.0, 1.0, 1.0, -1.99004745483398, 0.99007225036621];

   type Triple is array (1 .. 3) of Long_Float;

   package LF is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Shelf_Theta     : constant Long_Float := 0.15696243677333545;
   High_Pass_Theta : constant Long_Float := 0.00018046252856874942;

   function Log10 (X : Real) return Real;
   function Negative_Infinity return Real;
   function Absolute_Gate return Real;
   function Design_Section
     (Table : Table6; Theta : Long_Float; Fs : Long_Float; Shelf : Boolean)
      return Section;
   function Poly_Size (D : Triple; S : Long_Float) return Long_Float;
   procedure Step
     (Sos : K_Sections; St : in out Channel_State; X : Real; Y : out Real);
   procedure Check_Segment_Inputs
     (Channels : Matrix;
      Weights  : Vector;
      State    : Channel_States;
      Err      : out Error);
   function Block_Power (Segments : Vector; J : Natural) return Real;
   function Recent (M : Meter; N : Positive) return Real;
   procedure Finish_Segment (M : in out Meter; Power : Real);
   function Window_Loudness (M : Meter; Window : Positive) return Result;
   procedure Totals
     (M         : Meter;
      Floor     : Real;
      Use_Floor : Boolean;
      Sum       : out Real;
      Count     : out Long_Long_Integer);

   function Log10 (X : Real) return Real
   is (Fn.Log (X, 10.0));

   function Negative_Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := -Big;
      return Big * 2.0;
   end Negative_Infinity;

   function Absolute_Gate return Real
   is (Fn."**" (10.0, -6.9309));

   function Channels_Of (Kind : Layout) return Positive
   is (case Kind is
         when Mono        => 1,
         when Stereo      => 2,
         when Surround_51 => 6);

   procedure Channel_Weights
     (Kind    : Layout;
      Weights : in out Vector;
      Count   : out Natural;
      Err     : out Error)
   is
      N     : constant Positive := Channels_Of (Kind);
      Table : constant array (1 .. 6) of Real :=
        [1.0, 1.0, 1.0, 0.0, 1.41, 1.41];
   begin
      Count := 0;
      Err := (Kind => Ok);
      if Weights'Length < N then
         Err := Invalid ("weights", "shorter than the number of channels");
         return;
      end if;
      for I in 1 .. N loop
         Weights (Weights'First + I - 1) := Table (I);
      end loop;
      Count := N;
   end Channel_Weights;

   function Poly_Size (D : Triple; S : Long_Float) return Long_Float is
      P : constant Long_Float := D (1) + D (2) + D (3);
      Q : constant Long_Float := D (1) - D (2) + D (3);
   begin
      return
        P * P * (1.0 - S) + Q * Q * S - 16.0 * D (1) * D (3) * S * (1.0 - S);
   end Poly_Size;

   function Design_Section
     (Table : Table6; Theta : Long_Float; Fs : Long_Float; Shelf : Boolean)
      return Section
   is
      K     : constant Long_Float := 48000.0 / Fs;
      A2    : constant Long_Float := Table (6);
      A_New : constant Triple :=
        [1.0,
         -2.0 * LF."**" (A2, K / 2.0) * LF.Cos (K * Theta),
         LF."**" (A2, K)];
      M     : constant Long_Float := Long_Float'Min (Fs, 48000.0);
      Num   : constant Triple := [Table (1), Table (2), Table (3)];
      Den   : constant Triple := [1.0, Table (5), Table (6)];

      function S_Of (F : Long_Float) return Long_Float;
      function Y_Of (F : Long_Float) return Long_Float;

      function S_Of (F : Long_Float) return Long_Float is
         X : constant Long_Float := LF.Sin (Math.C64_Pi * F / Fs);
      begin
         return X * X;
      end S_Of;

      function Y_Of (F : Long_Float) return Long_Float is
         X   : constant Long_Float := LF.Sin (Math.C64_Pi * F / 48000.0);
         Big : constant Long_Float := X * X;
      begin
         return
           Poly_Size (Num, Big)
           / Poly_Size (Den, Big)
           * Poly_Size (A_New, S_Of (F));
      end Y_Of;

      F_Hi : constant Long_Float := 0.45 * M;
   begin
      if not Shelf then
         declare
            G : constant Long_Float :=
              LF.Sqrt (Y_Of (F_Hi)) / (4.0 * S_Of (F_Hi));
         begin
            return
              [Real (G),
               Real (-2.0 * G),
               Real (G),
               1.0,
               Real (A_New (2)),
               Real (A_New (3))];
         end;
      end if;
      declare
         F_Lo : constant Long_Float := 0.15 * M;
         Y0   : constant Long_Float := Y_Of (0.0);
         Ya   : constant Long_Float := Y_Of (F_Lo);
         Yb   : constant Long_Float := Y_Of (F_Hi);
         Sa   : constant Long_Float := S_Of (F_Lo);
         Sb   : constant Long_Float := S_Of (F_Hi);
         Ra   : constant Long_Float := (Ya - Y0 * (1.0 - Sa)) / Sa;
         Rb   : constant Long_Float := (Yb - Y0 * (1.0 - Sb)) / Sb;
         C2   : constant Long_Float := (Ra - Rb) / (4.0 * (Sb - Sa));
         C1   : constant Long_Float :=
           Long_Float'Max (0.0, Ra - 4.0 * C2 * (1.0 - Sa));
         W    : constant Long_Float := (LF.Sqrt (Y0) + LF.Sqrt (C1)) / 2.0;
         N0   : constant Long_Float :=
           (W + LF.Sqrt (Long_Float'Max (0.0, W * W + C2))) / 2.0;
         N1   : constant Long_Float := (LF.Sqrt (Y0) - LF.Sqrt (C1)) / 2.0;
         N2   : constant Long_Float := -C2 / (4.0 * N0);
      begin
         return
           [Real (N0),
            Real (N1),
            Real (N2),
            1.0,
            Real (A_New (2)),
            Real (A_New (3))];
      end;
   end Design_Section;

   procedure K_Weighting_Design
     (Sample_Rate : Real; Sos : out K_Sections; Err : out Error) is
   begin
      Sos := [others => [others => 0.0]];
      Err := (Kind => Ok);
      Check ("sample_rate", Sample_Rate, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for K in 1 .. 2 loop
         declare
            Table : constant Table6 :=
              (if K = 1 then C64_Shelf else C64_High_Pass);
         begin
            if Sample_Rate = 48000.0 then
               for J in 1 .. 6 loop
                  Sos (K) (J) := Real (Table (J));
               end loop;
            else
               Sos (K) :=
                 Design_Section
                   (Table,
                    (if K = 1 then Shelf_Theta else High_Pass_Theta),
                    Long_Float (Sample_Rate),
                    K = 1);
            end if;
            for V of Sos (K) loop
               if not Finite (V) then
                  Err := Missing.Err;
                  return;
               end if;
            end loop;
         end;
      end loop;
   end K_Weighting_Design;

   procedure Segment_Length
     (Sample_Rate : Real; Length : out Natural; Err : out Error)
   is
      X : Real;
   begin
      Length := 0;
      Err := (Kind => Ok);
      Check ("sample_rate", Sample_Rate, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      X := Real'Floor ((Sample_Rate * 0.1) + 0.5);
      if X < 1.0 or else X >= 2.0**31 then
         Err := Invalid ("sample_rate", "must be from 5 Hz to 2e9 Hz");
         return;
      end if;
      Length := Natural (X);
   end Segment_Length;

   procedure Step
     (Sos : K_Sections; St : in out Channel_State; X : Real; Y : out Real)
   is
      V : Real := X;
   begin
      for J in 1 .. 2 loop
         declare
            R  : Section renames Sos (J);
            S  : State_Pair renames St (J);
            Yo : constant Real := (R (1) * V) + S (1);
            S0 : constant Real := ((R (2) * V) - (R (5) * Yo)) + S (2);
            S1 : constant Real := (R (3) * V) - (R (6) * Yo);
         begin
            S (1) := S0;
            S (2) := S1;
            V := Yo;
         end;
      end loop;
      Y := V;
   end Step;

   procedure Check_Segment_Inputs
     (Channels : Matrix;
      Weights  : Vector;
      State    : Channel_States;
      Err      : out Error)
   is
      Rows : constant Natural := Channels'Length (1);
      Cols : constant Natural := Channels'Length (2);
   begin
      Err := (Kind => Ok);
      if Rows = 0 then
         Err := Invalid ("channels", "must not be empty");
         return;
      end if;
      if Weights'Length /= Rows or else State'Length < Rows then
         Err := Invalid ("weights", "one weight and one state per channel");
         return;
      end if;
      for W of Weights loop
         Check ("weights", W, Err, Positive => False);
         if Err.Kind = Ok and then W < 0.0 then
            Err := Invalid ("weights", "must not be negative");
         end if;
         if Err.Kind /= Ok then
            return;
         end if;
      end loop;
      if Cols = 0 then
         Err := Invalid ("channels", "must not be empty");
         return;
      end if;
      for V of Channels loop
         if not Finite (V) then
            Err := Invalid ("channels", "each value must be finite");
            return;
         end if;
      end loop;
      for S of State loop
         for P of S loop
            for V of P loop
               if not Finite (V) then
                  Err := Invalid ("state", "must be finite");
                  return;
               end if;
            end loop;
         end loop;
      end loop;
   end Check_Segment_Inputs;

   procedure Segment_Powers
     (Channels    : Matrix;
      Weights     : Vector;
      Sample_Rate : Real;
      State       : in out Channel_States;
      Out_Data    : in out Vector;
      Count       : out Natural;
      Err         : out Error)
   is
      Rows : constant Natural := Channels'Length (1);
      Cols : constant Natural := Channels'Length (2);
      Seg  : Natural;
      N    : Natural;
      Sos  : K_Sections;
      Acc  : Real := 0.0;
      K    : Natural := 0;
      Y    : Real;
      Mean : Result;
   begin
      Count := 0;
      Check_Segment_Inputs (Channels, Weights, State, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Segment_Length (Sample_Rate, Seg, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      N := Cols / Seg;
      if N = 0 then
         Err := No_Value_Error ("fewer samples than one segment of 100 ms");
         return;
      end if;
      if Out_Data'Length < N then
         Err := Invalid ("out", "too short");
         return;
      end if;
      K_Weighting_Design (Sample_Rate, Sos, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N * Seg - 1 loop
         for C in 0 .. Rows - 1 loop
            declare
               Wt : constant Real := Weights (Weights'First + C);
            begin
               if Wt > 0.0 then
                  Step
                    (Sos,
                     State (State'First + C),
                     Channels (Channels'First (1) + C, Channels'First (2) + I),
                     Y);
                  Acc := ((Wt * Y) * Y) + Acc;
               end if;
            end;
         end loop;
         if (I + 1) mod Seg = 0 then
            Mean := Make (Acc / Real (Seg));
            if Mean.Kind /= Ok then
               Err := Mean.Err;
               return;
            end if;
            Out_Data (Out_Data'First + K) := Mean.Value;
            Acc := 0.0;
            K := K + 1;
         end if;
      end loop;
      Count := N;
   end Segment_Powers;

   function Loudness_From_Power (Power : Real) return Result is
      E : Error;
   begin
      Check ("power", Power, E, Positive => False);
      if E.Kind = Ok and then Power < 0.0 then
         E := Invalid ("power", "must not be negative");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      elsif Power <= 0.0 then
         return Failure (No_Value_Error ("silence has no loudness"));
      end if;
      return Make (-0.691 + 10.0 * Log10 (Power));
   end Loudness_From_Power;

   function Loudness_From_Power_U (Power, Power_U : Real) return Result is
      E : Error;
   begin
      Check ("power", Power, E);
      Check ("power_u", Power_U, E, Positive => False);
      if E.Kind = Ok and then Power_U < 0.0 then
         E := Invalid ("power_u", "must not be negative");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make ((10.0 / Fn.Log (10.0)) * (Power_U / Power));
   end Loudness_From_Power_U;

   procedure Windowed_Loudness
     (Segments : Vector;
      Window   : Natural;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error)
   is
      N   : Natural;
      Sum : Real;
      P   : Real;
      V   : Result;
   begin
      Count := 0;
      Err := (Kind => Ok);
      if Window < 1 then
         Err := Invalid ("window", "must be at least 1");
         return;
      end if;
      for S of Segments loop
         Check ("segments", S, Err, Positive => False);
         if Err.Kind = Ok and then S < 0.0 then
            Err := Invalid ("segments", "must not be negative");
         end if;
         if Err.Kind /= Ok then
            return;
         end if;
      end loop;
      if Segments'Length < Window then
         Err := No_Value_Error ("fewer segments than the window");
         return;
      end if;
      N := Segments'Length - Window + 1;
      if Out_Data'Length < N then
         Err := Invalid ("out", "too short");
         return;
      end if;
      for I in 0 .. N - 1 loop
         Sum := 0.0;
         for J in I .. I + Window - 1 loop
            Sum := Sum + Segments (Segments'First + J);
         end loop;
         P := Sum / Real (Window);
         if P <= 0.0 then
            Out_Data (Out_Data'First + I) := Negative_Infinity;
         else
            V := Loudness_From_Power (P);
            if V.Kind /= Ok then
               Err := V.Err;
               return;
            end if;
            Out_Data (Out_Data'First + I) := V.Value;
         end if;
      end loop;
      Count := N;
   end Windowed_Loudness;

   procedure Momentary_Loudness_Series
     (Segments : Vector;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error) is
   begin
      Windowed_Loudness (Segments, Block_Segments, Out_Data, Count, Err);
   end Momentary_Loudness_Series;

   procedure Short_Term_Loudness_Series
     (Segments : Vector;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error) is
   begin
      Windowed_Loudness (Segments, Short_Term_Segments, Out_Data, Count, Err);
   end Short_Term_Loudness_Series;

   function Block_Power (Segments : Vector; J : Natural) return Real is
      Sum : Real := 0.0;
   begin
      for I in J .. J + Block_Segments - 1 loop
         Sum := Sum + Segments (Segments'First + I);
      end loop;
      return Sum / Real (Block_Segments);
   end Block_Power;

   function Integrated_Loudness (Segments : Vector) return Result is
      E        : Error;
      N        : Natural;
      Gate     : constant Real := Absolute_Gate;
      Sum      : Real := 0.0;
      Count    : Natural := 0;
      Relative : Real;
      Z        : Real;
      Mean     : Result;
   begin
      for S of Segments loop
         Check ("segments", S, E, Positive => False);
         if E.Kind = Ok and then S < 0.0 then
            E := Invalid ("segments", "must not be negative");
         end if;
         if E.Kind /= Ok then
            return Failure (E);
         end if;
      end loop;
      if Segments'Length < Block_Segments then
         return Failure (No_Value_Error ("fewer than 4 segments (400 ms)"));
      end if;
      N := Segments'Length - Block_Segments + 1;
      for J in 0 .. N - 1 loop
         Z := Block_Power (Segments, J);
         if Z > Gate then
            Sum := Sum + Z;
            Count := Count + 1;
         end if;
      end loop;
      if Count = 0 then
         return Failure (No_Value_Error ("no block above -70 LKFS"));
      end if;
      Relative := Sum / Real (Count) / 10.0;
      Sum := 0.0;
      Count := 0;
      for J in 0 .. N - 1 loop
         Z := Block_Power (Segments, J);
         if Z > Gate and then Z > Relative then
            Sum := Sum + Z;
            Count := Count + 1;
         end if;
      end loop;
      Mean := Make (Sum / Real (Count));
      if Mean.Kind /= Ok then
         return Mean;
      end if;
      return Loudness_From_Power (Mean.Value);
   end Integrated_Loudness;

   function Programme_Loudness
     (Channels    : Matrix;
      Kind        : Layout;
      Sample_Rate : Real;
      Segments    : in out Vector) return Result
   is
      Weights : Vector (1 .. 6) := [others => 0.0];
      State   : Channel_States (1 .. 6) := [others => [others => [0.0, 0.0]]];
      Count   : Natural;
      E       : Error;
   begin
      if Channels'Length (1) /= Channels_Of (Kind) then
         return
           Failure (Invalid ("channels", "the count differs from the layout"));
      end if;
      Channel_Weights (Kind, Weights, Count, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Segment_Powers
        (Channels,
         Weights (1 .. Count),
         Sample_Rate,
         State,
         Segments,
         Count,
         E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Integrated_Loudness
          (Segments (Segments'First .. Segments'First + Count - 1));
   end Programme_Loudness;

   procedure Meter_Init
     (M : out Meter; Kind : Layout; Sample_Rate : Real; Err : out Error)
   is
      Weights : Vector (1 .. 6) := [others => 0.0];
      Count   : Natural;
   begin
      M := (others => <>);
      Segment_Length (Sample_Rate, M.Seg_Len, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Channel_Weights (Kind, Weights, Count, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      M.Channels := Count;
      for I in 1 .. 6 loop
         M.Weights (I) := Weights (I);
      end loop;
      K_Weighting_Design (Sample_Rate, M.Sos, Err);
   end Meter_Init;

   function Recent (M : Meter; N : Positive) return Real is
      Sum : Real := 0.0;
   begin
      for K in reverse 0 .. N - 1 loop
         Sum :=
           Sum
           + M.Ring
               ((M.Head + Short_Term_Segments - 1 - K)
                mod Short_Term_Segments);
      end loop;
      return Sum / Real (N);
   end Recent;

   procedure Finish_Segment (M : in out Meter; Power : Real) is
      Z   : Real;
      L   : Real;
      Idx : Natural := 0;
      F   : Real;
   begin
      M.Ring (M.Head) := Power;
      M.Head := (M.Head + 1) mod Short_Term_Segments;
      M.Seen := M.Seen + 1;
      if M.Seen < Block_Segments then
         return;
      end if;
      Z := Recent (M, Block_Segments);
      if Z > Absolute_Gate then
         L := -0.691 + 10.0 * Log10 (Z);
         F := Real'Floor ((L + 70.0) * 10.0);
         if F > 0.0 then
            Idx := Natural (Real'Min (F, Real (Bins - 1)));
         end if;
         M.Bin_Count (Idx) := M.Bin_Count (Idx) + 1;
         M.Bin_Power (Idx) := M.Bin_Power (Idx) + Z;
      end if;
   end Finish_Segment;

   procedure Process (M : in out Meter; Pieces : Matrix; Err : out Error) is
      Rows : constant Natural := Pieces'Length (1);
      Size : constant Natural := Pieces'Length (2);
      Y    : Real;
      P    : Result;
   begin
      Err := (Kind => Ok);
      if Rows /= M.Channels then
         Err := Invalid ("channels", "the count differs from the layout");
         return;
      end if;
      for V of Pieces loop
         if not Finite (V) then
            Err := Invalid ("channels", "each value must be finite");
            return;
         end if;
      end loop;
      for I in 0 .. Size - 1 loop
         for C in 1 .. Rows loop
            if M.Weights (C) > 0.0 then
               Step
                 (M.Sos,
                  M.State (C),
                  Pieces (Pieces'First (1) + C - 1, Pieces'First (2) + I),
                  Y);
               M.Acc := ((M.Weights (C) * Y) * Y) + M.Acc;
            end if;
         end loop;
         M.In_Segment := M.In_Segment + 1;
         if M.In_Segment = M.Seg_Len then
            P := Make (M.Acc / Real (M.Seg_Len));
            if P.Kind /= Ok then
               Err := P.Err;
               return;
            end if;
            M.In_Segment := 0;
            M.Acc := 0.0;
            Finish_Segment (M, P.Value);
         end if;
      end loop;
   end Process;

   function Window_Loudness (M : Meter; Window : Positive) return Result is
      P : Real;
   begin
      if M.Seen < Window then
         return Failure (No_Value_Error ("not enough segments yet"));
      end if;
      P := Recent (M, Window);
      if P <= 0.0 then
         return (Kind => Ok, Value => Negative_Infinity);
      end if;
      return Loudness_From_Power (P);
   end Window_Loudness;

   function Momentary (M : Meter) return Result
   is (Window_Loudness (M, Block_Segments));

   function Short_Term (M : Meter) return Result
   is (Window_Loudness (M, Short_Term_Segments));

   procedure Totals
     (M         : Meter;
      Floor     : Real;
      Use_Floor : Boolean;
      Sum       : out Real;
      Count     : out Long_Long_Integer)
   is
      Centre : Real;
   begin
      Sum := 0.0;
      Count := 0;
      for K in 0 .. Bins - 1 loop
         Centre := -70.0 + 0.1 * (Real (K) + 0.5);
         if not Use_Floor or else Centre > Floor then
            Sum := Sum + M.Bin_Power (K);
            Count := Count + M.Bin_Count (K);
         end if;
      end loop;
   end Totals;

   function Integrated (M : Meter) return Result is
      Sum   : Real;
      Count : Long_Long_Integer;
      First : Result;
      Mean  : Result;
   begin
      Totals (M, 0.0, False, Sum, Count);
      if Count = 0 then
         return Failure (No_Value_Error ("no block above -70 LKFS"));
      end if;
      First := Loudness_From_Power (Sum / Real (Count));
      if First.Kind /= Ok then
         return First;
      end if;
      Totals (M, First.Value - 10.0, True, Sum, Count);
      if Count = 0 then
         return Failure (No_Value_Error ("no block above the relative gate"));
      end if;
      Mean := Make (Sum / Real (Count));
      if Mean.Kind /= Ok then
         return Mean;
      end if;
      return Loudness_From_Power (Mean.Value);
   end Integrated;
end Ricemath_Acoustics.Loudness;
