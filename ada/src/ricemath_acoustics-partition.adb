with Ada.Numerics;

package body Ricemath_Acoustics.Partition
  with SPARK_Mode => Off
is
   use Math;
   function Inputs (M, F, Z : Real) return Error;
   function Inputs (M, F, Z : Real) return Error is
      E : Error;
   begin
      Check ("surface_mass", M, E);
      Check ("frequency", F, E);
      Check ("impedance", Z, E);
      return E;
   end Inputs;
   function Mass_Law_Normal
     (Surface_Mass, Frequency, Impedance : Real) return Result
   is
      E    : constant Error := Inputs (Surface_Mass, Frequency, Impedance);
      A, Y : Real;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      A := ((Pi * Frequency) * Surface_Mass) / Impedance;
      if not Finite (A) then
         return Missing;
      end if;
      if A <= 1.0 then
         return Make ((10.0 / Ln10) * Log1p (A * A));
      end if;
      Y := 1.0 / A;
      return Make (20.0 * Fn.Log (A, 10.0) + (10.0 / Ln10) * Log1p (Y * Y));
   exception
      when Constraint_Error =>
         return Missing;
   end Mass_Law_Normal;
   function Mass_Law_Diffuse
     (Surface_Mass, Frequency, Impedance, Limit_Angle : Real) return Result
   is
      E             : Error := Inputs (Surface_Mass, Frequency, Impedance);
      A, X, Y, Q, U : Real;
   begin
      Check ("limit_angle", Limit_Angle, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Limit_Angle > Pi * 0.5 then
         return Failure (Invalid ("limit_angle", "must be at most pi / 2"));
      end if;
      A := ((Pi * Frequency) * Surface_Mass) / Impedance;
      if not Finite (A) then
         return Missing;
      end if;
      X := A * Fn.Sin (Limit_Angle);
      Y := A * Fn.Cos (Limit_Angle);
      Q := X * X;
      if not Finite (Q) then
         return Missing;
      end if;
      if Q < Real'Model_Small then
         return Make (0.0);
      end if;
      U := Q / (1.0 + Y * Y);
      return Make (-10.0 * Fn.Log (Log1p (U) / Q, 10.0));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Mass_Law_Diffuse;
   function Critical_Frequency
     (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Real)
      return Result
   is
      E : Error;
      W : Real;
   begin
      Check ("speed", Speed, E);
      Check ("thickness", Thickness, E);
      Check ("young_modulus", Young_Modulus, E);
      Check ("density", Density, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if not Finite (Poisson_Ratio) or else Poisson_Ratio < 0.0 then
         return
           Failure
             (Invalid ("poisson_ratio", "must be finite and at least 0"));
      elsif Poisson_Ratio >= 1.0 then
         return Failure (Invalid ("poisson_ratio", "must be less than 1"));
      end if;
      W :=
        (12.0 * Density * ((1.0 - Poisson_Ratio) * (1.0 + Poisson_Ratio)))
        / Young_Modulus;
      return Make (((Speed * Speed) / ((2.0 * Pi) * Thickness)) * Fn.Sqrt (W));
   exception
      when Constraint_Error =>
         return Missing;
   end Critical_Frequency;

   K10 : constant Real := Real (10.0 / 2.302585092994046);

   function Pos (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, True, False));

   function Mass_Law_Normal
     (Surface_Mass, Frequency, Impedance : Measured;
      R                                  : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Mass_Law_Normal
          (Surface_Mass.Value, Frequency.Value, Impedance.Value);
      G : U.Gradient (1 .. 3) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            M  : constant Real := Surface_Mass.Value;
            F  : constant Real := Frequency.Value;
            Z  : constant Real := Impedance.Value;
            A  : constant Real := Pi * F * M / Z;
            AA : constant Real := A * A;
            W  : constant Real :=
              (if A <= 1.0 then AA / (1.0 + AA) else 1.0 / (1.0 + 1.0 / AA));
            Gw : constant Real := 2.0 * K10 * W;
         begin
            G := [Gw / M, Gw / F, -Gw / Z];
         end;
      end if;
      return
        Prop.Finish
          (P,
           [Surface_Mass.Value, Frequency.Value, Impedance.Value],
           [Surface_Mass.Std_Dev, Frequency.Std_Dev, Impedance.Std_Dev],
           G,
           R,
           [Pos ("surface_mass"), Pos ("frequency"), Pos ("impedance")]);
   exception
      when Constraint_Error =>
         return Prop.Missing (3);
   end Mass_Law_Normal;

   --  tau of the diffuse field and its derivatives with respect to A = a*a and the angle.
   procedure Diffuse_Tau
     (A2, Theta : Real; Tau, D_A, D_Theta : out Real);
   procedure Diffuse_Tau
     (A2, Theta : Real; Tau, D_A, D_Theta : out Real)
   is
      S  : constant Real := Fn.Sin (Theta);
      C  : constant Real := Fn.Cos (Theta);
      CC : constant Real := C * C;
   begin
      if A2 < 1.0E-3 then
         declare
            D_C                : Real := 0.0;
            Power, Prev, Sign  : Real := 1.0;
         begin
            Tau := 0.0;
            D_A := 0.0;
            Prev := 0.0;
            for N in 1 .. 14 loop
               declare
                  Nf         : constant Real := Real (N);
                  Sn, Dsn, Cj : Real := 0.0;
               begin
                  Cj := 1.0;
                  for J in 0 .. N - 1 loop
                     Sn := Sn + Cj;
                     if J + 1 < N then
                        Dsn := Dsn + Real (J + 1) * Cj;
                     end if;
                     Cj := Cj * CC;
                  end loop;
                  Tau := Tau + Sign * Power * Sn / Nf;
                  D_C := D_C + Sign * Power * Dsn / Nf;
                  if N >= 2 then
                     D_A := D_A + Sign * (Nf - 1.0) * Prev * Sn / Nf;
                  end if;
                  Prev := Power;
                  Power := Power * A2;
                  Sign := -Sign;
               end;
            end loop;
            D_Theta := D_C * (-2.0 * S * C);
         end;
      else
         declare
            Big : constant Real := Log1p (A2 * (S * S) / (1.0 + A2 * CC));
         begin
            Tau := Big / (A2 * S * S);
            D_A := 1.0 / (A2 * (1.0 + A2) * (1.0 + A2 * CC)) - Tau / A2;
            D_Theta := (2.0 * C / S) * (1.0 / (1.0 + A2 * CC) - Tau);
         end;
      end if;
   end Diffuse_Tau;

   function Mass_Law_Diffuse
     (Surface_Mass, Frequency, Impedance, Limit_Angle : Measured;
      R                                               : Matrix :=
        No_Correlation) return Measured_Result
   is
      P  : constant Result :=
        Mass_Law_Diffuse
          (Surface_Mass.Value,
           Frequency.Value,
           Impedance.Value,
           Limit_Angle.Value);
      Vs : constant U.Gradient (1 .. 4) :=
        [Surface_Mass.Value,
         Frequency.Value,
         Impedance.Value,
         Limit_Angle.Value];
      Us : constant U.Gradient (1 .. 4) :=
        [Surface_Mass.Std_Dev,
         Frequency.Std_Dev,
         Impedance.Std_Dev,
         Limit_Angle.Std_Dev];
      L  : constant U.Limits (1 .. 4) :=
        [Pos ("surface_mass"),
         Pos ("frequency"),
         Pos ("impedance"),
         U.Bound ("limit_angle", 0.0, Pi * 0.5, True, True)];
      G  : U.Gradient (1 .. 4) := [others => 0.0];
      M  : constant Real := Surface_Mass.Value;
      F  : constant Real := Frequency.Value;
      Z  : constant Real := Impedance.Value;
      Th : constant Real := Limit_Angle.Value;
      A  : Real := 0.0;
      A2 : Real := 0.0;
   begin
      if P.Kind /= Ok then
         return Prop.Finish (P, Vs, Us, G, R, L);
      end if;
      A := Pi * F * M / Z;
      A2 := A * A;
      declare
         Tau, D_A2, D_Th : Real;
      begin
         Diffuse_Tau (A2, Th, Tau, D_A2, D_Th);
         declare
            Dl_Da2 : constant Real := -K10 / Tau * D_A2;
            Dl_Dth : constant Real := -K10 / Tau * D_Th;
         begin
            G :=
              [Dl_Da2 * 2.0 * A2 / M,
               Dl_Da2 * 2.0 * A2 / F,
               -Dl_Da2 * 2.0 * A2 / Z,
               Dl_Dth];
         end;
      end;
      declare
         Out_P : constant Measured_Result := Prop.Finish (P, Vs, Us, G, R, L);
         S     : constant Real := Fn.Sin (Th);
         Q     : constant Real := A2 * S * S;
         Qg    : constant U.Gradient (1 .. 4) :=
           [2.0 * Q / M,
            2.0 * Q / F,
            -2.0 * Q / Z,
            2.0 * A2 * S * Fn.Cos (Th)];
         Sd_Q  : Real;
         Y     : Real;
      begin
         if Out_P.Std_Dev <= 0.0 then
            return Out_P;
         end if;
         Sd_Q := U.Combine (Qg, Us, R);
         if Q >= Real'Model_Small and then Q > 2.0 * Sd_Q then
            return Out_P;
         end if;
         --  At the seam the loss of the formula is the loss for theta -> 0: 10 log10(1 + y^2).
         Y := A * Fn.Cos (Th);
         return
           Prop.Corner_Or_Jump (Out_P, K10 * Log1p (Y * Y), "limit_angle");
      end;
   exception
      when Constraint_Error =>
         return Prop.Missing (4);
   end Mass_Law_Diffuse;

   function Critical_Frequency
     (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Measured;
      R                                                        : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Critical_Frequency
          (Speed.Value,
           Thickness.Value,
           Young_Modulus.Value,
           Density.Value,
           Poisson_Ratio.Value);
      G : U.Gradient (1 .. 5) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Fc : constant Real := P.Value;
            Nu : constant Real := Poisson_Ratio.Value;
         begin
            G :=
              [2.0 * Fc / Speed.Value,
               -Fc / Thickness.Value,
               -0.5 * Fc / Young_Modulus.Value,
               0.5 * Fc / Density.Value,
               -Fc * Nu / ((1.0 - Nu) * (1.0 + Nu))];
         end;
      end if;
      return
        Prop.Finish
          (P,
           [Speed.Value,
            Thickness.Value,
            Young_Modulus.Value,
            Density.Value,
            Poisson_Ratio.Value],
           [Speed.Std_Dev,
            Thickness.Std_Dev,
            Young_Modulus.Std_Dev,
            Density.Std_Dev,
            Poisson_Ratio.Std_Dev],
           G,
           R,
           [Pos ("speed"),
            Pos ("thickness"),
            Pos ("young_modulus"),
            Pos ("density"),
            U.Bound ("poisson_ratio", 0.0, 1.0, True, True)]);
   exception
      when Constraint_Error =>
         return Prop.Missing (5);
   end Critical_Frequency;
end Ricemath_Acoustics.Partition;
