//! The `table_view` access of the session cache (`TASK-010`): one view of ordered ids per session,
//! replaced by every new table query; valid only for the load generation, the filtered result, and
//! the table query it was built from; owner checks, memory budget and timers like the filtered
//! result, and it lives only with the dataset of `raw` (R-CACHE-3, R-CACHE-6).
use VariantFilter::Domain::SnvLoad::LoadFacts;
use std::{ sync::Arc, thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        filtered_cache::now,
        session_cache::{ RawCache, SessionCache, TableViewCache },
        table_view_cache::{ TableViewCacheStore, TableViewEntry },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
};

/// The generation the views of these tests refer to.
const GENERATION: u64 = 7;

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

fn caches(policy: SessionCachePolicy) -> (SessionCache, RawCache, TableViewCache) {
    let cache = SessionCache::with_policy(policy);
    let (raw, views) = (cache.raw(), cache.table_view());
    (cache, raw, views)
}

/// Sessions `session`, `other` and `a`, `b`, `c` are loaded for `user` up to the test generation.
fn ready(policy: SessionCachePolicy) -> (SessionCache, RawCache, TableViewCache) {
    let (cache, raw, views) = caches(policy);
    for session in ["session", "other", "a", "b", "c"] {
        load(&raw, session, "user", GENERATION);
    }
    (cache, raw, views)
}

fn default_policy() -> SessionCachePolicy {
    SessionCachePolicy::new(Duration::from_secs(60), 16)
}

fn entry(session_key: &str, user_id: &str, query: &str, count: u128) -> TableViewEntry {
    TableViewEntry {
        session_key: session_key.to_owned(),
        user_id: user_id.to_owned(),
        raw_load_generation: GENERATION,
        filtered_fingerprint: "filter".to_owned(),
        query_fingerprint: query.to_owned(),
        occurrence_ids: Arc::new((1..=count).map(Uuid::from_u128).collect()),
        created_at: now(),
    }
}

fn find(views: &TableViewCache, query: &str) -> Option<TableViewEntry> {
    views.current_matching("session", "user", GENERATION, "filter", query).expect("the cache is readable")
}

#[test]
fn a_view_is_found_for_the_same_generation_filter_and_query() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();
    let found = find(&views, "query").expect("the view is there");
    assert_eq!(found.occurrence_ids.len(), 3);
}

#[test]
fn a_view_of_another_generation_filter_or_query_counts_as_not_found() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();
    assert!(find(&views, "other query").is_none());
    assert!(views.current_matching("session", "user", 8, "filter", "query").unwrap().is_none());
    assert!(views.current_matching("session", "user", 7, "other filter", "query").unwrap().is_none());
    assert!(views.current_matching("unknown", "user", 7, "filter", "query").unwrap().is_none());
}

#[test]
fn a_new_view_replaces_the_old_one_and_they_never_stack() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "first", 3)).unwrap();
    views.publish(entry("session", "user", "second", 5)).unwrap();
    assert!(find(&views, "first").is_none());
    assert_eq!(find(&views, "second").expect("the new view").occurrence_ids.len(), 5);
}

#[test]
fn reading_the_view_of_another_user_is_an_owner_mismatch() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();
    let error = views.current_matching("session", "intruder", 7, "filter", "query").unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "{error:?}");
}

#[test]
fn publishing_over_the_view_of_another_user_does_not_hand_it_over() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();
    let error = views.publish(entry("session", "intruder", "query", 3)).unwrap_err();
    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "{error:?}");
    assert!(find(&views, "query").is_some(), "the view of the owner is still there");
}

#[test]
fn clear_removes_the_view_of_one_session_and_clearing_the_cache_every_view() {
    let (cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 1)).unwrap();
    views.publish(entry("other", "user", "query", 1)).unwrap();
    views.clear("session").unwrap();
    assert!(find(&views, "query").is_none());
    assert!(views.current_matching("other", "user", 7, "filter", "query").unwrap().is_some());
    cache.clear_all().unwrap();
    assert!(views.current_matching("other", "user", 7, "filter", "query").unwrap().is_none());
}

