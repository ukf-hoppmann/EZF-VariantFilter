//! Measurement for the table view (`TASK-010`): what building and sorting a list of occurrence
//! ids costs on generated trio data, and which method is worth using.
//!
//! Ignored by default; run it with
//! `cargo test --release --test table_view_benchmark -- --ignored --nocapture`.
//! Options (environment variables): `BENCH_SIZES` (index variants, comma separated, default
//! `10000,50000`), `BENCH_ANNOTATIONS` (annotations per occurrence, default `29`).
//!
//! It compares, on the ids of the index patient and without any production code of the table
//! view: reading the sort key once per id and sorting the (key, id) pairs against reading it again
//! at every comparison; the pass over the ids with one condition, three, and five conditions on
//! one thread against four threads over blocks of ids; and, for the annotation values, a direct
//! scan of the occurrence's annotations against the `AnnotationProjection` of the filter engine.
//! The numbers are for choosing a method, not absolute production values.

#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
#[path = "../../helpers/trio_generator.rs"]
mod trio_generator;

use std::{ cmp::Ordering, time::{ Duration, Instant } };
use trio_generator::{ TrioParameters, generate_trio };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        filter_engine::AnnotationProjection,
        filter_tuning::FilterTuning,
        table_view::{ RowRange, TablePageResponse, TableSource, build_table_view, loaded_rows, parse_table_query },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, SnvFilter::TableFilterRoot },
};

/// A condition on one annotation of an occurrence (the values are read as numbers or as text).
#[derive(Clone, Copy)]
enum Condition {
    AtLeast(&'static str, f64),
    AtMost(&'static str, f64),
    StartsWith(&'static str, &'static str),
    Equals(&'static str, &'static str),
}

/// The raw text of the annotation `name` of an occurrence, found through the lookup index.
fn raw_value<'a>(
    raw: &'a SnvRawData,
    lookups: &SnvLookups,
    occurrence: &Uuid,
    name: &str
) -> Option<&'a str> {
    lookups
        .annotation_ids(occurrence)
        .filter_map(|id| raw.annotations.get(&id))
        .find(|annotation| annotation.annotation_name == name)
        .map(|annotation| annotation.annotation_value.as_str())
}

fn number(text: Option<&str>) -> Option<f64> {
    text.and_then(|value| value.trim().parse::<f64>().ok())
}

fn matches(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    occurrence: &Uuid,
    conditions: &[Condition]
) -> bool {
    conditions.iter().all(|condition| {
        match *condition {
            Condition::AtLeast(name, bound) =>
                number(raw_value(raw, lookups, occurrence, name)).is_some_and(|v| v >= bound),
            Condition::AtMost(name, bound) =>
                number(raw_value(raw, lookups, occurrence, name)).is_some_and(|v| v <= bound),
            Condition::StartsWith(name, prefix) =>
                raw_value(raw, lookups, occurrence, name).is_some_and(|v| {
                    v.len() >= prefix.len() && v[..prefix.len()].eq_ignore_ascii_case(prefix)
                }),
            Condition::Equals(name, expected) =>
                raw_value(raw, lookups, occurrence, name).is_some_and(|v| v.eq_ignore_ascii_case(expected)),
        }
    })
}

/// One pass over `ids`, on `threads` threads over contiguous parts; the parts are joined in order.
fn pass(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    ids: &[Uuid],
    conditions: &[Condition],
    threads: usize
) -> Vec<Uuid> {
    if threads <= 1 {
        return ids
            .iter()
            .filter(|id| matches(raw, lookups, id, conditions))
            .copied()
            .collect();
    }
    let part = ids.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = ids
            .chunks(part)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .filter(|id| matches(raw, lookups, id, conditions))
                        .copied()
                        .collect::<Vec<Uuid>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("the pass does not panic"))
            .collect()
    })
}

