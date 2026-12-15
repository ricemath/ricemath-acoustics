with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Acoustics;
with Ricemath_Acoustics.Air;
with Ricemath_Acoustics.Db;
with Ricemath_Acoustics.Room;

procedure Acoustics_Example is
   use Ricemath_Acoustics;

   package Air is new Ricemath_Acoustics.Air (Long_Float);
   package Db is new Ricemath_Acoustics.Db (Long_Float);
   package Room is new Ricemath_Acoustics.Room (Long_Float);

   procedure Show (Label : String; Value : Long_Float; Unit : String) is
   begin
      Ada.Text_IO.Put (Label & ": ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 2, Exp => 0);
      Ada.Text_IO.Put_Line (" " & Unit);
   end Show;

   Speed  : constant Air.Result := Air.Speed_Of_Sound_Air (293.15);
   Levels : constant Db.Vector := [60.0, 63.0, 57.0];
   Total  : constant Db.Result := Db.Db_Sum (Levels);
   Time   : constant Room.Result :=
     Room.Sabine_Reverberation_Time (200.0, 40.0, 343.0, 0.0);
   Bad    : constant Db.Result := Db.Db_From_Power_Ratio (0.0);
begin
   if Speed.Kind = Ok then
      Show ("Sound speed", Speed.Value, "m/s");
   end if;
   if Total.Kind = Ok then
      Show ("Total level", Total.Value, "dB");
   end if;
   if Time.Kind = Ok then
      Show ("Reverberation time", Time.Value, "s");
   end if;
   if Bad.Kind /= Ok then
      Ada.Text_IO.Put_Line ("Error: " & Display (Bad.Err));
   end if;
end Acoustics_Example;
