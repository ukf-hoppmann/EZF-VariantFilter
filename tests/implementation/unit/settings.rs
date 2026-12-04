//! `ResolvedSettings::resolve`: the order environment, file, default and the fallback rules.
use std::{ collections::HashMap, time::Duration };
use VariantFilter::Application::{
    cache_policy::CacheTimer,
    settings::{ ResolvedSettings, SettingData, SettingSource, SettingsFileState },
};

fn resolve(file: &SettingsFileState, env: &[(&str, &str)]) -> ResolvedSettings {
    let values: HashMap<String, String> = env
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    ResolvedSettings::resolve(file, |key| values.get(key).cloned())
}

fn text(json: &str) -> SettingsFileState {
    SettingsFileState::Text(json.to_owned())
}

fn source_of(settings: &ResolvedSettings, key: &str) -> SettingSource {
    settings.values
        .iter()
        .find(|value| value.key == key)
        .unwrap_or_else(|| panic!("no value {key}"))
        .source
}

#[test]
fn without_file_and_environment_the_defaults_apply() {
    let settings = resolve(&SettingsFileState::Missing, &[]);
    let policy = settings.session_cache;
    assert_eq!(settings.filter.block_size, 4096);
    assert_eq!(settings.filter.threads, 1);
    assert_eq!(policy.session_ttl, Duration::from_secs(30 * 60));
    assert_eq!(policy.max_sessions, 16);
    assert_eq!(policy.raw, CacheTimer::FollowSession);
    assert_eq!(policy.filtered, CacheTimer::FollowSession);
    assert_eq!(policy.table_view, CacheTimer::FollowSession);
    assert_eq!(policy.state, CacheTimer::FollowSession);
    assert_eq!(policy.filtered_max_bytes, 128 * 1024 * 1024);
    assert_eq!(policy.table_view_max_bytes, 128 * 1024 * 1024);
    assert!(settings.warnings.is_empty());
    assert_eq!(settings.values.len(), 10);
    assert!(settings.values.iter().all(|value| value.source == SettingSource::Default));
}

#[test]
fn values_from_the_file_are_used() {
    let file = text(
        r#"{
            "filter": { "block_size": 128, "threads": 3 },
            "session": { "ttl_minutes": 60, "max_sessions": 4 },
            "raw": { "ttl_minutes": 50 },
            "filtered": { "ttl_minutes": 10, "max_bytes": 500 },
            "table_view": { "ttl_minutes": "session", "max_bytes": 600 },
            "state": { "ttl_minutes": 20 }
        }"#
    );
    let settings = resolve(&file, &[]);
    let policy = settings.session_cache;
    assert_eq!(settings.filter.block_size, 128);
    assert_eq!(settings.filter.threads, 3);
    assert_eq!(policy.session_ttl, Duration::from_secs(60 * 60));
    assert_eq!(policy.max_sessions, 4);
    assert_eq!(policy.raw, CacheTimer::Own(Duration::from_secs(50 * 60)));
    assert_eq!(policy.filtered, CacheTimer::Own(Duration::from_secs(10 * 60)));
    assert_eq!(policy.filtered_max_bytes, 500);
    assert_eq!(policy.table_view, CacheTimer::FollowSession);
    assert_eq!(policy.table_view_max_bytes, 600);
    assert_eq!(policy.state, CacheTimer::Own(Duration::from_secs(20 * 60)));
    assert!(settings.warnings.is_empty());
    assert!(settings.values.iter().all(|value| value.source == SettingSource::File));
}

