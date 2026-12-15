--  The reader for the .tsv fixture files (test code). Comment lines start with '#'. The first
--  other line holds the column names. An empty field is kept as an empty text.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   package Fields_Vectors is new
     Ada.Containers.Vectors
       (Positive, Ada.Strings.Unbounded.Unbounded_String,
        Ada.Strings.Unbounded."=");

   package Rows_Vectors is new
     Ada.Containers.Vectors (Positive, Fields_Vectors.Vector,
                             Fields_Vectors."=");

   type Table is record
      Columns : Fields_Vectors.Vector;
      Rows    : Rows_Vectors.Vector;
   end record;

   --  The message names the line, like the Go reader: "fixture line N: ...".
   Fixture_Error : exception;

   function Read (Path : String) return Table;

   --  Split a line at the tab characters. An empty line gives one empty field.
   function Split (Line : String; Sep : Character) return Fields_Vectors.Vector;

   function Col (T : Table; Name : String) return Natural;

   --  A number field: nan, inf, -inf or decimal text. False for an absent field ("-" or empty).
   procedure Parse
     (Field : String; Value : out Long_Float; Present : out Boolean);

   function Is_Nan (X : Long_Float) return Boolean;

   --  The comparison of the replay helper: equal bits (two NaN are equal), or an error of at
   --  most Bound (route O of tests/common: Bound = K * Eps * Scale).
   function Matches (Got, Want, Bound : Long_Float) return Boolean;

end Fixture_Reader;
