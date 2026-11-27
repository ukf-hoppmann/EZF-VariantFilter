//! The `filtered` access of the session cache: the filtered result of a session, its owner check,
//! its memory budget, its timers, and its life with the dataset of `raw` (R-CACHE-3, R-CACHE-6).
use VariantFilter::Domain::SnvLoad::LoadFacts;
use std::{ thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        filtered_cache::{ FilteredResultCacheStore, FilteredResultEntry, now },
        session_cache::{ FilteredCache, RawCache, SessionCache },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
};

fn empty_dataset() -> SnvDataset {
    SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap()
}

/// Loads the session `times` times for `user`; the dataset of `raw` then has generation `times`.
fn load(raw: &RawCache, session: &str, user: &str, times: u64) {
    for _ in 0..times {
        let ticket = raw.begin_load(session, user, vec![Uuid::from_u128(1)]).unwrap();
        raw.publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    }
}

fn caches(policy: SessionCachePolicy) -> (SessionCache, RawCache, FilteredCache) {
    let cache = SessionCache::with_policy(policy);
    let (raw, filtered) = (cache.raw(), cache.filtered());
    (cache, raw, filtered)
}

fn default_caches() -> (SessionCache, RawCache, FilteredCache) {
    caches(SessionCachePolicy::new(Duration::from_secs(60), 16))
}

fn entry(session_key: &str, user_id: &str) -> FilteredResultEntry {
    FilteredResultEntry {
        session_key: session_key.to_owned(),
        user_id: user_id.to_owned(),
        raw_load_generation: 1,
        settings_fingerprint: "fingerprint".to_owned(),
        occurrence_ids: Vec::new(),
        kept_variant_count: 0,
        created_at: now(),
    }
}

fn entry_with_ids(session_key: &str, user_id: &str, generation: u64, count: u128) -> FilteredResultEntry {
    FilteredResultEntry {
        raw_load_generation: generation,
        occurrence_ids: (1..=count).map(Uuid::from_u128).collect(),
        kept_variant_count: count as usize,
        ..entry(session_key, user_id)
    }
}

#[test]
fn reading_the_result_of_another_user_is_an_owner_mismatch() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    let error = filtered.current("session-a", "user-b").unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
}

#[test]
fn writing_the_result_of_another_user_is_an_owner_mismatch() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);

    let error = filtered.publish(entry("session-a", "user-b")).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn an_entry_larger_than_the_budget_is_reported_as_capacity() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_filtered(CacheTimer::FollowSession, 1);
    let (_cache, raw, filtered) = caches(policy);
    load(&raw, "session-a", "user-a", 1);

    let error = filtered.publish(entry("session-a", "user-a")).unwrap_err();

    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "unexpected error: {error:?}");
}

#[test]
fn the_entry_keeps_the_ids_in_their_order() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    let mut published = entry_with_ids("session-a", "user-a", 1, 0);
    published.occurrence_ids = vec![Uuid::from_u128(9), Uuid::from_u128(2), Uuid::from_u128(5)];
    published.kept_variant_count = 3;
    filtered.publish(published.clone()).unwrap();

    let read = filtered.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(read.occurrence_ids, published.occurrence_ids);
    assert_eq!(read.kept_variant_count, 3);
}

#[test]
fn the_size_of_an_entry_follows_its_number_of_ids() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_filtered(CacheTimer::FollowSession, 20_000);
    let (_cache, raw, filtered) = caches(policy);
    load(&raw, "session-a", "user-a", 1);
    load(&raw, "session-b", "user-a", 1);

    assert!(filtered.publish(entry_with_ids("session-a", "user-a", 1, 10)).is_ok());
    let error = filtered.publish(entry_with_ids("session-b", "user-a", 1, 10_000)).unwrap_err();
    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "unexpected error: {error:?}");
}

#[test]
fn the_memory_budget_clears_the_result_of_the_least_recently_used_other_session() {
    // One entry with 100 ids is about 3.8 KB with the overhead; the budget holds two of them.
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_filtered(CacheTimer::FollowSession, 8_000);
    let (_cache, raw, filtered) = caches(policy);
    for session in ["session-a", "session-b", "session-c"] {
        load(&raw, session, "user", 1);
    }
    filtered.publish(entry_with_ids("session-a", "user", 1, 100)).unwrap();
    filtered.publish(entry_with_ids("session-b", "user", 1, 100)).unwrap();
    assert!(filtered.current("session-a", "user").unwrap().is_some());

    filtered.publish(entry_with_ids("session-c", "user", 1, 100)).unwrap();

    assert!(filtered.current("session-a", "user").unwrap().is_some());
    assert!(filtered.current("session-b", "user").unwrap().is_none());
    assert!(filtered.current("session-c", "user").unwrap().is_some());
    // Only the result was cleared: the dataset of the evicted session is still loaded.
    assert!(raw.current("session-b").unwrap().is_some());
}

