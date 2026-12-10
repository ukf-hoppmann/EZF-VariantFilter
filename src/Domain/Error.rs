//! The shared error enum of the plugin (R-ERR-1).
//!
//! Every failure of the plugin is named by one entry of [`VariantFilterError`]. The code that
//! detects a failure chooses the entry and passes it up unchanged; only `Api` knows the HTTP
//! status, the error code, and the user message of an entry. Entries are grouped by what the
//! caller receives (R-ERR-4): two failures get separate entries only if the caller needs a
//! different status or a different message, otherwise the difference goes into `detail`.
//!
//! `detail` is diagnostic text. It never contains patient or variant data, tokens, or a
//! `session_id` (R-SEC-2).

use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantFilterError {
    /// The cached data of the session, or a load for it, belongs to another user than the
    /// authenticated one. A client error, answered the same way at every endpoint.
    OwnerMismatch {
        detail: String,
    },
    /// A cache (SNV cache or filtered-result cache) cannot take the entry now: all sessions are
    /// active, or (filtered-result cache only) the memory budget is exhausted or the entry alone
    /// exceeds it. `detail` names the cache and the reason.
    CacheCapacity {
        detail: String,
    },
    /// The SNV cache failed internally: its lock is poisoned or an entry could not be
    /// serialized for the response.
    SnvCacheFailed {
        detail: String,
    },
    /// The filtered-result cache failed internally: its lock is poisoned or an entry size could
    /// not be estimated.
    FilteredCacheFailed {
        detail: String,
    },
    /// A load attempt failed internally: its load ticket is unknown or was replaced by a newer
    /// attempt, the database or query failed, the payload is unreadable, or the data model is
    /// inconsistent. `detail` names the cause.
    LoadFailed {
        detail: String,
    },
    /// The session has no cached SNV data. Applies when reading or filtering before a load.
    SnvCacheNotFound {
        detail: String,
    },
    /// The load request cannot be read: the body is not valid JSON of the expected shape.
    InvalidLoadRequest {
        detail: String,
    },
    /// The load request names no patient.
    MissingPatientIds {
        detail: String,
    },
    /// The load request names the same patient more than once.
    DuplicatePatientIds {
        detail: String,
    },
    /// `POST /loadSnvData` chose an analysis that does not belong to the patient of its pair: there
    /// is no link from the patient through samples and sequences to the analysis, or the analysis
    /// is unknown. A client error. `detail` names the affected pairs as database UUIDs only. It
    /// wins over `AnalysisWithoutSnvData` when a request has both kinds of fault.
    AnalysisNotOfPatient {
        detail: String,
    },
    /// `POST /loadSnvData` chose an analysis that has no SNV data (no occurrence with a
    /// `simple_variants` record). A client error: the UI should not offer such an analysis.
    /// `detail` names the affected pairs as database UUIDs only.
    AnalysisWithoutSnvData {
        detail: String,
    },
    /// The filter request cannot be evaluated: the settings are invalid
    /// ([`FilterSettingsError`] as text in `detail`), a filter needs data that is not loaded
    /// (gnomAD frequency column, CNV data), or the index or a parent patient is not part of the
    /// loaded SNV cache. A client error.
    InvalidFilterRequest {
        detail: String,
    },
    /// The filter request body is not valid JSON of the expected shape.
    InvalidFilterBody {
        detail: String,
    },
    /// The table query of a table page request cannot be used: the value is not valid JSON of
    /// the expected shape, a column is unknown, an expression or its value does not fit the
    /// column, or the rows do not make a range. A client error.
    InvalidTableQuery {
        detail: String,
    },
    /// `GET /getPatientAnalyses` names no usable patient: `patient_id` is missing, empty, or not a
    /// UUID. A client error.
    InvalidPatientId {
        detail: String,
    },
    /// The analyses of a patient could not be read: the query failed, the SQL asset is missing, or
    /// the result is unreadable. `detail` names the cause. `LoadFailed` does not fit because its
    /// message speaks of loading SNV data.
    AnalysisListFailed {
        detail: String,
    },
    /// The filtered result could not be serialized into the response body.
    ResponseSerializationFailed {
        detail: String,
    },
    /// The plugin's settings file lacks a required entry or the entry cannot be used
    /// (`annotations.patient_specific`). It is the same answer at every endpoint until the file is
    /// fixed and the plugin is restarted: an operator error, not a client error. `detail` names
    /// the entry, never a value.
    ConfigurationInvalid {
        detail: String,
    },
    /// The host cancelled the endpoint call (the user left, a timeout). Answered the same way at
    /// every endpoint. `detail` names the point at which the cancellation was noticed.
    Cancelled {
        detail: String,
    },
    /// The request names an endpoint id that this plugin does not offer. A programming error of
    /// the caller. `detail` names the endpoint id.
    EndpointNotSupported {
        detail: String,
    },
}

