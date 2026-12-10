//! Loading of SNV data: the selection of analyses, the not-loaded response, and `load_snvs_with`
//! with a test double for the data source (what is published, kept, or rejected).
#[path = "../../helpers/filter_fixtures.rs"]
#[allow(dead_code)]
mod filter_fixtures;

use filter_fixtures::FixtureBuilder;
use std::sync::atomic::{ AtomicUsize, Ordering };
use uuid::Uuid;
use VariantFilter::{
    Application::{
        cache::{ SnvCacheEntry, SnvCacheStore },
        cancellation::CancellationProbe,
        session_cache::SessionCache,
        state_cache::StateCacheStore,
        load::{ SnvLoadSource, loaded_patients, publish_loaded, build_not_loaded_response, load_snvs_with, selection_warnings },
    },
    Domain::{ PatientSpecificNames, SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
    Domain::SnvLoad::{
        AnalysisSelection,
        LoadFacts,
        LoadSnvDataRequest,
        LoadedPatient,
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
                warning.patient_id == Some(patient_one) && warning.analysis_id == Some(analysis_one)
            })
    );
    assert!(
        warnings
            .iter()
            .any(|warning| {
                warning.patient_id == Some(patient_two) && warning.analysis_id == Some(analysis_two)
            })
    );
}

/// A probe that never reports a cancellation.
struct Never;

impl CancellationProbe for Never {
    fn is_cancelled(&self) -> bool {
        false
    }
}

/// A probe that reports a cancellation from the `after + 1`-th question on.
struct CancelsAfter {
    asked: AtomicUsize,
    after: usize,
}

impl CancelsAfter {
    fn new(after: usize) -> Self {
        Self { asked: AtomicUsize::new(0), after }
    }
}

impl CancellationProbe for CancelsAfter {
    fn is_cancelled(&self) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst) >= self.after
    }
}

/// The real raw cache that counts the tickets it hands out and the tickets that are aborted.
struct RecordingCache {
    inner: Box<dyn SnvCacheStore>,
    begun: AtomicUsize,
    aborted: AtomicUsize,
}

impl RecordingCache {
    fn new() -> Self {
        Self {
            inner: Box::new(SessionCache::default().raw()),
            begun: AtomicUsize::new(0),
            aborted: AtomicUsize::new(0),
        }
    }
}

impl SnvCacheStore for RecordingCache {
    fn begin_load(&self, session_key: &str, user_id: &str, patient_ids: Vec<Uuid>) -> Result<SnvLoadTicket, VariantFilterError> {
        self.begun.fetch_add(1, Ordering::SeqCst);
        self.inner.begin_load(session_key, user_id, patient_ids)
    }
    fn publish(&self, ticket: SnvLoadTicket, patient_ids: Vec<Uuid>, dataset: SnvDataset, lookups: SnvLookups, facts: LoadFacts) -> Result<SnvCacheEntry, VariantFilterError> {
        self.inner.publish(ticket, patient_ids, dataset, lookups, facts)
    }
    fn abort_load(&self, ticket: &SnvLoadTicket) -> Result<(), VariantFilterError> {
        self.aborted.fetch_add(1, Ordering::SeqCst);
        self.inner.abort_load(ticket)
    }
    fn current(&self, session_key: &str) -> Result<Option<SnvCacheEntry>, VariantFilterError> {
        self.inner.current(session_key)
    }
    fn clear(&self, session_key: &str) -> Result<(), VariantFilterError> {
        self.inner.clear(session_key)
    }
}

const ONE_PATIENT_PAYLOAD: &str = include_str!("../../fixtures/snv_payload_one_patient.json");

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
    let error = load_snvs_with(&source, &cache, &request, "user-error", &names(), &Never).unwrap_err();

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
    let error = load_snvs_with(&source, &cache, &request, "user-invalid-payload", &names(), &Never).unwrap_err();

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

    let response = load_snvs_with(&source, &cache, &request, &request.user_id, &names(), &Never).unwrap();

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

    let error = load_snvs_with(&source, &cache, &request, "user-b", &names(), &Never).unwrap_err();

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

    let response = load_snvs_with(&source, &cache, &request, &request.user_id, &names(), &Never).unwrap();

    assert_eq!(response.status, SnvLoadStatus::NotLoaded);
    assert!(response.load_id.is_none());
    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].patient_id, Some(patient_without_analysis));
    let current = cache.current(&request.session_key).unwrap().expect("previous cache entry stays");
    assert_eq!(current.load_id, previous_load_id);
    assert_eq!(current.patient_ids, vec![patient_with_analysis]);
}

