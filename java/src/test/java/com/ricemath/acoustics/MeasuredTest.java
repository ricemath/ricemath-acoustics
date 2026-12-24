package com.ricemath.acoustics;

import java.util.List;

/** Plain Java tests of the measured records; no native library is needed. */
public final class MeasuredTest {
    private MeasuredTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void rejects(double sd) {
        try {
            new Measured(1.0, sd);
            throw new AssertionError("std_dev accepted: " + sd);
        } catch (AcousticsException e) {
            check(e.kind == AcousticsException.Kind.BAD_STD_DEV && e.code == 16, "kind");
            check(e.field.equals("std_dev") && e.getMessage().contains("std_dev"), "field");
        }
    }

    /**
     * Run the tests.
     * @param args unused
     */
    public static void main(String[] args) {
        Measured m = new Measured(2.5, 0.25);
        check(m.value() == 2.5 && m.stdDev() == 0.25, "preserve");
        check(new Measured(1.0, 0.0).stdDev() == 0.0, "zero allowed");
        Measured e = Measured.exact(-3.0);
        check(e.value() == -3.0 && e.stdDev() == 0.0, "exact");
        rejects(-0.1);
        rejects(Double.POSITIVE_INFINITY);
        rejects(Double.NaN);

        double[] grad = new double[]{1.0, 2.0};
        MeasuredResult r = MeasuredResult.available("density", 1.2, 0.01, grad, List.of("near_limit"));
        grad[0] = 99.0;
        check(r.isAvailable() && r.value() == 1.2 && r.stdDev() == 0.01, "available");
        check(r.gradient()[0] == 1.0 && r.gradient().length == 2, "gradient copy");
        check(r.warnings().equals(List.of("near_limit")), "warnings");
        check(r.toString().contains("near_limit") && r.toString().contains("density"), "toString");
        check(r.equals(MeasuredResult.available("density", 1.2, 0.01, new double[]{1.0, 2.0},
                List.of("near_limit"))), "equals");

        MeasuredResult u = MeasuredResult.unavailable("impedance", "no seam value");
        check(!u.isAvailable(), "unavailable");
        try {
            u.value();
            throw new AssertionError("read of unavailable output");
        } catch (AcousticsException ex) {
            check(ex.kind == AcousticsException.Kind.NO_VALUE, "unavailable kind");
            check(ex.field.equals("impedance") && ex.reason.equals("no seam value"), "output and reason");
        }
        check(AcousticsException.kindOf(17) == AcousticsException.Kind.BAD_CORRELATION, "kind 17");
        check(AcousticsException.kindOf(18 + 256) == AcousticsException.Kind.ALL_UNAVAILABLE, "kind 18");
        check(AcousticsException.kindOf(99) == AcousticsException.Kind.UNKNOWN_ERROR, "unknown");
        check(AcousticsException.kindOf(2) == AcousticsException.Kind.NO_VALUE, "plain kinds");
        System.out.println("Java measured records: ok");
    }
}
