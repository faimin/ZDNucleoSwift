use std::cmp::Reverse;
use std::sync::Mutex;

use boltffi::export;
use nucleo_matcher::pattern::{Atom, AtomKind, Pattern};
use nucleo_matcher::{Matcher, Utf32Str};
use unicode_segmentation::UnicodeSegmentation;

use crate::{MatchMode, MatchOptions, MatchResult, RankedMatch, Utf16Range};

enum CompiledPattern {
    Literal(Atom),
    Query(Pattern),
}

impl CompiledPattern {
    fn new(query: &str, mode: MatchMode, options: MatchOptions) -> Self {
        let kind = match mode {
            MatchMode::Fuzzy => AtomKind::Fuzzy,
            MatchMode::Substring => AtomKind::Substring,
            MatchMode::Prefix => AtomKind::Prefix,
            MatchMode::Postfix => AtomKind::Postfix,
            MatchMode::Exact => AtomKind::Exact,
            MatchMode::Query => {
                return Self::Query(Pattern::parse(query, options.case(), options.normalize()));
            }
        };
        Self::Literal(Atom::new(
            query,
            options.case(),
            options.normalize(),
            kind,
            false,
        ))
    }

    fn score(&self, text: Utf32Str<'_>, matcher: &mut Matcher) -> Option<u32> {
        match self {
            Self::Literal(atom) => atom.score(text, matcher).map(u32::from),
            Self::Query(pattern) => pattern.score(text, matcher),
        }
    }

    fn indices(
        &self,
        text: Utf32Str<'_>,
        matcher: &mut Matcher,
        indices: &mut Vec<u32>,
    ) -> Option<u32> {
        match self {
            Self::Literal(atom) => atom.indices(text, matcher, indices).map(u32::from),
            Self::Query(pattern) => pattern.indices(text, matcher, indices),
        }
    }
}

/// Use the owned Utf32String conversion's semantics for every non-ASCII input.
/// Utf32Str::new in nucleo-matcher 0.3.1 incorrectly takes its ASCII shortcut
/// for strings such as "e\u{301}" whose graphemes all begin with an ASCII scalar.
fn haystack<'a>(text: &'a str, buffer: &'a mut Vec<char>) -> Utf32Str<'a> {
    if text.is_ascii() {
        Utf32Str::Ascii(text.as_bytes())
    } else {
        buffer.clear();
        buffer.extend(nucleo_matcher::chars::graphemes(text));
        Utf32Str::Unicode(buffer)
    }
}

pub(crate) fn owned_result(text: &str, score: u32, mut indices: Vec<u32>) -> MatchResult {
    indices.sort_unstable();
    indices.dedup();
    let mut utf16_ranges = Vec::with_capacity(indices.len());
    if text.is_ascii() {
        // Nucleo keeps ASCII as bytes, including CR and LF separately.
        utf16_ranges.extend(indices.iter().map(|&location| Utf16Range {
            location,
            length: 1,
        }));
    } else {
        let mut location = 0;
        let mut wanted = indices.iter().peekable();
        for (index, grapheme) in text.graphemes(true).enumerate() {
            let length = grapheme.encode_utf16().count() as u32;
            if wanted
                .peek()
                .is_some_and(|&&target| target as usize == index)
            {
                utf16_ranges.push(Utf16Range { location, length });
                wanted.next();
            }
            location += length;
        }
    }
    MatchResult {
        text: text.to_owned(),
        score,
        indices,
        utf16_ranges,
    }
}

struct Core {
    matcher: Matcher,
    buffer: Vec<char>,
}

impl Core {
    fn score(&mut self, text: &str, pattern: &CompiledPattern) -> Option<u32> {
        pattern.score(haystack(text, &mut self.buffer), &mut self.matcher)
    }

    fn find(&mut self, text: &str, pattern: &CompiledPattern) -> Option<MatchResult> {
        let mut indices = Vec::new();
        let score = pattern.indices(
            haystack(text, &mut self.buffer),
            &mut self.matcher,
            &mut indices,
        )?;
        Some(owned_result(text, score, indices))
    }
}

/// Reuses nucleo's working memory. Calls on the same instance are serialized.
#[export]
pub struct NucleoMatcher {
    options: MatchOptions,
    inner: Mutex<Core>,
}

#[export]
impl NucleoMatcher {
    pub fn new(options: MatchOptions) -> Self {
        Self {
            options,
            inner: Mutex::new(Core {
                matcher: Matcher::new(options.config()),
                buffer: Vec::new(),
            }),
        }
    }

    /// No match is None; an empty or successful negative query can score zero.
    pub fn score(&self, text: &str, query: &str, mode: MatchMode) -> Option<u32> {
        let pattern = CompiledPattern::new(query, mode, self.options);
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .score(text, &pattern)
    }

    /// Literal modes do not interpret query operators or split whitespace.
    pub fn find(&self, text: &str, query: &str, mode: MatchMode) -> Option<MatchResult> {
        let pattern = CompiledPattern::new(query, mode, self.options);
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .find(text, &pattern)
    }

    /// Sort by descending score, retaining input order on ties. None means no limit.
    /// This call is synchronous; use NucleoSearch for large, changing collections.
    pub fn match_list(
        &self,
        items: Vec<String>,
        query: &str,
        mode: MatchMode,
        limit: Option<u32>,
    ) -> Vec<RankedMatch> {
        if limit == Some(0) {
            return Vec::new();
        }
        let pattern = CompiledPattern::new(query, mode, self.options);
        let mut core = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut scored: Vec<_> = items
            .iter()
            .enumerate()
            .filter_map(|(index, text)| core.score(text, &pattern).map(|score| (index, score)))
            .collect();
        scored.sort_by_key(|&(_, score)| Reverse(score));
        if let Some(limit) = limit {
            scored.truncate(limit as usize);
        }
        // Calculate the more expensive highlights only for the requested results.
        scored
            .into_iter()
            .filter_map(|(index, _)| {
                core.find(&items[index], &pattern)
                    .map(|matched| RankedMatch {
                        candidate_index: index as u32,
                        matched,
                    })
            })
            .collect()
    }
}
