/// Reads and normalizes SNV (Single Nucleotide Variant) load data from the database.
///
/// This function retrieves SNV payload data from the database using the provided SQL expression
/// and patient IDs, then normalizes the JSON payload into a structured format.
///
/// # Arguments
///
/// * `sql_expression` - SQL query string to fetch SNV load data
/// * `patient_ids` - Slice of patient UUIDs to validate and process
/// * `connector` - Database client connection implementing the `Client` trait
///
/// # Returns
///
/// Returns `Result<SnvLoadReadResult, WeldsError>` containing:
/// - `Ok(SnvLoadReadResult)` with normalized SNV data and analysis selections on success
/// - `Err(WeldsError)` if database fetch fails, payload is missing, patient IDs are duplicated,
///   or payload normalization fails
///
/// # Errors
///
/// - `WeldsError::MigrationError` if patient IDs contain duplicates or JSON serialization fails
/// - `WeldsError::InsertFailed` if no payload is returned from the database query
/// - `WeldsError::MigrationError` if payload normalization encounters invalid data format
use serde_json::{ Map, Value };

use crate::Domain::{ SnvLoad::{ AnalysisSelection, SnvLoadReadResult }, VariantFilterError };

/// A malformed or unreadable payload is an internal failure of the load (`LoadFailed`).
fn invalid_payload(message: String) -> VariantFilterError {
    VariantFilterError::LoadFailed { detail: format!("invalid SNV payload: {message}") }
}

fn records_by_key(
    root: &mut Map<String, Value>,
    field: &str,
    key: impl Fn(&Map<String, Value>) -> Result<String, VariantFilterError>
) -> Result<Value, VariantFilterError> {
    let records = root
        .remove(field)
        .unwrap_or_else(|| Value::Array(Vec::new()))
        .as_array()
        .cloned()
        .ok_or_else(|| invalid_payload(format!("{field} must be an array")))?;
    let mut mapped = Map::new();
    for record in records {
        let object = record
            .as_object()
            .ok_or_else(|| {
                invalid_payload(format!("{field} record must be an object"))
            })?;
        mapped.insert(key(object)?, record);
    }
    Ok(Value::Object(mapped))
}

pub fn normalize_snv_payload(payload: &str) -> Result<SnvLoadReadResult, VariantFilterError> {
    let mut root = serde_json
        ::from_str::<Value>(payload)
        .map_err(|error| invalid_payload(error.to_string()))?
        .as_object()
        .cloned()
        .ok_or_else(|| invalid_payload("SNV payload must be an object".into()))?;
    let selections: Vec<AnalysisSelection> = serde_json
        ::from_value(root.remove("selections").unwrap_or_else(|| Value::Array(Vec::new())))
        .map_err(|error| invalid_payload(error.to_string()))?;

    let id_key = |record: &Map<String, Value>| {
        record
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid_payload("record ID is missing".into()))
    };
    let mut normalized = Map::new();
    for field in [
        "patients",
        "samples",
        "sequences",
        "analyses",
        "simple_variants",
        "analysis_specific_variants",
        "annotations",
    ] {
        normalized.insert(field.into(), records_by_key(&mut root, field, id_key)?);
    }
    normalized.insert(
        "seq_ana_maps".into(),
        records_by_key(&mut root, "seq_ana_maps", |record| {
            let analysis = record
                .get("analysis_id")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid_payload("seq_ana_maps.analysis_id is missing".into())
                })?;
            let sequence = record
                .get("sequence_id")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid_payload("seq_ana_maps.sequence_id is missing".into())
                })?;
            Ok(format!("{analysis}:{sequence}"))
        })?
    );
    normalized.insert(
        "annotation_maps".into(),
        records_by_key(&mut root, "annotation_maps", |record| {
            let annotation = record
                .get("annotation_id")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid_payload(
                        "annotation_maps.annotation_id is missing".into()
                    )
                })?;
            let occurrence = record
                .get("analysis_specific_variant_id")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid_payload(
                        "annotation_maps.analysis_specific_variant_id is missing".into()
                    )
                })?;
            Ok(format!("{annotation}:{occurrence}"))
        })?
    );

    Ok(SnvLoadReadResult {
        raw_data: Some(Value::Object(normalized)),
        selections,
    })
}
