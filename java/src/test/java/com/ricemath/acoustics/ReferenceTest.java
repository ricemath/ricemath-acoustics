package com.ricemath.acoustics;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.Set;

/** Replays tests/data/uncertain_reference.tsv through the Java API; needs the native library. */
public final class ReferenceTest {
    private ReferenceTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static double[] parse(String list) {
        String[] parts = list.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) out[i] = Double.parseDouble(parts[i]);
        return out;
    }

    /**
     * Run the tests.
     * @param args the path of uncertain_reference.tsv
     * @throws Exception if the table cannot be read
     */
    private static Set<String> withdrawn() throws java.io.IOException {
        Set<String> names = new HashSet<>();
        for (String line : Files.readAllLines(Path.of("docs/withdrawn.txt"))) {
            if (!line.isBlank()) names.add(line.split("\t")[0]);
        }
        return names;
    }

    public static void main(String[] args) throws Exception {
        Set<String> covered = new HashSet<>();
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] cols = line.split("\t");
            if (withdrawn().contains(cols[0])) continue;
            double[] x = parse(cols[1]);
            double[] want = parse(cols[2]);
            String name = camel(cols[0]);
            covered.add(name);
            // Unit standard deviations: the standard deviation is the norm of the gradient.
            double[] sd = new double[x.length];
            for (int i = 0; i < x.length; i++) sd[i] = 1e-6 * Math.max(Math.abs(x[i]), 1.0);
            MeasuredResult r = Acoustics.propagate(name, x, sd, null);
            check(r.gradient().length == want.length, name + " gradient length");
            double sum = 0.0;
            for (int i = 0; i < want.length; i++) {
                double g = r.gradient()[i];
                check(Math.abs(g - want[i]) <= 1e-9 * Math.max(Math.abs(want[i]), 1e-300),
                        name + " gradient " + i + ": " + g + " against " + want[i]);
                sum += want[i] * want[i] * sd[i] * sd[i];
            }
            check(Math.abs(r.stdDev() - Math.sqrt(sum)) <= 1e-9 * Math.max(Math.sqrt(sum), 1e-300),
                    name + " stdDev " + r.stdDev());
            check(r.value() == r.value(), name + " value is a number");
            rows++;
        }
        check(rows >= 70, "rows " + rows);

        // The selector call frequencyWeighting is covered through the A and C rows.
        for (int code = 0; code < 2; code++) {
            String plain = code == 0 ? "aWeighting" : "cWeighting";
            MeasuredResult sel = Acoustics.propagate("frequencyWeighting", code, new double[] {1000.0},
                    new double[] {1.0}, null);
            MeasuredResult direct = Acoustics.propagate(plain, new double[] {1000.0}, new double[] {1.0}, null);
            check(Double.doubleToRawLongBits(sel.gradient()[0])
                    == Double.doubleToRawLongBits(direct.gradient()[0]), "selector " + plain);
        }
        covered.add("frequencyWeighting");

        // Every in-scope method (a public static method that takes Measured values) is covered.
        int methods = 0;
        for (Method m : Acoustics.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || !Modifier.isStatic(m.getModifiers())) continue;
            if (m.getReturnType() != MeasuredResult.class || m.getName().equals("propagate")) continue;
            check(covered.contains(m.getName()), "no reference row for " + m.getName());
            methods++;
        }
        check(methods >= 31, "in-scope methods " + methods);
        System.out.println("Java reference table: ok, " + rows + " rows, " + methods + " methods");
    }
}
