with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Uncertain
  with SPARK_Mode => Off
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   procedure Check_Entries (R : Matrix; N : Natural);
   procedure Check_Semidefinite (R : Matrix; N : Natural);

   function Measure (Value, Std_Dev : Real) return Measured is
   begin
      if not (Finite (Std_Dev) and then Std_Dev >= 0.0) then
         raise Bad_Std_Dev with "std_dev is negative, infinite or NaN";
      end if;
      return (Value => Value, Std_Dev => Std_Dev);
   end Measure;

   function Bound
     (Name : String; Low, High : Real; Has_Low, Has_High : Boolean)
      return Limit
   is (Name     => To_Text (Name),
       Has_Low  => Has_Low,
       Low      => Low,
       Has_High => Has_High,
       High     => High);

   procedure Check_Std_Dev (Name : String; Std_Dev : Real) is
   begin
      if not (Finite (Std_Dev) and then Std_Dev >= 0.0) then
         raise Bad_Std_Dev
           with "std_dev of input `" & Name & "` is negative, infinite or NaN";
      end if;
   end Check_Std_Dev;

   procedure Check_Entries (R : Matrix; N : Natural) is
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            if not Finite (R (I, J)) then
               raise Bad_Correlation
                 with "correlation matrix has a value that is not finite";
            end if;
         end loop;
         if R (I, I) /= 1.0 then
            raise Bad_Correlation
              with "correlation matrix has a diagonal other than 1";
         end if;
         for J in 1 .. I - 1 loop
            if R (I, J) /= R (J, I) then
               raise Bad_Correlation
                 with "correlation matrix is not symmetric";
            end if;
         end loop;
      end loop;
   end Check_Entries;

   procedure Check_Semidefinite (R : Matrix; N : Natural) is
      L : array (1 .. N, 1 .. N) of Long_Float := [others => [others => 0.0]];
      S : Long_Float;
   begin
      for I in 1 .. N loop
         for J in 1 .. I loop
            S := Long_Float (R (I, J));
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if I = J then
               if S < -1.0e-10 then
                  raise Bad_Correlation
                    with "correlation matrix is not positive semidefinite";
               end if;
               L (I, I) := (if S > 0.0 then Fn.Sqrt (S) else 0.0);
            elsif L (J, J) > 1.0e-8 then
               L (I, J) := S / L (J, J);
            elsif abs S > 1.0e-8 then
               raise Bad_Correlation
                 with "correlation matrix is not positive semidefinite";
            end if;
         end loop;
      end loop;
   end Check_Semidefinite;

   procedure Check_Correlation (R : Matrix; N : Natural) is
   begin
      if R'Length (1) = 0 and then R'Length (2) = 0 then
         return;
      end if;
      if R'Length (1) /= N
        or else R'Length (2) /= N
        or else R'First (1) /= 1
        or else R'First (2) /= 1
      then
         raise Bad_Correlation with "correlation matrix has the wrong size";
      end if;
      Check_Entries (R, N);
      Check_Semidefinite (R, N);
   end Check_Correlation;

   function Combine (G, U : Gradient; R : Matrix) return Real is
      Var : Long_Float := 0.0;
      Rij : Long_Float;
      Sd  : Long_Float;
   begin
      for I in G'Range loop
         for J in G'Range loop
            if R'Length (1) = 0 then
               Rij := (if I = J then 1.0 else 0.0);
            else
               Rij := Long_Float (R (I, J));
            end if;
            if Rij /= 0.0 then
               Var :=
                 Var
                 + Long_Float (G (I))
                   * Long_Float (G (J))
                   * Long_Float (U (I))
                   * Long_Float (U (J))
                   * Rij;
            end if;
         end loop;
      end loop;
      Sd := Fn.Sqrt (if Var < 0.0 then 0.0 else Var);
      if not (Sd = Sd and then abs Sd <= Long_Float (Real'Last)) then
         raise Unavailable_Output
           with
             "unavailable: the standard deviation is not finite at this point";
      end if;
      return Real (Sd);
   end Combine;

   function Near_Limit_Note (Values, U : Gradient; L : Limits) return Note is
   begin
      for I in Values'Range loop
         if U (I) > 0.0
           and then ((L (I).Has_Low
                      and then Values (I) - 2.0 * U (I) < L (I).Low)
                     or else (L (I).Has_High
                              and then Values (I) + 2.0 * U (I) > L (I).High))
         then
            return (Kind => Near_Limit, Input => L (I).Name);
         end if;
      end loop;
      return (Kind => No_Note, Input => To_Text (""));
   end Near_Limit_Note;

   function Image (N : Note) return String
   is (if N.Kind = Near_Limit then "near_limit: " & Image (N.Input) else "");

end Ricemath_Acoustics.Uncertain;
