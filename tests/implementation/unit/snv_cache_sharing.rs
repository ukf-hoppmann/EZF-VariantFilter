//! The SNV cache hands out its dataset by shared reference (R-CACHE-2): a read copies no data, a
//! running reader keeps its data when a newer load is published, and no lock is held by a reader.
#[path = "../../filter/common.rs"]
#[allow(dead_code)]
mod common;

use common::FixtureBuilder;
use std::{ sync::{ Arc, mpsc }, thread, time::Duration };
use uuid::Uuid;
use VariantFilter::{
    Application::cache::{ InMemorySnvCache, SnvCacheStore },
    Domain::{ Chromosome, SnvDataset, SnvLookups },
};

/// A dataset with `variants` variants, so two datasets can be told apart.
fn dataset_with(variants: i64) -> SnvDataset {
    let mut builder = FixtureBuilder::default();
    let (_, analysis_id) = builder.add_patient_with_analysis();
    for position in 1..=variants {
        let variant_id = builder.add_variant(Chromosome::One, position, "A", "G");
        builder.add_occurrence(variant_id, analysis_id, "het", &[]);
    }
    builder.build()
}

fn publish(cache: &InMemorySnvCache, session: &str, dataset: SnvDataset) {
    let ticket = cache.begin_load(session, "user", vec![Uuid::from_u128(1)]).unwrap();
    let lookups = SnvLookups::build(&dataset);
    cache.publish(ticket, vec![Uuid::from_u128(1)], dataset, lookups).unwrap();
}

#[test]
fn two_reads_of_the_same_entry_share_one_dataset() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));

    let first = cache.current("session").unwrap().unwrap();
    let second = cache.current("session").unwrap().unwrap();
    assert!(Arc::ptr_eq(&first.dataset, &second.dataset));
}

#[test]
fn the_published_entry_and_a_later_read_share_one_dataset() {
    let cache = InMemorySnvCache::default();
    let ticket = cache.begin_load("session", "user", vec![Uuid::from_u128(1)]).unwrap();
    let dataset = dataset_with(3);
    let lookups = SnvLookups::build(&dataset);
    let published = cache.publish(ticket, vec![Uuid::from_u128(1)], dataset, lookups).unwrap();

    let read = cache.current("session").unwrap().unwrap();
    assert!(Arc::ptr_eq(&published.dataset, &read.dataset));
}

#[test]
fn a_reader_keeps_its_data_when_a_newer_load_is_published() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));
    let held = cache.current("session").unwrap().unwrap();

    publish(&cache, "session", dataset_with(5));

    assert_eq!(held.dataset.raw_data.analysis_specific_variants.len(), 3);
    let newer = cache.current("session").unwrap().unwrap();
    assert_eq!(newer.dataset.raw_data.analysis_specific_variants.len(), 5);
    assert!(!Arc::ptr_eq(&held.dataset, &newer.dataset));
}

#[test]
fn a_reader_keeps_its_data_after_the_session_is_cleared() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));
    let held = cache.current("session").unwrap().unwrap();

    cache.clear("session").unwrap();

    assert!(cache.current("session").unwrap().is_none());
    assert_eq!(held.dataset.raw_data.analysis_specific_variants.len(), 3);
}

#[test]
fn a_reader_that_holds_a_dataset_does_not_block_the_cache() {
    let cache = Arc::new(InMemorySnvCache::default());
    publish(&cache, "session", dataset_with(3));
    let held = cache.current("session").unwrap().unwrap();

    let (sender, receiver) = mpsc::channel();
    let other = Arc::clone(&cache);
    let worker = thread::spawn(move || {
        let read = other.current("session").unwrap().unwrap();
        publish(&other, "session", dataset_with(4));
        let after = other.current("session").unwrap().unwrap();
        sender
            .send((
                read.dataset.raw_data.analysis_specific_variants.len(),
                after.dataset.raw_data.analysis_specific_variants.len(),
            ))
            .unwrap();
    });

    let (read_len, after_len) = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the cache must not be blocked by a reader that holds a dataset");
    worker.join().unwrap();
    assert_eq!((read_len, after_len), (3, 4));
    assert_eq!(held.dataset.raw_data.analysis_specific_variants.len(), 3);
}

// R-CACHE-4: the lookup data belongs to the entry, is shared like the dataset, and goes with it.

#[test]
fn the_lookups_are_shared_like_the_dataset() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));

    let first = cache.current("session").unwrap().unwrap();
    let second = cache.current("session").unwrap().unwrap();
    assert!(Arc::ptr_eq(&first.lookups, &second.lookups));
    assert_eq!(first.lookups.annotation_names().len(), 1);
}

#[test]
fn a_newer_load_brings_its_own_lookups_and_a_reader_keeps_the_old_ones() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));
    let held = cache.current("session").unwrap().unwrap();
    publish(&cache, "session", dataset_with(5));

    let newer = cache.current("session").unwrap().unwrap();
    assert!(!Arc::ptr_eq(&held.lookups, &newer.lookups));
    let variant_count = |entry: &VariantFilter::Application::cache::SnvCacheEntry| {
        entry.dataset.raw_data.analysis_specific_variants.keys()
            .filter(|id| !entry.lookups.annotation_keys(id).is_empty())
            .count()
    };
    assert_eq!(variant_count(&held), 3);
    assert_eq!(variant_count(&newer), 5);
}

#[test]
fn the_lookups_are_dropped_with_the_entry() {
    let cache = InMemorySnvCache::default();
    publish(&cache, "session", dataset_with(3));
    let weak = Arc::downgrade(&cache.current("session").unwrap().unwrap().lookups);
    assert!(weak.upgrade().is_some());

    cache.clear("session").unwrap();
    assert!(weak.upgrade().is_none());
}

#[test]
fn the_lookups_count_against_the_byte_budget() {
    use VariantFilter::Application::cache_policy::CachePolicy;
    let dataset = dataset_with(200);
    let lookups = SnvLookups::build(&dataset);
    // A budget that fits the dataset alone but not the dataset together with its lookups.
    let dataset_bytes = dataset.serialized_footprint().unwrap().combined_bytes * 2;
    let policy = CachePolicy::new(Duration::from_secs(60), 4, dataset_bytes + 4 * 1024 + 64);
    let with = InMemorySnvCache::with_policy(policy);
    let ticket = with.begin_load("session", "user", vec![Uuid::from_u128(1)]).unwrap();
    assert!(lookups.estimated_bytes() > 64);
    assert!(with.publish(ticket, vec![Uuid::from_u128(1)], dataset.clone(), lookups).is_err());

    let without = InMemorySnvCache::with_policy(policy);
    let ticket = without.begin_load("session", "user", vec![Uuid::from_u128(1)]).unwrap();
    assert!(without.publish(ticket, vec![Uuid::from_u128(1)], dataset, SnvLookups::default()).is_ok());
}

#[test]
fn a_stale_load_is_refused_and_its_lookups_are_not_kept() {
    let cache = InMemorySnvCache::default();
    let old = cache.begin_load("session", "user", vec![Uuid::from_u128(1)]).unwrap();
    let new = cache.begin_load("session", "user", vec![Uuid::from_u128(1)]).unwrap();
    let dataset = dataset_with(3);
    let lookups = SnvLookups::build(&dataset);
    assert!(cache.publish(old, vec![Uuid::from_u128(1)], dataset.clone(), lookups.clone()).is_err());
    assert!(cache.current("session").unwrap().is_none());
    assert!(cache.publish(new, vec![Uuid::from_u128(1)], dataset, lookups).is_ok());
}
