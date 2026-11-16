use std::time::Duration;
use VariantFilter::{
    Application::{
        cache_policy::CachePolicy,
        filtered_cache::{
            FilteredResultCacheStore, FilteredResultEntry, InMemoryFilteredResultCache, now,
        },
    },
    Domain::{ SnvRawData, VariantFilterError },
};

fn entry(session_key: &str, user_id: &str) -> FilteredResultEntry {
    FilteredResultEntry {
        session_key: session_key.to_owned(),
        user_id: user_id.to_owned(),
        raw_load_generation: 1,
        settings_fingerprint: "fingerprint".to_owned(),
        raw_data: SnvRawData::default(),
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
