//! `AnnotationProjection`: only the declared names of the given occurrences, as the plain
//! interpretation of the dataset gives them.
use crate::annotation_oracle::annotations_for_occurrence;
use crate::common::FixtureBuilder;
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::AnnotationProjection,
    Domain::{ Chromosome, SnvDataset, SnvLookups },
};

struct Fixture {
    dataset: SnvDataset,
    occurrences: Vec<Uuid>,
}

/// Three occurrences with several annotations, including repeated names and values that cannot
/// be interpreted.
fn fixture() -> Fixture {
    let mut builder = FixtureBuilder::default();
    let (_, analysis_id) = builder.add_patient_with_analysis();
    let mut occurrences = Vec::new();
    for position in 1..=3 {
        let variant_id = builder.add_variant(Chromosome::Seven, position * 100, "A", "G");
        let occurrence_id = builder.add_occurrence(
            variant_id,
            analysis_id,
            "het",
            &[("hugo_symbol", "BRCA1"), ("t_ref_count", "10"), ("t_alt_count", "x")]
        );
        builder.add_annotation(occurrence_id, "hugo_symbol", " TP53 ");
        builder.add_annotation(occurrence_id, "sequence_ontology", "stop_gained");
        builder.add_annotation(occurrence_id, "caller", "mutect2");
        occurrences.push(occurrence_id);
    }
    Fixture { dataset: builder.build(), occurrences }
}

#[test]
fn the_projected_values_equal_the_plain_interpretation() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let names = ["hugo_symbol", "zygosity", "t_ref_count", "t_alt_count"];
    let projection = AnnotationProjection::build(&dataset.raw_data, &lookups, names, occurrences.clone());

    for occurrence_id in occurrences {
        let expected = annotations_for_occurrence(&dataset.raw_data, occurrence_id).expect(
            "occurrence exists"
        );
        for name in names {
            let projected = projection.values(&occurrence_id, name);
            let plain = expected.get(name).map(Vec::as_slice).unwrap_or_default();
            assert_eq!(projected.len(), plain.len(), "{name}");
            for (projected, plain) in projected.iter().zip(plain) {
                assert_eq!(projected.annotation_id, plain.annotation_id, "{name}");
                assert_eq!(projected.raw, plain.raw_value, "{name}");
                assert_eq!(
                    projected.typed.map(|value| value.to_owned_value()),
                    plain.interpreted_value,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn values_of_one_name_are_ordered_by_annotation_id() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let projection = AnnotationProjection::build(&dataset.raw_data, &lookups, ["hugo_symbol"], occurrences.clone());
    let values = projection.values(&occurrences[0], "hugo_symbol");
    assert_eq!(values.len(), 2);
    assert!(values[0].annotation_id < values[1].annotation_id);
    assert_eq!(values[0].raw, "BRCA1");
}

#[test]
fn names_that_were_not_requested_are_not_projected() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let projection = AnnotationProjection::build(&dataset.raw_data, &lookups, ["hugo_symbol"], occurrences.clone());
    assert!(projection.values(&occurrences[0], "sequence_ontology").is_empty());
    assert!(projection.values(&occurrences[0], "zygosity").is_empty());
    assert!(projection.row(&occurrences[0]).iter().all(|value| value.raw == "BRCA1" || value.raw == " TP53 "));
}

#[test]
fn occurrences_that_were_not_requested_are_not_projected() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let projection = AnnotationProjection::build(
        &dataset.raw_data,
        &lookups,
        ["hugo_symbol"],
        vec![occurrences[1]]
    );
    assert!(projection.row(&occurrences[0]).is_empty());
    assert!(!projection.row(&occurrences[1]).is_empty());
    assert!(projection.row(&Uuid::from_u128(u128::MAX)).is_empty());
}

#[test]
fn without_names_nothing_is_projected() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let projection = AnnotationProjection::build(&dataset.raw_data, &lookups, [], occurrences.clone());
    assert!(projection.row(&occurrences[0]).is_empty());
}

#[test]
fn the_raw_text_is_borrowed_from_the_dataset() {
    let Fixture { dataset, occurrences } = fixture();
    let lookups = crate::common::build_lookups(&dataset);
    let projection = AnnotationProjection::build(&dataset.raw_data, &lookups, ["hugo_symbol"], occurrences.clone());
    let value = &projection.values(&occurrences[0], "hugo_symbol")[0];
    let source = dataset.raw_data.annotations
        .values()
        .find(|record| record.id == value.annotation_id)
        .expect("annotation record");
    assert!(std::ptr::eq(value.raw.as_ptr(), source.annotation_value.as_ptr()));
}