impl VariantFilterError {
    /// The diagnostic text of the entry.
    pub fn detail(&self) -> &str {
        match self {
            Self::OwnerMismatch { detail }
            | Self::CacheCapacity { detail }
            | Self::SnvCacheFailed { detail }
            | Self::FilteredCacheFailed { detail }
            | Self::LoadFailed { detail }
            | Self::SnvCacheNotFound { detail }
            | Self::InvalidLoadRequest { detail }
            | Self::MissingPatientIds { detail }
            | Self::DuplicatePatientIds { detail }
            | Self::AnalysisNotOfPatient { detail }
            | Self::AnalysisWithoutSnvData { detail }
            | Self::InvalidFilterRequest { detail }
            | Self::InvalidFilterBody { detail }
            | Self::InvalidTableQuery { detail }
            | Self::InvalidPatientId { detail }
            | Self::AnalysisListFailed { detail }
            | Self::ResponseSerializationFailed { detail }
            | Self::ConfigurationInvalid { detail }
            | Self::Cancelled { detail }
            | Self::EndpointNotSupported { detail } => detail,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::OwnerMismatch { .. } => "owner mismatch",
            Self::CacheCapacity { .. } => "cache capacity exhausted",
            Self::SnvCacheFailed { .. } => "SNV cache failed",
            Self::FilteredCacheFailed { .. } => "filtered result cache failed",
            Self::LoadFailed { .. } => "load failed",
            Self::SnvCacheNotFound { .. } => "SNV cache not found",
            Self::InvalidLoadRequest { .. } => "invalid load request",
            Self::MissingPatientIds { .. } => "missing patient IDs",
            Self::DuplicatePatientIds { .. } => "duplicate patient IDs",
            Self::AnalysisNotOfPatient { .. } => "analysis not of patient",
            Self::AnalysisWithoutSnvData { .. } => "analysis without SNV data",
            Self::InvalidFilterRequest { .. } => "invalid filter request",
            Self::InvalidFilterBody { .. } => "invalid filter body",
            Self::InvalidTableQuery { .. } => "invalid table query",
            Self::InvalidPatientId { .. } => "invalid patient ID",
            Self::AnalysisListFailed { .. } => "analysis list failed",
            Self::ResponseSerializationFailed { .. } => "response serialization failed",
            Self::ConfigurationInvalid { .. } => "configuration invalid",
            Self::Cancelled { .. } => "call cancelled",
            Self::EndpointNotSupported { .. } => "endpoint not supported",
        }
    }
}

impl fmt::Display for VariantFilterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.name(), self.detail())
    }
}

impl std::error::Error for VariantFilterError {}

impl From<FilterSettingsError> for VariantFilterError {
    fn from(error: FilterSettingsError) -> Self {
        Self::InvalidFilterRequest { detail: error.to_string() }
    }
}

/// Why a `FilterSettings` payload is invalid. Detail of [`VariantFilterError::InvalidFilterRequest`].
/// Operators and data types are carried as text so this file does not depend on the filter
/// contract types (R-LAYER-3).
#[derive(Debug, Clone, PartialEq)]
pub enum FilterSettingsError {
    MaxFrequencyOutOfRange {
        value: f64,
    },
    EqualsRequiresExactlyOneValue {
        column: String,
        actual: usize,
    },
    InRequiresAtLeastOneValue {
        column: String,
    },
    OrderedOperatorRequiresExactlyOneValue {
        column: String,
        actual: usize,
    },
    OrderedOperatorRequiresNumericType {
        column: String,
        data_type: String,
    },
    BetweenRequiresExactlyTwoValues {
        column: String,
        actual: usize,
    },
    BetweenBoundsInverted {
        column: String,
        lower: f64,
        upper: f64,
    },
    BooleanOnlyAllowsEqualsOrIn {
        column: String,
        operator: String,
    },
    ValueTypeMismatch {
        column: String,
        expected: String,
        index: usize,
    },
    UnknownColumn {
        column: String,
    },
}

