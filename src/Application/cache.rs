/// In-memory cache implementation for SNV (Single Nucleotide Variant) dataset loading operations.
///
/// The cache is session based and bounded by an idle TTL and a maximum session count. It has no
/// byte budget (R-CONC-4). Eviction is least-recently-used among inactive sessions; an
/// in-flight load is never evicted.
use crate::{
    Application::cache_policy::SnvCachePolicy,
    Domain::{ SnvDataset, SnvLookups },
    Domain::SnvLoad::{ SnvCacheResponse, SnvLoadStatus, SnvLoadTicket },
    Domain::VariantFilterError,
};
use chrono::{ NaiveDateTime, Utc };
use std::{
    collections::HashMap,
    sync::{ Arc, Mutex, MutexGuard },
    time::{ Duration, Instant },
};
use uuid::Uuid;

/// Datasets are agreed to stay at about this many index variants (R-CONC-4); a larger one is
/// published all the same and only logged with a warning.
pub const EXPECTED_MAX_VARIANTS: usize = 10_000;
pub const DEFAULT_IDLE_TTL: Duration = Duration::from_secs(30 * 60);
pub const DEFAULT_MAX_SESSIONS: usize = 16;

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

fn poisoned() -> VariantFilterError {
    VariantFilterError::SnvCacheFailed { detail: "SNV cache lock is poisoned".to_owned() }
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

pub trait SnvCacheStore: Send + Sync {
    fn begin_load(
        &self,
        session_key: &str,
        user_id: &str,
        patient_ids: Vec<Uuid>
    ) -> Result<SnvLoadTicket, VariantFilterError>;

    fn publish(
        &self,
        ticket: SnvLoadTicket,
        patient_ids: Vec<Uuid>,
        dataset: SnvDataset,
        lookups: SnvLookups
    ) -> Result<SnvCacheEntry, VariantFilterError>;

    fn abort_load(&self, ticket: &SnvLoadTicket) -> Result<(), VariantFilterError>;

    fn current(&self, session_key: &str) -> Result<Option<SnvCacheEntry>, VariantFilterError>;

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError>;
}

#[derive(Debug)]
struct SessionState {
    latest_attempt: u64,
    generation: u64,
    active_ticket: Option<SnvLoadTicket>,
    current: Option<SnvCacheEntry>,
    last_accessed: Instant,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            latest_attempt: 0,
            generation: 0,
            active_ticket: None,
            current: None,
            last_accessed: Instant::now(),
        }
    }
}

#[derive(Debug)]
pub struct InMemorySnvCache {
    sessions: Mutex<HashMap<String, SessionState>>,
    policy: SnvCachePolicy,
}

impl Default for InMemorySnvCache {
    fn default() -> Self {
        Self::with_policy(
            SnvCachePolicy::from_env(
                "VARIANT_FILTER_SNV_CACHE",
                SnvCachePolicy::new(DEFAULT_IDLE_TTL, DEFAULT_MAX_SESSIONS)
            )
        )
    }
}

impl InMemorySnvCache {
    pub fn with_policy(policy: SnvCachePolicy) -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            policy,
        }
    }

    fn lock(&self) -> Result<MutexGuard<'_, HashMap<String, SessionState>>, VariantFilterError> {
        self.sessions.lock().map_err(|_| poisoned())
    }

    /// Removes every session entry owned by this cache instance.
    pub fn clear_all(&self) -> Result<(), VariantFilterError> {
        self.lock()?.clear();
        Ok(())
    }

    fn prune_expired(&self, sessions: &mut HashMap<String, SessionState>, now: Instant) {
        let ttl = self.policy.idle_ttl;
        sessions.retain(|_, state| {
            state.active_ticket.is_some() || now.duration_since(state.last_accessed) <= ttl
        });
    }

    fn evict_until_room(
        &self,
        sessions: &mut HashMap<String, SessionState>,
        protected_session: Option<&str>
    ) -> bool {
        loop {
            if sessions.len() < self.policy.max_sessions {
                return true;
            }

            let candidate = sessions
                .iter()
                .filter(|(key, state)| {
                    state.active_ticket.is_none() &&
                        protected_session.is_none_or(|protected| key.as_str() != protected)
                })
                .min_by_key(|(_, state)| state.last_accessed)
                .map(|(key, _)| key.clone());

            let Some(candidate) = candidate else {
                return false;
            };
            sessions.remove(&candidate);
        }
    }
}

