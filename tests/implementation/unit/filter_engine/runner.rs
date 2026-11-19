//! `FilterMain`: ordering, bundling of per-variant filters, whole-set stages, block size.
use crate::support::{ LowestPositionsFilter, RecordingFilter, dataset_with_positions, position };
use std::{ collections::BTreeSet, sync::{ Arc, Mutex, atomic::{ AtomicUsize, Ordering } } };
use VariantFilter::Application::{
    filter_engine::{ Candidate, FilterMain, IFilter, PreparedDataset },
    filter_tuning::FilterTuning,
};

fn tuning(block_size: usize) -> FilterTuning {
    FilterTuning { block_size, ..FilterTuning::DEFAULT }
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

mod threads {
    use super::*;

    fn tuned(block_size: usize, threads: usize) -> FilterTuning {
        FilterTuning { block_size, threads }
    }

    /// One dataset for all runs of a test: the candidate order of a dataset is stable, so runs
    /// on the same dataset can be compared in order.
    struct Fixture {
        dataset: VariantFilter::Domain::SnvDataset,
        index_id: uuid::Uuid,
        lookups: VariantFilter::Domain::SnvLookups,
    }

    impl Fixture {
        fn new(count: i64) -> Self {
            let (dataset, index_id) = dataset_with_positions(count);
            let lookups = VariantFilter::Domain::SnvLookups::build(&dataset);
            Self { dataset, index_id, lookups }
        }

        /// The surviving positions in the order `FilterMain::run` returns them.
        fn run(&self, filters: Vec<Box<dyn IFilter>>, tuning: FilterTuning) -> Vec<i64> {
            let main = FilterMain::new(filters, &tuning);
            let prepared = PreparedDataset::new(&self.dataset, &self.lookups, self.index_id, &main.needs());
            let ctx = prepared.context();
            main.run(&ctx, prepared.index_candidates()).iter().map(position).collect()
        }
    }

    fn run_ordered(
        make_filters: impl Fn() -> Vec<Box<dyn IFilter>>,
        tuning: FilterTuning,
        count: i64
    ) -> Vec<i64> {
        Fixture::new(count).run(make_filters(), tuning)
    }

    fn two_filters() -> Vec<Box<dyn IFilter>> {
        vec![
            Box::new(RecordingFilter::new("odd", 10, |position| position % 2 == 1)),
            Box::new(RecordingFilter::new("not-seventh", 20, |position| position % 7 != 0))
        ]
    }

    #[test]
    fn the_result_and_its_order_equal_the_single_thread_run_for_all_sizes_and_thread_counts() {
        let fixture = Fixture::new(200);
        let expected = fixture.run(two_filters(), tuned(4096, 1));
        assert!(!expected.is_empty());
        for block_size in [1, 2, 3, 7, 199, 200, 201, 4096] {
            for threads in [1, 2, 3, 8, 64] {
                let kept = fixture.run(two_filters(), tuned(block_size, threads));
                assert_eq!(kept, expected, "block size {block_size}, threads {threads}");
            }
        }
    }

    #[test]
    fn every_candidate_is_shown_to_the_first_filter_exactly_once() {
        for threads in [1, 2, 5, 16] {
            let first = RecordingFilter::new("first", 10, |_| true);
            let calls = Arc::clone(&first.calls);
            let kept = run_ordered(move || vec![Box::new(RecordingFilter {
                name: first.name,
                complexity: first.complexity,
                accept: first.accept,
                calls: Arc::clone(&first.calls),
                log: Arc::clone(&first.log),
            })], tuned(3, threads), 100);
            assert_eq!(kept.len(), 100, "threads {threads}");
            assert_eq!(calls.load(Ordering::SeqCst), 100, "threads {threads}");
        }
    }

    #[test]
    fn a_rejected_candidate_is_not_shown_to_the_later_filters_with_several_threads() {
        let later = RecordingFilter::new("later", 20, |_| true);
        let later_calls = Arc::clone(&later.calls);
        let later = Arc::new(later);
        let kept = run_ordered(
            || vec![
                Box::new(RecordingFilter::new("rejects-all", 10, |_| false)),
                Box::new(RecordingFilter {
                    name: later.name,
                    complexity: later.complexity,
                    accept: later.accept,
                    calls: Arc::clone(&later.calls),
                    log: Arc::clone(&later.log),
                })
            ],
            tuned(2, 4),
            50
        );
        assert!(kept.is_empty());
        assert_eq!(later_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn more_threads_than_blocks_and_an_empty_input_work() {
        let five = Fixture::new(5);
        assert_eq!(five.run(two_filters(), tuned(1000, 32)), five.run(two_filters(), tuned(1000, 1)));
        assert!(run_ordered(two_filters, tuned(4, 8), 0).is_empty());
        let nine = Fixture::new(9);
        assert_eq!(nine.run(Vec::new(), tuned(4, 8)), nine.run(Vec::new(), tuned(4, 1)));
    }

    #[test]
    fn a_whole_set_filter_between_two_bundles_sees_the_complete_merged_set() {
        let make = || -> Vec<Box<dyn IFilter>> {
            vec![
                Box::new(RecordingFilter::new("before", 10, |position| position <= 150)),
                Box::new(LowestPositionsFilter {
                    complexity: 50,
                    limit: 20,
                    seen: Arc::new(AtomicUsize::new(0)),
                }),
                Box::new(RecordingFilter::new("after", 60, |position| position % 2 == 0))
            ]
        };
        let fixture = Fixture::new(400);
        let single = fixture.run(make(), tuned(4096, 1));
        assert_eq!(single.len(), 10);
        for threads in [2, 4, 9] {
            assert_eq!(fixture.run(make(), tuned(7, threads)), single, "threads {threads}");
        }
    }

    #[test]
    fn the_set_stage_receives_every_survivor_of_the_parallel_pass() {
        let seen = Arc::new(AtomicUsize::new(0));
        let (dataset, index_id) = dataset_with_positions(120);
        let filters: Vec<Box<dyn IFilter>> = vec![
            Box::new(RecordingFilter::new("before", 10, |position| position % 3 != 0)),
            Box::new(LowestPositionsFilter { complexity: 50, limit: 5, seen: Arc::clone(&seen) })
        ];
        let main = FilterMain::new(filters, &tuned(10, 4));
        let lookups = VariantFilter::Domain::SnvLookups::build(&dataset);
        let prepared = PreparedDataset::new(&dataset, &lookups, index_id, &main.needs());
        let ctx = prepared.context();
        let kept = main.run(&ctx, prepared.index_candidates());
        assert_eq!(seen.load(Ordering::SeqCst), 80);
        assert_eq!(kept.len(), 5);
    }

    /// Keeps everything, waits briefly per candidate, and records the threads it ran on.
    struct ThreadRecorder {
        threads: Arc<Mutex<std::collections::HashSet<std::thread::ThreadId>>>,
    }

    impl VariantFilter::Application::filter_engine::VariantFilter for ThreadRecorder {
        fn keep(
            &self,
            _ctx: &VariantFilter::Application::filter_engine::FilterContext<'_>,
            _candidate: &Candidate<'_>
        ) -> bool {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.threads.lock().unwrap().insert(std::thread::current().id());
            true
        }
    }

    impl IFilter for ThreadRecorder {
        fn complexity(&self) -> u32 {
            10
        }

        fn evaluation(&self) -> VariantFilter::Application::filter_engine::Evaluation<'_> {
            VariantFilter::Application::filter_engine::Evaluation::PerVariant(self)
        }

        fn required_annotations(&self) -> Vec<&str> {
            Vec::new()
        }
    }

    fn threads_used(threads: usize, block_size: usize, count: i64) -> std::collections::HashSet<std::thread::ThreadId> {
        let used = Arc::new(Mutex::new(std::collections::HashSet::new()));
        let filter = ThreadRecorder { threads: Arc::clone(&used) };
        let kept = Fixture::new(count).run(vec![Box::new(filter)], tuned(block_size, threads));
        assert_eq!(kept.len(), count as usize);
        let used = used.lock().unwrap().clone();
        used
    }

    #[test]
    fn one_thread_runs_on_the_calling_thread_only() {
        let used = threads_used(1, 2, 20);
        assert_eq!(used, std::collections::HashSet::from([std::thread::current().id()]));
    }

    #[test]
    fn several_threads_share_the_blocks_and_never_exceed_the_setting() {
        let used = threads_used(4, 2, 80);
        assert!(used.len() > 1, "only {} thread(s) did work", used.len());
        assert!(used.len() <= 4, "{} threads did work", used.len());
    }

    #[test]
    fn a_single_block_needs_no_helper_thread() {
        let used = threads_used(8, 4096, 20);
        assert_eq!(used, std::collections::HashSet::from([std::thread::current().id()]));
    }

    #[test]
    fn candidates_and_the_context_can_be_shared_between_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Candidate<'static>>();
        assert_send_sync::<VariantFilter::Application::filter_engine::FilterContext<'static>>();
    }
}
