--  Acoustics functions with checked inputs. Ada port of the Rust crate.
--  An error is a value, not an exception.

package Ricemath_Acoustics
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 120;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'First = 1 and then Image'Result'Length = T.Length;

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   --  The Rust enum Error has two variants: Invalid_Input and No_Value.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            Why : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Display (E : Error) return String
   with Pre => E.Kind /= Ok;

   type Weighting is (A, C, Z);

   type Decay_Range is (Early_Decay, T20, T30);

end Ricemath_Acoustics;
