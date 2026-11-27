/// The `filtered` sub-cache of the session cache: the filtered SNV result of a session.
///
/// A filter result is kept as its identity only (R-CACHE-1): the ordered ids of the surviving
/// occurrences, the load generation of the dataset they refer to, the settings fingerprint, and
/// the owner. The records are read from the dataset of the `raw` sub-cache by these ids; a result
/// of another generation counts as not found (R-CACHE-3). This file holds the entry and the store
/// trait; the implementation is the `filtered` access of `Application::session_cache`.
use chrono::{ NaiveDateTime, Utc };
use crate::Domain::{ SnvFilter::AppliedFilter, VariantFilterError };
use uuid::Uuid;

const ENTRY_OVERHEAD_BYTES: usize = 2 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct FilteredResultEntry {
    pub session_key: String,
    pub user_id: String,
    pub raw_load_generation: u64,
    pub settings_fingerprint: String,
    /// The surviving occurrences in the order of the filter result (chromosome, start position,
    /// occurrence id). A page of the result is a slice of this list.
    pub occurrence_ids: Vec<Uuid>,
    pub kept_variant_count: usize,
    pub created_at: NaiveDateTime,
}

impl FilteredResultEntry {
    /// The size of the entry for the memory budget: its ids and its strings. Nothing is
    /// serialized.
    pub fn estimated_bytes(&self) -> usize {
        self.occurrence_ids
            .len()
            .saturating_mul(std::mem::size_of::<Uuid>())
            .saturating_add(self.session_key.len())
            .saturating_add(self.user_id.len())
            .saturating_add(self.settings_fingerprint.len())
            .saturating_add(ENTRY_OVERHEAD_BYTES)
    }
}

pub trait FilteredResultCacheStore: Send + Sync {
    fn publish(&self, entry: FilteredResultEntry) -> Result<(), VariantFilterError>;

    /// Publishes a filter run: the result and the applied filter of the session's `state` are
    /// written together under one lock. The owner, generation, and budget checks run first and the
    /// writes last, so an error changes neither. A write for another generation than the current
    /// dataset, or without a session, is dropped like [`Self::publish`] drops it (`Ok`); so is the
    /// applied filter when the session has no `state` any more (R-CACHE-6).
    fn publish_with_applied(
        &self,
        entry: FilteredResultEntry,
        applied: AppliedFilter
    ) -> Result<(), VariantFilterError>;
    fn current(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<Option<FilteredResultEntry>, VariantFilterError>;

    /// Like [`Self::current`], but a result of another load generation than `generation` (the
    /// generation of the SNV cache's current dataset) counts as not found (R-CACHE-3). The owner
    /// check of [`Self::current`] applies.
    fn current_for_generation(
        &self,
        session_key: &str,
        user_id: &str,
        generation: u64
    ) -> Result<Option<FilteredResultEntry>, VariantFilterError> {
        Ok(
            self
                .current(session_key, user_id)?
                .filter(|entry| entry.raw_load_generation == generation)
        )
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError>;
}

/// A deterministic fingerprint for a `FilterSettings` payload. `FilterSettings` has no
/// `HashMap`/set fields, so `serde_json::to_string` already serializes fields in declaration
/// order and vectors in submitted order — stable enough to compare "same settings" without a
/// cryptographic hash (this is a cache key, not a security boundary).
pub fn settings_fingerprint<T: serde::Serialize>(settings: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(settings)
}

pub fn now() -> NaiveDateTime {
    Utc::now().naive_utc()
}
