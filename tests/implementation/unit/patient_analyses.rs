//! The use case `list_patient_analyses` with a fake port: order, empty list, read failure.
use uuid::Uuid;
use VariantFilter::{
    Application::analyses::{ PatientAnalysesSource, list_patient_analyses },
    Domain::{ SnvLoad::PatientAnalysis, VariantFilterError },
};

struct Fake(Result<Vec<PatientAnalysis>, VariantFilterError>);

impl PatientAnalysesSource for Fake {
    fn analyses_of(&self, _user_id: &str, _patient_id: Uuid) -> Result<Vec<PatientAnalysis>, VariantFilterError> {
        self.0.clone()
    }
}

fn analysis(id: u128, created_at: Option<&str>) -> PatientAnalysis {
    PatientAnalysis {
        analysis_id: Uuid::from_u128(id),
        created_at: created_at.map(str::to_owned),
        start_of_analysis: None,
        date_of_report: None,
        pipeline: None,
        reference_genome: None,
        samples: Vec::new(),
        has_snv_data: true,
    }
}

fn ids(source: Vec<PatientAnalysis>) -> Vec<u128> {
    let response = list_patient_analyses(&Fake(Ok(source)), "user", Uuid::from_u128(9)).expect("lists");
    assert_eq!(response.patient_id, Uuid::from_u128(9));
    response.analyses.iter().map(|a| a.analysis_id.as_u128()).collect()
}

#[test]
fn newest_first() {
    let order = ids(vec![
        analysis(1, Some("2026-01-01T00:00:00")),
        analysis(2, Some("2026-03-01T00:00:00")),
        analysis(3, Some("2026-02-01T00:00:00")),
    ]);
    assert_eq!(order, [2, 3, 1]);
}

#[test]
fn a_tie_is_broken_by_analysis_id() {
    let order = ids(vec![analysis(7, Some("2026-01-01")), analysis(3, Some("2026-01-01"))]);
    assert_eq!(order, [3, 7]);
}

#[test]
fn analyses_without_a_date_come_last_ordered_by_id() {
    let order = ids(vec![analysis(5, None), analysis(1, Some("2025-01-01")), analysis(2, None)]);
    assert_eq!(order, [1, 2, 5]);
}

#[test]
fn no_analyses_is_an_empty_list() {
    assert!(ids(Vec::new()).is_empty());
}

#[test]
fn a_read_failure_is_returned_unchanged() {
    let failure = VariantFilterError::AnalysisListFailed { detail: "db down".to_owned() };
    let result = list_patient_analyses(&Fake(Err(failure.clone())), "user", Uuid::from_u128(9));
    assert_eq!(result, Err(failure));
}
