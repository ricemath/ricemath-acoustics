--  Levels of a recording: octave-band levels, total level and level series.
--  Port of src/recording.rs. The caller gives the work memory; an error is a value.
with Interfaces;
with Ricemath_Acoustics.Weighting_Curves;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Recording with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit uses float arithmetic and elementary functions.
   package W is new Ricemath_Acoustics.Weighting_Curves (Real);
   package Math renames W.Math;
   package Band_Math renames W.Band_Math;
   subtype Vector is Math.Vector;
   subtype Result is Math.Result;
   subtype Section is W.Section;
   subtype Sections is W.Sections;
   subtype State_Pair is W.State_Pair;
   subtype States is W.States;

   --  Sample rate in Hz, calibration in pascal per sample unit, reference pressure in Pa.
   type Setup is record
      Sample_Rate : Real;
      Calibration : Real;
      Reference   : Real;
   end record;

   type Index_Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Index : Band_Math.Index_Type := 0;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;

   --  Highest band whose upper edge is below Sample_Rate/2. Invalid_Input: fraction, sample_rate.
   --  No_Value: no band below the Nyquist frequency.
   function Highest_Band_Index
     (Fraction : Band_Math.Fraction_Type; Sample_Rate : Real)
      return Index_Result;
   --  known_rms / rms (samples): pascal per sample unit. Invalid_Input: samples, known_rms.
   --  No_Value: all samples are zero.
   function Calibration_Factor
     (Samples : Vector; Known_Rms : Real) return Result;
   --  20/ln(10) * calibration_u / calibration; dB. Invalid_Input: calibration, calibration_u.
   function Calibration_Level_U
     (Calibration, Calibration_U : Real) return Result;
   --  Order sections for each band of Sos'Length / Order bands, from First_Index.
   --  Invalid_Input: order (1 to 4), sos; the errors of Band_Filter follow.
   procedure Band_Bank_Design
     (Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Sample_Rate : Real;
      Sos         : in out Sections;
      Count       : out Natural;
      Err         : out Error);
   --  Filters each sample, scales it by Calibration and adds the square to Energy.
   --  Any split of a recording gives the same bits. Invalid_Input: calibration, energy.
   --  No_Value: nonfinite sum.
   procedure Weighted_Energy_Accumulate
     (Sos         : Sections;
      State       : in out States;
      Samples     : Vector;
      Calibration : Real;
      Energy      : in out Real;
      Err         : out Error);
   --  One energy for each band of Order sections in Sos.
   --  Invalid_Input: order, sos, state, energy, calibration.
   procedure Band_Bank_Accumulate
     (Order       : Interfaces.Unsigned_32;
      Sos         : Sections;
      State       : in out States;
      Samples     : Vector;
      Calibration : Real;
      Energy      : in out Vector;
      Err         : out Error);
   --  10 log10 (energy / count / reference^2); dB. Invalid_Input: energy, count, reference, out.
   --  No_Value: a band has no energy.
   procedure Band_Bank_Levels
     (Energy    : Vector;
      Count     : Natural;
      Reference : Real;
      Out_Data  : in out Vector;
      Err       : out Error);
   --  Level in dB of each of Out_Data'Length bands from First_Index. Sos and State are work
   --  memory of Out_Data'Length * Order entries. Invalid_Input: samples, setup, order, out, sos,
   --  state. No_Value: a band has no energy.
   procedure Recording_Band_Levels
     (Fraction    : Band_Math.Fraction_Type;
      First_Index : Band_Math.Index_Type;
      Order       : Interfaces.Unsigned_32;
      Samples     : Vector;
      Config      : Setup;
      Sos         : in out Sections;
      State       : in out States;
      Out_Data    : in out Vector;
      Err         : out Error);
   --  Level in dB of the whole recording through A, C or Z. Sos and State hold 3 entries.
   --  Invalid_Input: samples, reference, work memory, sample rate. No_Value: no energy.
   function Recording_Total_Level
     (Kind    : Weighting;
      Samples : Vector;
      Config  : Setup;
      Sos     : in out Sections;
      State   : in out States) return Result;
   --  Time-weighted level in dB after each sample; Time_Constant 0.125 s is Fast, 1 s is Slow.
   --  Silence gives Real'First-like negative infinity is not used: Silent is set instead.
   --  Out_Data (i) is -Infinity for silence when Real'Machine_Overflows is False, else Real'First.
   procedure Recording_Level_Series
     (Kind          : Weighting;
      Samples       : Vector;
      Config        : Setup;
      Time_Constant : Real;
      Sos           : in out Sections;
      State         : in out States;
      Out_Data      : in out Vector;
      Err           : out Error);
end Ricemath_Acoustics.Recording;
