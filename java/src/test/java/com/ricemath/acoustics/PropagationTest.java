package com.ricemath.acoustics;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Tests of the measured overloads and the array-based propagate methods; needs the native library. */
public final class PropagationTest {
    private PropagationTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-12 * Math.max(1.0, Math.abs(b));
    }

    private static AcousticsException expectError(Runnable call) {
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
        // Nominal bits equal the plain call.
        MeasuredResult d = Acoustics.airDensity(Measured.exact(293.15), Measured.exact(101325.0));
        check(Double.doubleToRawLongBits(d.value())
                == Double.doubleToRawLongBits(Acoustics.airDensity(293.15, 101325.0)), "air density bits");
        MeasuredResult w = Acoustics.wavelength(Measured.exact(343.0), Measured.exact(1000.0));
        check(Double.doubleToRawLongBits(w.value())
                == Double.doubleToRawLongBits(Acoustics.wavelength(343.0, 1000.0)), "wavelength bits");
        MeasuredResult a = Acoustics.frequencyWeighting(0, Measured.exact(1000.0));
        check(Double.doubleToRawLongBits(a.value())
                == Double.doubleToRawLongBits(Acoustics.frequencyWeighting(0, 1000.0)), "weighting bits");
        // All inputs exact: zero standard deviation.
        check(w.stdDev() == 0.0 && w.warnings().isEmpty(), "exact inputs");

        // Identity correlation when omitted; gradient of c / f is (1/f, -c/f^2).
        MeasuredResult p = Acoustics.wavelength(new Measured(343.0, 2.0), new Measured(1000.0, 10.0));
        double g0 = 1.0 / 1000.0;
        double g1 = -343.0 / 1.0e6;
        check(near(p.gradient()[0], g0) && near(p.gradient()[1], g1), "gradient");
        double identity = Math.sqrt(g0 * g0 * 4.0 + g1 * g1 * 100.0);
        check(near(p.stdDev(), identity), "identity variance");
        // An exact input contributes zero.
        MeasuredResult one = Acoustics.wavelength(new Measured(343.0, 2.0), Measured.exact(1000.0));
        check(near(one.stdDev(), Math.abs(g0) * 2.0), "exact input contributes zero");
        // Explicit correlation: full covariance sum.
        double r = 0.5;
        double[][] corr = {{1.0, r}, {r, 1.0}};
        MeasuredResult c = Acoustics.propagate("wavelength", new double[] {343.0, 1000.0},
                new double[] {2.0, 10.0}, corr);
        double variance = g0 * g0 * 4.0 + g1 * g1 * 100.0 + 2.0 * g0 * g1 * 2.0 * 10.0 * r;
        check(near(c.stdDev(), Math.sqrt(variance)), "correlated variance");
        check(near(Acoustics.propagate("wavelength", new double[] {343.0, 1000.0},
                new double[] {2.0, 10.0}, null).stdDev(), identity), "null is identity");
        MeasuredResult fw = Acoustics.propagate("frequencyWeighting", 0, new double[] {1000.0},
                new double[] {1.0}, null);
        check(fw.gradient().length == 1 && fw.stdDev() > 0.0, "selector call");

        // near_limit warning names the input and logs one WARNING.
        List<LogRecord> records = new ArrayList<>();
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        java.util.logging.Logger logger = java.util.logging.Logger.getLogger("com.ricemath.acoustics");
        logger.addHandler(handler);
        MeasuredResult s = Acoustics.speedOfSoundAir(new Measured(1.0, 0.6));
        logger.removeHandler(handler);
        check(s.warnings().equals(List.of("near_limit: temperature")), "warning " + s.warnings());
        check(s.toString().contains("near_limit: temperature"), "toString");
        check(records.size() == 1 && records.get(0).getLevel() == Level.WARNING, "one WARNING record");

        // Native errors keep kind, reason and input.
        AcousticsException bad = expectError(() -> Acoustics.airDensity(new Measured(-5.0, 0.0),
                new Measured(101325.0, 0.0)));
        check(bad.kind == AcousticsException.Kind.INVALID_INPUT && !bad.reason.isEmpty()
                && bad.field.equals("temperature"), "out of range " + bad.getMessage());
        AcousticsException shape = expectError(() -> Acoustics.propagate("wavelength",
                new double[] {343.0, 1000.0}, new double[] {2.0, 10.0}, new double[][] {{1.0}}));
        check(shape.kind == AcousticsException.Kind.BAD_CORRELATION, "shape");
        AcousticsException asym = expectError(() -> Acoustics.propagate("wavelength",
                new double[] {343.0, 1000.0}, new double[] {2.0, 10.0}, new double[][] {{1.0, 0.5}, {0.1, 1.0}}));
        check(asym.kind == AcousticsException.Kind.BAD_CORRELATION, "asymmetric");
        AcousticsException unknown = expectError(() -> Acoustics.propagate("nothing", new double[0],
                new double[0], null));
        check(unknown.kind == AcousticsException.Kind.INVALID_INPUT, "unknown name");
        System.out.println("Java propagation: ok");
    }
}
