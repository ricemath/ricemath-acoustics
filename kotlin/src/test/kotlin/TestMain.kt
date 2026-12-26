import com.ricemath.acoustics.kotlin.AcousticsException
import com.ricemath.acoustics.kotlin.ErrorKind
import com.ricemath.acoustics.kotlin.decayTime
import com.ricemath.acoustics.kotlin.measured
import com.ricemath.acoustics.kotlin.propagate
import com.ricemath.acoustics.kotlin.speedOfSoundAir
import com.ricemath.acoustics.kotlin.wavelength
import java.io.ByteArrayOutputStream
import java.io.PrintStream
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.sqrt

/** Tests of the Kotlin package. Run: TestMainKt <coverage|replay|errors|page> [files]. */

private const val FACADE = "com.ricemath.acoustics.kotlin.AcousticsKt"
private const val SRC = "kotlin/src/main/kotlin/com/ricemath/acoustics/kotlin/Acoustics.kt"

private fun check(ok: Boolean, text: () -> String) {
    if (!ok) throw AssertionError(text())
}

private fun camel(s: String): String {
    val w = s.split("_")
    return w[0] + w.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

/** The names of the C functions, read from the two headers. */
private fun headerFunctions(): List<String> {
    val text = listOf("capi/include/ricemath_acoustics.h", "capi/include/ricemath_acoustics_uncertain.h")
        .joinToString("\n") { Files.readString(Path.of(it)) }
    val names = Regex("""\b(rm_acoustics_\w+)\s*\(""").findAll(text).map { it.groupValues[1] }.toSortedSet().toList()
    check(names.isNotEmpty()) { "no C function found in the headers" }
    return names
}

private fun coverage() {
    val source = Files.readString(Path.of(SRC))
    val table = Files.readAllLines(Path.of("docs/language-coverage.md")).filter { it.startsWith("|") }
        .map { l -> l.trim('|').split("|").map { it.trim() } }
        .filter { it.size >= 3 && it[0] == "Kotlin" && it[2].isNotEmpty() }
        .associate { it[1] to it[2] }
    var called = 0
    var named = 0
    for (c in headerFunctions()) {
        var base = c.removePrefix("rm_acoustics_")
        var kind = "plain"
        if (base.endsWith("_propagate")) { base = base.removeSuffix("_propagate"); kind = "measured" }
        else if (base.endsWith("_u")) { base = base.removeSuffix("_u"); kind = "measured" }
        if (base.endsWith("_f32")) { base = base.removeSuffix("_f32"); if (kind == "plain") kind = "float" }
        val name = camel(base)
        val params = Regex("""fun $name\(([^)]*)\)""").findAll(source).map { it.groupValues[1] }.toList()
        val found = when (kind) {
            "measured" -> params.any { "Measured" in it } || source.contains("fun ${name}U(")
            "float" -> params.any { "Float" in it } || source.contains("fun ${name}F32(")
            else -> params.isNotEmpty()
        }
        if (found) called++
        else {
            check(table.containsKey(c)) { "$c: no Kotlin call and no reason in docs/language-coverage.md" }
            named++
        }
    }
    println("Kotlin coverage: ${called + named} functions, $called with a call, $named with a reason")
}

private fun decode(v: String): DoubleArray =
    if (v == "-") DoubleArray(0) else v.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private fun convert(v: DoubleArray, type: Class<*>): Any = when (type) {
    DoubleArray::class.java -> v
    FloatArray::class.java -> FloatArray(v.size) { v[it].toFloat() }
    IntArray::class.java -> IntArray(v.size) { v[it].toLong().toInt() }
    Int::class.javaPrimitiveType -> v[0].toLong().toInt()
    Float::class.javaPrimitiveType -> v[0].toFloat()
    else -> v[0]
}

private fun layouts(): Map<String, String> {
    val java = Files.readString(Path.of("java/src/test/java/com/ricemath/acoustics/ReplayTest.java"))
    val map = Regex("""case "(\w+)" -> "([^"]*)";""").findAll(java).associate { it.groupValues[1] to it.groupValues[2] }
    check(map.isNotEmpty()) { "no replay layout found" }
    return map
}

private fun arguments(layout: String, flat: DoubleArray): Map<String, DoubleArray> {
    val result = HashMap<String, DoubleArray>()
    var offset = 0
    var count: Int? = null
    for (p in layout.split(" ")) {
        if (p == "^") count = flat[offset++].toInt()
        else if (p == "sos/6") {
            val rows = flat[offset++].toInt()
            result["sos"] = flat.copyOfRange(offset, offset + rows * 6); offset += rows * 6
            result["state"] = flat.copyOfRange(offset, offset + rows * 2); offset += rows * 2
            result["input"] = flat.copyOfRange(offset, flat.size)
            break
        } else if (p.endsWith("[]") || p.endsWith(":3")) {
            val size = if (p.endsWith(":3")) 3 else count ?: (flat.size - offset)
            val lo = minOf(offset, flat.size)
            result[camel(p.dropLast(2))] = flat.copyOfRange(lo, minOf(offset + size, flat.size))
            offset += size
        } else result[camel(p)] = doubleArrayOf(flat[offset++])
    }
    return result
}

private fun numbers(r: Any?): DoubleArray = when (r) {
    is com.ricemath.acoustics.kotlin.Band -> doubleArrayOf(r.lower, r.centre, r.upper)
    is com.ricemath.acoustics.kotlin.BandF32 -> doubleArrayOf(r.lower.toDouble(), r.centre.toDouble(), r.upper.toDouble())
    is Number -> doubleArrayOf(r.toDouble())
    is DoubleArray -> r
    is FloatArray -> DoubleArray(r.size) { r[it].toDouble() }
    is IntArray -> DoubleArray(r.size) { r[it].toDouble() }
    else -> throw AssertionError("result type $r")
}

// Names that docs/withdrawn.txt closes: their rows are not replayed.
private fun withdrawn(): Set<String> =
    Files.readAllLines(Path.of("docs/withdrawn.txt")).filter { it.isNotBlank() }.map { it.substringBefore('\t') }.toSet()

private fun replayRow(row: List<String>, names: List<String>, layouts: Map<String, String>, covered: MutableSet<String>) {
    val single = row[1] == "f32"
    val name = names[row[2].toInt()]
    covered.add(name + row[1])
    if (name in withdrawn()) return
    val values = HashMap(arguments(layouts[name] ?: throw AssertionError("unknown $name"), decode(row[4])))
    val capacity = if (row.size > 8 && row[8].isNotEmpty()) row[8].split(",").map { it.toInt() } else emptyList()
    var outputSize = when (name) {
        "schroeder_decay" -> values["impulse"]!!.size
        "exponential_mean_squares" -> values["pressures"]!!.size
        "weighted_band_levels" -> values["bandLevels"]!!.size
        "sos_filter" -> values["input"]!!.size
        "band_filter" -> 4
        "weighting_filter" -> 3
        else -> 0
    }
    if (capacity.isNotEmpty()) outputSize = capacity[0]
    values["out"] = DoubleArray(outputSize)
    if (name == "band_filter" || name == "weighting_filter") values["sos"] = DoubleArray(outputSize * 6)
    if (name == "sos_filter" && capacity.size > 1) values["state"] = values["state"]!!.copyOf(capacity[1] * 2)
    if (name.startsWith("decay_time")) values["scratch"] = DoubleArray(values["impulse"]!!.size)
    val target = method(name, single)
    val args = target.parameters.map { convert(values[it.name] ?: throw AssertionError("${it.name} of $name"), it.type) }
    val actualArrays = target.parameters.indices.filter { target.parameters[it].type.isArray }.associate { target.parameters[it].name to args[it] }
    val status = row[6].toInt()
    val result: Any?
    try {
        result = target.invoke(null, *args.toTypedArray())
    } catch (e: InvocationTargetException) {
        val f = e.cause as? AcousticsException ?: throw e
        check(status == f.code && row[7] == (if (f.field.isEmpty()) "-" else f.field)) { "$name ${row[3]}: error detail mismatch: $f" }
        return
    }
    check(status == 0) { "expected an error: $name ${row[3]}" }
    var actual = numbers(result)
    if (name == "band_filter" || name == "weighting_filter") actual = numbers(actualArrays["sos"]).copyOf((result as Int) * 6)
    if (name == "sos_filter") actual += numbers(actualArrays["state"])
    val expected = decode(row[5])
    check(actual.size == expected.size) { "result size: $name ${row[3]}" }
    for (i in actual.indices) check(actual[i].toRawBits() == expected[i].toRawBits() || (actual[i].isNaN() && expected[i].isNaN())) {
        "$name ${row[1]} ${row[3]} slot $i: ${actual[i]} != ${expected[i]}"
    }
}

private fun method(name: String, single: Boolean): Method {
    val c = camel(name)
    val found = Class.forName(FACADE).declaredMethods.filter { it.name == c || it.name == c + "F32" }
        .filter { m -> m.parameterTypes.none { it.name.endsWith("Measured") } }
        .filter { m -> single == (m.name.endsWith("F32") || m.parameterTypes.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java }) }
    check(found.size == 1) { "missing or ambiguous Kotlin function: $name $single" }
    return found[0]
}

