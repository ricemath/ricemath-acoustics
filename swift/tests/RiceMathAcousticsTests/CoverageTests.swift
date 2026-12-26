import XCTest

@testable import RiceMathAcoustics

final class CoverageTests: XCTestCase {
    /// Each C function has a call in CallsList.swift or a reason in docs/language-coverage.md.
    func testEveryFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        let table = try readText("docs/language-coverage.md")
        var reasons: [String: String] = [:]
        for line in table.split(separator: "\n") {
            let cells = line.split(separator: "|", omittingEmptySubsequences: false)
                .map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
            if cells.count >= 3, cells[0] == "Swift" { reasons[cells[1]] = cells[2] }
        }
        var called = 0
        var excused = 0
        var rejected = 0
        for name in names {
            if Calls.names.contains(name) {
                do {
                    let found = try Calls.run(name)
                    XCTAssertTrue(found, "\(name) is in the list but has no call")
                    called += 1
                } catch is AcousticsError {
                    rejected += 1
                    called += 1
                }
            } else if reasons[name] != nil {
                excused += 1
            } else {
                XCTFail("\(name) has no Swift call and no reason in docs/language-coverage.md")
            }
        }
        XCTAssertGreaterThan(called, 0, "zero functions have a Swift call")
        for name in Calls.names {
            XCTAssertTrue(names.contains(name), "\(name) is not in the C headers")
        }
        print("Swift coverage: \(names.count) functions, \(called) with a call, \(excused) with a reason, \(rejected) rejected by the library")
    }
}
