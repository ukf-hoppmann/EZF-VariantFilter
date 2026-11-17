//! Reads the settings file of the plugin (`Application::settings::SettingsFileSource` port).
use crate::Application::settings::{ SettingsFileSource, SettingsFileState };
use std::{ fs, io::ErrorKind, path::PathBuf };

pub(crate) struct FileSettingsSource {
    path: PathBuf,
}

impl FileSettingsSource {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl SettingsFileSource for FileSettingsSource {
    fn read(&self) -> SettingsFileState {
        match fs::read_to_string(&self.path) {
            Ok(text) => SettingsFileState::Text(text),
            Err(error) if error.kind() == ErrorKind::NotFound => SettingsFileState::Missing,
            Err(error) => SettingsFileState::Unreadable(error.to_string()),
        }
    }
}
