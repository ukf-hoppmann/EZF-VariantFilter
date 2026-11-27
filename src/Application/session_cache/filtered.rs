//! The `filtered` access of the session cache: the filtered result of a session (R-CACHE-6).
//!
//! The result lives only with the dataset it was built from: a write that carries another
//! generation than the current `raw` is dropped, and replacing or clearing `raw` clears the
//! result with it (R-CACHE-3). The estimated size of all results is bounded by a memory budget;
//! when it is exceeded the results of the least recently used other sessions are cleared.
use super::{ Core, Slot };
use crate::{
    Application::filtered_cache::{ FilteredResultCacheStore, FilteredResultEntry },
    Domain::VariantFilterError,
};
use std::{ sync::Arc, time::Instant };

#[derive(Debug, Clone)]
pub struct FilteredCache {
    core: Arc<Core>,
}

impl FilteredCache {
    pub(super) fn new(core: Arc<Core>) -> Self {
        Self { core }
    }

    fn lock(
        &self
    ) -> Result<
        std::sync::MutexGuard<'_, std::collections::HashMap<String, super::SessionEntry>>,
        VariantFilterError
    > {
        self.core.lock_for(poisoned)
    }
}

fn poisoned() -> VariantFilterError {
    VariantFilterError::FilteredCacheFailed {
        detail: "session cache lock is poisoned".to_owned(),
    }
}

fn capacity_exhausted() -> VariantFilterError {
    VariantFilterError::CacheCapacity {
        detail: "filtered result cache capacity is exhausted".to_owned(),
    }
}

fn entry_too_large() -> VariantFilterError {
    VariantFilterError::CacheCapacity {
        detail: "filtered result cache entry exceeds the configured memory budget".to_owned(),
    }
}

fn owner_mismatch() -> VariantFilterError {
    VariantFilterError::OwnerMismatch {
        detail: "filtered result cache session owner does not match authenticated user".to_owned(),
    }
}

impl FilteredResultCacheStore for FilteredCache {
    fn publish(&self, entry: FilteredResultEntry) -> Result<(), VariantFilterError> {
        let bytes = entry.estimated_bytes();
        let max_bytes = self.core.policy.filtered_max_bytes;
        if bytes > max_bytes {
            return Err(entry_too_large());
        }

        let mut sessions = self.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);

        // A result of a session that is gone, or of another dataset than the current one, is
        // dropped: whoever asks next gets "not found" and builds it again.
        let Some(session) = sessions.get(&entry.session_key) else {
            return Ok(());
        };
        if session.owner().is_some_and(|owner| owner != entry.user_id) {
            return Err(owner_mismatch());
        }
        if session.raw_generation() != Some(entry.raw_load_generation) {
            return Ok(());
        }

        // The result of this session is replaced, so its size does not count against the budget.
        if let Some(session) = sessions.get_mut(&entry.session_key) {
            session.filtered = None;
        }
        loop {
            let total: usize = sessions
                .values()
                .filter_map(|session| session.filtered.as_ref())
                .map(|slot| slot.bytes)
                .sum();
            if total.saturating_add(bytes) <= max_bytes {
                break;
            }
            let candidate = sessions
                .iter()
                .filter(|(_, session)| session.filtered.is_some())
                .min_by_key(|(_, session)| {
                    session.filtered.as_ref().map(|slot| slot.last_accessed)
                })
                .map(|(key, _)| key.clone());
            let Some(candidate) = candidate else {
                return Err(capacity_exhausted());
            };
            if let Some(session) = sessions.get_mut(&candidate) {
                session.filtered = None;
            }
        }

        if let Some(session) = sessions.get_mut(&entry.session_key) {
            session.filtered = Some(Slot::sized(entry, bytes));
            session.touch(now);
        }
        Ok(())
    }

    fn current(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<Option<FilteredResultEntry>, VariantFilterError> {
        let mut sessions = self.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        if session.owner().is_some_and(|owner| owner != user_id) {
            return Err(owner_mismatch());
        }
        session.touch(now);
        Ok(
            session.filtered.as_mut().map(|slot| {
                slot.last_accessed = now;
                slot.value.clone()
            })
        )
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        if let Some(session) = self.lock()?.get_mut(session_key) {
            session.filtered = None;
        }
        Ok(())
    }
}
