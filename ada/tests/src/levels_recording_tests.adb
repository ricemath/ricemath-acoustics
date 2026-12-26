with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Fixture_Reader;
with Ricemath_Acoustics.Loudness;
with Ricemath_Acoustics.Recording;

package body Levels_Recording_Tests is
   use Ricemath_Acoustics;
   package R is new Ricemath_Acoustics.Recording (Long_Float);
   package L is new Ricemath_Acoustics.Loudness (Long_Float);
   package Fn renames Ada.Numerics.Long_Elementary_Functions;
   use type R.Band_Math.Index_Type;
   use type R.Vector;

   type Numbers is array (Positive range <>) of Long_Float;

   function Count (S : String; Sep : Character) return Positive is
      N : Positive := 1;
   begin
      for C of S loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   function Split (S : String; Sep : Character) return Numbers is
      Result : Numbers (1 .. Count (S, Sep));
      Start  : Positive := S'First;
      N      : Natural := 0;
      P      : Boolean;
   begin
      for I in S'First .. S'Last + 1 loop
         if I = S'Last + 1 or else S (I) = Sep then
            N := N + 1;
            Fixture_Reader.Parse (S (Start .. I - 1), Result (N), P);
            Start := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   function Tail (V : Numbers; From : Positive) return Numbers
   is (V (From .. V'Last));

   procedure Near (Name : String; Got, Want : Long_Float; Rel : Long_Float) is
   begin
      Assert (abs (Got - Want) <= Rel * Long_Float'Max (1.0, abs Want), Name & Long_Float'Image (Got) & Long_Float'Image (Want));
   end Near;

   function Fixture_Row (T : Fixture_Reader.Table; Row : Fixture_Reader.Fields_Vectors.Vector; Name : String) return String
   is (To_String (Row (Fixture_Reader.Col (T, Name))));

   function Value (E : R.Result) return Long_Float is
   begin
      Assert (E.Kind = Ok, "recording call failed");
      return E.Value;
   end Value;

   function Value (E : L.Result) return Long_Float is
   begin
      Assert (E.Kind = Ok, "loudness call failed");
      return E.Value;
   end Value;

   --  Given each row of the recording reference file, when replayed, then the value is within the bound.
   procedure Replay_Recording is
      T    : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/recording.tsv");
      Rows : Natural := 0;
   begin
      for Row of T.Rows loop
         declare
            Name : constant String := Fixture_Row (T, Row, "function");
            A    : constant Numbers := Split (Fixture_Row (T, Row, "args"), ';');
            Want : constant Long_Float := Split (Fixture_Row (T, Row, "o"), ';') (1);
            Got  : Long_Float := 0.0;
            E    : Error;
            Rel  : constant Long_Float := (if Name = "band_bank_design" then 1.0e-12 else 1.0e-9);
         begin
            Rows := Rows + 1;
            if Name = "band_bank_design" then
               declare
                  Order : constant Natural := Natural (A (3));
                  Sos   : R.Sections (1 .. Order) := [others => [others => 0.0]];
                  Cnt   : Natural;
               begin
                  R.Band_Bank_Design (R.Band_Math.Fraction_Type (A (1)), R.Band_Math.Index_Type (A (2)),
                                      Interfaces.Unsigned_32 (Order), A (4), Sos, Cnt, E);
                  Got := Sos (1 + Natural (A (5))) (1 + Natural (A (6)));
               end;
            elsif Name = "band_bank_accumulate" or else Name = "recording_band_levels" then
               declare
                  Order : constant Natural := Natural (A (3));
                  Sos   : R.Sections (1 .. Order) := [others => [others => 0.0]];
                  St    : R.States (1 .. Order) := [others => [0.0, 0.0]];
                  Out_D : R.Vector (1 .. 1) := [others => 0.0];
                  Cnt   : Natural;
                  Fr    : constant R.Band_Math.Fraction_Type := R.Band_Math.Fraction_Type (A (1));
                  Ix    : constant R.Band_Math.Index_Type := R.Band_Math.Index_Type (A (2));
                  Setup : constant R.Setup := (Sample_Rate => A (4), Calibration => A (5), Reference => A (6));
               begin
                  if Name = "band_bank_accumulate" then
                     R.Band_Bank_Design (Fr, Ix, Interfaces.Unsigned_32 (Order), A (4), Sos, Cnt, E);
                     Assert (E.Kind = Ok, "design");
                     R.Band_Bank_Accumulate (Interfaces.Unsigned_32 (Order), Sos, St, R.Vector (Tail (A, 7)), A (5), Out_D, E);
                  else
                     R.Recording_Band_Levels (Fr, Ix, Interfaces.Unsigned_32 (Order), R.Vector (Tail (A, 7)), Setup, Sos, St, Out_D, E);
                  end if;
                  Got := Out_D (1);
               end;
            elsif Name = "band_bank_levels" then
               declare
                  Out_D : R.Vector (1 .. 1) := [others => 0.0];
               begin
                  R.Band_Bank_Levels ([1 => A (1)], Natural (A (2)), A (3), Out_D, E);
                  Got := Out_D (1);
               end;
            elsif Name = "weighted_energy_accumulate" then
               declare
                  Sos : constant R.Sections (1 .. 0) := [others => [others => 0.0]];
                  St  : R.States (1 .. 0) := [others => [0.0, 0.0]];
               begin
                  R.Weighted_Energy_Accumulate (Sos, St, R.Vector (Tail (A, 2)), A (1), Got, E);
               end;
            elsif Name = "recording_total_level" then
               declare
                  Sos : R.Sections (1 .. 3) := [others => [others => 0.0]];
                  St  : R.States (1 .. 3) := [others => [0.0, 0.0]];
                  Res : constant R.Result :=
                    R.Recording_Total_Level (Z, R.Vector (Tail (A, 4)), (A (1), A (2), A (3)), Sos, St);
               begin
                  Got := Value (Res);
               end;
            elsif Name = "recording_level_series" then
               declare
                  S   : constant Numbers := Tail (A, 5);
                  Sos : R.Sections (1 .. 3) := [others => [others => 0.0]];
                  St  : R.States (1 .. 3) := [others => [0.0, 0.0]];
                  O   : R.Vector (1 .. S'Length) := [others => 0.0];
               begin
                  R.Recording_Level_Series (Z, R.Vector (S), (A (1), A (2), A (4)), A (3), Sos, St, O, E);
                  Got := O (O'Last);
               end;
            elsif Name = "calibration_factor" then
               Got := Value (R.Calibration_Factor (R.Vector (Tail (A, 2)), A (1)));
            elsif Name = "calibration_level_u" then
               Got := Value (R.Calibration_Level_U (A (1), A (2)));
            elsif Name = "highest_band_index" then
               declare
                  Res : constant R.Index_Result := R.Highest_Band_Index (R.Band_Math.Fraction_Type (A (1)), A (2));
               begin
                  Assert (Res.Kind = Ok, "highest_band_index");
                  Got := Long_Float (Res.Index);
               end;
            else
               Assert (False, "unknown function " & Name);
            end if;
            Assert (E.Kind = Ok, Name & " failed");
            Near (Name, Got, Want, Rel);
         end;
      end loop;
      Assert (Rows >= 100, "recording rows");
   end Replay_Recording;

   function Layout_Of (Code : Long_Float) return L.Layout
   is (L.Layout'Val (Natural (Code)));

   --  The synthetic channels of a loudness row: one sine for each channel, a gain for each segment.
   function Channels (Fs, F : Long_Float; Kind : L.Layout; Amps, Gains : Numbers) return L.Matrix is
      Seg  : Natural;
      E    : Error;
   begin
      L.Segment_Length (Fs, Seg, E);
      declare
         Rows : constant Positive := L.Channels_Of (Kind);
         X    : L.Matrix (1 .. Rows, 1 .. Seg * Gains'Length);
      begin
         for C in 1 .. Rows loop
            for I in 0 .. Seg * Gains'Length - 1 loop
               X (C, I + 1) :=
                 Amps (Amps'First + C - 1) * Gains (Gains'First + I / Seg)
                 * Fn.Sin (2.0 * Ada.Numerics.Pi * (F + 137.0 * Long_Float (C - 1)) * Long_Float (I) / Fs);
            end loop;
         end loop;
         return X;
      end;
   end Channels;

   function Field (S : String; N : Positive; Sep : Character) return String is
      Start : Positive := S'First;
      K     : Positive := 1;
   begin
      for I in S'First .. S'Last + 1 loop
         if I = S'Last + 1 or else S (I) = Sep then
            if K = N then
               return S (Start .. I - 1);
            end if;
            K := K + 1;
            Start := I + 1;
         end if;
      end loop;
      return "";
   end Field;

   function Num (S : String) return Long_Float is (Split (S, ';') (1));

   --  Given each row of the loudness reference file, when replayed, then the value is within the bound.
   procedure Replay_Loudness is
      T    : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/loudness.tsv");
      Rows : Natural := 0;
   begin
      for Row of T.Rows loop
         declare
            Name  : constant String := Fixture_Row (T, Row, "function");
            Raw   : constant String := Fixture_Row (T, Row, "args");
            Want  : constant Long_Float := Num (Fixture_Row (T, Row, "o"));
            Got   : Long_Float := 0.0;
            E     : Error;
            Out_D : L.Vector (1 .. 64) := [others => 0.0];
            Cnt   : Natural;
            Synth : constant Boolean := Name = "segment_powers" or else Name = "programme_loudness";
            Plain : constant Numbers := (if Synth then [1 => 0.0] else Split (Raw, ';'));
            Fs    : constant Long_Float := (if Synth then Num (Field (Raw, 1, ';')) else 0.0);
            Kind  : constant L.Layout := (if Synth then Layout_Of (Num (Field (Raw, 2, ';'))) else L.Mono);
         begin
            Rows := Rows + 1;
            if Synth then
               declare
                  X : constant L.Matrix :=
                    Channels (Fs, Num (Field (Raw, 3, ';')), Kind,
                              Split (Field (Raw, 4, ';'), ':'), Split (Field (Raw, 5, ';'), ':'));
                  W : L.Vector (1 .. 6) := [others => 0.0];
                  St : L.Channel_States (1 .. 6) := [others => [others => [0.0, 0.0]]];
                  N : Natural;
               begin
                  if Name = "programme_loudness" then
                     Got := Value (L.Programme_Loudness (X, Kind, Fs, Out_D));
                  else
                     L.Channel_Weights (Kind, W, N, E);
                     L.Segment_Powers (X, W (1 .. N), Fs, St, Out_D, Cnt, E);
                     Got := Out_D (1 + Natural (Num (Field (Raw, 6, ';'))));
                  end if;
               end;
            elsif Name = "channel_weights" then
               declare
                  W : L.Vector (1 .. 6) := [others => 0.0];
               begin
                  L.Channel_Weights (Layout_Of (Plain (1)), W, Cnt, E);
                  Got := W (1 + Natural (Plain (2)));
               end;
            elsif Name = "segment_length" then
               L.Segment_Length (Plain (1), Cnt, E);
               Got := Long_Float (Cnt);
            elsif Name = "k_weighting_design" then
               declare
                  Sos : L.K_Sections;
               begin
                  L.K_Weighting_Design (Plain (1), Sos, E);
                  Got := Sos (1 + Natural (Plain (2))) (1 + Natural (Plain (3)));
               end;
            elsif Name = "loudness_from_power" then
               Got := Value (L.Loudness_From_Power (Plain (1)));
            elsif Name = "loudness_from_power_u" then
               Got := Value (L.Loudness_From_Power_U (Plain (1), Plain (2)));
            elsif Name = "windowed_loudness" then
               L.Windowed_Loudness (L.Vector (Tail (Plain, 3)), Natural (Plain (1)), Out_D, Cnt, E);
               Got := Out_D (1 + Natural (Plain (2)));
            elsif Name = "momentary_loudness_series" then
               L.Momentary_Loudness_Series (L.Vector (Tail (Plain, 2)), Out_D, Cnt, E);
               Got := Out_D (1 + Natural (Plain (1)));
            elsif Name = "short_term_loudness_series" then
               L.Short_Term_Loudness_Series (L.Vector (Tail (Plain, 2)), Out_D, Cnt, E);
               Got := Out_D (1 + Natural (Plain (1)));
            elsif Name = "integrated_loudness" then
               Got := Value (L.Integrated_Loudness (L.Vector (Plain)));
            else
               Assert (False, "unknown function " & Name);
            end if;
            Assert (E.Kind = Ok, Name & " failed");
            Near (Name, Got, Want, 1.0e-9);
         end;
      end loop;
      Assert (Rows >= 90, "loudness rows");
      --  Given 8000 Hz, when the design is made, then it agrees with the worked example within 1e-12.
      declare
         Want : constant array (1 .. 2, 1 .. 6) of Long_Float :=
           [[1.313369770197917, -0.9208657706981261, 0.2995001309196531, 1.0, -0.4624421239323054, 0.1544462543517489],
            [0.9754775667613648, -1.95095513352273, 0.9754775667613648, 1.0, -1.941021768682247, 0.9418924809008541]];
         Sos  : L.K_Sections;
         E    : Error;
      begin
         L.K_Weighting_Design (8000.0, Sos, E);
         Assert (E.Kind = Ok, "design 8000");
         for K in 1 .. 2 loop
            for J in 1 .. 6 loop
               Assert (abs (Long_Float (Sos (K) (J)) - Want (K, J)) <= 1.0e-12, "design 8000 coefficient");
            end loop;
         end loop;
      end;
   end Replay_Loudness;

   --  Given a tone and invalid inputs, when called, then levels are right, a split of a
   --  recording gives the same bits, and each invalid input names its error.
   procedure Errors_And_Splits is
      Fs    : constant Long_Float := 48000.0;
      X     : R.Vector (1 .. 48000);
      Setup : constant R.Setup := (Fs, 1.0, 1.0);
      E     : Error;
      Sos   : R.Sections (1 .. 12) := [others => [others => 0.0]];
      St    : R.States (1 .. 12) := [others => [0.0, 0.0]];
      Lv    : R.Vector (1 .. 3) := [others => 0.0];
   begin
      for I in X'Range loop
         X (I) := Fn.Sin (2.0 * Ada.Numerics.Pi * 1000.0 * Long_Float (I - 1) / Fs);
      end loop;
      R.Recording_Band_Levels (1, -1, 4, X, Setup, Sos, St, Lv, E);
      Assert (E.Kind = Ok, "band levels");
      Assert (abs (Lv (2) - 10.0 * Fn.Log (0.5, 10.0)) < 0.02 and then Lv (2) - Lv (1) > 20.0, "tone level");
      declare
         S2  : R.Sections (1 .. 8) := [others => [others => 0.0]];
         A1, A2 : R.States (1 .. 8) := [others => [0.0, 0.0]];
         W1, W2 : R.Vector (1 .. 2) := [others => 0.0];
         Cnt : Natural;
      begin
         R.Band_Bank_Design (1, 0, 4, Fs, S2, Cnt, E);
         R.Band_Bank_Accumulate (4, S2, A1, X, 1.0, W1, E);
         R.Band_Bank_Accumulate (4, S2, A2, X (1 .. 77), 1.0, W2, E);
         R.Band_Bank_Accumulate (4, S2, A2, X (78 .. X'Last), 1.0, W2, E);
         Assert (W1 = W2, "split gives the same bits");
      end;
      declare
         Z3  : R.Sections (1 .. 3);
         S3  : R.States (1 .. 3);
         Tot : constant R.Result :=
           R.Recording_Total_Level (Z, [1 .. 8 => 2.0], (48000.0, 1.0, 1.0), Z3, S3);
         Lp  : constant L.Result := L.Loudness_From_Power (1.0);
      begin
         --  The example of docs/ada.md.
         Assert (Tot.Kind = Ok and then abs (Tot.Value - 6.0206) < 5.0e-5, "page example level");
         Assert (Lp.Kind = Ok and then abs (Lp.Value + 0.691) < 5.0e-4, "page example loudness");
      end;
      R.Recording_Band_Levels (1, 0, 5, X, Setup, Sos, St, Lv (1 .. 1), E);
      Assert (E.Kind = Invalid_Input and then Image (E.Name) = "order", "order");
      Assert (R.Calibration_Factor ([0.0, 0.0, 0.0], 1.0).Kind = No_Value, "zero samples");
      declare
         Segs : constant L.Vector (1 .. 2) := [1.0, 1.0];
      begin
         Assert (L.Integrated_Loudness (Segs).Kind = No_Value, "short");
         declare
            Pr : L.Vector (1 .. 1) := [others => 0.0];
         begin
            Assert (L.Programme_Loudness (L.Matrix'(1 .. 1 => [1 .. 2 => 0.0]), L.Stereo, Fs, Pr).Kind = Invalid_Input, "layout");
         end;
      end;
   end Errors_And_Splits;
end Levels_Recording_Tests;
