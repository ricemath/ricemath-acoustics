--  Scaled, compensated impulse energy metrics. Sample zero is direct sound.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Clarity with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit uses float arithmetic and elementary functions.
   type Real_Array is array (Integer range <>) of Real;
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Real := 0.0;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;
   --  C=10 log10(Ee/El), dB; early samples satisfy i+1/2 < early_time*sample_rate.
   --  Invalid_Input: impulse, sample_rate (Hz), early_time (s), in order.
   --  No_Value: zero impulse, zero early or late energy, or nonfinite result.
   function Clarity
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real) return Result;
   --  D=Ee/(Ee+El), a fraction; same split, units and input errors as clarity.
   --  No_Value: zero impulse or nonfinite result; empty early or late parts are valid.
   function Definition
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real) return Result;
   --  Ts=sum(i*h_i^2)/(sample_rate*sum(h_i^2)), seconds, sample_rate in Hz.
   --  Invalid_Input: impulse then sample_rate. No_Value: zero impulse or nonfinite result.
   function Centre_Time
     (Impulse : Real_Array; Sample_Rate : Real) return Result;
end Ricemath_Acoustics.Clarity;
