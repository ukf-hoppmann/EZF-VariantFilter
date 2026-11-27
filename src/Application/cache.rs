/// The `raw` sub-cache of the session cache: the loaded SNV dataset of a session (SNV = Single
/// Nucleotide Variant). This file holds its entry and its store trait; the implementation is the
/// `raw` access of `Application::session_cache` (R-CACHE-6).
use crate::{
    Domain::{ SnvDataset, SnvLookups },
    Domain::SnvLoad::{ LoadFacts, SnvLoadTicket },
    Domain::VariantFilterError,
};
use chrono::NaiveDateTime;
use std::sync::Arc;
use uuid::Uuid;

/// Datasets are agreed to stay at about this many index variants (R-CONC-4); a larger one is
/// published all the same and only logged with a warning.
pub const EXPECTED_MAX_VARIANTS: usize = 10_000;

#[derive(Debug, Clone, PartialEq)]
pub struct SnvCacheEntry {
    pub session_key: String,
    pub user_id: String,
    pub load_id: Uuid,
    pub generation: u64,
    pub patient_ids: Vec<Uuid>,
    /// Shared by every reader (R-CACHE-2): reading an entry copies the reference, never the data.
    /// The dataset is immutable once published; an evicted or replaced entry stays alive as long
    /// as a request still holds this reference.
    pub dataset: Arc<SnvDataset>,
    /// Lookup data derived from the dataset (R-CACHE-4): built in the load before `publish`,
    /// immutable like the dataset, dropped with the entry.
    pub lookups: Arc<SnvLookups>,
    pub created_at: NaiveDateTime,
}

pub trait SnvCacheStore: Send + Sync {
    fn begin_load(
        &self,
        session_key: &str,
        user_id: &str,
        patient_ids: Vec<Uuid>
    ) -> Result<SnvLoadTicket, VariantFilterError>;

    /// Publishes the dataset with the facts of its load; `raw` and `state` are written in the same
    /// step under one lock, and the applied filter is none afterwards (R-CACHE-6).
    fn publish(
        &self,
        ticket: SnvLoadTicket,
        patient_ids: Vec<Uuid>,
        dataset: SnvDataset,
        lookups: SnvLookups,
        facts: LoadFacts
    ) -> Result<SnvCacheEntry, VariantFilterError>;

    fn abort_load(&self, ticket: &SnvLoadTicket) -> Result<(), VariantFilterError>;

    fn current(&self, session_key: &str) -> Result<Option<SnvCacheEntry>, VariantFilterError>;

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError>;
}
