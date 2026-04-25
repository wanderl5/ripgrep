use std::{
    ops::{Add, AddAssign},
    time::Duration,
};

use crate::util::NiceDuration;
pub use ignore::FilterStats;

/// Summary statistics produced at the end of a search.
///
/// When statistics are reported by a printer, they correspond to all searches
/// executed with that printer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    elapsed: NiceDuration,
    searches: u64,
    searches_with_match: u64,
    bytes_searched: u64,
    bytes_printed: u64,
    matched_lines: u64,
    matches: u64,
    filter_stats: Option<FilterStats>,
}

impl Stats {
    /// Return a new value for tracking aggregate statistics across searches.
    ///
    /// All statistics are set to `0`.
    pub fn new() -> Stats {
        Stats::default()
    }

    /// Return the total amount of time elapsed.
    pub fn elapsed(&self) -> Duration {
        self.elapsed.0
    }

    /// Return the total number of searches executed.
    pub fn searches(&self) -> u64 {
        self.searches
    }

    /// Return the total number of searches that found at least one match.
    pub fn searches_with_match(&self) -> u64 {
        self.searches_with_match
    }

    /// Return the total number of bytes searched.
    pub fn bytes_searched(&self) -> u64 {
        self.bytes_searched
    }

    /// Return the total number of bytes printed.
    pub fn bytes_printed(&self) -> u64 {
        self.bytes_printed
    }

    /// Return the total number of lines that participated in a match.
    ///
    /// When matches may contain multiple lines then this includes every line
    /// that is part of every match.
    pub fn matched_lines(&self) -> u64 {
        self.matched_lines
    }

    /// Return the total number of matches.
    ///
    /// There may be multiple matches per line.
    pub fn matches(&self) -> u64 {
        self.matches
    }

    /// Add to the elapsed time.
    pub fn add_elapsed(&mut self, duration: Duration) {
        self.elapsed.0 += duration;
    }

    /// Add to the number of searches executed.
    pub fn add_searches(&mut self, n: u64) {
        self.searches += n;
    }

    /// Add to the number of searches that found at least one match.
    pub fn add_searches_with_match(&mut self, n: u64) {
        self.searches_with_match += n;
    }

    /// Add to the total number of bytes searched.
    pub fn add_bytes_searched(&mut self, n: u64) {
        self.bytes_searched += n;
    }

    /// Add to the total number of bytes printed.
    pub fn add_bytes_printed(&mut self, n: u64) {
        self.bytes_printed += n;
    }

    /// Add to the total number of lines that participated in a match.
    pub fn add_matched_lines(&mut self, n: u64) {
        self.matched_lines += n;
    }

    /// Add to the total number of matches.
    pub fn add_matches(&mut self, n: u64) {
        self.matches += n;
    }

    /// Set the filter attribution statistics.
    ///
    /// These statistics track how many files were considered and how many were
    /// excluded by each type of filter.
    pub fn set_filter_stats(&mut self, stats: FilterStats) {
        self.filter_stats = Some(stats);
    }

    /// Get the filter attribution statistics, if available.
    pub fn filter_stats(&self) -> Option<&FilterStats> {
        self.filter_stats.as_ref()
    }

    /// The total number of candidate files encountered before any filtering.
    ///
    /// Returns `0` if filter statistics were not collected.
    pub fn candidates_total(&self) -> u64 {
        self.filter_stats.as_ref().map_or(0, |s| s.candidates_total)
    }

    /// The number of files excluded by glob overrides (--glob/--iglob).
    ///
    /// Returns `0` if filter statistics were not collected.
    pub fn excluded_by_glob(&self) -> u64 {
        self.filter_stats.as_ref().map_or(0, |s| s.excluded_by_glob)
    }

    /// The number of files excluded by ignore files (.gitignore, .ignore, .rgignore, etc.).
    ///
    /// Returns `0` if filter statistics were not collected.
    pub fn excluded_by_ignore(&self) -> u64 {
        self.filter_stats.as_ref().map_or(0, |s| s.excluded_by_ignore)
    }

    /// The number of files excluded by type constraints or other searchability
    /// filters (e.g., --type, --type-not, hidden files).
    ///
    /// Returns `0` if filter statistics were not collected.
    pub fn excluded_by_type(&self) -> u64 {
        self.filter_stats.as_ref().map_or(0, |s| s.excluded_by_type)
    }

    /// The number of files that passed all filters and entered the content search phase.
    ///
    /// Returns `0` if filter statistics were not collected.
    pub fn searched_files(&self) -> u64 {
        self.filter_stats.as_ref().map_or(0, |s| s.searched_files)
    }
}

impl Add for Stats {
    type Output = Stats;

    fn add(self, rhs: Stats) -> Stats {
        self + &rhs
    }
}

impl<'a> Add<&'a Stats> for Stats {
    type Output = Stats;

    fn add(self, rhs: &'a Stats) -> Stats {
        let filter_stats = match (self.filter_stats, &rhs.filter_stats) {
            (Some(mut s), Some(r)) => {
                s.merge(r);
                Some(s)
            }
            (Some(s), None) => Some(s),
            (None, Some(r)) => Some(r.clone()),
            (None, None) => None,
        };
        Stats {
            elapsed: NiceDuration(self.elapsed.0 + rhs.elapsed.0),
            searches: self.searches + rhs.searches,
            searches_with_match: self.searches_with_match
                + rhs.searches_with_match,
            bytes_searched: self.bytes_searched + rhs.bytes_searched,
            bytes_printed: self.bytes_printed + rhs.bytes_printed,
            matched_lines: self.matched_lines + rhs.matched_lines,
            matches: self.matches + rhs.matches,
            filter_stats,
        }
    }
}

impl AddAssign for Stats {
    fn add_assign(&mut self, rhs: Stats) {
        *self += &rhs;
    }
}

impl<'a> AddAssign<&'a Stats> for Stats {
    fn add_assign(&mut self, rhs: &'a Stats) {
        self.elapsed.0 += rhs.elapsed.0;
        self.searches += rhs.searches;
        self.searches_with_match += rhs.searches_with_match;
        self.bytes_searched += rhs.bytes_searched;
        self.bytes_printed += rhs.bytes_printed;
        self.matched_lines += rhs.matched_lines;
        self.matches += rhs.matches;
        match (&mut self.filter_stats, &rhs.filter_stats) {
            (Some(s), Some(r)) => s.merge(r),
            (None, Some(r)) => self.filter_stats = Some(r.clone()),
            _ => {}
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Stats {
    fn serialize<S: serde::Serializer>(
        &self,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;

        let num_fields = if self.filter_stats.is_some() { 12 } else { 7 };
        let mut state = s.serialize_struct("Stats", num_fields)?;
        state.serialize_field("elapsed", &self.elapsed)?;
        state.serialize_field("searches", &self.searches)?;
        state.serialize_field(
            "searches_with_match",
            &self.searches_with_match,
        )?;
        state.serialize_field("bytes_searched", &self.bytes_searched)?;
        state.serialize_field("bytes_printed", &self.bytes_printed)?;
        state.serialize_field("matched_lines", &self.matched_lines)?;
        state.serialize_field("matches", &self.matches)?;
        if let Some(ref fs) = self.filter_stats {
            state.serialize_field("candidates_total", &fs.candidates_total)?;
            state.serialize_field("excluded_by_glob", &fs.excluded_by_glob)?;
            state.serialize_field("excluded_by_ignore", &fs.excluded_by_ignore)?;
            state.serialize_field("excluded_by_type", &fs.excluded_by_type)?;
            state.serialize_field("searched_files", &fs.searched_files)?;
        }
        state.end()
    }
}
