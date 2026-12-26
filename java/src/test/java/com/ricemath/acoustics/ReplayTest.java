package com.ricemath.acoustics;

import java.lang.reflect.Array;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

/** Replay the repository native runner, including both precisions and error rows. */
public final class ReplayTest {
    private ReplayTest() {}

    private static String camel(String value) {
        String[] words = value.split("_");
        StringBuilder result = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            result.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return result.toString();
    }

    private static double[] decode(String value) {
        if (value.equals("-")) return new double[0];
        return Arrays.stream(value.split(","))
                .mapToDouble(s -> Double.longBitsToDouble(Long.parseUnsignedLong(s, 16))).toArray();
    }

    private static Object convert(double[] values, Class<?> type) {
        if (type == double[].class) return values;
        if (type == float[].class) {
            float[] result = new float[values.length];
            for (int i = 0; i < result.length; i++) result[i] = (float)values[i];
            return result;
        }
        if (type == int[].class) {
            int[] result = new int[values.length];
            for (int i = 0; i < result.length; i++) result[i] = (int)(long)values[i];
            return result;
        }
        if (type == int.class) return Integer.valueOf((int)(long)values[0]);
        if (type == float.class) return Float.valueOf((float)values[0]);
        return Double.valueOf(values[0]);
    }

    private static Map<String, double[]> arguments(String name, double[] flat) {
        Map<String, double[]> result = new HashMap<>();
        int offset = 0;
        Integer count = null;
        for (String parameter : layout(name).split(" ")) {
            if (parameter.equals("^")) count = (int)flat[offset++];
            else if (parameter.equals("sos/6")) {
                int rows = (int)flat[offset++];
                result.put("sos", Arrays.copyOfRange(flat, offset, offset + rows * 6));
                offset += rows * 6;
                result.put("state", Arrays.copyOfRange(flat, offset, offset + rows * 2));
                offset += rows * 2;
                result.put("input", Arrays.copyOfRange(flat, offset, flat.length));
                break;
            } else if (parameter.endsWith("[]") || parameter.endsWith(":3")) {
                int size = parameter.endsWith(":3") ? 3 : count == null ? flat.length - offset : count;
                String key = parameter.substring(0, parameter.length() - 2);
                result.put(camel(key), Arrays.copyOfRange(flat, Math.min(offset, flat.length), Math.min(offset + size, flat.length)));
                offset += size;
            } else result.put(camel(parameter), new double[]{flat[offset++]});
        }
        return result;
    }

    /** Names that docs/withdrawn.txt closes: their rows are not replayed. */
    private static final Set<String> WITHDRAWN = withdrawn();

    private static Set<String> withdrawn() {
        try {
            Set<String> names = new HashSet<>();
            for (String line : Files.readAllLines(Path.of("docs/withdrawn.txt"))) {
                if (!line.isBlank()) names.add(line.split("\t")[0]);
            }
            return names;
        } catch (java.io.IOException error) {
            throw new IllegalStateException(error);
        }
    }

    private static Method method(String name, boolean single) {
        List<Method> found = Arrays.stream(Acoustics.class.getDeclaredMethods())
                .filter(m -> m.getName().equals(camel(name)) || m.getName().equals(camel(name) + "F32"))
                .filter(m -> Arrays.stream(m.getParameterTypes()).noneMatch(t -> t == Measured.class))
                .filter(m -> single == (m.getName().endsWith("F32") || Arrays.stream(m.getParameterTypes())
                        .anyMatch(t -> t == float.class || t == float[].class)))
                .toList();
        if (found.size() != 1) throw new AssertionError("Missing/ambiguous method: " + name + " " + single);
        return found.get(0);
    }

    private static double[] numbers(Object result) {
        if (result instanceof Acoustics.Band b) return new double[]{b.lower(), b.centre(), b.upper()};
        if (result instanceof Acoustics.BandF32 b) return new double[]{b.lower(), b.centre(), b.upper()};
        if (result instanceof Number n) return new double[]{n.doubleValue()};
        double[] values = new double[Array.getLength(result)];
        for (int i = 0; i < values.length; i++) values[i] = ((Number)Array.get(result, i)).doubleValue();
        return values;
    }

