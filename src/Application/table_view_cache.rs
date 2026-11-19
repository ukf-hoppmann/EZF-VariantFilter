//! Short-lived, session-scoped cache for the table view (`TASK-010`).
//!
//! The table view is the ordered list of occurrence ids that the UI table shows: the ids of the
//! filtered result after the table's own filter and sort. Like the filtered-result cache it keeps
//! ids only (R-CACHE-1): no records, no sort keys. The records of a page are read from the SNV
//! cache's dataset by the ids of a slice.
//!
//! There is one view per session, the latest: publishing replaces it, views never stack. A view
//! is valid only for the load generation of the dataset, the filtered result, and the table query
//! (filter and sort, not the rows) it was built from; if any of them differs it counts as not
//! found (R-CACHE-3) and the caller builds the view again from the filtered result, which a
//! request always allows. The ids are shared by `Arc`, so reading a view for every block of a
//! grid copies no list. The bounds are those of the filtered-result cache (idle TTL, number of
//! sessions, memory budget).
use crate::{ Application::cache_policy::CachePolicy, Domain::VariantFilterError };
use chrono::NaiveDateTime;
use std::{
    collections::HashMap,
    sync::{ Arc, Mutex, MutexGuard },
    time::{ Duration, Instant },
};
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

fn poisoned() -> VariantFilterError {
    VariantFilterError::FilteredCacheFailed {
        detail: "table view cache lock is poisoned".to_owned(),
    }
}

fn owner_mismatch() -> VariantFilterError {
    VariantFilterError::OwnerMismatch {
        detail: "table view cache session owner does not match authenticated user".to_owned(),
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

#[derive(Debug)]
struct CachedEntry {
    entry: TableViewEntry,
    resident_bytes: usize,
    last_accessed: Instant,
}

#[derive(Debug)]
pub struct InMemoryTableViewCache {
    sessions: Mutex<HashMap<String, CachedEntry>>,
    policy: CachePolicy,
}

impl Default for InMemoryTableViewCache {
    fn default() -> Self {
        Self::with_policy(
            CachePolicy::from_env(
                "VARIANT_FILTER_FILTERED_CACHE",
                CachePolicy::new(DEFAULT_IDLE_TTL, DEFAULT_MAX_SESSIONS, DEFAULT_MAX_BYTES)
            )
        )
    }
}

impl InMemoryTableViewCache {
    pub fn with_policy(policy: CachePolicy) -> Self {
        Self { sessions: Mutex::new(HashMap::new()), policy }
    }

    fn lock(&self) -> Result<MutexGuard<'_, HashMap<String, CachedEntry>>, VariantFilterError> {
        self.sessions.lock().map_err(|_| poisoned())
    }

    /// Removes every view owned by this cache instance.
    pub fn clear_all(&self) -> Result<(), VariantFilterError> {
        self.lock()?.clear();
        Ok(())
    }

    fn prune_expired(&self, sessions: &mut HashMap<String, CachedEntry>, now: Instant) {
        let ttl = self.policy.idle_ttl;
        sessions.retain(|_, state| now.duration_since(state.last_accessed) <= ttl);
    }

    /// The size of an entry: its ids and its strings.
    fn estimate_entry_bytes(entry: &TableViewEntry) -> usize {
        entry.occurrence_ids
            .len()
            .saturating_mul(std::mem::size_of::<Uuid>())
            .saturating_add(entry.session_key.len())
            .saturating_add(entry.user_id.len())
            .saturating_add(entry.filtered_fingerprint.len())
            .saturating_add(entry.query_fingerprint.len())
            .saturating_add(ENTRY_OVERHEAD_BYTES)
    }

    fn evict_until_room(
        &self,
        sessions: &mut HashMap<String, CachedEntry>,
        required_bytes: usize
    ) -> bool {
        loop {
            let total_bytes: usize = sessions
                .values()
                .map(|state| state.resident_bytes)
                .sum();
            if
                sessions.len() < self.policy.max_sessions &&
                total_bytes.saturating_add(required_bytes) <= self.policy.max_bytes
            {
                return true;
            }
            let candidate = sessions
                .iter()
                .min_by_key(|(_, state)| state.last_accessed)
                .map(|(key, _)| key.clone());
            let Some(candidate) = candidate else {
                return false;
            };
            sessions.remove(&candidate);
        }
    }
}

impl TableViewCacheStore for InMemoryTableViewCache {
    fn publish(&self, entry: TableViewEntry) -> Result<(), VariantFilterError> {
        let resident_bytes = Self::estimate_entry_bytes(&entry);
        if resident_bytes > self.policy.max_bytes {
            return Err(VariantFilterError::CacheCapacity {
                detail: "table view cache entry exceeds the configured memory budget".to_owned(),
            });
        }

        let mut sessions = self.lock()?;
        self.prune_expired(&mut sessions, Instant::now());
        // A view of another owner under this session key is never handed over or overwritten.
        if let Some(existing) = sessions.get(&entry.session_key) {
            if existing.entry.user_id != entry.user_id {
                return Err(owner_mismatch());
            }
        }
        sessions.remove(&entry.session_key);
        if !self.evict_until_room(&mut sessions, resident_bytes) {
            return Err(VariantFilterError::CacheCapacity {
                detail: "table view cache capacity is exhausted".to_owned(),
            });
        }
        sessions.insert(entry.session_key.clone(), CachedEntry {
            entry,
            resident_bytes,
            last_accessed: Instant::now(),
        });
        Ok(())
    }

    fn current_matching(
        &self,
        session_key: &str,
        user_id: &str,
        generation: u64,
        filtered_fingerprint: &str,
        query_fingerprint: &str
    ) -> Result<Option<TableViewEntry>, VariantFilterError> {
        let mut sessions = self.lock()?;
        self.prune_expired(&mut sessions, Instant::now());
        let Some(state) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        if state.entry.user_id != user_id {
            return Err(owner_mismatch());
        }
        let entry = &state.entry;
        if
            entry.raw_load_generation != generation ||
            entry.filtered_fingerprint != filtered_fingerprint ||
            entry.query_fingerprint != query_fingerprint
        {
            return Ok(None);
        }
        state.last_accessed = Instant::now();
        Ok(Some(state.entry.clone()))
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        self.lock()?.remove(session_key);
        Ok(())
    }
}