#[test]
fn a_load_keeps_the_patients_and_warnings_of_its_response_in_the_state() {
    let mut builder = FixtureBuilder::default();
    let (patient_id, analysis_id) = builder.add_patient_with_analysis();
    let raw = builder.into_raw();
    let session_cache = SessionCache::default();
    let (session, user) = ("session-state", "user-state");
    let ticket = session_cache.raw().begin_load(session, user, vec![patient_id]).unwrap();
    let command = SnvLoadCommand {
        ticket,
        raw_data: Some(serde_json::to_value(&raw).unwrap()),
        selections: vec![AnalysisSelection { patient_id, analysis_id: Some(analysis_id) }],
    };

    let response = publish_loaded(&session_cache.raw(), command, &names()).unwrap();

    assert_eq!(response.status, SnvLoadStatus::Loaded);
    let state = session_cache.state().current(session, user).unwrap().unwrap();
    // The state keeps the ids only; the display fields are looked up in the dataset (R-CACHE-1).
    assert_eq!(
        state.facts.patients,
        vec![AnalysisSelection { patient_id, analysis_id: Some(analysis_id) }]
    );
    assert_eq!(
        response.patients,
        vec![LoadedPatient {
            patient_id,
            analysis_id: Some(analysis_id),
            primary_hospital_id: format!("H-{patient_id}"),
            first_name: "Test".to_owned(),
            last_name: "Patient".to_owned(),
        }]
    );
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

    let response = load_snvs_with(&source, &session_cache.raw(), &request, &request.user_id, &names(), &Never).unwrap();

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


// `TASK-045`: the warnings that belong to no patient, and the data error.

/// Two patients with one variant each; `omim` is the general annotation the patients give.
fn two_patients(omim: [&str; 2], zygosity: [&str; 2]) -> (SnvRawData, Vec<AnalysisSelection>, Uuid, Uuid) {
    let mut builder = FixtureBuilder::default();
    let (patient_one, analysis_one) = builder.add_patient_with_analysis();
    let (patient_two, analysis_two) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(VariantFilter::Domain::Chromosome::Seven, 100, "A", "G");
    let one = builder.add_occurrence(variant, analysis_one, zygosity[0], &[]);
    let two = builder.add_occurrence(variant, analysis_two, zygosity[1], &[]);
    builder.add_shared_annotation(one, "omim", omim[0]);
    builder.add_shared_annotation(two, "omim", omim[1]);
    let selections = vec![
        AnalysisSelection { patient_id: patient_one, analysis_id: Some(analysis_one) },
        AnalysisSelection { patient_id: patient_two, analysis_id: Some(analysis_two) },
    ];
    (builder.into_raw(), selections, patient_one, variant)
}

fn publish(
    session: &str,
    raw: &SnvRawData,
    selections: Vec<AnalysisSelection>,
    specific: &PatientSpecificNames
) -> (SessionCache, Result<VariantFilter::Domain::SnvLoad::SnvLoadResponse, VariantFilterError>) {
    let session_cache = SessionCache::default();
    let cache = session_cache.raw();
    let patient_ids = selections.iter().map(|selection| selection.patient_id).collect();
    let ticket = cache.begin_load(session, "user-w", patient_ids).unwrap();
    let command = SnvLoadCommand {
        ticket,
        raw_data: Some(serde_json::to_value(raw).unwrap()),
        selections,
    };
    let result = publish_loaded(&cache, command, specific);
    (session_cache, result)
}

fn without_patient(response: &VariantFilter::Domain::SnvLoad::SnvLoadResponse, code: SnvLoadWarningCode) -> Vec<String> {
    response.warnings
        .iter()
        .filter(|warning| warning.code == code)
        .map(|warning| {
            assert!(warning.patient_id.is_none(), "the warning belongs to no patient");
            assert!(warning.analysis_id.is_none());
            warning.message.clone()
        })
        .collect()
}

#[test]
fn different_general_values_between_patients_give_one_collective_warning() {
    let (raw, selections, _, variant) = two_patients(["OMIM:1", "OMIM:2"], ["het", "hom"]);
    let (session_cache, result) = publish("session-w1", &raw, selections, &names());
    let response = result.unwrap();

    let messages = without_patient(&response, SnvLoadWarningCode::GeneralAnnotationMismatch);
    assert_eq!(messages.len(), 1, "one warning after the load, not one per variant");
    assert!(messages[0].contains('1') && messages[0].contains(&variant.to_string()), "{}", messages[0]);
    let state = session_cache.state().current("session-w1", "user-w").unwrap().unwrap();
    assert!(state.facts.warnings.iter().any(|w| w.code == SnvLoadWarningCode::GeneralAnnotationMismatch));
}

#[test]
fn equal_general_values_give_no_collective_warning() {
    let (raw, selections, _, _) = two_patients(["OMIM:1", "OMIM:1"], ["het", "hom"]);
    let (_, result) = publish("session-w2", &raw, selections, &names());
    let response = result.unwrap();
    assert!(without_patient(&response, SnvLoadWarningCode::GeneralAnnotationMismatch).is_empty());
    assert!(without_patient(&response, SnvLoadWarningCode::PatientSpecificAnnotationsEmpty).is_empty());
}

#[test]
fn an_empty_list_of_patient_specific_annotations_is_a_warning_of_the_load() {
    let (raw, selections, _, _) = two_patients(["OMIM:1", "OMIM:1"], ["het", "hom"]);
    let empty = PatientSpecificNames::new(Vec::new()).unwrap();
    let (session_cache, result) = publish("session-w3", &raw, selections, &empty);
    let response = result.unwrap();

    let messages = without_patient(&response, SnvLoadWarningCode::PatientSpecificAnnotationsEmpty);
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains("annotations.patient_specific"), "{}", messages[0]);
    let state = session_cache.state().current("session-w3", "user-w").unwrap().unwrap();
    assert!(state.facts.warnings.iter().any(|w| w.code == SnvLoadWarningCode::PatientSpecificAnnotationsEmpty));
}

