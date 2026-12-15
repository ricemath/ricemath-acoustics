--  Decibel arithmetic. Ratios are dimensionless; levels are in dB.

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
end Ricemath_Acoustics.Db;