/// Missing values come last.
fn compare_keys(left: Option<f64>, right: Option<f64>) -> Ordering {
    match (left, right) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Method A: read the key of every id once, sort the pairs, drop the keys.
fn sort_keys_once(raw: &SnvRawData, lookups: &SnvLookups, ids: &[Uuid], name: &str) -> Vec<Uuid> {
    let mut pairs: Vec<(Option<f64>, Uuid)> = ids
        .iter()
        .map(|id| (number(raw_value(raw, lookups, id, name)), *id))
        .collect();
    pairs.sort_by(|a, b| compare_keys(a.0, b.0).then(a.1.cmp(&b.1)));
    pairs.into_iter().map(|(_, id)| id).collect()
}

/// Method A with the projection of the filter engine instead of the direct scan.
fn sort_keys_projection(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    ids: &[Uuid],
    name: &str
) -> Vec<Uuid> {
    let projection = AnnotationProjection::build(raw, lookups, [name], ids.iter().copied());
    let mut pairs: Vec<(Option<f64>, Uuid)> = ids
        .iter()
        .map(|id| {
            let value = projection.values(id, name).first().map(|projected| projected.raw);
            (number(value), *id)
        })
        .collect();
    pairs.sort_by(|a, b| compare_keys(a.0, b.0).then(a.1.cmp(&b.1)));
    pairs.into_iter().map(|(_, id)| id).collect()
}

/// Method B: read the key again at every comparison.
fn sort_lookup_per_comparison(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    ids: &[Uuid],
    name: &str
) -> Vec<Uuid> {
    let mut sorted = ids.to_vec();
    sorted.sort_by(|a, b| {
        compare_keys(
            number(raw_value(raw, lookups, a, name)),
            number(raw_value(raw, lookups, b, name))
        ).then(a.cmp(b))
    });
    sorted
}

/// Text keys, missing values last; the keys are borrowed from the dataset, not copied.
fn compare_text_keys(left: Option<&str>, right: Option<&str>) -> Ordering {
    match (left, right) {
        (Some(a), Some(b)) => a.cmp(b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Method A for a text column.
fn sort_text_keys_once(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    ids: &[Uuid],
    name: &str
) -> Vec<Uuid> {
    let mut pairs: Vec<(Option<&str>, Uuid)> = ids
        .iter()
        .map(|id| (raw_value(raw, lookups, id, name), *id))
        .collect();
    pairs.sort_by(|a, b| compare_text_keys(a.0, b.0).then(a.1.cmp(&b.1)));
    pairs.into_iter().map(|(_, id)| id).collect()
}

/// Method B for a text column.
fn sort_text_lookup_per_comparison(
    raw: &SnvRawData,
    lookups: &SnvLookups,
    ids: &[Uuid],
    name: &str
) -> Vec<Uuid> {
    let mut sorted = ids.to_vec();
    sorted.sort_by(|a, b| {
        compare_text_keys(raw_value(raw, lookups, a, name), raw_value(raw, lookups, b, name)).then(
            a.cmp(b)
        )
    });
    sorted
}

/// The fastest of three runs.
fn best<T>(mut run: impl FnMut() -> T) -> (Duration, T) {
    let mut fastest: Option<(Duration, T)> = None;
    for _ in 0..3 {
        let start = Instant::now();
        let value = run();
        let elapsed = start.elapsed();
        if fastest.as_ref().is_none_or(|(duration, _)| elapsed < *duration) {
            fastest = Some((elapsed, value));
        }
    }
    fastest.expect("at least one run")
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn sizes() -> Vec<usize> {
    match std::env::var("BENCH_SIZES") {
        Ok(text) =>
            text
                .split(',')
                .map(|part| part.trim().replace('_', "").parse().expect("BENCH_SIZES: numbers"))
                .collect(),
        Err(_) => vec![10_000, 50_000],
    }
}

fn annotations() -> usize {
    std::env
        ::var("BENCH_ANNOTATIONS")
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(29)
}

#[test]
#[ignore = "benchmark: run with --release --ignored --nocapture"]
fn table_view_costs_on_generated_trio_data() {
    let one = [Condition::AtLeast("n_alt_count", 10.0)];
    let three = [
        Condition::AtLeast("n_alt_count", 10.0),
        Condition::StartsWith("sequence_ontology", "missense"),
        Condition::AtMost("filler_10", 0.8),
    ];
    let five = [
        Condition::AtLeast("n_alt_count", 10.0),
        Condition::StartsWith("sequence_ontology", "missense"),
        Condition::AtMost("filler_10", 0.8),
        Condition::AtMost("n_ref_count", 50.0),
        Condition::Equals("zygosity", "het"),
    ];

    println!();
    for size in sizes() {
        let mut parameters = TrioParameters::new(size);
        parameters.annotations_per_occurrence = annotations();
        let trio = generate_trio(parameters);
        let dataset = SnvDataset::try_from_raw_data(trio.raw).expect("generated data is valid");
        let lookups = fixtures::build_lookups(&dataset);
        let raw = &dataset.raw_data;

        let mut ids: Vec<Uuid> = lookups.occurrences_of_patient(&trio.index).collect();
        ids.sort_unstable();
        println!("== {size} index variants, {} ids, {} annotations each ==", ids.len(), annotations());

        println!("sort of all ids by one column (ms):");
        println!("(sequence_ontology here is read as a number: no value parses, so it is not a valid text sort)");
        println!("{:<28}{:>14}{:>14}{:>14}", "method", "n_alt_count", "filler_10", "sequence_ont.");
        for (label, method) in [
            ("keys once, direct scan", sort_keys_once as fn(&_, &_, &[Uuid], &str) -> Vec<Uuid>),
            ("keys once, projection", sort_keys_projection),
            ("lookup per comparison", sort_lookup_per_comparison),
        ] {
            let mut cells = Vec::new();
            for name in ["n_alt_count", "filler_10", "sequence_ontology"] {
                let (duration, _) = best(|| method(raw, &lookups, &ids, name));
                cells.push(milliseconds(duration));
            }
            println!("{:<28}{:>14.1}{:>14.1}{:>14.1}", label, cells[0], cells[1], cells[2]);
        }

        println!("text sort of all ids by sequence_ontology (ms):");
        let (keys_once, a_text) = best(|| sort_text_keys_once(raw, &lookups, &ids, "sequence_ontology"));
        let (per_comparison, b_text) = best(||
            sort_text_lookup_per_comparison(raw, &lookups, &ids, "sequence_ontology")
        );
        println!("{:<28}{:>14.1}", "keys once, direct scan", milliseconds(keys_once));
        println!("{:<28}{:>14.1}", "lookup per comparison", milliseconds(per_comparison));
        assert_eq!(a_text, b_text, "both text sort methods give the same order");

        let a = sort_keys_once(raw, &lookups, &ids, "n_alt_count");
        let b = sort_lookup_per_comparison(raw, &lookups, &ids, "n_alt_count");
        let c = sort_keys_projection(raw, &lookups, &ids, "n_alt_count");
        assert_eq!(a, b, "both sort methods give the same order");
        assert_eq!(a, c, "the projection gives the same order");

        println!("pass over all ids, filter only (ms; survivors in brackets):");
        println!("{:<28}{:>14}{:>14}{:>14}", "threads", "1 condition", "3 conditions", "5 conditions");
        let mut reference: Vec<Vec<Uuid>> = Vec::new();
        for threads in [1usize, 2, 4] {
            let mut cells = Vec::new();
            for (index, conditions) in [&one[..], &three[..], &five[..]].into_iter().enumerate() {
                let (duration, survivors) = best(|| pass(raw, &lookups, &ids, conditions, threads));
                if threads == 1 {
                    reference.push(survivors.clone());
                } else {
                    assert_eq!(survivors, reference[index], "threads do not change the result");
                }
                cells.push(format!("{:.1} ({})", milliseconds(duration), survivors.len()));
            }
            println!("{:<28}{:>14}{:>14}{:>14}", threads, cells[0], cells[1], cells[2]);
        }

        let (build, _) = best(|| {
            let survivors = pass(raw, &lookups, &ids, &three, 1);
            sort_keys_once(raw, &lookups, &survivors, "n_alt_count")
        });
        println!("filter (3 conditions) then sort by n_alt_count, one thread: {:.1} ms", milliseconds(build));

        // The production code: the table query of the UI, the build, and one page of 100 rows.
        let index = trio.index;
        let rows = loaded_rows(&lookups);
        let root: TableFilterRoot = serde_json
            ::from_value(
                serde_json::json!({ "tablefilterquery": { "properties": {
                "sorting": { "column": serde_json::json!(["specific", index.to_string(), "n_alt_count"]), "order": "desc" },
                "filtering": { "conjunctions": [], "columns": [
                    { "pivot": serde_json::json!(["specific", index.to_string(), "n_alt_count"]), "expression": "greaterThanOrEqual+10" },
                    { "pivot": serde_json::json!(["general", "sequence_ontology"]), "expression": "startsWith+missense" },
                    { "pivot": serde_json::json!(["specific", index.to_string(), "filler_10"]), "expression": "lessThanOrEqual+0.8" }] } } } })
            )
            .expect("query shape");
        let query = parse_table_query(&root, &lookups).expect("valid query");
        println!("production build_table_view (filter on 3 columns, sort by n_alt_count desc), ms:");
        let mut reference: Option<Vec<Uuid>> = None;
        for threads in [1usize, 4] {
            let tuning = FilterTuning { block_size: 4096, threads };
            let (duration, view) = best(|| build_table_view(&dataset, &lookups, &rows, &query, &tuning));
            println!("{:<28}{:>14.1} ({} rows)", format!("{threads} thread(s)"), milliseconds(duration), view.len());
            match &reference {
                None => reference = Some(view),
                Some(first) => assert_eq!(&view, first, "threads do not change the result"),
            }
        }
        let view = reference.expect("a view");
        let (page_time, bytes) = best(|| {
            let page = TablePageResponse::new(&dataset, &lookups, 1, TableSource::Loaded, &view, RowRange { start: 0, end: 100 });
            serde_json::to_vec(&page).expect("serializes").len()
        });
        println!("page of 100 rows, written to JSON: {:.2} ms ({} KiB)", milliseconds(page_time), bytes / 1024);
        println!();
    }
}
