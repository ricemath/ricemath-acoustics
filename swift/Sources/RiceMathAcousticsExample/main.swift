import RiceMathAcoustics

// The speed of sound in dry air at 293.15 K.
let speed = try Acoustics.speedOfSoundAir(temperature: 293.15)
print("Speed of sound: \(speed) m/s")

// The level of two sounds of 60 dB together.
let total = try Acoustics.dbSum(levels: [60.0, 60.0])
print("Two sounds of 60 dB: \(total) dB")

// A number with a standard deviation. Read the note as well as the value.
let density = try Acoustics.airDensityU(
    temperature: Measured(value: 293.15, stdDev: 0.5),
    pressure: Measured(value: 101_325.0, stdDev: 100.0))
print("Air density: \(density.value) +/- \(density.stdDev) kg/m^3, note kind: \(density.noteKind)")

// An input that the library rejects gives an error. The program goes on.
do {
    _ = try Acoustics.dbSum(levels: [Double]())
} catch let error as AcousticsError {
    print("Error: kind \(error.kind), input \(error.field), code \(error.code)")
}
