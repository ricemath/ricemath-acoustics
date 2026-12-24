--  Air as an ideal gas: sound speed, density, impedance and wavelength. Port of src/air.rs.
--  Units: kelvin, pascal, kg/m^3, m/s, rayl. Errors are values (Result), not exceptions.

with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Air with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit does float arithmetic and uses elementary functions.
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Real := 0.0;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;
   --  c = sqrt (gamma R T / M), computed as sqrt (K_C T). T in kelvin, result in m/s.
   --  Errors: Invalid_Input "temperature"; No_Value on a nonfinite result.
   function Speed_Of_Sound_Air (Temperature : Real) return Result;
   --  rho = p M / (R T), computed as p K_RHO / T. Kelvin, pascal, result in kg/m^3.
   --  Errors: Invalid_Input "temperature", then "pressure"; No_Value.
   function Air_Density (Temperature, Pressure : Real) return Result;
   --  M = M_air + x (M_water - M_air), x the vapour mole fraction in [0, 1]; result kg/mol.
   --  Errors: Invalid_Input "vapour_fraction"; No_Value.
   function Molar_Mass_Humid_Air (Vapour_Fraction : Real) return Result;
   --  gamma = 1 + 2 / (5 + x), dimensionless; x is the vapour mole fraction.
   --  Errors: Invalid_Input "vapour_fraction"; No_Value.
   function Heat_Capacity_Ratio_Humid_Air
     (Vapour_Fraction : Real) return Result;
   --  c = sqrt (gamma R T / M) for humid air, kelvin, result in m/s.
   --  Errors: Invalid_Input "temperature", then "vapour_fraction"; No_Value.
   function Speed_Of_Sound_Humid_Air
     (Temperature, Vapour_Fraction : Real) return Result;
   --  rho = p M / (R T) for humid air, kelvin and pascal, result in kg/m^3.
   --  Errors: Invalid_Input "temperature", "pressure", "vapour_fraction"; No_Value.
   function Humid_Air_Density
     (Temperature, Pressure, Vapour_Fraction : Real) return Result;
   --  Z = rho c = p sqrt (K_Z / T), kelvin and pascal, result in rayl (Pa s/m).
   --  Errors: Invalid_Input "temperature", then "pressure"; No_Value.
   function Characteristic_Impedance_Air
     (Temperature, Pressure : Real) return Result;
   --  lambda = speed / frequency, m/s and Hz give metres.
   --  Errors: Invalid_Input "speed", then "frequency"; No_Value.
   function Wavelength (Speed, Frequency : Real) return Result;

   --  Measured overloads: same names, one Measured per real input in plain argument order.
   --  The value has the same bits as the plain result. R is the correlation matrix
   --  (identity when omitted). Plain calls do not change.
   package U is new Ricemath_Acoustics.Uncertain (Real);
   subtype Measured is U.Measured;
   subtype Matrix is U.Matrix;
   function Measure (Value, Std_Dev : Real) return Measured renames U.Measure;
   function Exact (Value : Real) return Measured renames U.Exact;
   No_Correlation : Matrix renames U.No_Correlation;

   --  The result of a Measured call: value, std_dev, the gradient (also for an exact
   --  input) and the Note of the output. Errors of the plain call keep their kind and reason.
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

   function Speed_Of_Sound_Air
     (Temperature : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Air_Density
     (Temperature, Pressure : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Molar_Mass_Humid_Air
     (Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Heat_Capacity_Ratio_Humid_Air
     (Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Speed_Of_Sound_Humid_Air
     (Temperature, Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Humid_Air_Density
     (Temperature, Pressure, Vapour_Fraction : Measured;
      R                                      : Matrix := No_Correlation)
      return Measured_Result;
   function Characteristic_Impedance_Air
     (Temperature, Pressure : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
   function Wavelength
     (Speed, Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result;
end Ricemath_Acoustics.Air;
