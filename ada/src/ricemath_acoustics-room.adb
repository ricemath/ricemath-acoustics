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
end Ricemath_Acoustics.Room;
