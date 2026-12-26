import CRiceMathAcoustics

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case badStdDev = 16
    case badCorrelation = 17
    case allUnavailable = 18
    /// A kind that this version does not know.
    case other = -1
}

/// An input that the library rejects. It has the kind, the name of the input and the reason.
public struct AcousticsError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The full C code: kind + 256 * (position + 1).
    public let code: Int32
    /// The zero-based position of the C parameter, or nil when the error names none.
    public let position: Int?
    /// The name of the input, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    init(status: Int32, detail: rm_acoustics_error_detail) {
        code = status
        let raw = rm_acoustics_error_kind(status)
        kind = ErrorKind(rawValue: raw) ?? .other
        position = (status >> 8) > 0 ? Int(status >> 8) - 1 : nil
        field = Native.text(detail.field)
        reason = Native.text(detail.reason)
        let set = detail.set
        expected = set & UInt32(RM_ACOUSTICS_DETAIL_EXPECTED) != 0 ? detail.expected : nil
        found = set & UInt32(RM_ACOUSTICS_DETAIL_FOUND) != 0 ? detail.found : nil
        index = set & UInt32(RM_ACOUSTICS_DETAIL_INDEX) != 0 ? detail.index : nil
        expectedValue = set & UInt32(RM_ACOUSTICS_DETAIL_EXPECTED_VALUE) != 0 ? detail.expected_value : nil
        foundValue = set & UInt32(RM_ACOUSTICS_DETAIL_FOUND_VALUE) != 0 ? detail.found_value : nil
    }

    /// An error that the Swift layer finds before the call (a list of the wrong length).
    init(kind: ErrorKind, field: String, position: Int?, reason: String) {
        self.kind = kind
        self.field = field
        self.position = position
        self.reason = reason
        code = kind.rawValue + (position.map { 256 * Int32($0 + 1) } ?? 0)
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    public var description: String {
        "\(kind) (code \(code)) at \(field): \(reason)"
    }
}
