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
        load::{ SnvLoadSource, loaded_patients, publish_loaded, load_snvs_with },
    },
    Domain::{ PatientSpecificNames, SnvDataset, SnvLookups, SnvRawData, VariantFilterError },
    Domain::SnvLoad::{
        AnalysisSelection,
        LoadFacts,
        SelectionCheck,
        LoadSnvDataRequest,
        LoadedPatient,
        SnvLoadCommand,
        SnvLoadTicket,
        SnvLoadWarningCode,
    },
};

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

fn verdict(pair: &AnalysisSelection, belongs_to_patient: bool, has_snv_data: bool) -> SelectionCheck {
    SelectionCheck {
        patient_id: pair.patient_id,
        analysis_id: pair.analysis_id,
        belongs_to_patient,
        has_snv_data,
    }
}

/// The pair of patient `n` with its analysis `n + 10`.
fn pair(n: u128) -> AnalysisSelection {
    AnalysisSelection { patient_id: Uuid::from_u128(n), analysis_id: Uuid::from_u128(n + 10) }
}

const ONE_PATIENT_PAYLOAD: &str = include_str!("../../fixtures/snv_payload_one_patient.json");

struct Source {
    calls: AtomicUsize,
    /// The selections of every call, to check what the source was asked for.
    asked: std::sync::Mutex<Vec<Vec<AnalysisSelection>>>,
    /// What `check` answers; `None`: every pair belongs to its patient and has SNV data.
    check_result: Option<Result<Vec<SelectionCheck>, VariantFilterError>>,
    check_calls: AtomicUsize,
    result: Result<String, VariantFilterError>,
}

impl Source {
    fn returning(result: Result<String, VariantFilterError>) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            asked: std::sync::Mutex::new(Vec::new()),
            check_result: None,
            check_calls: AtomicUsize::new(0),
            result,
        }
    }

    fn checking(mut self, result: Result<Vec<SelectionCheck>, VariantFilterError>) -> Self {
        self.check_result = Some(result);
        self
    }
}

impl SnvLoadSource for Source {
    fn check(&self, _user_id: &str, selections: &[AnalysisSelection]) -> Result<Vec<SelectionCheck>, VariantFilterError> {
        self.check_calls.fetch_add(1, Ordering::SeqCst);
        self.check_result.clone().unwrap_or_else(|| Ok(selections.iter().map(|pair| verdict(pair, true, true)).collect()))
    }

    fn load(&self, _user_id: &str, selections: &[AnalysisSelection]) -> Result<String, VariantFilterError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.asked.lock().unwrap().push(selections.to_vec());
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
        selections: vec![pair(3)],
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
        selections: vec![pair(5)],
    };

    let cache = SessionCache::default().raw();
    let error = load_snvs_with(&source, &cache, &request, "user-invalid-payload", &names(), &Never).unwrap_err();

    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "unexpected error: {error:?}");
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
        selections: vec![pair(6)],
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
        selections: vec![AnalysisSelection { patient_id, analysis_id }],
    };

    let response = publish_loaded(&session_cache.raw(), command, &names(), &Never).unwrap();

    let state = session_cache.state().current(session, user).unwrap().unwrap();
    // The state keeps the ids only; the display fields are looked up in the dataset (R-CACHE-1).
    assert_eq!(
        state.facts.patients,
        vec![AnalysisSelection { patient_id, analysis_id }]
    );
    assert_eq!(
        response.patients,
        vec![LoadedPatient {
            patient_id,
            analysis_id,
            primary_hospital_id: format!("H-{patient_id}"),
            first_name: "Test".to_owned(),
            last_name: "Patient".to_owned(),
        }]
    );
    assert_eq!(state.facts.warnings, response.warnings);
    assert!(state.facts.warnings.is_empty(), "no warning about an automatic selection any more");
    assert!(state.filter.is_none());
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
            AnalysisSelection { patient_id: patient_one, analysis_id: analysis_one },
            AnalysisSelection { patient_id: patient_two, analysis_id: analysis_two },
        ],
    };

    let error = publish_loaded(&cache, command, &names(), &Never).unwrap_err();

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
        AnalysisSelection { patient_id: patient_one, analysis_id: analysis_one },
        AnalysisSelection { patient_id: patient_two, analysis_id: analysis_two },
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
    let result = publish_loaded(&cache, command, specific, &Never);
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

