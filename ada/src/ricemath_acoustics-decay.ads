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

   type Decay_Range is (Early_Decay, T20, T30);
   --  EDT 0 to -10 dB, T20 -5 to -25 dB, T30 -5 to -35 dB.

   --  Reverberation time -60 / slope, in seconds, over the samples of the decay
   --  curve with End_Db <= EDC <= Start_Db (least-squares slope). Scratch holds the
   --  curve and must be at least as long as Impulse.
   --  Invalid_Input in order: impulse, sample_rate, start_db (finite, at most 0),
   --  end_db (finite, below start_db), scratch. No_Value: zero impulse, curve does
   --  not reach end_db, fewer than 2 points, slope not negative, nonfinite time.
   procedure Decay_Time_Between
     (Impulse                       : Vector;
      Sample_Rate, Start_Db, End_Db : Real;
      Scratch                       : in out Vector;
      Value                         : out Real;
      Status                        : out Error);
   --  Same as Decay_Time_Between with the bounds of one standard range.
   procedure Decay_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Kind        : Decay_Range;
      Scratch     : in out Vector;
      Value       : out Real;
      Status      : out Error);

   --  C = 10 log10 (Ee / El), dB. Sample i is early when i + 1/2 is below
   --  Early_Time * Sample_Rate. Invalid_Input in order: impulse, sample_rate,
   --  early_time (finite, above 0). No_Value: zero impulse, Ee or El is 0.
   procedure Clarity
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      Value                   : out Real;
      Status                  : out Error);
   --  D = Ee / (Ee + El), a fraction in [0, 1]. Same errors, but an empty
   --  early or late part is valid.
   procedure Definition
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      Value                   : out Real;
      Status                  : out Error);
   --  Ts = sum (i h(i)**2) / (sample_rate sum h(i)**2), seconds.
   procedure Centre_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Value       : out Real;
      Status      : out Error);
end Ricemath_Acoustics.Decay;
