package com.ricemath.acoustics;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java contract tests; no external test framework. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String name) {
        String[] words = name.split("_");
        StringBuilder result = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            result.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return result.toString();
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_acoustics.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        String exclusions = Files.readString(Path.of("docs/language-coverage.md"));
        var functions = Pattern.compile("(?:int32_t |const char \\*)rm_acoustics_(\\w+)\\(([^;]+)\\);")
                .matcher(header);
        int count = 0;
        while (functions.find()) {
            String nativeName = functions.group(1);
            // The forms of this language come with its own task; the shared table names them.
            if (exclusions.contains("| java | " + nativeName + " |")) continue;
            String base = nativeName.replaceFirst("_f32$", "");
            boolean single = nativeName.endsWith("_f32");
            List<Class<?>> parameters = new ArrayList<>();
            for (String p : functions.group(2).split(", ")) {
                if (p.equals("void") || p.endsWith("*detail") || p.startsWith("size_t *") || p.matches("size_t \\w+_len")) continue;
                boolean array = p.contains("*");
                if (array && p.endsWith("*out") && !functions.group(2).contains("size_t out_len")) continue;
                if (p.startsWith("double") || p.startsWith("const double")) parameters.add(array ? double[].class : double.class);
                else if (p.startsWith("float") || p.startsWith("const float")) parameters.add(array ? float[].class : float.class);
                else parameters.add(array ? int[].class : int.class);
            }
            String name = camel(base);
            if (single && parameters.stream().noneMatch(p -> p == float.class || p == float[].class)) name += "F32";
            Method method = Acoustics.class.getMethod(name, parameters.toArray(Class<?>[]::new));
            check(method != null && readme.contains("### " + camel(base)), "Missing method/page: " + nativeName);
            count++;
        }
        check(count > 100, "Incomplete header coverage");
        System.out.println("Java header coverage: " + count + " functions");
    }

    private static void errors() {
        try {
            Acoustics.speedOfSoundAir(-5.0);
            throw new AssertionError("Expected invalid input");
        } catch (AcousticsException error) {
            check(error.kind == AcousticsException.Kind.INVALID_INPUT, "error kind");
            check(error.field.equals("temperature") && !error.reason.isBlank(), "field/reason");
            check(error.getMessage().contains("INVALID_INPUT") && error.getMessage().contains("temperature"), "message");
            check(Acoustics.errorKind(error.code) == error.kind, "native error decoder");
            check(Acoustics.errorKindName(error.code).equals("invalid_input"), "native kind text");
        }
        try {
            Acoustics.absorptionArea(new double[]{1, 2}, new double[]{0.5});
            throw new AssertionError("Expected length mismatch");
        } catch (AcousticsException error) {
            check(error.field.equals("coefficients") && error.reason.contains("length"), "length detail");
            check(error.set == 0 && error.expected == 0 && error.found == 0 && error.index == 0
                    && Double.doubleToLongBits(error.expectedValue) == 0
                    && Double.doubleToLongBits(error.foundValue) == 0, "unset numeric detail");
        }
        try {
            Acoustics.dbFromPowerRatio(0.0);
            throw new AssertionError("Expected no value");
        } catch (AcousticsException error) {
            check(error.kind == AcousticsException.Kind.NO_VALUE, "no value");
        }
        check(Math.abs(Acoustics.dbFromPowerRatio(10.0) - 10.0) < 1e-12, "recovery after errors");
        double[] levels = {40, 60, 50};
        Acoustics.exceedanceLevel(levels, 50.0);
        check(Arrays.equals(levels, new double[]{60, 50, 40}), "mutable input copy back");
        double[] out = {123, 123, 123};
        Acoustics.schroederDecay(new double[]{1, 0.5}, out);
        check(Double.doubleToLongBits(out[2]) == Double.doubleToLongBits(123), "output tail");
        try {
            Acoustics.sosFilter(new double[6], new double[1], new double[0], new double[0]);
            throw new AssertionError("Expected incomplete state row rejection");
        } catch (IllegalArgumentException error) {
            check(error.getMessage().contains("complete rows"), "state shape diagnostic");
        }
        try {
            Acoustics.sosResponseDb(new float[5], 1000.0f, 48000.0f);
            throw new AssertionError("Expected incomplete SOS row rejection");
        } catch (IllegalArgumentException error) {
            check(error.getMessage().contains("complete rows"), "SOS shape diagnostic");
        }
        check(!Acoustics.version().isBlank(), "version");
    }

    private static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Void>> tasks = new ArrayList<>();
            for (int t = 0; t < 4; t++) tasks.add(() -> {
                for (int i = 0; i < 250; i++) {
                    check(Math.abs(Acoustics.dbFromPowerRatio(10.0) - 10.0) < 1e-12, "concurrent f64");
                    check(Math.abs(Acoustics.dbFromPowerRatio(10.0f) - 10.0f) < 1e-5f, "concurrent f32");
                    try {
                        Acoustics.speedOfSoundAir(-5.0);
                        throw new AssertionError("concurrent error missing");
                    } catch (AcousticsException error) {
                        check(error.field.equals("temperature"), "thread-local detail");
                    }
                }
                return null;
            });
            for (var result : pool.invokeAll(tasks)) result.get();
        }
    }

    /** Run the contract tests.
     * @param args unused
     * @throws Exception on test failure
     */
    public static void main(String[] args) throws Exception {
        coverage();
        errors();
        threads();
        System.out.println("Java errors, buffers, and 4 threads: ok");
    }
}
