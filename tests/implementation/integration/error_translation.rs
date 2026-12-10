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
        (VariantFilterError::InvalidFilterRequest { detail: detail() }, 400, "invalid_filter_request"),
        (VariantFilterError::InvalidFilterBody { detail: detail() }, 400, "invalid_filter_settings"),
        (VariantFilterError::InvalidTableQuery { detail: detail() }, 400, "invalid_table_query"),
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
