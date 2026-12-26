import Dispatch
import XCTest

@testable import RiceMathAcoustics

final class ThreadTests: XCTestCase {
    /// Four threads call the library at the same time; each gets the same results as one thread.
    func testFourThreads() throws {
        let expected = try Acoustics.dbSum(levels: [60.0, 60.0, 57.0])
        let speed = try Acoustics.speedOfSoundAir(temperature: 293.15)
        let failures = Counter()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<2000 {
                do {
                    let a = try Acoustics.dbSum(levels: [60.0, 60.0, 57.0])
                    let b = try Acoustics.speedOfSoundAir(temperature: 293.15)
                    if a != expected || b != speed { failures.add() }
                    _ = try? Acoustics.dbSum(levels: [Double]())
                } catch {
                    failures.add()
                }
            }
        }
        XCTAssertEqual(failures.value, 0)
    }
}

final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