// `TASK-053`: values that do not fit the type of their column.

#[test]
fn values_that_do_not_fit_their_column_type_give_one_collective_warning_without_values() {
    // A zygosity outside het, hom, loh, unk (two records) and text in a number column.
    let mut builder = FixtureBuilder::default();
    let (patient_one, analysis_one) = builder.add_patient_with_analysis();
    let (patient_two, analysis_two) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(VariantFilter::Domain::Chromosome::Seven, 100, "A", "G");
    builder.add_occurrence(variant, analysis_one, "wt", &[("t_alt_count", "SECRETVALUE")]);
    builder.add_occurrence(variant, analysis_two, "wt", &[]);
    let selections = vec![
        AnalysisSelection { patient_id: patient_one, analysis_id: analysis_one },
        AnalysisSelection { patient_id: patient_two, analysis_id: analysis_two },
    ];
    let raw = builder.into_raw();
    let (session_cache, result) = publish("session-w5", &raw, selections, &names());
    let response = result.unwrap();

    let messages = without_patient(&response, SnvLoadWarningCode::AnnotationValueTypeMismatch);
    assert_eq!(messages.len(), 1, "one warning after the load, not one per value");
    assert!(messages[0].contains("zygosity") && messages[0].contains("t_alt_count"), "{}", messages[0]);
    assert!(messages[0].starts_with('3'), "the count of values: {}", messages[0]);
    assert!(!messages[0].contains("SECRETVALUE") && !messages[0].contains("wt"), "no values in the message: {}", messages[0]);
    let state = session_cache.state().current("session-w5", "user-w").unwrap().unwrap();
    assert!(state.facts.warnings.iter().any(|w| w.code == SnvLoadWarningCode::AnnotationValueTypeMismatch));
}

#[test]
fn values_that_fit_their_column_type_give_no_type_warning() {
    let (raw, selections, _, _) = two_patients(["OMIM:1", "OMIM:1"], ["het", " HOM "]);
    let (_, result) = publish("session-w6", &raw, selections, &names());
    assert!(without_patient(&result.unwrap(), SnvLoadWarningCode::AnnotationValueTypeMismatch).is_empty());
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
    let selections = vec![AnalysisSelection { patient_id: patient, analysis_id: analysis }];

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
    let selections = [AnalysisSelection { patient_id, analysis_id: Uuid::from_u128(80) }];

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
        selections: vec![pair(1)],
    }
}

#[test]
fn the_fixture_load_publishes_when_nothing_is_cancelled() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-control");

    let response = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &Never).unwrap();

    assert_eq!(response.generation, 1);
    assert_eq!(cache.current("session-control").unwrap().unwrap().generation, 1);
}

#[test]
fn a_cancellation_before_the_database_makes_no_call_and_takes_no_ticket() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-early");

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(0)).unwrap_err();

    assert!(matches!(error, VariantFilterError::Cancelled { .. }), "unexpected error: {error:?}");
    assert_eq!(source.check_calls.load(Ordering::SeqCst), 0);
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
    assert_eq!(cache.begun.load(Ordering::SeqCst), 0);
    assert!(cache.current("session-cancel-early").unwrap().is_none());
}

#[test]
fn a_cancellation_after_the_check_takes_no_ticket_and_does_not_load() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-check");

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(1)).unwrap_err();

    assert!(matches!(error, VariantFilterError::Cancelled { .. }), "unexpected error: {error:?}");
    assert_eq!(source.check_calls.load(Ordering::SeqCst), 1);
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
    assert_eq!(cache.begun.load(Ordering::SeqCst), 0);
}

