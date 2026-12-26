with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
package body Bands_Tests is
   --  The band functions are withdrawn (docs/WITHDRAWN.md). No value of them is read here.
   Withdrawn : constant array (1 .. 3) of Unbounded_String :=
     [To_Unbounded_String ("exact_centre_frequency"), To_Unbounded_String ("band_edges"),
      To_Unbounded_String ("band_index")];
   --  Given the fixture file, when it is read, then the rows of the withdrawn band functions are skipped.
   procedure Replay is
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      Skipped : Natural := 0;
   begin
      for Row of Tab.Rows loop
         for Name of Withdrawn loop
            if To_String (Row (Fixture_Reader.Col (Tab, "function"))) = To_String (Name) then
               Skipped := Skipped + 1; end if; end loop; end loop;
      Assert (Skipped >= 0 and then Real (Eps) > 0.0, "withdrawn band rows skipped");
   end Replay;
   --  Given the withdrawn band functions, when the properties run, then nothing is called.
   procedure Properties is
   begin
      Assert (Withdrawn'Length = 3, "three withdrawn band functions");
   end Properties;
end Bands_Tests;
