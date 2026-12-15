--  Schroeder energy decay and least-squares reverberation times.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Decay with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   type Vector is array (Integer range <>) of Real;
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Real := 0.0;

         when others =>
            Err : Error;
      end case;
   end record;
   --  EDC(i) = 10 log10(sum(j>=i) h(j)**2 / sum h(j)**2), in dB.
   --  Invalid_Input: empty/nonfinite impulse, short output; No_Value: zero impulse.
   procedure Schroeder_Decay
     (Impulse : Vector; Output : in out Vector; Status : out Error);
   --  -60 / fitted slope in dB/s; sample rate in Hz. Errors as Decay_Time_Between.
   function Decay_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Window      : Decay_Range;
      Scratch     : in out Vector) return Result;
   --  -60 / (slope * sample_rate), fitted between finite end_db < start_db <= 0, in seconds.
   --  Invalid_Input checks impulse, sample_rate, start_db, end_db, scratch in order.
   --  No_Value: zero impulse, end not reached, fewer than two points, bad slope or nonfinite time.
   function Decay_Time_Between
     (Impulse                       : Vector;
      Sample_Rate, Start_Db, End_Db : Real;
      Scratch                       : in out Vector) return Result;
end Ricemath_Acoustics.Decay;
