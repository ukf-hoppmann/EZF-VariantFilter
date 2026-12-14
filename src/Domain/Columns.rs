//! The column definition of the variant table (`TASK-052`): which columns the loaded dataset has,
//! where their values sit in a row, and of which type they are.
//!
//! The definition depends on the dataset alone, so it is built once when the dataset is loaded
//! (as part of [`SnvLookups`](super::SnvLookups), R-CACHE-4) and only read afterwards. The UI asks
//! for it once per load generation, before it asks for the first page of rows.
use super::Annotation::{ AnnotationKind, ZYGOSITY_VALUES, annotation_kind };
use serde::Serialize;
use std::collections::BTreeSet;
use uuid::Uuid;

/// The built-in fields of a variant, in column order, with their type.
const VARIANT_FIELDS: [(&str, ColumnType); 6] = [
    ("chromosome", ColumnType::Text),
    ("start_position", ColumnType::Number),
    ("end_position", ColumnType::Number),
    ("reference_allele", ColumnType::Text),
    ("alt_allele", ColumnType::Text),
    ("variant_type", ColumnType::Text),
];

/// Where a column belongs; the UI builds the column groups of the grid head from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnGroup {
    /// A field of the variant itself.
    Variant,
    /// An annotation that is the same for every patient (the variant holds it once).
    General,
    /// An annotation that has its own value for each patient; the second path member is the
    /// patient id.
    Specific,
}

/// The type of the values of a column. Where the backend does not know the type it is `Text`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnType {
    Number,
    Text,
    Boolean,
    /// A text of a closed set; the set is `values` of the column.
    Enum,
}

/// One column of the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnvColumn {
    /// Unique. The place of the value in a row and the name of the column in a table query:
    /// `["variant", field]`, `["general", name]`, or `["specific", patient_id, name]`.
    pub path: Vec<String>,
    pub group: ColumnGroup,
    /// The display name: the annotation name of the database, or the name of the variant field.
    pub label: String,
    #[serde(rename = "type")]
    pub column_type: ColumnType,
    /// The possible values; only for the type `enum`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

/// The type of the annotation `name` as far as the backend knows it.
fn annotation_column(name: &str) -> (ColumnType, Option<Vec<String>>) {
    match annotation_kind(name) {
        AnnotationKind::Zygosity =>
            (ColumnType::Enum, Some(ZYGOSITY_VALUES.iter().map(|value| (*value).to_owned()).collect())),
        AnnotationKind::Integer => (ColumnType::Number, None),
        AnnotationKind::Boolean => (ColumnType::Boolean, None),
        AnnotationKind::String => (ColumnType::Text, None),
    }
}

/// The columns of a loaded dataset, in the order the table lists them: the variant fields, the
/// general annotations alphabetically, then for each patient its patient-specific annotations
/// alphabetically. Immutable once built.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnvColumns {
    columns: Vec<SnvColumn>,
}

impl SnvColumns {
    /// Builds the definition from the distinct general and patient-specific annotation names of
    /// the dataset and its `patients` (in the order they are listed).
    pub fn build(
        general_names: &BTreeSet<String>,
        specific_names: &BTreeSet<String>,
        patients: &[Uuid]
    ) -> Self {
        let mut columns = Vec::with_capacity(
            VARIANT_FIELDS.len() + general_names.len() + specific_names.len() * patients.len()
        );
        for (field, column_type) in VARIANT_FIELDS {
            columns.push(SnvColumn {
                path: vec!["variant".to_owned(), field.to_owned()],
                group: ColumnGroup::Variant,
                label: field.to_owned(),
                column_type,
                values: None,
            });
        }
        for name in general_names {
            let (column_type, values) = annotation_column(name);
            columns.push(SnvColumn {
                path: vec!["general".to_owned(), name.clone()],
                group: ColumnGroup::General,
                label: name.clone(),
                column_type,
                values,
            });
        }
        for patient in patients {
            for name in specific_names {
                let (column_type, values) = annotation_column(name);
                columns.push(SnvColumn {
                    path: vec!["specific".to_owned(), patient.to_string(), name.clone()],
                    group: ColumnGroup::Specific,
                    label: name.clone(),
                    column_type,
                    values,
                });
            }
        }
        Self { columns }
    }

    pub fn as_slice(&self) -> &[SnvColumn] {
        &self.columns
    }
}
