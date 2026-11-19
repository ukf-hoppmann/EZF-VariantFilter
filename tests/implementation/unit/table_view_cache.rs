//! The table view cache (`TASK-010`): one view of ordered ids per session, replaced by every new
//! table query; valid only for the load generation, the filtered result, and the table query it
//! was built from; owner checks and bounds like the filtered-result cache.
use std::{ sync::Arc, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache_policy::CachePolicy,
        filtered_cache::now,
        table_view_cache::{ InMemoryTableViewCache, TableViewCacheStore, TableViewEntry },
    },
    Domain::VariantFilterError,
};

fn entry(session_key: &str, user_id: &str, query: &str, count: u128) -> TableViewEntry {
    TableViewEntry {
        session_key: session_key.to_owned(),
        user_id: user_id.to_owned(),
        raw_load_generation: 7,
        filtered_fingerprint: "filter".to_owned(),
        query_fingerprint: query.to_owned(),
        occurrence_ids: Arc::new((1..=count).map(Uuid::from_u128).collect()),
        created_at: now(),
    }
}

fn find(cache: &InMemoryTableViewCache, query: &str) -> Option<TableViewEntry> {
    cache.current_matching("session", "user", 7, "filter", query).expect("the cache is readable")
}

#[test]
fn a_view_is_found_for_the_same_generation_filter_and_query() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 3)).unwrap();
    let found = find(&cache, "query").expect("the view is there");
    assert_eq!(found.occurrence_ids.len(), 3);
}

#[test]
fn a_view_of_another_generation_filter_or_query_counts_as_not_found() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 3)).unwrap();
    assert!(find(&cache, "other query").is_none());
    assert!(cache.current_matching("session", "user", 8, "filter", "query").unwrap().is_none());
    assert!(cache.current_matching("session", "user", 7, "other filter", "query").unwrap().is_none());
    assert!(cache.current_matching("unknown", "user", 7, "filter", "query").unwrap().is_none());
}

#[test]
fn a_new_view_replaces_the_old_one_and_they_never_stack() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "first", 3)).unwrap();
    cache.publish(entry("session", "user", "second", 5)).unwrap();
    assert!(find(&cache, "first").is_none());
    assert_eq!(find(&cache, "second").expect("the new view").occurrence_ids.len(), 5);
}

#[test]
fn reading_the_view_of_another_user_is_an_owner_mismatch() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 3)).unwrap();
    let error = cache.current_matching("session", "intruder", 7, "filter", "query").unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "{error:?}");
}

#[test]
fn publishing_over_the_view_of_another_user_does_not_hand_it_over() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 3)).unwrap();
    let error = cache.publish(entry("session", "intruder", "query", 3)).unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "{error:?}");
    assert!(find(&cache, "query").is_some(), "the view of the owner is still there");
}

#[test]
fn clear_removes_the_view_of_one_session_and_clear_all_every_view() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 1)).unwrap();
    cache.publish(entry("other", "user", "query", 1)).unwrap();
    cache.clear("session").unwrap();
    assert!(find(&cache, "query").is_none());
    assert!(cache.current_matching("other", "user", 7, "filter", "query").unwrap().is_some());
    cache.clear_all().unwrap();
    assert!(cache.current_matching("other", "user", 7, "filter", "query").unwrap().is_none());
}

#[test]
fn an_idle_view_expires_and_reading_it_refreshes_the_idle_time() {
    let cache = InMemoryTableViewCache::with_policy(CachePolicy::new(Duration::from_millis(40), 16, 1024 * 1024));
    cache.publish(entry("session", "user", "query", 1)).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    assert!(find(&cache, "query").is_some());
    std::thread::sleep(Duration::from_millis(30));
    assert!(find(&cache, "query").is_some(), "the read refreshed the idle time");
    std::thread::sleep(Duration::from_millis(80));
    assert!(find(&cache, "query").is_none());
}

#[test]
fn a_view_larger_than_the_budget_is_reported_as_capacity() {
    let cache = InMemoryTableViewCache::with_policy(CachePolicy::new(Duration::from_secs(60), 16, 1));
    let error = cache.publish(entry("session", "user", "query", 1)).unwrap_err();
    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "{error:?}");
}

#[test]
fn the_least_recently_used_session_makes_room_when_all_session_slots_are_taken() {
    let cache = InMemoryTableViewCache::with_policy(CachePolicy::new(Duration::from_secs(60), 2, 1024 * 1024));
    cache.publish(entry("a", "user", "query", 1)).unwrap();
    cache.publish(entry("b", "user", "query", 1)).unwrap();
    assert!(cache.current_matching("a", "user", 7, "filter", "query").unwrap().is_some());
    cache.publish(entry("c", "user", "query", 1)).unwrap();
    assert!(cache.current_matching("a", "user", 7, "filter", "query").unwrap().is_some());
    assert!(cache.current_matching("b", "user", 7, "filter", "query").unwrap().is_none());
    assert!(cache.current_matching("c", "user", 7, "filter", "query").unwrap().is_some());
}

#[test]
fn reading_a_view_shares_the_ids_instead_of_copying_them() {
    let cache = InMemoryTableViewCache::default();
    cache.publish(entry("session", "user", "query", 1000)).unwrap();
    let first = find(&cache, "query").unwrap();
    let second = find(&cache, "query").unwrap();
    assert!(Arc::ptr_eq(&first.occurrence_ids, &second.occurrence_ids));
}
