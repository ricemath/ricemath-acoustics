with Ada.Command_Line;
with Ada.Strings.Fixed;
with AUnit;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Fixture_Reader;
with Ricemath_Acoustics;
with Ricemath_Acoustics.Libm;
with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;
with Air_Tests;
with Uncertain_Tests;
with Bands_Tests;
with Db_Decay_Tests;
with Doc_Tests;
with Levels_Partition_Tests;
with Room_Tests;
with Weighting_Tests;
with Levels_Recording_Tests;

procedure Run_Tests is

   use AUnit.Assertions;
   use Ricemath_Acoustics;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("ricemath_acoustics"));

   overriding
   procedure Register_Tests (T : in out Case_Type);

   --  The Rust sources are read at run time, so no value is typed here.
   function Find_Line (File, Key : String) return String is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, File);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Ada.Strings.Fixed.Index (L, Key) > 0 then
               Ada.Text_IO.Close (F);
               return L;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return "";
   end Find_Line;

   --  The text between the first Open and the first Close after it.
   function Between (L : String; Open, Close : Character) return String is
      First : constant Natural := Ada.Strings.Fixed.Index (L, [1 => Open]);
      Last  : constant Natural :=
        (if First = 0 then 0
         else Ada.Strings.Fixed.Index (L (First + 1 .. L'Last), [1 => Close]));
   begin
      if First = 0 or else Last = 0 then
         return "";
      end if;
      return L (First + 1 .. Last - 1);
   end Between;

   function Rust_Const (File, Name : String) return Long_Float is
      L   : constant String := Find_Line (File, "pub const " & Name & ":");
      Eq  : constant Natural := Ada.Strings.Fixed.Index (L, "= ");
      Raw : constant String := L (Eq + 2 .. Ada.Strings.Fixed.Index (L, ";") - 1);
      Clean : String (1 .. Raw'Length);
      N : Natural := 0;
   begin
      for C of Raw loop
         if C /= '_' then
            N := N + 1;
            Clean (N) := C;
         end if;
      end loop;
      return Long_Float'Value (Clean (1 .. N));
   end Rust_Const;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      L : constant String := Find_Line ("Cargo.toml", "version = ");
   begin
      Assert (Version = Between (L, '"', '"'), "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust : constant String := Find_Line ("src/error.rs", "Self::InvalidInput");
      Rust2 : constant String := Find_Line ("src/error.rs", "Self::NoValue");
   begin
      Assert
        (Ada.Strings.Fixed.Index (Rust, "invalid input {name}: {reason}") > 0,
         "Rust format of InvalidInput changed");
      Assert
        (Ada.Strings.Fixed.Index (Rust2, "no value: {reason}") > 0,
         "Rust format of NoValue changed");
      Assert
        (Display (Invalid ("ratio", "x")) = "invalid input ratio: x",
         "invalid input text");
      Assert (Display (No_Value_Error ("r")) = "no value: r", "no value text");
      Assert
        (Display (Invalid ("level", "must be finite"))
         = "invalid input level: must be finite",
         "invalid input text 2");
   end Test_Error_Text;

   generic
      type Real is digits <>;
      with function Conv (X : Long_Float) return Real;
      Mass_Water, Ratio_Air, Gas, Mass_Air, Fast, Slow : Real;
   procedure Check_Constants;

   procedure Check_Constants is
      A : constant String := "src/air.rs";
      V : constant String := "src/levels.rs";
   begin
      Assert (Mass_Water = Conv (Rust_Const (A, "MOLAR_MASS_WATER")), "water");
      Assert (Ratio_Air = Conv (Rust_Const (A, "HEAT_CAPACITY_RATIO_AIR")), "ratio");
      Assert (Gas = Conv (Rust_Const (A, "MOLAR_GAS_CONSTANT")), "gas");
      Assert (Mass_Air = Conv (Rust_Const (A, "MOLAR_MASS_AIR")), "air");
      Assert (Fast = Conv (Rust_Const (V, "TIME_CONSTANT_FAST")), "fast");
      Assert (Slow = Conv (Rust_Const (V, "TIME_CONSTANT_SLOW")), "slow");
   end Check_Constants;

   function To_F (X : Long_Float) return Float is (Float (X));
   function To_L (X : Long_Float) return Long_Float is (X);

   procedure Test_Constants_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package G is new Ricemath_Acoustics.Generic_Types (Float);
      use G;
      procedure Run is new Check_Constants
        (Float, To_F, Molar_Mass_Water, Heat_Capacity_Ratio_Air,
         Molar_Gas_Constant, Molar_Mass_Air, Time_Constant_Fast, Time_Constant_Slow);
   begin
      Run;
   end Test_Constants_Float;

   procedure Test_Constants_Long (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package G is new Ricemath_Acoustics.Generic_Types (Long_Float);
      use G;
      procedure Run is new Check_Constants
        (Long_Float, To_L, Molar_Mass_Water, Heat_Capacity_Ratio_Air,
         Molar_Gas_Constant, Molar_Mass_Air, Time_Constant_Fast, Time_Constant_Slow);
   begin
      Run;
   end Test_Constants_Long;

   --  The row count is in the header line "# file: ...; N rows" (the Go reader gives it too).
   procedure Check_Rows (File : String) is
      L    : constant String := Find_Line (File, "# file:");
      Stop : constant Natural := Ada.Strings.Fixed.Index (L, " rows");
      Semi : constant Natural :=
        Ada.Strings.Fixed.Index (L, "; ", Ada.Strings.Backward);
      T    : constant Fixture_Reader.Table := Fixture_Reader.Read (File);
   begin
      Assert (Natural (T.Rows.Length) = Natural'Value (L (Semi + 2 .. Stop - 1)), File);
   end Check_Rows;

   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Rows ("tests/fixtures/values.tsv");
      Check_Rows ("tests/fixtures/values_f32.tsv");
   end Test_Fixture_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad_row.tsv";
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "# c" & ASCII.LF & "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (F, "1" & ASCII.HT & "2" & ASCII.LF & "3");
      Ada.Text_IO.Close (F);
      declare
         T2 : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      begin
         Assert (False, "no error" & Natural'Image (Natural (T2.Rows.Length)));
      end;
   exception
      when E : Fixture_Reader.Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E)
            = "fixture line 4: got 1 fields, want 2",
            Ada.Exceptions.Exception_Message (E));
   end Test_Bad_Row;

   type Fn is access function (X : Long_Float) return Long_Float;

   --  Check Got against Want on the first numeric argument of each f64 fixture row.
   function Check_Fn
     (Name : String; Got, Want : Fn; Lo, Hi : Long_Float) return Natural
   is
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      C   : constant Natural := Fixture_Reader.Col (Tab, "args");
      V   : Long_Float;
      P   : Boolean;
      N   : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Arg : constant String := Ada.Strings.Unbounded.To_String (Row (C));
            Cut : constant Natural := Ada.Strings.Fixed.Index (Arg, ";");
         begin
            Fixture_Reader.Parse
              ((if Cut = 0 then Arg else Arg (Arg'First .. Cut - 1)), V, P);
            if P and then V > Lo and then V < Hi then
               declare
                  W : constant Long_Float := Want (V);
               begin
                  Assert
                    (Fixture_Reader.Matches
                       (Got (V), W, abs W * 4.0 * Long_Float'Epsilon),
                     Name & " of " & Long_Float'Image (V));
                  N := N + 1;
               end;
            end if;
         end;
      end loop;
      return N;
   end Check_Fn;

   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Check_Fn ("exp", Ricemath_Acoustics.Libm.Exp'Access,
           Ada.Numerics.Long_Elementary_Functions.Exp'Access, -700.0, 700.0) > 100, "n");
      Assert (Ricemath_Acoustics.Libm.Exp (0.0) = 1.0, "exp 0");
   end Test_Exp;

   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Check_Fn ("log", Ricemath_Acoustics.Libm.Log'Access,
           Ada.Numerics.Long_Elementary_Functions.Log'Access, 0.0, 1.0e300) > 50, "n");
      Assert (Ricemath_Acoustics.Libm.Log (1.0) = 0.0, "log 1");
      Assert (Fixture_Reader.Is_Nan (Ricemath_Acoustics.Libm.Log (-1.0)), "neg");
   end Test_Log;

   package Air64 is new Air_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package Air32 is new Air_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));

   package Humid64 is new Air_Tests (Long_Float, "tests/data/humid_air.tsv", 2.0 ** (-52));
   package Humid32 is new Air_Tests (Float, "tests/data/humid_air_f32.tsv", 2.0 ** (-23));

   package Unc64 is new Uncertain_Tests (Long_Float, 2.0 ** (-40));
   package Unc32 is new Uncertain_Tests (Float, 2.0 ** (-16));

   procedure Test_Uncertain (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Unc64.Reference_Rows = 61, "f64 reference rows");
      Unc64.Unit_Tests;
      Assert (Unc32.Reference_Rows = 61, "f32 reference rows");
      Unc32.Unit_Tests;
   end Test_Uncertain;

   procedure Test_Air (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Air64.Replay = 89, "f64 replay rows");
      Assert (Air32.Replay = 89, "f32 replay rows");
      Assert (Humid64.Replay = 128, "f64 humid replay rows");
      Assert (Humid32.Replay = 128, "f32 humid replay rows");
      Air64.Unit_Tests;
      Air32.Unit_Tests;
   end Test_Air;

   package BC64 is new Bands_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package BC32 is new Bands_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));
   package DC64 is new Db_Decay_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package DC32 is new Db_Decay_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));
   procedure Test_Db_Decay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      DC64.Replay; DC32.Replay; DC64.Properties; DC32.Properties;
      DC64.Replay_Times; DC32.Replay_Times; DC64.Time_Errors; DC32.Time_Errors;
   end Test_Db_Decay;
   procedure Test_Bands (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      BC64.Replay; BC32.Replay;
      BC64.Properties; BC32.Properties;
   end Test_Bands;
   procedure Test_Doc_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests.Functions_Documented;
   end Test_Doc_Functions;
   procedure Test_Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests.Example_Matches_Page;
   end Test_Doc_Example;

   package LP64 is new Levels_Partition_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package LP32 is new Levels_Partition_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));
   procedure Test_Levels_Partition (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      LP64.Replay; LP32.Replay; LP64.Properties; LP32.Properties;
   end Test_Levels_Partition;
   package RM64 is new Room_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package RM32 is new Room_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));
   procedure Test_Room (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      RM64.Replay; RM32.Replay; RM64.Properties; RM32.Properties;
   end Test_Room;
   package WT64 is new Weighting_Tests (Long_Float, "tests/fixtures/values.tsv", 2.0 ** (-52));
   package WT32 is new Weighting_Tests (Float, "tests/fixtures/values_f32.tsv", 2.0 ** (-23));
   procedure Test_Weighting (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      WT64.Replay; WT32.Replay; WT64.Properties; WT32.Properties;
      WT64.Band_Filter_Replay; WT32.Band_Filter_Replay;
   end Test_Weighting;
   procedure Test_Recording_Loudness (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Levels_Recording_Tests.Replay_Recording;
      Levels_Recording_Tests.Replay_Loudness;
      Levels_Recording_Tests.Errors_And_Splits;
   end Test_Recording_Loudness;
   overriding
   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Recording_Loudness'Unrestricted_Access, "recording levels and programme loudness");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Uncertain'Unrestricted_Access, "measured air overloads");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Weighting'Unrestricted_Access, "weighting fixtures and properties");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Room'Unrestricted_Access, "room fixtures and properties");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Levels_Partition'Unrestricted_Access, "levels and partition fixtures and properties");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Db_Decay'Unrestricted_Access, "decibel and decay fixtures and properties");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Air'Unrestricted_Access, "Air replay and unit tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Log'Unrestricted_Access, "Log port");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Fixture_Rows'Unrestricted_Access, "Fixture row counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "Bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Exp'Unrestricted_Access, "Exp port");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Error_Text'Unrestricted_Access, "Error text equals Rust Display");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants_Float'Unrestricted_Access, "Constants, Float");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants_Long'Unrestricted_Access, "Constants, Long_Float");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bands'Unrestricted_Access, "band fixtures and properties");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Doc_Functions'Unrestricted_Access, "docs/ada.md has every function");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Doc_Example'Unrestricted_Access, "docs/ada.md equals the example");
   end Register_Tests;

   Result_Suite  : aliased AUnit.Test_Suites.Test_Suite;
   Case_Instance : aliased Case_Type;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Result_Suite.Add_Test (Case_Instance'Unchecked_Access);
      return Result_Suite'Unchecked_Access;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
