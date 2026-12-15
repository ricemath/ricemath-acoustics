with Ada.Numerics;
with Ada.Containers.Generic_Array_Sort;

package body Ricemath_Acoustics.Levels
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   use Math;
   function Sample_Level
     (Pressures : Vector; Reference, Rate : Real; Exposure : Boolean)
      return Result;
   function Sample_Level
     (Pressures : Vector; Reference, Rate : Real; Exposure : Boolean)
      return Result
   is
      E               : Error := Slice_Error ("pressures", Pressures);
      M, S, N, Scaled : Real := 0.0;
   begin
      if Exposure then
         Check ("sample_rate", Rate, E);
      end if;
      Check ("reference", Reference, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for P of Pressures loop
         M := Real'Max (M, abs P);
      end loop;
      if M <= 0.0 then
         return Failure (No_Value_Error ("all pressures are zero"));
      end if;
      for P of Pressures loop
         Scaled := P / M;
         S := S + Scaled * Scaled;
         N := N + 1.0;
      end loop;
      return
        Make
          (20.0
           * Fn.Log (M / Reference, 10.0)
           + 10.0 * Fn.Log (S / (if Exposure then Rate else N), 10.0));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Sample_Level;
   function Equivalent_Level
     (Pressures : Vector; Reference : Real) return Result
   is (Sample_Level (Pressures, Reference, 1.0, False));
   function Exposure_Level
     (Pressures : Vector; Sample_Rate, Reference : Real) return Result
   is (Sample_Level (Pressures, Reference, Sample_Rate, True));
   function Exposure_Level_From_Leq (Leq, Duration : Real) return Result is
      E : Error;
   begin
      Check ("leq", Leq, E, False);
      Check ("duration", Duration, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make (Leq + 10.0 * Fn.Log (Duration, 10.0));
   exception
      when Constraint_Error =>
         return Missing;
   end Exposure_Level_From_Leq;
   function Before (A, B : Real) return Boolean
   is (A > B
       or else (A = B
                and then Real'Copy_Sign (1.0, A) > Real'Copy_Sign (1.0, B)));
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Positive, Real, Vector, Before);
   procedure Exceedance_Level
     (Levels : in out Vector; Percent : Real; Value : out Result)
   is
      E               : Error := Slice_Error ("levels", Levels);
      N, Rank, Target : Real := 0.0;
   begin
      Check ("percent", Percent, E, False);
      if E.Kind = Ok and then (Percent < 0.0 or else Percent > 100.0) then
         E := Invalid ("percent", "must be between 0 and 100");
      end if;
      if E.Kind /= Ok then
         Value := Failure (E);
         return;
      end if;
      Sort (Levels);
      for L of Levels loop
         N := N + 1.0;
      end loop;
      Target := Percent * N;
      for L of Levels loop
         Rank := Rank + 1.0;
         Value := Make (L);
         exit when 100.0 * Rank >= Target;
      end loop;
   end Exceedance_Level;
end Ricemath_Acoustics.Levels;
