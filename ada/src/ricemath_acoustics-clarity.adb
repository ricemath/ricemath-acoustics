with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Clarity
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: scaled Kahan sums use floating point.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Failure (E : Error) return Result
   is (if E.Kind = Invalid_Input
       then (Kind => Invalid_Input, Err => E)
       else (Kind => No_Value, Err => E));
   type Acc is record
      Sum          : Real := 0.0;
      Compensation : Real := 0.0;
   end record;
   procedure Add (S : in out Acc; Term : Real);
   procedure Add (S : in out Acc; Term : Real) is
      Y     : constant Real := Term - S.Compensation;
      Total : constant Real := S.Sum + Y;
   begin
      S.Compensation := (Total - S.Sum) - Y;
      S.Sum := Total;
   end Add;
   function Metric
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real; Mode : Natural)
      return Result;
   function Metric
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real; Mode : Natural)
      return Result
   is
      Early, Late, Energy, Moment : Acc;
      Peak, Index                 : Real := 0.0;
      Limit, V                    : Real;
   begin
      if Impulse'Length = 0 then
         return Failure (Invalid ("impulse", "must not be empty"));
      end if;
      for H of Impulse loop
         if not Finite (H) then
            return Failure (Invalid ("impulse", "each value must be finite"));
         end if;
      end loop;
      if not Finite (Sample_Rate) or else Sample_Rate <= 0.0 then
         return
           Failure
             (Invalid ("sample_rate", "must be finite and greater than 0"));
      end if;
      if Mode /= 2 and then (not Finite (Early_Time) or else Early_Time <= 0.0)
      then
         return
           Failure
             (Invalid ("early_time", "must be finite and greater than 0"));
      end if;
      for H of Impulse loop
         Peak := Real'Max (Peak, abs H);
      end loop;
      if Peak <= 0.0 then
         return Failure (No_Value_Error ("the impulse is zero"));
      end if;
      Limit := Early_Time * Sample_Rate;
      for H of Impulse loop
         declare
            Scaled : constant Real := H / Peak;
            G      : constant Real := Scaled * Scaled;
         begin
            if Index + 0.5 < Limit then
               Add (Early, G);
            else
               Add (Late, G);
            end if;
            Add (Energy, G);
            Add (Moment, Index * G);
            Index := Index + 1.0;
         end;
      end loop;
      case Mode is
         when 0      =>
            if Early.Sum <= 0.0 or else Late.Sum <= 0.0 then
               return
                 Failure
                   (No_Value_Error
                      ("the early energy or the late energy is zero"));
            end if;
            V := Early.Sum / Late.Sum;
            if Finite (V) and then V > 0.0 then
               V := 10.0 * Fn.Log (V, 10.0);
            else
               return
                 Failure
                   (No_Value_Error
                      ("the result is not a finite value of the type"));
            end if;

         when 1      =>
            V := Early.Sum / (Early.Sum + Late.Sum);

         when others =>
            V := Moment.Sum / (Energy.Sum * Sample_Rate);
      end case;
      if not Finite (V) then
         return
           Failure
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return (Kind => Ok, Value => V);
   end Metric;
   function Clarity
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real) return Result
   is (Metric (Impulse, Sample_Rate, Early_Time, 0));
   function Definition
     (Impulse : Real_Array; Sample_Rate, Early_Time : Real) return Result
   is (Metric (Impulse, Sample_Rate, Early_Time, 1));
   function Centre_Time
     (Impulse : Real_Array; Sample_Rate : Real) return Result
   is (Metric (Impulse, Sample_Rate, 1.0, 2));
end Ricemath_Acoustics.Clarity;
