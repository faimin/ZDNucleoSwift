use boltffi::data;

/// Literal matching modes, or nucleo's parsed multi-atom query syntax.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchMode {
    Fuzzy,
    Substring,
    Prefix,
    Postfix,
    Exact,
    Query,
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaseMatching {
    #[default]
    Smart,
    Ignore,
    Respect,
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Normalization {
    #[default]
    Smart,
    Never,
}

/// Options are fixed for the lifetime of a matcher or search instance.
#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchOptions {
    pub case_matching: CaseMatching,
    pub normalization: Normalization,
    /// Use nucleo's file-path scoring configuration.
    pub match_paths: bool,
}

/// A range in UTF-16 code units of the original matched string.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Utf16Range {
    pub location: u32,
    pub length: u32,
}

/// An owned match; safe to retain after subsequent matcher/search calls.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchResult {
    pub text: String,
    pub score: u32,
    /// Sorted, unique nucleo grapheme indices; these are not byte offsets.
    pub indices: Vec<u32>,
    /// One UTF-16 range per matched grapheme, in ascending order.
    pub utf16_ranges: Vec<Utf16Range>,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankedMatch {
    /// Original input index for match_list; injection ID for background search.
    pub candidate_index: u32,
    pub matched: MatchResult,
}

/// A copy of the last published search results, not necessarily the newest query.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchSnapshot {
    pub query: String,
    /// Changes on reset. Candidate IDs are stable only within one generation.
    pub generation: u64,
    pub items: Vec<RankedMatch>,
    /// Candidates included in this published snapshot, before filtering.
    pub item_count: u32,
    pub matched_count: u32,
    /// True while a query update or new candidates still need processing.
    pub running: bool,
}

impl MatchOptions {
    pub(crate) fn config(self) -> nucleo_matcher::Config {
        if self.match_paths {
            nucleo_matcher::Config::DEFAULT.match_paths()
        } else {
            nucleo_matcher::Config::DEFAULT
        }
    }

    pub(crate) fn case(self) -> nucleo_matcher::pattern::CaseMatching {
        use nucleo_matcher::pattern::CaseMatching as C;
        match self.case_matching {
            CaseMatching::Smart => C::Smart,
            CaseMatching::Ignore => C::Ignore,
            CaseMatching::Respect => C::Respect,
        }
    }

    pub(crate) fn normalize(self) -> nucleo_matcher::pattern::Normalization {
        use nucleo_matcher::pattern::Normalization as N;
        match self.normalization {
            Normalization::Smart => N::Smart,
            Normalization::Never => N::Never,
        }
    }
}
