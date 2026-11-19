//! `ResolvedSettings::resolve`: the order environment, file, default and the fallback rules.
use std::{ collections::HashMap, time::Duration };
use VariantFilter::Application::settings::{ ResolvedSettings, SettingSource, SettingsFileState };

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
    assert_eq!(settings.filter.block_size, 4096);
    assert_eq!(settings.snv_cache.idle_ttl, Duration::from_secs(1800));
    assert_eq!(settings.snv_cache.max_sessions, 16);
    assert_eq!(settings.filtered_cache.idle_ttl, Duration::from_secs(600));
    assert_eq!(settings.filtered_cache.max_sessions, 16);
    assert_eq!(settings.filtered_cache.max_bytes, 128 * 1024 * 1024);
    assert!(settings.warnings.is_empty());
    assert_eq!(settings.values.len(), 7);
    assert_eq!(settings.filter.threads, 1);
    assert!(settings.values.iter().all(|value| value.source == SettingSource::Default));
}

#[test]
fn values_from_the_file_are_used() {
    let file = text(
        r#"{
            "filter": { "block_size": 128, "threads": 3 },
            "snv_cache": { "ttl_secs": 60, "max_sessions": 4 },
            "filtered_cache": { "ttl_secs": 30, "max_sessions": 2, "max_bytes": 500 }
        }"#
    );
    let settings = resolve(&file, &[]);
    assert_eq!(settings.filter.block_size, 128);
    assert_eq!(settings.filter.threads, 3);
    assert_eq!(settings.snv_cache.idle_ttl, Duration::from_secs(60));
    assert_eq!(settings.snv_cache.max_sessions, 4);
    assert_eq!(settings.filtered_cache.idle_ttl, Duration::from_secs(30));
    assert_eq!(settings.filtered_cache.max_sessions, 2);
    assert_eq!(settings.filtered_cache.max_bytes, 500);
    assert!(settings.warnings.is_empty());
    assert!(settings.values.iter().all(|value| value.source == SettingSource::File));
}

#[test]
fn a_partial_file_leaves_the_other_values_at_their_defaults() {
    let settings = resolve(&text(r#"{ "snv_cache": { "max_sessions": 3 } }"#), &[]);
    assert_eq!(settings.snv_cache.max_sessions, 3);
    assert_eq!(source_of(&settings, "snv_cache.max_sessions"), SettingSource::File);
    assert_eq!(source_of(&settings, "snv_cache.ttl_secs"), SettingSource::Default);
    assert!(settings.warnings.is_empty());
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
            ("VARIANT_FILTER_SNV_CACHE_TTL_SECS", "12"),
            ("VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS", "13"),
            ("VARIANT_FILTER_FILTERED_CACHE_TTL_SECS", "15"),
            ("VARIANT_FILTER_FILTERED_CACHE_MAX_SESSIONS", "16"),
            ("VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES", "17"),
            ("VARIANT_FILTER_FILTER_THREADS", "18"),
        ]
    );
    assert_eq!(settings.filter.block_size, 11);
    assert_eq!(settings.filter.threads, 18);
    assert_eq!(settings.snv_cache.idle_ttl, Duration::from_secs(12));
    assert_eq!(settings.snv_cache.max_sessions, 13);
    assert_eq!(settings.filtered_cache.idle_ttl, Duration::from_secs(15));
    assert_eq!(settings.filtered_cache.max_sessions, 16);
    assert_eq!(settings.filtered_cache.max_bytes, 17);
    assert!(settings.values.iter().all(|value| value.source == SettingSource::Environment));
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
        let settings = resolve(&text(content), &[("VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS", "9")]);
        assert_eq!(settings.snv_cache.max_sessions, 9, "{content:?}");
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
        r#"{ "filter": { "block_size": 128, "blok_size": 5 }, "extra": {}, "snv_cache": 3 }"#
    );
    let settings = resolve(&file, &[]);
    assert_eq!(settings.filter.block_size, 128);
    let warnings = settings.warnings.join("\n");
    assert!(warnings.contains("filter.blok_size"), "{warnings}");
    assert!(warnings.contains("extra"), "{warnings}");
    assert!(warnings.contains("snv_cache"), "{warnings}");
}

#[test]
fn the_value_lines_show_every_value_with_its_source() {
    let file = text(r#"{ "filter": { "block_size": 128 } }"#);
    let settings = resolve(&file, &[("VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS", "9")]);
    let lines = settings.value_lines().join("\n");
    assert!(lines.contains("filter.block_size = 128 (file)"), "{lines}");
    assert!(lines.contains("snv_cache.max_sessions = 9 (environment)"), "{lines}");
    assert!(lines.contains("filtered_cache.max_bytes = 134217728 (default)"), "{lines}");
}

#[test]
fn the_former_byte_budget_of_the_snv_cache_is_an_unknown_key() {
    // The SNV cache has no byte budget any more (R-CONC-4); an old file still loads.
    let settings = resolve(&text(r#"{ "snv_cache": { "max_bytes": 1000, "max_sessions": 3 } }"#), &[]);
    assert_eq!(settings.snv_cache.max_sessions, 3);
    let warnings = settings.warnings.join("\n");
    assert!(warnings.contains("snv_cache.max_bytes"), "{warnings}");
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
