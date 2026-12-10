/// Loads SNV (Single Nucleotide Variant) data from a source and publishes it to a cache.
///
/// This function orchestrates the entire SNV data loading workflow:
/// 1. Validates the load request against the authenticated user
/// 2. Initiates a cache transaction with a load ticket
/// 3. Retrieves raw SNV data from the provided source
/// 4. Validates that analysis selections match the requested patients
/// 5. Publishes the loaded data to the cache
///
/// # Arguments
///
/// * `source` - The data source implementation that provides SNV data
/// * `cache` - The cache store implementation for persisting loaded data
/// * `request` - The load request containing user ID, session key, and patient IDs
/// * `authenticated_user` - The currently authenticated user's ID for verification
///
/// # Returns
///
/// * `Ok(SnvLoadResponse)` - A response containing load status, variant count, annotation names,
///   and any warnings that occurred during the load process
/// * `Err(VariantFilterError)` - An error indicating what went wrong during validation, loading,
///   or cache operations. If an error occurs after cache initialization, an attempt is made
///   to abort the transaction.
///
/// # Errors
///
/// Returns a `VariantFilterError` if:
/// - The requesting user does not match the authenticated user
/// - The patient ID list is empty or contains duplicates
/// - The data source fails to load data
/// - Analysis selections don't match the ticket's patient list
/// - Cache operations fail
/// - Raw data is missing or invalid
/// - Model validation fails
use crate::{
    Application::cache::SnvCacheStore,
    Application::cancellation::CancellationProbe,
    Application::snvloader::normalize_snv_payload,
    Domain::{
        PatientRecord,
        PatientSpecificNames,
        SnvDataset,
        SnvLookups,
        SnvRawData,
        VariantFilterError,
    },
};
use crate::Domain::SnvLoad::{
    AnalysisSelection,
    LoadFacts,
    LoadedPatient,
    LoadSnvDataRequest,
    SnvLoadCommand,
    SnvLoadResponse,
    SnvLoadStatus,
    SnvLoadTicket,
    SnvLoadWarning,
    SnvLoadWarningCode,
};
use serde_json::Value;
use std::{ collections::{ HashMap, HashSet }, time::Instant };
use uuid::Uuid;

/// Port for reading the raw SNV payload of the requested patients. A failure is returned as
/// [`VariantFilterError::LoadFailed`] (internal failure; the cause goes into the detail).
pub trait SnvLoadSource: Send + Sync {
    fn load(&self, user_id: &str, patient_ids: &[Uuid]) -> Result<String, VariantFilterError>;
}

fn load_failed(detail: String) -> VariantFilterError {
    VariantFilterError::LoadFailed { detail }
}

fn validate_request(
    request: &LoadSnvDataRequest,
    authenticated_user: &str
) -> Result<(), VariantFilterError> {
    if request.user_id != authenticated_user {
        return Err(VariantFilterError::OwnerMismatch {
            detail: "SNV load session owner does not match authenticated user".to_owned(),
        });
    }
    if request.patient_ids.is_empty() {
        return Err(VariantFilterError::MissingPatientIds {
            detail: "patient_ids must not be empty".to_owned(),
        });
    }
    let unique: HashSet<_> = request.patient_ids.iter().collect();
    if unique.len() != request.patient_ids.len() {
        return Err(VariantFilterError::DuplicatePatientIds {
            detail: "patient_ids contains at least one duplicate UUID".to_owned(),
        });
    }
    Ok(())
}

/// `Cancelled` if the host cancelled the call; `point` names where it was noticed (R-CONC-5).
fn ensure_not_cancelled(
    cancel: &dyn CancellationProbe,
    point: &str
) -> Result<(), VariantFilterError> {
    if cancel.is_cancelled() {
        return Err(VariantFilterError::Cancelled { detail: format!("SNV load cancelled {point}") });
    }
    Ok(())
}

