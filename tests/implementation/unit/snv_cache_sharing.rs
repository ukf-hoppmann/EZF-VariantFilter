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
    Domain::{ Chromosome, SnvDataset },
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
    cache.publish(ticket, vec![Uuid::from_u128(1)], dataset).unwrap();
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
    let published = cache.publish(ticket, vec![Uuid::from_u128(1)], dataset_with(3)).unwrap();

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
