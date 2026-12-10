//! The `state` access of the session cache: the small facts about a session (R-CACHE-6) — the
//! patients and warnings of the load and the applied filter. It is written together with `raw`,
//! cleared with `raw`, checked for its owner, and renewed by a read.
use std::{ thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        filtered_cache::{ FilteredResultCacheStore, FilteredResultEntry, now },
        session_cache::{ FilteredCache, RawCache, SessionCache, StateCache },
        state_cache::StateCacheStore,
    },
    Domain::{
        SnvDataset,
        SnvFilter::{ AppliedFilter, FilterSettings },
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
    let analysis_id = Uuid::from_u128(seed + 1000);
    LoadFacts {
        patients: vec![AnalysisSelection { patient_id, analysis_id }],
        warnings: vec![SnvLoadWarning {
            code: SnvLoadWarningCode::GeneralAnnotationMismatch,
            patient_id: Some(patient_id),
            analysis_id: Some(analysis_id),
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

// --- the applied filter: written together with the filtered result (R-CACHE-6) ---

fn applied(kept: usize) -> AppliedFilter {
    AppliedFilter {
        settings: FilterSettings::default(),
        kept_variant_count: kept,
        applied_at: now(),
    }
}

fn result(session: &str, user: &str, generation: u64, ids: u128) -> FilteredResultEntry {
    FilteredResultEntry {
        session_key: session.to_owned(),
        user_id: user.to_owned(),
        raw_load_generation: generation,
        settings_fingerprint: "fingerprint".to_owned(),
        occurrence_ids: (1..=ids).map(Uuid::from_u128).collect(),
        kept_variant_count: ids as usize,
        created_at: now(),
    }
}

fn all_caches(policy: SessionCachePolicy) -> (RawCache, FilteredCache, StateCache) {
    let cache = SessionCache::with_policy(policy);
    (cache.raw(), cache.filtered(), cache.state())
}

fn default_policy() -> SessionCachePolicy {
    SessionCachePolicy::new(Duration::from_secs(60), 16)
}

#[test]
fn a_filter_run_writes_the_result_and_the_applied_filter_together() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    let filter = applied(3);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), filter.clone()).unwrap();

    let entry = filtered.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(entry.kept_variant_count, 3);
    let current = state.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(current.filter, Some(filter));
    assert_eq!(current.facts, facts(1), "the facts of the load stay");
}

#[test]
fn a_second_filter_run_replaces_the_applied_filter() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), applied(3)).unwrap();
    let second = applied(2);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 2), second.clone()).unwrap();
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().filter, Some(second));
}

#[test]
fn a_write_for_another_generation_is_dropped_and_changes_neither() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    let first = applied(3);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), first.clone()).unwrap();
    load(&raw, "session-a", "user-a", facts(2));
    filtered.publish_with_applied(result("session-a", "user-a", 2, 3), first.clone()).unwrap();

    // A slow filter run of the first dataset finishes after the second load.
    filtered.publish_with_applied(result("session-a", "user-a", 1, 9), applied(9)).unwrap();

    assert!(filtered.current_for_generation("session-a", "user-a", 1).unwrap().is_none());
    assert_eq!(filtered.current("session-a", "user-a").unwrap().unwrap().kept_variant_count, 3);
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().filter, Some(first));
}

#[test]
fn a_write_without_a_session_is_dropped() {
    let (_raw, filtered, state) = all_caches(default_policy());
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), applied(3)).unwrap();
    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
    assert!(state.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn an_entry_that_is_too_large_leaves_the_result_and_the_filter_unchanged() {
    let policy = default_policy().with_filtered(CacheTimer::FollowSession, 4 * 1024);
    let (raw, filtered, state) = all_caches(policy);
    load(&raw, "session-a", "user-a", facts(1));
    let first = applied(1);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 1), first.clone()).unwrap();

    let error = filtered
        .publish_with_applied(result("session-a", "user-a", 1, 10_000), applied(10_000))
        .unwrap_err();

    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }));
    assert_eq!(filtered.current("session-a", "user-a").unwrap().unwrap().kept_variant_count, 1);
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().filter, Some(first));
}

#[test]
fn another_owner_leaves_the_result_and_the_filter_unchanged() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    let first = applied(1);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 1), first.clone()).unwrap();

    let error = filtered
        .publish_with_applied(result("session-a", "intruder", 1, 5), applied(5))
        .unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }));
    assert_eq!(filtered.current("session-a", "user-a").unwrap().unwrap().kept_variant_count, 1);
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().filter, Some(first));
}