pub(crate) fn elapsed_millis(started: Instant) -> u64 {
    started
        .elapsed()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

pub(crate) fn abort_with_error(
    cache: &dyn SnvCacheStore,
    ticket: &SnvLoadTicket,
    error: VariantFilterError
) -> VariantFilterError {
    match cache.abort_load(ticket) {
        Ok(()) => error,
        Err(abort) => load_failed(format!("{error}; SNV abort failed: {abort}")),
    }
}

pub fn load_snvs_with(
    source: &dyn SnvLoadSource,
    cache: &dyn SnvCacheStore,
    request: &LoadSnvDataRequest,
    authenticated_user: &str,
    specific: &PatientSpecificNames,
    cancel: &dyn CancellationProbe
) -> Result<SnvLoadResponse, VariantFilterError> {
    validate_request(request, authenticated_user)?;
    ensure_not_cancelled(cancel, "before the database was asked")?;

    let started = Instant::now();
    let ticket = cache
        .begin_load(&request.session_key, &request.user_id, request.patient_ids.clone())?;

    let payload = match source.load(authenticated_user, &request.patient_ids) {
        Ok(result) => result,
        Err(source) => {
            return Err(abort_with_error(cache, &ticket, source));
        }
    };

    if let Err(cancelled) = ensure_not_cancelled(cancel, "before the data was published") {
        return Err(abort_with_error(cache, &ticket, cancelled));
    }

    let read_result = normalize_snv_payload(&payload)
        .map_err(|error| abort_with_error(cache, &ticket, error))?;
    let command = SnvLoadCommand {
        ticket,
        raw_data: read_result.raw_data,
        selections: read_result.selections,
    };

    if command.selections.iter().any(|selection| selection.analysis_id.is_none()) {
        cache.abort_load(&command.ticket)?;
        let mut response = build_not_loaded_response(&command);
        response.duration_ms = elapsed_millis(started);
        return Ok(response);
    }

    let selected_patients: Vec<_> = command.selections
        .iter()
        .map(|selection| selection.patient_id)
        .collect();
    if selected_patients != command.ticket.patient_ids {
        let mismatch = load_failed(
            "SNV analysis selections do not match the load ticket patients".to_owned()
        );
        return Err(abort_with_error(cache, &command.ticket, mismatch));
    }

    let ticket = command.ticket.clone();
    let mut response = publish_loaded(cache, command, specific)
        .map_err(|error| abort_with_error(cache, &ticket, error))?;
    response.duration_ms = elapsed_millis(started);
    Ok(response)
}

pub fn selection_warnings(command: &SnvLoadCommand) -> Vec<SnvLoadWarning> {
    command.selections
        .iter()
        .filter_map(|selection| {
            selection.analysis_id.map(|analysis_id| SnvLoadWarning {
                code: SnvLoadWarningCode::TemporaryAnalysisAutoSelection,
                patient_id: Some(selection.patient_id),
                analysis_id: Some(analysis_id),
                message: format!(
                    "Für Patient {} wurde vorübergehend automatisch analyses[0] mit der Analyse-ID {} ausgewählt, weil die UI noch keine Analyseauswahl übermittelt.",
                    selection.patient_id,
                    analysis_id
                ),
            })
        })
        .collect()
}

/// The warnings that belong to the whole load and to no patient: an empty list of
/// patient-specific annotations, and general annotations whose values differ between patients
/// (one warning with the number of variants and a few variant ids, no values: R-SEC-2).
pub fn load_wide_warnings(lookups: &SnvLookups, specific: &PatientSpecificNames) -> Vec<SnvLoadWarning> {
    let mut warnings = Vec::new();
    if specific.is_empty() {
        log::warn!(target: "VariantFilter", "the list of patient-specific annotations is empty; every annotation is treated as general");
        warnings.push(SnvLoadWarning {
            code: SnvLoadWarningCode::PatientSpecificAnnotationsEmpty,
            patient_id: None,
            analysis_id: None,
            message: "Die Liste annotations.patient_specific in der Konfiguration ist leer. Alle Annotationen gelten als allgemein; patientenspezifische Werte wie die Zygosität werden nicht je Patient getrennt.".to_owned(),
        });
    }
    let (count, sample) = lookups.general_mismatches();
    if count > 0 {
        let examples = sample.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
        warnings.push(SnvLoadWarning {
            code: SnvLoadWarningCode::GeneralAnnotationMismatch,
            patient_id: None,
            analysis_id: None,
            message: format!(
                "Bei {count} Varianten weichen allgemeine Annotationen zwischen den Patienten ab; die Zeile zeigt alle Werte. Beispiele (Varianten-IDs): {examples}."
            ),
        });
    }
    warnings
}

/// The patients of a response: each selection with the display fields of its patient record,
/// looked up in the dataset of the `raw` sub-cache (R-CACHE-1). A selection whose patient the
/// dataset does not hold is an inconsistent load.
pub fn loaded_patients(
    selections: &[AnalysisSelection],
    patients: &HashMap<Uuid, PatientRecord>
) -> Result<Vec<LoadedPatient>, VariantFilterError> {
    selections
        .iter()
        .map(|selection| {
            let record = patients
                .get(&selection.patient_id)
                .ok_or_else(|| load_failed(
                    format!("patient {} of the load is not in the loaded dataset", selection.patient_id)
                ))?;
            Ok(LoadedPatient {
                patient_id: selection.patient_id,
                analysis_id: selection.analysis_id,
                primary_hospital_id: record.primary_hospital_id.clone(),
                first_name: record.first_name.clone(),
                last_name: record.last_name.clone(),
            })
        })
        .collect()
}

pub fn build_not_loaded_response(command: &SnvLoadCommand) -> SnvLoadResponse {
    let warnings = command.selections
        .iter()
        .filter(|selection| selection.analysis_id.is_none())
        .map(|selection| SnvLoadWarning {
            code: SnvLoadWarningCode::NoAnalysisFound,
            patient_id: Some(selection.patient_id),
            analysis_id: None,
            message: format!(
                "Für Patient {} wurde keine Analyse gefunden. Der gesamte Load wurde nicht ausgeführt; der bisherige Cache bleibt unverändert.",
                selection.patient_id
            ),
        })
        .collect();

    SnvLoadResponse {
        status: SnvLoadStatus::NotLoaded,
        load_id: None,
        generation: None,
        patients: Vec::new(),
        variant_count: 0,
        annotation_names: Vec::new(),
        duration_ms: 0,
        warnings,
    }
}

pub fn publish_loaded(
    cache: &dyn SnvCacheStore,
    command: SnvLoadCommand,
    specific: &PatientSpecificNames
) -> Result<SnvLoadResponse, VariantFilterError> {
    let raw_value: Value = command.raw_data
        .clone()
        .ok_or_else(|| load_failed("successful SNV load has no raw data".to_owned()))?;
    let raw_data: SnvRawData = serde_json
        ::from_value(raw_value)
        .map_err(|error| load_failed(format!("invalid SNV raw-data transport: {error}")))?;
    let dataset = SnvDataset::try_from_raw_data(raw_data).map_err(|error|
        load_failed(format!("invalid SNV model: {error}"))
    )?;
    // R-CACHE-4: the lookup data of the dataset is built here, before the cache lock is taken.
    let lookups = SnvLookups::build(&dataset, specific).map_err(|error|
        load_failed(format!("invalid SNV model: {error}"))
    )?;
    let variant_count = dataset.raw_data.variants.len();
    let annotation_names: Vec<String> = lookups.annotation_names().iter().cloned().collect();
    let mut warnings = selection_warnings(&command);
    warnings.extend(load_wide_warnings(&lookups, specific));
    // The response is built from the same data the session keeps (R-CACHE-6).
    let facts = LoadFacts { patients: command.selections.clone(), warnings: warnings.clone() };
    let patients = loaded_patients(&command.selections, &dataset.raw_data.patients)?;
    let entry = cache.publish(
        command.ticket.clone(),
        command.ticket.patient_ids.clone(),
        dataset,
        lookups,
        facts
    )?;

    Ok(SnvLoadResponse {
        status: SnvLoadStatus::Loaded,
        load_id: Some(entry.load_id),
        generation: Some(entry.generation),
        patients,
        variant_count,
        annotation_names,
        duration_ms: 0,
        warnings,
    })
}
