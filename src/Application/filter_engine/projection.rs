//! The annotation values the active filters read, for the occurrences they look at only.
//!
//! The plain interpretation (`interpret_annotation`, applied to every annotation of an
//! occurrence) copies all of them. The projection keeps the declared names of the given occurrences only, and
//! borrows the raw text from the dataset. Values of one name are ordered by annotation id, so
//! "the first value" means the same as in the plain interpretation.
use crate::Domain::{
    Annotation::{ TypedValueRef, interpret_annotation_ref },
    RawData::SnvRawData,
    SnvLookups,
};
use std::collections::HashMap;
use uuid::Uuid;

/// One annotation value of one occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectedValue<'a> {
    pub annotation_id: Uuid,
    /// The raw value, byte for byte.
    pub raw: &'a str,
    /// The interpretation by the name's kind; `None` when it fails.
    pub typed: Option<TypedValueRef<'a>>,
    column: usize,
}

#[derive(Debug)]
pub struct AnnotationProjection<'a> {
    names: Vec<String>,
    rows: HashMap<Uuid, Vec<ProjectedValue<'a>>>,
}

impl<'a> AnnotationProjection<'a> {
    /// Projects `names` for `occurrences`. The annotations of an occurrence are found through
    /// the occurrence index of `lookups`, so the work is proportional to the occurrences and not
    /// to all annotations of the dataset.
    pub fn build<'n>(
        raw: &'a SnvRawData,
        lookups: &SnvLookups,
        names: impl IntoIterator<Item = &'n str>,
        occurrences: impl IntoIterator<Item = Uuid>
    ) -> Self {
        let mut names: Vec<String> = names.into_iter().map(str::to_owned).collect();
        names.sort_unstable();
        names.dedup();
        let mut rows: HashMap<Uuid, Vec<ProjectedValue<'a>>> = occurrences
            .into_iter()
            .map(|occurrence_id| (occurrence_id, Vec::new()))
            .collect();

        if !names.is_empty() {
            for (occurrence_id, row) in &mut rows {
                for annotation_id in lookups.annotation_ids(occurrence_id) {
                    let Some(annotation) = raw.annotations.get(&annotation_id) else {
                        continue;
                    };
                    let Some(column) = names.iter().position(|name| *name == annotation.annotation_name) else {
                        continue;
                    };
                    row.push(ProjectedValue {
                        annotation_id: annotation.id,
                        raw: &annotation.annotation_value,
                        typed: interpret_annotation_ref(
                            &annotation.annotation_name,
                            &annotation.annotation_value
                        ),
                        column,
                    });
                }
            }
            for row in rows.values_mut() {
                row.sort_by_key(|value| (value.column, value.annotation_id));
            }
        }
        Self { names, rows }
    }

    /// All projected values of the occurrence, ordered by name and annotation id; empty for an
    /// occurrence that was not requested.
    pub fn row(&self, occurrence_id: &Uuid) -> &[ProjectedValue<'a>] {
        self.rows.get(occurrence_id).map_or(&[], Vec::as_slice)
    }

    /// The values of `name` in `row`, ordered by annotation id.
    pub fn values_in<'r>(
        &self,
        row: &'r [ProjectedValue<'a>],
        name: &str
    ) -> &'r [ProjectedValue<'a>] {
        let Some(column) = self.names.iter().position(|candidate| candidate == name) else {
            return &[];
        };
        let start = row.partition_point(|value| value.column < column);
        let end = row.partition_point(|value| value.column <= column);
        &row[start..end]
    }

    /// The values of `name` of one occurrence.
    pub fn values(&self, occurrence_id: &Uuid, name: &str) -> &[ProjectedValue<'a>] {
        self.values_in(self.row(occurrence_id), name)
    }
}
