--  Schroeder energy decay with compensated backward integration.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Decay with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   type Vector is array (Integer range <>) of Real;
   --  EDC(i) = 10 log10(sum(j>=i) h(j)**2 / sum h(j)**2), in dB.
   --  Invalid_Input: empty/nonfinite impulse, short output; No_Value: zero impulse.
   procedure Schroeder_Decay
     (Impulse : Vector; Output : in out Vector; Status : out Error);
end Ricemath_Acoustics.Decay;
