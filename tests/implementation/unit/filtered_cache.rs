use std::time::Duration;
use VariantFilter::{
    Application::{
        cache_policy::CachePolicy,
        filtered_cache::{
            FilteredResultCacheStore, FilteredResultEntry, InMemoryFilteredResultCache, now,
        },
    },
    Domain::VariantFilterError,
};
use uuid::Uuid;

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

#[test]
fn reading_the_result_of_another_user_is_an_owner_mismatch() {
    let cache = InMemoryFilteredResultCache::default();
    cache.publish(entry("session-a", "user-a")).unwrap();

    let error = cache.current("session-a", "user-b").unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
}

#[test]
fn an_entry_larger_than_the_budget_is_reported_as_capacity() {
    let cache = InMemoryFilteredResultCache::with_policy(
        CachePolicy::new(Duration::from_secs(60), 16, 1)
    );

    let error = cache.publish(entry("session-a", "user-a")).unwrap_err();

    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "unexpected error: {error:?}");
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
fn the_entry_keeps_the_ids_in_their_order() {
    let cache = InMemoryFilteredResultCache::default();
    let mut published = entry_with_ids("session-a", "user-a", 1, 0);
    published.occurrence_ids = vec![Uuid::from_u128(9), Uuid::from_u128(2), Uuid::from_u128(5)];
    published.kept_variant_count = 3;
    cache.publish(published.clone()).unwrap();

    let read = cache.current("session-a", "user-a").unwrap().unwrap();
    assert_eq!(read.occurrence_ids, published.occurrence_ids);
    assert_eq!(read.kept_variant_count, 3);
}

#[test]
fn the_size_of_an_entry_follows_its_number_of_ids() {
    let cache = InMemoryFilteredResultCache::with_policy(
        CachePolicy::new(Duration::from_secs(60), 16, 20_000)
    );

    assert!(cache.publish(entry_with_ids("session-a", "user-a", 1, 10)).is_ok());
    let error = cache.publish(entry_with_ids("session-b", "user-a", 1, 10_000)).unwrap_err();
    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "unexpected error: {error:?}");
}

#[test]
fn a_result_of_the_current_generation_is_found() {
    let cache = InMemoryFilteredResultCache::default();
    cache.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    let found = cache.current_for_generation("session-a", "user-a", 3).unwrap();
    assert_eq!(found.map(|entry| entry.occurrence_ids.len()), Some(2));
}

#[test]
fn a_result_of_another_generation_counts_as_not_found() {
    let cache = InMemoryFilteredResultCache::default();
    cache.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    assert!(cache.current_for_generation("session-a", "user-a", 4).unwrap().is_none());
    assert!(cache.current_for_generation("session-a", "user-a", 2).unwrap().is_none());
}

#[test]
fn the_generation_check_keeps_the_owner_check() {
    let cache = InMemoryFilteredResultCache::default();
    cache.publish(entry_with_ids("session-a", "user-a", 3, 2)).unwrap();

    let error = cache.current_for_generation("session-a", "user-b", 3).unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
}

#[test]
fn a_session_without_a_result_gives_none() {
    let cache = InMemoryFilteredResultCache::default();
    assert!(cache.current_for_generation("session-a", "user-a", 1).unwrap().is_none());
}

#[test]
fn ttl_expires_idle_results() {
    let cache = InMemoryFilteredResultCache::with_policy(CachePolicy::new(Duration::from_millis(5), 16, 1024 * 1024));
    cache.publish(entry("session-1", "user-1")).unwrap();
    std::thread::sleep(Duration::from_millis(15));
    assert_eq!(cache.current("session-1", "user-1").unwrap(), None);
}

#[test]
fn current_refreshes_idle_ttl() {
    let cache = InMemoryFilteredResultCache::with_policy(CachePolicy::new(Duration::from_millis(20), 16, 1024 * 1024));
    cache.publish(entry("session-1", "user-1")).unwrap();
    std::thread::sleep(Duration::from_millis(10));
    assert!(cache.current("session-1", "user-1").unwrap().is_some());
    std::thread::sleep(Duration::from_millis(15));
    assert!(cache.current("session-1", "user-1").unwrap().is_some());
}

#[test]
fn max_sessions_evicts_the_least_recently_used_result() {
    let cache = InMemoryFilteredResultCache::with_policy(CachePolicy::new(Duration::from_secs(60), 2, 1024 * 1024));
    cache.publish(entry("session-a", "user")).unwrap();
    cache.publish(entry("session-b", "user")).unwrap();
    assert!(cache.current("session-a", "user").unwrap().is_some());
    cache.publish(entry("session-c", "user")).unwrap();
    assert!(cache.current("session-a", "user").unwrap().is_some());
    assert!(cache.current("session-b", "user").unwrap().is_none());
    assert!(cache.current("session-c", "user").unwrap().is_some());
}
