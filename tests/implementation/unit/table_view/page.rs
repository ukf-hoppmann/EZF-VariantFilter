//! A page of the table view: the slice of the ordered rows (variants), each row read from the
//! dataset by lookup in the form `variant` / `general` / `specific.<patient>` (`TASK-053`).
use crate::common::FixtureBuilder;
use serde_json::{ Value, json };
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ RowRange, TablePageResponse, TableSource },
    Domain::{ Chromosome, SnvDataset, SnvLookups },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    /// Eight rows (variants) in a table order that is not the id order.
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
        builder.add_occurrence(variant, analysis, "het", &[("hugo_symbol", "GENE")]);
        ids.push(variant);
    }
    ids.reverse();
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, view: ids }
}

fn page(data: &Data, start: usize, end: usize) -> TablePageResponse<'_> {
    TablePageResponse::new(&data.dataset, &data.lookups, 4, TableSource::Loaded, &data.view, RowRange { start, end })
}

fn written(page: &TablePageResponse<'_>) -> Value {
    serde_json::to_value(page).expect("serializes")
}

fn row_ids(page: &TablePageResponse<'_>) -> Vec<Uuid> {
    page.rows.iter().map(|row| row.variant_id).collect()
}

#[test]
fn a_page_is_the_slice_of_the_view_with_the_total_the_offset_and_the_generation() {
    let data = data();
    let response = page(&data, 2, 5);
    assert_eq!(response.total, 8);
    assert_eq!(response.offset, 2);
    assert_eq!(row_ids(&response), &data.view[2..5]);
    let json = written(&response);
    assert_eq!(json["generation"], 4);
    assert_eq!(json["source"], "loaded");
    assert_eq!(json["rows"].as_array().expect("rows").len(), 3);
    assert_eq!(json["rows"][0]["variant_id"], data.view[2].to_string());
    assert!(json.get("raw_data").is_none() && json.get("variant_ids").is_none());
}

#[test]
fn pages_of_the_view_cover_it_exactly_once() {
    let data = data();
    let mut seen = Vec::new();
    for start in (0..8).step_by(3) {
        seen.extend(row_ids(&page(&data, start, start + 3)));
    }
    assert_eq!(seen, data.view);
}

#[test]
fn a_range_past_the_end_is_shortened_and_a_start_past_the_end_gives_an_empty_page() {
    let data = data();
    let last = page(&data, 6, 100);
    assert_eq!(row_ids(&last), &data.view[6..]);
    assert_eq!(last.total, 8);

    let beyond = page(&data, 50, 60);
    assert!(beyond.rows.is_empty());
    assert_eq!(beyond.total, 8);
    assert_eq!(beyond.offset, 8);
    assert_eq!(written(&beyond)["rows"], json!([]));
}

#[test]
fn an_empty_view_gives_an_empty_page_with_total_zero() {
    let data = data();
    let response = TablePageResponse::new(&data.dataset, &data.lookups, 1, TableSource::Filtered, &[], RowRange { start: 0, end: 100 });
    assert_eq!(response.total, 0);
    assert!(response.rows.is_empty());
    assert_eq!(written(&response)["source"], "filtered");
}

/// A trio-like family: the index, the father, and the mother.
struct Family {
    dataset: SnvDataset,
    lookups: SnvLookups,
    index: Uuid,
    father: Uuid,
    mother: Uuid,
    /// The variant all three carry, and the one only the index carries.
    shared: Uuid,
    alone: Uuid,
}

