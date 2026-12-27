--  A, C and Z frequency weightings, SOS filter design and filtering, weighted spectra.
--  Port of src/weighting.rs. Poles are Long_Float; A and C evaluate in Long_Float and
--  round once to Real.
with Interfaces;
with Ricemath_Acoustics.Bands;
with Ricemath_Acoustics.Numeric;
with Ricemath_Acoustics.Propagation;
with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Weighting_Curves with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Math is new Ricemath_Acoustics.Numeric (Real);
   package Band_Math is new Ricemath_Acoustics.Bands (Real);
   subtype Vector is Math.Vector;
   subtype Result is Math.Result;
   type Section is array (1 .. 6) of Real;
   type Sections is array (Positive range <>) of Section;
   type State_Pair is array (1 .. 2) of Real;
   type States is array (Positive range <>) of State_Pair;

   --  A(f) = (((2 - 2 L(f1/f)) - L(f2/f)) - L(f3/f)) - 2 L(f/f4), L(x) = 10 log10(1+x^2); dB, Hz.
   --  Invalid_Input: frequency (finite, above 0). No_Value: result not finite in Real.
   function A_Weighting (Frequency : Real) return Result;
   --  C(f) = (0.062 - 2 L(f1/f)) - 2 L(f/f4); dB, Hz. Same errors as A_Weighting.
   function C_Weighting (Frequency : Real) return Result;
   --  A, C or exactly 0 (Z); dB, Hz. Invalid_Input: frequency, also for Z. No_Value: A, C only.
   function Frequency_Weighting
     (Kind : Weighting; Frequency : Real) return Result;
   --  Sections [b0,b1,b2,1,a1,a2] with matched poles exp(-2 pi F/fs) and a last numerator fitted
   --  at 0, 0.32 m and 0.45 m (m = min (fs, 48000)); computed in Long_Float, normalised at 1 kHz.
   --  Count = 3 (A), 2 (C), 0 (Z); only that prefix of Sos is written.
   --  Invalid_Input in order: sample_rate (above 0), sample_rate (above 2000), sos (too short).
   --  No_Value: unrepresentable design.
   procedure Weighting_Filter
     (Kind        : Weighting;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error);
   --  10 sum (log10 |B|^2 - log10 |A|^2) over sections at Frequency; dB, Hz.
   --  Invalid_Input in order: sos (nonfinite, a0 /= 1), frequency, sample_rate, frequency
   --  (at or above Nyquist). No_Value: zero or nonfinite response.
   function Sos_Response_Db
     (Sos : Sections; Frequency, Sample_Rate : Real) return Result;
   --  Transposed direct form II over Input, state kept across calls.
   --  Invalid_Input in order: sos, state (short or nonfinite), input, out (short).
   --  No_Value: overflow; earlier output and state stay written.
   procedure Sos_Filter
     (Sos      : Sections;
      State    : in out States;
      Input    : Vector;
      Out_Data : in out Vector;
      Err      : out Error);
   --  Out(i) = Band_Levels(i) + weighting at the exact centre of band First_Index + i.
   --  Invalid_Input in order: fraction, band_levels, out. No_Value: centre or result.
   procedure Weighted_Band_Levels
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Band_Levels : Vector;
      Out_Data    : in out Vector;
      Err         : out Error);
   --  max + 10 log10 (sum 10^((level - max)/10)) of the weighted levels; dB.
   --  Invalid_Input in order: fraction, band_levels. No_Value: centre or result.
   function Weighted_Total_Level
     (Kind        : Weighting;
      Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Band_Levels : Vector) return Result;

   --  Butterworth band-pass of one fractional-octave band as Order sections
   --  [b0,b1,b2,1,a1,a2], b = g [1,0,-1], g in section 1 only. Bilinear transform
   --  with prewarped edges of Band_Edges; Sample_Rate in Hz. Count = Order; only that
   --  prefix of Sos is written. Invalid_Input in order: fraction (zero), order (1 to 4),
   --  sample_rate (above 0 and above twice the upper edge), sos (shorter than order).
   --  No_Value: an edge or a coefficient is not finite.
   procedure Band_Filter
     (Fraction    : Band_Math.Fraction_Type;
      Index       : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error);

   --  Measured overloads of A_Weighting and C_Weighting: one Measured frequency. The value has
   --  the same bits as the plain result. R is the 1 x 1 correlation matrix (identity when omitted).
   --  The curves have no seam: the derivative is analytic at the poles.
   package U is new Ricemath_Acoustics.Uncertain (Real);
   package Prop is new Ricemath_Acoustics.Propagation (Real, Math, U);
   subtype Measured is U.Measured;
   subtype Matrix is U.Matrix;
   subtype Measured_Result is Prop.Measured_Result;
   function Measure (Value, Std_Dev : Real) return Measured renames U.Measure;
   function Exact (Value : Real) return Measured renames U.Exact;
   No_Correlation : Matrix renames U.No_Correlation;
   function Image (M : Measured_Result) return String renames Prop.Image;

   function A_Weighting
     (Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function C_Weighting
     (Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   --  Z gives 0 with standard deviation 0 and gradient 0; A and C as above.
   function Frequency_Weighting
     (Kind : Weighting; Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
end Ricemath_Acoustics.Weighting_Curves;
