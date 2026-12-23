package com.ricemath.acoustics;

import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import javax.tools.ToolProvider;

/** Isolated JVM tests of loading precedence and the complete user example. */
public final class LoaderTest {
    private LoaderTest() {}

    private static String run(List<String> arguments, String environment, boolean success) throws Exception {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(arguments);
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ACOUSTICS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_ACOUSTICS_LIB", environment);
        Process process = builder.start();
        // Child output is bounded (a version, diagnostic, or two-line example).
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("Java child timeout");
        }
        String output;
        try (InputStream stream = process.getInputStream()) {
            output = new String(stream.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        }
        if ((process.exitValue() == 0) != success) throw new AssertionError(output);
        return output;
    }

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    /** Test loader choices or print the version in a child JVM.
     * @param args child mode, or no arguments
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            System.out.println(Acoustics.version());
            return;
        }
        String nativeFile = Path.of(System.getProperty("ricemath.acoustics.lib")).toAbsolutePath().toString();
        String classpath = Path.of("target/java").toAbsolutePath().toString();
        String main = LoaderTest.class.getName();
        String missing = Path.of("target/java/absent-native-library").toAbsolutePath().toString();
        String filename = System.mapLibraryName("ricemath_acoustics_capi");
        List<String> base = List.of("-Djava.library.path=" + missing, "-cp", classpath, main, "child");
        String version = Acoustics.version();
        List<String> property = new ArrayList<>(base);
        property.add(0, "-Dricemath.acoustics.lib=" + nativeFile);
        check(run(property, missing, true).strip().equals(version), "property takes priority");
        check(run(base, nativeFile, true).strip().equals(version), "environment loader");
        property.set(0, "-Dricemath.acoustics.lib=" + missing);
        check(run(property, nativeFile, true).strip().equals(version), "fallback after invalid property");
        List<String> system = new ArrayList<>(base);
        system.set(0, "-Djava.library.path=" + Path.of(nativeFile).getParent());
        check(run(system, null, true).strip().equals(version), "system library path");
        String failure = run(base, null, false);
        check(failure.contains("ricemath.acoustics.lib") && failure.contains(filename), "loader diagnostic");
        String platform = Native.platform();
        check(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux name");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos name");
        check(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows name");
        String absent = Native.failure(filename, Native.platform("Plan9", "sparc"), new ArrayList<>()).getMessage();
        check(absent.contains("plan9-sparc") && absent.contains("ricemath.acoustics.lib"),
                "missing platform error names the platform and the property");
        Path jar = Path.of("target/java/native-loader-test.jar").toAbsolutePath();
        try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(jar))) {
            output.putNextEntry(new JarEntry("native/" + platform + "/" + filename));
            Files.copy(Path.of(nativeFile), output);
            output.closeEntry();
        }
        List<String> packed = new ArrayList<>(base);
        packed.set(2, classpath + java.io.File.pathSeparator + jar);
        check(run(packed, null, true).strip().equals(version), "jar resource loader");
        String page = Files.readString(Path.of("java/README.md"));
        String example = page.split("```java\\n", 2)[1].split("```", 2)[0];
        String expected = page.split("Output:\\n\\n```text\\n", 2)[1].split("```", 2)[0];
        Path source = Path.of("target/java/Example.java");
        Files.writeString(source, example);
        int result = ToolProvider.getSystemJavaCompiler().run(null, null, null,
                "--release", "22", "-Xlint:all", "-Werror", "-cp", classpath,
                "-d", classpath, source.toString());
        check(result == 0, "user example compilation");
        check(run(List.of("-Dricemath.acoustics.lib=" + nativeFile, "-cp", classpath, "Example"),
                null, true).replace("\r\n", "\n").equals(expected), "user example output");
        System.out.println("Java loader precedence, jar resource, diagnostics and page example: ok");
    }
}
