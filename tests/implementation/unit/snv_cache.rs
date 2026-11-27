use VariantFilter::Domain::SnvLoad::LoadFacts;
use std::{ thread, time::Duration };
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        session_cache::{ RawCache, SessionCache },
        cache_policy::SessionCachePolicy,
    },
    Domain::{ SnvDataset, SnvLoad::SnvLoadTicket, SnvLookups, SnvRawData, VariantFilterError },
};
use uuid::Uuid;

fn empty_dataset() -> SnvDataset {
    SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap()
}

fn ticket(cache: &RawCache, session: &str, user: &str) -> SnvLoadTicket {
    cache.begin_load(session, user, vec![Uuid::from_u128(1)]).unwrap()
}

#[test]
fn successful_publications_increment_generation_without_counting_aborted_attempts() {
    let cache = SessionCache::default().raw();
    let session = "session-a";

    let abandoned = cache.begin_load(session, "user-a", vec![]).unwrap();
    cache.abort_load(&abandoned).unwrap();
    assert!(cache.current(session).unwrap().is_none());

    let first = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let first_entry = cache.publish(first, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    assert_eq!(first_entry.generation, 1);

    let second = cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).unwrap();
    let second_entry = cache.publish(second, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    assert_eq!(second_entry.generation, 2);
    assert_eq!(cache.current(session).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn older_parallel_load_cannot_replace_a_newer_publication() {
    let cache = SessionCache::default().raw();
    let session = "session-a";
    let older = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let newer = cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).unwrap();

    let published = cache.publish(newer, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    assert_eq!(published.generation, 1);

    let error = cache.publish(older, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap_err();
    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "unexpected error: {error:?}");
    assert_eq!(cache.current(session).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn cache_is_session_isolated_and_can_be_cleared_on_session_discard() {
    let cache = SessionCache::default().raw();
    let session_a = "session-a";
    let session_b = "session-b";

    let load_a = cache.begin_load(session_a, "same-user", vec![Uuid::from_u128(1)]).unwrap();
    let load_b = cache.begin_load(session_b, "same-user", vec![Uuid::from_u128(2)]).unwrap();
    cache.publish(load_a, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    cache.publish(load_b, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();

    cache.clear(session_a).unwrap();
    assert!(cache.current(session_a).unwrap().is_none());
    assert_eq!(cache.current(session_b).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn a_ticket_of_another_user_cannot_publish_into_the_session() {
    let cache = SessionCache::default().raw();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let mut forged = ticket.clone();
    forged.user_id = "user-b".to_owned();

    let error = cache.publish(forged, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    assert!(cache.current(session).unwrap().is_none());
}

#[test]
fn a_load_under_the_session_of_another_user_is_refused_and_keeps_the_entry() {
    let cache = SessionCache::default().raw();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    cache.publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();

    let error = cache.begin_load(session, "user-b", vec![Uuid::from_u128(2)]).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    let kept = cache.current(session).unwrap().unwrap();
    assert_eq!(kept.user_id, "user-a");
    assert_eq!(kept.patient_ids, vec![Uuid::from_u128(1)]);
}

#[test]
fn a_load_while_another_user_is_loading_in_the_session_is_refused() {
    let cache = SessionCache::default().raw();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();

    let error = cache.begin_load(session, "user-b", vec![Uuid::from_u128(2)]).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    assert!(cache.publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).is_ok());
}

#[test]
fn the_owner_can_load_again_in_its_session() {
    let cache = SessionCache::default().raw();
    let session = "session-a";
    let first = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    cache.publish(first, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();

    assert!(cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).is_ok());
}

#[test]
fn ttl_expires_idle_sessions() {
    let cache = SessionCache::with_policy(SessionCachePolicy::new(Duration::from_millis(5), 16)).raw();
    let t = ticket(&cache, "session-a", "user-a");
    cache.publish(t, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    thread::sleep(Duration::from_millis(15));
    assert!(cache.current("session-a").unwrap().is_none());
}

#[test]
fn current_refreshes_idle_ttl() {
    let cache = SessionCache::with_policy(SessionCachePolicy::new(Duration::from_millis(20), 16)).raw();
    let t = ticket(&cache, "session-a", "user-a");
    cache.publish(t, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    thread::sleep(Duration::from_millis(10));
    assert!(cache.current("session-a").unwrap().is_some());
    thread::sleep(Duration::from_millis(15));
    assert!(cache.current("session-a").unwrap().is_some());
}

#[test]
fn max_sessions_evicts_the_least_recently_used_idle_session() {
    let cache = SessionCache::with_policy(SessionCachePolicy::new(Duration::from_secs(60), 2)).raw();
    for (session, value) in [
        ("session-a", 1u128),
        ("session-b", 2u128),
    ] {
        let t = ticket(&cache, session, "user");
        cache.publish(t, vec![Uuid::from_u128(value)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    }
    assert!(cache.current("session-a").unwrap().is_some());
    let t = ticket(&cache, "session-c", "user");
    cache.publish(t, vec![Uuid::from_u128(3)], empty_dataset(), SnvLookups::default(), LoadFacts::default()).unwrap();
    assert!(cache.current("session-a").unwrap().is_some());
    assert!(cache.current("session-b").unwrap().is_none());
    assert!(cache.current("session-c").unwrap().is_some());
}

#[test]
fn active_sessions_are_not_evicted_when_capacity_is_full() {
    let cache = SessionCache::with_policy(SessionCachePolicy::new(Duration::from_secs(60), 1)).raw();
    let _t = ticket(&cache, "session-a", "user");
    assert!(matches!(
        cache.begin_load("session-b", "user", vec![]),
        Err(VariantFilterError::CacheCapacity { .. })
    ));
}