#[test]
fn the_reset_sets_the_applied_filter_to_none_and_keeps_the_facts() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), applied(3)).unwrap();

    state.clear_applied_filter("session-a", "user-a").unwrap();

    let current = state.current("session-a", "user-a").unwrap().unwrap();
    assert!(current.filter.is_none());
    assert_eq!(current.facts, facts(1));
}

#[test]
fn the_reset_is_checked_for_its_owner_and_harmless_without_a_session() {
    let (raw, filtered, state) = all_caches(default_policy());
    state.clear_applied_filter("nobody", "user-a").unwrap();
    load(&raw, "session-a", "user-a", facts(1));
    let filter = applied(3);
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), filter.clone()).unwrap();

    let error = state.clear_applied_filter("session-a", "intruder").unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }));
    assert_eq!(state.current("session-a", "user-a").unwrap().unwrap().filter, Some(filter));
}

#[test]
fn a_new_load_resets_the_applied_filter() {
    let (raw, filtered, state) = all_caches(default_policy());
    load(&raw, "session-a", "user-a", facts(1));
    filtered.publish_with_applied(result("session-a", "user-a", 1, 3), applied(3)).unwrap();

    load(&raw, "session-a", "user-a", facts(2));

    assert!(state.current("session-a", "user-a").unwrap().unwrap().filter.is_none());
    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

// --- the snapshot of the state endpoint (`STORY-007`, `TASK-039`) ---

#[test]
fn a_session_without_entry_is_not_loading_and_not_loaded() {
    let (_cache, _raw, state) = default_caches();
    let snapshot = state.snapshot("unknown", "user-a").unwrap();
    assert!(!snapshot.loading);
    assert!(snapshot.loaded.is_none());
}

#[test]
fn a_first_load_in_progress_is_loading_without_a_dataset() {
    let (_cache, raw, state) = default_caches();
    raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let snapshot = state.snapshot("session-a", "user-a").unwrap();
    assert!(snapshot.loading);
    assert!(snapshot.loaded.is_none());
}

#[test]
fn a_finished_load_is_not_loading_and_brings_dataset_and_state_together() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    let snapshot = state.snapshot("session-a", "user-a").unwrap();
    assert!(!snapshot.loading);
    let loaded = snapshot.loaded.expect("loaded");
    assert_eq!(loaded.state.facts, facts(1));
    assert_eq!(loaded.raw.generation, 1);
}

#[test]
fn a_reload_in_progress_is_loading_and_keeps_the_old_dataset_visible() {
    let (_cache, raw, state) = default_caches();
    load(&raw, "session-a", "user-a", facts(1));
    raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let snapshot = state.snapshot("session-a", "user-a").unwrap();
    assert!(snapshot.loading);
    assert!(snapshot.loaded.is_some());
}

#[test]
fn an_aborted_load_is_not_loading() {
    let (_cache, raw, state) = default_caches();
    let ticket = raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    raw.abort_load(&ticket).unwrap();
    assert!(!state.snapshot("session-a", "user-a").unwrap().loading);
}

#[test]
fn a_ticket_older_than_the_session_timer_is_dead_and_not_reported_as_loading() {
    let (_cache, raw, state) = caches(SessionCachePolicy::new(Duration::from_millis(40), 16));
    raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    assert!(state.snapshot("session-a", "user-a").unwrap().loading);
    thread::sleep(Duration::from_millis(80));
    assert!(!state.snapshot("session-a", "user-a").unwrap().loading);
}

#[test]
fn the_snapshot_of_a_session_of_another_user_is_an_owner_mismatch_for_both_cases() {
    let (_cache, raw, state) = default_caches();
    raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    assert!(matches!(state.snapshot("session-a", "user-b"), Err(VariantFilterError::OwnerMismatch { .. })));
    load(&raw, "session-b", "user-a", facts(2));
    assert!(matches!(state.snapshot("session-b", "user-b"), Err(VariantFilterError::OwnerMismatch { .. })));
}

#[test]
fn an_expired_session_is_nothing_loaded() {
    let (_cache, raw, state) = caches(SessionCachePolicy::new(Duration::from_millis(30), 16));
    load(&raw, "session-a", "user-a", facts(1));
    thread::sleep(Duration::from_millis(70));
    let snapshot = state.snapshot("session-a", "user-a").unwrap();
    assert!(!snapshot.loading);
    assert!(snapshot.loaded.is_none());
}

#[test]
fn reading_the_snapshot_renews_the_session_timer() {
    let (_cache, raw, state) = caches(SessionCachePolicy::new(Duration::from_millis(120), 16));
    load(&raw, "session-a", "user-a", facts(1));
    for _ in 0..4 {
        thread::sleep(Duration::from_millis(60));
        assert!(state.snapshot("session-a", "user-a").unwrap().loaded.is_some());
    }
}
