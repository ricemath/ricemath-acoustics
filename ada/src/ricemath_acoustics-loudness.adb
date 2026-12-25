package body Ricemath_Acoustics.Loudness with SPARK_Mode => Off is
   use Math;

   C64_Shelf     : constant array (1 .. 6) of Long_Float :=
     [1.53512485958697, -2.69169618940638, 1.19839281085285,
      1.0, -1.69065929318241, 0.73248077421585];
   C64_High_Pass : constant array (1 .. 6) of Long_Float :=
     [1.0, -2.0, 1.0, 1.0, -1.99004745483398, 0.99007225036621];

   type Triple is array (1 .. 3) of Real;

   function Log10 (X : Real) return Real;
   function Negative_Infinity return Real;
   function Absolute_Gate return Real;
   function Retarget (P0, P1, P2, C_From, C_To : Real) return Triple;
   function Stage
     (Table : array_of_long; Sample_Rate : Real) return Section;
   function Step
     (Sos : K_Sections; St : in out Channel_State; X : Real) return Real;
   function Block_Power
     (Segments : Vector; J : Natural) return Real;
   function Recent (M : Meter; N : Positive) return Real;
   procedure Finish_Segment (M : in out Meter; Power : Real);
   function Window_Loudness (M : Meter; Window : Positive) return Result;
   procedure Totals
     (M         : Meter;
      Floor     : Real;
      Use_Floor : Boolean;
      Sum       : out Real;
      Count     : out Long_Long_Integer);
end Ricemath_Acoustics.Loudness;
