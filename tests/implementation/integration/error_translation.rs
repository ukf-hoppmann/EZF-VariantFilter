//! Checks the single translation from the shared error enum to status, code, and text
//! (R-ERR-1, R-ERR-2). The status and code of every entry are part of the API contract
//! (docs/techdocs/interfaces.md).

use VariantFilter::{ Api::error_response, Domain::VariantFilterError };

fn detail() -> String {
    "diagnostic detail".to_owned()
}

#[test]
fn every_entry_has_its_fixed_status_and_code() {
    let table = [
        (VariantFilterError::OwnerMismatch { detail: detail() }, 403, "variant_filter_owner_mismatch"),
        (VariantFilterError::CacheCapacity { detail: detail() }, 503, "variant_filter_cache_capacity"),
        (VariantFilterError::SnvCacheFailed { detail: detail() }, 500, "variant_filter_cache_failed"),
        (
            VariantFilterError::FilteredCacheFailed { detail: detail() },
            500,
            "variant_filter_result_cache_failed",
        ),
        (VariantFilterError::LoadFailed { detail: detail() }, 500, "variant_filter_load_failed"),
        (VariantFilterError::SnvCacheNotFound { detail: detail() }, 404, "snv_cache_not_found"),
        (VariantFilterError::InvalidLoadRequest { detail: detail() }, 400, "invalid_snv_request"),
        (VariantFilterError::MissingPatientIds { detail: detail() }, 400, "missing_patient_ids"),
        (VariantFilterError::DuplicatePatientIds { detail: detail() }, 400, "duplicate_patient_ids"),
        (VariantFilterError::AnalysisNotOfPatient { detail: detail() }, 400, "analysis_not_of_patient"),
        (VariantFilterError::AnalysisWithoutSnvData { detail: detail() }, 400, "analysis_without_snv_data"),
        (VariantFilterError::InvalidFilterRequest { detail: detail() }, 400, "invalid_filter_request"),
        (VariantFilterError::InvalidFilterBody { detail: detail() }, 400, "invalid_filter_settings"),
        (VariantFilterError::InvalidTableQuery { detail: detail() }, 400, "invalid_table_query"),
        (VariantFilterError::InvalidPatientId { detail: detail() }, 400, "invalid_patient_id"),
        (
            VariantFilterError::AnalysisListFailed { detail: detail() },
            500,
            "variant_filter_analysis_list_failed",
        ),
        (
            VariantFilterError::ResponseSerializationFailed { detail: detail() },
            500,
            "variant_filter_response_serialization_failed",
        ),
        (
            VariantFilterError::ConfigurationInvalid { detail: detail() },
            500,
            "variant_filter_configuration_invalid",
        ),
        (VariantFilterError::Cancelled { detail: detail() }, 499, "plugin_cancelled"),
        (
            VariantFilterError::EndpointNotSupported { detail: detail() },
            404,
            "plugin_endpoint_not_supported",
        ),
    ];

    for (error, status, code) in table {
        let response = error_response(&error);
        assert_eq!((response.status, response.code.as_str()), (status, code), "{error:?}");
        assert_eq!(response.detailed_message.as_deref(), Some("diagnostic detail"), "{error:?}");
    }
}

#[test]
fn client_errors_are_4xx_and_internal_failures_5xx() {
    let owner = error_response(&VariantFilterError::OwnerMismatch { detail: detail() });
    let missing = error_response(&VariantFilterError::SnvCacheNotFound { detail: detail() });
    let failed = error_response(&VariantFilterError::SnvCacheFailed { detail: detail() });

    assert!((400..500).contains(&owner.status));
    assert!((400..500).contains(&missing.status));
    assert!((500..600).contains(&failed.status));
}