fn family() -> Family {
    let mut builder = FixtureBuilder::default();
    let (index, index_analysis) = builder.add_patient_with_analysis();
    let (father, father_analysis) = builder.add_patient_with_analysis();
    let (mother, mother_analysis) = builder.add_patient_with_analysis();
    let shared = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let alone = builder.add_variant(Chromosome::Two, 7, "C", "T");
    // The general annotations differ between the patients for `sequence_ontology` and agree for
    // `hugo_symbol`; the specific ones are the patient's own.
    let a = builder.add_occurrence(shared, index_analysis, "hom", &[("t_alt_count", "52"), ("t_ref_count", "0"), ("is_hotspot", "false")]);
    builder.add_annotation(a, "hugo_symbol", "TESTGENE1");
    builder.add_annotation(a, "sequence_ontology", "stop_gained");
    let b = builder.add_occurrence(shared, father_analysis, "het", &[("t_alt_count", "20"), ("t_ref_count", "21")]);
    builder.add_annotation(b, "hugo_symbol", "TESTGENE1");
    builder.add_annotation(b, "sequence_ontology", "missense_variant");
    let c = builder.add_occurrence(shared, mother_analysis, "het", &[("t_alt_count", "11"), ("t_ref_count", "9")]);
    builder.add_annotation(c, "hugo_symbol", "TESTGENE1");
    builder.add_annotation(c, "sequence_ontology", "missense_variant");
    builder.add_occurrence(alone, index_analysis, "het", &[("t_alt_count", "30")]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Family { dataset, lookups, index, father, mother, shared, alone }
}

fn family_page(family: &Family) -> Value {
    let rows = [family.shared, family.alone];
    let response = TablePageResponse::new(&family.dataset, &family.lookups, 1, TableSource::Loaded, &rows, RowRange { start: 0, end: 10 });
    written(&response)
}

#[test]
fn a_row_holds_the_variant_the_general_lists_and_the_specific_values_of_each_patient() {
    let family = family();
    let page = family_page(&family);
    let row = &page["rows"][0];
    assert_eq!(row["variant_id"], family.shared.to_string());
    assert_eq!(
        row["variant"],
        json!({
            "chromosome": "7", "start_position": 100, "end_position": 100,
            "reference_allele": "A", "alt_allele": "G", "variant_type": "germline"
        })
    );
    // General: once per row, as lists; agreeing values appear once, differing ones as a union.
    assert_eq!(row["general"]["hugo_symbol"], json!(["TESTGENE1"]));
    assert_eq!(row["general"]["sequence_ontology"], json!(["missense_variant", "stop_gained"]));
    assert!(row["general"].get("zygosity").is_none() && row["general"].get("t_alt_count").is_none());
    // Specific: per patient, one typed value per name; nothing of it in `general`.
    assert_eq!(row["specific"][family.index.to_string()], json!({ "zygosity": "hom", "t_alt_count": 52, "t_ref_count": 0 }));
    assert_eq!(row["specific"][family.father.to_string()], json!({ "zygosity": "het", "t_alt_count": 20, "t_ref_count": 21 }));
    assert_eq!(row["specific"][family.mother.to_string()], json!({ "zygosity": "het", "t_alt_count": 11, "t_ref_count": 9 }));
}

#[test]
fn general_values_are_typed_like_their_column() {
    let family = family();
    let page = family_page(&family);
    // `is_hotspot` is a boolean annotation of the index only; a general list holds a bare boolean.
    assert_eq!(page["rows"][0]["general"]["is_hotspot"], json!([false]));
}

#[test]
fn a_missing_annotation_and_a_patient_without_the_variant_are_missing_keys() {
    let family = family();
    let page = family_page(&family);
    let row = &page["rows"][1];
    assert_eq!(row["variant_id"], family.alone.to_string());
    let specific = row["specific"].as_object().expect("an object");
    assert_eq!(specific.len(), 1, "only the index carries the variant");
    assert!(specific.contains_key(&family.index.to_string()));
    assert!(!specific.contains_key(&family.father.to_string()) && !specific.contains_key(&family.mother.to_string()));
    // The index has no t_ref_count here: the key is missing, not null.
    assert_eq!(row["specific"][family.index.to_string()], json!({ "zygosity": "het", "t_alt_count": 30 }));
    // No general annotation at all: the object is empty.
    assert_eq!(row["general"], json!({}));
    assert!(!page.to_string().contains("null"));
}

#[test]
fn a_value_that_does_not_fit_its_type_is_delivered_unchanged_as_text() {
    let mut builder = FixtureBuilder::default();
    let (patient, analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::One, 5, "A", "G");
    let occurrence = builder.add_occurrence(variant, analysis, "wt", &[("t_alt_count", "many")]);
    builder.add_annotation(occurrence, "is_hotspot", "maybe");
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let rows = [variant];
    let response = TablePageResponse::new(&dataset, &lookups, 1, TableSource::Loaded, &rows, RowRange { start: 0, end: 10 });
    let row = &written(&response)["rows"][0];
    assert_eq!(row["specific"][patient.to_string()], json!({ "zygosity": "wt", "t_alt_count": "many" }));
    assert_eq!(row["general"]["is_hotspot"], json!(["maybe"]));
}

#[test]
fn a_zygosity_is_written_in_the_spelling_of_the_column_definition() {
    let mut builder = FixtureBuilder::default();
    let (patient, analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::One, 5, "A", "G");
    builder.add_occurrence(variant, analysis, " HOM ", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let rows = [variant];
    let response = TablePageResponse::new(&dataset, &lookups, 1, TableSource::Loaded, &rows, RowRange { start: 0, end: 10 });
    assert_eq!(written(&response)["rows"][0]["specific"][patient.to_string()]["zygosity"], "hom");
}

#[test]
fn a_row_id_the_dataset_does_not_know_is_a_row_without_values() {
    let data = data();
    let foreign = [Uuid::from_u128(u128::MAX)];
    let response = TablePageResponse::new(&data.dataset, &data.lookups, 1, TableSource::Loaded, &foreign, RowRange { start: 0, end: 10 });
    assert_eq!(response.total, 1);
    let row = &written(&response)["rows"][0];
    assert!(row.get("variant").is_none());
    assert_eq!(row["general"], json!({}));
    assert_eq!(row["specific"], json!({}));
}
