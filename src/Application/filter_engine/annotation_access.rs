//! Reads typed values out of the annotations of one occurrence. Shared by the filters.
use crate::Domain::Annotation::{ AnnotationValuesByName, TypedAnnotationValue, Zygosity };

pub(crate) fn extract_genes(annotations: &AnnotationValuesByName) -> Vec<String> {
    annotations
        .get("hugo_symbol")
        .map(|values| {
            values
                .iter()
                .filter_map(|value| {
                    match &value.interpreted_value {
                        Some(TypedAnnotationValue::String(gene)) => Some(gene.clone()),
                        _ => None,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn extract_zygosity(annotations: &AnnotationValuesByName) -> Option<Zygosity> {
    annotations
        .get("zygosity")?
        .first()
        .and_then(|value| {
            match value.interpreted_value {
                Some(TypedAnnotationValue::Zygosity(zygosity)) => Some(zygosity),
                _ => None,
            }
        })
}

pub(crate) fn annotation_integer(annotations: &AnnotationValuesByName, name: &str) -> Option<i64> {
    annotations
        .get(name)?
        .first()
        .and_then(|value| {
            match value.interpreted_value {
                Some(TypedAnnotationValue::Integer(number)) => Some(number),
                _ => None,
            }
        })
}

pub(crate) fn sequence_ontology_terms(
    annotations: &AnnotationValuesByName
) -> impl Iterator<Item = &str> {
    annotations
        .get("sequence_ontology")
        .into_iter()
        .flatten()
        .filter_map(|value| {
            match &value.interpreted_value {
                Some(TypedAnnotationValue::String(term)) => Some(term.as_str()),
                _ => None,
            }
        })
}
