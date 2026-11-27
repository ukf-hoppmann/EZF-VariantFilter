//! The `state` access of the session cache: the small facts about a session (R-CACHE-6).
//!
//! `state` is written by the other accesses, in the same step and under the same lock as the
//! sub-cache it belongs to: with `raw` when a load is published, with `filtered` when a filter run
//! is published. It lives only with the dataset it was written for (R-CACHE-3): replacing or
//! clearing `raw` clears it. This access only reads it and resets the applied filter.
use super::Core;
use crate::{
    Application::state_cache::{ LoadedSnapshot, SessionSnapshot, StateCacheStore, StateEntry },
    Domain::VariantFilterError,
};
use std::{ sync::Arc, time::Instant };

#[derive(Debug, Clone)]
pub struct StateCache {
    core: Arc<Core>,
}

impl StateCache {
    pub(super) fn new(core: Arc<Core>) -> Self {
        Self { core }
    }
}

const OWNER_DETAIL: &str = "state cache session owner does not match authenticated user";

impl StateCacheStore for StateCache {
    fn current(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<Option<StateEntry>, VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        session.check_owner(user_id, OWNER_DETAIL)?;
        session.touch(now);
        Ok(
            session.state.as_mut().map(|slot| {
                slot.last_accessed = now;
                slot.value.clone()
            })
        )
    }

    fn snapshot(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<SessionSnapshot, VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(SessionSnapshot { loading: false, loaded: None });
        };
        session.check_owner(user_id, OWNER_DETAIL)?;
        session.touch(now);
        // Prune has dropped a dead ticket, so a ticket that is left is a load in progress.
        let loading = session.active_ticket.is_some();
        let loaded = match (session.raw.as_mut(), session.state.as_mut()) {
            (Some(raw), Some(state)) => {
                raw.last_accessed = now;
                state.last_accessed = now;
                Some(LoadedSnapshot { raw: raw.value.clone(), state: state.value.clone() })
            }
            _ => None,
        };
        Ok(SessionSnapshot { loading, loaded })
    }

    fn clear_applied_filter(
        &self,
        session_key: &str,
        user_id: &str
    ) -> Result<(), VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(());
        };
        session.check_owner(user_id, OWNER_DETAIL)?;
        session.touch(now);
        if let Some(slot) = session.state.as_mut() {
            slot.value.filter = None;
            slot.last_accessed = now;
        }
        Ok(())
    }
}
