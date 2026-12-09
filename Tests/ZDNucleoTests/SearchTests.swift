import Foundation
import XCTest
@testable import ZDNucleo

final class SearchTests: XCTestCase {
    private func settle(_ search: NucleoSearch) throws -> SearchSnapshot {
        let deadline = Date().addingTimeInterval(5)
        repeat {
            let snapshot = search.tick()
            if !snapshot.running { return snapshot }
        } while Date() < deadline
        XCTFail("Background search did not converge before the deadline")
        throw NSError(domain: "SearchTests", code: 1)
    }

    func testSearchInjectionQueryChangesAndSnapshotOwnership() throws {
        let search = NucleoSearch()
        XCTAssertEqual(search.append(items: ["👩‍💻abc", "other", "👩‍💻abc"]), [0, 1, 2])
        search.setQuery(query: "a")
        let old = try settle(search)
        XCTAssertEqual(old.itemCount, 3)
        XCTAssertEqual(old.matchedCount, 2)
        XCTAssertEqual(old.items.map(\.candidateIndex), [0, 2])
        XCTAssertEqual(old.items[0].matched.nsRanges, [NSRange(location: 5, length: 1)])
        search.setQuery(query: "b")
        let pending = search.snapshot()
        XCTAssertTrue(pending.running)
        XCTAssertEqual(pending.query, "a")
        XCTAssertEqual(pending.items, old.items)
        let new = try settle(search)
        XCTAssertEqual(new.query, "b")
        XCTAssertEqual(new.items[0].matched.nsRanges, [NSRange(location: 6, length: 1)])
        XCTAssertEqual(old.items[0].matched.indices, [1])
        XCTAssertEqual(search.snapshot(limit: 1).items.count, 1)
        XCTAssertTrue(search.snapshot(limit: 0).items.isEmpty)
        XCTAssertEqual(search.snapshot(limit: 0).matchedCount, 2)
        XCTAssertEqual(search.append(items: ["b"]), [3])
        XCTAssertEqual(try settle(search).matchedCount, 3)
        search.reset()
        XCTAssertTrue(search.snapshot().items.isEmpty)
        XCTAssertEqual(search.snapshot().generation, old.generation + 1)
        XCTAssertEqual(search.append(items: ["b"]), [0])
        XCTAssertEqual(try settle(search).items[0].candidateIndex, 0)
    }

    func testEmptyAndNegativeQueriesProduceZeroScoreMatches() throws {
        let search = NucleoSearch()
        _ = search.append(items: ["foo", "bar"])
        XCTAssertEqual(try settle(search).matchedCount, 2)
        search.setQuery(query: "!foo")
        let snapshot = try settle(search)
        XCTAssertEqual(snapshot.items.map(\.matched.text), ["bar"])
        XCTAssertEqual(snapshot.items[0].matched.score, 0)
        XCTAssertTrue(snapshot.items[0].matched.indices.isEmpty)
    }
}
