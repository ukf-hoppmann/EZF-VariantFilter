use VariantFilter::{
    Application::cache::{ InMemorySnvCache, SnvCacheStore },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
};
use uuid::Uuid;

fn empty_dataset() -> SnvDataset {
    SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap()
}

#[test]
fn successful_publications_increment_generation_without_counting_aborted_attempts() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";

    let abandoned = cache.begin_load(session, "user-a", vec![]).unwrap();
    cache.abort_load(&abandoned).unwrap();
    assert!(cache.current(session).unwrap().is_none());

    let first = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let first_entry = cache.publish(first, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();
    assert_eq!(first_entry.generation, 1);

    let second = cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).unwrap();
    let second_entry = cache.publish(second, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default()).unwrap();
    assert_eq!(second_entry.generation, 2);
    assert_eq!(cache.current(session).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn older_parallel_load_cannot_replace_a_newer_publication() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";
    let older = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let newer = cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).unwrap();

    let published = cache.publish(newer, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default()).unwrap();
    assert_eq!(published.generation, 1);

    let error = cache.publish(older, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap_err();
    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "unexpected error: {error:?}");
    assert_eq!(cache.current(session).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn cache_is_session_isolated_and_can_be_cleared_on_session_discard() {
    let cache = InMemorySnvCache::default();
    let session_a = "session-a";
    let session_b = "session-b";

    let load_a = cache.begin_load(session_a, "same-user", vec![Uuid::from_u128(1)]).unwrap();
    let load_b = cache.begin_load(session_b, "same-user", vec![Uuid::from_u128(2)]).unwrap();
    cache.publish(load_a, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();
    cache.publish(load_b, vec![Uuid::from_u128(2)], empty_dataset(), SnvLookups::default()).unwrap();

    cache.clear(session_a).unwrap();
    assert!(cache.current(session_a).unwrap().is_none());
    assert_eq!(cache.current(session_b).unwrap().unwrap().patient_ids, vec![Uuid::from_u128(2)]);
}

#[test]
fn a_ticket_of_another_user_cannot_publish_into_the_session() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    let mut forged = ticket.clone();
    forged.user_id = "user-b".to_owned();

    let error = cache.publish(forged, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    assert!(cache.current(session).unwrap().is_none());
}

#[test]
fn an_entry_larger_than_the_budget_is_reported_as_capacity() {
    use std::time::Duration;
    use VariantFilter::Application::cache_policy::CachePolicy;

    let cache = InMemorySnvCache::with_policy(CachePolicy::new(Duration::from_secs(60), 16, 1));
    let ticket = cache.begin_load("session-a", "user-a", vec![]).unwrap();

    let error = cache.publish(ticket, vec![], empty_dataset(), SnvLookups::default()).unwrap_err();

    assert!(matches!(error, VariantFilterError::CacheCapacity { .. }), "unexpected error: {error:?}");
}


#[test]
fn a_load_under_the_session_of_another_user_is_refused_and_keeps_the_entry() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    cache.publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();

    let error = cache.begin_load(session, "user-b", vec![Uuid::from_u128(2)]).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    let kept = cache.current(session).unwrap().unwrap();
    assert_eq!(kept.user_id, "user-a");
    assert_eq!(kept.patient_ids, vec![Uuid::from_u128(1)]);
}

#[test]
fn a_load_while_another_user_is_loading_in_the_session_is_refused() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";
    let ticket = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();

    let error = cache.begin_load(session, "user-b", vec![Uuid::from_u128(2)]).unwrap_err();

    assert!(matches!(error, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {error:?}");
    assert!(cache.publish(ticket, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).is_ok());
}

#[test]
fn the_owner_can_load_again_in_its_session() {
    let cache = InMemorySnvCache::default();
    let session = "session-a";
    let first = cache.begin_load(session, "user-a", vec![Uuid::from_u128(1)]).unwrap();
    cache.publish(first, vec![Uuid::from_u128(1)], empty_dataset(), SnvLookups::default()).unwrap();

    assert!(cache.begin_load(session, "user-a", vec![Uuid::from_u128(2)]).is_ok());
}
