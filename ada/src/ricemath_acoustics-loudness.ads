with Ricemath_Acoustics.Numeric;

--  Programme loudness in LUFS (ITU-R BS.1770 K-weighting, gated). Port of src/loudness.rs.
--  The library is not certified for any standard. An error is a value.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Loudness with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit uses float arithmetic and elementary functions.
   package Math is new Ricemath_Acoustics.Numeric (Real);
   subtype Vector is Math.Vector;
   subtype Result is Math.Result;

   type Layout is (Mono, Stereo, Surround_51);
   --  Channel order of Surround_51: L, R, C, LFE, Ls, Rs.
   function Channels_Of (Kind : Layout) return Positive;

   type Section is array (1 .. 6) of Real;
   type K_Sections is array (1 .. 2) of Section;
   type State_Pair is array (1 .. 2) of Real;
   type Channel_State is array (1 .. 2) of State_Pair;
   type Channel_States is array (Positive range <>) of Channel_State;
   --  One row for each channel, one column for each sample.
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   Block_Segments      : constant := 4;
   Short_Term_Segments : constant := 30;
   Bins                : constant := 1100;

   --  Gains 1 (L, R, C), 1.41 (Ls, Rs), 0 (LFE). Invalid_Input: weights (shorter than channels).
   procedure Channel_Weights
     (Kind    : Layout;
      Weights : in out Vector;
      Count   : out Natural;
      Err     : out Error);
   --  Shelf and high-pass sections for the rate in Hz; the table values at 48 kHz.
   --  Invalid_Input: sample_rate. No_Value: nonfinite coefficient.
   procedure K_Weighting_Design
     (Sample_Rate : Real; Sos : out K_Sections; Err : out Error);
   --  round (0.1 * rate) samples. Invalid_Input: sample_rate (5 Hz to 2e9 Hz).
   procedure Segment_Length
     (Sample_Rate : Real; Length : out Natural; Err : out Error);
   --  Weighted mean power of each complete 100 ms segment; Count is the number of segments.
   --  Invalid_Input: channels, weights, state, out. No_Value: fewer samples than one segment.
   procedure Segment_Powers
     (Channels    : Matrix;
      Weights     : Vector;
      Sample_Rate : Real;
      State       : in out Channel_States;
      Out_Data    : in out Vector;
      Count       : out Natural;
      Err         : out Error);
   --  -0.691 + 10 log10 (power); LKFS. Invalid_Input: power. No_Value: zero power.
   function Loudness_From_Power (Power : Real) return Result;
   --  10/ln(10) * power_u / power; LU. Invalid_Input: power, power_u.
   function Loudness_From_Power_U (Power, Power_U : Real) return Result;
   --  Loudness of each window of Window segments, sliding by one; silence gives -infinity.
   --  Invalid_Input: window, segments, out. No_Value: fewer segments than the window.
   procedure Windowed_Loudness
     (Segments : Vector;
      Window   : Natural;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error);
   procedure Momentary_Loudness_Series
     (Segments : Vector;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error);
   procedure Short_Term_Loudness_Series
     (Segments : Vector;
      Out_Data : in out Vector;
      Count    : out Natural;
      Err      : out Error);
   --  Gated loudness of the 100 ms segment powers. Invalid_Input: segments.
   --  No_Value: fewer than 4 segments or no block above a gate.
   function Integrated_Loudness (Segments : Vector) return Result;
   --  Integrated loudness of the channels; Segments is work memory of one value for each 100 ms.
   function Programme_Loudness
     (Channels    : Matrix;
      Kind        : Layout;
      Sample_Rate : Real;
      Segments    : in out Vector) return Result;

   --  A meter for a programme that arrives in pieces. Any split gives the same bits.
   type Ring_Type is array (0 .. Short_Term_Segments - 1) of Real;
   type Count_Array is array (0 .. Bins - 1) of Long_Long_Integer;
   type Power_Array is array (0 .. Bins - 1) of Real;
   type Weight_Array is array (1 .. 6) of Real;
   type State_Array is array (1 .. 6) of Channel_State;
   type Meter is record
      Sos        : K_Sections := [others => [others => 0.0]];
      Weights    : Weight_Array := [others => 0.0];
      Channels   : Natural := 0;
      Seg_Len    : Natural := 1;
      State      : State_Array := [others => [others => [0.0, 0.0]]];
      In_Segment : Natural := 0;
      Acc        : Real := 0.0;
      Ring       : Ring_Type := [others => 0.0];
      Head       : Natural := 0;
      Seen       : Natural := 0;
      Bin_Count  : Count_Array := [others => 0];
      Bin_Power  : Power_Array := [others => 0.0];
   end record;
   procedure Meter_Init
     (M : out Meter; Kind : Layout; Sample_Rate : Real; Err : out Error);
   --  One row for each channel, all of one length. Invalid_Input: channels, nonfinite value.
   procedure Process (M : in out Meter; Pieces : Matrix; Err : out Error);
   --  400 ms loudness. No_Value before 4 segments.
   function Momentary (M : Meter) return Result;
   --  3 s loudness. No_Value before 30 segments.
   function Short_Term (M : Meter) return Result;
   --  Gated loudness of everything processed. No_Value: no block above a gate.
   function Integrated (M : Meter) return Result;
end Ricemath_Acoustics.Loudness;
