//! The session cache (R-CACHE-6): one entry per session, with the sub-caches of that session.
//!
//! The map of entries is private. The application reaches the sub-caches only through the
//! accesses this module hands out ([`SessionCache::raw`], `filtered`, `table_view`, `state`); each access implements the store
//! trait of its sub-cache and knows nothing of the others. Everything that touches several
//! sub-caches (the owner check, the idle timers, the removal of dependent sub-caches) is done
//! here, in one place, under one lock that is only held for short bookkeeping (R-CONC-1).
//!
//! Timers are idle timers: a read or a successful write refreshes the timer of the sub-cache and
//! the session timer. When the session timer runs out the whole entry is removed, unless a load
//! is in progress. A sub-cache with its own timer is cleared on its own when that runs out.
//! A load ticket older than the session timer is dead: it keeps nothing alive.
mod filtered;
mod raw;
mod state;
mod table_view;

pub use filtered::FilteredCache;
pub use raw::RawCache;
pub use state::StateCache;
pub use table_view::TableViewCache;

use crate::{
    Application::{
        cache::SnvCacheEntry,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        filtered_cache::FilteredResultEntry,
        state_cache::StateEntry,
        table_view_cache::TableViewEntry,
    },
    Domain::{ SnvLoad::SnvLoadTicket, VariantFilterError },
};
use std::{
    collections::HashMap,
    sync::{ Arc, Mutex, MutexGuard },
    time::{ Duration, Instant },
};

/// One sub-cache value with the time it was last read or written.
#[derive(Debug)]
struct Slot<T> {
    value: T,
    last_accessed: Instant,
    /// The estimated size for a memory budget; `0` for a sub-cache without one.
    bytes: usize,
}

impl<T> Slot<T> {
    fn new(value: T) -> Self {
        Self::sized(value, 0)
    }

    fn sized(value: T, bytes: usize) -> Self {
        Self { value, last_accessed: Instant::now(), bytes }
    }
}

/// Everything the cache keeps for one session.
#[derive(Debug)]
struct SessionEntry {
    latest_attempt: u64,
    generation: u64,
    /// The load in progress and when it started.
    active_ticket: Option<(SnvLoadTicket, Instant)>,
    raw: Option<Slot<SnvCacheEntry>>,
    filtered: Option<Slot<FilteredResultEntry>>,
    table_view: Option<Slot<TableViewEntry>>,
    state: Option<Slot<StateEntry>>,
    /// The session timer.
    last_accessed: Instant,
}

impl SessionEntry {
    fn new() -> Self {
        Self {
            latest_attempt: 0,
            generation: 0,
            active_ticket: None,
            raw: None,
            filtered: None,
            table_view: None,
            state: None,
            last_accessed: Instant::now(),
        }
    }

    /// The owner is the user of the load in progress or of the loaded dataset. An entry that has
    /// neither (an aborted first load) has no owner yet.
    fn owner(&self) -> Option<&str> {
        self.active_ticket
            .as_ref()
            .map(|(ticket, _)| ticket.user_id.as_str())
            .or(self.raw.as_ref().map(|slot| slot.value.user_id.as_str()))
    }

    /// The one owner check of the session cache (R-SEC-3): every access of every sub-cache goes
    /// through it.
    fn check_owner(&self, user_id: &str, detail: &str) -> Result<(), VariantFilterError> {
        if self.owner().is_some_and(|owner| owner != user_id) {
            return Err(VariantFilterError::OwnerMismatch { detail: detail.to_owned() });
        }
        Ok(())
    }

    fn touch(&mut self, now: Instant) {
        self.last_accessed = now;
    }

    /// Clears `raw` and everything that depends on it: a sub-cache is meaningless without the
    /// dataset it was built from (R-CACHE-3).
    fn clear_raw(&mut self) {
        self.raw = None;
        self.filtered = None;
        self.table_view = None;
        self.state = None;
    }

