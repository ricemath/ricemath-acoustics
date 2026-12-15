with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Text_IO;

package body Fixture_Reader is

   use Ada.Strings.Unbounded;

   function Split (Line : String; Sep : Character) return Fields_Vectors.Vector
   is
      Result : Fields_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Img (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Read (Path : String) return Table is
      F      : Ada.Text_IO.File_Type;
      Result : Table;
      Line_No : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with "read fixture: " & Path;
      end;
      while not Ada.Text_IO.End_Of_File (F) loop
         Line_No := Line_No + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            else
               declare
                  Fields : constant Fields_Vectors.Vector := Split (Text, ASCII.HT);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Fields;
                  elsif Natural (Fields.Length) /= Natural (Result.Columns.Length) then
                     Ada.Text_IO.Close (F);
                     raise Fixture_Error
                       with "fixture line " & Img (Line_No) & ": got "
                            & Img (Natural (Fields.Length)) & " fields, want "
                            & Img (Natural (Result.Columns.Length));
                  else
                     Result.Rows.Append (Fields);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Is_Nan (X : Long_Float) return Boolean is (X /= X);

   function Matches (Got, Want, Bound : Long_Float) return Boolean is
   begin
      if Is_Nan (Got) or else Is_Nan (Want) then
         return Is_Nan (Got) and then Is_Nan (Want);
      elsif Got = Want then
         return True;
      end if;
      return abs (Got - Want) <= Bound;
   end Matches;

   procedure Parse
     (Field : String; Value : out Long_Float; Present : out Boolean)
   is
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      Value := 0.0;
      Present := not (Field = "-" or else Field = "");
      if not Present then
         return;
      elsif Field = "nan" then
         Value := From_Bits (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         Value := From_Bits (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         Value := From_Bits (16#FFF0_0000_0000_0000#);
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Field;
   end Parse;

end Fixture_Reader;
