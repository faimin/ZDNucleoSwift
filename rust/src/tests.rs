use crate::*;

fn matcher() -> NucleoMatcher {
    NucleoMatcher::new(MatchOptions::default())
}

#[test]
fn matching_distinguishes_missing_from_zero_score_and_owns_results() {
    let m = matcher();
    assert!(m.score("hello", "hl", MatchMode::Fuzzy).unwrap() > 0);
    assert_eq!(m.score("hello", "xyz", MatchMode::Fuzzy), None);
    assert_eq!(m.score("hello", "", MatchMode::Fuzzy), Some(0));
    let result = m.find("hello", "hl", MatchMode::Fuzzy).unwrap();
    m.find("world", "wd", MatchMode::Fuzzy);
    assert_eq!(result.text, "hello");
    assert_eq!(result.indices, vec![0, 2]);
    assert_eq!(Some(result.score), m.score("hello", "hl", MatchMode::Fuzzy));
}

#[test]
fn modes_are_literal_and_do_not_parse_query_operators_or_spaces() {
    let m = matcher();
    for (mode, text, query, yes) in [
        (MatchMode::Fuzzy, "a_b_c", "abc", true),
        (MatchMode::Substring, "a_b_c", "abc", false),
        (MatchMode::Substring, "a_abc_c", "abc", true),
        (MatchMode::Prefix, "abc_x", "abc", true),
        (MatchMode::Prefix, "x_abc", "abc", false),
        (MatchMode::Postfix, "x_abc", "abc", true),
        (MatchMode::Postfix, "abc_x", "abc", false),
        (MatchMode::Exact, "abc", "abc", true),
        (MatchMode::Exact, "x_abc", "abc", false),
        (MatchMode::Fuzzy, "^foo", "^foo", true),
        (MatchMode::Fuzzy, "foo", "^foo", false),
        (MatchMode::Substring, "foobar", "foo bar", false),
        (MatchMode::Exact, "foo bar", "foo bar", true),
    ] {
        assert_eq!(
            m.find(text, query, mode).is_some(),
            yes,
            "{mode:?}: {query}"
        );
    }
}

#[test]
fn parsed_queries_support_anchors_negation_whitespace_and_escaping() {
    let m = matcher();
    for (text, query, yes) in [
        ("src/main.rs", "^src .rs$ !test", true),
        ("src/test.rs", "^src .rs$ !test", false),
        ("other/src.rs", "^src", false),
        ("foo", "^foo$", true),
        ("foobar", "^foo$", false),
        ("a_b", "'ab", false),
        ("a_b", "ab", true),
        ("foo bar", "foo\\ bar", true),
        ("foobar", "foo\\ bar", false),
        ("^foo", "\\^foo", true),
    ] {
        assert_eq!(
            m.find(text, query, MatchMode::Query).is_some(),
            yes,
            "{query}"
        );
    }
    let negative = m.find("hello", "!bye", MatchMode::Query).unwrap();
    assert_eq!(negative.score, 0);
    assert!(negative.indices.is_empty());
    assert_eq!(m.score("hello", "   ", MatchMode::Query), Some(0));
}

#[test]
fn options_control_casing_normalization_and_path_scoring() {
    let m = matcher();
    assert!(m.find("HELLO", "hello", MatchMode::Exact).is_some());
    assert!(m.find("hello", "Hello", MatchMode::Exact).is_none());
    let sensitive = NucleoMatcher::new(MatchOptions {
        case_matching: CaseMatching::Respect,
        ..Default::default()
    });
    assert!(sensitive.find("HELLO", "hello", MatchMode::Exact).is_none());
    let insensitive = NucleoMatcher::new(MatchOptions {
        case_matching: CaseMatching::Ignore,
        ..Default::default()
    });
    assert!(
        insensitive
            .find("hello", "HELLO", MatchMode::Exact)
            .is_some()
    );
    assert!(m.find("café", "cafe", MatchMode::Exact).is_some());
    let no_normalize = NucleoMatcher::new(MatchOptions {
        normalization: Normalization::Never,
        ..Default::default()
    });
    assert!(
        no_normalize
            .find("café", "cafe", MatchMode::Exact)
            .is_none()
    );
    let paths = NucleoMatcher::new(MatchOptions {
        match_paths: true,
        ..Default::default()
    });
    assert_ne!(
        paths.score("a/b", "a", MatchMode::Fuzzy),
        m.score("a/b", "a", MatchMode::Fuzzy)
    );
}

#[test]
fn ranking_keeps_original_indices_stable_ties_duplicates_and_limits() {
    let m = matcher();
    let items = vec!["x_a_b".into(), "ab".into(), "none".into(), "ab".into()];
    let found = m.match_list(items.clone(), "ab", MatchMode::Fuzzy, None);
    assert_eq!(
        found.iter().map(|x| x.candidate_index).collect::<Vec<_>>(),
        vec![1, 3, 0]
    );
    assert!(found[0].matched.score > found[2].matched.score);
    assert_eq!(
        m.match_list(items.clone(), "ab", MatchMode::Fuzzy, Some(1))
            .len(),
        1
    );
    assert!(
        m.match_list(items.clone(), "ab", MatchMode::Fuzzy, Some(0))
            .is_empty()
    );
    assert_eq!(
        m.match_list(items.clone(), "", MatchMode::Query, None)
            .len(),
        4
    );
    assert!(
        m.match_list(vec![], "ab", MatchMode::Fuzzy, None)
            .is_empty()
    );
}