#[test]
fn a_cancellation_after_reading_aborts_the_ticket_and_keeps_the_previous_state() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-late");
    let previous = publish_empty_dataset(&cache, &request.session_key, &request.user_id, Uuid::from_u128(9));
    let begun_before = cache.begun.load(Ordering::SeqCst);

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(2)).unwrap_err();

    assert!(matches!(error, VariantFilterError::Cancelled { .. }), "unexpected error: {error:?}");
    assert_eq!(source.calls.load(Ordering::SeqCst), 1);
    assert_eq!(cache.begun.load(Ordering::SeqCst), begun_before + 1);
    assert_eq!(cache.aborted.load(Ordering::SeqCst), 1);
    let current = cache.current(&request.session_key).unwrap().unwrap();
    assert_eq!(current.load_id, previous);
    assert_eq!(current.generation, 1);
}

#[test]
fn a_cancellation_while_the_dataset_is_built_publishes_nothing() {
    // The fourth question comes after the payload was normalized and the dataset and its lookup
    // data were built, directly before the cache is written (R-CONC-5).
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = fixture_request("session-cancel-build");
    let previous = publish_empty_dataset(&cache, &request.session_key, &request.user_id, Uuid::from_u128(9));

    let error = load_snvs_with(&source, &cache, &request, "user-cancel", &names(), &CancelsAfter::new(3)).unwrap_err();

    let VariantFilterError::Cancelled { detail } = &error else {
        panic!("unexpected error: {error:?}");
    };
    assert!(detail.contains("before the dataset was published"), "unexpected detail: {detail}");
    assert_eq!(cache.aborted.load(Ordering::SeqCst), 1);
    let current = cache.current(&request.session_key).unwrap().unwrap();
    assert_eq!(current.load_id, previous);
    assert_eq!(current.generation, 1);
}


// `TASK-050` §2: the chosen analyses are asked for, checked, and loaded.

fn request_of(session: &str, selections: Vec<AnalysisSelection>) -> LoadSnvDataRequest {
    LoadSnvDataRequest { session_key: session.to_owned(), user_id: "user-sel".to_owned(), selections }
}

#[test]
fn the_source_is_asked_for_exactly_the_chosen_pairs() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = request_of("session-pairs", vec![pair(1)]);

    let response = load_snvs_with(&source, &cache, &request, "user-sel", &names(), &Never).unwrap();

    assert_eq!(*source.asked.lock().unwrap(), vec![vec![pair(1)]]);
    assert_eq!(response.patients[0].analysis_id, Uuid::from_u128(11));
    assert_eq!(cache.current("session-pairs").unwrap().unwrap().patient_ids, vec![Uuid::from_u128(1)]);
}

#[test]
fn the_response_has_no_status_and_no_warning_about_an_automatic_selection() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let request = request_of("session-shape", vec![pair(1)]);

    let response = load_snvs_with(&source, &cache, &request, "user-sel", &names(), &Never).unwrap();

    let json = serde_json::to_value(&response).unwrap();
    assert!(json.get("status").is_none(), "{json}");
    assert!(json["load_id"].is_string() && json["generation"].is_u64());
    assert_eq!(json["patients"][0]["analysis_id"], serde_json::json!(Uuid::from_u128(11)));
    let codes: Vec<&str> = json["warnings"].as_array().unwrap().iter().filter_map(|w| w["code"].as_str()).collect();
    assert!(!codes.contains(&"TEMPORARY_ANALYSIS_AUTO_SELECTION") && !codes.contains(&"NO_ANALYSIS_FOUND"), "{codes:?}");
}

#[test]
fn an_empty_selection_is_missing_patient_ids_and_asks_nobody() {
    let source = Source::returning(Ok("{}".to_owned()));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_of("s", Vec::new()), "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(&error, VariantFilterError::MissingPatientIds { detail } if detail.contains("selections")), "{error:?}");
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
    assert_eq!(cache.begun.load(Ordering::SeqCst), 0);
}

