--  Sampled pressure levels and exposure levels.
with Ricemath_Acoustics.Numeric;
with Ricemath_Acoustics.Propagation;
with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Levels with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Math is new Ricemath_Acoustics.Numeric (Real);
   subtype Vector is Math.Vector;
   subtype Result is Math.Result;
   --  10 log10(mean(p*p)/reference**2), dB; pressures and reference have the same unit.
   --  Invalid_Input: empty/nonfinite pressures, nonpositive/nonfinite reference.
   --  No_Value: zero pressures or nonfinite output.
   function Equivalent_Level
     (Pressures : Vector; Reference : Real) return Result;
   --  10 log10(sum(p*p)/sample_rate/reference**2), dB re 1 s; rate in Hz.
   --  Same errors; checks pressures, sample_rate, reference in order.
   function Exposure_Level
     (Pressures : Vector; Sample_Rate, Reference : Real) return Result;
   --  leq + 10 log10(duration), dB; duration in seconds.
   --  Invalid_Input: nonfinite leq, nonpositive/nonfinite duration; No_Value: nonfinite output.
   function Exposure_Level_From_Leq (Leq, Duration : Real) return Result;
   --  Value at rank ceil(percent*n/100) of the levels sorted high to low; dB, percent in [0,100].
   --  Sorts Values in place. Invalid_Input: levels (empty/nonfinite), percent (nonfinite, outside 0..100).
   function Exceedance_Level
     (Values : in out Vector; Percent : Real) return Result;
   --  y(i) = y(i-1) + g (p(i)**2 - y(i-1)), g = -expm1(-1/(rate tc)); Pa**2, rate in Hz, tc in s.
   --  Invalid_Input: pressures, sample_rate, time_constant, out (shorter); No_Value: nonfinite y.
   procedure Exponential_Mean_Squares
     (Pressures                  : Vector;
      Sample_Rate, Time_Constant : Real;
      Output                     : in out Vector;
      Status                     : out Error);
   --  20 log10(max|p|/ref) + 10 log10(max y), dB; same time-weighting as above.
   --  Invalid_Input in order: pressures, sample_rate, time_constant, reference; No_Value: zeros.
   function Max_Time_Weighted_Level
     (Pressures : Vector; Sample_Rate, Time_Constant, Reference : Real)
      return Result;
   --  20 log10(max|p|/ref), dB. Invalid_Input: pressures, reference; No_Value: all zero.
   function Peak_Level (Pressures : Vector; Reference : Real) return Result;
   --  10 log10(sum(t 10**(L/10))/t_ref), dB; durations and reference in one unit.
   --  Invalid_Input: levels, durations (empty, mismatch, negative), reference_duration.
   function Daily_Exposure_Level
     (Values, Durations : Vector; Reference_Duration : Real) return Result;
   --  100 sum(t/T) with T = Tc 2**((Lc-L)/q), only L >= threshold; percent. q = exchange rate in dB.
   --  Invalid_Input: levels, durations, criterion_level, criterion_duration, exchange_rate, threshold.
   function Noise_Dose
     (Values, Durations                                             : Vector;
      Criterion_Level, Criterion_Duration, Exchange_Rate, Threshold : Real)
      return Result;
   --  Tc 2**((Lc-L)/q), same unit as the criterion duration.
   --  Invalid_Input: level, criterion_level, criterion_duration, exchange_rate; No_Value: result.
   function Allowed_Duration
     (Level, Criterion_Level, Criterion_Duration, Exchange_Rate : Real)
      return Result;
   --  Lc + q (log10(dose) - 2)/log10(2), dB; dose in percent.
   --  Invalid_Input: dose (negative), criterion_level, exchange_rate; No_Value: dose 0.
   function Dose_To_Twa
     (Dose, Criterion_Level, Exchange_Rate : Real) return Result;

   --  Measured overloads: same names, one Measured per real input in plain argument order.
   --  The value has the same bits as the plain result. R is the correlation matrix
   --  (identity when omitted). Plain calls do not change.
   package U is new Ricemath_Acoustics.Uncertain (Real);
   package Prop is new Ricemath_Acoustics.Propagation (Real, Math, U);
   subtype Measured is U.Measured;
   subtype Matrix is U.Matrix;
   subtype Measured_Result is Prop.Measured_Result;
   function Measure (Value, Std_Dev : Real) return Measured renames U.Measure;
   function Exact (Value : Real) return Measured renames U.Exact;
   No_Correlation : Matrix renames U.No_Correlation;
   function Image (M : Measured_Result) return String renames Prop.Image;

   function Exposure_Level_From_Leq
     (Leq, Duration : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Allowed_Duration
     (Level, Criterion_Level, Criterion_Duration, Exchange_Rate : Measured;
      R                                                         : Matrix :=
        No_Correlation) return Measured_Result;
   function Dose_To_Twa
     (Dose, Criterion_Level, Exchange_Rate : Measured;
      R                                    : Matrix := No_Correlation)
      return Measured_Result;
end Ricemath_Acoustics.Levels;
