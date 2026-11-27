//! Loading of SNV data: the selection of analyses, the not-loaded response, and `load_snvs_with`
//! with a test double for the data source (what is published, kept, or rejected).
#[path = "../../helpers/filter_fixtures.rs"]
mod filter_fixtures;

use filter_fixtures::FixtureBuilder;
use std::sync::atomic::{ AtomicUsize, Ordering };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::SnvCacheStore,
        session_cache::SessionCache,
        state_cache::StateCacheStore,
        load::{ SnvLoadSource, publish_loaded, build_not_loaded_response, load_snvs_with, selection_warnings },
    },
    Domain::{ SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
    Domain::SnvLoad::{
        AnalysisSelection,
        LoadFacts,
        LoadSnvDataRequest,
        SnvLoadCommand,
        SnvLoadStatus,
        SnvLoadTicket,
        SnvLoadWarningCode,
    },
};

#[test]
fn no_analysis_response_is_descriptive_and_does_not_claim_a_load() {
    let patient_id = Uuid::from_u128(1);
    let command = SnvLoadCommand {
        ticket: SnvLoadTicket {
            session_key: "session-a".into(),
            user_id: "user-a".into(),
            patient_ids: vec![patient_id],
            load_id: Uuid::from_u128(100),
            attempt: 1,
        },
        raw_data: None,
        selections: vec![AnalysisSelection {
            patient_id,
            analysis_id: None,
        }],
    };

    let response = build_not_loaded_response(&command);

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert!(response.load_id.is_none());
    assert!(response.generation.is_none());
    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].code, SnvLoadWarningCode::NoAnalysisFound);
    assert!(response.warnings[0].message.contains(&patient_id.to_string()));
    assert!(response.warnings[0].message.contains("bisherige Cache bleibt unverändert"));
}

#[test]
fn automatic_analysis_selection_is_visible_for_every_patient() {
    let patient_one = Uuid::from_u128(1);
    let patient_two = Uuid::from_u128(2);
    let analysis_one = Uuid::from_u128(11);
    let analysis_two = Uuid::from_u128(12);
    let command = SnvLoadCommand {
        ticket: SnvLoadTicket {
            session_key: "session-a".into(),
            user_id: "user-a".into(),
            patient_ids: vec![patient_one, patient_two],
            load_id: Uuid::from_u128(100),
            attempt: 1,
        },
        raw_data: Some(serde_json::json!({})),
        selections: vec![
            AnalysisSelection {
                patient_id: patient_one,
                analysis_id: Some(analysis_one),
            },
            AnalysisSelection {
                patient_id: patient_two,
                analysis_id: Some(analysis_two),
            }
        ],
    };

    let warnings = selection_warnings(&command);

    assert_eq!(warnings.len(), 2);
    assert!(
        warnings
            .iter()
            .all(|warning| {
                warning.code == SnvLoadWarningCode::TemporaryAnalysisAutoSelection &&
                    warning.message.contains("analyses[0]")
            })
    );
    assert!(
        warnings
            .iter()
            .any(|warning| {
                warning.patient_id == patient_one && warning.analysis_id == Some(analysis_one)
            })
    );
    assert!(
        warnings
            .iter()
            .any(|warning| {
                warning.patient_id == patient_two && warning.analysis_id == Some(analysis_two)
            })
    );
}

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
            SnvLookups::default(),
            LoadFacts::default()
        )
        .unwrap();
    load_id
}

#[test]
fn source_failure_aborts_the_attempt_and_does_not_publish() {
    let source = Source::returning(Err(VariantFilterError::LoadFailed { detail: "SNV database query failed: database unavailable".to_owned() }));
    let request = LoadSnvDataRequest {
        session_key: "session-error".to_owned(),
        user_id: "user-error".to_owned(),
        patient_ids: vec![Uuid::from_u128(3)],
    };

    let cache = SessionCache::default().raw();
    cache.clear(&request.session_key).unwrap();
    let error = load_snvs_with(&source, &cache, &request, "user-error", &names()).unwrap_err();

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

    let cache = SessionCache::default().raw();
    let error = load_snvs_with(&source, &cache, &request, "user-invalid-payload", &names()).unwrap_err();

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
    let cache = SessionCache::default().raw();
    cache.clear(&request.session_key).unwrap();

    let response = load_snvs_with(&source, &cache, &request, &request.user_id, &names()).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert_eq!(response.warnings.len(), 1);
    assert!(cache.current(&request.session_key).unwrap().is_none());
}

