with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Acoustics.Air;

package body Air_Tests is
   use Ricemath_Acoustics;
   use Ada.Strings.Unbounded;

   package A is new Ricemath_Acoustics.Air (Real);
   package G is new Ricemath_Acoustics.Generic_Types (Real);

   function Field (Row : Fixture_Reader.Fields_Vectors.Vector; C : Natural) return String
   is (To_String (Row (C)));

   type Args is array (1 .. 3) of Real;

   procedure Split (S : String; V : out Args; N : out Natural) is
      Start : Positive := S'First;
      X     : Long_Float;
      P     : Boolean;
   begin
      N := 0;
      V := [others => 0.0];
      if S = "-" then
         --  The humid fixtures omit invalid arguments; use the Rust test's fallback.
         V := [200.0, 50_000.0, -0.01];
         return;
      end if;
      for I in S'First .. S'Last + 1 loop
         if I = S'Last + 1 or else S (I) = ';' then
            Fixture_Reader.Parse (S (Start .. I - 1), X, P);
            N := N + 1;
            V (N) := Real (X);
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Call (Name : String; V : Args) return A.Result is
   begin
      if Name = "speed_of_sound_air" then
         return A.Speed_Of_Sound_Air (V (1));
      elsif Name = "air_density" then
         return A.Air_Density (V (1), V (2));
      elsif Name = "characteristic_impedance_air" then
         return A.Characteristic_Impedance_Air (V (1), V (2));
      elsif Name = "molar_mass_humid_air" then
         return A.Molar_Mass_Humid_Air (V (1));
      elsif Name = "heat_capacity_ratio_humid_air" then
         return A.Heat_Capacity_Ratio_Humid_Air (V (1));
      elsif Name = "speed_of_sound_humid_air" then
         return A.Speed_Of_Sound_Humid_Air (V (1), V (2));
      elsif Name = "humid_air_density" then
         return A.Humid_Air_Density (V (1), V (2), V (3));
      else
         return A.Wavelength (V (1), V (2));
      end if;
   end Call;

   function Ours (Name : String) return Boolean
   is (Name in "speed_of_sound_air" | "air_density"
       | "characteristic_impedance_air" | "wavelength"
       | "molar_mass_humid_air" | "heat_capacity_ratio_humid_air"
       | "speed_of_sound_humid_air" | "humid_air_density");

   function Replay return Natural is
      Tab   : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      Cf    : constant Natural := Fixture_Reader.Col (Tab, "function");
      Ca    : constant Natural := Fixture_Reader.Col (Tab, "args");
      Ce    : constant Natural := Fixture_Reader.Col (Tab, "error");
      Co    : constant Natural := Fixture_Reader.Col (Tab, "o");
      Cs    : constant Natural := Fixture_Reader.Col (Tab, "scale");
      Ck    : constant Natural := Fixture_Reader.Col (Tab, "k");
      Cx    : constant Natural := Fixture_Reader.Col (Tab, "x");
      Count : Natural := 0;
      procedure Check_Row (Row : Fixture_Reader.Fields_Vectors.Vector) is
      begin
         declare
            Name : constant String := Field (Row, Cf);
            Want : constant String := Field (Row, Ce);
            V    : Args;
            N    : Natural;
         begin
            if Ours (Name) then
               Split (Field (Row, Ca), V, N);
               if Field (Row, Ca) = "-" then
                  if Name in "molar_mass_humid_air" | "heat_capacity_ratio_humid_air" then
                     V (1) := -0.01;
                  elsif Name = "speed_of_sound_humid_air" then
                     V (2) := -0.01;
                  end if;
               end if;
               declare
                  R : constant A.Result := Call (Name, V);
                  O, S, K, X : Long_Float;
                  P : Boolean;
               begin
                  Count := Count + 1;
                  if Want = "-" then
                     Fixture_Reader.Parse (Field (Row, Co), O, P);
                     Fixture_Reader.Parse (Field (Row, Cs), S, P);
                     Fixture_Reader.Parse (Field (Row, Ck), K, P);
                     if R.Kind /= Ok
                       or else not Fixture_Reader.Matches
                                     (Long_Float (R.Value), O, K * Eps * S)
                     then
                        raise Program_Error with "value row " & Name & " " & Field (Row, Ca);
                     end if;
                     Fixture_Reader.Parse (Field (Row, Cx), X, P);
                     if P and then not Fixture_Reader.Matches
                       (Long_Float (R.Value), X, K * Eps * S + abs (X - O))
                     then
                        raise Program_Error with "route X row " & Name;
                     end if;
                  elsif Want = "NoValue" then
                     if R.Kind /= No_Value then
                        raise Program_Error with "NoValue row " & Name & " " & Field (Row, Ca);
                     end if;
                  elsif R.Kind /= Invalid_Input
                    or else "InvalidInput:" & Image (R.Err.Name) /= Want
                  then
                     raise Program_Error with "error row " & Name & " " & Field (Row, Ca);
                  end if;
               end;
            end if;
         end;
      end Check_Row;
   begin
      for Row of Tab.Rows loop
         Check_Row (Row);
      end loop;
      return Count;
   end Replay;

   function Near (A1, B : Real; Bound : Long_Float) return Boolean
   is (abs (Long_Float (A1) - Long_Float (B)) <= Bound * abs Long_Float (B));

   --  Given the Rust ideal-gas properties, when both precisions run, then scaling holds.
   function Scaling_Tests return String is
      C1 : constant A.Result := A.Speed_Of_Sound_Air (250.0);
      C4 : constant A.Result := A.Speed_Of_Sound_Air (1000.0);
      D1 : constant A.Result := A.Air_Density (300.0, 1.0E5);
      D2 : constant A.Result := A.Air_Density (300.0, 2.0E5);
      C  : constant A.Result := A.Speed_Of_Sound_Air (293.15);
      W  : constant A.Result := A.Wavelength (C.Value, C.Value / 4.0);
   begin
      if not Near (C4.Value, 2.0 * C1.Value, 4.0 * Eps)
        or else not Near (D2.Value / D1.Value, 2.0, 4.0 * Eps)
        or else abs (C.Value - 343.236) >= 1.0E-3
        or else not Near (W.Value, 4.0, 2.0 * Eps)
      then
         return "ideal gas scaling";
      end if;
      return "";
   end Scaling_Tests;

   --  Given the Rust mixture tests, when humidity rises, then speed rises and density falls.
   function Mixture_Tests return String is
      Temps : constant array (1 .. 3) of Real := [200.0, 293.15, 400.0];
      Pressures : constant array (1 .. 3) of Real := [50_000.0, 101_325.0, 200_000.0];
   begin
      for T of Temps loop
         declare
            Dry : constant A.Result := A.Speed_Of_Sound_Air (T);
            C0 : constant A.Result := A.Speed_Of_Sound_Humid_Air (T, 0.0);
            C1 : constant A.Result := A.Speed_Of_Sound_Humid_Air (T, 1.0);
         begin
            if not Near (C0.Value, Dry.Value, 8.0 * Eps) or else C1.Value <= C0.Value then
               return "mixture speed and dry limit";
            end if;
            for P of Pressures loop
               declare
                  D : constant A.Result := A.Air_Density (T, P);
                  R0 : constant A.Result := A.Humid_Air_Density (T, P, 0.0);
                  R1 : constant A.Result := A.Humid_Air_Density (T, P, 1.0);
               begin
                  if not Near (R0.Value, D.Value, 8.0 * Eps) or else R1.Value >= R0.Value then
                     return "mixture density and dry limit";
                  end if;
               end;
            end loop;
         end;
      end loop;
      return "";
   end Mixture_Tests;

   --  Given a wide result just above Float'Last, when rounded, then it is still finite.
   function Rounding_Test return String is
      T : constant Real := Real (0.003_483_628_627_699_243_6);
      R : constant A.Result := A.Air_Density (T, Real'Last);
   begin
      if Real'Machine_Mantissa = 24
        and then (R.Kind /= Ok or else not Near (R.Value, Real'Last, Eps))
      then
         return "density must round before the finite check";
      end if;
      return "";
   end Rounding_Test;

   --  Given nonfinite fractions, when each humid API runs, then the error names the fraction.
   function Nonfinite_Tests return String is
      Tokens : constant array (1 .. 3) of Unbounded_String :=
        [To_Unbounded_String ("nan"), To_Unbounded_String ("inf"), To_Unbounded_String ("-inf")];
      X : Long_Float;
      Present : Boolean;
   begin
      for Token of Tokens loop
         Fixture_Reader.Parse (To_String (Token), X, Present);
         declare
            V : constant Real := Real (X);
            Results : constant array (1 .. 4) of A.Result :=
              [A.Molar_Mass_Humid_Air (V), A.Heat_Capacity_Ratio_Humid_Air (V),
               A.Speed_Of_Sound_Humid_Air (300.0, V), A.Humid_Air_Density (300.0, 101_325.0, V)];
         begin
            for R of Results loop
               if R.Kind /= Invalid_Input
                 or else Image (R.Err.Name) /= "vapour_fraction"
                 or else Image (R.Err.Reason) /= "must be finite and in [0, 1]"
               then
                  return "nonfinite fraction " & To_String (Token);
               end if;
            end loop;
         end;
      end loop;
      return "";
   end Nonfinite_Tests;

   --  Given invalid inputs, when checked together, then the first argument supplies the error.
   function Validation_Tests return String is
      function Invalid_Result (R : A.Result; Name, Reason : String) return Boolean
      is (R.Kind = Invalid_Input and then Image (R.Err.Name) = Name
          and then Image (R.Err.Reason) = Reason);
      Positive_Reason : constant String := "must be finite and greater than 0";
      Fraction_Reason : constant String := "must be finite and in [0, 1]";
      Bad_Fractions : constant array (1 .. 2) of Real := [-0.01, 1.01];
   begin
      if not Invalid_Result (A.Humid_Air_Density (0.0, 0.0, -1.0), "temperature", Positive_Reason)
        or else not Invalid_Result (A.Humid_Air_Density (300.0, 0.0, -1.0), "pressure", Positive_Reason)
        or else not Invalid_Result (A.Speed_Of_Sound_Humid_Air (0.0, -1.0), "temperature", Positive_Reason)
        or else not Invalid_Result (A.Wavelength (0.0, 0.0), "speed", Positive_Reason)
      then
         return "input error order";
      end if;
      for F of Bad_Fractions loop
         if not Invalid_Result (A.Molar_Mass_Humid_Air (F), "vapour_fraction", Fraction_Reason)
           or else not Invalid_Result (A.Heat_Capacity_Ratio_Humid_Air (F), "vapour_fraction", Fraction_Reason)
           or else not Invalid_Result (A.Speed_Of_Sound_Humid_Air (300.0, F), "vapour_fraction", Fraction_Reason)
           or else not Invalid_Result (A.Humid_Air_Density (300.0, 101_325.0, F),
                                       "vapour_fraction", Fraction_Reason)
         then
            return "fraction error text";
         end if;
      end loop;
      --  The Rust arithmetic overflows before sqrt; an error value must cross the API.
      if A.Speed_Of_Sound_Humid_Air (Real'Last, 0.0).Kind /= No_Value then
         return "humid speed overflow";
      end if;
      return "";
   end Validation_Tests;

   function Ident (X : Real) return Real is (X);
   function Unit_Tests return String is
      Ge  : constant Real := G.Heat_Capacity_Ratio_Air * G.Molar_Gas_Constant;
      C1  : constant A.Result := A.Speed_Of_Sound_Air (1.0);
      R1  : constant A.Result := A.Air_Density (1.0, 1.0);
      Z1  : constant A.Result := A.Characteristic_Impedance_Air (1.0, 1.0);
      Bd  : constant Long_Float := 8.0 * Eps;
      Temps : constant array (1 .. 3) of Real := [200.0, 293.15, 400.0];
   begin
      if C1.Kind /= Ok or else R1.Kind /= Ok or else Z1.Kind /= Ok then
         return "constants: error";
      elsif not Near (C1.Value * C1.Value, Ge / G.Molar_Mass_Air, Bd) then
         return "K_C";
      elsif not Near (R1.Value, G.Molar_Mass_Air / G.Molar_Gas_Constant, Bd) then
         return "K_RHO";
      elsif not Near (Z1.Value * Z1.Value,
                      Ge * G.Molar_Mass_Air / (G.Molar_Gas_Constant * G.Molar_Gas_Constant)
                      , 16.0 * Eps)
      then
         return "K_Z";
      end if;
      for T of Temps loop
         declare
            Z : constant A.Result := A.Characteristic_Impedance_Air (T, 101_325.0);
            D : constant A.Result := A.Air_Density (T, 101_325.0);
            C : constant A.Result := A.Speed_Of_Sound_Air (T);
         begin
            if not Near (Z.Value, D.Value * C.Value, 8.0 * Eps) then
               return "impedance is density times speed";
            end if;
         end;
      end loop;
      declare
         E1 : constant A.Result := A.Speed_Of_Sound_Air (0.0);
         E2 : constant A.Result := A.Air_Density (300.0, Ident (-1.0));
         E3 : constant A.Result := A.Wavelength (Ident (Real'Last), Ident (Real'Model_Epsilon));
      begin
         if E1.Kind /= Invalid_Input or else Image (E1.Err.Name) /= "temperature" then
            return "errors: temperature";
         elsif E2.Kind /= Invalid_Input or else Image (E2.Err.Name) /= "pressure" then
            return "errors: pressure";
         elsif E3.Kind /= No_Value
           or else Image (E3.Err.Why) /= "the result is not a finite value of the type"
         then
            return "errors: no value";
         end if;
      end;
      if Scaling_Tests /= "" then
         return Scaling_Tests;
      elsif Mixture_Tests /= "" then
         return Mixture_Tests;
      end if;
      if Rounding_Test /= "" then
         return Rounding_Test;
      end if;
      if Nonfinite_Tests /= "" then
         return Nonfinite_Tests;
      end if;
      return Validation_Tests;
   end Unit_Tests;
end Air_Tests;
