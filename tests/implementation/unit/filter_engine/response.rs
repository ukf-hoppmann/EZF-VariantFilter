//! `SurvivorsView`: the response written from the cached dataset and the surviving ids has the
//! content of the trimmed copy the filter engine returned before.
use crate::annotation_oracle::annotations_for_occurrence;
use crate::common::{ FixtureBuilder, minimal_settings };
use crate::response_shape::FilterResultResponse;
use crate::trim_oracle::trim_to_occurrences;
use std::collections::BTreeSet;
use serde_json::Value;
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::{ FilterResponseView, SurvivorsView, run_filter },
    Domain::{
        Chromosome,
        SnvDataset,
        SnvFilter::{ FilterSettings, ModeOfInheritance },
        SnvRawData,
        VariantFilterError,
    },
};

struct Family {
    dataset: SnvDataset,
    index: Uuid,
    father: Uuid,
}

/// An index with three variants (two in BRCA1, one in TP53), a father who carries the first two,
/// and a mother without variants. Every occurrence has several annotations.
fn family() -> Family {
    let mut builder = FixtureBuilder::default();
    let (index, index_analysis) = builder.add_patient_with_analysis();
    let (father, father_analysis) = builder.add_patient_with_analysis();
    let (_mother, _mother_analysis) = builder.add_patient_with_analysis();
    let a = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let b = builder.add_variant(Chromosome::Seven, 200, "C", "T");
    let c = builder.add_variant(Chromosome::Two, 50, "G", "A");
    for (variant, gene) in [(a, "BRCA1"), (b, "BRCA1"), (c, "TP53")] {
        let occurrence = builder.add_occurrence(
            variant,
            index_analysis,
            "het",
            &[("hugo_symbol", gene), ("t_ref_count", "30"), ("t_alt_count", "10")]
        );
        builder.add_annotation(occurrence, "sequence_ontology", "missense_variant");
        builder.add_annotation(occurrence, "sequence_ontology", "stop_gained");
    }
    for variant in [a, b] {
        builder.add_occurrence(variant, father_analysis, "het", &[("hugo_symbol", "BRCA1")]);
    }
    Family { dataset: builder.build(), index, father }
}

fn settings(family: &Family, configure: impl Fn(&mut FilterSettings)) -> FilterSettings {
    let mut settings = minimal_settings(family.index);
    configure(&mut settings);
    settings
}

fn written(dataset: &SnvDataset, ids: &[Uuid]) -> Value {
    let view = SurvivorsView::new(dataset, &VariantFilter::Domain::SnvLookups::build(dataset), ids).expect("the ids belong to the dataset");
    serde_json::to_value(&view).expect("the view serializes")
}

#[test]
fn the_view_has_the_content_of_the_trimmed_copy() {
    let family = family();
    let cases: Vec<FilterSettings> = vec![
        settings(&family, |_| {}),
        settings(&family, |s| s.complex_filter_parameter.paternal_uuid = Some(family.father)),
        settings(&family, |s| {
            s.complex_filter_parameter.mode_of_inheritance = ModeOfInheritance::CompHet;
        }),
        settings(&family, |s| {
            s.simple_filter_parameter.is_panel_filter = true;
            s.simple_filter_parameter.panel_gene_set = vec!["TP53".into()];
        }),
        settings(&family, |s| {
            s.simple_filter_parameter.is_panel_filter = true;
            s.simple_filter_parameter.panel_gene_set = vec!["NOT_A_GENE".into()];
        }),
    ];
    for (number, case) in cases.iter().enumerate() {
        let result = run_filter(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), case).expect("filter should succeed");
        let kept: BTreeSet<Uuid> = result.occurrence_ids.iter().copied().collect();
        let expected = serde_json::to_value(trim_to_occurrences(&family.dataset.raw_data, &kept))
            .expect("trimmed copy serializes");
        assert_eq!(written(&family.dataset, &result.occurrence_ids), expected, "case {number}");
    }
}

#[test]
fn the_written_records_are_referentially_valid() {
    let family = family();
    let result = run_filter(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &settings(&family, |_| {})).expect("filter");
    let json = written(&family.dataset, &result.occurrence_ids);
    let read_back: SnvRawData = serde_json::from_value(json).expect("same shape as SnvRawData");
    read_back.validate().expect("the written subset must stay referentially valid");
    assert_eq!(read_back.analysis_specific_variants.len(), 3);
}

#[test]
fn a_part_of_the_ids_gives_exactly_their_records() {
    let family = family();
    let result = run_filter(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &settings(&family, |_| {})).expect("filter");
    let page = &result.occurrence_ids[..2];

    let read_back: SnvRawData = serde_json::from_value(written(&family.dataset, page)).expect("shape");
    read_back.validate().expect("a page stays referentially valid");
    assert_eq!(read_back.analysis_specific_variants.len(), 2);
    for occurrence_id in page {
        assert!(read_back.analysis_specific_variants.contains_key(occurrence_id));
    }
    let expected_annotations: usize = page
        .iter()
        .map(|id| annotations_for_occurrence(&family.dataset.raw_data, *id).unwrap().values().map(Vec::len).sum::<usize>())
        .sum();
    assert_eq!(read_back.annotation_maps.len(), expected_annotations);
    assert_eq!(read_back.annotations.len(), expected_annotations);
}

#[test]
fn records_shared_by_several_occurrences_are_written_once() {
    let family = family();
    let result = run_filter(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &settings(&family, |_| {})).expect("filter");
    let read_back: SnvRawData =
        serde_json::from_value(written(&family.dataset, &result.occurrence_ids)).expect("shape");
    assert_eq!(read_back.analyses.len(), 1);
    assert_eq!(read_back.patients.len(), 1);
    assert_eq!(read_back.samples.len(), 1);
    assert_eq!(read_back.sequences.len(), 1);
    assert_eq!(read_back.seq_ana_maps.len(), 1);
}

#[test]
fn no_ids_give_every_table_empty() {
    let family = family();
    let json = written(&family.dataset, &[]);
    let tables = json.as_object().expect("an object");
    assert_eq!(tables.len(), 10);
    for (name, table) in tables {
        assert_eq!(table.as_object().map(|map| map.len()), Some(0), "{name}");
    }
}

#[test]
fn an_id_that_is_not_in_the_dataset_is_an_error() {
    let family = family();
    let error = SurvivorsView::new(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &[Uuid::from_u128(u128::MAX)])
        .err()
        .expect("unknown occurrence");
    assert!(
        matches!(error, VariantFilterError::ResponseSerializationFailed { .. }),
        "unexpected error: {error:?}"
    );
}

#[test]
fn the_response_has_the_shape_of_the_filter_result_response() {
    let family = family();
    let result = run_filter(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &settings(&family, |_| {})).expect("filter");
    let view = FilterResponseView::new(&family.dataset, &VariantFilter::Domain::SnvLookups::build(&family.dataset), &result.occurrence_ids)
        .expect("the ids belong to the dataset");
    let bytes = serde_json::to_vec(&view).expect("serializes");

    let response: FilterResultResponse = serde_json::from_slice(&bytes).expect("response shape");
    assert_eq!(response.kept_variant_count, 3);
    let kept: BTreeSet<Uuid> = result.occurrence_ids.iter().copied().collect();
    let expected = serde_json::to_value(trim_to_occurrences(&family.dataset.raw_data, &kept)).unwrap();
    assert_eq!(response.raw_data, expected);
}
