use std::sync::atomic::{ AtomicUsize, Ordering };
use PluginContracts::{ ApiContract::{ PluginCancellation, PluginSessionContext } };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::{ InMemorySnvCache, SnvCacheStore, current_cache_response },
        load::{ SnvLoadSource, load_snvs_with },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
    Domain::SnvLoad::{ LoadSnvDataRequest, SnvLoadStatus },
};

struct Source {
    calls: AtomicUsize,
    result: Result<String, VariantFilterError>,
}

impl Source {
    fn returning(result: Result<String, VariantFilterError>) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            result,
        }
    }
}

impl SnvLoadSource for Source {
    fn load(&self, _user_id: &str, _patient_ids: &[Uuid]) -> Result<String, VariantFilterError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result.clone()
    }
}

fn publish_empty_dataset(
    cache: &dyn SnvCacheStore,
    session_key: &str,
    user_id: &str,
    patient_id: Uuid
) -> Uuid {
    let ticket = cache.begin_load(session_key, user_id, vec![patient_id]).unwrap();
    let load_id = ticket.load_id;
    cache
        .publish(
            ticket,
            vec![patient_id],
            SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap(),
            SnvLookups::default()
        )
        .unwrap();
    load_id
}

#[test]
fn manifest_uses_endpoint_local_services_without_protocol_functions() {
    let plugin = VariantFilter::CreatePlugin();
    let manifest = plugin.manifest();

    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/loadSnvData"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvCache"));
}

#[test]
fn plugin_lifecycle_has_no_protocol_operation() {
    let mut plugin = VariantFilter::CreatePlugin();
    assert_eq!(plugin.name(), "VariantFilter");
    assert!(!plugin.isLoaded());
    assert!(plugin.on_load());
    assert!(plugin.to_box().isLoaded());

    assert!(plugin.on_unload(&PluginCancellation::uncancelled()));
    assert!(!plugin.isLoaded());
}

#[test]
fn source_failure_aborts_the_attempt_and_does_not_publish() {
    let source = Source::returning(Err(VariantFilterError::LoadFailed { detail: "SNV database query failed: database unavailable".to_owned() }));
    let request = LoadSnvDataRequest {
        session_key: "session-error".to_owned(),
        user_id: "user-error".to_owned(),
        patient_ids: vec![Uuid::from_u128(3)],
    };

    let cache = InMemorySnvCache::default();
    cache.clear(&request.session_key).unwrap();
    let error = load_snvs_with(&source, &cache, &request, "user-error").unwrap_err();

    assert!(
        matches!(&error, VariantFilterError::LoadFailed { detail } if detail.contains("database unavailable")),
        "unexpected error: {error:?}"
    );
    assert!(error.to_string().contains("database unavailable"));
    assert!(cache.current(&request.session_key).unwrap().is_none());
}

#[test]
fn unreadable_payload_is_an_invalid_payload_error_and_does_not_publish() {
    let source = Source::returning(Ok("not json".to_owned()));
    let request = LoadSnvDataRequest {
        session_key: "session-invalid-payload".to_owned(),
        user_id: "user-invalid-payload".to_owned(),
        patient_ids: vec![Uuid::from_u128(5)],
    };

    let cache = InMemorySnvCache::default();
    let error = load_snvs_with(&source, &cache, &request, "user-invalid-payload").unwrap_err();

    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "unexpected error: {error:?}");
    assert!(cache.current(&request.session_key).unwrap().is_none());
}

#[test]
fn missing_analysis_returns_not_loaded_without_publishing() {
    let patient_id = Uuid::from_u128(4);
    let source = Source::returning(
        Ok(
            serde_json::json!({
            "selections": [{
                "patient_id": patient_id,
                "analysis_id": null
            }]
        }).to_string()
        )
    );
    let request = LoadSnvDataRequest {
        session_key: "session-no-analysis".to_owned(),
        user_id: "user-no-analysis".to_owned(),
        patient_ids: vec![patient_id],
    };
    let cache = InMemorySnvCache::default();
    cache.clear(&request.session_key).unwrap();

    let response = load_snvs_with(&source, &cache, &request, &request.user_id).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert_eq!(response.warnings.len(), 1);
    assert!(cache.current(&request.session_key).unwrap().is_none());
}

#[test]
fn cache_response_enforces_the_owner_and_keeps_sessions_separate() {
    let session_key = "process-tracker-cache-command".to_owned();
    let other_session_key = "process-tracker-other-cache".to_owned();
    let patient_id = Uuid::from_u128(5);
    let cache = InMemorySnvCache::default();
    publish_empty_dataset(&cache, &session_key, "user-cache", patient_id);
    publish_empty_dataset(&cache, &other_session_key, "user-cache", patient_id);

    let current = current_cache_response(&cache, &session_key, "user-cache").unwrap().unwrap();
    assert_eq!(current.patient_ids, vec![patient_id]);
    let foreign = current_cache_response(&cache, &session_key, "other-user").unwrap_err();
    assert!(matches!(foreign, VariantFilterError::OwnerMismatch { .. }), "unexpected error: {foreign:?}");

    assert!(cache.current(&session_key).unwrap().is_some());
    assert!(cache.current(&other_session_key).unwrap().is_some());
}

#[test]
fn a_load_for_another_user_than_the_authenticated_one_is_an_owner_mismatch() {
    let source = Source::returning(Ok("{}".to_owned()));
    let request = LoadSnvDataRequest {
        session_key: "session-owner".to_owned(),
        user_id: "user-a".to_owned(),
        patient_ids: vec![Uuid::from_u128(6)],
    };
    let cache = InMemorySnvCache::default();

    let error = load_snvs_with(&source, &cache, &request, "user-b").unwrap_err();

    assert!(
        matches!(error, VariantFilterError::OwnerMismatch { .. }),
        "unexpected error: {error:?}"
    );
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn session_close_rejects_an_empty_opaque_identifier() {
    let plugin = VariantFilter::CreatePlugin();

    let error = plugin
        .on_session_closed(&PluginSessionContext::new("   "), &PluginCancellation::uncancelled())
        .unwrap_err();

    assert_eq!(error.code, "variant_filter_session_id_missing");
}

#[test]
fn missing_analysis_for_one_of_several_patients_keeps_the_previous_cache_unchanged() {
    let patient_with_analysis = Uuid::from_u128(6);
    let patient_without_analysis = Uuid::from_u128(7);
    let analysis_id = Uuid::from_u128(60);
    let source = Source::returning(
        Ok(
            serde_json::json!({
            "selections": [
                { "patient_id": patient_with_analysis, "analysis_id": analysis_id },
                { "patient_id": patient_without_analysis, "analysis_id": null }
            ]
        }).to_string()
        )
    );
    let request = LoadSnvDataRequest {
        session_key: "session-partial-analysis".to_owned(),
        user_id: "user-partial-analysis".to_owned(),
        patient_ids: vec![patient_with_analysis, patient_without_analysis],
    };
    let cache = InMemorySnvCache::default();
    let previous_load_id = publish_empty_dataset(
        &cache,
        &request.session_key,
        &request.user_id,
        patient_with_analysis
    );

    let response = load_snvs_with(&source, &cache, &request, &request.user_id).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert!(response.load_id.is_none());
    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].patient_id, patient_without_analysis);
    let current = cache.current(&request.session_key).unwrap().expect("previous cache entry stays");
    assert_eq!(current.load_id, previous_load_id);
    assert_eq!(current.patient_ids, vec![patient_with_analysis]);
}
