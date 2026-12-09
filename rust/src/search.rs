use std::sync::{Arc, Mutex};

use boltffi::export;
use nucleo::{Matcher, Nucleo, Utf32String};

use crate::matcher::owned_result;
use crate::{MatchOptions, RankedMatch, SearchSnapshot};

struct Candidate {
    index: u32,
    text: String,
}

struct Core {
    worker: Nucleo<Candidate>,
    matcher: Matcher,
    active_query: String,
    published_query: String,
    scheduled_query: String,
    scheduled_atoms: Vec<nucleo_matcher::pattern::Atom>,
    generation: u64,
    running: bool,
}

impl Core {
    fn snapshot(&mut self, limit: Option<u32>) -> SearchSnapshot {
        let snapshot = self.worker.snapshot();
        let pattern = snapshot.pattern().column_pattern(0);
        let count = limit.unwrap_or(u32::MAX).min(snapshot.matched_item_count());
        let items = (0..count)
            .filter_map(|rank| {
                let item = snapshot.get_matched_item(rank)?;
                let mut indices = Vec::new();
                // Always use the published snapshot's pattern, even if set_query has
                // already installed a newer query for the next worker run.
                let score = pattern.indices(
                    item.matcher_columns[0].slice(..),
                    &mut self.matcher,
                    &mut indices,
                )?;
                Some(RankedMatch {
                    candidate_index: item.data.index,
                    matched: owned_result(&item.data.text, score, indices),
                })
            })
            .collect();
        SearchSnapshot {
            query: self.published_query.clone(),
            generation: self.generation,
            items,
            item_count: snapshot.item_count(),
            matched_count: snapshot.matched_item_count(),
            running: self.running,
        }
    }
}

/// Single-column, incremental search using nucleo's background worker pool.
/// Methods are serialized. Results own their data. Poll tick to publish updates.
#[export]
pub struct NucleoSearch {
    options: MatchOptions,
    inner: Mutex<Core>,
}

#[export]
impl NucleoSearch {
    /// Uses two worker threads rather than one thread per CPU on mobile devices.
    pub fn new(options: MatchOptions) -> Self {
        Self {
            options,
            inner: Mutex::new(Core {
                worker: Nucleo::new(options.config(), Arc::new(|| {}), Some(2), 1),
                matcher: Matcher::new(options.config()),
                active_query: String::new(),
                published_query: String::new(),
                scheduled_query: String::new(),
                scheduled_atoms: Vec::new(),
                generation: 0,
                running: false,
            }),
        }
    }

    /// Returns one stable injection ID per input, including duplicate strings.
    /// IDs restart at zero after reset; use snapshot.generation to distinguish them.
    pub fn append(&self, items: Vec<String>) -> Vec<u32> {
        let mut core = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !items.is_empty() {
            core.running = true;
        }
        let injector = core.worker.injector();
        items
            .into_iter()
            .map(|text| {
                let index = injector.injected_items();
                injector.push(Candidate { index, text }, |item, columns| {
                    columns[0] = Utf32String::from(item.text.as_str());
                })
            })
            .collect()
    }

    /// Parses nucleo query syntax; the existing snapshot remains available until tick.
    pub fn set_query(&self, query: &str) {
        let mut core = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if core.active_query == query {
            return;
        }
        // False is deliberate: promising a prefix append incorrectly can hide matches.
        core.worker.pattern.reparse(
            0,
            query,
            self.options.case(),
            self.options.normalize(),
            false,
        );
        core.active_query = query.to_owned();
        core.running = true;
    }

    /// Advances the worker and returns the latest completed snapshot.
    /// timeout_ms is a worker wait budget, not a hard bound on the whole call.
    pub fn tick(&self, timeout_ms: u32, limit: Option<u32>) -> SearchSnapshot {
        let mut core = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let status = core.worker.tick(u64::from(timeout_ms));
        core.running = status.running;
        if core.worker.snapshot().pattern().column_pattern(0).atoms
            == core.worker.pattern.column_pattern(0).atoms
        {
            core.published_query = core.active_query.clone();
        } else if core.worker.snapshot().pattern().column_pattern(0).atoms == core.scheduled_atoms {
            // tick may publish the previous worker before scheduling a newer query.
            // Keep that intermediate snapshot's text paired with its actual pattern.
            core.published_query = core.scheduled_query.clone();
        }
        core.scheduled_query = core.active_query.clone();
        core.scheduled_atoms = core.worker.pattern.column_pattern(0).atoms.clone();
        core.snapshot(limit)
    }

    /// Copies the last completed snapshot without advancing the worker.
    /// limit = Some(0) fetches counts and status without computing highlights.
    pub fn snapshot(&self, limit: Option<u32>) -> SearchSnapshot {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot(limit)
    }

    /// Clears candidates and the visible snapshot, keeping the current query/options.
    pub fn reset(&self) {
        let mut core = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        core.worker.restart(true);
        core.generation += 1;
        core.published_query = core.active_query.clone();
        core.running = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    #[test]
    fn intermediate_published_results_keep_their_actual_query_during_churn() {
        let options = MatchOptions::default();
        let armed = Arc::new(AtomicBool::new(false));
        let (finished_tx, finished_rx) = mpsc::sync_channel(2);
        let (release_tx, release_rx) = mpsc::sync_channel(2);
        let release_rx = Mutex::new(release_rx);
        let callback_armed = armed.clone();
        let notify = Arc::new(move || {
            if callback_armed.load(Ordering::SeqCst) {
                finished_tx.send(()).unwrap();
                release_rx.lock().unwrap().recv().unwrap();
            }
        });
        let search = NucleoSearch {
            options,
            inner: Mutex::new(Core {
                worker: Nucleo::new(options.config(), notify, Some(1), 1),
                matcher: Matcher::new(options.config()),
                active_query: String::new(),
                published_query: String::new(),
                scheduled_query: String::new(),
                scheduled_atoms: Vec::new(),
                generation: 0,
                running: false,
            }),
        };
        search.append(vec!["abc".to_owned(); 20_000]);
        search.set_query("a");
        let deadline = Instant::now() + Duration::from_secs(5);
        while search.tick(10, Some(1)).running {
            assert!(Instant::now() < deadline);
        }
        armed.store(true, Ordering::SeqCst);
        search.set_query("b");
        search.tick(0, Some(1));
        // Wait for actual worker completion, not an arbitrary timing delay.
        finished_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        search.set_query("c");
        release_tx.send(()).unwrap();
        let intermediate = search.tick(0, Some(1));
        // Release the next worker before any assertions (including on failure).
        armed.store(false, Ordering::SeqCst);
        let _ = release_tx.try_send(());
        assert_eq!(intermediate.items[0].matched.indices, vec![1]);
        assert_eq!(intermediate.query, "b");
    }
}