private fun replay(args: List<String>) {
    check(args.size >= 2) { "replay needs the path of fixture_results.tsv and of uncertain_reference.tsv" }
    var catalog = Files.readString(Path.of("wasm/src/lib.rs"))
    catalog = catalog.substring(catalog.indexOf("pub const FUNCTION_NAMES:"))
    catalog = catalog.substring(0, catalog.indexOf("];") + 2)
    val names = Regex("""c"(\w+)"""").findAll(catalog).map { it.groupValues[1] }.toList()
    check(names.isNotEmpty()) { "empty native function catalog" }
    val layouts = layouts()
    val covered = HashSet<String>()
    var count = 0
    var end = false
    for (line in Files.readAllLines(Path.of(args[0]))) {
        if (line.startsWith("R\t") && !end) { replayRow(line.split("\t"), names, layouts, covered); count++ }
        else if (line == "END $count" && !end && count > 0) end = true
        else throw AssertionError("malformed native result row: $line")
    }
    check(end) { "missing native END count" }
    val closed = withdrawn()
    for (n in names) for (p in listOf("f32", "f64")) if (n !in closed) check(covered.contains(n + p)) { "no replay: $n$p" }
    check(count > 0) { "no result compared" }
    var rows = 0
    for (line in Files.readAllLines(Path.of(args[1]))) {
        if (line.isEmpty() || line.startsWith("#")) continue
        val cols = line.split("\t")
        if (cols[0] in withdrawn()) continue
        val x = cols[1].split(",").map { it.toDouble() }.toDoubleArray()
        val want = cols[2].split(",").map { it.toDouble() }.toDoubleArray()
        val sd = DoubleArray(x.size) { 1e-6 * max(abs(x[it]), 1.0) }
        val r = propagate(camel(cols[0]), x, sd)
        check(r.gradient().size == want.size) { "${cols[0]} gradient length" }
        var sum = 0.0
        for (i in want.indices) {
            check(abs(r.gradient()[i] - want[i]) <= 1e-9 * max(abs(want[i]), 1e-300)) { "${cols[0]} gradient $i" }
            sum += want[i] * want[i] * sd[i] * sd[i]
        }
        check(abs(r.stdDev() - sqrt(sum)) <= 1e-9 * max(sqrt(sum), 1e-300)) { "${cols[0]} stdDev" }
        rows++
    }
    check(rows >= 70) { "reference rows $rows" }
    println("Kotlin replay: $count rows, both precisions, identical bits; $rows reference rows compared")
}

private fun errors() {
    for (i in 1..2) {
        try {
            wavelength(speed = 343.0, frequency = -1.0)
            throw AssertionError("a negative frequency was accepted")
        } catch (e: AcousticsException) {
            check(e.kind == ErrorKind.INVALID_INPUT) { "kind ${e.kind}" }
            check(e.field == "frequency") { "field ${e.field}" }
            check(e.reason.isNotEmpty() && (e.code and 255) == 1) { "reason or code: $e" }
        }
    }
    try {
        measured(1.0, -1.0)
        throw AssertionError("a negative standard deviation was accepted")
    } catch (e: AcousticsException) {
        check(e.kind == ErrorKind.BAD_STD_DEV && e.field == "std_dev") { "bad std dev: $e" }
    }
    try {
        decayTime(DoubleArray(1000) { Math.exp(-it / 100.0) }, 1000.0, 1, DoubleArray(1000))
        throw AssertionError("the withdrawn decayTime returned a value")
    } catch (e: AcousticsException) {
        check(e.kind == ErrorKind.NO_VALUE) { "decayTime kind ${e.kind}" }
    }
    check(speedOfSoundAir(temperature = 293.15) > 340.0) { "the library still works after an error" }
    println("Kotlin errors: kind and fields read, process continues")
}

private fun page() {
    val file = Files.readString(Path.of("kotlin/src/test/kotlin/Example.kt")).removePrefix("package example\n\n")
    val page = Files.readString(Path.of("kotlin/README.md"))
    fun block(tag: String): String {
        val m = Regex("```$tag\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(page.substringAfter("## Example"))
        return (m ?: throw AssertionError("no $tag block under ## Example in kotlin/README.md")).groupValues[1]
    }
    check(block("kotlin") == file) { "the program on the page differs from kotlin/src/test/kotlin/Example.kt" }
    val buffer = ByteArrayOutputStream()
    val old = System.out
    System.setOut(PrintStream(buffer, true))
    try { example.main() } finally { System.setOut(old) }
    val out = buffer.toString().replace("\r\n", "\n")
    check(out.isNotEmpty() && out == block("text")) { "the output differs from the page:\n$out" }
    println("Kotlin page: program and output equal to kotlin/README.md")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name needed: coverage, replay, errors or page")
    }
}
