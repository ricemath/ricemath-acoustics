with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Acoustics.Air;
with Ricemath_Acoustics.Db;
with Ricemath_Acoustics.Levels;
with Ricemath_Acoustics.Partition;
with Ricemath_Acoustics.Room;
with Ricemath_Acoustics.Weighting_Curves;
package body Uncertain_Tests is
   use Ricemath_Acoustics;
   package A is new Ricemath_Acoustics.Air (Real);
   package D is new Ricemath_Acoustics.Db (Real);
   use type A.U.Note_Kind;
   package Rm is new Ricemath_Acoustics.Room (Real);
   use type D.U.Note_Kind;
   use type Rm.U.Note_Kind;
   package Pt is new Ricemath_Acoustics.Partition (Real);
   package Lv is new Ricemath_Acoustics.Levels (Real);
   package Wc is new Ricemath_Acoustics.Weighting_Curves (Real);
   use type Pt.U.Note_Kind;
   use type Lv.U.Note_Kind;
   use type Wc.U.Note_Kind;

   --  One new-form row reduced to what the reference check needs.
   type Out_Row is record
      Ok      : Boolean := False;
      Bits    : Boolean := False;
      N       : Natural := 0;
      Grad    : A.U.Gradient (1 .. 5) := [others => 0.0];
      Std_Dev : Real := 0.0;
   end record;

   function Is_New (Name : String) return Boolean
   is (Name in "mass_law_normal" | "mass_law_diffuse" | "critical_frequency"
       | "a_weighting" | "c_weighting" | "allowed_duration" | "dose_to_twa"
       | "exposure_level_from_leq");

   function Pack_Pt (R : Pt.Measured_Result; P : Pt.Result) return Out_Row is
      O : Out_Row;
   begin
      O.Ok := R.Kind = Ricemath_Acoustics.Ok and then P.Kind = Ricemath_Acoustics.Ok;
      if O.Ok then
         O.Bits := R.Value = P.Value;
         O.N := R.N;
         O.Std_Dev := R.Std_Dev;
         for I in 1 .. R.N loop
            O.Grad (I) := R.Gradient (I);
         end loop;
      end if;
      return O;
   end Pack_Pt;

   function Pack_Lv (R : Lv.Measured_Result; P : Lv.Result) return Out_Row is
      O : Out_Row;
   begin
      O.Ok := R.Kind = Ricemath_Acoustics.Ok and then P.Kind = Ricemath_Acoustics.Ok;
      if O.Ok then
         O.Bits := R.Value = P.Value;
         O.N := R.N;
         O.Std_Dev := R.Std_Dev;
         for I in 1 .. R.N loop
            O.Grad (I) := R.Gradient (I);
         end loop;
      end if;
      return O;
   end Pack_Lv;

   function Pack_Wc (R : Wc.Measured_Result; P : Wc.Result) return Out_Row is
      O : Out_Row;
   begin
      O.Ok := R.Kind = Ricemath_Acoustics.Ok and then P.Kind = Ricemath_Acoustics.Ok;
      if O.Ok then
         O.Bits := R.Value = P.Value;
         O.N := R.N;
         O.Std_Dev := R.Std_Dev;
         for I in 1 .. R.N loop
            O.Grad (I) := R.Gradient (I);
         end loop;
      end if;
      return O;
   end Pack_Wc;

   --  Calls the new Measured form and the plain form of one function (V is the input row).
   function New_Row (Name : String; V : A.U.Gradient; Sd : Real) return Out_Row is
      function Mp (I : Positive) return Pt.Measured is (Pt.Measure (V (I), Sd));
      function Ml (I : Positive) return Lv.Measured is (Lv.Measure (V (I), Sd));
      function Mw (I : Positive) return Wc.Measured is (Wc.Measure (V (I), Sd));
   begin
      if Name = "mass_law_normal" then
         return Pack_Pt (Pt.Mass_Law_Normal (Mp (1), Mp (2), Mp (3)),
                         Pt.Mass_Law_Normal (V (1), V (2), V (3)));
      elsif Name = "mass_law_diffuse" then
         return Pack_Pt (Pt.Mass_Law_Diffuse (Mp (1), Mp (2), Mp (3), Mp (4)),
                         Pt.Mass_Law_Diffuse (V (1), V (2), V (3), V (4)));
      elsif Name = "critical_frequency" then
         return Pack_Pt (Pt.Critical_Frequency (Mp (1), Mp (2), Mp (3), Mp (4), Mp (5)),
                         Pt.Critical_Frequency (V (1), V (2), V (3), V (4), V (5)));
      elsif Name = "a_weighting" then
         return Pack_Wc (Wc.A_Weighting (Mw (1)), Wc.A_Weighting (V (1)));
      elsif Name = "c_weighting" then
         return Pack_Wc (Wc.C_Weighting (Mw (1)), Wc.C_Weighting (V (1)));
      elsif Name = "allowed_duration" then
         return Pack_Lv (Lv.Allowed_Duration (Ml (1), Ml (2), Ml (3), Ml (4)),
                         Lv.Allowed_Duration (V (1), V (2), V (3), V (4)));
      elsif Name = "dose_to_twa" then
         return Pack_Lv (Lv.Dose_To_Twa (Ml (1), Ml (2), Ml (3)),
                         Lv.Dose_To_Twa (V (1), V (2), V (3)));
      else
         return Pack_Lv (Lv.Exposure_Level_From_Leq (Ml (1), Ml (2)),
                         Lv.Exposure_Level_From_Leq (V (1), V (2)));
      end if;
   end New_Row;

   function Near (X : Real; Want : Long_Float) return Boolean
   is (abs (Long_Float (X) - Want) <= Eps * (abs Want + 1.0e-300));

   procedure Check_New_Row (Name : String; V, G : A.U.Gradient; N : Natural) is
      Seam : Boolean := False;
      O    : Out_Row;
      S    : Long_Float := 0.0;
   begin
      --  The row with a surface mass of 0.01 is at the seam of the diffuse loss: with u = 0.0625
      --  the step is more than 0.01 u, so the Rust core gives unavailable and the overload too.
      begin
         O := New_Row (Name, V, 0.0625);
      exception
         when Pt.U.Unavailable_Output =>
            Seam := True;
      end;
      if Seam then
         Assert (Name = "mass_law_diffuse" and then V (1) = 0.01, "seam is unavailable " & Name);
         return;
      end if;
      Assert (O.Ok, "ok " & Name);
      Assert (O.Bits, "value bits " & Name);
      Assert (O.N = N, "gradient length " & Name);
      for I in 1 .. N loop
         Assert (Near (O.Grad (I), Long_Float (G (I))), "gradient " & Name);
         S := S + (Long_Float (G (I)) * 0.0625) ** 2;
      end loop;
      Assert (abs (Long_Float (O.Std_Dev) - Ada.Numerics.Long_Elementary_Functions.Sqrt (S))
              <= 4.0 * Eps * Ada.Numerics.Long_Elementary_Functions.Sqrt (S), "std_dev " & Name);
   end Check_New_Row;

   --  Parses "a,b,c" into at most 3 numbers; N is the count.
   procedure Split (S : String; V : out A.U.Gradient; N : out Natural) is
      Start : Positive := S'First;
   begin
      N := 0;
      V := [others => 0.0];
      for I in S'First .. S'Last + 1 loop
         if I = S'Last + 1 or else S (I) = ',' then
            N := N + 1;
            V (N) := Real (Long_Float'Value (S (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Call (Name : String; V : A.U.Gradient; Sd : Real) return A.Measured_Result is
      function M (I : Positive) return A.Measured is (A.Measure (V (I), Sd));
   begin
      if Name = "speed_of_sound_air" then
         return A.Speed_Of_Sound_Air (M (1));
      elsif Name = "air_density" then
         return A.Air_Density (M (1), M (2));
      elsif Name = "characteristic_impedance_air" then
         return A.Characteristic_Impedance_Air (M (1), M (2));
      elsif Name = "wavelength" then
         return A.Wavelength (M (1), M (2));
      elsif Name = "molar_mass_humid_air" then
         return A.Molar_Mass_Humid_Air (M (1));
      elsif Name = "heat_capacity_ratio_humid_air" then
         return A.Heat_Capacity_Ratio_Humid_Air (M (1));
      elsif Name = "speed_of_sound_humid_air" then
         return A.Speed_Of_Sound_Humid_Air (M (1), M (2));
      else
         return A.Humid_Air_Density (M (1), M (2), M (3));
      end if;
   end Call;

   function Plain (Name : String; V : A.U.Gradient) return A.Result is
   begin
      if Name = "speed_of_sound_air" then
         return A.Speed_Of_Sound_Air (V (1));
      elsif Name = "air_density" then
         return A.Air_Density (V (1), V (2));
      elsif Name = "characteristic_impedance_air" then
         return A.Characteristic_Impedance_Air (V (1), V (2));
      elsif Name = "wavelength" then
         return A.Wavelength (V (1), V (2));
      elsif Name = "molar_mass_humid_air" then
         return A.Molar_Mass_Humid_Air (V (1));
      elsif Name = "heat_capacity_ratio_humid_air" then
         return A.Heat_Capacity_Ratio_Humid_Air (V (1));
      elsif Name = "speed_of_sound_humid_air" then
         return A.Speed_Of_Sound_Humid_Air (V (1), V (2));
      else
         return A.Humid_Air_Density (V (1), V (2), V (3));
      end if;
   end Plain;

   function Is_Air (Name : String) return Boolean
   is (Name in "speed_of_sound_air" | "air_density" | "characteristic_impedance_air"
       | "wavelength" | "molar_mass_humid_air" | "heat_capacity_ratio_humid_air"
       | "speed_of_sound_humid_air" | "humid_air_density");

   function Is_Room (Name : String) return Boolean
   is (Name in "sabine_reverberation_time" | "eyring_reverberation_time"
       | "sabine_absorption_area" | "eyring_mean_coefficient" | "room_constant"
       | "critical_distance" | "schroeder_frequency" | "mean_free_path"
       | "direct_reverberant_level" | "mode_count" | "modal_density");

   function Room_Call
     (Name : String; V : A.U.Gradient; Sd : Real) return Rm.Measured_Result
   is
      function M (I : Positive) return Rm.Measured is (Rm.Measure (V (I), Sd));
   begin
      if Name = "sabine_reverberation_time" then
         return Rm.Sabine_Reverberation_Time (M (1), M (2), M (3), M (4));
      elsif Name = "eyring_reverberation_time" then
         return Rm.Eyring_Reverberation_Time (M (1), M (2), M (3), M (4), M (5));
      elsif Name = "sabine_absorption_area" then
         return Rm.Sabine_Absorption_Area (M (1), M (2), M (3), M (4));
      elsif Name = "eyring_mean_coefficient" then
         return Rm.Eyring_Mean_Coefficient (M (1), M (2), M (3), M (4), M (5));
      elsif Name = "room_constant" then
         return Rm.Room_Constant (M (1), M (2));
      elsif Name = "critical_distance" then
         return Rm.Critical_Distance (M (1), M (2));
      elsif Name = "schroeder_frequency" then
         return Rm.Schroeder_Frequency (M (1), M (2), M (3));
      elsif Name = "direct_reverberant_level" then
         return Rm.Direct_Reverberant_Level (M (1), M (2), M (3), M (4));
      elsif Name = "mode_count" then
         return Rm.Mode_Count (M (1), M (2), M (3), M (4), M (5));
      elsif Name = "modal_density" then
         return Rm.Modal_Density (M (1), M (2), M (3), M (4), M (5));
      else
         return Rm.Mean_Free_Path (M (1), M (2));
      end if;
   end Room_Call;

   function Room_Plain (Name : String; V : A.U.Gradient) return Rm.Result is
   begin
      if Name = "sabine_reverberation_time" then
         return Rm.Sabine_Reverberation_Time (V (1), V (2), V (3), V (4));
      elsif Name = "eyring_reverberation_time" then
         return Rm.Eyring_Reverberation_Time (V (1), V (2), V (3), V (4), V (5));
      elsif Name = "sabine_absorption_area" then
         return Rm.Sabine_Absorption_Area (V (1), V (2), V (3), V (4));
      elsif Name = "eyring_mean_coefficient" then
         return Rm.Eyring_Mean_Coefficient (V (1), V (2), V (3), V (4), V (5));
      elsif Name = "room_constant" then
         return Rm.Room_Constant (V (1), V (2));
      elsif Name = "critical_distance" then
         return Rm.Critical_Distance (V (1), V (2));
      elsif Name = "schroeder_frequency" then
         return Rm.Schroeder_Frequency (V (1), V (2), V (3));
      elsif Name = "direct_reverberant_level" then
         return Rm.Direct_Reverberant_Level (V (1), V (2), V (3), V (4));
      elsif Name = "mode_count" then
         return Rm.Mode_Count (V (1), V (2), V (3), V (4), V (5));
      elsif Name = "modal_density" then
         return Rm.Modal_Density (V (1), V (2), V (3), V (4), V (5));
      else
         return Rm.Mean_Free_Path (V (1), V (2));
      end if;
   end Room_Plain;

   --  Checks a room row against the reference gradient, value bits and std_dev.
   procedure Room_Row (Name : String; V, G : A.U.Gradient; N : Natural) is
      R : constant Rm.Measured_Result := Room_Call (Name, V, 0.0625);
      P : constant Rm.Result := Room_Plain (Name, V);
      S : Long_Float := 0.0;
   begin
      Assert (R.Kind = Ricemath_Acoustics.Ok and then P.Kind = Ricemath_Acoustics.Ok, "ok " & Name);
      Assert (R.Value = P.Value, "value bits " & Name);
      for I in 1 .. N loop
         Assert (Near (R.Gradient (I), Long_Float (G (I))), "gradient " & Name);
         S := S + (Long_Float (G (I)) * 0.0625) ** 2;
      end loop;
      Assert (abs (Long_Float (R.Std_Dev) - Ada.Numerics.Long_Elementary_Functions.Sqrt (S))
              <= 4.0 * Eps * Ada.Numerics.Long_Elementary_Functions.Sqrt (S), "std_dev " & Name);
   end Room_Row;

   function Reference_Rows return Natural is
      F     : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L  : constant String := Ada.Text_IO.Get_Line (F);
            T1 : constant Natural := Ada.Strings.Fixed.Index (L, "" & ASCII.HT);
         begin
            if L'Length > 0 and then L (L'First) /= '#' and then T1 > 0 then
               declare
                  T2   : constant Natural :=
                    Ada.Strings.Fixed.Index (L, "" & ASCII.HT, T1 + 1);
                  Name : constant String := L (L'First .. T1 - 1);
               begin
                  if Is_Room (Name) then
                     declare
                        V, G  : A.U.Gradient (1 .. 5);
                        N, NG : Natural;
                     begin
                        Split (L (T1 + 1 .. T2 - 1), V, N);
                        Split (L (T2 + 1 .. L'Last), G, NG);
                        Assert (N = NG, "gradient size " & Name);
                        Room_Row (Name, V, G, N);
                        Count := Count + 1;
                     end;
                  elsif Is_New (Name) then
                     declare
                        V, G  : A.U.Gradient (1 .. 5);
                        N, NG : Natural;
                     begin
                        Split (L (T1 + 1 .. T2 - 1), V, N);
                        Split (L (T2 + 1 .. L'Last), G, NG);
                        Assert (N = NG, "gradient size " & Name);
                        Check_New_Row (Name, V, G, N);
                        Count := Count + 1;
                     end;
                  elsif Is_Air (Name) then
                     declare
                        V, G  : A.U.Gradient (1 .. 5);
                        N, NG : Natural;
                     begin
                        Split (L (T1 + 1 .. T2 - 1), V, N);
                        Split (L (T2 + 1 .. L'Last), G, NG);
                        Assert (N = NG, "gradient size " & Name);
                        declare
                           R : constant A.Measured_Result := Call (Name, V, 0.0625);
                           P : constant A.Result := Plain (Name, V);
                           S : Long_Float := 0.0;
                        begin
                           Assert (R.Kind = Ricemath_Acoustics.Ok and then P.Kind = Ricemath_Acoustics.Ok, "ok " & Name);
                           Assert (R.Value = P.Value, "value bits " & Name);
                           for I in 1 .. N loop
                              Assert (Near (R.Gradient (I), Long_Float (G (I))),
                                      "gradient " & Name);
                              S := S + (Long_Float (G (I)) * 0.0625) ** 2;
                           end loop;
                           Assert (abs (Long_Float (R.Std_Dev) - Ada.Numerics.Long_Elementary_Functions.Sqrt (S))
                                   <= 4.0 * Eps * Ada.Numerics.Long_Elementary_Functions.Sqrt (S), "std_dev " & Name);
                        end;
                        Count := Count + 1;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return Count;
   end Reference_Rows;

   procedure Db_Tests is
      Ln10 : constant Long_Float := Ada.Numerics.Long_Elementary_Functions.Log (10.0);
      X    : constant D.Measured := D.Measure (100.0, 2.0);
      Pw   : constant D.Measured_Result := D.Db_From_Power_Ratio (X);
      Am   : constant D.Measured_Result := D.Db_From_Amplitude_Ratio (X);
      L    : constant D.Measured := D.Measure (30.0, 0.5);
      Pr   : constant D.Measured_Result := D.Power_Ratio_From_Db (L);
      Ar   : constant D.Measured_Result := D.Amplitude_Ratio_From_Db (L);
      Tot  : constant D.Measured := D.Measure (60.0, 1.0);
      Bg   : constant D.Measured := D.Measure (50.0, 0.5);
      Df   : constant D.Measured_Result := D.Db_Difference (Tot, Bg);
      Rc   : constant D.Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.5], [0.5, 1.0]];
      Dc   : constant D.Measured_Result := D.Db_Difference (Tot, Bg, Rc);
      Gt   : constant Long_Float := Long_Float (Df.Gradient (1)) * 1.0;
      Gb   : constant Long_Float := Long_Float (Df.Gradient (2)) * 0.5;
      procedure Close (A, B : Long_Float; What : String) is
      begin
         Assert (abs (A - B) <= 1.0e-4 * (abs B + 1.0e-30), What);
      end Close;
   begin
      Assert (Pw.Value = D.Db_From_Power_Ratio (100.0).Value, "db power value bits");
      Assert (Am.Value = D.Db_From_Amplitude_Ratio (100.0).Value, "db amplitude value bits");
      Assert (Pr.Value = D.Power_Ratio_From_Db (30.0).Value, "power ratio value bits");
      Assert (Ar.Value = D.Amplitude_Ratio_From_Db (30.0).Value, "amplitude ratio value bits");
      Assert (Df.Value = D.Db_Difference (60.0, 50.0).Value, "difference value bits");
      Close (Long_Float (Pw.Std_Dev), 10.0 / Ln10 * 2.0 / 100.0, "power std_dev");
      Close (Long_Float (Am.Std_Dev), 20.0 / Ln10 * 2.0 / 100.0, "amplitude std_dev");
      Close (Long_Float (Pr.Std_Dev), Long_Float (Pr.Value) * Ln10 / 10.0 * 0.5, "power ratio std_dev");
      Close (Long_Float (Ar.Std_Dev), Long_Float (Ar.Value) * Ln10 / 20.0 * 0.5, "amplitude ratio std_dev");
      Close (Long_Float (Df.Gradient (1) + Df.Gradient (2)), 1.0, "difference gradients sum to 1");
      Close (Long_Float (Df.Std_Dev) ** 2, Gt ** 2 + Gb ** 2, "difference independent");
      Close (Long_Float (Dc.Std_Dev) ** 2, Gt ** 2 + Gb ** 2 + 2.0 * 0.5 * Gt * Gb, "difference correlated");
      Assert (D.Db_Difference (Bg, Tot).Kind = Ricemath_Acoustics.No_Value, "plain failure kept");
      Assert (D.Db_From_Power_Ratio (D.Measure (-1.0, 0.1)).Kind = Ricemath_Acoustics.Invalid_Input, "invalid kept");
      Assert (D.Db_From_Power_Ratio (D.Measure (1.0, 5.0)).Note.Kind = D.U.Near_Limit, "near_limit");
   end Db_Tests;

   procedure Room_Tests is
      Vol : constant Rm.Measured := Rm.Measure (200.0, 2.0);
      Ab  : constant Rm.Measured := Rm.Measure (40.0, 1.0);
      Sp  : constant Rm.Measured := Rm.Measure (343.0, 1.0);
      Att : constant Rm.Measured := Rm.Measure (0.001, 0.0001);
      Rc  : constant Rm.Matrix (1 .. 4, 1 .. 4) :=
        [[1.0, 0.5, 0.0, 0.0], [0.5, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
      I   : constant Rm.Measured_Result := Rm.Sabine_Reverberation_Time (Vol, Ab, Sp, Att);
      C   : constant Rm.Measured_Result := Rm.Sabine_Reverberation_Time (Vol, Ab, Sp, Att, Rc);
      U1  : constant Long_Float := Long_Float (I.Gradient (1)) * 2.0;
      U2  : constant Long_Float := Long_Float (I.Gradient (2)) * 1.0;
   begin
      --  Correlated case: full covariance sum.
      Assert (abs (Long_Float (C.Std_Dev) ** 2 - Long_Float (I.Std_Dev) ** 2 - 2.0 * 0.5 * U1 * U2)
              <= 1.0e-6 * Long_Float (I.Std_Dev) ** 2, "room correlated");
      --  Near-limit case: absorption_area 40 +- 2 * 30 leaves its range.
      declare
         N : constant Rm.Measured_Result :=
           Rm.Sabine_Reverberation_Time (Vol, Rm.Measure (40.0, 30.0), Sp, Att);
      begin
         Assert (N.Kind = Ricemath_Acoustics.Ok and then N.Note.Kind = Rm.U.Near_Limit, "room near_limit");
         Assert (Ada.Strings.Fixed.Index (Rm.Image (N), "near_limit: absorption_area") > 0, "room image");
      end;
      Assert (I.Note.Kind = Rm.U.No_Note, "room no note");
      --  Plain failures are kept (seam: coefficient 1 gives no value or invalid input as the plain call).
      Assert (Rm.Room_Constant (Rm.Measure (40.0, 0.1), Rm.Measure (1.0, 0.0)).Kind = Ricemath_Acoustics.Invalid_Input,
              "room invalid kept");
      Assert (Rm.Mean_Free_Path (Rm.Measure (200.0, 1.0), Rm.Measure (190.0, 1.0)).Value
              = Rm.Mean_Free_Path (200.0, 190.0).Value, "mean free path bits");
   end Room_Tests;

   --  Correlated, near-limit, seam and unavailable cases of the Part B forms.
   procedure Part_B_Tests is
      Rc2 : constant Pt.Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.5], [0.5, 1.0]];
      Ex1 : constant Lv.Measured_Result :=
        Lv.Exposure_Level_From_Leq (Lv.Measure (80.0, 1.0), Lv.Measure (3600.0, 60.0));
      Ex2 : constant Lv.Measured_Result :=
        Lv.Exposure_Level_From_Leq
          (Lv.Measure (80.0, 1.0), Lv.Measure (3600.0, 60.0), Lv.Matrix'([[1.0, 0.5], [0.5, 1.0]]));
      Gl  : constant Long_Float := Long_Float (Ex1.Gradient (1)) * 1.0;
      Gd  : constant Long_Float := Long_Float (Ex1.Gradient (2)) * 60.0;
      Raised : Boolean := False;
      pragma Unreferenced (Rc2);
   begin
      --  Correlated: full covariance sum.
      Assert (abs (Long_Float (Ex2.Std_Dev) ** 2 - (Gl ** 2 + Gd ** 2 + 2.0 * 0.5 * Gl * Gd))
              <= 1.0e-4 * (Gl ** 2 + Gd ** 2), "exposure correlated");
      Assert (Ex1.Note.Kind = Lv.U.No_Note, "exposure no note");
      --  Near limit: duration 1 +- 2 * 3 leaves duration > 0.
      declare
         N : constant Lv.Measured_Result :=
           Lv.Exposure_Level_From_Leq (Lv.Measure (80.0, 1.0), Lv.Measure (1.0, 3.0));
      begin
         Assert (N.Kind = Ricemath_Acoustics.Ok and then N.Note.Kind = Lv.U.Near_Limit, "exposure near_limit");
         Assert (Ada.Strings.Fixed.Index (Lv.Image (N), "near_limit: duration") > 0, "exposure image");
      end;
      Assert (Lv.Dose_To_Twa (Lv.Measure (0.0, 1.0), Lv.Measure (85.0, 0.5), Lv.Measure (3.0, 0.1)).Kind
              = Ricemath_Acoustics.No_Value, "dose zero kept as no value");
      Assert (Lv.Allowed_Duration (Lv.Measure (90.0, 1.0), Lv.Measure (85.0, 0.5),
                                   Lv.Measure (-8.0, 0.1), Lv.Measure (3.0, 0.1)).Kind
              = Ricemath_Acoustics.Invalid_Input, "allowed duration invalid kept");
      --  Weighting: near limit at 10 Hz +- 6, and the correlation matrix of 1 x 1.
      Assert (Wc.A_Weighting (Wc.Measure (10.0, 6.0)).Note.Kind = Wc.U.Near_Limit, "a weighting near_limit");
      Assert (Wc.C_Weighting (Wc.Measure (1000.0, 10.0), Wc.Matrix'(1 => [1 => 1.0])).Value
              = Wc.C_Weighting (1000.0).Value, "c weighting bits");
      --  Frequency_Weighting: A and C equal the named forms, Z is 0 with no spread.
      declare
         F  : constant Wc.Measured := Wc.Measure (1000.0, 10.0);
         Fa : constant Wc.Measured_Result := Wc.Frequency_Weighting (Ricemath_Acoustics.A, F);
         Fc : constant Wc.Measured_Result := Wc.Frequency_Weighting (Ricemath_Acoustics.C, F);
         Fz : constant Wc.Measured_Result := Wc.Frequency_Weighting (Ricemath_Acoustics.Z, F);
      begin
         Assert (Fa.Value = Wc.A_Weighting (F).Value and then Fa.Std_Dev = Wc.A_Weighting (F).Std_Dev,
                 "frequency weighting a");
         Assert (Fc.Value = Wc.C_Weighting (F).Value and then Fc.Std_Dev = Wc.C_Weighting (F).Std_Dev,
                 "frequency weighting c");
         Assert (Fz.Kind = Ricemath_Acoustics.Ok and then Fz.Value = 0.0 and then Fz.Std_Dev = 0.0,
                 "frequency weighting z");
         Assert (Wc.Frequency_Weighting (Ricemath_Acoustics.Z, Wc.Measure (-1.0, 0.1)).Kind
                 = Ricemath_Acoustics.Invalid_Input, "frequency weighting z invalid");
         Assert (Wc.Frequency_Weighting (Ricemath_Acoustics.A, Wc.Measure (10.0, 6.0)).Note.Kind
                 = Wc.U.Near_Limit, "frequency weighting near_limit");
      end;
      --  Partition: critical frequency near limit (poisson 0.98 +- 0.02) and correlation.
      declare
         N : constant Pt.Measured_Result :=
           Pt.Critical_Frequency (Pt.Measure (343.0, 1.0), Pt.Measure (0.012, 0.0005),
                                  Pt.Measure (7.0e10, 1.0e9), Pt.Measure (2500.0, 50.0),
                                  Pt.Measure (0.98, 0.02));
      begin
         Assert (N.Kind = Ricemath_Acoustics.Ok and then N.Note.Kind = Pt.U.Near_Limit, "plate near_limit");
      end;
      declare
         M1 : constant Pt.Measured := Pt.Measure (10.0, 0.5);
         M2 : constant Pt.Measured := Pt.Measure (500.0, 5.0);
         M3 : constant Pt.Measured := Pt.Measure (413.0, 4.0);
         I  : constant Pt.Measured_Result := Pt.Mass_Law_Normal (M1, M2, M3);
         Rc : constant Pt.Matrix (1 .. 3, 1 .. 3) :=
           [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
         C  : constant Pt.Measured_Result := Pt.Mass_Law_Normal (M1, M2, M3, Rc);
         U1 : constant Long_Float := Long_Float (I.Gradient (1)) * 0.5;
         U2 : constant Long_Float := Long_Float (I.Gradient (2)) * 5.0;
      begin
         Assert (abs (Long_Float (C.Std_Dev) ** 2 - Long_Float (I.Std_Dev) ** 2 - 2.0 * 0.5 * U1 * U2)
                 <= 1.0e-4 * Long_Float (I.Std_Dev) ** 2, "mass law correlated");
      end;
      --  Seam, as in tests/uncertain.rs: a tiny surface mass gives a corner with the near_limit
      --  note for limit_angle; a tiny angle with a = 1 is a jump and is unavailable.
      declare
         S : constant Pt.Measured_Result :=
           Pt.Mass_Law_Diffuse (Pt.Measure (Real'Model_Small, 100.0 * Real'Model_Small), Pt.Measure (500.0, 5.0),
                                Pt.Measure (413.0, 4.0), Pt.Measure (0.5, 0.01));
      begin
         Assert (S.Kind = Ricemath_Acoustics.Ok and then S.Note.Kind = Pt.U.Near_Limit
                 and then Image (S.Note.Input) = "limit_angle", "seam corner note");
      end;
      begin
         declare
            A_M : constant Real := 413.0 / (3.14159265358979323846 * 500.0);
            S   : constant Pt.Measured_Result :=
              Pt.Mass_Law_Diffuse (Pt.Measure (A_M, 0.01), Pt.Measure (500.0, 5.0),
                                   Pt.Measure (413.0, 4.0), Pt.Measure (Real'Model_Small, Real'Model_Small));
         begin
            Raised := S.Kind /= Ricemath_Acoustics.Ok;
         end;
      exception
         when Pt.U.Unavailable_Output =>
            Raised := True;
      end;
      Assert (Raised, "seam jump is unavailable");
      Assert (Pt.Mass_Law_Diffuse (Pt.Measure (10.0, 0.5), Pt.Measure (500.0, 5.0),
                                   Pt.Measure (413.0, 4.0), Pt.Measure (2.0, 0.0)).Kind
              = Ricemath_Acoustics.Invalid_Input, "diffuse invalid kept");
   end Part_B_Tests;

   procedure Unit_Tests is
      T  : constant A.Measured := A.Measure (293.15, 0.5);
      P  : constant A.Measured := A.Measure (101325.0, 100.0);
      Rho : constant A.Result := A.Air_Density (293.15, 101325.0);
      Raised : Boolean;
   begin
      Db_Tests;
      Room_Tests;
      Part_B_Tests;
      --  Correlation: full covariance sum; omitted correlation is the identity.
      declare
         G  : constant A.Measured_Result := A.Air_Density (T, P);
         Rc : constant A.Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.5], [0.5, 1.0]];
         C  : constant A.Measured_Result := A.Air_Density (T, P, Rc);
         Gt : constant Long_Float := Long_Float (G.Gradient (1)) * 0.5;
         Gp : constant Long_Float := Long_Float (G.Gradient (2)) * 100.0;
      begin
         Assert (abs (Long_Float (G.Std_Dev) ** 2 - (Gt ** 2 + Gp ** 2)) <= 1.0e-6 * (Gt ** 2 + Gp ** 2), "independent");
         Assert (abs (Long_Float (C.Std_Dev) ** 2 - (Gt ** 2 + Gp ** 2 + 2.0 * 0.5 * Gt * Gp))
                 <= 1.0e-6 * (Gt ** 2 + Gp ** 2), "correlated");
         Assert (A.Air_Density (T, P, A.No_Correlation).Std_Dev = G.Std_Dev, "identity");
         Assert (A.Air_Density (A.Exact (293.15), P).Std_Dev
                 = Real (Long_Float (G.Gradient (2)) * 100.0), "exact input is zero");
         Assert (A.Air_Density (A.Exact (293.15), A.Exact (101325.0)).Std_Dev = 0.0, "all exact");
         Assert (G.Value = Rho.Value, "value bits");
      end;
      --  Invalid standard deviations name std_dev; invalid nominals keep the plain error.
      Raised := False;
      begin
         declare
            M : constant A.Measured := A.Measure (1.0, -1.0);
         begin
            Assert (M.Value = 1.0, "unreachable");
         end;
      exception
         when E : A.U.Bad_Std_Dev =>
            Raised := Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), "std_dev") > 0;
      end;
      Assert (Raised, "negative std_dev");
      declare
         Bad   : constant A.Measured_Result := A.Speed_Of_Sound_Air (A.Measure (-1.0, 0.1));
         Plain : constant A.Result := A.Speed_Of_Sound_Air (-1.0);
      begin
         Assert (Bad.Kind = Ricemath_Acoustics.Invalid_Input and then Display (Bad.Err) = Display (Plain.Err),
                 "plain failure reason");
      end;
      --  near_limit: 293.15 +- 2 * 200 leaves T > 0.
      declare
         R : constant A.Measured_Result := A.Speed_Of_Sound_Air (A.Measure (293.15, 200.0));
      begin
         Assert (R.Kind = Ricemath_Acoustics.Ok and then R.Note.Kind = A.U.Near_Limit, "near_limit note");
         Assert (Image (R.Note.Input) = "temperature", "near_limit input");
         Assert (Ada.Strings.Fixed.Index (A.Image (R), "near_limit: temperature") > 0, "image");
         Assert (A.U.Image (A.Speed_Of_Sound_Air (T).Note) = "", "no note");
      end;
   end Unit_Tests;
end Uncertain_Tests;
