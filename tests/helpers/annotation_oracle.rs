//! The plain interpretation of the annotations of one occurrence, grouped by annotation name.
//! The tests compare the production lookups and projections against it.
use std::collections::HashMap;
use uuid::Uuid;
use VariantFilter::Domain::{ AnnotationValue, SnvRawData, interpret_annotation };

pub type AnnotationValuesByName = HashMap<String, Vec<AnnotationValue>>;

pub fn annotations_for_occurrence(
    raw: &SnvRawData,
    occurrence_id: Uuid
) -> Result<AnnotationValuesByName, String> {
    if !raw.analysis_specific_variants.contains_key(&occurrence_id) {
        return Err(format!("analysis_specific_variants.id {occurrence_id} was not found"));
    }
    raw.validate().map_err(|error| error.to_string())?;

    let mut grouped = AnnotationValuesByName::new();
    for annotation_map in raw.annotation_maps
        .values()
        .filter(|annotation_map| annotation_map.analysis_specific_variant_id == occurrence_id) {
        let annotation = &raw.annotations[&annotation_map.annotation_id];
        grouped
            .entry(annotation.annotation_name.clone())
            .or_default()
            .push(
                interpret_annotation(
                    annotation.id,
                    &annotation.annotation_name,
                    &annotation.annotation_value
                )
            );
    }
    for values in grouped.values_mut() {
        values.sort_by_key(|value| value.annotation_id);
    }
    Ok(grouped)
}
