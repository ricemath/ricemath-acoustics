import Foundation
import XCTest

@testable import RiceMathAcoustics

/// The numbers of one row, by the name of the C parameter.
struct ReplayArgs {
    var values: [String: [Double]] = [:]
    var outLen = 0

    private func list(_ key: String) throws -> [Double] {
        guard let value = values[key] else { throw TestFailure("no value for \(key)") }
        return value
    }
    func d(_ key: String) throws -> Double {
        guard let first = try list(key).first else { throw TestFailure("empty value for \(key)") }
        return first
    }
    func f(_ key: String) throws -> Float { Float(try d(key)) }
    func i32(_ key: String) throws -> Int32 { Int32(try d(key)) }
    func u32(_ key: String) throws -> UInt32 { UInt32(try d(key)) }
    func int(_ key: String) throws -> Int { Int(try d(key)) }
    func dl(_ key: String) throws -> [Double] { try list(key) }
    func fl(_ key: String) throws -> [Float] { try list(key).map { Float($0) } }
    func u32l(_ key: String) throws -> [UInt32] { try list(key).map { UInt32($0) } }
}

enum Replay {
    static func nums(_ x: Double) -> [Double] { [x] }
    static func nums(_ x: Float) -> [Double] { [Double(x)] }
    static func nums(_ x: Int32) -> [Double] { [Double(x)] }
    static func nums(_ x: Int) -> [Double] { [Double(x)] }
    static func nums(_ x: [Double]) -> [Double] { x }
    static func nums(_ x: [Float]) -> [Double] { x.map { Double($0) } }
    static func nums(_ x: Band) -> [Double] { [x.lower, x.centre, x.upper] }
    static func nums(_ x: BandFloat) -> [Double] { [Double(x.lower), Double(x.centre), Double(x.upper)] }

    static func decode(_ text: String) throws -> [Double] {
        if text == "-" { return [] }
        return try text.split(separator: ",").map { hex in
            guard let bits = UInt64(hex, radix: 16) else { throw TestFailure("bad number \(hex)") }
            return Double(bitPattern: bits)
        }
    }

    static func same(_ a: Double, _ b: Double) -> Bool {
        (a.isNaN && b.isNaN) || a.bitPattern == b.bitPattern
    }

    /// Like a slice of a list that may be shorter than asked.
    static func slice(_ flat: [Double], _ offset: Int, _ size: Int) -> [Double] {
        guard offset < flat.count else { return [] }
        return Array(flat[offset..<min(flat.count, offset + max(0, size))])
    }

    /// Split the numbers of a row by the layout of the function.
    static func arguments(_ name: String, _ flat: [Double]) throws -> ReplayArgs {
        guard let layout = replayLayout[name] else { throw TestFailure("no layout for \(name)") }
        var result = ReplayArgs()
        var offset = 0
        var count: Int?
        for parameter in layout.split(separator: " ").map(String.init) {
            if parameter == "^" {
                count = Int(offset < flat.count ? flat[offset] : 0)
                offset += 1
            } else if parameter == "sos/6" {
                let rows = Int(offset < flat.count ? flat[offset] : 0)
                offset += 1
                result.values["sos"] = slice(flat, offset, rows * 6)
                offset += rows * 6
                result.values["state"] = slice(flat, offset, rows * 2)
                offset += rows * 2
                result.values["input"] = slice(flat, offset, flat.count)
                break
            } else if parameter.hasSuffix("[]") || parameter.hasSuffix(":3") {
                let size = parameter.hasSuffix(":3") ? 3 : (count ?? flat.count - offset)
                result.values[String(parameter.dropLast(2))] =
                    slice(flat, offset, size)
                offset += size
            } else {
                result.values[parameter] = [offset < flat.count ? flat[offset] : .nan]
                offset += 1
            }
        }
        return result
    }
}

