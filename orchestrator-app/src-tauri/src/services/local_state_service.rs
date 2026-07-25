use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;
use uuid::Uuid;

const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum LocalStateError {
    #[error("unable to create local state directory: {0}")]
    CreateDirectory(#[source] std::io::Error),

    #[error("unable to read local state: {0}")]
    Read(#[source] std::io::Error),

    #[error("unable to write local state: {0}")]
    Write(#[source] std::io::Error),

    #[error("local state contains invalid JSON: {0}")]
    InvalidJson(#[source] serde_json::Error),

    #[error(
        "local state schema {found} is newer than the supported schema {supported}"
    )]
    UnsupportedSchema { found: u32, supported: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalAppState {
    pub schema_version: u32,
    pub installation_id: String,
    pub onboarding_completed: bool,
    pub first_started_at: Option<DateTime<Utc>>,
    pub last_started_at: Option<DateTime<Utc>>,
    pub app_version: String,
    pub clean_shutdown: bool,
}

impl LocalAppState {
    pub fn new(app_version: impl Into<String>) -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            installation_id: Uuid::new_v4().to_string(),
            onboarding_completed: false,
            first_started_at: None,
            last_started_at: None,
            app_version: app_version.into(),
            clean_shutdown: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StartupStatus {
    pub is_first_start: bool,
    pub recovered_from_unclean_shutdown: bool,
    pub state: LocalAppState,
}

#[derive(Debug, Clone)]
pub struct LocalStateService {
    state_directory: PathBuf,
    state_file: PathBuf,
}

impl LocalStateService {
    pub fn new(state_directory: impl Into<PathBuf>) -> Self {
        let state_directory = state_directory.into();
        let state_file = state_directory.join("state.json");

        Self {
            state_directory,
            state_file,
        }
    }

    pub fn state_path(&self) -> &Path {
        &self.state_file
    }

    pub fn load_or_initialize(
        &self,
        app_version: &str,
    ) -> Result<StartupStatus, LocalStateError> {
        fs::create_dir_all(&self.state_directory)
            .map_err(LocalStateError::CreateDirectory)?;

        let mut state = if self.state_file.exists() {
            self.load()?
        } else {
            LocalAppState::new(app_version)
        };

        if state.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(LocalStateError::UnsupportedSchema {
                found: state.schema_version,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }

        let now = Utc::now();
        let is_first_start = state.first_started_at.is_none();
        let recovered_from_unclean_shutdown = !state.clean_shutdown;

        if is_first_start {
            state.first_started_at = Some(now);
        }

        state.last_started_at = Some(now);
        state.app_version = app_version.to_owned();
        state.clean_shutdown = false;

        self.save(&state)?;

        Ok(StartupStatus {
            is_first_start,
            recovered_from_unclean_shutdown,
            state,
        })
    }

    pub fn mark_onboarding_complete(
        &self,
    ) -> Result<LocalAppState, LocalStateError> {
        let mut state = self.load()?;
        state.onboarding_completed = true;
        self.save(&state)?;

        Ok(state)
    }

    pub fn mark_clean_shutdown(&self) -> Result<(), LocalStateError> {
        let mut state = self.load()?;
        state.clean_shutdown = true;
        self.save(&state)
    }

    pub fn load(&self) -> Result<LocalAppState, LocalStateError> {
        let content =
            fs::read_to_string(&self.state_file).map_err(LocalStateError::Read)?;

        serde_json::from_str(&content).map_err(LocalStateError::InvalidJson)
    }

    pub fn save(&self, state: &LocalAppState) -> Result<(), LocalStateError> {
        fs::create_dir_all(&self.state_directory)
            .map_err(LocalStateError::CreateDirectory)?;

        let temporary_file = self.state_file.with_extension("json.tmp");

        let json = serde_json::to_string_pretty(state)
            .map_err(LocalStateError::InvalidJson)?;

        fs::write(&temporary_file, json).map_err(LocalStateError::Write)?;

        fs::rename(&temporary_file, &self.state_file)
            .map_err(LocalStateError::Write)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn initializes_first_start_state() {
        let directory = tempdir().expect("temporary directory");
        let service = LocalStateService::new(directory.path());

        let startup = service
            .load_or_initialize("1.0.0")
            .expect("initialization succeeds");

        assert!(startup.is_first_start);
        assert!(!startup.state.onboarding_completed);
        assert!(startup.state.first_started_at.is_some());
        assert!(!startup.state.clean_shutdown);
    }

    #[test]
    fn detects_future_schema_version() {
        let directory = tempdir().expect("temporary directory");
        let service = LocalStateService::new(directory.path());

        fs::create_dir_all(directory.path()).expect("directory creation");

        fs::write(
            service.state_path(),
            r#"{
                "schemaVersion": 99,
                "installationId": "test",
                "onboardingCompleted": false,
                "firstStartedAt": null,
                "lastStartedAt": null,
                "appVersion": "test",
                "cleanShutdown": true
            }"#,
        )
        .expect("state write");

        let result = service.load_or_initialize("1.0.0");

        assert!(matches!(
            result,
            Err(LocalStateError::UnsupportedSchema {
                found: 99,
                supported: 1
            })
        ));
    }

    #[test]
    fn records_onboarding_completion() {
        let directory = tempdir().expect("temporary directory");
        let service = LocalStateService::new(directory.path());

        service
            .load_or_initialize("1.0.0")
            .expect("initialization succeeds");

        let state = service
            .mark_onboarding_complete()
            .expect("onboarding completion succeeds");

        assert!(state.onboarding_completed);
    }

    #[test]
    fn detects_unclean_shutdown() {
        let directory = tempdir().expect("temporary directory");
        let service = LocalStateService::new(directory.path());

        service
            .load_or_initialize("1.0.0")
            .expect("first start succeeds");

        let second_start = service
            .load_or_initialize("1.0.0")
            .expect("second start succeeds");

        assert!(!second_start.is_first_start);
        assert!(second_start.recovered_from_unclean_shutdown);
    }
}

