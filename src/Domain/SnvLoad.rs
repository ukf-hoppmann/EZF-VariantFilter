/// Module for handling SNV (Single Nucleotide Variant) data loading operations.
///
/// This module defines the core data structures and enums used for managing SNV data loading,
/// caching, and analysis selection in the genomic data processing pipeline.
///
/// # Enums
///
/// - `SnvLoadWarningCode`: Enum for different warning codes that can occur during SNV loading.
///
/// # Request Structures
///
/// - `LoadSnvDataRequest`: Request to load the chosen analyses of the specified patients.
///
/// # Response Structures
///
/// - `SnvLoadResponse`: Response containing loaded SNV data, variant information, and metadata.
///
/// # Internal Structures
///
/// - `AnalysisSelection`: A patient and the analysis chosen for it.
/// - `SnvLoadWarning`: Warning information with code, patient ID, and description.
/// - `SelectionCheck`: Verdict of the check of one chosen (patient, analysis) pair.
/// - `LoadFacts`: Patients and warnings of a load, kept by the session (`state` sub-cache).
/// - `SnvStateResponse`: What the session holds now: nothing, or the loaded patients and the applied filter.
/// - `SnvColumnsResponse`: The column definition of the loaded dataset with its load generation.
/// - `SnvLoadTicket`: Ticket tracking SNV load operations with retry attempts.
/// - `SnvLoadReadResult`: Raw data and analysis selections from a load operation.
/// - `SnvLoadCommand`: Command combining a ticket with data and selections for execution.
use super::{ Columns::SnvColumn, SnvFilter::FilterSettings };
use chrono::{ DateTime, Utc };
use schemars::JsonSchema;
use serde::{ Deserialize, Serialize };
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SnvLoadWarningCode {
    /// Patients give different values for the same general annotation of a variant. One warning
    /// per load, with the number of variants and a few variant ids; it belongs to no patient.
    GeneralAnnotationMismatch,
    /// The configured list of patient-specific annotations is empty, so no annotation is kept
    /// apart per patient. One warning per load; it belongs to no patient.
    PatientSpecificAnnotationsEmpty,
    /// Annotation values do not fit the type of their column (a zygosity other than het, hom,
    /// loh, unk; text in a number column). The table delivers them unchanged as text. One warning
    /// per load, with the number of values and a few annotation names, never a value; it belongs
    /// to no patient.
    AnnotationValueTypeMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisSelection {
    #[schemars(with = "String")]
    pub patient_id: Uuid,
    #[schemars(with = "String")]
    pub analysis_id: Uuid,
}

/// The verdict of the check on one chosen pair before it is loaded: whether the analysis belongs
/// to the patient (a link through samples and sequences) and whether it has SNV data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionCheck {
    pub patient_id: Uuid,
    pub analysis_id: Uuid,
    pub belongs_to_patient: bool,
    pub has_snv_data: bool,
}

/// A patient of a loaded dataset as the load and state responses show it: the ids of the
/// selection plus the display fields of the patient record. The display fields are looked up in
/// the `raw` dataset when a response is built; they are never stored in `LoadFacts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LoadedPatient {
    #[schemars(with = "String")]
    pub patient_id: Uuid,
    #[schemars(with = "String")]
    pub analysis_id: Uuid,
    pub primary_hospital_id: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SnvLoadWarning {
    pub code: SnvLoadWarningCode,
    /// The patient the warning is about; absent for a warning that belongs to the whole load.
    #[schemars(with = "Option<String>")]
    pub patient_id: Option<Uuid>,
    #[schemars(with = "Option<String>")]
    pub analysis_id: Option<Uuid>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadSnvDataRequest {
    pub session_key: String,
    pub user_id: String,
    /// The chosen analysis of each patient to load, in the order of the patients.
    pub selections: Vec<AnalysisSelection>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnvLoadReadResult {
    pub raw_data: Option<Value>,
    pub selections: Vec<AnalysisSelection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnvLoadTicket {
    pub session_key: String,
    pub user_id: String,
    pub patient_ids: Vec<Uuid>,
    pub load_id: Uuid,
    pub attempt: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnvLoadCommand {
    pub ticket: SnvLoadTicket,
    pub raw_data: Option<Value>,
    pub selections: Vec<AnalysisSelection>,
}

/// The small facts of a load that the session keeps next to the dataset (the `state` sub-cache):
/// the patients with their analysis ids and the warnings. The load response is built from the same
/// data. It holds no data records (R-CACHE-6).
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadFacts {
    pub patients: Vec<AnalysisSelection>,
    pub warnings: Vec<SnvLoadWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SnvLoadResponse {
    #[schemars(with = "String")]
    pub load_id: Uuid,
    pub generation: u64,
    pub patients: Vec<LoadedPatient>,
    pub variant_count: usize,
    pub annotation_names: Vec<String>,
    pub duration_ms: u64,
    pub warnings: Vec<SnvLoadWarning>,
}


/// The filter that was applied since the last load, as the state endpoint reports it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppliedFilterState {
    pub settings: FilterSettings,
    pub kept_variant_count: usize,
    pub applied_at: DateTime<Utc>,
}

/// The answer to "what does my session hold?" (`GET /getSnvState`). `loading` is always sent; a
/// session that has nothing loaded yet can be loading for the first time. With `status: "none"`
/// the other fields are absent.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SnvStateResponse {
    None {
        loading: bool,
    },
    Loaded {
        loading: bool,
        load_id: Uuid,
        generation: u64,
        patients: Vec<LoadedPatient>,
        variant_count: usize,
        annotation_names: Vec<String>,
        loaded_at: DateTime<Utc>,
        warnings: Vec<SnvLoadWarning>,
        /// `None` (JSON `null`) until a filter ran successfully since the last load.
        filter: Option<AppliedFilterState>,
    },
}

/// The answer of `GET /getPatientAnalyses`: the analyses of one patient, newest first. Dates are
/// text as the database delivers them; missing values are `null`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatientAnalysesResponse {
    pub patient_id: Uuid,
    pub analyses: Vec<PatientAnalysis>,
}

/// One analysis of a patient with the facts the UI shows to choose it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatientAnalysis {
    pub analysis_id: Uuid,
    pub created_at: Option<String>,
    pub start_of_analysis: Option<String>,
    pub date_of_report: Option<String>,
    pub pipeline: Option<AnalysisPipeline>,
    pub reference_genome: Option<AnalysisReferenceGenome>,
    pub samples: Vec<AnalysisSample>,
    /// True if the analysis has at least one SNV occurrence (a variant with a `simple_variants`
    /// record), the same delimitation as the SNV load.
    pub has_snv_data: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisPipeline {
    pub name: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisReferenceGenome {
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisSample {
    pub sample_id: Option<String>,
    pub sample_type: Option<String>,
    pub tissue_type: Option<String>,
    pub tumor_cell_content: Option<f64>,
}

/// The answer of `GET /getSnvColumns` (`TASK-052`): the columns of the table of the dataset with
/// the given load generation. Borrows the definition from the cached dataset (R-CACHE-1).
#[derive(Debug, Serialize)]
pub struct SnvColumnsResponse<'a> {
    pub generation: u64,
    pub columns: &'a [SnvColumn],
}
