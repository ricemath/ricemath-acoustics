import XCTest

@testable import RiceMathAcoustics

final class ErrorTests: XCTestCase {
    private func caught(_ call: () throws -> Void) -> AcousticsError? {
        do { try call() } catch let error as AcousticsError { return error } catch { return nil }
        return nil
    }

    func testEmptyList() throws {
        let error = try XCTUnwrap(caught { _ = try Acoustics.dbSum(levels: [Double]()) })
        XCTAssertEqual(error.kind, .invalidInput)
        XCTAssertEqual(error.field, "levels")
        XCTAssertEqual(error.position, 0)
        XCTAssertEqual(error.code, 1 + 256)
        XCTAssertFalse(error.reason.isEmpty)
    }

    func testNegativeStandardDeviation() throws {
        let error = try XCTUnwrap(caught {
            _ = try Acoustics.airDensityU(
                temperature: Measured(value: 293.15, stdDev: -1.0),
                pressure: Measured(value: 101_325.0, stdDev: 1.0))
        })
        XCTAssertEqual(error.kind, .badStdDev)
        XCTAssertEqual(error.position, 0)
    }

    func testWrongLengthOfAList() throws {
        let error = try XCTUnwrap(caught {
            _ = try Acoustics.airDensityPropagate(values: [293.15], stdDevs: [0.5])
        })
        XCTAssertEqual(error.kind, .invalidInput)
        XCTAssertEqual(error.field, "values")
    }

    func testListsThatDiffer() throws {
        let error = try XCTUnwrap(caught {
            _ = try Acoustics.absorptionArea(areas: [1.0, 2.0], coefficients: [0.5])
        })
        XCTAssertEqual(error.kind, .invalidInput)
        XCTAssertEqual(error.field, "coefficients")
        XCTAssertEqual(error.position, 2)
        XCTAssertEqual(error.code, 1 + 256 * 3)
    }

    func testNoteAndNames() throws {
        let result = try Acoustics.airDensityU(
            temperature: Measured(value: 293.15, stdDev: 0.5),
            pressure: Measured(value: 101_325.0, stdDev: 100.0))
        XCTAssertEqual(result.note, 0)
        XCTAssertEqual(result.noteText, "")
        XCTAssertEqual(result.noteKind, .none)
        XCTAssertFalse(Acoustics.noteText(note: 1).isEmpty)
        XCTAssertEqual(Acoustics.errorKindName(code: 257), "invalid_input")
        XCTAssertFalse(Acoustics.version().isEmpty)
    }

    func testTheProcessGoesOn() throws {
        _ = caught { _ = try Acoustics.dbSum(levels: [Double]()) }
        let total = try Acoustics.dbSum(levels: [60.0, 60.0])
        XCTAssertEqual(total, 63.0103, accuracy: 1e-4)
    }
}