#[test]
fn cache_sessions_stay_separate() {
    let session_key = "process-tracker-cache-command".to_owned();
    let other_session_key = "process-tracker-other-cache".to_owned();
    let patient_id = Uuid::from_u128(5);
    let cache = SessionCache::default().raw();
    publish_empty_dataset(&cache, &session_key, "user-cache", patient_id);
    publish_empty_dataset(&cache, &other_session_key, "user-cache", patient_id);

    let current = cache.current(&session_key).unwrap().unwrap();
    assert_eq!(current.patient_ids, vec![patient_id]);
    assert_eq!(current.user_id, "user-cache");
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
    let cache = SessionCache::default().raw();

    let error = load_snvs_with(&source, &cache, &request, "user-b", &names()).unwrap_err();

    assert!(
        matches!(error, VariantFilterError::OwnerMismatch { .. }),
        "unexpected error: {error:?}"
    );
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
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
    let cache = SessionCache::default().raw();
    let previous_load_id = publish_empty_dataset(
        &cache,
        &request.session_key,
        &request.user_id,
        patient_with_analysis
    );

    let response = load_snvs_with(&source, &cache, &request, &request.user_id, &names()).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert!(response.load_id.is_none());
    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].patient_id, patient_without_analysis);
    let current = cache.current(&request.session_key).unwrap().expect("previous cache entry stays");
    assert_eq!(current.load_id, previous_load_id);
    assert_eq!(current.patient_ids, vec![patient_with_analysis]);
}

#[test]
fn a_load_keeps_the_patients_and_warnings_of_its_response_in_the_state() {
    let patient_id = Uuid::from_u128(8);
    let analysis_id = Uuid::from_u128(80);
    let source = Source::returning(
        Ok(
            serde_json::json!({
            "raw_data": SnvRawData::default(),
            "selections": [{ "patient_id": patient_id, "analysis_id": analysis_id }]
        }).to_string()
        )
    );
    let request = LoadSnvDataRequest {
        session_key: "session-state".to_owned(),
        user_id: "user-state".to_owned(),
        patient_ids: vec![patient_id],
    };
    let session_cache = SessionCache::default();

    let response = load_snvs_with(&source, &session_cache.raw(), &request, &request.user_id, &names()).unwrap();

    assert_eq!(response.status, SnvLoadStatus::Loaded);
    let state = session_cache.state().current(&request.session_key, &request.user_id).unwrap().unwrap();
    assert_eq!(state.facts.patients, response.patients);
    assert_eq!(state.facts.warnings, response.warnings);
    assert_eq!(state.facts.warnings.len(), 1);
    assert!(state.filter.is_none());
}

#[test]
fn a_load_that_is_not_executed_leaves_the_state_of_the_previous_load() {
    let with_analysis = Uuid::from_u128(9);
    let without_analysis = Uuid::from_u128(10);
    let source = Source::returning(
        Ok(
            serde_json::json!({
            "selections": [{ "patient_id": without_analysis, "analysis_id": null }]
        }).to_string()
        )
    );
    let request = LoadSnvDataRequest {
        session_key: "session-state-kept".to_owned(),
        user_id: "user-state-kept".to_owned(),
        patient_ids: vec![without_analysis],
    };
    let session_cache = SessionCache::default();
    publish_empty_dataset(&session_cache.raw(), &request.session_key, &request.user_id, with_analysis);
    let before = session_cache.state().current(&request.session_key, &request.user_id).unwrap();

    let response = load_snvs_with(&source, &session_cache.raw(), &request, &request.user_id, &names()).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert_eq!(session_cache.state().current(&request.session_key, &request.user_id).unwrap(), before);
    assert!(before.is_some());
}

#[test]
fn analysis_shared_by_patients_fails_the_load_and_publishes_nothing() {
    let mut builder = FixtureBuilder::default();
    let (patient_one, analysis_one) = builder.add_patient_with_analysis();
    let (patient_two, analysis_two) = builder.add_patient_with_analysis();
    builder.share_analysis(analysis_one, analysis_two);
    let raw = builder.into_raw();

    let cache = SessionCache::default().raw();
    let ticket = cache
        .begin_load("session-shared", "user-shared", vec![patient_one, patient_two])
        .unwrap();
    let command = SnvLoadCommand {
        ticket: ticket.clone(),
        raw_data: Some(serde_json::to_value(&raw).unwrap()),
        selections: vec![
            AnalysisSelection { patient_id: patient_one, analysis_id: Some(analysis_one) },
            AnalysisSelection { patient_id: patient_two, analysis_id: Some(analysis_two) },
        ],
    };

    let error = publish_loaded(&cache, command, &names()).unwrap_err();

    assert!(
        matches!(&error, VariantFilterError::LoadFailed { detail }
            if detail.contains(&analysis_one.to_string())
                && detail.contains(&patient_one.to_string())
                && detail.contains(&patient_two.to_string())),
        "unexpected error: {error:?}"
    );
    assert!(cache.current("session-shared").unwrap().is_none());
    cache.abort_load(&ticket).unwrap();
}


fn names() -> VariantFilter::Domain::PatientSpecificNames {
    VariantFilter::Domain::PatientSpecificNames::new(vec!["zygosity".to_owned()]).expect("valid names")
}
