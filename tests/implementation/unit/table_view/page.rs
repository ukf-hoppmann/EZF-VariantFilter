//! A page of the table view: the slice of the ordered ids and the records written for it.
use crate::{ common::FixtureBuilder, trim_oracle::trim_to_occurrences };
use std::collections::BTreeSet;
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ RowRange, TablePageResponse },
    Domain::{ Chromosome, SnvDataset, SnvLookups, VariantFilterError },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    /// Eight occurrences in a table order that is not the id order.
    view: Vec<Uuid>,
}

fn data() -> Data {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let (_, other_analysis) = builder.add_patient_with_analysis();
    let mut ids = Vec::new();
    for position in 1..=8 {
        let variant = builder.add_variant(Chromosome::Seven, position * 10, "A", "G");
        let analysis = if position % 2 == 0 { analysis } else { other_analysis };
        ids.push(builder.add_occurrence(variant, analysis, "het", &[("hugo_symbol", "GENE")]));
    }
    ids.reverse();
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, view: ids }
}

fn page(data: &Data, start: usize, end: usize) -> TablePageResponse<'_> {
    TablePageResponse::new(&data.dataset, &data.lookups, &data.view, RowRange { start, end })
        .expect("the ids belong to the dataset")
}

#[test]
fn a_page_is_the_slice_of_the_view_with_the_total_and_the_offset() {
    let data = data();
    let response = page(&data, 2, 5);
    assert_eq!(response.total, 8);
    assert_eq!(response.offset, 2);
    assert_eq!(response.occurrence_ids, &data.view[2..5]);
}

#[test]
fn the_records_of_a_page_are_those_of_the_unfiltered_data_for_its_occurrences() {
    let data = data();
    let response = page(&data, 2, 5);
    let kept: BTreeSet<Uuid> = data.view[2..5].iter().copied().collect();
    let expected = serde_json::to_value(trim_to_occurrences(&data.dataset.raw_data, &kept)).expect("serializes");
    let written = serde_json::to_value(&response).expect("serializes");
    assert_eq!(written["raw_data"], expected);
    assert_eq!(written["total"], 8);
    assert_eq!(written["offset"], 2);
    assert_eq!(written["occurrence_ids"].as_array().expect("an array").len(), 3);
}

#[test]
fn pages_of_the_view_cover_it_exactly_once() {
    let data = data();
    let mut seen = Vec::new();
    for start in (0..8).step_by(3) {
        seen.extend_from_slice(page(&data, start, start + 3).occurrence_ids);
    }
    assert_eq!(seen, data.view);
}

#[test]
fn a_range_past_the_end_is_shortened_and_a_start_past_the_end_gives_an_empty_page() {
    let data = data();
    let last = page(&data, 6, 100);
    assert_eq!(last.occurrence_ids, &data.view[6..]);
    assert_eq!(last.total, 8);

    let beyond = page(&data, 50, 60);
    assert!(beyond.occurrence_ids.is_empty());
    assert_eq!(beyond.total, 8);
    assert_eq!(beyond.offset, 8);
    let written = serde_json::to_value(&beyond).expect("serializes");
    assert_eq!(written["raw_data"]["analysis_specific_variants"], serde_json::json!({}));
}

#[test]
fn an_empty_view_gives_an_empty_page_with_total_zero() {
    let data = data();
    let response = TablePageResponse::new(&data.dataset, &data.lookups, &[], RowRange { start: 0, end: 100 })
        .expect("an empty view is valid");
    assert_eq!(response.total, 0);
    assert!(response.occurrence_ids.is_empty());
}

#[test]
fn an_id_that_is_not_in_the_dataset_is_an_error() {
    let data = data();
    let foreign = [Uuid::from_u128(u128::MAX)];
    let result = TablePageResponse::new(&data.dataset, &data.lookups, &foreign, RowRange { start: 0, end: 10 });
    assert!(matches!(result, Err(VariantFilterError::ResponseSerializationFailed { .. })));
}
