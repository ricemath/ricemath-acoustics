package example

import com.ricemath.acoustics.kotlin.AcousticsException
import com.ricemath.acoustics.kotlin.measured
import com.ricemath.acoustics.kotlin.speedOfSoundAir
import com.ricemath.acoustics.kotlin.wavelength

fun main() {
    val speed = speedOfSoundAir(temperature = 293.15)
    println("speed of sound: ${"%.3f".format(speed)} m/s")
    val result = speedOfSoundAir(measured(293.15, 0.5))
    println("with an uncertainty: ${"%.3f".format(result.value())} +/- ${"%.3f".format(result.stdDev())} m/s")
    println("notes: ${result.warnings()}")
    println("wavelength at 1000 Hz: ${"%.4f".format(wavelength(speed = speed, frequency = 1000.0))} m")
    try {
        wavelength(speed = speed, frequency = -1.0)
    } catch (e: AcousticsException) {
        println("error kind ${e.kind} at ${e.field}")
    }
}
