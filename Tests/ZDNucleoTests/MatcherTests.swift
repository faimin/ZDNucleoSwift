import Foundation
import XCTest
@testable import ZDNucleo

final class MatcherTests: XCTestCase {
    func testDefaultsAndOptionalScoreCrossTheFFIBoundary() throws {
        let matcher = NucleoMatcher()
        XCTAssertGreaterThan(try XCTUnwrap(matcher.score(text: "Swift", query: "sft")), 0)
        XCTAssertNil(matcher.find(text: "Swift", query: "xyz"))
        XCTAssertEqual(matcher.score(text: "Swift", query: ""), 0)
        XCTAssertEqual(matcher.find(text: "Swift", query: "sft")?.indices, [0, 3, 4])
        XCTAssertEqual(MatchOptions().caseMatching, .smart)
    }

    func testLiteralModesAndParsedQueries() throws {
        let matcher = NucleoMatcher()
        XCTAssertNil(matcher.find(text: "foo", query: "^foo"))
        XCTAssertNotNil(matcher.find(text: "^foo", query: "^foo"))
        for mode in [MatchMode.substring, .prefix, .postfix, .exact] {
            XCTAssertNotNil(matcher.find(text: "foo", query: "foo", mode: mode))
        }
        XCTAssertNil(matcher.find(text: "f_o_o", query: "foo", mode: .substring))
        XCTAssertNotNil(matcher.find(text: "src/main.rs", query: "^src .rs$ !test", mode: .query))
        XCTAssertNil(matcher.find(text: "src/test.rs", query: "^src .rs$ !test", mode: .query))
        let negative = try XCTUnwrap(matcher.find(text: "hello", query: "!bye", mode: .query))
        XCTAssertEqual(negative.score, 0)
        XCTAssertTrue(negative.utf16Ranges.isEmpty)
    }

    func testCasingAndNormalizationOptions() {
        let matcher = NucleoMatcher()
        XCTAssertNotNil(matcher.find(text: "HELLO", query: "hello"))
        XCTAssertNil(matcher.find(text: "hello", query: "Hello"))
        XCTAssertNil(NucleoMatcher(options: MatchOptions(caseMatching: .respect))
            .find(text: "HELLO", query: "hello"))
        XCTAssertNotNil(NucleoMatcher(options: MatchOptions(caseMatching: .ignore))
            .find(text: "hello", query: "HELLO"))
        XCTAssertNotNil(matcher.find(text: "café", query: "cafe"))
        XCTAssertNil(NucleoMatcher(options: MatchOptions(normalization: .never))
            .find(text: "café", query: "cafe"))
    }

    func testBatchRankingStableDuplicatesAndLimits() {
        let matcher = NucleoMatcher()
        let items = ["x_a_b", "ab", "none", "ab"]
        let matches = matcher.matchList(items: items, query: "ab")
        XCTAssertEqual(matches.map(\.candidateIndex), [1, 3, 0])
        XCTAssertEqual(matches.map(\.matched.text), ["ab", "ab", "x_a_b"])
        XCTAssertEqual(matcher.matchList(items: items, query: "ab", limit: 1).count, 1)
        XCTAssertTrue(matcher.matchList(items: items, query: "ab", limit: 0).isEmpty)
        XCTAssertEqual(matcher.matchList(items: items, query: "").map(\.candidateIndex), [0, 1, 2, 3])
        XCTAssertTrue(matcher.matchList(items: [], query: "ab").isEmpty)
    }

    func testUnicodeHighlightsUseOriginalUTF16Offsets() throws {
        let matcher = NucleoMatcher()
        let fixtures: [(String, String, [NSRange], [String])] = [
            ("你好世界", "好界", [NSRange(location: 1, length: 1), NSRange(location: 3, length: 1)], ["好", "界"]),
            ("e\u{301}x", "e", [NSRange(location: 0, length: 2)], ["e\u{301}"]),
            ("👩‍💻x", "👩", [NSRange(location: 0, length: 5)], ["👩‍💻"]),
            ("😀界", "界", [NSRange(location: 2, length: 1)], ["界"]),
            ("a\r\nb", "b", [NSRange(location: 3, length: 1)], ["b"]),
        ]
        for (text, query, expectedRanges, expectedText) in fixtures {
            let result = try XCTUnwrap(matcher.find(text: text, query: query))
            XCTAssertEqual(result.nsRanges, expectedRanges, text)
            XCTAssertEqual(result.ranges.map { String(result.text[$0]) }, expectedText, text)
        }
        let overlap = try XCTUnwrap(matcher.find(text: "foobar", query: "foo oo", mode: .query))
        XCTAssertEqual(overlap.indices, [0, 1, 2])
        XCTAssertEqual(overlap.nsRanges.count, 3)
        XCTAssertNil(Utf16Range(location: 99, length: 1).range(in: "abc"))
        XCTAssertNil(Utf16Range(location: 1, length: 1).range(in: "😀"))
    }

    func testResultsRemainOwnedAndMatcherCanBeShared() throws {
        let matcher = NucleoMatcher()
        let old = try XCTUnwrap(matcher.find(text: "hello", query: "hl"))
        DispatchQueue.concurrentPerform(iterations: 40) { _ in
            let result = matcher.find(text: "Swift", query: "sft")
            XCTAssertEqual(result?.indices, [0, 3, 4])
        }
        XCTAssertEqual(old.text, "hello")
        XCTAssertEqual(old.indices, [0, 2])
    }
}
