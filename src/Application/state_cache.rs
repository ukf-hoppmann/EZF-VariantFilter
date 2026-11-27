//! The `state` sub-cache of the session cache: small facts about the session (R-CACHE-6).
//!
//! It holds the patients and warnings of the load and the filter that was applied last: numbers,
//! ids, names, timestamps, warnings, and settings, never data records. It is written together with
//! `raw` when a load is published and together with `filtered` when a filter run is published, and
//! it is cleared with `raw`. This file holds the entry and the store trait; the implementation is
//! the `state` access of `Application::session_cache`.
use crate::Domain::{ SnvFilter::AppliedFilter, SnvLoad::LoadFacts, VariantFilterError };

#[derive(Debug, Clone, PartialEq)]
pub struct StateEntry {
    /// What the load that produced the dataset reported.
    pub facts: LoadFacts,
    /// The filter applied since that load; `None` until the first successful filter run.
    pub filter: Option<AppliedFilter>,
}

pub trait StateCacheStore: Send + Sync {
    /// The state of the session. A read renews the timers of `state` and of the session; the owner
    /// check of R-SEC-3 applies.
    fn current(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<Option<StateEntry>, VariantFilterError>;

    /// The reset: the applied filter becomes none, the facts of the load stay.
    fn clear_applied_filter(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<(), VariantFilterError>;
}
