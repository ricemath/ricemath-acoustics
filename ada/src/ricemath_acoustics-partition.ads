--  Transmission loss of a limp partition and plate critical frequency.
with Ricemath_Acoustics.Numeric;
with Ricemath_Acoustics.Propagation;
with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Partition with SPARK_Mode => Off is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Math is new Ricemath_Acoustics.Numeric (Real);
   subtype Result is Math.Result;
   --  10 log10(1+a*a), a=pi*f*m/Z; dB, kg/m**2, Hz, rayl.
   --  Invalid_Input: nonpositive/nonfinite inputs in order; No_Value: nonfinite a or result.
   function Mass_Law_Normal
     (Surface_Mass, Frequency, Impedance : Real) return Result;
   --  -10 log10(log1p(q/(1+y*y))/q); q=(a*sin(angle))**2, y=a*cos(angle).
   --  Same units/errors; angle in (0,pi/2] radians; No_Value also for nonfinite q.
   function Mass_Law_Diffuse
     (Surface_Mass, Frequency, Impedance, Limit_Angle : Real) return Result;
   --  c*c/(2*pi*h)*sqrt(12*rho*(1-nu)*(1+nu)/E), Hz; SI inputs, nu dimensionless.
   --  Invalid_Input: nonpositive/nonfinite c,h,E,rho or nu outside [0,1); No_Value: nonfinite result.
   function Critical_Frequency
     (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Real)
      return Result;

   --  Measured overloads: same names, one Measured per real input in plain argument order.
   --  The value has the same bits as the plain result. R is the correlation matrix
   --  (identity when omitted). Plain calls do not change.
   package U is new Ricemath_Acoustics.Uncertain (Real);
   package Prop is new Ricemath_Acoustics.Propagation (Real, Math, U);
   subtype Measured is U.Measured;
   subtype Matrix is U.Matrix;
   subtype Measured_Result is Prop.Measured_Result;
   function Measure (Value, Std_Dev : Real) return Measured renames U.Measure;
   function Exact (Value : Real) return Measured renames U.Exact;
   No_Correlation : Matrix renames U.No_Correlation;
   function Image (M : Measured_Result) return String renames Prop.Image;

   function Mass_Law_Normal
     (Surface_Mass, Frequency, Impedance : Measured;
      R                                  : Matrix := No_Correlation)
      return Measured_Result;
   --  Seam: a limit angle whose sin is tiny gives a corner (u + step, near_limit) or a jump
   --  (Unavailable_Output), as the Rust core does.
   function Mass_Law_Diffuse
     (Surface_Mass, Frequency, Impedance, Limit_Angle : Measured;
      R                                               : Matrix :=
        No_Correlation) return Measured_Result;
   function Critical_Frequency
     (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Measured;
      R                                                        : Matrix :=
        No_Correlation) return Measured_Result;
end Ricemath_Acoustics.Partition;