impl fmt::Display for FilterSettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MaxFrequencyOutOfRange { value } =>
                write!(formatter, "maxFrequency {value} is outside the inclusive range 0.0..=1.0"),
            Self::EqualsRequiresExactlyOneValue { column, actual } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses 'equals' and requires exactly one value, found {actual}"
                ),
            Self::InRequiresAtLeastOneValue { column } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses 'in' and requires at least one value"
                ),
            Self::OrderedOperatorRequiresExactlyOneValue { column, actual } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses an ordered numeric operator and requires exactly one value, found {actual}"
                ),
            Self::OrderedOperatorRequiresNumericType { column, data_type } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses an ordered numeric operator, which requires an Integer or Float data type, found {data_type}"
                ),
            Self::BetweenRequiresExactlyTwoValues { column, actual } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses 'between' and requires exactly two values, found {actual}"
                ),
            Self::BetweenBoundsInverted { column, lower, upper } =>
                write!(
                    formatter,
                    "custom filter on '{column}' uses 'between' with lower bound {lower} greater than upper bound {upper}"
                ),
            Self::BooleanOnlyAllowsEqualsOrIn { column, operator } =>
                write!(
                    formatter,
                    "custom filter on '{column}' has data type Boolean, which only allows 'equals' or 'in', found {operator}"
                ),
            Self::ValueTypeMismatch { column, expected, index } =>
                write!(
                    formatter,
                    "custom filter on '{column}' declares data type {expected}, but value at index {index} does not match it"
                ),
            Self::UnknownColumn { column } =>
                write!(formatter, "custom filter references unknown column '{column}'"),
        }
    }
}

impl std::error::Error for FilterSettingsError {}

/// Why raw SNV data is inconsistent. Carried as text in [`VariantFilterError::LoadFailed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnvModelError {
    RecordKeyMismatch {
        table: &'static str,
        key: Uuid,
        record_id: Uuid,
    },
    CompositeKeyMismatch {
        table: &'static str,
        key: String,
        record_key: String,
    },
    MissingReference {
        relationship: &'static str,
        source_id: Uuid,
        target_id: Uuid,
    },
    InvalidSimpleVariantCount {
        variant_id: Uuid,
        count: usize,
    },
    /// An analysis in the loaded data cannot be resolved to a patient.
    AnalysisWithoutPatient {
        analysis_id: Uuid,
    },
    /// An analysis in the loaded data belongs to more than one patient. An occurrence has one
    /// zygosity and therefore one patient, so the load fails instead of mixing patients. The
    /// patient ids are sorted. Applies only to the data that is loaded, not to the database.
    AnalysisSharedByPatients {
        analysis_id: Uuid,
        patient_ids: Vec<Uuid>,
    },
    /// An occurrence has two different values of the same patient-specific annotation name. Such
    /// an annotation (for example the zygosity) has one value per occurrence, so the load fails
    /// instead of picking one (`TASK-045`). General annotations may have several values. The name
    /// is no patient data (R-SEC-2); the values are not reported.
    AmbiguousAnnotation {
        occurrence_id: Uuid,
        annotation_name: String,
    },
}

impl fmt::Display for SnvModelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RecordKeyMismatch { table, key, record_id } =>
                write!(formatter, "{table} map key {key} does not match record id {record_id}"),
            Self::CompositeKeyMismatch { table, key, record_key } =>
                write!(formatter, "{table} map key {key} does not match record key {record_key}"),
            Self::MissingReference { relationship, source_id, target_id } =>
                write!(
                    formatter,
                    "{relationship} from record {source_id} references missing record {target_id}"
                ),
            Self::InvalidSimpleVariantCount { variant_id, count } =>
                write!(
                    formatter,
                    "variants.id {variant_id} requires exactly one simple_variants record, found {count}"
                ),
            Self::AnalysisWithoutPatient { analysis_id } =>
                write!(
                    formatter,
                    "analyses.id {analysis_id} cannot be resolved to a patient through seq_ana_maps, sequences, and samples"
                ),
            Self::AnalysisSharedByPatients { analysis_id, patient_ids } => {
                let patients = patient_ids
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(
                    formatter,
                    "analyses.id {analysis_id} belongs to more than one patient ({patients}); an analysis must belong to exactly one patient"
                )
            }
            Self::AmbiguousAnnotation { occurrence_id, annotation_name } =>
                write!(
                    formatter,
                    "analysis_specific_variants.id {occurrence_id} has more than one value of the patient-specific annotation '{annotation_name}'; it has one value per occurrence"
                ),
        }
    }
}

impl std::error::Error for SnvModelError {}
