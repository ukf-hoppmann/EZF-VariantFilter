//! The `table_view` access of the session cache: the table view of a session (R-CACHE-6).
//!
//! One view per session, the latest. Like the filtered result it lives only with the dataset it
//! was built from (R-CACHE-3): a write for another generation than the current `raw` is dropped,
//! and replacing or clearing `raw` clears the view. The estimated size of all views is bounded by
//! a memory budget of its own.
use super::{ Budgeted, Core, Slot };
use crate::{
    Application::table_view_cache::{ TableViewCacheStore, TableViewEntry },
    Domain::VariantFilterError,
};
use std::{ sync::Arc, time::Instant };

#[derive(Debug, Clone)]
pub struct TableViewCache {
    core: Arc<Core>,
}

impl TableViewCache {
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

fn owner_mismatch() -> VariantFilterError {
    VariantFilterError::OwnerMismatch {
        detail: "table view cache session owner does not match authenticated user".to_owned(),
    }
}

impl TableViewCacheStore for TableViewCache {
    fn publish(&self, entry: TableViewEntry) -> Result<(), VariantFilterError> {
        let bytes = entry.estimated_bytes();
        if bytes > self.core.max_bytes(Budgeted::TableView) {
            return Err(VariantFilterError::CacheCapacity {
                detail: "table view cache entry exceeds the configured memory budget".to_owned(),
            });
        }

        let mut sessions = self.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);

        // A view of a session that is gone, or of another dataset than the current one, is
        // dropped: whoever asks next gets "not found" and builds it again.
        let Some(session) = sessions.get(&entry.session_key) else {
            return Ok(());
        };
        // A view of another owner under this session key is never handed over or overwritten.
        if session.owner().is_some_and(|owner| owner != entry.user_id) {
            return Err(owner_mismatch());
        }
        if session.raw_generation() != Some(entry.raw_load_generation) {
            return Ok(());
        }

        if let Some(session) = sessions.get_mut(&entry.session_key) {
            session.table_view = None;
        }
        if !self.core.make_room(&mut sessions, Budgeted::TableView, bytes) {
            return Err(VariantFilterError::CacheCapacity {
                detail: "table view cache capacity is exhausted".to_owned(),
            });
        }
        if let Some(session) = sessions.get_mut(&entry.session_key) {
            session.table_view = Some(Slot::sized(entry, bytes));
            session.touch(now);
        }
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
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        if session.owner().is_some_and(|owner| owner != user_id) {
            return Err(owner_mismatch());
        }
        session.touch(now);
        let Some(slot) = session.table_view.as_mut() else {
            return Ok(None);
        };
        let entry = &slot.value;
        if
            entry.raw_load_generation != generation ||
            entry.filtered_fingerprint != filtered_fingerprint ||
            entry.query_fingerprint != query_fingerprint
        {
            return Ok(None);
        }
        slot.last_accessed = now;
        Ok(Some(slot.value.clone()))
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        if let Some(session) = self.lock()?.get_mut(session_key) {
            session.table_view = None;
        }
        Ok(())
    }
}
