//! The `state` sub-cache of the session cache: small facts about the session (R-CACHE-6).
//!
//! It holds the patients and warnings of the load and the filter that was applied last: numbers,
//! ids, names, timestamps, warnings, and settings, never data records. It is written together with
//! `raw` when a load is published and together with `filtered` when a filter run is published, and
//! it is cleared with `raw`. This file holds the entry and the store trait; the implementation is
//! the `state` access of `Application::session_cache`.
use crate::{
    Application::cache::SnvCacheEntry,
    Domain::{ SnvFilter::AppliedFilter, SnvLoad::LoadFacts, VariantFilterError },
};

#[derive(Debug, Clone, PartialEq)]
pub struct StateEntry {
    /// What the load that produced the dataset reported.
    pub facts: LoadFacts,
    /// The filter applied since that load; `None` until the first successful filter run.
    pub filter: Option<AppliedFilter>,
}

/// What the session holds right now, read in one step: whether a load is in progress (a dead
/// ticket does not count) and, when a dataset is published, the dataset's entry and its state.
#[derive(Debug, Clone)]
pub struct SessionSnapshot {
    pub loading: bool,
    pub loaded: Option<LoadedSnapshot>,
}

/// The published dataset (shared by reference, R-CACHE-2) with the `state` of the same load.
#[derive(Debug, Clone)]
pub struct LoadedSnapshot {
    pub raw: SnvCacheEntry,
    pub state: StateEntry,
}

pub trait StateCacheStore: Send + Sync {
    /// The state of the session. A read renews the timers of `state` and of the session; the owner
    /// check of R-SEC-3 applies.
    fn current(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<Option<StateEntry>, VariantFilterError>;

    /// `loading` and the loaded dataset with its state, read under one lock, so that no reader
    /// sees a dataset without its state. A read renews the timers of `state`, of `raw`, and of the
    /// session; the owner check of R-SEC-3 applies. `loaded` is `None` when `raw` or `state` is gone.
    fn snapshot(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<SessionSnapshot, VariantFilterError>;

    /// The reset: the applied filter becomes none, the facts of the load stay.
    fn clear_applied_filter(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<(), VariantFilterError>;
}
