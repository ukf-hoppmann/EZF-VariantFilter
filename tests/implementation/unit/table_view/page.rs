//! A page of the table view: the slice of the ordered rows (variants) and the records written for it.
use crate::{ common::FixtureBuilder, trim_oracle::trim_to_occurrences };
use std::collections::BTreeSet;
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ RowRange, TablePageResponse, TableSource },
    Domain::{ Chromosome, SnvDataset, SnvLookups, VariantFilterError },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    /// Eight rows (variants) in a table order that is not the id order.
    view: Vec<Uuid>,
    /// The first occurrence of each row in each patient that carries it, by row.
    occurrences: std::collections::HashMap<Uuid, Uuid>,
}

fn data() -> Data {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let (_, other_analysis) = builder.add_patient_with_analysis();
    let mut ids = Vec::new();
    let mut occurrences = std::collections::HashMap::new();
    for position in 1..=8 {
        let variant = builder.add_variant(Chromosome::Seven, position * 10, "A", "G");
        let analysis = if position % 2 == 0 { analysis } else { other_analysis };
        occurrences.insert(variant, builder.add_occurrence(variant, analysis, "het", &[("hugo_symbol", "GENE")]));
        ids.push(variant);
    }
    ids.reverse();
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, view: ids, occurrences }
}

fn page(data: &Data, start: usize, end: usize) -> TablePageResponse<'_> {
    TablePageResponse::new(&data.dataset, &data.lookups, TableSource::Loaded, &data.view, RowRange { start, end })
        .expect("the rows belong to the dataset")
}

#[test]
fn a_page_is_the_slice_of_the_view_with_the_total_and_the_offset() {
    let data = data();
    let response = page(&data, 2, 5);
    assert_eq!(response.total, 8);
    assert_eq!(response.offset, 2);
    assert_eq!(response.variant_ids, &data.view[2..5]);
}

#[test]
fn the_records_of_a_page_are_those_of_the_unfiltered_data_for_the_occurrences_of_its_rows() {
    let data = data();
    let response = page(&data, 2, 5);
    let kept: BTreeSet<Uuid> = data.view[2..5].iter().map(|row| data.occurrences[row]).collect();
    let expected = serde_json::to_value(trim_to_occurrences(&data.dataset.raw_data, &kept)).expect("serializes");
    let written = serde_json::to_value(&response).expect("serializes");
    assert_eq!(written["raw_data"], expected);
    assert_eq!(written["total"], 8);
    assert_eq!(written["source"], "loaded");
    assert_eq!(written["offset"], 2);
    assert_eq!(written["variant_ids"].as_array().expect("an array").len(), 3);
}

#[test]
fn pages_of_the_view_cover_it_exactly_once() {
    let data = data();
    let mut seen = Vec::new();
    for start in (0..8).step_by(3) {
        seen.extend_from_slice(page(&data, start, start + 3).variant_ids);
    }
    assert_eq!(seen, data.view);
}

#[test]
fn a_range_past_the_end_is_shortened_and_a_start_past_the_end_gives_an_empty_page() {
    let data = data();
    let last = page(&data, 6, 100);
    assert_eq!(last.variant_ids, &data.view[6..]);
    assert_eq!(last.total, 8);

    let beyond = page(&data, 50, 60);
    assert!(beyond.variant_ids.is_empty());
    assert_eq!(beyond.total, 8);
    assert_eq!(beyond.offset, 8);
    let written = serde_json::to_value(&beyond).expect("serializes");
    assert_eq!(written["raw_data"]["analysis_specific_variants"], serde_json::json!({}));
}

#[test]
fn an_empty_view_gives_an_empty_page_with_total_zero() {
    let data = data();
    let response = TablePageResponse::new(&data.dataset, &data.lookups, TableSource::Filtered, &[], RowRange { start: 0, end: 100 })
        .expect("an empty view is valid");
    assert_eq!(response.total, 0);
    assert!(response.variant_ids.is_empty());
    assert_eq!(serde_json::to_value(&response).expect("serializes")["source"], "filtered");
}

#[test]
fn a_row_that_no_patient_carries_gives_no_records() {
    let data = data();
    let foreign = [Uuid::from_u128(u128::MAX)];
    let response = TablePageResponse::new(&data.dataset, &data.lookups, TableSource::Loaded, &foreign, RowRange { start: 0, end: 10 })
        .expect("a row without carriers is an empty page of records");
    assert_eq!(response.total, 1);
    let written = serde_json::to_value(&response).expect("serializes");
    assert_eq!(written["raw_data"]["analysis_specific_variants"], serde_json::json!({}));
}

/// Two patients carry the same variant: the page holds the occurrence of each of them.
#[test]
fn the_records_of_a_row_hold_the_occurrence_of_every_patient_that_carries_it() {
    let mut builder = FixtureBuilder::default();
    let (_, first) = builder.add_patient_with_analysis();
    let (_, second) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::One, 5, "A", "G");
    let a = builder.add_occurrence(variant, first, "het", &[]);
    let b = builder.add_occurrence(variant, second, "hom", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let rows = [variant];
    let response = TablePageResponse::new(&dataset, &lookups, TableSource::Loaded, &rows, RowRange { start: 0, end: 10 })
        .expect("valid");
    let written = serde_json::to_value(&response).expect("serializes");
    let occurrences = written["raw_data"]["analysis_specific_variants"].as_object().expect("an object");
    assert_eq!(occurrences.len(), 2);
    assert!(occurrences.contains_key(&a.to_string()) && occurrences.contains_key(&b.to_string()));
}