#[test]
fn a_patient_twice_in_the_selection_is_a_duplicate() {
    let source = Source::returning(Ok("{}".to_owned()));
    let cache = RecordingCache::new();
    let twice = AnalysisSelection { patient_id: Uuid::from_u128(1), analysis_id: Uuid::from_u128(99) };

    let error = load_snvs_with(&source, &cache, &request_of("s", vec![pair(1), twice]), "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(error, VariantFilterError::DuplicatePatientIds { .. }), "{error:?}");
    assert_eq!(source.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_payload_with_other_pairs_than_asked_fails_the_load_and_keeps_the_previous_state() {
    // The fixture holds patient 1 with analysis 11; the request chose analysis 12.
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();
    let wrong = AnalysisSelection { patient_id: Uuid::from_u128(1), analysis_id: Uuid::from_u128(12) };
    let request = request_of("session-other-pair", vec![wrong]);
    let previous = publish_empty_dataset(&cache, &request.session_key, &request.user_id, Uuid::from_u128(9));

    let error = load_snvs_with(&source, &cache, &request, "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "{error:?}");
    assert_eq!(cache.aborted.load(Ordering::SeqCst), 1);
    assert_eq!(cache.current(&request.session_key).unwrap().unwrap().load_id, previous);
}

#[test]
fn a_payload_without_the_chosen_analysis_fails_the_load() {
    let payload = serde_json::json!({ "selections": [] }).to_string();
    let source = Source::returning(Ok(payload));
    let cache = RecordingCache::new();
    let request = request_of("session-no-selection", vec![pair(1)]);

    let error = load_snvs_with(&source, &cache, &request, "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "{error:?}");
    assert!(cache.current(&request.session_key).unwrap().is_none());
}


// `TASK-050` §5: the check of the chosen pairs runs before the ticket is taken.

fn request_with_pairs(session: &str, numbers: &[u128]) -> LoadSnvDataRequest {
    request_of(session, numbers.iter().map(|n| pair(*n)).collect())
}

fn assert_nothing_started(source: &Source, cache: &RecordingCache, session: &str) {
    assert_eq!(source.calls.load(Ordering::SeqCst), 0, "no load query");
    assert_eq!(cache.begun.load(Ordering::SeqCst), 0, "no ticket");
    assert!(cache.current(session).unwrap().is_none());
}

#[test]
fn the_check_is_asked_with_the_chosen_pairs_and_passes_good_pairs() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()));
    let cache = RecordingCache::new();

    load_snvs_with(&source, &cache, &request_with_pairs("s-ok", &[1]), "user-sel", &names(), &Never).unwrap();

    assert_eq!(source.check_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn an_analysis_of_another_patient_is_refused_before_any_ticket() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()))
        .checking(Ok(vec![verdict(&pair(1), false, true)]));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_with_pairs("s-foreign", &[1]), "user-sel", &names(), &Never).unwrap_err();

    assert!(
        matches!(&error, VariantFilterError::AnalysisNotOfPatient { detail }
            if detail.contains(&Uuid::from_u128(1).to_string()) && detail.contains(&Uuid::from_u128(11).to_string())),
        "{error:?}"
    );
    assert_nothing_started(&source, &cache, "s-foreign");
}

#[test]
fn an_analysis_without_snv_data_is_refused_before_any_ticket() {
    let source = Source::returning(Ok(ONE_PATIENT_PAYLOAD.to_owned()))
        .checking(Ok(vec![verdict(&pair(1), true, false)]));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_with_pairs("s-empty", &[1]), "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(&error, VariantFilterError::AnalysisWithoutSnvData { detail } if detail.contains(&Uuid::from_u128(11).to_string())), "{error:?}");
    assert_nothing_started(&source, &cache, "s-empty");
}

