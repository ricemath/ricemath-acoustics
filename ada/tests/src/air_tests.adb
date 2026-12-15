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
         elsif E3.Kind /= No_Value then
            return "errors: no value";
         end if;
      end;
      return "";
   end Unit_Tests;
end Air_Tests;
