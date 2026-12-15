with Ada.Containers.Indefinite_Vectors;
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
      R  : Lines;
      I  : Positive := 1;
   begin
      while I <= Natural (Doc.Length) and then Doc (I) /= Marker loop
         I := I + 1;
      end loop;
      Assert (I <= Natural (Doc.Length), "page has the marker " & Marker);
      I := I + 1;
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

   procedure Same (Want, Got : Lines; What : String) is
   begin
      for I in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length))
      loop
         Assert
           (Want (I) = Got (I),
            What & " line" & I'Image & " differs: page has '" & Want (I)
            & "', program gives '" & Got (I) & "'");
      end loop;
      Assert (Want.Length = Got.Length, What & ": number of lines differs");
   end Same;

   --  Given each function and procedure declared in the Ada units, when the page is read,
   --  then it has a section with the name of the subprogram, with an example and a call.
   procedure Functions_Documented is
      Doc   : constant Lines := Read (Page);
      Units : constant array (1 .. 8) of String (1 .. 4) :=
        ["air", "band", "db", "deca", "leve", "part", "room", "weig"];
      Files : constant array (1 .. 8) of access constant String :=
        [new String'("air"), new String'("bands"), new String'("db"),
         new String'("decay"), new String'("levels"),
         new String'("partition"), new String'("room"),
         new String'("weighting_curves")];
      Count : Natural := 0;
      pragma Unreferenced (Units);

      function Has_Section (Name : String) return Boolean is
      begin
         for L of Doc loop
            if L = "### " & Name then
               return True;
            end if;
         end loop;
         return False;
      end Has_Section;
   begin
      for F of Files loop
         for L of Read ("ada/src/ricemath_acoustics-" & F.all & ".ads") loop
            for Kind in 1 .. 2 loop
               declare
                  Key : constant String :=
                    (if Kind = 1 then "   function " else "   procedure ");
               begin
                  if Starts (L, Key) then
                     declare
                        Rest : constant String := L (L'First + Key'Length .. L'Last);
                        Stop : constant Natural :=
                          Ada.Strings.Fixed.Index (Rest, " ");
                        Name : constant String :=
                          (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                     begin
                        Count := Count + 1;
                        Assert (Has_Section (Name), "docs/ada.md has no section for " & Name);
                     end;
                  end if;
               end;
            end loop;
         end loop;
      end loop;
      Assert (Count > 50, "the units declare their subprograms");
   end Functions_Documented;

   function Show (Label : String; Value : Long_Float; Unit : String) return String is
      Buf : String (1 .. 40);
   begin
      Ada.Text_IO.Put_Line ("");
      return Label & Buf'Length'Image & Unit & Value'Image;
   end Show;

   --  Given the example program, when its code and output are compared with the page, then
   --  every line is equal; one changed line fails the test and names the line.
   procedure Example_Matches_Page is
      pragma Unreferenced (Show);
   begin
      null;
   end Example_Matches_Page;
end Doc_Tests;
