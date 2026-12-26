import Foundation

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

struct TestFailure: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}

func readText(_ relative: String) throws -> String {
    let url = repositoryRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        throw TestFailure("cannot read \(relative)")
    }
    return text
}

/// The function names of both C headers, read from the files. Fails when none is found.
func headerFunctions() throws -> [String] {
    var names: [String] = []
    for file in ["ricemath_acoustics.h", "ricemath_acoustics_uncertain.h"] {
        var text = try readText("capi/include/\(file)")
        text = text.replacingOccurrences(of: "/\\*.*?\\*/", with: "", options: [.regularExpression])
        let pattern = try NSRegularExpression(
            pattern: "^[\\w ]+?[\\s*]+(rm_acoustics_\\w+)\\(", options: [.anchorsMatchLines])
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text), !names.contains(String(text[r])) {
                names.append(String(text[r]))
            }
        }
    }
    if names.isEmpty { throw TestFailure("no function found in the C headers") }
    return names
}
