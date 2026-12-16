//! The plugin reads `VariantFilter.config.json` from the directory returned by the SDK configuration helper.
use PluginContracts::{
    ApiContract::PluginHostServices,
    IPlugin::IPlugin,
    PluginAbi::{ AbiSlice, PluginHostServicesV2 },
};
use std::{ fs, path::PathBuf };
use uuid::Uuid;
use VariantFilter::Application::settings::{ SETTINGS_FILE_NAME, SettingSource };

unsafe extern "C" fn dummy_log(_level: u8, _message: AbiSlice) {}

struct PluginDirectory(PathBuf);

impl PluginDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("variant-filter-settings-{}", Uuid::new_v4()));
        fs::create_dir_all(&path).expect("temporary plugin directory");
        Self(path)
    }

    fn services(&self) -> PluginHostServices {
        let directory = self.0.to_string_lossy().into_owned().into_bytes();
        let host = PluginHostServicesV2::new(dummy_log, None, None, AbiSlice::from_bytes(&directory));
        // `from_abi` copies the directory, so `directory` may be dropped afterwards.
        PluginHostServices::from_abi(host).expect("host services must decode")
    }

    fn configuration_directory(&self) -> PathBuf {
        self.services()
            .plugin_configuration_directory("VariantFilter")
            .expect("plugin configuration directory must be available")
    }
}

impl Drop for PluginDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn source_of(plugin: &VariantFilter::VariantFilter, key: &str) -> SettingSource {
    plugin
        .effective_settings()
        .values.iter()
        .find(|value| value.key == key)
        .expect("value is reported")
        .source
}

#[test]
fn a_settings_file_in_the_reserved_plugin_configuration_directory_is_applied_on_load() {
    let directory = PluginDirectory::new();
    fs::create_dir_all(directory.configuration_directory()).expect("create configuration directory");
    fs::write(
        directory.configuration_directory().join(SETTINGS_FILE_NAME),
        r#"{ "filter": { "block_size": 77 }, "session": { "max_sessions": 3 } }"#
    ).expect("write settings file");

    let mut plugin = VariantFilter::VariantFilter::default();
    assert!(plugin.on_load_with_host(&directory.services()));

    let settings = plugin.effective_settings();
    assert_eq!(settings.filter.block_size, 77);
    assert_eq!(settings.session_cache.max_sessions, 3);
    assert_eq!(source_of(&plugin, "filter.block_size"), SettingSource::File);
    assert!(settings.warnings.is_empty());
}

#[test]
fn a_missing_settings_file_leaves_environment_and_defaults() {
    let directory = PluginDirectory::new();
    let mut plugin = VariantFilter::VariantFilter::default();
    assert!(plugin.on_load_with_host(&directory.services()));
    assert_ne!(source_of(&plugin, "filter.block_size"), SettingSource::File);
    assert!(plugin.effective_settings().warnings.is_empty());
}

#[test]
fn an_unreadable_settings_file_is_a_warning_and_does_not_stop_the_load() {
    let directory = PluginDirectory::new();
    // A directory with the file's name cannot be read as a file.
    fs::create_dir_all(directory.configuration_directory()).expect("create configuration directory");
    fs::create_dir(directory.configuration_directory().join(SETTINGS_FILE_NAME)).expect("create directory");

    let mut plugin = VariantFilter::VariantFilter::default();
    assert!(plugin.on_load_with_host(&directory.services()));
    assert_eq!(plugin.effective_settings().warnings.len(), 1);
}

#[test]
fn a_file_that_cannot_be_parsed_is_a_warning_and_does_not_stop_the_load() {
    let directory = PluginDirectory::new();
    fs::create_dir_all(directory.configuration_directory()).expect("create configuration directory");
    fs::write(directory.configuration_directory().join(SETTINGS_FILE_NAME), "{ nope").expect("write settings file");

    let mut plugin = VariantFilter::VariantFilter::default();
    assert!(plugin.on_load_with_host(&directory.services()));
    assert_eq!(plugin.effective_settings().warnings.len(), 1);
}

#[test]
fn a_cloned_instance_keeps_the_resolved_settings() {
    let directory = PluginDirectory::new();
    fs::create_dir_all(directory.configuration_directory()).expect("create configuration directory");
    fs::write(directory.configuration_directory().join(SETTINGS_FILE_NAME), r#"{ "filter": { "block_size": 55 } }"#)
        .expect("write settings file");
    let mut plugin = VariantFilter::VariantFilter::default();
    assert!(plugin.on_load_with_host(&directory.services()));

    let copy = plugin.clone();
    assert_eq!(copy.effective_settings().filter.block_size, 55);
}