    /// The size of a sub-cache with a memory budget.
    fn bytes_of(&self, kind: Budgeted) -> usize {
        match kind {
            Budgeted::Filtered => self.filtered.as_ref().map_or(0, |slot| slot.bytes),
            Budgeted::TableView => self.table_view.as_ref().map_or(0, |slot| slot.bytes),
        }
    }

    /// When a sub-cache with a memory budget was last read or written, `None` if it is empty.
    fn accessed_at(&self, kind: Budgeted) -> Option<Instant> {
        match kind {
            Budgeted::Filtered => self.filtered.as_ref().map(|slot| slot.last_accessed),
            Budgeted::TableView => self.table_view.as_ref().map(|slot| slot.last_accessed),
        }
    }

    fn clear_budgeted(&mut self, kind: Budgeted) {
        match kind {
            Budgeted::Filtered => self.filtered = None,
            Budgeted::TableView => self.table_view = None,
        }
    }

    /// The generation of the dataset in `raw`, `None` when there is none.
    fn raw_generation(&self) -> Option<u64> {
        self.raw.as_ref().map(|slot| slot.value.generation)
    }
}

/// The sub-caches that have a memory budget over all sessions.
#[derive(Debug, Clone, Copy)]
enum Budgeted {
    Filtered,
    TableView,
}

#[derive(Debug)]
struct Core {
    sessions: Mutex<HashMap<String, SessionEntry>>,
    policy: SessionCachePolicy,
}

/// The session cache of one plugin instance.
#[derive(Debug, Clone)]
pub struct SessionCache {
    core: Arc<Core>,
}

impl Default for SessionCache {
    fn default() -> Self {
        Self::with_policy(SessionCachePolicy::default())
    }
}

impl SessionCache {
    pub fn with_policy(policy: SessionCachePolicy) -> Self {
        Self { core: Arc::new(Core { sessions: Mutex::new(HashMap::new()), policy }) }
    }

    /// The access to the loaded dataset of the sessions.
    pub fn raw(&self) -> RawCache {
        RawCache::new(Arc::clone(&self.core))
    }

    /// The access to the filtered results of the sessions.
    pub fn filtered(&self) -> FilteredCache {
        FilteredCache::new(Arc::clone(&self.core))
    }

    /// The access to the table views of the sessions.
    pub fn table_view(&self) -> TableViewCache {
        TableViewCache::new(Arc::clone(&self.core))
    }

    /// The access to the small facts about the sessions (patients, warnings, applied filter).
    pub fn state(&self) -> StateCache {
        StateCache::new(Arc::clone(&self.core))
    }

    /// Removes the whole entry of a session.
    pub fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        self.core.lock()?.remove(session_key);
        Ok(())
    }

    /// Removes every entry of this cache instance.
    pub fn clear_all(&self) -> Result<(), VariantFilterError> {
        self.core.lock()?.clear();
        Ok(())
    }
}

