//! The `raw` access of the session cache: the loaded dataset of a session (R-CACHE-6).
//!
//! The load protocol is the ticket pattern of R-CONC-2: `begin_load` hands out a ticket, `publish`
//! replaces the dataset if the ticket is still the latest one, `abort_load` gives it up.
use super::{ Core, SessionEntry, Slot };
use crate::{
    Application::{
        cache::{ EXPECTED_MAX_VARIANTS, SnvCacheEntry, SnvCacheStore },
        state_cache::StateEntry,
    },
    Domain::{
        SnvDataset,
        SnvLoad::{ LoadFacts, SnvLoadTicket },
        SnvLookups,
        VariantFilterError,
    },
};
use chrono::Utc;
use std::{ sync::Arc, time::Instant };
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RawCache {
    core: Arc<Core>,
}

impl RawCache {
    pub(super) fn new(core: Arc<Core>) -> Self {
        Self { core }
    }
}

fn capacity_exhausted() -> VariantFilterError {
    VariantFilterError::CacheCapacity {
        detail: "SNV cache capacity is exhausted by active sessions or entries".to_owned(),
    }
}

fn unknown_ticket() -> VariantFilterError {
    VariantFilterError::LoadFailed { detail: "SNV load ticket is unknown".to_owned() }
}

fn stale_ticket() -> VariantFilterError {
    VariantFilterError::LoadFailed { detail: "SNV load ticket is stale".to_owned() }
}

fn ticket_for(
    entry: &mut SessionEntry,
    session_key: &str,
    user_id: &str,
    patient_ids: Vec<Uuid>,
    now: Instant
) -> SnvLoadTicket {
    entry.touch(now);
    entry.latest_attempt = entry.latest_attempt.saturating_add(1);
    let ticket = SnvLoadTicket {
        session_key: session_key.to_owned(),
        user_id: user_id.to_owned(),
        patient_ids,
        load_id: Uuid::new_v4(),
        attempt: entry.latest_attempt,
    };
    entry.active_ticket = Some((ticket.clone(), now));
    ticket
}

impl SnvCacheStore for RawCache {
    fn begin_load(
        &self,
        session_key: &str,
        user_id: &str,
        patient_ids: Vec<Uuid>
    ) -> Result<SnvLoadTicket, VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);

        if let Some(entry) = sessions.get_mut(session_key) {
            entry.check_owner(user_id, "SNV cache session is owned by another user")?;
            return Ok(ticket_for(entry, session_key, user_id, patient_ids, now));
        }

        if
            sessions.len() >= self.core.policy.max_sessions &&
            !self.core.evict_until_room(&mut sessions, Some(session_key))
        {
            return Err(capacity_exhausted());
        }

        let mut entry = SessionEntry::new();
        let ticket = ticket_for(&mut entry, session_key, user_id, patient_ids, now);
        sessions.insert(session_key.to_owned(), entry);
        Ok(ticket)
    }

    fn publish(
        &self,
        ticket: SnvLoadTicket,
        patient_ids: Vec<Uuid>,
        dataset: SnvDataset,
        lookups: SnvLookups,
        facts: LoadFacts
    ) -> Result<SnvCacheEntry, VariantFilterError> {
        let (entry, session_count) = {
            let mut sessions = self.core.lock()?;
            let now = Instant::now();
            self.core.prune(&mut sessions, now);
            let session = sessions.get_mut(&ticket.session_key).ok_or_else(unknown_ticket)?;
            let Some((active, _)) = session.active_ticket.as_ref() else {
                return if ticket.attempt < session.latest_attempt {
                    Err(stale_ticket())
                } else {
                    Err(unknown_ticket())
                };
            };
            if active.user_id != ticket.user_id || active.session_key != ticket.session_key {
                return Err(VariantFilterError::OwnerMismatch {
                    detail: "SNV load ticket does not match its session owner".to_owned(),
                });
            }
            if active.attempt != ticket.attempt || active.load_id != ticket.load_id {
                return Err(stale_ticket());
            }

            let entry = SnvCacheEntry {
                session_key: ticket.session_key.clone(),
                user_id: ticket.user_id,
                load_id: ticket.load_id,
                generation: session.generation.saturating_add(1),
                patient_ids,
                dataset: Arc::new(dataset),
                lookups: Arc::new(lookups),
                created_at: Utc::now().naive_utc(),
            };
            session.generation = entry.generation;
            // A new dataset makes everything built from the old one meaningless.
            session.clear_raw();
            session.raw = Some(Slot::new(entry.clone()));
            // The facts of the load belong to the dataset: written in the same step (R-CACHE-6).
            session.state = Some(Slot::new(StateEntry { facts, filter: None }));
            session.active_ticket = None;
            session.touch(now);
            (entry, sessions.len())
        };

        // Logged after the lock is released (R-CONC-1); counts only, no patient or variant data.
        let variants = entry.dataset.raw_data.simple_variants.len();
        log::info!(
            target: "VariantFilter",
            "SNV dataset published: {variants} variants, {session_count} cached sessions"
        );
        if variants > EXPECTED_MAX_VARIANTS {
            log::warn!(
                target: "VariantFilter",
                "SNV dataset has {variants} variants, more than the expected {EXPECTED_MAX_VARIANTS}; the cache has no byte budget, memory use may be high"
            );
        }

        Ok(entry)
    }

    fn abort_load(&self, ticket: &SnvLoadTicket) -> Result<(), VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let session = sessions.get_mut(&ticket.session_key).ok_or_else(unknown_ticket)?;
        if
            session.active_ticket
                .as_ref()
                .is_some_and(|(active, _)| {
                    active.load_id == ticket.load_id && active.attempt == ticket.attempt
                })
        {
            session.active_ticket = None;
            session.touch(now);
        }
        Ok(())
    }

    fn current(&self, session_key: &str) -> Result<Option<SnvCacheEntry>, VariantFilterError> {
        let mut sessions = self.core.lock()?;
        let now = Instant::now();
        self.core.prune(&mut sessions, now);
        let Some(session) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        session.touch(now);
        Ok(
            session.raw.as_mut().map(|slot| {
                slot.last_accessed = now;
                slot.value.clone()
            })
        )
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        if let Some(session) = self.core.lock()?.get_mut(session_key) {
            session.clear_raw();
        }
        Ok(())
    }
}
