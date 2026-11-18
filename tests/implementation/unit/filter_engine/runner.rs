//! `FilterMain`: ordering, bundling of per-variant filters, whole-set stages, block size.
use crate::support::{ LowestPositionsFilter, RecordingFilter, dataset_with_positions, position };
use std::{ collections::BTreeSet, sync::{ Arc, Mutex, atomic::{ AtomicUsize, Ordering } } };
use VariantFilter::Application::{
    filter_engine::{ Candidate, FilterMain, IFilter, PreparedDataset },
    filter_tuning::FilterTuning,
};

fn tuning(block_size: usize) -> FilterTuning {
    FilterTuning { block_size }
}

fn run(
    filters: Vec<Box<dyn IFilter>>,
    block_size: usize,
    count: i64
) -> BTreeSet<i64> {
    let (dataset, index_id) = dataset_with_positions(count);
    let main = FilterMain::new(filters, &tuning(block_size));
    let lookups = VariantFilter::Domain::SnvLookups::build(&dataset);
    let prepared = PreparedDataset::new(&dataset, &lookups, index_id, &main.needs());
    let ctx = prepared.context();
    main.run(&ctx, prepared.index_candidates())
        .iter()
        .map(|candidate: &Candidate<'_>| position(candidate))
        .collect()
}

#[test]
fn no_filters_keep_every_candidate() {
    assert_eq!(run(vec![], 4096, 5), (1..=5).collect());
}

#[test]
fn filters_run_in_the_order_of_their_complexity_and_equal_values_keep_their_order() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let filters: Vec<Box<dyn IFilter>> = vec![
        Box::new(RecordingFilter::new("expensive", 40, |_| true).with_log(&log)),
        Box::new(RecordingFilter::new("first-cheap", 10, |_| true).with_log(&log)),
        Box::new(RecordingFilter::new("second-cheap", 10, |_| true).with_log(&log)),
        Box::new(RecordingFilter::new("middle", 20, |_| true).with_log(&log))
    ];
    run(filters, 4096, 1);
    assert_eq!(*log.lock().unwrap(), vec!["first-cheap", "second-cheap", "middle", "expensive"]);
}

#[test]
fn a_rejected_candidate_is_not_shown_to_the_later_filters_of_the_bundle() {
    let rejecting = RecordingFilter::new("rejects-all", 10, |_| false);
    let later = RecordingFilter::new("later", 20, |_| true);
    let later_calls = Arc::clone(&later.calls);
    let kept = run(vec![Box::new(rejecting), Box::new(later)], 4096, 10);
    assert!(kept.is_empty());
    assert_eq!(later_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn the_bundle_equals_applying_every_filter_one_after_the_other() {
    let even: fn(i64) -> bool = |position| position % 2 == 0;
    let not_multiple_of_three: fn(i64) -> bool = |position| position % 3 != 0;
    let below_forty: fn(i64) -> bool = |position| position < 40;

    let bundled = run(
        vec![
            Box::new(RecordingFilter::new("a", 10, even)),
            Box::new(RecordingFilter::new("b", 20, not_multiple_of_three)),
            Box::new(RecordingFilter::new("c", 30, below_forty))
        ],
        4096,
        100
    );
    let sequential: BTreeSet<i64> = (1..=100)
        .filter(|&position| even(position))
        .filter(|&position| not_multiple_of_three(position))
        .filter(|&position| below_forty(position))
        .collect();
    assert_eq!(bundled, sequential);
}

#[test]
fn the_result_does_not_depend_on_the_block_size() {
    let accept: fn(i64) -> bool = |position| position % 7 != 0;
    let expected = (1..=50).filter(|&position| accept(position)).collect::<BTreeSet<i64>>();
    for block_size in [1, 2, 3, 49, 50, 51, 4096] {
        let kept = run(vec![Box::new(RecordingFilter::new("f", 10, accept))], block_size, 50);
        assert_eq!(kept, expected, "block size {block_size}");
    }
}

#[test]
fn a_block_size_of_zero_is_treated_as_one() {
    assert_eq!(run(vec![], 0, 4), (1..=4).collect());
}

#[test]
fn a_whole_set_filter_is_its_own_stage_between_two_bundles() {
    let before = RecordingFilter::new("before", 10, |position| position <= 15);
    let after = RecordingFilter::new("after", 60, |_| true);
    let after_calls = Arc::clone(&after.calls);
    let seen = Arc::new(AtomicUsize::new(0));
    let set_filter = LowestPositionsFilter { complexity: 50, limit: 3, seen: Arc::clone(&seen) };

    let kept = run(vec![Box::new(after), Box::new(set_filter), Box::new(before)], 4, 40);

    assert_eq!(seen.load(Ordering::SeqCst), 15, "the set stage sees what the first bundle kept");
    assert_eq!(after_calls.load(Ordering::SeqCst), 3, "the last bundle sees the set stage output");
    assert_eq!(kept, BTreeSet::from([1, 2, 3]));
}

#[test]
fn a_whole_set_filter_as_the_only_filter_receives_every_candidate() {
    let seen = Arc::new(AtomicUsize::new(0));
    let set_filter = LowestPositionsFilter { complexity: 100, limit: 2, seen: Arc::clone(&seen) };
    let kept = run(vec![Box::new(set_filter)], 4096, 9);
    assert_eq!(seen.load(Ordering::SeqCst), 9);
    assert_eq!(kept, BTreeSet::from([1, 2]));
}