/// Every entry with the whole answer the caller sees: status, code, message, and the display hint
/// as it travels on the wire (snake_case). Status, code, and message are the API contract and do
/// not change with the hint (TASK-051); the hint follows R-ERR-5.
#[test]
fn every_entry_has_its_message_and_display_handling_on_the_wire() {
    let table = [
        (VariantFilterError::InvalidLoadRequest { detail: detail() }, 400, "invalid_snv_request", "The SNV load request is invalid", "warning", "transient"),
        (VariantFilterError::MissingPatientIds { detail: detail() }, 400, "missing_patient_ids", "At least one patient ID is required", "warning", "transient"),
        (VariantFilterError::DuplicatePatientIds { detail: detail() }, 400, "duplicate_patient_ids", "Patient IDs must not contain duplicates", "warning", "transient"),
        (VariantFilterError::AnalysisNotOfPatient { detail: detail() }, 400, "analysis_not_of_patient", "The selected analysis does not belong to the patient", "warning", "dismissable"),
        (VariantFilterError::AnalysisWithoutSnvData { detail: detail() }, 400, "analysis_without_snv_data", "The selected analysis has no SNV data", "warning", "transient"),
        (VariantFilterError::InvalidFilterRequest { detail: detail() }, 400, "invalid_filter_request", "The filter request could not be evaluated", "warning", "transient"),
        (VariantFilterError::InvalidFilterBody { detail: detail() }, 400, "invalid_filter_settings", "The filter settings are invalid", "warning", "transient"),
        (VariantFilterError::InvalidTableQuery { detail: detail() }, 400, "invalid_table_query", "The table query is invalid", "warning", "transient"),
        (VariantFilterError::InvalidPatientId { detail: detail() }, 400, "invalid_patient_id", "A valid patient ID is required", "warning", "transient"),
        (VariantFilterError::AnalysisListFailed { detail: detail() }, 500, "variant_filter_analysis_list_failed", "The analyses of the patient could not be read", "error", "dismissable"),
        (VariantFilterError::SnvCacheNotFound { detail: detail() }, 404, "snv_cache_not_found", "No SNV cache exists for the current session", "warning", "transient"),
        (VariantFilterError::CacheCapacity { detail: detail() }, 503, "variant_filter_cache_capacity", "The cache is temporarily at capacity", "warning", "transient"),
        (VariantFilterError::OwnerMismatch { detail: detail() }, 403, "variant_filter_owner_mismatch", "The session data does not belong to the authenticated user", "error", "dismissable"),
        (VariantFilterError::SnvCacheFailed { detail: detail() }, 500, "variant_filter_cache_failed", "The SNV cache could not be read", "error", "dismissable"),
        (VariantFilterError::FilteredCacheFailed { detail: detail() }, 500, "variant_filter_result_cache_failed", "The filtered result could not be cached", "error", "dismissable"),
        (VariantFilterError::LoadFailed { detail: detail() }, 500, "variant_filter_load_failed", "The SNV data could not be loaded", "error", "dismissable"),
        (VariantFilterError::ResponseSerializationFailed { detail: detail() }, 500, "variant_filter_response_serialization_failed", "The filtered result could not be serialized", "error", "dismissable"),
        (
            VariantFilterError::ConfigurationInvalid { detail: detail() },
            500,
            "variant_filter_configuration_invalid",
            "The plugin configuration is invalid; the operator has to correct VariantFilter.config.json",
            "error",
            "permanent",
        ),
        (VariantFilterError::Cancelled { detail: detail() }, 499, "plugin_cancelled", "plugin call cancelled", "info", "transient"),
        (VariantFilterError::EndpointNotSupported { detail: detail() }, 404, "plugin_endpoint_not_supported", "The plugin endpoint is not supported", "error", "dismissable"),
    ];

    for (error, status, code, message, severity, behavior) in table {
        let wire = serde_json::to_value(error_response(&error)).expect("the answer serializes");
        assert_eq!(wire["status"], status, "{error:?}");
        assert_eq!(wire["code"], code, "{error:?}");
        assert_eq!(wire["user_message"], message, "{error:?}");
        assert_eq!(
            wire["display_handling"],
            serde_json::json!({ "severity": severity, "behavior": behavior }),
            "{error:?}"
        );
    }
}

#[test]
fn only_the_configuration_error_is_permanent() {
    // R-ERR-5: `permanent` is the exception and needs a reason in the spec.
    let permanent = [
        VariantFilterError::OwnerMismatch { detail: detail() },
        VariantFilterError::LoadFailed { detail: detail() },
        VariantFilterError::ConfigurationInvalid { detail: detail() },
        VariantFilterError::Cancelled { detail: detail() },
        VariantFilterError::EndpointNotSupported { detail: detail() },
    ]
    .into_iter()
    .filter(|error| {
        let wire = serde_json::to_value(error_response(error)).expect("the answer serializes");
        wire["display_handling"]["behavior"] == "permanent"
    })
    .collect::<Vec<_>>();

    assert_eq!(permanent, [VariantFilterError::ConfigurationInvalid { detail: detail() }]);
}
