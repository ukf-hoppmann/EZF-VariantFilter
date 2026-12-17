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
use std::collections::HashMap;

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

/// The distinct annotations of the payload, keyed by id, and the id of every `index` the lists
/// refer to. Each record is `{index, id, annotation_name, annotation_value}`.
fn annotation_dictionary(
    root: &mut Map<String, Value>
) -> Result<(Value, HashMap<u64, String>), VariantFilterError> {
    let records = match root.remove("annotations") {
        None => Vec::new(),
        Some(Value::Array(records)) => records,
        Some(_) => {
            return Err(invalid_payload("annotations must be an array".into()));
        }
    };
    let mut by_id = Map::new();
    let mut id_of_index: HashMap<u64, String> = HashMap::with_capacity(records.len());
    for record in records {
        let Value::Object(mut object) = record else {
            return Err(invalid_payload("annotations record must be an object".into()));
        };
        let index = object
            .remove("index")
            .and_then(|value| value.as_u64())
            .ok_or_else(|| invalid_payload("annotations.index is missing".into()))?;
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid_payload("record ID is missing".into()))?;
        if id_of_index.insert(index, id.clone()).is_some() {
            return Err(invalid_payload(format!("annotations.index {index} is not unique")));
        }
        by_id.insert(id, Value::Object(object));
    }
    Ok((Value::Object(by_id), id_of_index))
}

/// The annotation lists of `field` (`[{<key>, ids: [index, ...]}]`) as `{<key>: [annotation id,
/// ...]}`, each list ordered by id. An index without an annotation, or a key given twice, is an
/// invalid payload.
fn annotation_lists(
    root: &mut Map<String, Value>,
    field: &str,
    key: &str,
    id_of_index: &HashMap<u64, String>
) -> Result<Value, VariantFilterError> {
    let records = match root.remove(field) {
        None => Vec::new(),
        Some(Value::Array(records)) => records,
        Some(_) => {
            return Err(invalid_payload(format!("{field} must be an array")));
        }
    };
    let mut lists = Map::new();
    for record in records {
        let owner = record
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| invalid_payload(format!("{field}.{key} is missing")))?;
        let indexes = record
            .get("ids")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid_payload(format!("{field}.ids must be an array")))?;
        let mut ids: Vec<&str> = Vec::with_capacity(indexes.len());
        for index in indexes {
            let id = index
                .as_u64()
                .and_then(|index| id_of_index.get(&index))
                .ok_or_else(|| {
                    invalid_payload(format!("{field}.ids refers to an unknown annotation index"))
                })?;
            ids.push(id);
        }
        ids.sort_unstable();
        ids.dedup();
        let ids = Value::Array(ids.into_iter().map(|id| Value::String(id.to_owned())).collect());
        if lists.insert(owner.to_owned(), ids).is_some() {
            return Err(invalid_payload(format!("{field}.{key} {owner} is given twice")));
        }
    }
    Ok(Value::Object(lists))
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
    let (annotations, id_of_index) = annotation_dictionary(&mut root)?;
    normalized.insert("annotations".into(), annotations);
    normalized.insert(
        "variant_annotations".into(),
        annotation_lists(&mut root, "variant_annotations", "variant_id", &id_of_index)?
    );
    normalized.insert(
        "occurrence_annotations".into(),
        annotation_lists(&mut root, "occurrence_annotations", "occurrence_id", &id_of_index)?
    );

    Ok(SnvLoadReadResult {
        raw_data: Some(Value::Object(normalized)),
        selections,
    })
}