#[test]
fn two_values_of_a_patient_specific_annotation_fail_the_load_and_publish_nothing() {
    let mut builder = FixtureBuilder::default();
    let (patient, analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(VariantFilter::Domain::Chromosome::Seven, 100, "A", "G");
    let occurrence = builder.add_occurrence(variant, analysis, "het", &[]);
    builder.add_annotation(occurrence, "zygosity", "hom");
    let raw = builder.into_raw();
    let selections = vec![AnalysisSelection { patient_id: patient, analysis_id: Some(analysis) }];

    let (session_cache, result) = publish("session-w4", &raw, selections, &names());
    let error = result.unwrap_err();

    assert!(
        matches!(&error, VariantFilterError::LoadFailed { detail }
            if detail.contains("zygosity") && detail.contains(&occurrence.to_string())),
        "unexpected error: {error:?}"
    );
    assert!(session_cache.raw().current("session-w4").unwrap().is_none());
}

#[test]
fn a_selected_patient_missing_in_the_dataset_is_a_failed_load() {
    let patient_id = Uuid::from_u128(8);
    let selections = [AnalysisSelection { patient_id, analysis_id: Some(Uuid::from_u128(80)) }];

    let error = loaded_patients(&selections, &Default::default()).unwrap_err();

    assert!(
        matches!(&error, VariantFilterError::LoadFailed { detail } if detail.contains(&patient_id.to_string())),
        "unexpected error: {error:?}"
    );
}


// `TASK-050` §1: the cancellation is checked before the database and before publishing (R-CONC-5).

fn fixture_request(session: &str) -> LoadSnvDataRequest {
    LoadSnvDataRequest {
        session_key: session.to_owned(),
        user_id: "user-cancel".to_owned(),
        patient_ids: vec![Uuid::from_u128(1)],
    }
}

#[test]
fn the_fixture_load_publishes_when_nothing_is_cancelled() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-control");

    let response = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &Never).unwrap();

    assert!(response.load_id.is_some());
    assert_eq!(cache.current("session-control").unwrap().unwrap().generation, 1);
}

#[test]
fn a_cancellation_before_the_database_makes_no_call_and_takes_no_ticket() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-early");

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(0)).unwrap_err();

    assert!(matches!(error, VariantFilterError::Cancelled { .. }), "unexpected error: {error:?}");
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
    assert_eq!(cache.begun.load(Ordering::SeqCst), 0);
    assert!(cache.current("session-cancel-early").unwrap().is_none());
}

#[test]
fn a_cancellation_before_publishing_aborts_the_ticket_and_keeps_the_previous_state() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-late");
    let previous = publish_empty_dataset(&cache, &request.session_key, &request.user_id, Uuid::from_u128(9));
    let begun_before = cache.begun.load(Ordering::SeqCst);

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(1)).unwrap_err();

    assert!(matches!(error, VariantFilterError::Cancelled { .. }), "unexpected error: {error:?}");
    assert_eq!(source.calls.load(Ordering::SeqCst), 1);
    assert_eq!(cache.begun.load(Ordering::SeqCst), begun_before + 1);
    assert_eq!(cache.aborted.load(Ordering::SeqCst), 1);
    let current = cache.current(&request.session_key).unwrap().unwrap();
    assert_eq!(current.load_id, previous);
    assert_eq!(current.generation, 1);
}
