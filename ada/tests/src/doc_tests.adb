with Ada.Containers.Indefinite_Vectors;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Acoustics;
with Ricemath_Acoustics.Air;
with Ricemath_Acoustics.Db;
with Ricemath_Acoustics.Room;

package body Doc_Tests is
   use Ricemath_Acoustics;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   Page    : constant String := "docs/ada.md";
   Program : constant String := "ada/examples/acoustics_example.adb";
   Units   : constant array (1 .. 8) of Natural := [1 .. 8 => 0];

   function Unit_File (N : Positive) return String
   is (case N is
         when 1 => "air",
         when 2 => "bands",
         when 3 => "db",
         when 4 => "decay",
         when 5 => "levels",
         when 6 => "partition",
         when 7 => "room",
         when others => "weighting_curves");

   function Read (File : String) return Lines is
      F : Ada.Text_IO.File_Type;
      R : Lines;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, File);
      while not Ada.Text_IO.End_Of_File (F) loop
         R.Append (Ada.Text_IO.Get_Line (F));
      end loop;
      Ada.Text_IO.Close (F);
      return R;
   end Read;

   function Starts (L, Prefix : String) return Boolean
   is (L'Length >= Prefix'Length
       and then L (L'First .. L'First + Prefix'Length - 1) = Prefix);

   --  The lines of the fenced block that follows the marker line in the page.
   function Block (Doc : Lines; Marker : String) return Lines is
      R : Lines;
      I : Positive := 1;
   begin
      while I <= Natural (Doc.Length) and then Doc (I) /= Marker loop
         I := I + 1;
      end loop;
      Assert (I <= Natural (Doc.Length), "page has the marker " & Marker);
      while not Starts (Doc (I), "```") loop
         I := I + 1;
      end loop;
      I := I + 1;
      while not Starts (Doc (I), "```") loop
         R.Append (Doc (I));
         I := I + 1;
      end loop;
      return R;
   end Block;

   procedure Same (Page_Lines, Got : Lines; What : String) is
   begin
      for I in
        1 .. Natural'Min (Natural (Page_Lines.Length), Natural (Got.Length))
      loop
         Assert
           (Page_Lines (I) = Got (I),
            What & " line" & I'Image & " differs: page has '"
            & Page_Lines (I) & "', program gives '" & Got (I) & "'");
      end loop;
      Assert
        (Natural (Page_Lines.Length) = Natural (Got.Length), What & ": number of lines differs");
   end Same;

   function Has_Section (Doc : Lines; Name : String) return Boolean is
   begin
      for L of Doc loop
         if L = "### " & Name then
            return True;
         end if;
      end loop;
      return False;
   end Has_Section;

   --  Given each function and procedure declared in the Ada units, when the page is read,
   --  then it has a section with the name of the subprogram.
   procedure Functions_Documented is
      Doc   : constant Lines := Read (Page);
      Count : Natural := 0;
   begin
      for N in Units'Range loop
         for L of Read ("ada/src/ricemath_acoustics-" & Unit_File (N) & ".ads")
         loop
            for K in 1 .. 2 loop
               if Starts (L, (if K = 1 then "   function " else "   procedure ")) then
                  declare
                     Key  : constant String :=
                       (if K = 1 then "   function " else "   procedure ");
                     Rest : constant String :=
                       L (L'First + Key'Length .. L'Last);
                     Stop : constant Natural :=
                       Ada.Strings.Fixed.Index (Rest, " ");
                     Name : constant String :=
                       (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                  begin
                     Count := Count + 1;
                     Assert
                       (Has_Section (Doc, Name),
                        "docs/ada.md has no section for " & Name);
                  end;
               end if;
            end loop;
         end loop;
      end loop;
      Assert (Count > 50, "the units declare their subprograms");
   end Functions_Documented;

   package Air is new Ricemath_Acoustics.Air (Long_Float);
   package Db is new Ricemath_Acoustics.Db (Long_Float);
   package Room is new Ricemath_Acoustics.Room (Long_Float);

   function Show (Label : String; Value : Long_Float; Unit : String)
     return String
   is
      Buf : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buf, Value, Aft => 2, Exp => 0);
      return Label & ": " & Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both) & " " & Unit;
   end Show;

   --  Given the example program, when its code and output are compared with the page, then
   --  every line is equal; one changed line fails the test and names the line.
   procedure Example_Matches_Page is
      Doc   : constant Lines := Read (Page);
      Speed : constant Air.Result := Air.Speed_Of_Sound_Air (293.15);
      Total : constant Db.Result := Db.Db_Sum ([60.0, 63.0, 57.0]);
      Time  : constant Room.Result :=
        Room.Sabine_Reverberation_Time (200.0, 40.0, 343.0, 0.0);
      Bad   : constant Db.Result := Db.Db_From_Power_Ratio (0.0);
      Got   : Lines;
   begin
      Same
        (Block (Doc, "<!-- code of " & Program & " -->"),
         Read (Program), "example code");
      Assert (Speed.Kind = Ok and Total.Kind = Ok and Time.Kind = Ok,
              "the example calls succeed");
      Assert (Bad.Kind /= Ok, "the example error case fails");
      Got.Append (Show ("Sound speed", Speed.Value, "m/s"));
      Got.Append (Show ("Total level", Total.Value, "dB"));
      Got.Append (Show ("Reverberation time", Time.Value, "s"));
      Got.Append ("Error: " & Display (Bad.Err));
      Same
        (Block (Doc, "<!-- expected output of " & Program & " -->"),
         Got, "example output");
   end Example_Matches_Page;
end Doc_Tests;
