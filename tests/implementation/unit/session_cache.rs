//! The session cache (R-CACHE-6): the timers of the session and of its sub-caches, and the dead
//! load ticket. The behavior of the `raw` access itself (tickets, generations, owners, eviction)
//! is covered by `snv_cache.rs` and `snv_cache_sharing.rs`.
use VariantFilter::Domain::SnvLoad::LoadFacts;
use std::{ thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        cache_policy::{ CacheTimer, SessionCachePolicy },
        session_cache::{ RawCache, SessionCache },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
};

fn empty_dataset() -> SnvDataset {
    SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap()
}

fn load(cache: &RawCache, session: &str) {
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    cache
        .publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default())
        .unwrap();
}

fn cache_with(policy: SessionCachePolicy) -> (SessionCache, RawCache) {
    let session_cache = SessionCache::with_policy(policy);
    let raw = session_cache.raw();
    (session_cache, raw)
}

#[test]
fn a_sub_cache_that_follows_the_session_lives_as_long_as_the_session() {
    let (_cache, raw) = cache_with(SessionCachePolicy::new(Duration::from_millis(60), 16));
    load(&raw, "session-a");
    thread::sleep(Duration::from_millis(30));
    assert!(raw.current("session-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(30));
    assert!(raw.current("session-a").unwrap().is_some(), "a read renews the session timer");
    thread::sleep(Duration::from_millis(90));
    assert!(raw.current("session-a").unwrap().is_none());
}

#[test]
fn a_sub_cache_with_its_own_timer_is_cleared_on_its_own() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_raw(CacheTimer::Own(Duration::from_millis(20)));
    let (_cache, raw) = cache_with(policy);
    load(&raw, "session-a");
    thread::sleep(Duration::from_millis(40));
    assert!(raw.current("session-a").unwrap().is_none());
    // The session itself is still there: the owner can load again.
    assert!(raw.begin_load("session-a", "user-a", vec![]).is_ok());
}

#[test]
fn a_read_renews_the_own_timer_of_the_sub_cache() {
    let policy = SessionCachePolicy::new(Duration::from_secs(60), 16)
        .with_raw(CacheTimer::Own(Duration::from_millis(60)));
    let (_cache, raw) = cache_with(policy);
    load(&raw, "session-a");
    thread::sleep(Duration::from_millis(35));
    assert!(raw.current("session-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(35));
    assert!(raw.current("session-a").unwrap().is_some());
}

#[test]
fn an_own_timer_longer_than_the_session_timer_has_no_effect() {
    let policy = SessionCachePolicy::new(Duration::from_millis(20), 16)
        .with_raw(CacheTimer::Own(Duration::from_secs(600)));
    let (_cache, raw) = cache_with(policy);
    load(&raw, "session-a");
    thread::sleep(Duration::from_millis(50));
    assert!(raw.current("session-a").unwrap().is_none());
}

#[test]
fn a_load_ticket_older_than_the_session_timer_is_dead() {
    let (_cache, raw) = cache_with(SessionCachePolicy::new(Duration::from_millis(20), 16));
    let ticket = raw.begin_load("session-a", "user-a", vec![Uuid::from_u128(1)]).unwrap();
    thread::sleep(Duration::from_millis(50));

    let error = raw
        .publish(ticket, vec![], empty_dataset(), SnvLookups::default(), LoadFacts::default())
        .unwrap_err();

    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "unexpected error: {error:?}");
    assert!(raw.current("session-a").unwrap().is_none());
}

#[test]
fn a_dead_ticket_does_not_keep_the_session_at_capacity() {
    let (_cache, raw) = cache_with(SessionCachePolicy::new(Duration::from_millis(20), 1));
    let _dead = raw.begin_load("session-a", "user-a", vec![]).unwrap();
    thread::sleep(Duration::from_millis(50));
    assert!(raw.begin_load("session-b", "user-b", vec![]).is_ok());
}

#[test]
fn a_live_load_keeps_its_session_when_capacity_is_full() {
    let (_cache, raw) = cache_with(SessionCachePolicy::new(Duration::from_secs(60), 1));
    let _live = raw.begin_load("session-a", "user-a", vec![]).unwrap();
    assert!(matches!(
        raw.begin_load("session-b", "user-b", vec![]),
        Err(VariantFilterError::CacheCapacity { .. })
    ));
}

#[test]
fn clearing_a_session_and_clearing_everything_remove_the_entries() {
    let (cache, raw) = cache_with(SessionCachePolicy::new(Duration::from_secs(60), 16));
    load(&raw, "session-a");
    load(&raw, "session-b");
    load(&raw, "session-c");

    cache.clear("session-a").unwrap();
    assert!(raw.current("session-a").unwrap().is_none());
    assert!(raw.current("session-b").unwrap().is_some());

    cache.clear_all().unwrap();
    assert!(raw.current("session-b").unwrap().is_none());
    assert!(raw.current("session-c").unwrap().is_none());
}