#[test]
fn a_new_result_replaces_the_old_one_of_the_session() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry_with_ids("session-a", "user-a", 1, 2)).unwrap();
    filtered.publish(entry_with_ids("session-a", "user-a", 1, 5)).unwrap();

    let read = filtered.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(read.occurrence_ids.len(), 5);
}

#[test]
fn a_result_of_the_current_generation_is_found() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 3);
    filtered.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    let found = filtered.current_for_generation("session-a", "user-a", 3).unwrap();
    assert_eq!(found.map(|entry| entry.occurrence_ids.len()), Some(2));
}

#[test]
fn a_result_of_another_generation_counts_as_not_found() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 3);
    filtered.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    assert!(filtered.current_for_generation("session-a", "user-a", 4).unwrap().is_none());
    assert!(filtered.current_for_generation("session-a", "user-a", 2).unwrap().is_none());
}

#[test]
fn the_generation_check_keeps_the_owner_check() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 3);
    filtered.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    let error = filtered.current_for_generation("session-a", "user-b", 3).unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
}

#[test]
fn a_session_without_a_result_gives_none() {
    let (_cache, raw, filtered) = default_caches();
    assert!(filtered.current_for_generation("session-a", "user-a", 1).unwrap().is_none());
    load(&raw, "session-a", "user-a", 1);
    assert!(filtered.current_for_generation("session-a", "user-a", 1).unwrap().is_none());
}

#[test]
fn a_result_written_for_another_generation_than_the_current_one_is_dropped() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 2);

    // A filter run that started before the second load and finishes after it.
    filtered.publish(entry_with_ids("session-a", "user-a", 1, 2)).unwrap();

    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn a_result_written_for_a_session_without_a_dataset_is_dropped() {
    let (_cache, _raw, filtered) = default_caches();
    filtered.publish(entry("session-a", "user-a")).unwrap();
    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn a_new_load_clears_the_result() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    load(&raw, "session-a", "user-a", 1);

    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn clearing_raw_clears_the_result() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    raw.clear("session-a").unwrap();

    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}

#[test]
fn clearing_the_result_keeps_the_dataset() {
    let (_cache, raw, filtered) = default_caches();
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    filtered.clear("session-a").unwrap();

    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
    assert!(raw.current("session-a").unwrap().is_some());
}

#[test]
fn the_expiry_of_raw_clears_the_result() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_raw(CacheTimer::Own(Duration::from_millis(30)));
    let (_cache, raw, filtered) = caches(policy);
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    thread::sleep(Duration::from_millis(60));

    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
    assert!(raw.current("session-a").unwrap().is_none());
}

#[test]
fn the_result_with_its_own_timer_expires_alone_and_a_read_renews_it() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_filtered(CacheTimer::Own(Duration::from_millis(60)), 1024 * 1024);
    let (_cache, raw, filtered) = caches(policy);
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    thread::sleep(Duration::from_millis(35));
    assert!(filtered.current("session-a", "user-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(35));
    assert!(filtered.current("session-a", "user-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(90));
    assert_eq!(filtered.current("session-a", "user-a").unwrap(), None);
    assert!(raw.current("session-a").unwrap().is_some(), "the dataset follows the session timer");
}

#[test]
fn a_result_that_follows_the_session_lives_as_long_as_the_session() {
    let (_cache, raw, filtered) = caches(SessionCachePolicy::new(Duration::from_millis(60), 16));
    load(&raw, "session-a", "user-a", 1);
    filtered.publish(entry("session-a", "user-a")).unwrap();

    // A read of the dataset renews the session timer, and with it the result that follows it.
    thread::sleep(Duration::from_millis(35));
    assert!(raw.current("session-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(35));
    assert!(filtered.current("session-a", "user-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(120));
    assert!(filtered.current("session-a", "user-a").unwrap().is_none());
}
