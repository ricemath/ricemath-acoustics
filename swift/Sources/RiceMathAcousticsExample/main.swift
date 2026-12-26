import Foundation
import RiceMathAcoustics

// Two sources of 60 dB together.
let total = try Acoustics.dbSum(levels: [60.0, 60.0])
print(String(format: "Sum of 60 dB and 60 dB: %.3f dB", total))

// Air density, with a standard deviation for the inputs.
let density = try Acoustics.airDensityU(
    temperature: Measured(value: 293.15, stdDev: 0.5),
    pressure: Measured(value: 101_325.0, stdDev: 100.0))
print(String(
    format: "Air density: %.4f kg/m^3, standard deviation %.4f, note %d",
    density.value, density.stdDev, density.note))

// An input that the library rejects.
do {
    _ = try Acoustics.dbSum(levels: [Double]())
} catch let error as AcousticsError {
    print("Error: \(error.kind), field \(error.field), input \(error.position ?? -1)")
}
