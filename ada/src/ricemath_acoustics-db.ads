--  Decibel arithmetic. Ratios are dimensionless; levels are in dB.

with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Db with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   type Vector is array (Positive range <>) of Real;
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Real := 0.0;

         when others =>
            Err : Error;
      end case;
   end record;
   --  10 log10(ratio); Invalid_Input for negative/nonfinite ratio; No_Value for zero.
   function Db_From_Power_Ratio (Ratio : Real) return Result;
   --  20 log10(ratio); Invalid_Input for negative/nonfinite ratio; No_Value for zero.
   function Db_From_Amplitude_Ratio (Ratio : Real) return Result;
   --  10**(level/10); Invalid_Input for nonfinite level; No_Value for overflow.
   function Power_Ratio_From_Db (Level : Real) return Result;
   --  10**(level/20); Invalid_Input for nonfinite level; No_Value for overflow.
   function Amplitude_Ratio_From_Db (Level : Real) return Result;
   --  10 log10(sum 10**(L/10)); Invalid_Input for empty/nonfinite levels; No_Value on overflow.
   function Db_Sum (Levels : Vector) return Result;
   --  10 log10(mean 10**(L/10)); same errors as Db_Sum, stable near zero dB.
   function Db_Mean (Levels : Vector) return Result;
   --  10 log10(10**(total/10)-10**(background/10)); checks total then background.
   --  Invalid_Input for nonfinite levels; No_Value for total <= background or nonfinite output.
   function Db_Difference (Total, Background : Real) return Result;

   type Level_At_Distance is record
      Level_Sum, Attenuation, Level, Above_Loudest : Real := 0.0;
      Loudest                                      : Natural := 0;
   end record;
   type Distance_Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Level_At_Distance;

         when others =>
            Err : Error;
      end case;
   end record;
   --  Free-field level at Distance metres; Loudest is a zero-based offset.
   --  Checks levels, reference distance, then distance; no input is changed.
   function Level_Sum_And_Distance
     (Levels : Vector; Reference_Distance, Distance : Real)
      return Distance_Result;

   --  Measured overloads: same names, one Measured per real input in plain argument order.
   --  The value has the same bits as the plain result. R is the correlation matrix
   --  (identity when omitted). Plain calls do not change.
   package U is new Ricemath_Acoustics.Uncertain (Real);
   subtype Measured is U.Measured;
   subtype Matrix is U.Matrix;
   function Measure (Value, Std_Dev : Real) return Measured renames U.Measure;
   function Exact (Value : Real) return Measured renames U.Exact;
   No_Correlation : Matrix renames U.No_Correlation;

   --  Value, std_dev, gradient (also for an exact input) and the note of the output.
   type Measured_Result
     (Kind : Status_Kind;
      N    : Natural)
   is record
      case Kind is
         when Ok =>
            Value    : Real;
            Std_Dev  : Real;
            Gradient : U.Gradient (1 .. N);
            Note     : U.Note;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;

   --  "value +/- std_dev" and, with a note, " (warning: near_limit: input)".
   function Image (M : Measured_Result) return String;

   function Db_From_Power_Ratio
     (Ratio : Measured; R : Matrix := No_Correlation) return Measured_Result;
   function Db_From_Amplitude_Ratio
     (Ratio : Measured; R : Matrix := No_Correlation) return Measured_Result;
   function Power_Ratio_From_Db
     (Level : Measured; R : Matrix := No_Correlation) return Measured_Result;
   function Amplitude_Ratio_From_Db
     (Level : Measured; R : Matrix := No_Correlation) return Measured_Result;
   function Db_Difference
     (Total, Background : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
end Ricemath_Acoustics.Db;
