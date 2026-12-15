//! A page of the table view: a slice of the ordered ids, written as rows (`TASK-053`).
//!
//! The rows are read from the SNV cache's dataset by the ids of the slice (R-CACHE-1) through the
//! lookups (R-CACHE-4); nothing is built over the whole dataset and nothing is copied: texts are
//! borrowed from the dataset. A row has the form of the column definition (`GET /getSnvColumns`):
//! `variant` (the fields of the variant), `general` (a list of values per annotation name, the
//! union of the patients' values), and `specific.<patient_id>` (one value per annotation name).
//! A value is typed like its column ([`Cell`]); one that does not fit is delivered unchanged as
//! text. A missing annotation is a missing key, and a patient that does not carry the variant has
//! no entry in `specific`.
use super::{ TableSource, columns::variant_type_label, query::RowRange };
use crate::Domain::{ Cell, SnvDataset, SnvLookups };
use serde::Serialize;
use std::collections::BTreeMap;
use uuid::Uuid;

/// The fields of the variant of a row (the columns `["variant", <field>]`).
#[derive(Debug, Serialize)]
pub struct VariantPart<'a> {
    pub chromosome: &'a str,
    pub start_position: i64,
    pub end_position: i64,
    pub reference_allele: &'a str,
    pub alt_allele: &'a str,
    pub variant_type: &'a str,
}

/// One row of the table: a variant.
#[derive(Debug, Serialize)]
pub struct TableRow<'a> {
    /// The row identity: the id of the variant that stands for the SNV class.
    pub variant_id: Uuid,
    /// Absent only for a row id the dataset does not know a simple variant for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<VariantPart<'a>>,
    /// Per annotation name the values that are general (the same for every patient); several
    /// when the patients differ (their union), ordered by text. An annotation the variant lacks
    /// has no key.
    pub general: BTreeMap<&'a str, Vec<Cell<'a>>>,
    /// Per patient that carries the variant, per patient-specific annotation name one value.
    pub specific: BTreeMap<Uuid, BTreeMap<&'a str, Cell<'a>>>,
}

/// The response of one page request.
#[derive(Debug, Serialize)]
pub struct TablePageResponse<'a> {
    /// Where the rows come from: `loaded` or `filtered`.
    pub source: TableSource,
    /// The number of rows of the table view (after the table filter), not of the page.
    pub total: usize,
    /// The zero-based index in the table view of the first row of the page.
    pub offset: usize,
    /// The load generation of the dataset the rows were read from; the UI compares it with the
    /// one of `GET /getSnvColumns` and fetches the columns again when it differs.
    pub generation: u64,
    /// The rows of the page in table order.
    pub rows: Vec<TableRow<'a>>,
}

impl<'a> TablePageResponse<'a> {
    /// The page `range` of `view_ids`. A range that reaches past the end is shortened; one that
    /// starts past the end gives an empty page, which still reports the total.
    pub fn new(
        dataset: &'a SnvDataset,
        lookups: &SnvLookups,
        generation: u64,
        source: TableSource,
        view_ids: &[Uuid],
        range: RowRange
    ) -> Self {
        let total = view_ids.len();
        let start = range.start.min(total);
        let end = range.end.min(total).max(start);
        let rows = view_ids[start..end]
            .iter()
            .map(|row| read_row(dataset, lookups, row))
            .collect();
        Self { source, total, offset: start, generation, rows }
    }
}

/// Reads one row from the dataset by lookup.
fn read_row<'a>(dataset: &'a SnvDataset, lookups: &SnvLookups, row: &Uuid) -> TableRow<'a> {
    let raw = &dataset.raw_data;

    let variant = lookups
        .simple_variant_id(row)
        .and_then(|id| raw.simple_variants.get(&id))
        .map(|simple_variant| VariantPart {
            chromosome: simple_variant.chromosome.label(),
            start_position: simple_variant.start_position,
            end_position: simple_variant.end_position,
            reference_allele: &simple_variant.reference_allele,
            alt_allele: &simple_variant.alt_allele,
            variant_type: variant_type_label(simple_variant.variant_type),
        });

    // The values of a name, by raw text so that the order is stable and the same text counts once.
    let mut by_name: BTreeMap<&'a str, BTreeMap<&'a str, Cell<'a>>> = BTreeMap::new();
    for annotation in lookups.general_ids(row).iter().filter_map(|id| raw.annotations.get(id)) {
        let name = annotation.annotation_name.as_str();
        let value = annotation.annotation_value.as_str();
        by_name.entry(name).or_default().entry(value).or_insert_with(||
            Cell::of_annotation(name, value).0
        );
    }
    let general = by_name
        .into_iter()
        .map(|(name, values)| (name, values.into_values().collect()))
        .collect();

    let mut specific = BTreeMap::new();
    for patient in lookups.patients() {
        // A patient that does not carry the variant has no entry (its cells stay empty).
        if lookups.row_occurrence(patient, row).is_none() {
            continue;
        }
        let cells = lookups
            .row_specific_ids(patient, row)
            .iter()
            .filter_map(|id| raw.annotations.get(id))
            .map(|annotation| {
                let name = annotation.annotation_name.as_str();
                (name, Cell::of_annotation(name, &annotation.annotation_value).0)
            })
            .collect();
        specific.insert(*patient, cells);
    }

    TableRow { variant_id: *row, variant, general, specific }
}
