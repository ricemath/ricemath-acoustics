with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Acoustics.Libm
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function High_Word (X : Long_Float) return Interfaces.Unsigned_32
   is (Interfaces.Unsigned_32 (Interfaces.Shift_Right (To_Bits (X), 32)));
   X1p1023  : constant Long_Float := From_Bits (16#7FE0_0000_0000_0000#);
   X1p_1022 : constant Long_Float := From_Bits (16#0010_0000_0000_0000#);
   X1p53    : constant Long_Float := From_Bits (16#4340_0000_0000_0000#);
   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Y : Long_Float := X;
      K : Integer := N;
   begin
      if K > 1023 then
         Y := Y * X1p1023;
         K := K - 1023;
         if K > 1023 then
            Y := Y * X1p1023;
            K := Integer'Min (K - 1023, 1023);
         end if;
      elsif K < -1022 then
         Y := Y * (X1p_1022 * X1p53);
         K := K + 1022 - 53;
         if K < -1022 then
            Y := Y * (X1p_1022 * X1p53);
            K := Integer'Max (K + 1022 - 53, -1022);
         end if;
      end if;
      return Y * From_Bits (Interfaces.Unsigned_64 (K + 16#3FF#) * 2**52);
   end Scalbn;
   Ln2_Hi   : constant Long_Float := 6.931_471_803_691_238_164_90e-01;
   Ln2_Lo   : constant Long_Float := 1.908_214_929_270_587_700_02e-10;
   Inv_Ln2  : constant Long_Float := 1.442_695_040_888_963_387_00;
   P1       : constant Long_Float := 1.666_666_666_666_660_190_37e-01;
   P2       : constant Long_Float := -2.777_777_777_701_559_338_42e-03;
   P3       : constant Long_Float := 6.613_756_321_437_934_361_17e-05;
   P4       : constant Long_Float := -1.653_390_220_546_525_153_90e-06;
   P5       : constant Long_Float := 4.138_136_797_057_238_460_39e-08;
   function Exp (X : Long_Float) return Long_Float is
      Arg       : Long_Float := X;
      Hi, Lo, C : Long_Float;
      Xx, Y     : Long_Float;
      K         : Integer;
      Neg       : constant Boolean := (High_Word (X) / 2**31) = 1;
      Hx        : Interfaces.Unsigned_32;
      Half      : Long_Float;
   begin
      Hx := High_Word (X) and 16#7FFF_FFFF#;
      if Hx >= 16#4086_232B# then
         if X /= X then
            return X;
         end if;
         if X > 709.782_712_893_383_973_096 then
            return X * X1p1023;
         end if;
         if X < -745.133_219_101_941_108_42 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            Half := (if Neg then -0.5 else 0.5);
            K := Integer (Long_Float'Truncation (Inv_Ln2 * Arg + Half));
         else
            K := (if Neg then -1 else 1);
         end if;
         Hi := Arg - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         Arg := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := Arg;
         Lo := 0.0;
      else
         return 1.0 + Arg;
      end if;
      Xx := Arg * Arg;
      C := Arg - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (Arg * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;
   Lg1      : constant Long_Float := 6.666_666_666_666_735_130e-01;
   Lg2      : constant Long_Float := 3.999_999_999_940_941_908e-01;
   Lg3      : constant Long_Float := 2.857_142_874_366_239_149e-01;
   Lg4      : constant Long_Float := 2.222_219_843_214_978_396e-01;
   Lg5      : constant Long_Float := 1.818_357_216_161_805_012e-01;
   Lg6      : constant Long_Float := 1.531_383_769_920_937_332e-01;
   Lg7      : constant Long_Float := 1.479_819_860_511_658_591e-01;
   X1p54    : constant Long_Float := From_Bits (16#4350_0000_0000_0000#);
   function Log (X : Long_Float) return Long_Float is
      Arg      : Long_Float := X;
      Ui       : Interfaces.Unsigned_64 := To_Bits (Arg);
      Hx       : Interfaces.Unsigned_32 := High_Word (Arg);
      K        : Integer := 0;
      Is_Zero  : constant Boolean := Interfaces.Shift_Left (Ui, 1) = 0;
      Low_Zero : constant Boolean := Interfaces.Shift_Left (Ui, 32) = 0;
   begin
      if Hx < 16#0010_0000# or else Hx >= 16#8000_0000# then
         if Is_Zero then
            return -1.0 / (Arg * Arg);
         end if;
         if Hx >= 16#8000_0000# then
            return (Arg - Arg) / (Arg - Arg);
         end if;
         K := K - 54;
         Arg := Arg * X1p54;
         Ui := To_Bits (Arg);
         Hx := High_Word (Arg);
      elsif Hx >= 16#7FF0_0000# then
         return Arg;
      elsif Hx = 16#3FF0_0000# and then Low_Zero then
         return 0.0;
      end if;
      Hx := Hx + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Hx / 2**20) - 16#3FF#;
      Hx := (Hx and 16#000F_FFFF#) + 16#3FE6_A09E#;
      Ui := Ui and 16#FFFF_FFFF#;
      Ui := Ui or Interfaces.Shift_Left (Interfaces.Unsigned_64 (Hx), 32);
      Arg := From_Bits (Ui);
      declare
         F    : constant Long_Float := Arg - 1.0;
         Hfsq : constant Long_Float := 0.5 * F * F;
         S    : constant Long_Float := F / (2.0 + F);
         Z    : constant Long_Float := S * S;
         W    : constant Long_Float := Z * Z;
         T1   : constant Long_Float := W * (Lg2 + W * (Lg4 + W * Lg6));
         T3   : constant Long_Float := Lg3 + W * (Lg5 + W * Lg7);
         T2   : constant Long_Float := Z * (Lg1 + W * T3);
         R    : constant Long_Float := T2 + T1;
         Dk   : constant Long_Float := Long_Float (K);
      begin
         return S * (Hfsq + R) + Dk * Ln2_Lo - Hfsq + F + Dk * Ln2_Hi;
      end;
   end Log;
end Ricemath_Acoustics.Libm;
