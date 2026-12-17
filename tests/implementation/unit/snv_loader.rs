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
fn json_rows_are_normalized_to_id_maps() {
    let patient_id = id(1);
    let analysis_id = id(11);
    let simple_variant_id = id(21);
    let sequence_id = id(31);
    let annotation_id = id(41);
    let occurrence_id = id(51);
    let second_annotation_id = id(42);
    let variant_id = id(61);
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
        "simple_variants": [{"id": simple_variant_id}],
        "analysis_specific_variants": [],
        "annotations": [
            {"index": 0, "id": annotation_id, "annotation_name": "gene", "annotation_value": "TP53"},
            {"index": 1, "id": second_annotation_id, "annotation_name": "zygosity", "annotation_value": "het"}
        ],
        "variant_annotations": [{"variant_id": variant_id, "ids": [0]}],
        "occurrence_annotations": [{"occurrence_id": occurrence_id, "ids": [1, 0]}]
    });

    let result = normalize_snv_payload(&payload.to_string()).unwrap();
    let raw = result.raw_data.unwrap();

    assert!(raw["patients"].get(patient_id.to_string()).is_some());
    assert!(raw["analyses"].get(analysis_id.to_string()).is_some());
    assert!(raw["simple_variants"].get(simple_variant_id.to_string()).is_some());
    assert!(raw.get("variants").is_none());
    assert!(raw["seq_ana_maps"].get(format!("{analysis_id}:{sequence_id}")).is_some());
    assert!(raw["annotations"][annotation_id.to_string()].get("index").is_none());
    assert_eq!(raw["annotations"][second_annotation_id.to_string()]["annotation_value"], "het");
    assert_eq!(raw["variant_annotations"][variant_id.to_string()], serde_json::json!([annotation_id]));
    // Numbers become ids, ordered by id.
    assert_eq!(
        raw["occurrence_annotations"][occurrence_id.to_string()],
        serde_json::json!([annotation_id, second_annotation_id])
    );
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
fn an_unknown_or_repeated_annotation_number_is_an_unreadable_payload() {
    let annotation = |index: u64, value: u128| serde_json::json!({
        "index": index, "id": id(value), "annotation_name": "gene", "annotation_value": "TP53"
    });
    let payloads = [
        // A list refers to a number that is not in the dictionary.
        serde_json::json!({
            "annotations": [annotation(0, 41)],
            "variant_annotations": [{"variant_id": id(61), "ids": [7]}]
        }),
        // Two annotations have the same number.
        serde_json::json!({ "annotations": [annotation(0, 41), annotation(0, 42)] }),
        // A variant is listed twice.
        serde_json::json!({
            "annotations": [annotation(0, 41)],
            "variant_annotations": [
                {"variant_id": id(61), "ids": [0]},
                {"variant_id": id(61), "ids": [0]}
            ]
        }),
        // An annotation without a number.
        serde_json::json!({
            "annotations": [{"id": id(41), "annotation_name": "gene", "annotation_value": "TP53"}]
        }),
    ];
    for payload in payloads {
        let error = normalize_snv_payload(&payload.to_string()).unwrap_err();
        assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "{error:?}");
    }
}
