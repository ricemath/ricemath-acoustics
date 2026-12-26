import CRiceMathAcoustics

/// Helpers for the generated functions. They copy lists to C memory and read them back.
enum Native {
    static func copy<T>(_ values: [T]) -> UnsafeMutablePointer<T> {
        let pointer = UnsafeMutablePointer<T>.allocate(capacity: max(1, values.count))
        values.withUnsafeBufferPointer { buffer in
            if let base = buffer.baseAddress {
                pointer.initialize(from: base, count: values.count)
            }
        }
        return pointer
    }

    static func buffer<T>(_ count: Int, _ zero: T) -> UnsafeMutablePointer<T> {
        let pointer = UnsafeMutablePointer<T>.allocate(capacity: max(1, count))
        pointer.initialize(repeating: zero, count: max(1, count))
        return pointer
    }

    static func read<T>(_ pointer: UnsafeMutablePointer<T>, _ count: Int) -> [T] {
        Array(UnsafeBufferPointer(start: pointer, count: max(0, count)))
    }

    static func text<T>(_ field: T) -> String {
        withUnsafeBytes(of: field) { bytes in
            String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    static func check(_ status: Int32, _ detail: rm_acoustics_error_detail) throws {
        if status != 0 {
            throw AcousticsError(status: status, detail: detail)
        }
    }

    static func size(_ count: Int, _ field: String) throws -> Int {
        if count < 0 {
            throw AcousticsError(kind: .invalidInput, field: field, position: nil, reason: "the length is negative")
        }
        return count
    }

    static func expect(_ count: Int, _ expected: Int, _ field: String) throws {
        if count != expected {
            throw AcousticsError(
                kind: .invalidInput, field: field, position: nil,
                reason: "expected \(expected) numbers, found \(count)")
        }
    }

    static func flat<T>(_ rows: [[T]], _ n: Int) throws -> [T] {
        try expect(rows.count, n, "correlation")
        var out: [T] = []
        for row in rows {
            try expect(row.count, n, "correlation")
            out += row
        }
        return out
    }

    static func string(_ pointer: UnsafePointer<CChar>?) -> String {
        pointer.map { String(cString: $0) } ?? ""
    }
}
