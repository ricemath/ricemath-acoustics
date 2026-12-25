package body Ricemath_Acoustics.Propagation
  with SPARK_Mode => Off
is
   use Math;
   use type U.Note_Kind;

   function Image (M : Measured_Result) return String is
   begin
      if M.Kind /= Ok then
         return Display (M.Err);
      end if;
      declare
         Base : constant String :=
           Real'Image (M.Value) & " +/- " & Real'Image (M.Std_Dev);
         Text : constant String := U.Image (M.Note);
      begin
         return
           (if Text = "" then Base else Base & " (warning: " & Text & ")");
      end;
   end Image;

   function Finish
     (Plain         : Math.Result;
      Values, Us, G : U.Gradient;
      R             : U.Matrix;
      L             : U.Limits) return Measured_Result is
   begin
      if Plain.Kind /= Ok then
         return
           (if Plain.Kind = Invalid_Input
            then (Kind => Invalid_Input, N => G'Length, Err => Plain.Err)
            else (Kind => No_Value, N => G'Length, Err => Plain.Err));
      end if;
      for I in Us'Range loop
         U.Check_Std_Dev (Image (L (I).Name), Us (I));
      end loop;
      U.Check_Correlation (R, Us'Length);
      for I in G'Range loop
         if not Finite (G (I)) then
            raise U.Unavailable_Output
              with "unavailable: the derivative is not finite at this point";
         end if;
      end loop;
      return
        (Kind     => Ok,
         N        => G'Length,
         Value    => Plain.Value,
         Std_Dev  => U.Combine (G, Us, R),
         Gradient => G,
         Note     => U.Near_Limit_Note (Values, Us, L));
   end Finish;

   function Missing (N : Natural) return Measured_Result
   is (Kind => No_Value, N => N, Err => Math.Missing.Err);

   function Corner_Or_Jump
     (P : Measured_Result; Step : Real; Input : String) return Measured_Result
   is
      Sd : constant Real := P.Std_Dev;
   begin
      if Sd <= 0.0 then
         return P;
      end if;
      if Step > 0.01 * Sd then
         raise U.Unavailable_Output
           with
             "unavailable: the formula clamps the loss to 0 for a tiny angle"
             & " and the real loss is not 0 there";
      end if;
      declare
         Total : constant Real := Sd + Step;
         Scale : constant Real := Total / Sd;
         G     : U.Gradient (1 .. P.N);
      begin
         for I in G'Range loop
            G (I) := P.Gradient (I) * Scale;
         end loop;
         return
           (Kind     => Ok,
            N        => P.N,
            Value    => P.Value,
            Std_Dev  => Total,
            Gradient => G,
            Note     =>
              (if P.Note.Kind = U.No_Note
               then (Kind => U.Near_Limit, Input => To_Text (Input))
               else P.Note));
      end;
   end Corner_Or_Jump;
end Ricemath_Acoustics.Propagation;
