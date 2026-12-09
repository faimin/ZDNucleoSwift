import Foundation

// Rust owns both objects and serializes their state with a mutex. BoltFFI uses
// atomic handle loads; the handle is released only when the Swift object dies.
extension NucleoMatcher: @unchecked Sendable {}
extension NucleoSearch: @unchecked Sendable {}

extension MatchOptions {
    /// Smart case/normalization and ordinary text scoring by default.
    public init(
        matchPaths: Bool = false,
        caseMatching: CaseMatching = .smart,
        normalization: Normalization = .smart
    ) {
        self.init(caseMatching: caseMatching, normalization: normalization, matchPaths: matchPaths)
    }
}

extension NucleoMatcher {
    public convenience init() {
        self.init(options: MatchOptions())
    }

    /// Scores a literal fuzzy query. Use mode: .query to interpret nucleo syntax.
    public func score(text: String, query: String) -> UInt32? {
        score(text: text, query: query, mode: .fuzzy)
    }

    /// Matches a literal fuzzy query and returns owned highlighting information.
    public func find(text: String, query: String) -> MatchResult? {
        find(text: text, query: query, mode: .fuzzy)
    }

    /// Ranks literal fuzzy matches; equal scores keep the original input order.
    public func matchList(items: [String], query: String, limit: UInt32? = nil) -> [RankedMatch] {
        matchList(items: items, query: query, mode: .fuzzy, limit: limit)
    }

    public func matchList(items: [String], query: String, mode: MatchMode) -> [RankedMatch] {
        matchList(items: items, query: query, mode: mode, limit: nil)
    }
}

extension NucleoSearch {
    public convenience init() {
        self.init(options: MatchOptions())
    }

    /// Poll without waiting for the worker. Specify timeoutMs to allow a wait.
    /// The budget does not include mutex acquisition or highlight calculation.
    public func tick(timeoutMs: UInt32 = 0) -> SearchSnapshot {
        tick(timeoutMs: timeoutMs, limit: nil)
    }

    /// Copies the last published results without advancing the worker.
    public func snapshot() -> SearchSnapshot {
        snapshot(limit: nil)
    }
}

extension Utf16Range {
    /// A Foundation range in the original matched string's UTF-16 view.
    /// Returns nil if it cannot fit this platform's Int representation.
    public var nsRange: NSRange? {
        guard let location = Int(exactly: location),
              let length = Int(exactly: length),
              !location.addingReportingOverflow(length).overflow else { return nil }
        return NSRange(location: location, length: length)
    }

    /// Validates bounds and scalar boundaries against the original string.
    public func range(in text: String) -> Range<String.Index>? {
        guard let nsRange else { return nil }
        let utf16 = text.utf16
        guard let lower = utf16.index(utf16.startIndex, offsetBy: nsRange.location, limitedBy: utf16.endIndex),
              let upper = utf16.index(lower, offsetBy: nsRange.length, limitedBy: utf16.endIndex),
              let scalarLower = lower.samePosition(in: text.unicodeScalars),
              let scalarUpper = upper.samePosition(in: text.unicodeScalars) else { return nil }
        return scalarLower..<scalarUpper
    }
}

extension MatchResult {
    /// Foundation ranges for highlighting this result's text.
    public var nsRanges: [NSRange] {
        utf16Ranges.compactMap(\.nsRange)
    }

    /// Validated Swift ranges for highlighting this result's text.
    public var ranges: [Range<String.Index>] {
        utf16Ranges.compactMap { $0.range(in: text) }
    }
}
