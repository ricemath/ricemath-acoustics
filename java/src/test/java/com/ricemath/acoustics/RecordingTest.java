package com.ricemath.acoustics;

import java.nio.file.Files;
import java.nio.file.Path;

/** Replays the reference rows of tests/data in place for recording levels and programme loudness. */
public final class RecordingTest {
    private RecordingTest() {}

    private static double[] numbers(String text, String separator) {
        String[] parts = text.split(separator);
        double[] values = new double[parts.length];
        for (int i = 0; i < parts.length; i++) values[i] = Double.parseDouble(parts[i]);
        return values;
    }

    private static void near(double got, double want, String row) {
        if (Math.abs(got - want) > 1e-9 * Math.max(1.0, Math.abs(want))) {
            throw new AssertionError(row + ": " + got + " vs " + want);
        }
    }

    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/recording.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] f = line.split("\t");
            double want = Double.parseDouble(f[2]);
            double[] a = numbers(f[1], ";");
            switch (f[0]) {
                case "highest_band_index" -> {
                    check(Acoustics.highestBandIndex((int)a[0], a[1]) == (int)want, line);
                    rows++;
                }
                case "recording_band_levels" -> {
                    int order = (int)a[2];
                    double[] samples = java.util.Arrays.copyOfRange(a, 6, a.length);
                    double[] out = Acoustics.recordingBandLevels((int)a[0], (int)a[1], order, samples, a[3], a[4], a[5],
                            new double[order * 6], new double[order * 2], new double[1]);
                    near(out[0], want, f[0]);
                    rows++;
                }
                case "recording_total_level" -> {
                    double[] samples = java.util.Arrays.copyOfRange(a, 3, a.length);
                    double got = Acoustics.recordingTotalLevel(2, samples, a[0], a[1], a[2], new double[18], new double[6]);
                    near(got, want, f[0]);
                    rows++;
                }
                default -> { }
            }
        }
        for (String line : Files.readAllLines(Path.of("tests/data/loudness.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] f = line.split("\t");
            if (f[0].equals("integrated_loudness")) {
                near(Acoustics.integratedLoudness(numbers(f[1], ";")), Double.parseDouble(f[2]), f[0]);
                rows++;
            }
        }
        check(rows > 20, "rows replayed: " + rows);
        try {
            Acoustics.highestBandIndex(1, -1.0);
            throw new AssertionError("Expected invalid input");
        } catch (AcousticsException error) {
            check(error.kind == AcousticsException.Kind.INVALID_INPUT, "kind");
        }
        try {
            Acoustics.recordingTotalLevel(7, new double[] {1.0}, 48000.0, 1.0, 2e-5, new double[18], new double[6]);
            throw new AssertionError("Expected invalid weighting");
        } catch (AcousticsException error) {
            check(error.kind == AcousticsException.Kind.INVALID_INPUT, "weighting kind");
        }
        System.out.println("Java recording replay: " + rows + " rows, invalid input ok");
    }

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}