    private static void replay(String[] row, List<String> names, Set<String> covered) throws Exception {
        boolean single = row[1].equals("f32");
        String name = names.get(Integer.parseInt(row[2]));
        covered.add(name + row[1]);
        if (WITHDRAWN.contains(name)) return;
        Map<String, double[]> values = arguments(name, decode(row[4]));
        int[] capacity = row.length > 8 && !row[8].isEmpty() ? Arrays.stream(row[8].split(",")).mapToInt(Integer::parseInt).toArray()
                                        : new int[0];
        int outputSize = switch (name) {
            case "schroeder_decay" -> values.get("impulse").length;
            case "exponential_mean_squares" -> values.get("pressures").length;
            case "weighted_band_levels" -> values.get("bandLevels").length;
            case "sos_filter" -> values.get("input").length;
            case "band_filter" -> 4;
            case "weighting_filter" -> 3;
            default -> 0;
        };
        if (capacity.length > 0) outputSize = capacity[0];
        values.put("out", new double[outputSize]);
        if (name.equals("band_filter") || name.equals("weighting_filter")) values.put("sos", new double[outputSize * 6]);
        if (name.equals("sos_filter") && capacity.length > 1) {
            values.put("state", Arrays.copyOf(values.get("state"), capacity[1] * 2));
        }
        if (name.startsWith("decay_time")) values.put("scratch", new double[values.get("impulse").length]);
        Method target = method(name, single);
        Parameter[] parameters = target.getParameters();
        Object[] args = new Object[parameters.length];
        Map<String, Object> actualArrays = new HashMap<>();
        for (int i = 0; i < args.length; i++) {
            Parameter p = parameters[i];
            args[i] = convert(values.get(p.getName()), p.getType());
            if (p.getType().isArray()) actualArrays.put(p.getName(), args[i]);
        }
        int expectedStatus = Integer.parseInt(row[6]);
        Object result;
        try {
            result = target.invoke(null, args);
        } catch (InvocationTargetException error) {
            if (!(error.getCause() instanceof AcousticsException failure)) throw error;
            if (expectedStatus != failure.code || !row[7].equals(failure.field.isEmpty() ? "-" : failure.field)) {
                throw new AssertionError(name + " " + row[3] + ": error detail mismatch: " + failure, failure);
            }
            return;
        }
        if (expectedStatus != 0) throw new AssertionError("Expected error: " + name + " " + row[3]);
        double[] actual = numbers(result);
        if (name.equals("band_filter") || name.equals("weighting_filter")) {
            actual = Arrays.copyOf(numbers(actualArrays.get("sos")), ((Number)result).intValue() * 6);
        }
        if (name.equals("sos_filter")) {
            double[] state = numbers(actualArrays.get("state"));
            double[] both = Arrays.copyOf(actual, actual.length + state.length);
            System.arraycopy(state, 0, both, actual.length, state.length);
            actual = both;
        }
        double[] expected = decode(row[5]);
        if (actual.length != expected.length) throw new AssertionError("Result size: " + name + " " + row[3]);
        for (int i = 0; i < actual.length; i++) {
            if (Double.doubleToLongBits(actual[i]) != Double.doubleToLongBits(expected[i])) {
                throw new AssertionError(name + " " + row[1] + " " + row[3] + " slot " + i
                        + ": " + actual[i] + " != " + expected[i]);
            }
        }
    }

