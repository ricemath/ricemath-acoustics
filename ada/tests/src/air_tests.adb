with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Air;

package body Air_Tests is
   use Ricemath_Acoustics;
   package A is new Ricemath_Acoustics.Air (Real);
   package G is new Ricemath_Acoustics.Generic_Types (Real);
   type Args is array (1 .. 3) of Real;
   type Operation is (Speed, Density, Impedance, Wave, Mass, Gamma, Humid_Speed, Humid_Density);
   function Call (Op : Operation; V : Args) return A.Result is
     (case Op is
        when Speed => A.Speed_Of_Sound_Air (V (1)),
        when Density => A.Air_Density (V (1), V (2)),
        when Impedance => A.Characteristic_Impedance_Air (V (1), V (2)),
        when Wave => A.Wavelength (V (1), V (2)),
        when Mass => A.Molar_Mass_Humid_Air (V (1)),
        when Gamma => A.Heat_Capacity_Ratio_Humid_Air (V (1)),
        when Humid_Speed => A.Speed_Of_Sound_Humid_Air (V (1), V (2)),
        when Humid_Density => A.Humid_Air_Density (V (1), V (2), V (3)));
   Names : constant array (Operation) of Unbounded_String :=
     [To_Unbounded_String ("speed_of_sound_air"), To_Unbounded_String ("air_density"),
      To_Unbounded_String ("characteristic_impedance_air"), To_Unbounded_String ("wavelength"),
      To_Unbounded_String ("molar_mass_humid_air"), To_Unbounded_String ("heat_capacity_ratio_humid_air"),
      To_Unbounded_String ("speed_of_sound_humid_air"), To_Unbounded_String ("humid_air_density")];

   function Replay return Natural is
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      Count : Natural := 0;
      function Field (Row : Fixture_Reader.Fields_Vectors.Vector; Name : String) return String
      is (To_String (Row (Fixture_Reader.Col (Tab, Name))));
      function Number (Row : Fixture_Reader.Fields_Vectors.Vector; Name : String) return Long_Float is
         X : Long_Float;
         Present : Boolean;
      begin
         Fixture_Reader.Parse (Field (Row, Name), X, Present);
         Assert (Present, "missing " & Name);
         return X;
      end Number;
      procedure Check (Op : Operation; Row : Fixture_Reader.Fields_Vectors.Vector) is
         Raw : constant String := Field (Row, "args");
         Want : constant String := Field (Row, "error");
         V : Args := [others => 0.0];
         Start : Positive := Raw'First;
         N : Natural := 0;
         X : Long_Float;
         Present : Boolean;
      begin
         if Raw = "-" then
            --  Humid error rows omit arguments, as in the Rust replay fallback.
            V := (case Op is
                    when Mass | Gamma => [-0.01, 0.0, 0.0],
                    when Humid_Speed => [200.0, -0.01, 0.0],
                    when others => [200.0, 50_000.0, -0.01]);
         else
            for I in Raw'First .. Raw'Last + 1 loop
               if I = Raw'Last + 1 or else Raw (I) = ';' then
                  Fixture_Reader.Parse (Raw (Start .. I - 1), X, Present);
                  Assert (Present, "missing argument");
                  N := N + 1;
                  V (N) := Real (X);
                  Start := I + 1;
               end if;
            end loop;
         end if;
         declare
            R : constant A.Result := Call (Op, V);
         begin
            if Want = "-" then
               declare
                  O : constant Long_Float := Number (Row, "o");
                  Bound : constant Long_Float := Number (Row, "k") * Eps * Number (Row, "scale");
               begin
                  Assert (R.Kind = Ok, "value status");
                  Assert (Fixture_Reader.Matches (Long_Float (R.Value), O, Bound), "route O " & Raw);
                  Fixture_Reader.Parse (Field (Row, "x"), X, Present);
                  Assert (not Present or else Fixture_Reader.Matches
                    (Long_Float (R.Value), X, Bound + abs (X - O)), "route X " & Raw);
               end;
            elsif Want = "NoValue" then
               Assert (R.Kind = No_Value, Want & Raw);
            else
               Assert (R.Kind = Invalid_Input and then "InvalidInput:" & Image (R.Err.Name) = Want,
                       Want & Raw);
            end if;
         end;
      end Check;
   begin
      for Row of Tab.Rows loop
         for Op in Operation loop
            if Field (Row, "function") = To_String (Names (Op)) then
               Check (Op, Row);
               Count := Count + 1;
            end if;
         end loop;
      end loop;
      return Count;
   end Replay;

   procedure Near (Got, Want : Real; K : Long_Float := 8.0) is
   begin
      Assert (Fixture_Reader.Matches (Long_Float (Got), Long_Float (Want),
              K * Eps * abs Long_Float (Want)), "property value");
   end Near;
   procedure Invalid_Result (R : A.Result; Name : String) is
   begin
      Assert (R.Kind = Invalid_Input and then Image (R.Err.Name) = Name and then
              Image (R.Err.Reason) = (if Name = "vapour_fraction" then "must be finite and in [0, 1]"
                                     else "must be finite and greater than 0"), "error " & Name);
   end Invalid_Result;
   --  Given the Rust properties, when both precisions run, then models and checks agree.
   function Unit_Tests return String is
      Temps : constant array (1 .. 3) of Real := [200.0, 293.15, 400.0];
      Pressures : constant array (1 .. 3) of Real := [50_000.0, 101_325.0, 200_000.0];
      Tokens : constant array (1 .. 5) of Unbounded_String :=
        [To_Unbounded_String ("-0.01"), To_Unbounded_String ("1.01"),
         To_Unbounded_String ("nan"), To_Unbounded_String ("inf"), To_Unbounded_String ("-inf")];
      X : Long_Float;
      Present : Boolean;
      Ge : constant Real := G.Heat_Capacity_Ratio_Air * G.Molar_Gas_Constant;
   begin
      Near (A.Speed_Of_Sound_Air (1.0).Value ** 2, Ge / G.Molar_Mass_Air);
      Near (A.Air_Density (1.0, 1.0).Value, G.Molar_Mass_Air / G.Molar_Gas_Constant);
      Near (A.Characteristic_Impedance_Air (1.0, 1.0).Value ** 2,
            Ge * G.Molar_Mass_Air / (G.Molar_Gas_Constant ** 2), 16.0);
      Near (A.Speed_Of_Sound_Air (1000.0).Value, 2.0 * A.Speed_Of_Sound_Air (250.0).Value, 4.0);
      Near (A.Air_Density (300.0, 2.0E5).Value / A.Air_Density (300.0, 1.0E5).Value, 2.0, 4.0);
      Assert (abs (A.Speed_Of_Sound_Air (293.15).Value - 343.236) < 1.0E-3, "room speed");
      X := Long_Float (A.Speed_Of_Sound_Air (293.15).Value);
      Near (A.Wavelength (Real (X), Real (X) / 4.0).Value, 4.0, 2.0);
      for T of Temps loop
         Near (A.Speed_Of_Sound_Humid_Air (T, 0.0).Value, A.Speed_Of_Sound_Air (T).Value);
         Assert (A.Speed_Of_Sound_Humid_Air (T, 1.0).Value >
                 A.Speed_Of_Sound_Humid_Air (T, 0.0).Value, "humid speed");
         for P of Pressures loop
            Near (A.Humid_Air_Density (T, P, 0.0).Value, A.Air_Density (T, P).Value);
            Assert (A.Humid_Air_Density (T, P, 1.0).Value <
                    A.Humid_Air_Density (T, P, 0.0).Value, "humid density");
            Near (A.Characteristic_Impedance_Air (T, P).Value,
                  A.Air_Density (T, P).Value * A.Speed_Of_Sound_Air (T).Value);
         end loop;
      end loop;
      for Token of Tokens loop
         Fixture_Reader.Parse (To_String (Token), X, Present);
         for Op in Mass .. Humid_Density loop
            Invalid_Result (Call (Op, (case Op is
              when Mass | Gamma => [Real (X), 0.0, 0.0],
              when Humid_Speed => [300.0, Real (X), 0.0],
              when others => [300.0, 101_325.0, Real (X)])), "vapour_fraction");
         end loop;
      end loop;
      Invalid_Result (A.Speed_Of_Sound_Air (0.0), "temperature");
      Invalid_Result (A.Air_Density (300.0, -1.0), "pressure");
      Invalid_Result (A.Humid_Air_Density (0.0, 0.0, -1.0), "temperature");
      Invalid_Result (A.Humid_Air_Density (300.0, 0.0, -1.0), "pressure");
      Invalid_Result (A.Speed_Of_Sound_Humid_Air (0.0, -1.0), "temperature");
      Invalid_Result (A.Wavelength (0.0, 0.0), "speed");
      declare
         R : constant A.Result := A.Wavelength (Real'Last, Real'Model_Epsilon);
      begin
         Assert (R.Kind = No_Value and then Image (R.Err.Why) =
                 "the result is not a finite value of the type", "overflow text");
      end;
      Assert (A.Speed_Of_Sound_Humid_Air (Real'Last, 0.0).Kind = No_Value, "humid overflow");
      if Real'Machine_Mantissa = 24 then
         Near (A.Air_Density (Real (0.003_483_628_627_699_243_6), Real'Last).Value, Real'Last, 1.0);
      end if;
      return "";
   end Unit_Tests;
end Air_Tests;
