package com.ricemath.acoustics;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/**
 * One propagated output: value, standard deviation, gradient, warnings and availability.
 * Arrays and lists are copied on construction and on read.
 *
 * @param output name of the output
 * @param value the value (NaN when unavailable)
 * @param stdDev the standard deviation (NaN when unavailable)
 * @param gradient partial derivatives with respect to the inputs
 * @param warnings warning names, for example near_limit
 * @param unavailableReason reason when the output is unavailable, otherwise null
 */
public record MeasuredResult(String output, double value, double stdDev, double[] gradient,
        List<String> warnings, String unavailableReason) {
    /** Copy mutable parts. */
    public MeasuredResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * An available result.
     *
     * @param output name of the output
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient partial derivatives
     * @param warnings warning names
     * @return the record
     */
    public static MeasuredResult available(String output, double value, double stdDev,
            double[] gradient, List<String> warnings) {
        return new MeasuredResult(output, value, stdDev, gradient, warnings, null);
    }

    /**
     * An unavailable output.
     *
     * @param output name of the output
     * @param reason why no value exists
     * @return the record
     */
    public static MeasuredResult unavailable(String output, String reason) {
        return new MeasuredResult(output, Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }

    /**
     * Whether the output has a value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private void require() {
        if (!isAvailable()) {
            throw new AcousticsException(AcousticsException.Kind.NO_VALUE, output, unavailableReason);
        }
    }

    /**
     * The value.
     *
     * @return the value
     * @throws AcousticsException when unavailable
     */
    @Override
    public double value() {
        require();
        return value;
    }

    /**
     * The standard deviation.
     *
     * @return the standard deviation
     * @throws AcousticsException when unavailable
     */
    @Override
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * The gradient.
     *
     * @return a copy of the gradient
     * @throws AcousticsException when unavailable
     */
    @Override
    public double[] gradient() {
        require();
        return gradient.clone();
    }

    /**
     * The warnings.
     *
     * @return unmodifiable warning names
     */
    @Override
    public List<String> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        if (!isAvailable()) {
            return output + ": unavailable (" + unavailableReason + ")";
        }
        String text = output + ": " + value + " +/- " + stdDev + " gradient=" + Arrays.toString(gradient);
        return warnings.isEmpty() ? text : text + " warnings=" + warnings;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof MeasuredResult r && output.equals(r.output)
                && Double.compare(value, r.value) == 0 && Double.compare(stdDev, r.stdDev) == 0
                && Arrays.equals(gradient, r.gradient) && warnings.equals(r.warnings)
                && Objects.equals(unavailableReason, r.unavailableReason);
    }

    @Override
    public int hashCode() {
        return Objects.hash(output, value, stdDev, Arrays.hashCode(gradient), warnings, unavailableReason);
    }
}