impl Core {
    fn lock(&self) -> Result<MutexGuard<'_, HashMap<String, SessionEntry>>, VariantFilterError> {
        self.lock_for(|| VariantFilterError::SnvCacheFailed {
            detail: "session cache lock is poisoned".to_owned(),
        })
    }

    /// Like [`Self::lock`]; a poisoned lock is reported with the error of the access that asked
    /// (the error codes of the endpoints stay what they were).
    fn lock_for(
        &self,
        poisoned: fn() -> VariantFilterError
    ) -> Result<MutexGuard<'_, HashMap<String, SessionEntry>>, VariantFilterError> {
        self.sessions.lock().map_err(|_| poisoned())
    }

    /// The idle time after which `raw` is cleared on its own; `None` while it follows the
    /// session timer.
    fn raw_ttl(&self) -> Option<Duration> {
        Self::own_ttl(self.policy.raw)
    }

    fn filtered_ttl(&self) -> Option<Duration> {
        Self::own_ttl(self.policy.filtered)
    }

    fn table_view_ttl(&self) -> Option<Duration> {
        Self::own_ttl(self.policy.table_view)
    }

    fn state_ttl(&self) -> Option<Duration> {
        Self::own_ttl(self.policy.state)
    }

    fn own_ttl(timer: CacheTimer) -> Option<Duration> {
        match timer {
            CacheTimer::FollowSession => None,
            CacheTimer::Own(ttl) => Some(ttl),
        }
    }

    /// Applies the timers: dead tickets are dropped, an expired sub-cache is cleared, an expired
    /// session without a live load is removed. Every access starts with this.
    fn prune(&self, sessions: &mut HashMap<String, SessionEntry>, now: Instant) {
        let session_ttl = self.policy.session_ttl;
        let raw_ttl = self.raw_ttl();
        let filtered_ttl = self.filtered_ttl();
        let table_view_ttl = self.table_view_ttl();
        let state_ttl = self.state_ttl();
        sessions.retain(|_, entry| {
            if
                entry.active_ticket
                    .as_ref()
                    .is_some_and(|(_, started)| now.duration_since(*started) > session_ttl)
            {
                entry.active_ticket = None;
            }
            if
                let (Some(ttl), Some(slot)) = (raw_ttl, entry.raw.as_ref()) &&
                now.duration_since(slot.last_accessed) > ttl
            {
                entry.clear_raw();
            }
            if
                let (Some(ttl), Some(slot)) = (filtered_ttl, entry.filtered.as_ref()) &&
                now.duration_since(slot.last_accessed) > ttl
            {
                entry.filtered = None;
            }
            if
                let (Some(ttl), Some(slot)) = (table_view_ttl, entry.table_view.as_ref()) &&
                now.duration_since(slot.last_accessed) > ttl
            {
                entry.table_view = None;
            }
            if
                let (Some(ttl), Some(slot)) = (state_ttl, entry.state.as_ref()) &&
                now.duration_since(slot.last_accessed) > ttl
            {
                entry.state = None;
            }
            entry.active_ticket.is_some() ||
                now.duration_since(entry.last_accessed) <= session_ttl
        });
    }

    fn max_bytes(&self, kind: Budgeted) -> usize {
        match kind {
            Budgeted::Filtered => self.policy.filtered_max_bytes,
            Budgeted::TableView => self.policy.table_view_max_bytes,
        }
    }

    /// Clears the values of a sub-cache, least recently used first, until `required` more bytes
    /// fit into its memory budget. `false` when they do not fit even when it is empty.
    fn make_room(
        &self,
        sessions: &mut HashMap<String, SessionEntry>,
        kind: Budgeted,
        required: usize
    ) -> bool {
        let max_bytes = self.max_bytes(kind);
        loop {
            let total: usize = sessions
                .values()
                .map(|entry| entry.bytes_of(kind))
                .sum();
            if total.saturating_add(required) <= max_bytes {
                return true;
            }
            let candidate = sessions
                .iter()
                .filter_map(|(key, entry)| entry.accessed_at(kind).map(|at| (key, at)))
                .min_by_key(|(_, at)| *at)
                .map(|(key, _)| key.clone());
            let Some(candidate) = candidate else {
                return false;
            };
            if let Some(entry) = sessions.get_mut(&candidate) {
                entry.clear_budgeted(kind);
            }
        }
    }

    /// Makes room for one more session by removing the least recently used session that has no
    /// load in progress. `false` when every session is loading.
    fn evict_until_room(
        &self,
        sessions: &mut HashMap<String, SessionEntry>,
        protected_session: Option<&str>
    ) -> bool {
        loop {
            if sessions.len() < self.policy.max_sessions {
                return true;
            }
            let candidate = sessions
                .iter()
                .filter(|(key, entry)| {
                    entry.active_ticket.is_none() &&
                        protected_session.is_none_or(|protected| key.as_str() != protected)
                })
                .min_by_key(|(_, entry)| entry.last_accessed)
                .map(|(key, _)| key.clone());
            let Some(candidate) = candidate else {
                return false;
            };
            sessions.remove(&candidate);
        }
    }
}
