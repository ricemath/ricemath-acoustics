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
        for (String line : Files.readAllLines(Path.of("tests/data/loudness.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] f = line.split("\t");
            if (f[0].equals("integrated_loudness")) {
                near(Acoustics.integratedLoudness(numbers(f[1], ";")), Double.parseDouble(f[2]), f[0]);
                rows++;
            }
        }
        check(rows > 0, "rows replayed: " + rows);
        System.out.println("Java recording replay: " + rows + " rows");
    }

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}
