--  Sampled pressure levels and nearest-rank exceedance levels.
with Ricemath_Acoustics.Numeric;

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
   --  Rank max(1,ceil(percent*n/100)), dB; sorts the caller's levels descending.
   --  Invalid_Input: empty/nonfinite levels or percent outside [0,100]; no mutation on error.
   procedure Exceedance_Level
     (Levels : in out Vector; Percent : Real; Value : out Result);
end Ricemath_Acoustics.Levels;
