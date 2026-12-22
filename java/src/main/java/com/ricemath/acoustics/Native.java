package com.ricemath.acoustics;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

/** Owns immutable native handles; all argument memory is confined to each call. */
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final MemoryLayout SIZE = LINKER.canonicalLayouts().get("size_t");
    // The library remains loaded for the class loader lifetime; this arena holds no call data.
    private static final Arena LIBRARY = Arena.ofAuto();
    private static final SymbolLookup SYMBOLS = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    // Restricted FFM operations are confined to this checked native boundary.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_acoustics_capi");
        List<Throwable> failures = new ArrayList<>();
        String[] choices = {System.getProperty("ricemath.acoustics.lib"),
                            System.getenv("RICEMATH_ACOUSTICS_LIB")};
        for (String choice : choices) {
            if (choice == null || choice.isBlank()) continue;
            try {
                return SymbolLookup.libraryLookup(Path.of(choice), LIBRARY);
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error);
            }
        }
        String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
                .replaceAll("[^a-z0-9]", "") + "-" + System.getProperty("os.arch");
        for (String resource : new String[]{"/com/ricemath/acoustics/native/" + platform + "/" + filename,
                                            "/com/ricemath/acoustics/native/" + filename}) {
            try (InputStream stream = Native.class.getResourceAsStream(resource)) {
                if (stream == null) continue;
                Path extracted = Files.createTempFile("ricemath-acoustics-", "-" + filename);
                extracted.toFile().deleteOnExit();
                Files.copy(stream, extracted, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, LIBRARY);
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error);
            }
        }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try {
                return SymbolLookup.libraryLookup(Path.of(directory, filename), LIBRARY);
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error);
            }
        }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + filename
                + "; set -Dricemath.acoustics.lib=/path/to/" + filename
                + " or RICEMATH_ACOUSTICS_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    private static MemoryLayout layout(char code) {
        return switch (code) {
            case 'd' -> JAVA_DOUBLE;
            case 'f' -> JAVA_FLOAT;
            case 'i' -> JAVA_INT;
            case 'l' -> SIZE;
            default -> ADDRESS;
        };
    }

    // Restricted FFM operations are confined to this checked native boundary.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, String signature, boolean text) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] arguments = signature.chars().mapToObj(c -> layout((char)c))
                    .toArray(MemoryLayout[]::new);
            return LINKER.downcallHandle(SYMBOLS.find("rm_acoustics_" + name)
                    .orElseThrow(() -> new UnsatisfiedLinkError("Missing C function: " + name)),
                    FunctionDescriptor.of(text ? ADDRESS : JAVA_INT, arguments));
        });
    }

    // Restricted FFM operations are confined to this checked native boundary.
    @SuppressWarnings("restricted")
    static Object utility(String name, boolean text, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            Object value = handle(name, args.length == 0 ? "" : "i", text).invokeWithArguments(args);
            return text ? ((MemorySegment)value).reinterpret(256, arena, null).getString(0) : value;
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native call failed: " + name, error);
        }
    }

    private static MemorySegment array(Arena arena, Object value) {
        MemorySegment heap;
        if (value instanceof double[] a) heap = MemorySegment.ofArray(a);
        else if (value instanceof float[] a) heap = MemorySegment.ofArray(a);
        else heap = MemorySegment.ofArray((int[])value);
        MemorySegment nativeArray = arena.allocate(Math.max(1, heap.byteSize()), 8);
        MemorySegment.copy(heap, 0, nativeArray, 0, heap.byteSize());
        return nativeArray;
    }

    private static void copyBack(Object value, MemorySegment nativeArray) {
        MemorySegment heap;
        if (value instanceof double[] a) heap = MemorySegment.ofArray(a);
        else if (value instanceof float[] a) heap = MemorySegment.ofArray(a);
        else heap = MemorySegment.ofArray((int[])value);
        MemorySegment.copy(nativeArray, 0, heap, 0, heap.byteSize());
    }

    static Object call(String name, String signature, char result, Object... values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(result == 'b' ? 24 : result == 'B' ? 12 : 8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> arguments = new ArrayList<>();
            for (int i = 0; i < values.length; i++) {
                char type = signature.charAt(i);
                Object value = values[i];
                if (type == 'p') value = out;
                else if ("DFIvwu".indexOf(type) >= 0) value = array(arena, value);
                else if (type == 'l') {
                    long count = ((Number)value).longValue();
                    if (SIZE.byteSize() == 4) value = Integer.valueOf(Math.toIntExact(count));
                    else value = Long.valueOf(count);
                }
                arguments.add(value);
            }
            arguments.add(detail);
            int status;
            try {
                status = (int)handle(name, signature + "p", false).invokeWithArguments(arguments);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException("Native call failed: " + name, error);
            }
            for (int i = 0; i < values.length; i++) {
                if ("vwu".indexOf(signature.charAt(i)) >= 0) {
                    copyBack(values[i], (MemorySegment)arguments.get(i));
                }
            }
            if (status != 0) throw new AcousticsException(status, detail);
            return switch (result) {
                case 'd' -> out.get(JAVA_DOUBLE, 0);
                case 'f' -> out.get(JAVA_FLOAT, 0);
                case 'i' -> out.get(JAVA_INT, 0);
                case 'l' -> Math.toIntExact(SIZE.byteSize() == 8 ? out.get(JAVA_LONG, 0)
                                                               : Integer.toUnsignedLong(out.get(JAVA_INT, 0)));
                case 'b' -> new Acoustics.Band(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_DOUBLE, 16));
                case 'B' -> new Acoustics.BandF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4), out.get(JAVA_FLOAT, 8));
                default -> null;
            };
        }
    }
}
