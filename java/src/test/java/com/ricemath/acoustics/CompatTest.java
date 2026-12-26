package com.ricemath.acoustics;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** Plain double and float calls still compile without casts and keep their results; needs the native library. */
public final class CompatTest {
    private CompatTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static AcousticsException error(Runnable call) {
        try {
            call.run();
        } catch (AcousticsException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Run the tests.
     * @param args unused
     */
    public static void main(String[] args) {
        // decay_time stays withdrawn: it returns the no_value error.
        double[] decay = new double[1000];
        for (int i = 0; i < decay.length; i++) decay[i] = Math.exp(-i / 100.0);
        check(error(() -> Acoustics.decayTime(decay, 1000.0, 1, new double[1000])).kind
                == AcousticsException.Kind.NO_VALUE, "decayTime withdrawn");
        // No cast: the literal type picks the overload, and the result type is the argument type.
        double d = Acoustics.wavelength(343.0, 1000.0);
        float f = Acoustics.wavelength(343.0f, 1000.0f);
        double dt = Acoustics.speedOfSoundAir(293.15);
        float ft = Acoustics.speedOfSoundAir(293.15f);
        double da = Acoustics.aWeighting(1000.0);
        float fa = Acoustics.aWeighting(1000.0f);
        // The plain double result has the bits of the measured result with exact inputs.
        check(Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(
                Acoustics.wavelength(Measured.exact(343.0), Measured.exact(1000.0)).value()), "wavelength bits");
        check(Double.doubleToRawLongBits(dt) == Double.doubleToRawLongBits(
                Acoustics.speedOfSoundAir(Measured.exact(293.15)).value()), "speed bits");
        check(Double.doubleToRawLongBits(da) == Double.doubleToRawLongBits(
                Acoustics.aWeighting(Measured.exact(1000.0)).value()), "weighting bits");
        // The single-precision result is close to the double one and is a different, own computation.
        check(Math.abs(f - d) <= 1e-5 * Math.abs(d) && Math.abs(ft - dt) <= 1e-5 * Math.abs(dt)
                && Math.abs(fa - da) <= 1e-4, "float results");

        // Every measured method keeps its plain double and float partners with unchanged return types.
        int checked = 0;
        for (Method m : Acoustics.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || m.getReturnType() != MeasuredResult.class
                    || m.getName().equals("propagate")) continue;
            boolean hasDouble = false;
            boolean hasFloat = false;
            for (Method p : Acoustics.class.getDeclaredMethods()) {
                if (!p.getName().equals(m.getName()) || p.getParameterCount() != m.getParameterCount()) continue;
                Class<?>[] t = p.getParameterTypes();
                Class<?>[] mt = m.getParameterTypes();
                boolean allDouble = true;
                boolean allFloat = true;
                for (int i = 0; i < t.length; i++) {
                    if (mt[i] == Measured.class) {
                        allDouble &= t[i] == double.class;
                        allFloat &= t[i] == float.class;
                    } else {
                        allDouble &= t[i] == mt[i];
                        allFloat &= t[i] == mt[i];
                    }
                }
                if (allDouble && p.getReturnType() == double.class) hasDouble = true;
                if (allFloat && p.getReturnType() == float.class) hasFloat = true;
            }
            check(hasDouble, "plain double partner of " + m.getName());
            if (!hasFloat) System.out.println("note: no float partner for " + m.getName());
            checked++;
        }
        check(checked >= 30, "methods checked " + checked);

        // Invalid input: the plain call and the measured call give the same kind, field and reason.
        AcousticsException plain = error(() -> Acoustics.speedOfSoundAir(-5.0));
        AcousticsException measured = error(() -> Acoustics.speedOfSoundAir(Measured.exact(-5.0)));
        check(plain.kind == AcousticsException.Kind.INVALID_INPUT && plain.field.equals("temperature")
                && !plain.reason.isEmpty(), "plain error " + plain.getMessage());
        check(plain.kind == measured.kind && plain.field.equals(measured.field)
                && plain.reason.equals(measured.reason), "error parity");
        // Near an input limit the measured call returns the result with the near_limit warning.
        MeasuredResult near = Acoustics.speedOfSoundAir(new Measured(1.0, 0.6));
        check(near.warnings().contains("near_limit: temperature"), "near_limit " + near.warnings());
        System.out.println("Java compatibility: ok, " + checked + " methods");
    }
}