#[test]
fn highlighting_uses_utf16_for_chinese_combining_marks_and_emoji() {
    let m = matcher();
    for (text, query, indices, ranges) in [
        ("你好世界", "好界", vec![1, 3], vec![(1, 1), (3, 1)]),
        ("e\u{301}x", "e", vec![0], vec![(0, 2)]),
        ("👩‍💻x", "👩", vec![0], vec![(0, 5)]),
        ("😀界", "界", vec![1], vec![(2, 1)]),
        ("a\r\nb", "b", vec![3], vec![(3, 1)]),
    ] {
        let result = m.find(text, query, MatchMode::Fuzzy).unwrap();
        assert_eq!(result.indices, indices, "{text}");
        assert_eq!(
            result
                .utf16_ranges
                .iter()
                .map(|r| (r.location, r.length))
                .collect::<Vec<_>>(),
            ranges,
            "{text}"
        );
    }
    let overlapping = m.find("foobar", "foo oo", MatchMode::Query).unwrap();
    assert_eq!(overlapping.indices, vec![0, 1, 2]);
    assert_eq!(overlapping.utf16_ranges.len(), 3);
}

#[test]
fn a_shared_matcher_serializes_concurrent_calls() {
    let m = std::sync::Arc::new(matcher());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let m = m.clone();
            scope.spawn(move || {
                for _ in 0..50 {
                    assert_eq!(
                        m.find("Swift", "sft", MatchMode::Fuzzy).unwrap().indices,
                        vec![0, 3, 4]
                    );
                }
            });
        }
    });
}

fn settle(search: &NucleoSearch) -> SearchSnapshot {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let snapshot = search.tick(10, None);
        if !snapshot.running {
            return snapshot;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "search did not converge"
        );
        std::thread::yield_now();
    }
}

#[test]
fn background_search_updates_injects_limits_and_preserves_duplicate_ids() {
    let s = NucleoSearch::new(MatchOptions::default());
    assert_eq!(
        s.append(vec![
            "src/main.rs".into(),
            "test/main.rs".into(),
            "src/main.rs".into()
        ]),
        vec![0, 1, 2]
    );
    s.set_query("^src .rs$");
    let found = settle(&s);
    assert_eq!(found.query, "^src .rs$");
    assert_eq!(found.item_count, 3);
    assert_eq!(found.matched_count, 2);
    assert_eq!(
        found
            .items
            .iter()
            .map(|i| i.candidate_index)
            .collect::<Vec<_>>(),
        vec![0, 2]
    );
    assert_eq!(s.snapshot(Some(1)).items.len(), 1);
    let counts_only = s.snapshot(Some(0));
    assert!(counts_only.items.is_empty());
    assert_eq!(counts_only.matched_count, 2);
    assert_eq!(s.append(vec!["src/other.rs".into()]), vec![3]);
    assert_eq!(settle(&s).matched_count, 3);
    s.set_query("^test");
    assert_eq!(settle(&s).items[0].candidate_index, 1);
    s.set_query("!main");
    let negative = settle(&s);
    assert_eq!(negative.items.len(), 1);
    assert_eq!(negative.items[0].matched.score, 0);
    s.set_query("");
    assert_eq!(settle(&s).matched_count, 4);
}

#[test]
fn snapshot_highlights_remain_consistent_when_query_changes() {
    let s = NucleoSearch::new(MatchOptions::default());
    s.append(vec!["👩‍💻abc".into()]);
    s.set_query("a");
    let old = settle(&s);
    assert_eq!(
        old.items[0].matched.utf16_ranges,
        vec![Utf16Range {
            location: 5,
            length: 1
        }]
    );
    s.set_query("b");
    let pending = s.snapshot(None);
    assert!(pending.running);
    assert_eq!(pending.query, "a");
    assert_eq!(pending.items, old.items);
    let new = settle(&s);
    assert_eq!(new.query, "b");
    assert_eq!(
        new.items[0].matched.utf16_ranges,
        vec![Utf16Range {
            location: 6,
            length: 1
        }]
    );
    assert_eq!(old.query, "a");
    assert_eq!(old.items[0].matched.indices, vec![1]);
}

#[test]
fn reset_clears_snapshot_increments_generation_and_restarts_ids() {
    let s = NucleoSearch::new(MatchOptions::default());
    s.append(vec!["foo".into()]);
    s.set_query("foo");
    let old = settle(&s);
    s.reset();
    let cleared = s.snapshot(None);
    assert!(cleared.items.is_empty());
    assert_eq!(cleared.item_count, 0);
    assert_eq!(cleared.generation, old.generation + 1);
    assert_eq!(s.append(vec!["bar".into(), "foo".into()]), vec![0, 1]);
    let new = settle(&s);
    assert_eq!(new.query, "foo");
    assert_eq!(new.items[0].candidate_index, 1);
    assert_eq!(old.items[0].matched.text, "foo");
}
