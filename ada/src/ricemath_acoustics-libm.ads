--  Ports of functions of the Rust crate libm 0.2.16 (f64), so the bits equal the Rust bits.
--  Origin of Exp: FreeBSD e_exp.c, Copyright (C) 2004 by Sun Microsystems, Inc.
--  Permission to use, copy, modify, and distribute this software is freely granted,
--  provided that this notice is preserved. The libm crate is under the MIT licence.

package Ricemath_Acoustics.Libm
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the unit does float arithmetic and bit casts.

   function Scalbn (X : Long_Float; N : Integer) return Long_Float;

   function Exp (X : Long_Float) return Long_Float;

   --  Origin of Log: FreeBSD e_log.c, Copyright (C) 1993 by Sun Microsystems, Inc.
   --  Same permission notice as for Exp.
   function Log (X : Long_Float) return Long_Float;

end Ricemath_Acoustics.Libm;
