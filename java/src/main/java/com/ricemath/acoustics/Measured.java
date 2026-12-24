package com.ricemath.acoustics;

/**
 * A measured number: a value with a standard deviation in the unit of the value.
 *
 * @param value the value
 * @param stdDev the standard deviation; finite and not negative, 0 means exact
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new AcousticsException(AcousticsException.Kind.BAD_STD_DEV, "std_dev",
                    "standard deviation must be finite and not negative");
        }
    }

    /**
     * An exact input.
     *
     * @param x the value
     * @return a record with zero standard deviation
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