impl SnvCacheStore for InMemorySnvCache {
    fn begin_load(
        &self,
        session_key: &str,
        user_id: &str,
        patient_ids: Vec<Uuid>
    ) -> Result<SnvLoadTicket, VariantFilterError> {
        let mut sessions = self.lock()?;
        self.prune_expired(&mut sessions, Instant::now());

        if let Some(state) = sessions.get_mut(session_key) {
            let owner = state.active_ticket
                .as_ref()
                .map(|active| active.user_id.as_str())
                .or(state.current.as_ref().map(|current| current.user_id.as_str()));
            if owner.is_some_and(|owner| owner != user_id) {
                return Err(VariantFilterError::OwnerMismatch {
                    detail: "SNV cache session is owned by another user".to_owned(),
                });
            }
            state.last_accessed = Instant::now();
            state.latest_attempt = state.latest_attempt.saturating_add(1);
            let ticket = SnvLoadTicket {
                session_key: session_key.to_owned(),
                user_id: user_id.to_owned(),
                patient_ids,
                load_id: Uuid::new_v4(),
                attempt: state.latest_attempt,
            };
            state.active_ticket = Some(ticket.clone());
            return Ok(ticket);
        }

        if sessions.len() >= self.policy.max_sessions {
            if !self.evict_until_room(&mut sessions, Some(session_key)) {
                return Err(capacity_exhausted());
            }
        }

        let mut state = SessionState::default();
        state.latest_attempt = 1;
        state.last_accessed = Instant::now();
        let ticket = SnvLoadTicket {
            session_key: session_key.to_owned(),
            user_id: user_id.to_owned(),
            patient_ids,
            load_id: Uuid::new_v4(),
            attempt: state.latest_attempt,
        };
        state.active_ticket = Some(ticket.clone());
        sessions.insert(session_key.to_owned(), state);
        Ok(ticket)
    }

