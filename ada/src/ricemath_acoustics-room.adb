with Ada.Numerics;

package body Ricemath_Acoustics.Room
  with SPARK_Mode => Off
is
   use Math;
   C64_K  : constant Long_Float := 55.262_042_231_857_095;
   C64_43 : constant Long_Float := 4.0 / 3.0;
   K      : constant Real := Real (C64_K);
   use type Interfaces.Unsigned_32;

   procedure Nonneg (Name : String; X : Real; E : in out Error);
   procedure Coefficient (Name : String; X : Real; E : in out Error);
   function Expm1 (X : Real) return Real;
   function Surfaces (Areas, Coefficients : Vector) return Error;
   function Time (Volume, Area, Speed, Attenuation : Real) return Result;
   function Target_Term
     (Volume, Time, Speed, Attenuation : Real; E : in out Error) return Real;
   function Mode_Component (Length, Speed : Real; Order : Natural) return Real;
   function Modal_Error
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Error;

   procedure Nonneg (Name : String; X : Real; E : in out Error) is
   begin
      if E.Kind = Ok and then (not Finite (X) or else X < 0.0) then
         E := Invalid (Name, "must be finite and at least 0");
      end if;
   end Nonneg;

   procedure Coefficient (Name : String; X : Real; E : in out Error) is
   begin
      if E.Kind = Ok and then (not Finite (X) or else X < 0.0 or else X > 1.0)
      then
         E := Invalid (Name, "must be finite and in [0, 1]");
      end if;
   end Coefficient;

   function Expm1 (X : Real) return Real is
      Y : constant Real := Fn.Exp (X);
   begin
      if Y = 1.0 then
         return X;
      elsif Y - 1.0 = -1.0 then
         return -1.0;
      else
         return (Y - 1.0) * (X / Fn.Log (Y));
      end if;
   end Expm1;

   function Surfaces (Areas, Coefficients : Vector) return Error is
      E : Error := Slice_Error ("areas", Areas);
   begin
      for A of Areas loop
         Nonneg ("areas", A, E);
      end loop;
      if E.Kind /= Ok then
         return E;
      end if;
      E := Slice_Error ("coefficients", Coefficients);
      if E.Kind = Ok and then Coefficients'Length /= Areas'Length then
         E := Invalid ("coefficients", "must have the length of areas");
      end if;
      for C of Coefficients loop
         Coefficient ("coefficients", C, E);
      end loop;
      return E;
   end Surfaces;

   function Time (Volume, Area, Speed, Attenuation : Real) return Result is
      Denominator : constant Real :=
        Speed * (Area + (4.0 * Attenuation) * Volume);
   begin
      if Denominator <= 0.0 then
         return
           Failure
             (No_Value_Error
                ("no absorption gives an infinite reverberation time"));
      end if;
      return Make ((K * Volume) / Denominator);
   end Time;

   function Absorption_Area (Areas, Coefficients : Vector) return Result is
      E     : constant Error := Surfaces (Areas, Coefficients);
      Total : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for I in Areas'Range loop
         Total :=
           Total
           + Areas (I) * Coefficients (Coefficients'First + I - Areas'First);
      end loop;
      return Make (Total);
   end Absorption_Area;

   function Mean_Absorption_Coefficient
     (Areas, Coefficients : Vector) return Result
   is
      E               : constant Error := Surfaces (Areas, Coefficients);
      Absorbed, Total : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for I in Areas'Range loop
         Absorbed :=
           Absorbed
           + Areas (I) * Coefficients (Coefficients'First + I - Areas'First);
         Total := Total + Areas (I);
      end loop;
      if Total <= 0.0 then
         return Failure (No_Value_Error ("the total surface area is zero"));
      end if;
      return Make (Absorbed / Total);
   end Mean_Absorption_Coefficient;

   function Sabine_Reverberation_Time
     (Volume, Absorption_Area, Speed, Attenuation : Real) return Result
   is
      E : Error;
   begin
      Check ("volume", Volume, E);
      Nonneg ("absorption_area", Absorption_Area, E);
      Check ("speed", Speed, E);
      Nonneg ("attenuation", Attenuation, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Time (Volume, Absorption_Area, Speed, Attenuation);
   exception
      when Constraint_Error =>
         return Missing;
   end Sabine_Reverberation_Time;

   function Eyring_Reverberation_Time
     (Volume, Surface_Area, Mean_Coefficient, Speed, Attenuation : Real)
      return Result
   is
      E : Error;
   begin
      Check ("volume", Volume, E);
      Check ("surface_area", Surface_Area, E);
      Coefficient ("mean_coefficient", Mean_Coefficient, E);
      Check ("speed", Speed, E);
      Nonneg ("attenuation", Attenuation, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Mean_Coefficient = 1.0 then
         --  Infinite equivalent area: the time is 0, as in Rust.
         return Make (0.0);
      end if;
      return
        Time
          (Volume,
           (-Surface_Area) * Log1p (-Mean_Coefficient),
           Speed,
           Attenuation);
   exception
      when Constraint_Error =>
         return Missing;
   end Eyring_Reverberation_Time;

   --  The decay term of the inverse formulas; sets E when air alone is too much.
   function Target_Term
     (Volume, Time, Speed, Attenuation : Real; E : in out Error) return Real
   is
      Q : constant Real :=
        (K * Volume) / (Speed * Time) - (4.0 * Attenuation) * Volume;
   begin
      if Q < 0.0 then
         E :=
           No_Value_Error
             ("air absorption alone gives a shorter reverberation time than the target");
      end if;
      return Q;
   end Target_Term;

   function Sabine_Absorption_Area
     (Volume, Reverberation_Time, Speed, Attenuation : Real) return Result
   is
      E : Error;
      Q : Real;
   begin
      Check ("volume", Volume, E);
      Check ("reverberation_time", Reverberation_Time, E);
      Check ("speed", Speed, E);
      Nonneg ("attenuation", Attenuation, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Q := Target_Term (Volume, Reverberation_Time, Speed, Attenuation, E);
      return (if E.Kind /= Ok then Failure (E) else Make (Q));
   exception
      when Constraint_Error =>
         return Missing;
   end Sabine_Absorption_Area;

   function Eyring_Mean_Coefficient
     (Volume, Surface_Area, Reverberation_Time, Speed, Attenuation : Real)
      return Result
   is
      E : Error;
      Q : Real;
   begin
      Check ("volume", Volume, E);
      Check ("surface_area", Surface_Area, E);
      Check ("reverberation_time", Reverberation_Time, E);
      Check ("speed", Speed, E);
      Nonneg ("attenuation", Attenuation, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Q := Target_Term (Volume, Reverberation_Time, Speed, Attenuation, E);
      return
        (if E.Kind /= Ok
         then Failure (E)
         else Make (-Expm1 (-Q / Surface_Area)));
   exception
      when Constraint_Error =>
         return Missing;
   end Eyring_Mean_Coefficient;

   function Millington_Reverberation_Time
     (Volume : Real; Areas, Coefficients : Vector; Speed, Attenuation : Real)
      return Result
   is
      E        : Error;
      Area     : Real := 0.0;
      Infinite : Boolean := False;
   begin
      Check ("volume", Volume, E);
      if E.Kind = Ok then
         E := Surfaces (Areas, Coefficients);
      end if;
      Check ("speed", Speed, E);
      Nonneg ("attenuation", Attenuation, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for I in Areas'Range loop
         if Coefficients (Coefficients'First + I - Areas'First) = 1.0 then
            --  Rust: 0 * infinity is NaN (no value); else the area is infinite.
            if Areas (I) = 0.0 then
               return Missing;
            end if;
            Infinite := True;
         elsif not Infinite then
            Area :=
              Area
              + (-Areas (I))
                * Log1p (-Coefficients (Coefficients'First + I - Areas'First));
         end if;
      end loop;
      if Infinite then
         return Make (0.0);
      end if;
      return Time (Volume, Area, Speed, Attenuation);
   exception
      when Constraint_Error =>
         return Missing;
   end Millington_Reverberation_Time;

   function Room_Constant
     (Absorption_Area, Mean_Coefficient : Real) return Result
   is
      E : Error;
   begin
      Check ("absorption_area", Absorption_Area, E);
      Coefficient ("mean_coefficient", Mean_Coefficient, E);
      if E.Kind = Ok and then Mean_Coefficient >= 1.0 then
         E := Invalid ("mean_coefficient", "must be less than 1");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make (Absorption_Area / (1.0 - Mean_Coefficient));
   exception
      when Constraint_Error =>
         return Missing;
   end Room_Constant;

   function Critical_Distance (Directivity, Room_Constant : Real) return Result
   is
      E : Error;
   begin
      Check ("directivity", Directivity, E);
      Check ("room_constant", Room_Constant, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Make
          ((Fn.Sqrt (Directivity) / (4.0 * Fn.Sqrt (Pi)))
           * Fn.Sqrt (Room_Constant));
   exception
      when Constraint_Error =>
         return Missing;
   end Critical_Distance;

   function Direct_Reverberant_Level
     (Power_Level, Directivity, Distance, Room_Constant : Real) return Result
   is
      E                     : Error;
      Direct, Diffuse, High : Real;
   begin
      Check ("power_level", Power_Level, E);
      Check ("directivity", Directivity, E);
      Check ("distance", Distance, E);
      Check ("room_constant", Room_Constant, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Direct :=
        Fn.Log (Directivity)
        - Fn.Log (4.0)
        - Fn.Log (Pi)
        - 2.0 * Fn.Log (Distance);
      Diffuse := Fn.Log (4.0) - Fn.Log (Room_Constant);
      High := Real'Max (Direct, Diffuse);
      return
        Make
          (Power_Level
           + (10.0 / Ln10)
             * (High + Log1p (Fn.Exp (Real'Min (Direct, Diffuse) - High))));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Direct_Reverberant_Level;

   function Schroeder_Frequency
     (Reverberation_Time, Volume, Speed : Real) return Result
   is
      E : Error;
      R : Real;
   begin
      Check ("reverberation_time", Reverberation_Time, E);
      Check ("volume", Volume, E);
      Check ("speed", Speed, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      begin
         R :=
           Speed
           * Fn.Sqrt (Speed)
           * Fn.Sqrt (Reverberation_Time)
           / Fn.Sqrt (Volume)
           / (2.0 * Fn.Sqrt (Ln10));
         if Finite (R) and then R > 0.0 then
            return Make (R);
         end if;
      exception
         when Constraint_Error =>
            null;
      end;
      return
        Make
          (Fn.Exp
             ((3.0
               * Fn.Log (Speed)
               + Fn.Log (Reverberation_Time)
               - Fn.Log (Volume)
               - Fn.Log (4.0 * Ln10))
              * 0.5));
   exception
      when Constraint_Error =>
         return Missing;
   end Schroeder_Frequency;

   function Mode_Component (Length, Speed : Real; Order : Natural) return Real
   is
      O : constant Real := Real (Order);
      C : Real := 0.0;
   begin
      begin
         C := (Speed / Length) * (O * 0.5);
      exception
         when Constraint_Error =>
            C := 0.0;  --  an overflow takes the log-domain path below
      end;
      if not Finite (C) or else C <= 0.0 then
         C :=
           Fn.Exp
             (Fn.Log (Speed) - Fn.Log (Length) + Fn.Log (O) - Fn.Log (2.0));
      end if;
      return C;
   end Mode_Component;

   function Rectangular_Mode_Frequency
     (Lengths : Triple; Order : Orders; Speed : Real) return Result
   is
      E          : Error;
      Components : Triple := [others => 0.0];
      Scale, Sum : Real := 0.0;
   begin
      for L of Lengths loop
         Check ("lengths", L, E);
      end loop;
      Check ("speed", Speed, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Order = [0, 0, 0] then
         return Failure (No_Value_Error ("the zero order is not a mode"));
      end if;
      for I in Triple'Range loop
         if Order (I) > 0 then
            Components (I) :=
              Mode_Component (Lengths (I), Speed, Natural (Order (I)));
         end if;
         Scale := Real'Max (Scale, Components (I));
      end loop;
      if Scale <= 0.0 then
         return Make (0.0);
      end if;
      for C of Components loop
         Sum := Sum + (C / Scale) * (C / Scale);
      end loop;
      return Make (Scale * Fn.Sqrt (Sum));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Rectangular_Mode_Frequency;

   function Modal_Error
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Error
   is
      E : Error;
   begin
      Check ("volume", Volume, E);
      Check ("area", Area, E);
      Check ("edge_length", Edge_Length, E);
      Nonneg ("frequency", Frequency, E);
      Check ("speed", Speed, E);
      return E;
   end Modal_Error;

   function Mode_Count
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result
   is
      E : constant Error :=
        Modal_Error (Volume, Area, Edge_Length, Frequency, Speed);
      Q : constant Real := Frequency / Speed;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Make
          (Q
           * ((Real (C64_43) * Pi * Volume * Q + Pi * Area / 4.0)
              * Q
              + Edge_Length / 8.0));
   exception
      when Constraint_Error =>
         return Missing;
   end Mode_Count;

   function Modal_Density
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result
   is
      E : constant Error :=
        Modal_Error (Volume, Area, Edge_Length, Frequency, Speed);
      Q : constant Real := Frequency / Speed;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Make
          (((4.0 * Pi * Volume * Q + Pi * Area * 0.5) * Q + Edge_Length / 8.0)
           / Speed);
   exception
      when Constraint_Error =>
         return Missing;
   end Modal_Density;

   function Mean_Free_Path (Volume, Area : Real) return Result is
      E : Error;
   begin
      Check ("volume", Volume, E);
      Check ("area", Area, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make ((Volume / Area) * 4.0);
   exception
      when Constraint_Error =>
         return Missing;
   end Mean_Free_Path;

   function Fitzroy_Reverberation_Time
     (Volume : Real; Areas, Coefficients : Triple; Speed : Real) return Result
   is
      E          : Error;
      Total, Sum : Real := 0.0;
   begin
      Check ("volume", Volume, E);
      for A of Areas loop
         Check ("areas", A, E);
      end loop;
      for C of Coefficients loop
         Coefficient ("coefficients", C, E);
         Check ("coefficients", C, E);
      end loop;
      Check ("speed", Speed, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for A of Areas loop
         Total := Total + A;
      end loop;
      if not Finite (Total) then
         return Missing;
      end if;
      for I in Triple'Range loop
         if Coefficients (I) < 1.0 then
            Sum := Sum + (Areas (I) / Total) / (-Log1p (-Coefficients (I)));
         end if;
      end loop;
      return Make ((24.0 * Ln10 / Speed) * (Volume / Total) * Sum);
   exception
      when Constraint_Error =>
         return Missing;
   end Fitzroy_Reverberation_Time;

   --  Measured overloads. The value is the plain result; the gradient is analytic.
   function Image (M : Measured_Result) return String is
   begin
      if M.Kind /= Ok then
         return Display (M.Err);
      end if;
      declare
         Base : constant String :=
           Real'Image (M.Value) & " +/- " & Real'Image (M.Std_Dev);
         Text : constant String := U.Image (M.Note);
      begin
         return
           (if Text = "" then Base else Base & " (warning: " & Text & ")");
      end;
   end Image;

   function Finish
     (Plain : Result; Values, Us, G : U.Gradient; R : Matrix; L : U.Limits)
      return Measured_Result;
   function Finish
     (Plain : Result; Values, Us, G : U.Gradient; R : Matrix; L : U.Limits)
      return Measured_Result is
   begin
      if Plain.Kind /= Ok then
         return
           (if Plain.Kind = Invalid_Input
            then (Kind => Invalid_Input, N => G'Length, Err => Plain.Err)
            else (Kind => No_Value, N => G'Length, Err => Plain.Err));
      end if;
      for I in Us'Range loop
         U.Check_Std_Dev (Image (L (I).Name), Us (I));
      end loop;
      U.Check_Correlation (R, Us'Length);
      for I in G'Range loop
         if not Finite (G (I)) then
            raise U.Unavailable_Output
              with "unavailable: the derivative is not finite at this point";
         end if;
      end loop;
      return
        (Kind     => Ok,
         N        => G'Length,
         Value    => Plain.Value,
         Std_Dev  => U.Combine (G, Us, R),
         Gradient => G,
         Note     => U.Near_Limit_Note (Values, Us, L));
   end Finish;

   function Pos (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, True, False));
   function Coef (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 1.0, True, True));

   function Sabine_Reverberation_Time
     (Volume, Absorption_Area, Speed, Attenuation : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Sabine_Reverberation_Time
          (Volume.Value,
           Absorption_Area.Value,
           Speed.Value,
           Attenuation.Value);
      G : U.Gradient (1 .. 4) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            V : constant Real := Volume.Value;
            A : constant Real := Absorption_Area.Value;
            C : constant Real := Speed.Value;
            M : constant Real := Attenuation.Value;
            D : constant Real := A + 4.0 * M * V;
         begin
            G :=
              [K * A / (C * D * D),
               -(K * V) / (C * D * D),
               -P.Value / C,
               -4.0 * V * P.Value / D];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Absorption_Area.Value,
            Speed.Value,
            Attenuation.Value],
           [Volume.Std_Dev,
            Absorption_Area.Std_Dev,
            Speed.Std_Dev,
            Attenuation.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            U.Bound ("absorption_area", 0.0, 0.0, True, False),
            Pos ("speed"),
            U.Bound ("attenuation", 0.0, 0.0, True, False)]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("absorption_area"),
               Pos ("speed"),
               Pos ("attenuation")]);
   end Sabine_Reverberation_Time;

   function Eyring_Reverberation_Time
     (Volume, Surface_Area, Mean_Coefficient, Speed, Attenuation : Measured;
      R                                                          : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Eyring_Reverberation_Time
          (Volume.Value,
           Surface_Area.Value,
           Mean_Coefficient.Value,
           Speed.Value,
           Attenuation.Value);
      G : U.Gradient (1 .. 5) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            V  : constant Real := Volume.Value;
            S  : constant Real := Surface_Area.Value;
            Al : constant Real := Mean_Coefficient.Value;
            C  : constant Real := Speed.Value;
            M  : constant Real := Attenuation.Value;
            L  : constant Real := -Log1p (-Al);
            D  : constant Real := S * L + 4.0 * M * V;
            T  : constant Real := P.Value;
         begin
            G :=
              [(K / (C * D)) * (1.0 - 4.0 * M * V / D),
               -T * L / D,
               -T / D * S / (1.0 - Al),
               -T / C,
               -4.0 * V * T / D];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Surface_Area.Value,
            Mean_Coefficient.Value,
            Speed.Value,
            Attenuation.Value],
           [Volume.Std_Dev,
            Surface_Area.Std_Dev,
            Mean_Coefficient.Std_Dev,
            Speed.Std_Dev,
            Attenuation.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            Pos ("surface_area"),
            Coef ("mean_coefficient"),
            Pos ("speed"),
            Pos ("attenuation")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("surface_area"),
               Coef ("mean_coefficient"),
               Pos ("speed"),
               Pos ("attenuation")]);
   end Eyring_Reverberation_Time;

   function Sabine_Absorption_Area
     (Volume, Reverberation_Time, Speed, Attenuation : Measured;
      R                                              : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Sabine_Absorption_Area
          (Volume.Value,
           Reverberation_Time.Value,
           Speed.Value,
           Attenuation.Value);
      G : U.Gradient (1 .. 4) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            V : constant Real := Volume.Value;
            T : constant Real := Reverberation_Time.Value;
            C : constant Real := Speed.Value;
            M : constant Real := Attenuation.Value;
         begin
            G :=
              [K / (C * T) - 4.0 * M,
               -(K * V) / (C * T * T),
               -(K * V) / (C * C * T),
               -4.0 * V];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Reverberation_Time.Value,
            Speed.Value,
            Attenuation.Value],
           [Volume.Std_Dev,
            Reverberation_Time.Std_Dev,
            Speed.Std_Dev,
            Attenuation.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            Pos ("reverberation_time"),
            Pos ("speed"),
            U.Bound ("attenuation", 0.0, 0.0, True, False)]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("reverberation_time"),
               Pos ("speed"),
               Pos ("attenuation")]);
   end Sabine_Absorption_Area;

   function Eyring_Mean_Coefficient
     (Volume, Surface_Area, Reverberation_Time, Speed, Attenuation : Measured;
      R                                                            : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Eyring_Mean_Coefficient
          (Volume.Value,
           Surface_Area.Value,
           Reverberation_Time.Value,
           Speed.Value,
           Attenuation.Value);
      G : U.Gradient (1 .. 5) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            V : constant Real := Volume.Value;
            S : constant Real := Surface_Area.Value;
            T : constant Real := Reverberation_Time.Value;
            C : constant Real := Speed.Value;
            M : constant Real := Attenuation.Value;
            X : constant Real := K * V / (C * T) - 4.0 * M * V;
            Q : constant Real := (1.0 - P.Value) / S;
         begin
            G :=
              [Q * (K / (C * T) - 4.0 * M),
               -Q * X / S,
               -Q * K * V / (C * T * T),
               -Q * K * V / (C * C * T),
               -Q * 4.0 * V];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Surface_Area.Value,
            Reverberation_Time.Value,
            Speed.Value,
            Attenuation.Value],
           [Volume.Std_Dev,
            Surface_Area.Std_Dev,
            Reverberation_Time.Std_Dev,
            Speed.Std_Dev,
            Attenuation.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            Pos ("surface_area"),
            Pos ("reverberation_time"),
            Pos ("speed"),
            U.Bound ("attenuation", 0.0, 0.0, True, False)]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("surface_area"),
               Pos ("reverberation_time"),
               Pos ("speed"),
               Pos ("attenuation")]);
   end Eyring_Mean_Coefficient;

   function Room_Constant
     (Absorption_Area, Mean_Coefficient : Measured;
      R                                 : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Room_Constant (Absorption_Area.Value, Mean_Coefficient.Value);
      G : U.Gradient (1 .. 2) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Q : constant Real := 1.0 - Mean_Coefficient.Value;
         begin
            G := [1.0 / Q, Absorption_Area.Value / (Q * Q)];
         end;
      end if;
      return
        Finish
          (P,
           [Absorption_Area.Value, Mean_Coefficient.Value],
           [Absorption_Area.Std_Dev, Mean_Coefficient.Std_Dev],
           G,
           R,
           [Pos ("absorption_area"), Coef ("mean_coefficient")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0],
              [0.0, 0.0],
              [0.0, 0.0],
              R,
              [Pos ("absorption_area"), Coef ("mean_coefficient")]);
   end Room_Constant;

   function Critical_Distance
     (Directivity, Room_Constant : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Critical_Distance (Directivity.Value, Room_Constant.Value);
      G : U.Gradient (1 .. 2) := [others => 0.0];
   begin
      if P.Kind = Ok then
         G :=
           [P.Value / (2.0 * Directivity.Value),
            P.Value / (2.0 * Room_Constant.Value)];
      end if;
      return
        Finish
          (P,
           [Directivity.Value, Room_Constant.Value],
           [Directivity.Std_Dev, Room_Constant.Std_Dev],
           G,
           R,
           [Pos ("directivity"), Pos ("room_constant")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0],
              [0.0, 0.0],
              [0.0, 0.0],
              R,
              [Pos ("directivity"), Pos ("room_constant")]);
   end Critical_Distance;

   function Schroeder_Frequency
     (Reverberation_Time, Volume, Speed : Measured;
      R                                 : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Schroeder_Frequency
          (Reverberation_Time.Value, Volume.Value, Speed.Value);
      G : U.Gradient (1 .. 3) := [others => 0.0];
   begin
      if P.Kind = Ok then
         G :=
           [P.Value / (2.0 * Reverberation_Time.Value),
            -P.Value / (2.0 * Volume.Value),
            1.5 * P.Value / Speed.Value];
      end if;
      return
        Finish
          (P,
           [Reverberation_Time.Value, Volume.Value, Speed.Value],
           [Reverberation_Time.Std_Dev, Volume.Std_Dev, Speed.Std_Dev],
           G,
           R,
           [Pos ("reverberation_time"), Pos ("volume"), Pos ("speed")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0],
              R,
              [Pos ("reverberation_time"), Pos ("volume"), Pos ("speed")]);
   end Schroeder_Frequency;

   function Mean_Free_Path
     (Volume, Area : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result := Mean_Free_Path (Volume.Value, Area.Value);
      G : U.Gradient (1 .. 2) := [others => 0.0];
   begin
      if P.Kind = Ok then
         G :=
           [4.0 / Area.Value, -4.0 * Volume.Value / (Area.Value * Area.Value)];
      end if;
      return
        Finish
          (P,
           [Volume.Value, Area.Value],
           [Volume.Std_Dev, Area.Std_Dev],
           G,
           R,
           [Pos ("volume"), Pos ("area")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0],
              [0.0, 0.0],
              [0.0, 0.0],
              R,
              [Pos ("volume"), Pos ("area")]);
   end Mean_Free_Path;

   function Direct_Reverberant_Level
     (Power_Level, Directivity, Distance, Room_Constant : Measured;
      R                                                 : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Direct_Reverberant_Level
          (Power_Level.Value,
           Directivity.Value,
           Distance.Value,
           Room_Constant.Value);
      G : U.Gradient (1 .. 4) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Q : constant Real := Directivity.Value;
            D : constant Real := Distance.Value;
            A : constant Real := Q / (4.0 * Pi * D * D);
            B : constant Real := 4.0 / Room_Constant.Value;
            F : constant Real := (10.0 / Ln10) / (A + B);
         begin
            G :=
              [1.0, F * A / Q, -2.0 * F * A / D, -F * B / Room_Constant.Value];
         end;
      end if;
      return
        Finish
          (P,
           [Power_Level.Value,
            Directivity.Value,
            Distance.Value,
            Room_Constant.Value],
           [Power_Level.Std_Dev,
            Directivity.Std_Dev,
            Distance.Std_Dev,
            Room_Constant.Std_Dev],
           G,
           R,
           [Pos ("power_level"),
            Pos ("directivity"),
            Pos ("distance"),
            Pos ("room_constant")]);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("power_level"),
               Pos ("directivity"),
               Pos ("distance"),
               Pos ("room_constant")]);
   end Direct_Reverberant_Level;

   function Mode_Count
     (Volume, Area, Edge_Length, Frequency, Speed : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Mode_Count
          (Volume.Value,
           Area.Value,
           Edge_Length.Value,
           Frequency.Value,
           Speed.Value);
      G : U.Gradient (1 .. 5) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Q   : constant Real := Frequency.Value / Speed.Value;
            C64 : constant Real := Real (C64_43) * 1.0;
            Dn  : constant Real :=
              ((4.0 * Pi * Volume.Value * Q + Pi * Area.Value * 0.5)
               * Q
               + Edge_Length.Value / 8.0)
              / Speed.Value;
         begin
            G :=
              [C64 * Pi * Q * Q * Q,
               Pi * Q * Q / 4.0,
               Q / 8.0,
               Dn,
               -Dn * Frequency.Value / Speed.Value];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Area.Value,
            Edge_Length.Value,
            Frequency.Value,
            Speed.Value],
           [Volume.Std_Dev,
            Area.Std_Dev,
            Edge_Length.Std_Dev,
            Frequency.Std_Dev,
            Speed.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            Pos ("area"),
            Pos ("edge_length"),
            U.Bound ("frequency", 0.0, 0.0, True, False),
            Pos ("speed")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("area"),
               Pos ("edge_length"),
               Pos ("frequency"),
               Pos ("speed")]);
   end Mode_Count;

   function Modal_Density
     (Volume, Area, Edge_Length, Frequency, Speed : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Modal_Density
          (Volume.Value,
           Area.Value,
           Edge_Length.Value,
           Frequency.Value,
           Speed.Value);
      G : U.Gradient (1 .. 5) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Q : constant Real := Frequency.Value / Speed.Value;
         begin
            G :=
              [4.0 * Pi * Q * Q / Speed.Value,
               Pi * Q / (2.0 * Speed.Value),
               1.0 / (8.0 * Speed.Value),
               (8.0 * Pi * Volume.Value * Q + Pi * Area.Value / 2.0)
               / (Speed.Value * Speed.Value),
               -P.Value / Speed.Value
               - Q
                 / Speed.Value
                 * (8.0 * Pi * Volume.Value * Q + Pi * Area.Value / 2.0)
                 / Speed.Value];
         end;
      end if;
      return
        Finish
          (P,
           [Volume.Value,
            Area.Value,
            Edge_Length.Value,
            Frequency.Value,
            Speed.Value],
           [Volume.Std_Dev,
            Area.Std_Dev,
            Edge_Length.Std_Dev,
            Frequency.Std_Dev,
            Speed.Std_Dev],
           G,
           R,
           [Pos ("volume"),
            Pos ("area"),
            Pos ("edge_length"),
            U.Bound ("frequency", 0.0, 0.0, True, False),
            Pos ("speed")]);
   exception
      when Constraint_Error =>
         return
           Finish
             (Missing,
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              [0.0, 0.0, 0.0, 0.0, 0.0],
              R,
              [Pos ("volume"),
               Pos ("area"),
               Pos ("edge_length"),
               Pos ("frequency"),
               Pos ("speed")]);
   end Modal_Density;
end Ricemath_Acoustics.Room;