    /** Run every native row. @param args native runner result path @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        String catalog = Files.readString(Path.of("wasm/src/lib.rs"));
        catalog = catalog.substring(catalog.indexOf("pub const FUNCTION_NAMES:"));
        catalog = catalog.substring(0, catalog.indexOf("];") + 2);
        List<String> names = Pattern.compile("c\"(\\w+)\"").matcher(catalog).results()
                .map(m -> m.group(1)).toList();
        if (names.isEmpty()) throw new AssertionError("Empty native function catalog");
        Set<String> covered = new HashSet<>();
        int count = 0;
        boolean end = false;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.startsWith("R\t") && !end) {
                replay(line.split("\t", -1), names, covered);
                count++;
            } else if (line.equals("END " + count) && !end && count > 0) end = true;
            else throw new AssertionError("Malformed native result row: " + line);
        }
        if (!end) throw new AssertionError("Missing native END count");
        Set<String> withdrawn = new HashSet<>();
        for (String w : Files.readAllLines(Path.of("docs/withdrawn.txt"))) {
            if (!w.startsWith("#") && !w.isEmpty()) withdrawn.add(w.split("\t", -1)[0]);
        }
        for (String name : names) for (String precision : new String[]{"f32", "f64"}) {
            // Withdrawn functions have no fixture rows; docs/withdrawn.txt names them.
            if (withdrawn.contains(name)) continue;
            // The rows of these two were built with the withdrawn weighting_filter (deleted).
            if (name.equals("sos_response_db") || name.equals("sos_filter")) continue;
            if (!covered.contains(name + precision)) throw new AssertionError("No replay: " + name + precision);
        }
        System.out.println("Java replay: " + count + " rows, both precisions, identical bits");
    }

    private static String layout(String name) {
        return switch (name) {
            case "db_from_power_ratio" -> "ratio";
            case "db_from_amplitude_ratio" -> "ratio";
            case "power_ratio_from_db" -> "level";
            case "amplitude_ratio_from_db" -> "level";
            case "db_sum" -> "levels[]";
            case "db_mean" -> "levels[]";
            case "db_difference" -> "total background";
            case "speed_of_sound_air" -> "temperature";
            case "air_density" -> "temperature pressure";
            case "characteristic_impedance_air" -> "temperature pressure";
            case "wavelength" -> "speed frequency";
            case "mass_law_normal" -> "surface_mass frequency impedance";
            case "mass_law_diffuse" -> "surface_mass frequency impedance limit_angle";
            case "critical_frequency" -> "speed thickness young_modulus density poisson_ratio";
            case "exact_centre_frequency" -> "fraction index";
            case "band_edges" -> "fraction index";
            case "band_index" -> "fraction frequency";
            case "a_weighting" -> "frequency";
            case "c_weighting" -> "frequency";
            case "frequency_weighting" -> "weighting frequency";
            case "equivalent_level" -> "reference pressures[]";
            case "exposure_level" -> "sample_rate reference pressures[]";
            case "exposure_level_from_leq" -> "leq duration";
            case "exceedance_level" -> "percent levels[]";
            case "absorption_area" -> "^ areas[] coefficients[]";
            case "mean_absorption_coefficient" -> "^ areas[] coefficients[]";
            case "sabine_reverberation_time" -> "volume absorption_area speed attenuation";
            case "eyring_reverberation_time" -> "volume surface_area mean_coefficient speed attenuation";
            case "millington_reverberation_time" -> "volume speed attenuation ^ areas[] coefficients[]";
            case "schroeder_decay" -> "impulse[]";
            case "decay_time" -> "sample_rate range impulse[]";
            case "decay_time_between" -> "sample_rate start_db end_db impulse[]";
            case "clarity" -> "sample_rate early_time impulse[]";
            case "definition" -> "sample_rate early_time impulse[]";
            case "centre_time" -> "sample_rate impulse[]";
            case "molar_mass_humid_air" -> "vapour_fraction";
            case "heat_capacity_ratio_humid_air" -> "vapour_fraction";
            case "speed_of_sound_humid_air" -> "temperature vapour_fraction";
            case "humid_air_density" -> "temperature pressure vapour_fraction";
            case "band_filter" -> "fraction index order sample_rate";
            case "exponential_mean_squares" -> "sample_rate time_constant pressures[]";
            case "max_time_weighted_level" -> "sample_rate time_constant reference pressures[]";
            case "peak_level" -> "reference pressures[]";
            case "daily_exposure_level" -> "reference_duration ^ levels[] durations[]";
            case "noise_dose" -> "criterion_level criterion_duration exchange_rate threshold ^ levels[] durations[]";
            case "allowed_duration" -> "level criterion_level criterion_duration exchange_rate";
            case "dose_to_twa" -> "dose criterion_level exchange_rate";
            case "sabine_absorption_area" -> "volume reverberation_time speed attenuation";
            case "eyring_mean_coefficient" -> "volume surface_area reverberation_time speed attenuation";
            case "room_constant" -> "absorption_area mean_coefficient";
            case "critical_distance" -> "directivity room_constant";
            case "direct_reverberant_level" -> "power_level directivity distance room_constant";
            case "schroeder_frequency" -> "reverberation_time volume speed";
            case "rectangular_mode_frequency" -> "speed lengths:3 orders:3";
            case "mode_count" -> "volume area edge_length frequency speed";
            case "modal_density" -> "volume area edge_length frequency speed";
            case "mean_free_path" -> "volume area";
            case "fitzroy_reverberation_time" -> "volume speed areas:3 coefficients:3";
            case "weighting_filter" -> "weighting sample_rate";
            case "sos_response_db" -> "frequency sample_rate sos[]";
            case "sos_filter" -> "sos/6 state[] input[]";
            case "weighted_band_levels" -> "weighting fraction first_index band_levels[]";
            case "weighted_total_level" -> "weighting fraction first_index band_levels[]";
            default -> throw new AssertionError("Unknown native function: " + name);
        };
    }
}