#[test]
fn a_foreign_analysis_wins_over_a_missing_snv_dataset_and_all_faulty_pairs_are_named() {
    let source = Source::returning(Ok("{}".to_owned())).checking(Ok(vec![
        verdict(&pair(1), true, false),
        verdict(&pair(2), false, false),
        verdict(&pair(3), true, true),
        verdict(&pair(4), false, true),
    ]));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_with_pairs("s-both", &[1, 2, 3, 4]), "user-sel", &names(), &Never).unwrap_err();

    let VariantFilterError::AnalysisNotOfPatient { detail } = &error else { panic!("{error:?}") };
    for faulty in [2u128, 4] {
        assert!(detail.contains(&Uuid::from_u128(faulty).to_string()) && detail.contains(&Uuid::from_u128(faulty + 10).to_string()), "{detail}");
    }
    assert!(!detail.contains(&Uuid::from_u128(3).to_string()), "{detail}");
    assert!(!detail.contains(&Uuid::from_u128(11).to_string()), "the pair without SNV data is not the cause here: {detail}");
    assert_nothing_started(&source, &cache, "s-both");
}

#[test]
fn several_pairs_without_snv_data_give_one_error_that_names_them_all() {
    let source = Source::returning(Ok("{}".to_owned())).checking(Ok(vec![
        verdict(&pair(1), true, false),
        verdict(&pair(2), true, false),
    ]));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_with_pairs("s-two-empty", &[1, 2]), "user-sel", &names(), &Never).unwrap_err();

    let VariantFilterError::AnalysisWithoutSnvData { detail } = &error else { panic!("{error:?}") };
    assert!(detail.contains(&Uuid::from_u128(11).to_string()) && detail.contains(&Uuid::from_u128(12).to_string()), "{detail}");
}

#[test]
fn a_check_result_that_misses_a_pair_or_holds_a_foreign_one_is_a_failed_load() {
    let cases = [
        vec![verdict(&pair(1), true, true)],
        vec![verdict(&pair(1), true, true), verdict(&pair(2), true, true), verdict(&pair(3), true, true)],
        vec![verdict(&pair(1), true, true), verdict(&pair(3), true, true)],
        vec![verdict(&pair(1), true, true), verdict(&pair(1), true, true)],
    ];
    for (position, result) in cases.into_iter().enumerate() {
        let source = Source::returning(Ok("{}".to_owned())).checking(Ok(result));
        let cache = RecordingCache::new();
        let session = format!("s-incomplete-{position}");

        let error = load_snvs_with(&source, &cache, &request_with_pairs(&session, &[1, 2]), "user-sel", &names(), &Never).unwrap_err();

        assert!(matches!(error, VariantFilterError::LoadFailed { .. }), "case {position}: {error:?}");
        assert_nothing_started(&source, &cache, &session);
    }
}

#[test]
fn a_failing_check_query_is_returned_and_starts_nothing() {
    let failure = VariantFilterError::LoadFailed { detail: "check query failed".to_owned() };
    let source = Source::returning(Ok("{}".to_owned())).checking(Err(failure.clone()));
    let cache = RecordingCache::new();

    let error = load_snvs_with(&source, &cache, &request_with_pairs("s-check-fails", &[1]), "user-sel", &names(), &Never).unwrap_err();

    assert_eq!(error, failure);
    assert_nothing_started(&source, &cache, "s-check-fails");
}

#[test]
fn a_refused_load_keeps_the_dataset_that_was_loaded_before() {
    let source = Source::returning(Ok("{}".to_owned())).checking(Ok(vec![verdict(&pair(1), false, false)]));
    let cache = RecordingCache::new();
    let session = "s-keeps";
    let previous = publish_empty_dataset(&cache, session, "user-sel", Uuid::from_u128(9));

    let error = load_snvs_with(&source, &cache, &request_with_pairs(session, &[1]), "user-sel", &names(), &Never).unwrap_err();

    assert!(matches!(error, VariantFilterError::AnalysisNotOfPatient { .. }));
    assert_eq!(cache.current(session).unwrap().unwrap().load_id, previous);
}