final class ReplayTests: XCTestCase {
    /// Replay the rows of target/java/fixture_results.tsv (the rows that the Java replay uses).
    /// Results must have the same bits as the expected values (the tolerance of the Java replay).
    func testReplay() throws {
        let path = repositoryRoot.appendingPathComponent("target/java/fixture_results.tsv")
        guard let text = try? String(contentsOf: path, encoding: .utf8) else {
            throw TestFailure("cannot read target/java/fixture_results.tsv: run the Java replay step first")
        }
        let lines = text.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
        let catalog = try readText("wasm/src/lib.rs")
        guard let start = catalog.range(of: "pub const FUNCTION_NAMES:") else {
            throw TestFailure("no function catalog in wasm/src/lib.rs")
        }
        let tail = String(catalog[start.lowerBound...])
        let block = String(tail.prefix(upTo: tail.range(of: "];")!.upperBound))
        let names = try NSRegularExpression(pattern: "c\"(\\w+)\"").matches(
            in: block, range: NSRange(block.startIndex..., in: block)
        ).map { String(block[Range($0.range(at: 1), in: block)!]) }
        XCTAssertFalse(names.isEmpty, "empty function catalog")

        var covered = Set<String>()
        var count = 0
        var ended = false
        for line in lines {
            if line.hasPrefix("R\t") && !ended {
                let row = line.components(separatedBy: "\t")
                let single = row[1] == "f32"
                let name = names[Int(row[2])!]
                covered.insert(name + row[1])
                var args = try Replay.arguments(name, Replay.decode(row[4]))
                let capacity = row.count > 8 && !row[8].isEmpty ? row[8].split(separator: ",").map { Int($0)! } : []
                var size: Int
                switch name {
                case "schroeder_decay": size = args.values["impulse"]!.count
                case "exponential_mean_squares": size = args.values["pressures"]!.count
                case "weighted_band_levels": size = args.values["band_levels"]!.count
                case "sos_filter": size = args.values["input"]!.count
                case "band_filter": size = 4
                case "weighting_filter": size = 3
                default: size = 0
                }
                if let first = capacity.first { size = first }
                args.outLen = size
                if name == "band_filter" || name == "weighting_filter" {
                    args.values["sos"] = [Double](repeating: 0, count: size * 6)
                }
                if name == "sos_filter", capacity.count > 1 {
                    var state = Array((args.values["state"] ?? []).prefix(capacity[1] * 2))
                    state += [Double](repeating: 0, count: capacity[1] * 2 - state.count)
                    args.values["state"] = state
                }
                let expectedStatus = Int32(row[6])!
                let actual: [Double]?
                do {
                    actual = try ReplayDispatch.run(name + (single ? "_f32" : ""), args)
                    XCTAssertNotNil(actual, "no replay call for \(name)")
                } catch let failure as AcousticsError {
                    let field = failure.field.isEmpty ? "-" : failure.field
                    XCTAssertEqual(failure.code, expectedStatus, "\(name) \(row[3]): code")
                    XCTAssertEqual(field, row[7], "\(name) \(row[3]): field")
                    count += 1
                    continue
                }
                XCTAssertEqual(expectedStatus, 0, "Expected error: \(name) \(row[3])")
                let expected = try Replay.decode(row[5])
                let got = actual ?? []
                XCTAssertEqual(got.count, expected.count, "Result size: \(name) \(row[3])")
                for (i, pair) in zip(got, expected).enumerated() where !Replay.same(pair.0, pair.1) {
                    XCTFail("\(name) \(row[1]) \(row[3]) slot \(i): \(pair.0) != \(pair.1)")
                }
                count += 1
            } else if line == "END \(count)" && !ended && count > 0 {
                ended = true
            } else {
                XCTFail("Malformed result row: \(line)")
            }
        }
        XCTAssertTrue(ended, "Missing END count")
        XCTAssertGreaterThan(count, 0, "zero results compared")
        for name in names where name != "decay_time" {
            for precision in ["f32", "f64"] {
                XCTAssertTrue(covered.contains(name + precision), "No replay: \(name) \(precision)")
            }
        }
        print("Swift replay: \(count) results compared, both precisions, identical bits")
    }
}
