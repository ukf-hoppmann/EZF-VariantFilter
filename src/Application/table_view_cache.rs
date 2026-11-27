//! The `table_view` sub-cache of the session cache (`TASK-010`).
//!
//! The table view is the ordered list of ids that the UI table shows: the ids of its current
//! source after the table's own filter and sort. Like the filtered result it keeps ids only
//! (R-CACHE-1, R-CACHE-5): no records, no sort keys. The records of a page are read from the
//! dataset of `raw` by the ids of a slice.
//!
//! There is one view per session, the latest: publishing replaces it, views never stack. A view
//! is valid only for the load generation of the dataset, the filtered result, and the table query
//! (filter and sort, not the rows) it was built from; if any of them differs it counts as not
//! found (R-CACHE-3) and the caller builds the view again from the filtered result, which a
//! request always allows. The ids are shared by `Arc`, so reading a view for every block of a
//! grid copies no list. This file holds the entry and the store trait; the implementation is the
//! `table_view` access of `Application::session_cache`.
use crate::Domain::VariantFilterError;
use chrono::NaiveDateTime;
use std::{ sync::Arc, time::Duration };
use uuid::Uuid;

pub const DEFAULT_IDLE_TTL: Duration = Duration::from_secs(10 * 60);
pub const DEFAULT_MAX_SESSIONS: usize = 16;
pub const DEFAULT_MAX_BYTES: usize = 128 * 1024 * 1024;
const ENTRY_OVERHEAD_BYTES: usize = 2 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct TableViewEntry {
    pub session_key: String,
    pub user_id: String,
    /// The load generation of the dataset the ids refer to.
    pub raw_load_generation: u64,
    /// The settings fingerprint of the filtered result the view was built from.
    pub filtered_fingerprint: String,
    /// The fingerprint of the table query (filter and sort) the view was built from.
    pub query_fingerprint: String,
    /// The ids in table order.
    pub occurrence_ids: Arc<Vec<Uuid>>,
    pub created_at: NaiveDateTime,
}

impl TableViewEntry {
    /// The size of the entry for the memory budget: its ids and its strings.
    pub fn estimated_bytes(&self) -> usize {
        self.occurrence_ids
            .len()
            .saturating_mul(std::mem::size_of::<Uuid>())
            .saturating_add(self.session_key.len())
            .saturating_add(self.user_id.len())
            .saturating_add(self.filtered_fingerprint.len())
            .saturating_add(self.query_fingerprint.len())
            .saturating_add(ENTRY_OVERHEAD_BYTES)
    }
}

pub trait TableViewCacheStore: Send + Sync {
    /// Stores the view of the session; a view of the session that is already there is replaced.
    fn publish(&self, entry: TableViewEntry) -> Result<(), VariantFilterError>;

    /// The view of the session if it was built for exactly this generation, filtered result, and
    /// table query; otherwise `None`. The owner check applies (R-SEC-3).
    fn current_matching(
        &self,
        session_key: &str,
        user_id: &str,
        generation: u64,
        filtered_fingerprint: &str,
        query_fingerprint: &str
    ) -> Result<Option<TableViewEntry>, VariantFilterError>;

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError>;
}
