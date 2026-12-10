use VariantFilter::{
    Application::snvloader::normalize_snv_payload,
    Domain::VariantFilterError,
};
use uuid::Uuid;

#[allow(unused)]
fn id(value: u128) -> Uuid {
    Uuid::from_u128(value)
}

#[test]
fn json_rows_are_normalized_to_id_maps_and_fixed_width_hashes() {
    let patient_id = id(1);
    let analysis_id = id(11);
    let simple_variant_id = id(21);
    let sequence_id = id(31);
    let annotation_id = id(41);
    let occurrence_id = id(51);
    let payload =
        serde_json::json!({
        "selections": [{
            "patient_id": patient_id,
            "analysis_id": analysis_id
        }],
        "patients": [{"id": patient_id}],
        "samples": [],
        "sequences": [],
        "seq_ana_maps": [{
            "analysis_id": analysis_id,
            "sequence_id": sequence_id
        }],
        "analyses": [{"id": analysis_id}],
        "variants": [],
        "simple_variants": [{
            "id": simple_variant_id,
            "reference_allele_hash": "0102",
            "alt_allele_hash": "A0B0"
        }],
        "analysis_specific_variants": [],
        "annotations": [],
        "annotation_maps": [{
            "annotation_id": annotation_id,
            "analysis_specific_variant_id": occurrence_id
        }]
    });

    let result = normalize_snv_payload(&payload.to_string()).unwrap();
    let raw = result.raw_data.unwrap();

    assert!(raw["patients"].get(patient_id.to_string()).is_some());
    assert!(raw["analyses"].get(analysis_id.to_string()).is_some());
    assert_eq!(
        raw["simple_variants"][simple_variant_id.to_string()]["reference_allele_hash"]
            .as_array()
            .unwrap()
            .len(),
        32
    );
    assert!(raw["seq_ana_maps"].get(format!("{analysis_id}:{sequence_id}")).is_some());
    assert!(raw["annotation_maps"].get(format!("{annotation_id}:{occurrence_id}")).is_some());
}

#[test]
fn a_selection_without_an_analysis_is_an_unreadable_payload() {
    for analysis in [serde_json::json!(null), serde_json::json!("not-a-uuid")] {
        let error = normalize_snv_payload(
            &serde_json::json!({
                "selections": [{ "patient_id": id(1), "analysis_id": analysis }]
            }).to_string()
        ).unwrap_err();

        assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "{error:?}");
    }
}

#[test]
fn malformed_variant_hashes_are_rejected() {
    for invalid_hash in ["0".to_owned(), "GG".to_owned(), "AA".repeat(33)] {
        let error = normalize_snv_payload(
            &serde_json::json!({
                "simple_variants": [{
                    "id": id(21),
                    "reference_allele_hash": invalid_hash,
                    "alt_allele_hash": "00"
                }]
            }).to_string()
        ).unwrap_err();

        assert!(matches!(error, VariantFilterError::LoadFailed { .. }));
    }
}
