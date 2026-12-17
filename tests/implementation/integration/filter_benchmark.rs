//! Benchmark of one filter request on generated trio data (`TASK-021`).
//!
//! Ignored by default; run it with
//! `cargo test --release --test filter_benchmark -- --ignored --nocapture`.
//! The numbers are compared before and after changes of the filter engine; they are not
//! absolute production values.

#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
#[path = "../../helpers/trio_generator.rs"]
mod trio_generator;

use std::alloc::{ GlobalAlloc, Layout, System };
use std::sync::atomic::{ AtomicUsize, Ordering };
use std::time::{ Duration, Instant };
use uuid::Uuid;
use trio_generator::{ TrioParameters, generate_trio };
use VariantFilter::{
    Application::{ filter_engine::run_filter_with, filter_tuning::FilterTuning },
    Domain::{
        Annotation::ImpactSeverity,
        SnvDataset,
        SnvFilter::{
            ComplexFilterParameter,
            FilterSettings,
            ModeOfInheritance,
            SimpleFilterParameter,
        },
    },
};

/// Counts the bytes currently allocated and the highest value reached since the last reset.
/// Used only in this test binary.
struct CountingAllocator;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let now = CURRENT.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_pointer = unsafe { System.realloc(pointer, layout, new_size) };
        if !new_pointer.is_null() {
            if new_size >= layout.size() {
                let now =
                    CURRENT.fetch_add(new_size - layout.size(), Ordering::Relaxed) +
                    (new_size - layout.size());
                PEAK.fetch_max(now, Ordering::Relaxed);
            } else {
                CURRENT.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
        }
        new_pointer
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn current_bytes() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

fn reset_peak() {
    PEAK.store(current_bytes(), Ordering::Relaxed);
}

fn peak_bytes() -> usize {
    PEAK.load(Ordering::Relaxed)
}

fn mebibytes(bytes: usize) -> f64 {
    (bytes as f64) / 1024.0 / 1024.0
}

fn seconds(duration: Duration) -> f64 {
    duration.as_secs_f64()
}

/// A typical request: read depth, impact, and a dominant trio.
fn typical_settings(index: Uuid, father: Uuid, mother: Uuid) -> FilterSettings {
    FilterSettings {
        index_uuid: index,
        simple_filter_parameter: SimpleFilterParameter {
            is_cnv_change_filter: false,
            min_cnv_gain: None,
            min_cnv_loss: None,
            is_panel_filter: false,
            panel_gene_set: vec![],
            is_lookup_filter: false,
            lookup_gene_set: vec![],
            is_read_depth_filter: true,
            min_read_depth: Some(20),
            is_gnomad_filter: false,
            max_frequency: None,
            is_impact_filter: true,
            impact_set: vec![ImpactSeverity::High, ImpactSeverity::Med],
        },
        complex_filter_parameter: ComplexFilterParameter {
            paternal_uuid: Some(father),
            maternal_uuid: Some(mother),
            mode_of_inheritance: ModeOfInheritance::Dom,
            check_for_denovo: false,
            paternal_disease_known: false,
            maternal_disease_known: false,
            stringent: false,
            include_cnvs: false,
        },
        custom_filters: vec![],
    }
}

/// Sizes to run: `BENCH_SIZES` (comma separated index variant counts) or 10,000 and 100,000.
fn sizes() -> Vec<usize> {
    match std::env::var("BENCH_SIZES") {
        Ok(text) =>
            text
                .split(',')
                .map(|part| part.trim().replace('_', "").parse().expect("BENCH_SIZES: numbers"))
                .collect(),
        Err(_) => vec![10_000, 100_000],
    }
}

/// Thread counts to run: `BENCH_THREADS` (comma separated) or 1 and 4. Every count must give the
/// same result as the first one.
fn thread_counts() -> Vec<usize> {
    match std::env::var("BENCH_THREADS") {
        Ok(text) =>
            text
                .split(',')
                .map(|part| part.trim().parse().expect("BENCH_THREADS: numbers"))
                .collect(),
        Err(_) => vec![1, 4],
    }
}

/// Annotations per occurrence: `BENCH_ANNOTATIONS` or 40.
fn annotations_per_occurrence() -> usize {
    std::env
        ::var("BENCH_ANNOTATIONS")
        .map(|text| text.trim().parse().expect("BENCH_ANNOTATIONS: a number"))
        .unwrap_or(40)
}

fn run_size(index_variants: usize, annotations: usize) {
    let mut parameters = TrioParameters::new(index_variants);
    parameters.annotations_per_occurrence = annotations;

    let before_data = current_bytes();
    let generated = generate_trio(parameters);
    let occurrences = generated.raw.analysis_specific_variants.len();
    let annotation_rows: usize = generated.raw.occurrence_annotations.values().map(Vec::len).sum();
    let settings = typical_settings(generated.index, generated.father, generated.mother);

    // Setup: build the dataset (validation and variant map).
    let setup_started = Instant::now();
    let dataset = SnvDataset::try_from_raw_data(generated.raw).expect("generated dataset is valid");
    let setup_time = setup_started.elapsed();
    let dataset_bytes = current_bytes().saturating_sub(before_data);

    // Lookups: built once when the dataset is loaded (R-CACHE-4), not by a request.
    let before_lookups = current_bytes();
    let lookups_started = Instant::now();
    let lookups = fixtures::build_lookups(&dataset);
    let lookups_time = lookups_started.elapsed();
    let lookups_bytes = current_bytes().saturating_sub(before_lookups);

    println!(
        "index_variants={index_variants} annotations_per_occurrence={annotations} \
         occurrences={occurrences} annotation_rows={annotation_rows}\n  \
         setup_time={:.3}s dataset_memory={:.1} MiB\n  \
         lookups_time={:.3}s lookups_memory={:.1} MiB",
        seconds(setup_time),
        mebibytes(dataset_bytes),
        seconds(lookups_time),
        mebibytes(lookups_bytes)
    );

    // Filter: one request per thread count; extra memory is the peak above what the dataset
    // already holds.
    let mut first_result = None;
    for threads in thread_counts() {
        let tuning = FilterTuning { threads, ..FilterTuning::DEFAULT };
        let before_filter = current_bytes();
        reset_peak();
        let filter_started = Instant::now();
        let result = run_filter_with(&dataset, &lookups, &settings, &tuning).expect(
            "benchmark request is valid"
        );
        let filter_time = filter_started.elapsed();
        let extra_peak = peak_bytes().saturating_sub(before_filter);
        let result_bytes = current_bytes().saturating_sub(before_filter);
        println!(
            "  threads={threads} filter_time={:.3}s extra_memory_peak={:.1} MiB result_memory={:.1} MiB kept={}",
            seconds(filter_time),
            mebibytes(extra_peak),
            mebibytes(result_bytes),
            result.kept_variant_count
        );
        match &first_result {
            None => {
                first_result = Some(result);
            }
            Some(first) => assert_eq!(&result, first, "threads={threads} changed the result"),
        }
    }
}

#[test]
fn generated_trio_is_a_valid_dataset_with_the_requested_shape() {
    let mut parameters = TrioParameters::new(200);
    parameters.annotations_per_occurrence = 12;
    let generated = generate_trio(parameters);
    let raw = &generated.raw;

    assert_eq!(raw.patients.len(), 3);
    assert_eq!(raw.simple_variants.len(), 200);
    // Every occurrence carries exactly the requested number of annotations.
    assert_eq!(
        raw.occurrence_annotations.values().map(Vec::len).sum::<usize>(),
        raw.analysis_specific_variants.len() * 12
    );
    // The parents carry some, not all, of the index variants (they come in pairs).
    let index_analysis = raw.seq_ana_maps
        .keys()
        .map(|key| key.analysis_id)
        .find(|analysis| {
            raw.analysis_specific_variants.values().filter(|o| o.analysis_id == *analysis).count() == 200
        })
        .expect("the index analysis has one occurrence per index variant");
    let parent_occurrences = raw.analysis_specific_variants
        .values()
        .filter(|occurrence| occurrence.analysis_id != index_analysis)
        .count();
    assert!(parent_occurrences > 0 && parent_occurrences < 400);
    assert_eq!(parent_occurrences % 2, 0);

    let again = generate_trio(parameters);
    assert_eq!(again.raw.annotations.len(), raw.annotations.len(), "same seed, same shape");

    let dataset = SnvDataset::try_from_raw_data(generated.raw).expect("valid dataset");
    let settings = typical_settings(generated.index, generated.father, generated.mother);
    run_filter_with(&dataset, &fixtures::build_lookups(&dataset), &settings, &FilterTuning::DEFAULT).expect("the typical request runs on generated data");
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture, preferably with --release"]
fn one_filter_request_on_generated_trio_data() {
    let annotations = annotations_per_occurrence();
    for size in sizes() {
        run_size(size, annotations);
    }
}
