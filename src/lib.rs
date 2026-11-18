#![allow(non_snake_case)]
/// Plugin implementation for variant filtering operations within the EZF-Backend system.
///
/// `VariantFilter` exposes its functionality through the framework-neutral endpoint contract.
///
/// # Fields
///
/// * `loaded` - Boolean flag indicating whether the plugin has been successfully loaded
///
/// # Features
///
/// * **Thread-safe**: Implements `Send` and `Sync` traits for concurrent usage
/// * **Cloneable**: Clones the plugin lifecycle state
/// * **Endpoint-driven**: Exposes plugin-local Application services and a Molgen database adapter
///   without adding new global protocol functions
///
/// # Usage
///
/// The plugin is instantiated via the side-effect-free `CreatePlugin()` factory. REST metadata and
/// handlers are exported through the framework-neutral plugin contract, while Rocket and
/// authentication remain in `UserApi`.
pub mod Api;
mod Adapters;
mod Support;
pub mod Domain;
pub mod Application;

use crate::Application::{
    cache::{ InMemorySnvCache, SnvCacheStore },
    filtered_cache::{ FilteredResultCacheStore, InMemoryFilteredResultCache },
    table_view_cache::{ InMemoryTableViewCache, TableViewCacheStore },
    settings::{ ResolvedSettings, SettingsFileSource, SettingsFileState },
};
use PluginContracts::{
    ApiContract::{
        PluginCancellation, PluginDatabaseCapability, PluginEndpointError, PluginEndpointRequest, PluginEndpointResponse, PluginHostServices, PluginLifecycleError, PluginManifest, PluginSessionContext,
    }, IPlugin::IPlugin, declare_plugin,
};

#[repr(C)]
#[repr(align(1))]
#[derive(Default)]
pub struct VariantFilter {
    loaded: bool,
    database_executor: Option<PluginDatabaseCapability>,
    // Cache ownership follows the plugin instance. No process-wide cache is shared between hosts.
    snv_cache: InMemorySnvCache,
    filtered_result_cache: InMemoryFilteredResultCache,
    table_view_cache: InMemoryTableViewCache,
    // Environment and defaults when the instance is created; the settings file is added when the
    // host loads the plugin (`on_load_with_host`).
    settings: ResolvedSettings,
}

unsafe impl Send for VariantFilter {}
unsafe impl Sync for VariantFilter {}

impl Clone for VariantFilter {
    fn clone(&self) -> Self {
        Self {
            loaded: self.loaded,
            database_executor: self.database_executor,
            // `to_box()` must create an independent plugin instance, not copy session data. The
            // resolved settings (including the settings file) are kept, the caches start empty.
            snv_cache: InMemorySnvCache::with_policy(self.settings.snv_cache),
            filtered_result_cache: InMemoryFilteredResultCache::with_policy(
                self.settings.filtered_cache
            ),
            table_view_cache: InMemoryTableViewCache::with_policy(self.settings.filtered_cache),
            settings: self.settings.clone(),
        }
    }
}

impl IPlugin for VariantFilter {
    fn to_box(&self) -> Box<dyn IPlugin> {
        Box::new(self.clone())
    }

    fn name(&self) -> String {
        "VariantFilter".to_owned()
    }

    fn on_load(&mut self) -> bool {
        self.loaded = true;
        self.loaded
    }

    fn on_load_with_host(&mut self, host_services: &PluginHostServices) -> bool {
        self.database_executor = host_services.database;
        let settings_file = host_services.plugin_directory().map(Api::settings_file_source);
        self.apply_settings(settings_file.as_deref());
        self.on_load()
    }

    fn on_unload(&mut self, _cancellation: &PluginCancellation) -> bool {
        // The host quiesces the plugin before unload, so clearing these stores cannot race with
        // active endpoint calls. Clear both before dropping the database capability.
        if let Err(error) = self.snv_cache.clear_all() {
            log::error!(target: "VariantFilter", "failed to clear SNV cache during unload: {}", error);
            return false;
        }
        if let Err(error) = self.filtered_result_cache.clear_all() {
            log::error!(target: "VariantFilter", "failed to clear filtered result cache during unload: {}", error);
            return false;
        }
        if let Err(error) = self.table_view_cache.clear_all() {
            log::error!(target: "VariantFilter", "failed to clear table view cache during unload: {}", error);
            return false;
        }
        self.loaded = false;
        self.database_executor = None;
        true
    }

    fn on_session_closed(
        &self,
        context: &PluginSessionContext,
        cancellation: &PluginCancellation
    ) -> Result<(), PluginLifecycleError> {
        if cancellation.is_cancelled() {
            return Err(PluginLifecycleError::new(
                "plugin_cancelled",
                "plugin session cleanup cancelled"
            ));
        }
        if context.session_id.trim().is_empty() {
            return Err(
                PluginLifecycleError::new(
                    "variant_filter_session_id_missing",
                    "VariantFilter cannot clear a cache without an opaque session identifier"
                )
            );
        }

        self.snv_cache.clear(&context.session_id).map_err(|error| {
            PluginLifecycleError::new(
                "variant_filter_session_cache_cleanup_failed",
                error.to_string()
            )
        })?;

        self.filtered_result_cache.clear(&context.session_id).map_err(|error| {
            PluginLifecycleError::new(
                "variant_filter_session_cache_cleanup_failed",
                error.to_string()
            )
        })?;

        self.table_view_cache.clear(&context.session_id).map_err(|error| {
            PluginLifecycleError::new(
                "variant_filter_session_cache_cleanup_failed",
                error.to_string()
            )
        })
    }

