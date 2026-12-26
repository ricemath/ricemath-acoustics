import CRiceMathAcoustics

/// How to read the note of a result.
public enum NoteKind: Int32, Sendable {
    /// Nothing to report.
    case none = 0
    /// The result is complete, but an input is near the edge of its valid range.
    case nearLimit = 1
    /// The value and the standard deviation are NaN.
    case unavailable = 2
    case other = -1
}

func noteKind(_ note: Int32) -> NoteKind {
    note == 0 ? .none : (NoteKind(rawValue: note & 255) ?? .other)
}

func noteInput(_ note: Int32) -> Int? {
    (note >> 8) > 0 ? Int(note >> 8) - 1 : nil
}

/// A number with a standard deviation (same unit as the value). A standard deviation of 0 means an exact number.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A single-precision `Measured`.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A result with a standard deviation and a note. Always read `note` as well as `value`.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    /// The raw note: 0, or kind + 256 * (input position + 1).
    public let note: Int32
    /// The partial derivatives of the value for each input (only for the `Propagate` forms).
    public let gradient: [Double]
    public var noteKind: NoteKind { RiceMathAcoustics.noteKind(note) }
    public var noteInput: Int? { RiceMathAcoustics.noteInput(note) }
    /// The text of the note, or an empty text when there is none.
    public var noteText: String { note == 0 ? "" : Native.string(rm_acoustics_note_text(note)) }
    init(value: Double, stdDev: Double, note: Int32, gradient: [Double] = []) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }
}

/// A single-precision `MeasuredResult`.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    public let gradient: [Float]
    public var noteKind: NoteKind { RiceMathAcoustics.noteKind(note) }
    public var noteInput: Int? { RiceMathAcoustics.noteInput(note) }
    public var noteText: String { note == 0 ? "" : Native.string(rm_acoustics_note_text(note)) }
    init(value: Float, stdDev: Float, note: Int32, gradient: [Float] = []) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }
}

/// A band: lower edge, centre and upper edge in Hz.
public struct Band: Sendable, Equatable {
    public let lower: Double
    public let centre: Double
    public let upper: Double
}

/// A single-precision `Band`.
public struct BandFloat: Sendable, Equatable {
    public let lower: Float
    public let centre: Float
    public let upper: Float
}
