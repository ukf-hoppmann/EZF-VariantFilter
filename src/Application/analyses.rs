//! The analyses of a patient (`GET /getPatientAnalyses`): the port that reads them and the use
//! case that orders them. Read only; no cache is touched.

use crate::Domain::{
    SnvLoad::{ PatientAnalysesResponse, PatientAnalysis },
    VariantFilterError,
};
use uuid::Uuid;

/// Reads the analyses of one patient. A failure is `AnalysisListFailed` with the cause in
/// `detail`. `user_id` is not used yet: like the load, the read does not check which patients a
/// user may see.
pub trait PatientAnalysesSource: Send + Sync {
    fn analyses_of(
        &self,
        user_id: &str,
        patient_id: Uuid
    ) -> Result<Vec<PatientAnalysis>, VariantFilterError>;
}

/// The analyses of `patient_id`, newest first by `created_at` (without a date last), ties by
/// `analysis_id`. A failure is logged (patient UUID and cause, no session id; R-SEC-2) and
/// returned unchanged.
pub fn list_patient_analyses(
    source: &dyn PatientAnalysesSource,
    user_id: &str,
    patient_id: Uuid
) -> Result<PatientAnalysesResponse, VariantFilterError> {
    let mut analyses = source.analyses_of(user_id, patient_id).map_err(|error| {
        log::error!(
            target: "VariantFilter",
            "reading the analyses of patient {patient_id} failed: {error}"
        );
        error
    })?;
    analyses.sort_by(|a, b| {
        match (&a.created_at, &b.created_at) {
            (Some(left), Some(right)) => right.cmp(left),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }.then_with(|| a.analysis_id.cmp(&b.analysis_id))
    });
    Ok(PatientAnalysesResponse { patient_id, analyses })
}