    fn publish(
        &self,
        ticket: SnvLoadTicket,
        patient_ids: Vec<Uuid>,
        dataset: SnvDataset,
        lookups: SnvLookups
    ) -> Result<SnvCacheEntry, VariantFilterError> {
        let (entry, session_count) = {
            let mut sessions = self.lock()?;
            self.prune_expired(&mut sessions, Instant::now());
            let generation = {
                let state = sessions.get(&ticket.session_key).ok_or_else(unknown_ticket)?;
                let Some(active) = state.active_ticket.as_ref() else {
                    return if ticket.attempt < state.latest_attempt {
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
                state.generation.saturating_add(1)
            };

            let entry = SnvCacheEntry {
                session_key: ticket.session_key.clone(),
                user_id: ticket.user_id,
                load_id: ticket.load_id,
                generation,
                patient_ids,
                dataset: Arc::new(dataset),
                lookups: Arc::new(lookups),
                created_at: Utc::now().naive_utc(),
            };
            let state = sessions.get_mut(&ticket.session_key).ok_or_else(unknown_ticket)?;
            state.generation = entry.generation;
            state.current = Some(entry.clone());
            state.active_ticket = None;
            state.last_accessed = Instant::now();
            (entry, sessions.len())
        };

        // Logged after the lock is released (R-CONC-1); counts only, no patient or variant data.
        let variants = entry.dataset.raw_data.variants.len();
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
        let mut sessions = self.lock()?;
        self.prune_expired(&mut sessions, Instant::now());
        let state = sessions.get_mut(&ticket.session_key).ok_or_else(unknown_ticket)?;
        if
            state.active_ticket
                .as_ref()
                .is_some_and(|active| {
                    active.load_id == ticket.load_id && active.attempt == ticket.attempt
                })
        {
            state.active_ticket = None;
            state.last_accessed = Instant::now();
        }
        Ok(())
    }

    fn current(&self, session_key: &str) -> Result<Option<SnvCacheEntry>, VariantFilterError> {
        let mut sessions = self.lock()?;
        self.prune_expired(&mut sessions, Instant::now());
        let Some(state) = sessions.get_mut(session_key) else {
            return Ok(None);
        };
        state.last_accessed = Instant::now();
        Ok(state.current.clone())
    }

    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        self.lock()?.remove(session_key);
        Ok(())
    }
}

fn serialization_failed(error: serde_json::Error) -> VariantFilterError {
    VariantFilterError::SnvCacheFailed { detail: format!("SNV cache serialization failed: {error}") }
}

/// Converts one cache entry into the shared transport response after enforcing
/// session ownership.
pub fn current_cache_response(
    cache: &dyn SnvCacheStore,
    session_key: &str,
    user_id: &str
) -> Result<Option<SnvCacheResponse>, VariantFilterError> {
    cache
        .current(session_key)?
        .map(|entry| {
            if entry.user_id != user_id {
                return Err(VariantFilterError::OwnerMismatch {
                    detail: "SNV cache session owner does not match authenticated user".to_owned(),
                });
            }
            Ok(SnvCacheResponse {
                status: SnvLoadStatus::Loaded,
                load_id: entry.load_id,
                generation: entry.generation,
                patient_ids: entry.patient_ids,
                created_at: entry.created_at.to_string(),
                raw_data: serde_json
                    ::to_value(&entry.dataset.raw_data)
                    .map_err(serialization_failed)?,
                variant_map: serde_json
                    ::to_value(&entry.dataset.variant_map)
                    .map_err(serialization_failed)?,
            })
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Domain::SnvLoad::SnvLoadTicket;
    use std::thread;

    fn empty_dataset() -> SnvDataset {
        SnvDataset::try_from_raw_data(Default::default()).unwrap()
    }

    fn ticket(cache: &InMemorySnvCache, session: &str, user: &str) -> SnvLoadTicket {
        cache.begin_load(session, user, vec![Uuid::from_u128(1)]).unwrap()
    }

    #[test]
    fn ttl_expires_idle_sessions() {
        let cache = InMemorySnvCache::with_policy(
            SnvCachePolicy::new(Duration::from_millis(5), 16)
        );
        let t = ticket(&cache, "session-a", "user-a");
        cache.publish(t, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();
        thread::sleep(Duration::from_millis(15));
        assert!(cache.current("session-a").unwrap().is_none());
    }

    #[test]
    fn current_refreshes_idle_ttl() {
        let cache = InMemorySnvCache::with_policy(
            SnvCachePolicy::new(Duration::from_millis(20), 16)
        );
        let t = ticket(&cache, "session-a", "user-a");
        cache.publish(t, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();
        thread::sleep(Duration::from_millis(10));
        assert!(cache.current("session-a").unwrap().is_some());
        thread::sleep(Duration::from_millis(15));
        assert!(cache.current("session-a").unwrap().is_some());
    }

    #[test]
    fn max_sessions_evicts_the_least_recently_used_idle_session() {
        let cache = InMemorySnvCache::with_policy(
            SnvCachePolicy::new(Duration::from_secs(60), 2)
        );
        for (session, value) in [
            ("session-a", 1u128),
            ("session-b", 2u128),
        ] {
            let t = ticket(&cache, session, "user");
            cache.publish(t, vec![Uuid::from_u128(value)], empty_dataset(), SnvLookups::default()).unwrap();
        }
        assert!(cache.current("session-a").unwrap().is_some());
        let t = ticket(&cache, "session-c", "user");
        cache.publish(t, vec![Uuid::from_u128(3)], empty_dataset(), SnvLookups::default()).unwrap();
        assert!(cache.current("session-a").unwrap().is_some());
        assert!(cache.current("session-b").unwrap().is_none());
        assert!(cache.current("session-c").unwrap().is_some());
    }

    #[test]
    fn active_sessions_are_not_evicted_when_capacity_is_full() {
        let cache = InMemorySnvCache::with_policy(
            SnvCachePolicy::new(Duration::from_secs(60), 1)
        );
        let _t = ticket(&cache, "session-a", "user");
        assert_eq!(
            cache.begin_load("session-b", "user", vec![]),
            Err(capacity_exhausted())
        );
    }
}