    fn isLoaded(&self) -> bool {
        self.loaded
    }

    fn manifest(&self) -> PluginManifest {
        Api::manifest()
    }

    fn handle_endpoint(
        &self,
        request: PluginEndpointRequest,
        cancellation: &PluginCancellation
    ) -> Result<PluginEndpointResponse, PluginEndpointError> {
        if cancellation.is_cancelled() {
            return Err(PluginEndpointError::new(
                499,
                "plugin_cancelled",
                "plugin call cancelled",
                None
            ));
        }
        PluginContracts::ApiContract::with_database_executor(self.database_executor, ||
            Api::handle(
                request,
                &self.snv_cache,
                &self.filtered_result_cache,
                &self.table_view_cache,
                &self.settings.filter
            )
        )
    }
}

impl VariantFilter {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The settings in effect (environment, settings file, defaults) with the source of each
    /// value and the warnings found while reading them.
    pub fn effective_settings(&self) -> &ResolvedSettings {
        &self.settings
    }

    /// Resolves the settings with the settings file (if any), rebuilds the caches with the
    /// resulting limits, and logs the effective values. Called while the plugin is being loaded,
    /// when the caches are still empty.
    fn apply_settings(&mut self, settings_file: Option<&dyn SettingsFileSource>) {
        let file = settings_file.map_or(SettingsFileState::Missing, |source| source.read());
        let settings = ResolvedSettings::resolve(&file, |key| std::env::var(key).ok());
        self.snv_cache = InMemorySnvCache::with_policy(settings.snv_cache);
        self.filtered_result_cache = InMemoryFilteredResultCache::with_policy(settings.filtered_cache);
        // The table view cache has the limits of the filtered-result cache.
        self.table_view_cache = InMemoryTableViewCache::with_policy(settings.filtered_cache);
        for line in settings.value_lines() {
            log::info!(target: "VariantFilter", "setting {line}");
        }
        for warning in &settings.warnings {
            log::warn!(target: "VariantFilter", "settings: {warning}");
        }
        self.settings = settings;
    }
}

#[must_use]
pub fn CreatePlugin() -> Box<dyn IPlugin> {
    Box::new(VariantFilter::new())
}

declare_plugin!(CreatePlugin);

#[cfg(test)]
mod instance_state_tests {
    use super::VariantFilter;
    use crate::{
        Application::{
            cache::SnvCacheStore,
            filtered_cache::{ FilteredResultEntry, FilteredResultCacheStore },
        },
        Domain::{ SnvDataset, SnvLookups, SnvRawData },
    };
    use PluginContracts::{
        ApiContract::{ PluginCancellation, PluginSessionContext },
        IPlugin::IPlugin,
    };
    use uuid::Uuid;

    fn seed_session(plugin: &VariantFilter, session_key: &str, user_id: &str, value: u128) {
        let patient_id = Uuid::from_u128(value);
        let ticket = plugin.snv_cache
            .begin_load(session_key, user_id, vec![patient_id])
            .unwrap();
        plugin.snv_cache
            .publish(
                ticket,
                vec![patient_id],
                SnvDataset::try_from_raw_data(SnvRawData::default()).unwrap(),
                SnvLookups::default()
            )
            .unwrap();

        plugin.filtered_result_cache
            .publish(FilteredResultEntry {
                session_key: session_key.to_owned(),
                user_id: user_id.to_owned(),
                raw_load_generation: 1,
                settings_fingerprint: "test-settings".to_owned(),
                occurrence_ids: Vec::new(),
                kept_variant_count: 0,
                created_at: crate::Application::filtered_cache::now(),
            })
            .unwrap();
    }

    #[test]
    fn plugin_instances_keep_both_caches_independent_and_close_only_their_session() {
        let first = VariantFilter::default();
        let second = VariantFilter::default();
        let session = "same-session-id";

        seed_session(&first, session, "user", 1);
        seed_session(&second, session, "user", 2);

        first.on_session_closed(
            &PluginSessionContext::new(session),
            &PluginCancellation::uncancelled()
        ).unwrap();

        assert!(first.snv_cache.current(session).unwrap().is_none());
        assert!(first.filtered_result_cache.current(session, "user").unwrap().is_none());
        assert!(second.snv_cache.current(session).unwrap().is_some());
        assert!(second.filtered_result_cache.current(session, "user").unwrap().is_some());
    }

    #[test]
    fn plugin_clone_starts_with_empty_instance_caches() {
        let plugin = VariantFilter::default();
        seed_session(&plugin, "clone-source", "user", 3);

        let cloned = plugin.clone();

        assert!(plugin.snv_cache.current("clone-source").unwrap().is_some());
        assert!(cloned.snv_cache.current("clone-source").unwrap().is_none());
        assert!(cloned.filtered_result_cache.current("clone-source", "user").unwrap().is_none());
    }

    #[test]
    fn unload_clears_both_instance_caches() {
        let mut plugin = VariantFilter::default();
        seed_session(&plugin, "unload-session", "user", 4);

        assert!(plugin.on_unload(&PluginCancellation::uncancelled()));
        assert!(plugin.snv_cache.current("unload-session").unwrap().is_none());
        assert!(plugin.filtered_result_cache.current("unload-session", "user").unwrap().is_none());
    }
}
