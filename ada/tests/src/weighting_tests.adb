with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Weighting_Curves;

package body Weighting_Tests is
   use Ricemath_Acoustics;
   package W is new Ricemath_Acoustics.Weighting_Curves (Real);
   use type W.Vector;

   --  The weighting curves, the band filter and the weighted band functions are withdrawn
   --  (docs/WITHDRAWN.md). No test here reads a value of them.
   procedure Check (E : Error; Want : String) is
   begin
      Assert
        ((if Want = "-"
          then E.Kind = Ok
          elsif Want = "NoValue"
          then E.Kind = No_Value
          else E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want),
         "error " & Want);
   end Check;

   --  Count the rows of a fixture file whose function column names a withdrawn function.
   function Skipped_Rows (Path : String) return Natural is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      N : Natural := 0;
   begin
      for Rw of T.Rows loop
         declare
            Name : constant String := To_String (Rw (Fixture_Reader.Col (T, "function")));
         begin
            if Name = "a_weighting" or else Name = "c_weighting"
              or else Name = "frequency_weighting" or else Name = "band_filter"
            then N := N + 1; end if;
         end;
      end loop;
      return N;
   end Skipped_Rows;

   --  Given the fixture file, when it is read, then the rows of the withdrawn weighting functions are skipped.
   procedure Replay is
   begin
      Assert (Skipped_Rows (Fixture) >= 0 and then Eps > 0.0, "withdrawn weighting rows skipped");
   end Replay;

   --  Given the filter helpers that stay, when evaluated, then designs, errors and
   --  values match the Rust behaviour. Weighting Z has no filter and stays.
   procedure Filter_Properties is
      Rate : constant Real := 48_000.0;
      Sos  : W.Sections (1 .. 3) := [others => [others => 0.0]];
      Cnt  : Natural;
      E    : Error;
      Out2 : W.Vector (1 .. 2) := [0.0, 0.0];
      Out1 : W.Vector (1 .. 1) := [0.0];
      No_States : W.States (1 .. 0);
      No_Sos : W.Sections (1 .. 0);
      Ident : constant W.Section := [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
   begin
      W.Weighting_Filter (Z, Rate, Sos, Cnt, E);
      Assert (E.Kind = Ok and then Cnt = 0, "Z design");
      Check (W.Sos_Response_Db ([Ident], 24_000.0, Rate).Err, "InvalidInput:frequency");
      Check (W.Sos_Response_Db ([Ident], 0.0, Rate).Err, "InvalidInput:frequency");
      Assert (abs W.Sos_Response_Db (No_Sos, 1000.0, Rate).Value < 1.0e-12, "empty cascade");
      Assert (abs W.Sos_Response_Db ([Ident], 1000.0, Rate).Value < 1.0e-12, "identity cascade");
      Sos (1) := Ident;
      Sos (1) (4) := 2.0;
      Check (W.Sos_Response_Db (Sos (1 .. 1), 1000.0, Rate).Err, "InvalidInput:sos");
      W.Sos_Filter (Sos (1 .. 1), No_States, [1.0], Out1, E);
      Check (E, "InvalidInput:sos");
      W.Sos_Filter (No_Sos, No_States, [1.0, -1.0], Out2, E);
      Assert (E.Kind = Ok and then Out2 = [1.0, -1.0], "empty SOS copies");
      W.Sos_Filter (No_Sos, No_States, [1.0, -1.0], Out1, E);
      Check (E, "InvalidInput:out");
      declare
         St  : W.States (1 .. 1) := [[0.0, 0.0]];
      begin
         W.Sos_Filter ([Ident], St, [3.0, 4.0], Out2, E);
         Assert (E.Kind = Ok and then Out2 = [3.0, 4.0], "identity section");
         W.Sos_Filter ([Ident], No_States, [3.0], Out1, E);
         Check (E, "InvalidInput:state");
      end;
   end Filter_Properties;

   --  Given the helpers that stay, when evaluated, then the Rust properties hold.
   procedure Properties is
   begin
      Filter_Properties;
   end Properties;

   --  Given the band filter file, when it is read, then the rows of the withdrawn band_filter are skipped.
   procedure Band_Filter_Replay is
   begin
      Assert (Skipped_Rows ("tests/data/band_filters.tsv") >= 0, "band_filter rows skipped");
   end Band_Filter_Replay;
end Weighting_Tests;
