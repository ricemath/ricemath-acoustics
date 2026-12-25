--  Reverberation time, room constant and room modes. Port of src/room.rs.
with Interfaces;
with Ricemath_Acoustics.Numeric;
with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Room with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Math is new Ricemath_Acoustics.Numeric (Real);
   subtype Vector is Math.Vector;
   subtype Result is Math.Result;
   type Triple is array (1 .. 3) of Real;
   type Orders is array (1 .. 3) of Interfaces.Unsigned_32;

   --  A = sum S_i alpha_i, summed in slice order; areas and result in one area unit.
   --  Invalid_Input in order: areas (empty, nonfinite, negative), coefficients (empty,
   --  nonfinite, length, outside [0, 1]). No_Value: nonfinite sum.
   function Absorption_Area (Areas, Coefficients : Vector) return Result;
   --  A / sum S_i, no unit. Same errors as Absorption_Area; No_Value: total area 0.
   function Mean_Absorption_Coefficient
     (Areas, Coefficients : Vector) return Result;
   --  T = K V / (c (A + 4 m V)), K = 24 ln 10; seconds for m3, m2, m/s and 1/m.
   --  Invalid_Input in order: volume, absorption_area (at least 0), speed,
   --  attenuation (at least 0). No_Value: zero denominator, nonfinite time.
   function Sabine_Reverberation_Time
     (Volume, Absorption_Area, Speed, Attenuation : Real) return Result;
   --  T = K V / (c (-S ln(1 - alpha) + 4 m V)); seconds. Uses ln_1p(-alpha).
   --  Invalid_Input in order: volume, surface_area, mean_coefficient ([0, 1]),
   --  speed, attenuation. No_Value: zero denominator, nonfinite time.
   function Eyring_Reverberation_Time
     (Volume, Surface_Area, Mean_Coefficient, Speed, Attenuation : Real)
      return Result;
   --  A = K V / (c T) - 4 m V; m2 for m3, s, m/s and 1/m.
   --  Invalid_Input in order: volume, reverberation_time, speed, attenuation.
   --  No_Value: air absorption alone exceeds the target (A < 0), nonfinite.
   function Sabine_Absorption_Area
     (Volume, Reverberation_Time, Speed, Attenuation : Real) return Result;
   --  alpha = -expm1(-(K V / (c T) - 4 m V) / S); no unit.
   --  Invalid_Input in order: volume, surface_area, reverberation_time, speed,
   --  attenuation. No_Value: air absorption alone exceeds the target, nonfinite.
   function Eyring_Mean_Coefficient
     (Volume, Surface_Area, Reverberation_Time, Speed, Attenuation : Real)
      return Result;
   --  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V)); seconds.
   --  Invalid_Input in order: volume, areas and coefficients, speed, attenuation.
   --  No_Value: zero denominator, nonfinite time.
   function Millington_Reverberation_Time
     (Volume : Real; Areas, Coefficients : Vector; Speed, Attenuation : Real)
      return Result;
   --  R = A / (1 - alpha); m2. Invalid_Input in order: absorption_area (above 0),
   --  mean_coefficient ([0, 1] and below 1). No_Value: nonfinite result.
   function Room_Constant
     (Absorption_Area, Mean_Coefficient : Real) return Result;
   --  d = sqrt(Q) / (4 sqrt(pi)) sqrt(R); m. Invalid_Input in order: directivity,
   --  room_constant (above 0). No_Value: nonfinite result.
   function Critical_Distance
     (Directivity, Room_Constant : Real) return Result;
   --  L = Lw + 10 / ln 10 ln(Q / (4 pi r2) + 4 / R), dB, summed in the log domain.
   --  Invalid_Input in order: power_level, directivity, distance, room_constant
   --  (each above 0). No_Value: nonfinite result.
   function Direct_Reverberant_Level
     (Power_Level, Directivity, Distance, Room_Constant : Real) return Result;
   --  f = c sqrt(c T / V) / (2 sqrt(ln 10)); Hz for s, m3 and m/s. Falls back
   --  to the log domain on overflow. Invalid_Input in order: reverberation_time,
   --  volume, speed (above 0). No_Value: nonfinite or zero result.
   function Schroeder_Frequency
     (Reverberation_Time, Volume, Speed : Real) return Result;
   --  f = (c / 2) sqrt(sum (n_i / L_i)**2), scaled by the largest term; Hz.
   --  Invalid_Input in order: lengths (above 0), speed. No_Value: all orders 0.
   function Rectangular_Mode_Frequency
     (Lengths : Triple; Order : Orders; Speed : Real) return Result;
   --  N = q ((4/3 pi V q + pi S / 4) q + L / 8), q = f / c; no unit.
   --  Invalid_Input in order: volume, area, edge_length (above 0), frequency
   --  (at least 0), speed (above 0). No_Value: nonfinite result.
   function Mode_Count
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result;
   --  dN/df = ((4 pi V q + pi S / 2) q + L / 8) / c; s per Hz. Same errors.
   function Modal_Density
     (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result;
   --  4 V / S, m. Invalid_Input in order: volume, area (above 0).
   function Mean_Free_Path (Volume, Area : Real) return Result;
   --  T = (24 ln 10 / c) (V / S) sum (S_i / S) / -ln(1 - alpha_i); seconds.
   --  Terms with alpha = 1 are skipped. Invalid_Input in order: volume, areas,
   --  coefficients (above 0 and at most 1), speed. No_Value: nonfinite.
   function Fitzroy_Reverberation_Time
     (Volume : Real; Areas, Coefficients : Triple; Speed : Real) return Result;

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

   function Sabine_Reverberation_Time
     (Volume, Absorption_Area, Speed, Attenuation : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result;
   function Eyring_Reverberation_Time
     (Volume, Surface_Area, Mean_Coefficient, Speed, Attenuation : Measured;
      R                                                          : Matrix :=
        No_Correlation) return Measured_Result;
   function Sabine_Absorption_Area
     (Volume, Reverberation_Time, Speed, Attenuation : Measured;
      R                                              : Matrix :=
        No_Correlation) return Measured_Result;
   function Eyring_Mean_Coefficient
     (Volume, Surface_Area, Reverberation_Time, Speed, Attenuation : Measured;
      R                                                            : Matrix :=
        No_Correlation) return Measured_Result;
   function Room_Constant
     (Absorption_Area, Mean_Coefficient : Measured;
      R                                 : Matrix := No_Correlation)
      return Measured_Result;
   function Critical_Distance
     (Directivity, Room_Constant : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Schroeder_Frequency
     (Reverberation_Time, Volume, Speed : Measured;
      R                                 : Matrix := No_Correlation)
      return Measured_Result;
   function Mean_Free_Path
     (Volume, Area : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Direct_Reverberant_Level
     (Power_Level, Directivity, Distance, Room_Constant : Measured;
      R                                                 : Matrix :=
        No_Correlation) return Measured_Result;
   function Mode_Count
     (Volume, Area, Edge_Length, Frequency, Speed : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result;
   function Modal_Density
     (Volume, Area, Edge_Length, Frequency, Speed : Measured;
      R                                           : Matrix := No_Correlation)
      return Measured_Result;
end Ricemath_Acoustics.Room;
