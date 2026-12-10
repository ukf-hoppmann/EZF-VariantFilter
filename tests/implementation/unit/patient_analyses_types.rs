//! The JSON form of the patient analyses types: missing values are `null`, not absent.
use serde_json::json;
use uuid::Uuid;
use VariantFilter::Domain::SnvLoad::{
    AnalysisPipeline, AnalysisReferenceGenome, AnalysisSample, PatientAnalysis,
};

#[test]
fn missing_values_are_serialized_as_null() {
    let analysis = PatientAnalysis {
        analysis_id: Uuid::from_u128(5),
        created_at: None,
        start_of_analysis: None,
        date_of_report: None,
        pipeline: None,
        reference_genome: None,
        samples: vec![AnalysisSample {
            sample_id: None,
            sample_type: None,
            tissue_type: None,
            tumor_cell_content: None,
        }],
        has_snv_data: false,
    };
    let value = serde_json::to_value(&analysis).expect("serializes");
    assert_eq!(value["created_at"], json!(null));
    assert_eq!(value["pipeline"], json!(null));
    assert_eq!(value["reference_genome"], json!(null));
    assert_eq!(value["samples"][0]["tumor_cell_content"], json!(null));
    assert_eq!(value["has_snv_data"], json!(false));
}

#[test]
fn a_full_analysis_round_trips_with_the_documented_names() {
    let text = json!({
        "analysis_id": Uuid::from_u128(1),
        "created_at": "2026-11-03T10:12:00",
        "start_of_analysis": "2026-11-01T08:00:00",
        "date_of_report": "2026-11-05T00:00:00",
        "pipeline": { "name": "p", "version": "1.2" },
        "reference_genome": { "name": "GRCh38" },
        "samples": [{ "sample_id": "S1", "sample_type": "DNA", "tissue_type": "blood", "tumor_cell_content": 60 }],
        "has_snv_data": true
    });
    let analysis: PatientAnalysis = serde_json::from_value(text).expect("reads");
    assert_eq!(analysis.pipeline, Some(AnalysisPipeline { name: Some("p".into()), version: Some("1.2".into()) }));
    assert_eq!(analysis.reference_genome, Some(AnalysisReferenceGenome { name: Some("GRCh38".into()) }));
    assert_eq!(analysis.samples[0].tumor_cell_content, Some(60.0));
}
