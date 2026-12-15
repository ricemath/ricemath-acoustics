--  Base-10 fractional-octave bands and Butterworth sections.
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Bands with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit uses float arithmetic and elementary functions.
   subtype Fraction_Type is Interfaces.Unsigned_32;
   subtype Index_Type is Interfaces.Integer_32;
   package Types is new Generic_Types (Real);
   subtype Band is Types.Band;
   type Section is array (0 .. 5) of Real;
   type Sections is array (Natural range <>) of Section;
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value       : Real := 0.0;
            Frequencies : Band := (0.0, 0.0, 0.0);
            Index       : Index_Type := 0;
            Count       : Natural := 0;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;
   --  1000 G^(x/b), or 1000 G^((2x+1)/(2b)) for even b; G=10^(3/10), Hz.
   --  Invalid_Input: zero fraction. No_Value: nonfinite or subnormal frequency.
   function Exact_Centre_Frequency
     (Fraction : Fraction_Type; Index : Index_Type) return Result;
   --  Edges = 1000*10^(p-h,p,p+h), h=3/(20b), in Hz. Same errors as centre.
   function Band_Edges
     (Fraction : Fraction_Type; Index : Index_Type) return Result;
   --  Correct floor((10b/3)*log10(f/1000)+offset) against exact lower edges.
   --  Hz input. Invalid_Input: fraction then frequency; No_Value: range or edges.
   function Band_Index
     (Fraction : Fraction_Type; Frequency : Real) return Result;
   --  Butterworth poles: angle=pi*(2k+n-1)/(2n); w=2fs*tan(pi*f/fs), Hz.
   --  Band-pass poles s map to z=(2fs+s)/(2fs-s); normalize SOS gain at centre.
   --  Invalid_Input: fraction, order, sample_rate, Nyquist, sos; No_Value: edges or coefficients.
   function Band_Filter
     (Fraction    : Fraction_Type;
      Index       : Index_Type;
      Order       : Fraction_Type;
      Sample_Rate : Real;
      Sos         : in out Sections) return Result;
end Ricemath_Acoustics.Bands;