#[test]
fn a_partial_file_leaves_the_other_values_at_their_defaults() {
    let settings = resolve(&text(r#"{ "session": { "max_sessions": 3 } }"#), &[]);
    assert_eq!(settings.session_cache.max_sessions, 3);
    assert_eq!(source_of(&settings, "session.max_sessions"), SettingSource::File);
    assert_eq!(source_of(&settings, "session.ttl_minutes"), SettingSource::Default);
    assert!(settings.warnings.is_empty());
}

#[test]
fn the_word_session_is_a_timer_that_follows_the_session_in_file_and_environment() {
    let file = text(r#"{ "filtered": { "ttl_minutes": 5 } }"#);
    let from_file = resolve(&file, &[]);
    assert_eq!(from_file.session_cache.filtered, CacheTimer::Own(Duration::from_secs(300)));

    for word in ["session", " Session "] {
        let from_env = resolve(&file, &[("VARIANT_FILTER_FILTERED_TTL_MINUTES", word)]);
        assert_eq!(from_env.session_cache.filtered, CacheTimer::FollowSession, "{word:?}");
        assert_eq!(source_of(&from_env, "filtered.ttl_minutes"), SettingSource::Environment);
        assert!(from_env.warnings.is_empty(), "{word:?}");
    }
}

#[test]
fn the_word_session_is_no_value_for_the_session_timer_or_a_budget() {
    let file = text(r#"{ "session": { "ttl_minutes": "session" }, "filtered": { "max_bytes": "session" } }"#);
    let settings = resolve(&file, &[("VARIANT_FILTER_SESSION_MAX_SESSIONS", "session")]);
    assert_eq!(settings.session_cache.session_ttl, Duration::from_secs(30 * 60));
    assert_eq!(settings.session_cache.filtered_max_bytes, 128 * 1024 * 1024);
    assert_eq!(settings.session_cache.max_sessions, 16);
    assert_eq!(settings.warnings.len(), 3, "{:?}", settings.warnings);
}

#[test]
fn a_timer_longer_than_the_session_timer_is_reported() {
    let file = text(r#"{ "session": { "ttl_minutes": 10 }, "raw": { "ttl_minutes": 11 }, "filtered": { "ttl_minutes": 10 } }"#);
    let settings = resolve(&file, &[]);
    assert_eq!(settings.warnings.len(), 1, "{:?}", settings.warnings);
    assert!(settings.warnings[0].contains("raw.ttl_minutes"), "{:?}", settings.warnings);
}

#[test]
fn an_environment_variable_overrides_the_file() {
    let file = text(r#"{ "filter": { "block_size": 128 } }"#);
    let settings = resolve(&file, &[("VARIANT_FILTER_FILTER_BLOCK_SIZE", "64")]);
    assert_eq!(settings.filter.block_size, 64);
    assert_eq!(source_of(&settings, "filter.block_size"), SettingSource::Environment);
}

#[test]
fn every_environment_name_is_read() {
    let settings = resolve(
        &SettingsFileState::Missing,
        &[
            ("VARIANT_FILTER_FILTER_BLOCK_SIZE", "11"),
            ("VARIANT_FILTER_FILTER_THREADS", "18"),
            ("VARIANT_FILTER_SESSION_TTL_MINUTES", "12"),
            ("VARIANT_FILTER_SESSION_MAX_SESSIONS", "13"),
            ("VARIANT_FILTER_RAW_TTL_MINUTES", "9"),
            ("VARIANT_FILTER_FILTERED_TTL_MINUTES", "8"),
            ("VARIANT_FILTER_FILTERED_MAX_BYTES", "17"),
            ("VARIANT_FILTER_TABLE_VIEW_TTL_MINUTES", "7"),
            ("VARIANT_FILTER_TABLE_VIEW_MAX_BYTES", "19"),
            ("VARIANT_FILTER_STATE_TTL_MINUTES", "6"),
        ]
    );
    let policy = settings.session_cache;
    assert_eq!(settings.filter.block_size, 11);
    assert_eq!(settings.filter.threads, 18);
    assert_eq!(policy.session_ttl, Duration::from_secs(12 * 60));
    assert_eq!(policy.max_sessions, 13);
    assert_eq!(policy.raw, CacheTimer::Own(Duration::from_secs(9 * 60)));
    assert_eq!(policy.filtered, CacheTimer::Own(Duration::from_secs(8 * 60)));
    assert_eq!(policy.filtered_max_bytes, 17);
    assert_eq!(policy.table_view, CacheTimer::Own(Duration::from_secs(7 * 60)));
    assert_eq!(policy.table_view_max_bytes, 19);
    assert_eq!(policy.state, CacheTimer::Own(Duration::from_secs(6 * 60)));
    assert!(settings.values.iter().all(|value| value.source == SettingSource::Environment));
    assert!(settings.warnings.is_empty());
}

#[test]
fn an_invalid_environment_value_falls_back_to_the_file_and_warns() {
    let file = text(r#"{ "filter": { "block_size": 128 } }"#);
    for value in ["abc", "0", "-5", "1.5"] {
        let settings = resolve(&file, &[("VARIANT_FILTER_FILTER_BLOCK_SIZE", value)]);
        assert_eq!(settings.filter.block_size, 128, "value {value:?}");
        assert_eq!(source_of(&settings, "filter.block_size"), SettingSource::File);
        assert_eq!(settings.warnings.len(), 1, "value {value:?}");
        assert!(settings.warnings[0].contains("VARIANT_FILTER_FILTER_BLOCK_SIZE"));
    }
}

#[test]
fn an_empty_environment_value_is_ignored_without_a_warning() {
    let settings = resolve(&SettingsFileState::Missing, &[("VARIANT_FILTER_FILTER_BLOCK_SIZE", "  ")]);
    assert_eq!(settings.filter.block_size, 4096);
    assert!(settings.warnings.is_empty());
}

#[test]
fn an_invalid_file_value_falls_back_to_the_default_and_warns() {
    for json in [
        r#"{ "filter": { "block_size": 0 } }"#,
        r#"{ "filter": { "block_size": -3 } }"#,
        r#"{ "filter": { "block_size": 1.5 } }"#,
        r#"{ "filter": { "block_size": "128" } }"#,
        r#"{ "filter": { "block_size": null } }"#,
    ] {
        let settings = resolve(&text(json), &[]);
        assert_eq!(settings.filter.block_size, 4096, "{json}");
        assert_eq!(source_of(&settings, "filter.block_size"), SettingSource::Default);
        assert_eq!(settings.warnings.len(), 1, "{json}");
        assert!(settings.warnings[0].contains("filter.block_size"), "{json}");
    }
}

#[test]
fn a_file_that_cannot_be_parsed_is_ignored_as_a_whole() {
    for content in ["", "{", "not json", "[1, 2]", "42"] {
        let settings = resolve(&text(content), &[("VARIANT_FILTER_SESSION_MAX_SESSIONS", "9")]);
        assert_eq!(settings.session_cache.max_sessions, 9, "{content:?}");
        assert_eq!(settings.filter.block_size, 4096, "{content:?}");
        assert_eq!(settings.warnings.len(), 1, "{content:?}");
    }
}

#[test]
fn an_unreadable_file_warns_and_the_other_sources_apply() {
    let settings = resolve(&SettingsFileState::Unreadable("permission denied".into()), &[]);
    assert_eq!(settings.filter.block_size, 4096);
    assert_eq!(settings.warnings.len(), 1);
    assert!(settings.warnings[0].contains("permission denied"));
}

#[test]
fn unknown_keys_are_reported() {
    let file = text(
        r#"{ "filter": { "block_size": 128, "blok_size": 5 }, "extra": {}, "session": 3 }"#
    );
    let settings = resolve(&file, &[]);
    assert_eq!(settings.filter.block_size, 128);
    let warnings = settings.warnings.join("\n");
    assert!(warnings.contains("filter.blok_size"), "{warnings}");
    assert!(warnings.contains("extra"), "{warnings}");
    assert!(warnings.contains("session"), "{warnings}");
}

#[test]
fn the_value_lines_show_every_value_with_its_source() {
    let file = text(r#"{ "filter": { "block_size": 128 } }"#);
    let settings = resolve(&file, &[("VARIANT_FILTER_SESSION_MAX_SESSIONS", "9")]);
    let lines = settings.value_lines().join("\n");
    assert!(lines.contains("filter.block_size = 128 (file)"), "{lines}");
    assert!(lines.contains("session.max_sessions = 9 (environment)"), "{lines}");
    assert!(lines.contains("session.ttl_minutes = 30 (default)"), "{lines}");
    assert!(lines.contains("filtered.ttl_minutes = session (default)"), "{lines}");
    assert!(lines.contains("filtered.max_bytes = 134217728 (default)"), "{lines}");
}

#[test]
fn the_former_keys_are_not_read_and_the_warning_names_the_new_key() {
    let file = text(
        r#"{
            "snv_cache": { "ttl_secs": 60, "max_sessions": 3, "max_bytes": 1000 },
            "filtered_cache": { "ttl_secs": 30, "max_sessions": 2, "max_bytes": 500 }
        }"#
    );
    let settings = resolve(&file, &[]);

    assert_eq!(settings.session_cache.session_ttl, Duration::from_secs(30 * 60));
    assert_eq!(settings.session_cache.max_sessions, 16);
    assert_eq!(settings.session_cache.filtered, CacheTimer::FollowSession);
    assert_eq!(settings.session_cache.filtered_max_bytes, 128 * 1024 * 1024);
    assert!(settings.values.iter().all(|value| value.source == SettingSource::Default));
    let warnings = settings.warnings.join("\n");
    assert_eq!(settings.warnings.len(), 6, "{warnings}");
    assert!(warnings.contains("\"snv_cache.ttl_secs\" in the settings file is no longer read; use \"session.ttl_minutes\""), "{warnings}");
    assert!(warnings.contains("\"snv_cache.max_sessions\"") && warnings.contains("\"session.max_sessions\""), "{warnings}");
    assert!(warnings.contains("\"filtered_cache.ttl_secs\"") && warnings.contains("\"filtered.ttl_minutes\""), "{warnings}");
    assert!(warnings.contains("\"filtered_cache.max_bytes\"") && warnings.contains("\"filtered.max_bytes\""), "{warnings}");
    // The byte budget of the SNV cache was removed earlier (R-CONC-4): it is simply unknown.
    assert!(warnings.contains("unknown key \"snv_cache.max_bytes\""), "{warnings}");
}

#[test]
fn the_former_environment_variables_are_not_read_and_the_warning_names_the_new_one() {
    let settings = resolve(
        &SettingsFileState::Missing,
        &[
            ("VARIANT_FILTER_SNV_CACHE_TTL_SECS", "12"),
            ("VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES", "17"),
            ("VARIANT_FILTER_FILTERED_CACHE_TTL_SECS", "  "),
        ]
    );

    assert_eq!(settings.session_cache.session_ttl, Duration::from_secs(30 * 60));
    assert_eq!(settings.session_cache.filtered_max_bytes, 128 * 1024 * 1024);
    let warnings = settings.warnings.join("\n");
    assert_eq!(settings.warnings.len(), 2, "{warnings}");
    assert!(warnings.contains("VARIANT_FILTER_SNV_CACHE_TTL_SECS") && warnings.contains("VARIANT_FILTER_SESSION_TTL_MINUTES"), "{warnings}");
    assert!(warnings.contains("VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES") && warnings.contains("VARIANT_FILTER_FILTERED_MAX_BYTES"), "{warnings}");
}

#[test]
fn a_setting_value_is_shown_as_number_or_session() {
    assert_eq!(SettingData::Number(30).to_string(), "30");
    assert_eq!(SettingData::Session.to_string(), "session");
}

#[test]
fn the_thread_count_defaults_to_one_and_follows_environment_then_file() {
    let none = resolve(&SettingsFileState::Missing, &[]);
    assert_eq!(none.filter.threads, 1);
    assert_eq!(source_of(&none, "filter.threads"), SettingSource::Default);

    let file = text(r#"{ "filter": { "threads": 2 } }"#);
    let from_file = resolve(&file, &[]);
    assert_eq!(from_file.filter.threads, 2);
    assert_eq!(source_of(&from_file, "filter.threads"), SettingSource::File);

    let from_env = resolve(&file, &[("VARIANT_FILTER_FILTER_THREADS", "6")]);
    assert_eq!(from_env.filter.threads, 6);
    assert_eq!(source_of(&from_env, "filter.threads"), SettingSource::Environment);
}

#[test]
fn an_invalid_thread_count_falls_back_with_a_warning() {
    for json in [
        r#"{ "filter": { "threads": 0 } }"#,
        r#"{ "filter": { "threads": -1 } }"#,
        r#"{ "filter": { "threads": "4" } }"#,
    ] {
        let settings = resolve(&text(json), &[]);
        assert_eq!(settings.filter.threads, 1, "{json}");
        assert!(settings.warnings.iter().any(|warning| warning.contains("filter.threads")), "{json}");
    }
    let env = resolve(&SettingsFileState::Missing, &[("VARIANT_FILTER_FILTER_THREADS", "many")]);
    assert_eq!(env.filter.threads, 1);
    assert!(env.warnings[0].contains("VARIANT_FILTER_FILTER_THREADS"));
}

#[test]
fn the_thread_count_appears_in_the_value_lines() {
    let settings = resolve(&SettingsFileState::Missing, &[("VARIANT_FILTER_FILTER_THREADS", "3")]);
    assert!(settings.value_lines().contains(&"filter.threads = 3 (environment)".to_owned()));
}

#[test]
fn the_state_timer_accepts_the_word_session_and_is_reported_when_longer_than_the_session() {
    let file = text(r#"{ "state": { "ttl_minutes": "session" } }"#);
    assert_eq!(resolve(&file, &[]).session_cache.state, CacheTimer::FollowSession);

    let file = text(r#"{ "session": { "ttl_minutes": 10 }, "state": { "ttl_minutes": 11 } }"#);
    let settings = resolve(&file, &[]);
    assert_eq!(settings.warnings.len(), 1, "{:?}", settings.warnings);
    assert!(settings.warnings[0].contains("state.ttl_minutes"), "{:?}", settings.warnings);
    assert_eq!(source_of(&settings, "state.ttl_minutes"), SettingSource::File);
}

#[test]
fn an_invalid_state_timer_falls_back_to_the_default_and_warns() {
    let settings = resolve(&SettingsFileState::Missing, &[("VARIANT_FILTER_STATE_TTL_MINUTES", "soon")]);
    assert_eq!(settings.session_cache.state, CacheTimer::FollowSession);
    assert_eq!(settings.warnings.len(), 1, "{:?}", settings.warnings);
    assert!(settings.warnings[0].contains("VARIANT_FILTER_STATE_TTL_MINUTES"));
}

// `annotations.patient_specific` (`TASK-045`): required list, file only.

fn entries(settings: &ResolvedSettings) -> Vec<String> {
    settings.patient_specific.as_ref().expect("a usable list").entries().to_vec()
}

#[test]
fn the_list_of_patient_specific_annotations_is_read_from_the_file() {
    let settings = resolve(
        &text(r#"{"annotations": {"patient_specific": ["zygosity", "t_*"]}}"#),
        &[]
    );
    assert_eq!(entries(&settings), ["zygosity", "t_*"]);
    assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
}

#[test]
fn an_environment_variable_does_not_set_the_list() {
    let settings = resolve(
        &SettingsFileState::Missing,
        &[("VARIANT_FILTER_ANNOTATIONS_PATIENT_SPECIFIC", "zygosity")]
    );
    assert!(settings.patient_specific.is_err());
}

#[test]
fn an_empty_list_is_valid_and_gives_a_warning() {
    let settings = resolve(&text(r#"{"annotations": {"patient_specific": []}}"#), &[]);
    assert!(settings.patient_specific.as_ref().expect("empty is valid").is_empty());
    let warnings = settings.warnings.join("\n");
    assert!(warnings.contains("annotations.patient_specific") && warnings.contains("empty"), "{warnings}");
}

#[test]
fn a_missing_entry_is_an_error() {
    for file in [
        SettingsFileState::Missing,
        text("{}"),
        text(r#"{"filter": {"threads": 2}}"#),
        text(r#"{"annotations": {}}"#),
        text(r#"{"annotations": {"_comment": "x"}}"#),
        text(r#"{"annotations": []}"#),
        text("not json"),
    ] {
        let settings = resolve(&file, &[]);
        let error = settings.patient_specific.expect_err("missing entry");
        assert!(error.contains("annotations.patient_specific"), "{error}");
    }
}

#[test]
fn an_entry_that_cannot_be_used_is_an_error() {
    for json in [
        r#"{"annotations": {"patient_specific": "zygosity"}}"#,
        r#"{"annotations": {"patient_specific": ["zygosity", 5]}}"#,
        r#"{"annotations": {"patient_specific": ["zygosity", ""]}}"#,
        r#"{"annotations": {"patient_specific": null}}"#,
    ] {
        let settings = resolve(&text(json), &[]);
        assert!(settings.patient_specific.is_err(), "{json}");
    }
}

#[test]
fn the_comment_key_of_the_section_is_not_reported_as_unknown() {
    let settings = resolve(
        &text(r#"{"annotations": {"_comment": "explanation", "patient_specific": ["a"]}}"#),
        &[]
    );
    assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
    let other = resolve(&text(r#"{"annotations": {"other": 1, "patient_specific": ["a"]}}"#), &[]);
    assert!(other.warnings.join("\n").contains("unknown key \"annotations.other\""));
}

#[test]
fn a_comment_is_allowed_at_the_top_and_in_every_section() {
    let settings = resolve(
        &text(r#"{"_comment": "legend", "filter": {"_comment": "x", "threads": 2}, "session": {"_comment": "y"}, "data_source": {"_comment": "z"}}"#),
        &[]
    );
    assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
    let unknown = resolve(&text(r#"{"filter": {"nope": 1}}"#), &[]);
    assert!(unknown.warnings.join("\n").contains("unknown key \"filter.nope\""));
}

#[test]
fn the_template_in_the_documentation_is_a_valid_settings_file() {
    let template = include_str!("../../../docs/techdocs/VariantFilter.config.example.json");
    let settings = resolve(&text(template), &[]);
    assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
    assert_eq!(entries(&settings), ["zygosity", "t_*", "n_*"]);
}
