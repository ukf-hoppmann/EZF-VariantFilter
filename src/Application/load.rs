/// Loads the chosen analyses of the requested patients from a source and publishes them to a cache.
///
/// The workflow of [`load_snvs_with`]:
/// 1. Validates the request against the authenticated user (`selections` not empty, each patient
///    once)
/// 2. Asks the source to check every (patient, analysis) pair (the analysis belongs to the patient
///    and has SNV data); a faulty pair is a client error and nothing else happens
/// 3. Initiates a cache transaction with a load ticket
/// 4. Reads the raw SNV data of exactly the chosen analyses and checks that the payload answers
///    the pairs of the request
/// 5. Publishes the loaded data to the cache
///
/// The cancellation is checked before the check, before the ticket, after the data was read, and
/// after the dataset was built, directly before publishing; after the ticket was taken a
/// cancellation aborts it and nothing is published (R-CONC-5).
///
/// # Errors
///
/// Returns a `VariantFilterError` if:
/// - The requesting user does not match the authenticated user
/// - The selection list is empty or names a patient twice
/// - An analysis does not belong to its patient or has no SNV data
/// - The data source fails, or its payload does not hold the chosen analyses
/// - The call was cancelled
/// - Cache operations fail, or the raw data is invalid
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
    SelectionCheck,
    SnvLoadCommand,
    SnvLoadResponse,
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
    /// Checks every chosen pair in one small query before anything is loaded: whether the
    /// analysis belongs to the patient and whether it has SNV data. The answer holds one verdict
    /// per pair; a failure is [`VariantFilterError::LoadFailed`].
    fn check(
        &self,
        user_id: &str,
        selections: &[AnalysisSelection]
    ) -> Result<Vec<SelectionCheck>, VariantFilterError>;

    /// Reads the payload of exactly the chosen analyses (one per patient).
    fn load(
        &self,
        user_id: &str,
        selections: &[AnalysisSelection]
    ) -> Result<String, VariantFilterError>;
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
    if request.selections.is_empty() {
        return Err(VariantFilterError::MissingPatientIds {
            detail: "selections must not be empty".to_owned(),
        });
    }
    let unique: HashSet<_> = request.selections.iter().map(|selection| selection.patient_id).collect();
    if unique.len() != request.selections.len() {
        return Err(VariantFilterError::DuplicatePatientIds {
            detail: "selections contains at least one patient UUID more than once".to_owned(),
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

fn pairs_text(pairs: &[&SelectionCheck]) -> String {
    pairs
        .iter()
        .map(|pair| format!("patient {} / analysis {}", pair.patient_id, pair.analysis_id))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Maps the verdicts of the check to the errors of the load. A verdict list that lacks a pair of
/// the request, or holds a pair that was not asked for or twice, is a failed load. If any analysis
/// does not belong to its patient the error is `AnalysisNotOfPatient`, else if any has no SNV data
/// `AnalysisWithoutSnvData`; `detail` names every affected pair as UUIDs (R-SEC-2).
fn judge_check(
    selections: &[AnalysisSelection],
    verdicts: &[SelectionCheck]
) -> Result<(), VariantFilterError> {
    let answered: HashSet<(Uuid, Uuid)> = verdicts
        .iter()
        .map(|verdict| (verdict.patient_id, verdict.analysis_id))
        .collect();
    let asked: HashSet<(Uuid, Uuid)> = selections
        .iter()
        .map(|pair| (pair.patient_id, pair.analysis_id))
        .collect();
    if verdicts.len() != selections.len() || answered != asked {
        return Err(
            load_failed("the selection check did not answer exactly the chosen pairs".to_owned())
        );
    }
    let foreign: Vec<&SelectionCheck> = verdicts
        .iter()
        .filter(|verdict| !verdict.belongs_to_patient)
        .collect();
    if !foreign.is_empty() {
        return Err(VariantFilterError::AnalysisNotOfPatient {
            detail: format!("the analysis does not belong to the patient: {}", pairs_text(&foreign)),
        });
    }
    let empty: Vec<&SelectionCheck> = verdicts
        .iter()
        .filter(|verdict| !verdict.has_snv_data)
        .collect();
    if !empty.is_empty() {
        return Err(VariantFilterError::AnalysisWithoutSnvData {
            detail: format!("the analysis has no SNV data: {}", pairs_text(&empty)),
        });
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
    ensure_not_cancelled(cancel, "before the selection was checked")?;

    let started = Instant::now();
    // The check runs before the ticket: a refused selection takes no ticket and changes nothing.
    let verdicts = source.check(authenticated_user, &request.selections)?;
    judge_check(&request.selections, &verdicts)?;
    ensure_not_cancelled(cancel, "before the data was read")?;

    let patient_ids: Vec<Uuid> = request.selections.iter().map(|selection| selection.patient_id).collect();
    let ticket = cache.begin_load(&request.session_key, &request.user_id, patient_ids)?;

    let payload = match source.load(authenticated_user, &request.selections) {
        Ok(result) => result,
        Err(source) => {
            return Err(abort_with_error(cache, &ticket, source));
        }
    };

    if let Err(cancelled) = ensure_not_cancelled(cancel, "after the data was read") {
        return Err(abort_with_error(cache, &ticket, cancelled));
    }

    let read_result = normalize_snv_payload(&payload)
        .map_err(|error| abort_with_error(cache, &ticket, error))?;
    // The payload must answer exactly what was asked: same patients, same analyses, same order.
    if read_result.selections != request.selections {
        let mismatch = load_failed(
            "the SNV payload does not hold the selected analyses of the request".to_owned()
        );
        return Err(abort_with_error(cache, &ticket, mismatch));
    }
    let command = SnvLoadCommand {
        ticket,
        raw_data: read_result.raw_data,
        selections: read_result.selections,
    };

    let ticket = command.ticket.clone();
    let mut response = publish_loaded(cache, command, specific, cancel)
        .map_err(|error| abort_with_error(cache, &ticket, error))?;
    response.duration_ms = elapsed_millis(started);
    Ok(response)
}

/// The warnings that belong to the whole load and to no patient: an empty list of
/// patient-specific annotations, and general annotations whose values differ between patients
/// (one warning with the number of variants and a few variant ids, no values: R-SEC-2), and
/// annotation values that do not fit their column type (one warning with the number and a few
/// annotation names, no values).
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
    let (count, names) = lookups.type_mismatches();
    if count > 0 {
        log::warn!(target: "VariantFilter", "{count} annotation values do not fit the type of their column");
        warnings.push(SnvLoadWarning {
            code: SnvLoadWarningCode::AnnotationValueTypeMismatch,
            patient_id: None,
            analysis_id: None,
            message: format!(
                "{count} Annotationswerte passen nicht zum Typ ihrer Spalte (betroffene Annotationen: {}); die Tabelle liefert sie unverändert als Text.",
                names.join(", ")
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

/// Builds the dataset and its lookup data from the command and publishes them. The cancellation
/// is checked once more after the build, directly before the cache is written (R-CONC-5); the
/// caller aborts the ticket on any error.
pub fn publish_loaded(
    cache: &dyn SnvCacheStore,
    command: SnvLoadCommand,
    specific: &PatientSpecificNames,
    cancel: &dyn CancellationProbe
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
    let variant_count = dataset.raw_data.simple_variants.len();
    let annotation_names: Vec<String> = lookups.annotation_names().iter().cloned().collect();
    let warnings = load_wide_warnings(&lookups, specific);
    // The response is built from the same data the session keeps (R-CACHE-6).
    let facts = LoadFacts { patients: command.selections.clone(), warnings: warnings.clone() };
    let patients = loaded_patients(&command.selections, &dataset.raw_data.patients)?;
    ensure_not_cancelled(cancel, "before the dataset was published")?;
    let entry = cache.publish(
        command.ticket.clone(),
        command.ticket.patient_ids.clone(),
        dataset,
        lookups,
        facts
    )?;

    Ok(SnvLoadResponse {
        load_id: entry.load_id,
        generation: entry.generation,
        patients,
        variant_count,
        annotation_names,
        duration_ms: 0,
        warnings,
    })
}
