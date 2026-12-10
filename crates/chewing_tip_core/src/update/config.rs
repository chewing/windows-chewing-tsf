use std::{
    fs,
    os::windows::fs::MetadataExt,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use chewing::SearchPath;
use scoped_error::expect_error;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::config::{ChewingTsfConfig, ConfigError};

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct CheckUpdateConfig {
    pub current_update_info_url: String,
    pub last_update_check_time: u64,
    #[serde(skip)]
    pub modified_timestamp: u64,
}

impl CheckUpdateConfig {
    const FILENAME: &str = "tsf_update.toml";

    pub fn is_enabled(&self, tsf_config: &ChewingTsfConfig) -> bool {
        tsf_config.auto_check_update_channel == "development"
            || tsf_config.auto_check_update_channel == "stable"
    }

    pub fn reload_if_needed(&mut self) -> Result<bool, ConfigError> {
        expect_error("Failed to read update config from file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            let metadata = config_path.metadata()?;
            if metadata.last_write_time() < self.modified_timestamp {
                return Ok(false);
            }
            let content = fs::read_to_string(config_path)?;
            *self = toml::from_str(&content)?;
            self.modified_timestamp = metadata.last_write_time();
            Ok(true)
        })
    }
    pub fn save_file(&self) -> Result<(), ConfigError> {
        expect_error("Failed to save update config to file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            let temp = NamedTempFile::new_in(user_datadir)?;
            let content = toml::to_string_pretty(&self)?;
            fs::write(&temp, &content)?;
            temp.persist(config_path)?;
            Ok(())
        })
    }

    pub(crate) fn reset_current_update_info_url(&mut self) {
        self.current_update_info_url = String::new();
    }

    pub(crate) fn set_last_update_check_time(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .as_ref()
            .map(Duration::as_secs)
            .unwrap_or_default();
        self.last_update_check_time = now;
    }
}
