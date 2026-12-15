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
      Assert
        (Natural (T.Rows.Length) = Natural'Value (L (Semi + 2 .. Stop - 1)),
         "row count of " & File);
   end Check_Rows;

   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Rows ("tests/fixtures/values.tsv");
      Check_Rows ("tests/fixtures/values_f32.tsv");
      Check_Rows ("go/testdata/fixtures/values.tsv");
      Check_Rows ("go/testdata/fixtures/values_f32.tsv");
   end Test_Fixture_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad_row.tsv";
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (F, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (F, "3");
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

   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : Long_Float;
      P : Boolean;
   begin
      Fixture_Reader.Parse ("nan", V, P);
      Assert (P and then Fixture_Reader.Is_Nan (V), "nan");
      Fixture_Reader.Parse ("inf", V, P);
      Assert (P and then V > Long_Float'Last, "inf");
      Fixture_Reader.Parse ("-inf", V, P);
      Assert (P and then V < -Long_Float'Last, "-inf");
      Fixture_Reader.Parse ("", V, P);
      Assert (not P, "empty");
      Fixture_Reader.Parse ("-", V, P);
      Assert (not P, "dash");
      Assert (Fixture_Reader.Matches (1.0, 1.0, 0.0), "same");
      Assert (not Fixture_Reader.Matches (1.0, 2.0, 0.5), "bound");
   end Test_Parse;

   --  Exp on the first numeric argument of each f64 fixture row.
   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      C   : constant Natural := Fixture_Reader.Col (Tab, "args");
      V   : Long_Float;
      P   : Boolean;
      N   : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Arg   : constant String :=
              Ada.Strings.Unbounded.To_String (Row (C));
            Cut   : constant Natural := Ada.Strings.Fixed.Index (Arg, ";");
            First : constant String :=
              (if Cut = 0 then Arg else Arg (Arg'First .. Cut - 1));
         begin
            Fixture_Reader.Parse (First, V, P);
            if P and then abs V < 700.0 then
               declare
                  Want : constant Long_Float :=
                    Ada.Numerics.Long_Elementary_Functions.Exp (V);
                  Got  : constant Long_Float := Ricemath_Acoustics.Libm.Exp (V);
               begin
                  Assert
                    (Fixture_Reader.Matches
                       (Got, Want, Want * 4.0 * Long_Float'Epsilon),
                     "exp of " & First);
                  N := N + 1;
               end;
            end if;
         end;
      end loop;
      Assert (N > 100, "exp points");
      Assert (Ricemath_Acoustics.Libm.Exp (0.0) = 1.0, "exp 0");
   end Test_Exp;

   procedure Test_Log (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      C   : constant Natural := Fixture_Reader.Col (Tab, "args");
      V   : Long_Float;
      P   : Boolean;
      N   : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Arg   : constant String :=
              Ada.Strings.Unbounded.To_String (Row (C));
            Cut   : constant Natural := Ada.Strings.Fixed.Index (Arg, ";");
            First : constant String :=
              (if Cut = 0 then Arg else Arg (Arg'First .. Cut - 1));
         begin
            Fixture_Reader.Parse (First, V, P);
            if P and then V > 0.0 and then V < 1.0e300 then
               declare
                  Want : constant Long_Float :=
                    Ada.Numerics.Long_Elementary_Functions.Log (V);
                  Got  : constant Long_Float := Ricemath_Acoustics.Libm.Log (V);
               begin
                  Assert
                    (Fixture_Reader.Matches
                       (Got, Want, abs Want * 4.0 * Long_Float'Epsilon),
                     "log of " & First);
                  N := N + 1;
               end;
            end if;
         end;
      end loop;
      Assert (N > 50, "log points");
      Assert (Ricemath_Acoustics.Libm.Log (1.0) = 0.0, "log 1");
      Assert
        (Fixture_Reader.Is_Nan (Ricemath_Acoustics.Libm.Log (-1.0)), "log neg");
   end Test_Log;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Log'Unrestricted_Access, "Log port");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Fixture_Rows'Unrestricted_Access, "Fixture row counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "Bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Parse'Unrestricted_Access, "Number fields");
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
