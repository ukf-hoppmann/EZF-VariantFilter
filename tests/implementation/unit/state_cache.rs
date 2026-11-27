//! The `state` access of the session cache: the small facts about a session (R-CACHE-6) — the
//! patients and warnings of the load and the applied filter. It is written together with `raw`,
//! cleared with `raw`, checked for its owner, and renewed by a read.
use std::{ thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        session_cache::{ RawCache, SessionCache, StateCache },
        state_cache::StateCacheStore,
    },
    Domain::{
        SnvDataset,
        SnvLoad::{ AnalysisSelection, LoadFacts, SnvLoadWarning, SnvLoadWarningCode },
        SnvLookups,
        SnvRawData,
        VariantFilterError,
    },
};

fn empty_dataset() -> SnvDataset {
    SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap()
}

fn facts(seed: u128) -> LoadFacts {
    let patient_id = Uuid::from_u128(seed);
    let analysis_id = Some(Uuid::from_u128(seed + 1000));
    LoadFacts {
        patients: vec![AnalysisSelection { patient_id, analysis_id }],
        warnings: vec![SnvLoadWarning {
            code: SnvLoadWarningCode::TemporaryAnalysisAutoSelection,
            patient_id,
            analysis_id,
            message: format!("warning {seed}"),
        }],
    }
}

fn load(raw: &RawCache, session: &str, user: &str, facts: LoadFacts) {
    let ticket = raw.begin_load(session, user, vec![Uuid::from_u128(1)]).unwrap();
    raw.publish(
        ticket,
        vec![Uuid::from_u128(1)],
        empty_dataset(),
        SnvLookups::default(),
        facts
    ).unwrap();
}

fn caches(policy: SessionCachePolicy) -> (SessionCache, RawCache, StateCache) {
    let cache = SessionCache::with_policy(policy);
    let (raw, state) = (cache.raw(), cache.state());
    (cache, raw, state)
}

fn default_caches() -> (SessionCache, RawCache, StateCache) {
    caches(SessionCachePolicy::new(Duration::from_secs(60), 16))
}

#[test]
fn a_load_publishes_its_facts_with_the_dataset_and_no_filter_yet() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    let entry = state.current("session-a", "user-a").unwrap().expect("state exists after a load");
    assert_eq!(entry.facts, facts(1));
    assert!(entry.filter.is_none());
}

#[test]
fn there_is_no_state_before_a_load() {
    let (_cache, _raw, state) = default_caches();
    assert!(state.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn a_second_load_replaces_the_facts() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    load(&raw, "session-a", "user-a", facts(2));
    let entry = state.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(entry.facts, facts(2));
    assert!(entry.filter.is_none());
}

#[test]
fn a_load_that_is_still_running_leaves_the_state_of_the_old_load() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    let _ticket = raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(2)]).unwrap();
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().facts, facts(1));
}

#[test]
fn clearing_raw_clears_the_state() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    raw.clear("session-a").unwrap();
    assert!(state.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn the_expiry_of_raw_clears_the_state_with_it() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16).with_raw(
        CacheTimer::Own(Duration::from_millis(20))
    );
    let (_cache, raw, state) = caches(policy);
    load(&raw, "session-a", "user-a", facts(1));
    thread::sleep(Duration::from_millis(40));
    assert!(state.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn another_user_gets_an_owner_mismatch() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    let error = state.current("session-a", "user-b").unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }));
}

#[test]
fn another_session_has_its_own_state() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    load(&raw, "session-b", "user-b", facts(2));
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().facts, facts(1));
    assert_eq!(state.current("session-b", "user-b").unwrap().unwrap().facts, facts(2));
}

#[test]
fn a_read_renews_the_session_timer() {
    let (_cache, raw, state) = caches(SessionCachePolicy::new(Duration::from_millis(60), 16));
    load(&raw, "session-a", "user-a", facts(1));
    thread::sleep(Duration::from_millis(40));
    assert!(state.current("session-a", "user-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(40));
    assert!(
        state.current("session-a", "user-a").unwrap().is_some(),
        "the read renewed the session timer"
    );
    thread::sleep(Duration::from_millis(90));
    assert!(state.current("session-a", "user-a").unwrap().is_none());
}