#[test]
fn an_idle_view_expires_and_reading_it_refreshes_the_idle_time() {
    let policy = default_policy().with_table_view(CacheTimer::Own(Duration::from_millis(40)), 1024 * 1024);
    let (_cache, _raw, views) = ready(policy);
    views.publish(entry("session", "user", "query", 1)).unwrap();
    thread::sleep(Duration::from_millis(20));
    assert!(find(&views, "query").is_some());
    thread::sleep(Duration::from_millis(30));
    assert!(find(&views, "query").is_some(), "the read refreshed the idle time");
    thread::sleep(Duration::from_millis(80));
    assert!(find(&views, "query").is_none());
}

#[test]
fn a_view_that_follows_the_session_lives_as_long_as_the_session() {
    let (_cache, raw, views) = ready(SessionCachePolicy::new(Duration::from_millis(60), 16));
    views.publish(entry("session", "user", "query", 1)).unwrap();
    thread::sleep(Duration::from_millis(35));
    assert!(raw.current("session").unwrap().is_some(), "a read of the dataset renews the session timer");
    thread::sleep(Duration::from_millis(35));
    assert!(find(&views, "query").is_some());
    thread::sleep(Duration::from_millis(120));
    assert!(find(&views, "query").is_none());
}

#[test]
fn a_view_larger_than_the_budget_is_reported_as_capacity() {
    let policy = default_policy().with_table_view(CacheTimer::FollowSession, 1);
    let (_cache, _raw, views) = ready(policy);
    let error = views.publish(entry("session", "user", "query", 1)).unwrap_err();
    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "{error:?}");
}

#[test]
fn the_memory_budget_clears_the_view_of_the_least_recently_used_other_session() {
    // One view of 100 ids is about 3.8 KB with the overhead; the budget holds two of them.
    let policy = default_policy().with_table_view(CacheTimer::FollowSession, 8_000);
    let (_cache, raw, views) = ready(policy);
    views.publish(entry("a", "user", "query", 100)).unwrap();
    views.publish(entry("b", "user", "query", 100)).unwrap();
    assert!(views.current_matching("a", "user", 7, "filter", "query").unwrap().is_some());
    views.publish(entry("c", "user", "query", 100)).unwrap();
    assert!(views.current_matching("a", "user", 7, "filter", "query").unwrap().is_some());
    assert!(views.current_matching("b", "user", 7, "filter", "query").unwrap().is_none());
    assert!(views.current_matching("c", "user", 7, "filter", "query").unwrap().is_some());
    assert!(raw.current("b").unwrap().is_some(), "only the view was cleared");
}

#[test]
fn a_view_written_for_another_generation_than_the_current_one_is_dropped() {
    let (_cache, _raw, views) = ready(default_policy());
    let mut stale = entry("session", "user", "query", 3);
    stale.raw_load_generation = GENERATION - 1;
    views.publish(stale).unwrap();
    assert!(find(&views, "query").is_none());
}

#[test]
fn a_view_written_for_a_session_without_a_dataset_is_dropped() {
    let (_cache, _raw, views) = caches(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();
    assert!(find(&views, "query").is_none());
}

#[test]
fn a_new_load_clears_the_view() {
    let (_cache, raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();

    load(&raw, "session", "user", 1);

    // The view of generation 7 is gone, not only outdated: asking for generation 7 finds nothing.
    assert!(find(&views, "query").is_none());
}

#[test]
fn clearing_raw_clears_the_view() {
    let (_cache, raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 3)).unwrap();

    raw.clear("session").unwrap();

    assert!(find(&views, "query").is_none());
}

#[test]
fn reading_a_view_shares_the_ids_instead_of_copying_them() {
    let (_cache, _raw, views) = ready(default_policy());
    views.publish(entry("session", "user", "query", 1000)).unwrap();
    let first = find(&views, "query").unwrap();
    let second = find(&views, "query").unwrap();
    assert!(Arc::ptr_eq(&first.occurrence_ids, &second.occurrence_ids));
}
