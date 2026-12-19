// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 Kan-Ru Chen

use std::{
    fmt::Display, fs, os::windows::fs::MetadataExt, ptr::null_mut, str::FromStr, time::SystemTime,
};

use chewing::SearchPath;
use log::error;
use scoped_error::{expect_error, expect_error_fn, impl_context_error};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use windows::{
    Win32::{
        Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER, HLOCAL, LocalFree},
        Security::{
            ACL, ACL_REVISION, AddMandatoryAce, AllocateAndInitializeSid,
            Authorization::{
                EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW, SE_FILE_OBJECT,
                SE_OBJECT_TYPE, SE_REGISTRY_KEY, SetEntriesInAclW, SetNamedSecurityInfoW,
                TRUSTEE_IS_GROUP, TRUSTEE_IS_SID, TRUSTEE_W,
            },
            DACL_SECURITY_INFORMATION, FreeSid, InitializeAcl, LABEL_SECURITY_INFORMATION,
            PSECURITY_DESCRIPTOR, PSID, SECURITY_APP_PACKAGE_AUTHORITY,
            SECURITY_MANDATORY_LABEL_AUTHORITY, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        },
        Storage::{
            FileSystem::{DELETE, FILE_GENERIC_READ, FILE_GENERIC_WRITE},
            Packaging::Appx::GetCurrentPackageFullName,
        },
        System::{
            Registry::{KEY_READ, KEY_WOW64_64KEY},
            SystemServices::{
                SECURITY_APP_PACKAGE_BASE_RID, SECURITY_BUILTIN_APP_PACKAGE_RID_COUNT,
                SECURITY_BUILTIN_PACKAGE_ANY_PACKAGE, SECURITY_MANDATORY_LOW_RID,
                SYSTEM_MANDATORY_LABEL_NO_WRITE_UP,
            },
        },
    },
    core::{HSTRING, PCWSTR, PWSTR, Param, w},
};
use windows_registry::{CURRENT_USER, Key};

use crate::update::{config::CheckUpdateConfig, version};

// Writing to registry in a MSIX app container will cause a private
// copy of the HKCU hive to be created. That leads to stale config
// value so we must skip any config update while in a MSIX container.
pub fn in_msix() -> bool {
    let mut length = 0;
    let res = unsafe { GetCurrentPackageFullName(&mut length, None) };
    if res == ERROR_INSUFFICIENT_BUFFER {
        return true;
    }
    if res == APPMODEL_ERROR_NO_PACKAGE {
        return false;
    }
    // fail safe
    true
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub chewing_tsf: ChewingTsfConfig,
    pub update_config: CheckUpdateConfig,
    pub symbols_dat: String,
    pub swkb_dat: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChewingTsfConfig {
    pub switch_lang_with_shift: bool,
    pub switch_lang_with_lshift: bool,
    pub switch_lang_with_rshift: bool,
    pub shift_key_sensitivity: i32,
    pub enable_fullwidth_toggle_key: bool,
    pub enable_caps_lock: bool,
    pub lock_chinese_on_caps_lock: bool,
    pub show_notification: bool,
    pub enable_auto_learn: bool,
    pub auto_learn_user_history: bool,
    pub auto_learn_new_words: bool,
    pub auto_commit_threshold: usize,
    pub auto_commit_symbols: bool,
    pub esc_clean_all_buf: bool,
    pub full_shape_symbols: bool,
    pub upper_case_with_shift: bool,
    pub add_phrase_forward: bool,
    pub phrase_choice_rearward: bool,
    pub easy_symbols_with_shift: bool,
    pub easy_symbols_with_shift_ctrl: bool,
    pub auto_wrap_cursor: bool,
    pub keep_invalid_zhuyin: bool,
    pub beep_on_error: bool,
    pub cursor_cand_list: bool,
    pub sort_candidates_by_frequency: bool,
    pub show_cand_with_space_key: bool,
    pub cycle_first_n_selects: i32,
    pub advance_after_selection: bool,
    pub default_full_space: bool,
    pub default_english: bool,
    pub output_simp_chinese: bool,
    pub sel_key_type: i32,
    pub conv_engine: i32,
    pub cand_per_row: i32,
    pub cand_per_page: i32,
    pub font_size: i32,
    pub font_family: String,
    pub font_fg_color: String,
    pub font_bg_color: String,
    pub font_highlight_fg_color: String,
    pub font_highlight_bg_color: String,
    pub font_number_fg_color: String,
    pub cand_list_border_color: String,
    pub notify_fg_color: String,
    pub notify_bg_color: String,
    pub notify_border_color: String,
    pub keyboard_layout: i32,
    pub simulate_english_layout: i32,
    pub sync_lang_mode_openclose: bool,
    pub keybind: Vec<KeybindValue>,
    pub auto_check_update_channel: String,
    #[serde(skip)]
    pub modified_timestamp: u64,
}

impl Default for ChewingTsfConfig {
    fn default() -> Self {
        Self {
            switch_lang_with_shift: true,
            switch_lang_with_lshift: true,
            switch_lang_with_rshift: true,
            shift_key_sensitivity: 200,
            enable_fullwidth_toggle_key: false,
            enable_caps_lock: false,
            lock_chinese_on_caps_lock: true,
            show_notification: true,
            enable_auto_learn: true,
            auto_learn_user_history: true,
            auto_learn_new_words: false,
            auto_commit_threshold: 50,
            auto_commit_symbols: true,
            esc_clean_all_buf: false,
            full_shape_symbols: true,
            upper_case_with_shift: false,
            add_phrase_forward: true,
            phrase_choice_rearward: false,
            auto_wrap_cursor: false,
            keep_invalid_zhuyin: false,
            beep_on_error: false,
            easy_symbols_with_shift: true,
            easy_symbols_with_shift_ctrl: false,
            cursor_cand_list: true,
            sort_candidates_by_frequency: false,
            show_cand_with_space_key: false,
            cycle_first_n_selects: 0,
            advance_after_selection: true,
            default_full_space: false,
            default_english: false,
            output_simp_chinese: false,
            sel_key_type: 0,
            conv_engine: 1,
            cand_per_row: 3,
            cand_per_page: 9,
            font_size: 16,
            font_family: "Segoe UI".to_owned(),
            font_fg_color: "000000FF".to_owned(),
            font_bg_color: "FAFAFAFF".to_owned(),
            font_highlight_fg_color: "FFFFFFFF".to_owned(),
            font_highlight_bg_color: "000000FF".to_owned(),
            font_number_fg_color: "0000FFFF".to_owned(),
            cand_list_border_color: "D6D9DBFF".to_owned(),
            notify_fg_color: "000000FF".to_owned(),
            notify_bg_color: "FCFBDAFF".to_owned(),
            notify_border_color: "D6D9DBFF".to_owned(),
            keyboard_layout: 0,
            simulate_english_layout: 0,
            sync_lang_mode_openclose: false,
            keybind: vec![
                KeybindValue {
                    key: "Ctrl+F12".to_string(),
                    action: "toggle_simplified_chinese".to_string(),
                    param: "".to_string(),
                },
                KeybindValue {
                    key: "Ctrl+Delete".to_string(),
                    action: "selecting_unlearn_phrase".to_string(),
                    param: "".to_string(),
                },
            ],
            auto_check_update_channel: version::chewing_dll_channel(),
            modified_timestamp: 0,
        }
    }
}

impl Config {
    const FILENAME: &str = "tsf_config.toml";

    pub fn grant_sandbox_access() {
        if in_msix() {
            error!("skip grant sandbox access because we are in a MSIX container");
            return;
        }
        // AppContainer app, like the SearchHost.exe powering the start menu search bar
        // needs this to access the settings.
        if let Err(error) = grant_app_container_access(
            w!(r"CURRENT_USER\Software\ChewingTextService"),
            SE_REGISTRY_KEY,
            KEY_READ.0,
        ) {
            error!("Failed to grant app container access: {error:#}");
        }
        let sp = SearchPath::from_env();
        if let Some(user_datadir) = sp.user_datadir() {
            if let Err(error) = grant_app_container_access(
                &HSTRING::from(user_datadir.to_string_lossy().to_string()),
                SE_FILE_OBJECT,
                FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0 | DELETE.0,
            ) {
                error!("Failed to grant app container access: {error:#}");
            }
        }
    }
    pub fn reload_if_needed(&mut self) -> Result<bool, ConfigError> {
        expect_error("Failed to read config from file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            let metadata = config_path.metadata()?;
            if metadata.last_write_time() < self.chewing_tsf.modified_timestamp {
                return Ok(false);
            }
            let content = fs::read_to_string(config_path)?;
            self.chewing_tsf = toml::from_str(&content)?;
            self.chewing_tsf.modified_timestamp = metadata.last_write_time();
            Ok(true)
        })
    }
    pub fn from_file() -> Result<Config, ConfigError> {
        expect_error("Failed to read config from file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            let metadata = config_path.metadata()?;
            let content = fs::read_to_string(config_path)?;
            let mut chewing_tsf: ChewingTsfConfig = toml::from_str(&content)?;
            chewing_tsf.modified_timestamp = metadata.last_write_time();
            Ok(Config {
                chewing_tsf,
                ..Default::default()
            })
        })
    }
    pub fn save_file(&self) -> Result<(), ConfigError> {
        expect_error("Failed to save config to file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            let temp = NamedTempFile::new_in(user_datadir)?;
            let content = toml::to_string_pretty(&self.chewing_tsf)?;
            fs::write(&temp, &content)?;
            temp.persist(config_path)?;
            Ok(())
        })
    }
    pub fn has_config_file() -> Result<bool, ConfigError> {
        expect_error("Failed to stat config from file", || {
            let sp = SearchPath::from_env();
            let user_datadir = sp.user_datadir().ok_or("user datadir not found")?;
            let config_path = user_datadir.join(Self::FILENAME);
            Ok(config_path.exists())
        })
    }
    pub fn from_reg() -> Result<Config, ConfigError> {
        expect_error("Failed to load config from registry", || {
            let key = CURRENT_USER
                .options()
                .read()
                .access(KEY_WOW64_64KEY.0)
                .open("Software\\ChewingTextService")?;
            let mut cfg = ChewingTsfConfig::default();

            // if let Ok(path) = user_symbols_dat_path() {
            //     cfg.set_symbols_dat(fs::read_to_string(path)?.into());
            // } else {
            //     if let Ok(path) = system_symbols_dat_path() {
            //         cfg.set_symbols_dat(fs::read_to_string(path)?.into());
            //     }
            // }

            // Load custom value from the registry
            if let Ok(value) = reg_get_i32(&key, "KeyboardLayout") {
                cfg.keyboard_layout = value;
            }
            if let Ok(value) = reg_get_i32(&key, "SimulateEnglishLayout") {
                cfg.simulate_english_layout = value;
            }
            if let Ok(value) = reg_get_bool(&key, "SyncLangModeOpenclose") {
                cfg.sync_lang_mode_openclose = value;
            }
            if let Ok(value) = reg_get_i32(&key, "CandPerRow") {
                cfg.cand_per_row = value;
            }
            if let Ok(value) = reg_get_bool(&key, "DefaultEnglish") {
                cfg.default_english = value;
            }
            if let Ok(value) = reg_get_bool(&key, "DefaultFullSpace") {
                cfg.default_full_space = value;
            }
            if let Ok(value) = reg_get_bool(&key, "ShowCandWithSpaceKey") {
                cfg.show_cand_with_space_key = value;
            }
            if let Ok(value) = reg_get_i32(&key, "CycleFirstNSelects") {
                cfg.cycle_first_n_selects = value;
            }
            if let Ok(value) = reg_get_bool(&key, "SwitchLangWithShift") {
                cfg.switch_lang_with_shift = value;
            }
            if let Ok(value) = reg_get_bool(&key, "SwitchLangWithLShift") {
                cfg.switch_lang_with_lshift = value || cfg.switch_lang_with_shift;
            }
            if let Ok(value) = reg_get_bool(&key, "SwitchLangWithRShift") {
                cfg.switch_lang_with_rshift = value || cfg.switch_lang_with_shift;
            }
            if let Ok(value) = reg_get_i32(&key, "ShiftKeySensitivity") {
                cfg.shift_key_sensitivity = value;
            }
            if let Ok(value) = reg_get_bool(&key, "ShowNotification") {
                cfg.show_notification = value;
            }
            if let Ok(value) = reg_get_bool(&key, "OutputSimpChinese") {
                cfg.output_simp_chinese = value;
            }
            if let Ok(value) = reg_get_bool(&key, "AddPhraseForward") {
                cfg.add_phrase_forward = value;
            }
            if let Ok(value) = reg_get_bool(&key, "PhraseChoiceRearward") {
                cfg.phrase_choice_rearward = value;
            }
            if let Ok(value) = reg_get_bool(&key, "AdvanceAfterSelection") {
                cfg.advance_after_selection = value;
            }
            if let Ok(value) = reg_get_bool(&key, "AutoWrapCursor") {
                cfg.auto_wrap_cursor = value;
            }
            if let Ok(value) = reg_get_bool(&key, "KeepInvalidZhuyin") {
                cfg.keep_invalid_zhuyin = value;
            }
            if let Ok(value) = reg_get_bool(&key, "BeepOnError") {
                cfg.beep_on_error = value;
            }
            if let Ok(value) = reg_get_i32(&key, "DefFontSize") {
                cfg.font_size = value;
            }
            if let Ok(value) = key.get_string("DefFontFamily") {
                cfg.font_family = value;
            }
            if let Ok(value) = key.get_string("DefFontFgColor") {
                cfg.font_fg_color = value;
            }
            if let Ok(value) = key.get_string("DefFontBgColor") {
                cfg.font_bg_color = value;
            }
            if let Ok(value) = key.get_string("DefFontHighlightFgColor") {
                cfg.font_highlight_fg_color = value;
            }
            if let Ok(value) = key.get_string("DefFontHighlightBgColor") {
                cfg.font_highlight_bg_color = value;
            }
            if let Ok(value) = key.get_string("DefFontNumberFgColor") {
                cfg.font_number_fg_color = value;
            }
            if let Ok(value) = key.get_string("DefCandListBorderColor") {
                cfg.cand_list_border_color = value;
            }
            if let Ok(value) = key.get_string("DefNotifyFgColor") {
                cfg.notify_fg_color = value;
            }
            if let Ok(value) = key.get_string("DefNotifyBgColor") {
                cfg.notify_bg_color = value;
            }
            if let Ok(value) = key.get_string("DefNotifyBorderColor") {
                cfg.notify_border_color = value;
            }
            if let Ok(value) = reg_get_i32(&key, "SelKeyType") {
                cfg.sel_key_type = value;
            }
            if let Ok(value) = reg_get_i32(&key, "ConvEngine") {
                cfg.conv_engine = value;
            }
            if let Ok(value) = reg_get_i32(&key, "SelAreaLen") {
                cfg.cand_per_page = value;
            }
            if let Ok(value) = reg_get_bool(&key, "CursorCandList") {
                cfg.cursor_cand_list = value;
            }
            if let Ok(value) = reg_get_bool(&key, "SortCandidatesByFrequency") {
                cfg.sort_candidates_by_frequency = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EnableCapsLock") {
                cfg.enable_caps_lock = value;
            }
            if let Ok(value) = reg_get_bool(&key, "LockChineseOnCapsLock") {
                cfg.lock_chinese_on_caps_lock = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EnableAutoLearn") {
                cfg.enable_auto_learn = value;
            }
            if let Ok(value) = reg_get_bool(&key, "AutoLearnUserHistory") {
                cfg.auto_learn_user_history = value;
            }
            if let Ok(value) = reg_get_bool(&key, "AutoLearnNewWords") {
                cfg.auto_learn_new_words = value;
            }
            if let Ok(value) = reg_get_i32(&key, "AutoCommitThreshold") {
                cfg.auto_commit_threshold = value.max(0) as usize;
            }
            if let Ok(value) = reg_get_bool(&key, "AutoCommitSymbols") {
                cfg.auto_commit_symbols = value;
            }
            if let Ok(value) = reg_get_bool(&key, "FullShapeSymbols") {
                cfg.full_shape_symbols = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EscCleanAllBuf") {
                cfg.esc_clean_all_buf = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EasySymbolsWithShift") {
                cfg.easy_symbols_with_shift = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EasySymbolsWithShiftCtrl") {
                cfg.easy_symbols_with_shift_ctrl = value;
            }
            if let Ok(value) = reg_get_bool(&key, "UpperCaseWithShift") {
                cfg.upper_case_with_shift = value;
            }
            if let Ok(value) = reg_get_bool(&key, "EnableFullwidthToggleKey") {
                cfg.enable_fullwidth_toggle_key = value;
            }
            if let Ok(value) = key.get_string("AutoCheckUpdateChannel") {
                cfg.auto_check_update_channel = value;
            }
            if let Ok(value) = key.get_u64("ModifiedTimestamp") {
                cfg.modified_timestamp = value;
            }
            if let Ok(values) = key.get_multi_string("Keybind") {
                cfg.keybind = values
                    .into_iter()
                    .flat_map(|value| KeybindValue::from_str(&value))
                    .collect();
            }

            Ok(Config {
                chewing_tsf: cfg,
                update_config: CheckUpdateConfig::default(),
                symbols_dat: String::new(),
                swkb_dat: String::new(),
            })
        })
    }
    pub fn save_reg(&self) {
        if in_msix() {
            error!("skip save_reg because we are in a MSIX container");
            return;
        }

        let chewing_tsf = &self.chewing_tsf;

        let Ok(key) = CURRENT_USER
            .options()
            .create()
            .access(KEY_WOW64_64KEY.0)
            .write()
            .open("Software\\ChewingTextService")
        else {
            error!("Unable to open registry for write");
            return;
        };

        let _ = reg_set_i32(&key, "KeyboardLayout", chewing_tsf.keyboard_layout);
        let _ = reg_set_i32(
            &key,
            "SimulateEnglishLayout",
            chewing_tsf.simulate_english_layout,
        );
        let _ = reg_set_bool(
            &key,
            "SyncLangModeOpenclose",
            chewing_tsf.sync_lang_mode_openclose,
        );
        let _ = reg_set_i32(&key, "CandPerRow", chewing_tsf.cand_per_row);
        let _ = reg_set_bool(&key, "DefaultEnglish", chewing_tsf.default_english);
        let _ = reg_set_bool(&key, "DefaultFullSpace", chewing_tsf.default_full_space);
        let _ = reg_set_bool(
            &key,
            "ShowCandWithSpaceKey",
            chewing_tsf.show_cand_with_space_key,
        );
        let _ = reg_set_i32(
            &key,
            "CycleFirstNSelects",
            chewing_tsf.cycle_first_n_selects,
        );
        let _ = reg_set_bool(
            &key,
            "SwitchLangWithShift",
            chewing_tsf.switch_lang_with_shift,
        );
        let _ = reg_set_bool(
            &key,
            "SwitchLangWithLShift",
            chewing_tsf.switch_lang_with_lshift,
        );
        let _ = reg_set_bool(
            &key,
            "SwitchLangWithRShift",
            chewing_tsf.switch_lang_with_rshift,
        );
        let _ = reg_set_i32(
            &key,
            "ShiftKeySensitivity",
            chewing_tsf.shift_key_sensitivity,
        );
        let _ = reg_set_bool(
            &key,
            "EnableFullwidthToggleKey",
            chewing_tsf.enable_fullwidth_toggle_key,
        );
        let _ = reg_set_bool(&key, "ShowNotification", chewing_tsf.show_notification);
        let _ = reg_set_bool(&key, "OutputSimpChinese", chewing_tsf.output_simp_chinese);
        let _ = reg_set_bool(&key, "AddPhraseForward", chewing_tsf.add_phrase_forward);
        let _ = reg_set_bool(
            &key,
            "PhraseChoiceRearward",
            chewing_tsf.phrase_choice_rearward,
        );
        let _ = reg_set_bool(
            &key,
            "AdvanceAfterSelection",
            chewing_tsf.advance_after_selection,
        );
        let _ = reg_set_bool(&key, "AutoWrapCursor", chewing_tsf.auto_wrap_cursor);
        let _ = reg_set_bool(&key, "KeepInvalidZhuyin", chewing_tsf.keep_invalid_zhuyin);
        let _ = reg_set_bool(&key, "BeepOnError", chewing_tsf.beep_on_error);
        let _ = reg_set_i32(&key, "DefFontSize", chewing_tsf.font_size);
        let _ = key.set_string("DefFontFamily", &chewing_tsf.font_family);
        let _ = key.set_string("DefFontFgColor", &chewing_tsf.font_fg_color);
        let _ = key.set_string("DefFontBgColor", &chewing_tsf.font_bg_color);
        let _ = key.set_string(
            "DefFontHighlightFgColor",
            &chewing_tsf.font_highlight_fg_color,
        );
        let _ = key.set_string(
            "DefFontHighlightBgColor",
            &chewing_tsf.font_highlight_bg_color,
        );
        let _ = key.set_string("DefFontNumberFgColor", &chewing_tsf.font_number_fg_color);
        let _ = key.set_string(
            "DefCandListBorderColor",
            &chewing_tsf.cand_list_border_color,
        );
        let _ = key.set_string("DefNotifyFgColor", &chewing_tsf.notify_fg_color);
        let _ = key.set_string("DefNotifyBgColor", &chewing_tsf.notify_bg_color);
        let _ = key.set_string("DefNotifyBorderColor", &chewing_tsf.notify_border_color);
        let _ = reg_set_i32(&key, "SelKeyType", chewing_tsf.sel_key_type);
        let _ = reg_set_i32(&key, "ConvEngine", chewing_tsf.conv_engine);
        let _ = reg_set_i32(&key, "SelAreaLen", chewing_tsf.cand_per_page);
        let _ = reg_set_bool(&key, "CursorCandList", chewing_tsf.cursor_cand_list);
        let _ = reg_set_bool(
            &key,
            "SortCandidatesByFrequency",
            chewing_tsf.sort_candidates_by_frequency,
        );
        let _ = reg_set_bool(&key, "EnableCapsLock", chewing_tsf.enable_caps_lock);
        let _ = reg_set_bool(
            &key,
            "LockChineseOnCapsLock",
            chewing_tsf.lock_chinese_on_caps_lock,
        );
        let _ = reg_set_bool(&key, "FullShapeSymbols", chewing_tsf.full_shape_symbols);
        let _ = reg_set_bool(&key, "EscCleanAllBuf", chewing_tsf.esc_clean_all_buf);
        let _ = reg_set_bool(
            &key,
            "EasySymbolsWithShift",
            chewing_tsf.easy_symbols_with_shift,
        );
        let _ = reg_set_bool(
            &key,
            "EasySymbolsWithShiftCtrl",
            chewing_tsf.easy_symbols_with_shift_ctrl,
        );
        let _ = reg_set_bool(
            &key,
            "UpperCaseWithShift",
            chewing_tsf.upper_case_with_shift,
        );
        let _ = reg_set_bool(&key, "EnableAutoLearn", chewing_tsf.enable_auto_learn);
        let _ = reg_set_bool(
            &key,
            "AutoLearnUserHistory",
            chewing_tsf.auto_learn_user_history,
        );
        let _ = reg_set_bool(&key, "AutoLearnNewWords", chewing_tsf.auto_learn_new_words);
        let _ = reg_set_i32(
            &key,
            "AutoCommitThreshold",
            chewing_tsf.auto_commit_threshold as i32,
        );
        let _ = reg_set_bool(&key, "AutoCommitSymbols", chewing_tsf.auto_commit_symbols);
        let _ = key.set_string(
            "AutoCheckUpdateChannel",
            &chewing_tsf.auto_check_update_channel,
        );
        let _ = key.set_multi_string(
            "Keybind".to_string(),
            chewing_tsf
                .keybind
                .iter()
                .map(|kb| kb.to_string())
                .collect::<Vec<String>>()
                .as_slice(),
        );
        let _ = key.set_u64(
            "ModifiedTimestamp",
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        );
    }
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct KeybindValue {
    pub key: String,
    pub action: String,
    pub param: String,
}

impl FromStr for KeybindValue {
    type Err = ConfigError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        expect_error("Failed to parse keybinding", || {
            let (key, action) = s.rsplit_once('=').ok_or("missing seperator =")?;
            let (action, param) = if action.contains(':') {
                action.rsplit_once(':').ok_or("missing seperator :")?
            } else {
                (action, "")
            };
            Ok(KeybindValue {
                key: key.to_string(),
                action: action.to_string(),
                param: param.to_string(),
            })
        })
    }
}

impl Display for KeybindValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}={}", self.key.trim(), self.action.trim())?;
        if !self.param.is_empty() {
            write!(f, ":{}", self.param)?;
        }
        Ok(())
    }
}

pub fn grant_app_container_access(
    object: impl Param<PCWSTR> + Copy,
    typ: SE_OBJECT_TYPE,
    access: u32,
) -> Result<(), ConfigError> {
    #[derive(Default)]
    struct AclSdGuard {
        new_acl_mut_ptr: *mut ACL,
        sd: PSECURITY_DESCRIPTOR,
        sid: PSID,
    }
    impl Drop for AclSdGuard {
        fn drop(&mut self) {
            unsafe {
                if !self.sid.is_invalid() {
                    FreeSid(self.sid);
                }
                if !self.sd.is_invalid() {
                    LocalFree(Some(HLOCAL(self.sd.0)));
                }
                if !self.new_acl_mut_ptr.is_null() {
                    LocalFree(Some(HLOCAL(self.new_acl_mut_ptr.cast())));
                }
            }
        }
    }
    expect_error::<(), ConfigError>("Failed to grant AppContainer access to object", || {
        let mut old_acl_mut_ptr = null_mut();
        let mut result = AclSdGuard::default();
        // Get old security descriptor
        unsafe {
            GetNamedSecurityInfoW(
                object,
                typ,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(&mut old_acl_mut_ptr),
                None,
                &mut result.sd,
            )
            .ok()?;

            // Create a well-known SID for the all appcontainers group.
            AllocateAndInitializeSid(
                &SECURITY_APP_PACKAGE_AUTHORITY,
                SECURITY_BUILTIN_APP_PACKAGE_RID_COUNT as u8,
                SECURITY_APP_PACKAGE_BASE_RID as u32,
                SECURITY_BUILTIN_PACKAGE_ANY_PACKAGE as u32,
                0,
                0,
                0,
                0,
                0,
                0,
                &mut result.sid,
            )?;

            let ea = EXPLICIT_ACCESS_W {
                grfAccessPermissions: access,
                grfAccessMode: GRANT_ACCESS,
                grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
                Trustee: TRUSTEE_W {
                    TrusteeForm: TRUSTEE_IS_SID,
                    TrusteeType: TRUSTEE_IS_GROUP,
                    ptstrName: PWSTR::from_raw(result.sid.0.cast()),
                    ..Default::default()
                },
            };
            // Add the new entry to the existing DACL
            SetEntriesInAclW(
                Some(&[ea]),
                Some(old_acl_mut_ptr),
                &mut result.new_acl_mut_ptr,
            )
            .ok()?;
            // Set the new DACL back to the object
            SetNamedSecurityInfoW(
                object,
                typ,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(result.new_acl_mut_ptr),
                None,
            )
            .ok()?;
        }
        Ok(())
    })?;

    expect_error("Failed to grant low integrity to object", || {
        let mut result = AclSdGuard::default();
        let mut acl_buf = [0u8; 64];
        let acl = acl_buf.as_mut_ptr().cast::<ACL>();

        unsafe {
            AllocateAndInitializeSid(
                &SECURITY_MANDATORY_LABEL_AUTHORITY,
                1,
                SECURITY_MANDATORY_LOW_RID as u32,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                &mut result.sid,
            )?;

            InitializeAcl(acl, acl_buf.len() as u32, ACL_REVISION)?;
            AddMandatoryAce(
                acl,
                ACL_REVISION,
                SUB_CONTAINERS_AND_OBJECTS_INHERIT,
                SYSTEM_MANDATORY_LABEL_NO_WRITE_UP,
                result.sid,
            )?;

            SetNamedSecurityInfoW(
                object,
                typ,
                LABEL_SECURITY_INFORMATION,
                None,
                None,
                None,
                Some(acl),
            )
            .ok()?;
        }
        Ok(())
    })
}

fn reg_get_i32(hk: &Key, value_name: &str) -> Result<i32, ConfigError> {
    let err = || ConfigError {
        message: format!("Failed to read config {value_name} as i32").into(),
        source: None,
        location: None,
    };
    expect_error_fn(err, || Ok(hk.get_u32(value_name).map(|v| v as i32)?))
}

fn reg_get_bool(hk: &Key, value_name: &str) -> Result<bool, ConfigError> {
    let err = || ConfigError {
        message: format!("Failed to read config {value_name} as bool").into(),
        source: None,
        location: None,
    };
    expect_error_fn(err, || Ok(hk.get_u32(value_name).map(|v| v > 0)?))
}

fn reg_set_i32(hk: &Key, value_name: &str, value: i32) -> Result<(), ConfigError> {
    let err = || ConfigError {
        message: format!("Failed to set config {value_name} to {value}").into(),
        source: None,
        location: None,
    };
    expect_error_fn(err, || Ok(hk.set_u32(value_name, value as u32)?))
}

fn reg_set_bool(hk: &Key, value_name: &str, value: bool) -> Result<(), ConfigError> {
    let err = || ConfigError {
        message: format!("Failed to set config {value_name} to {value}").into(),
        source: None,
        location: None,
    };
    expect_error_fn(err, || Ok(hk.set_u32(value_name, value as u32)?))
}

impl_context_error!(pub ConfigError);

#[cfg(test)]
mod test {
    use crate::config::KeybindValue;

    #[test]
    fn parse_keybind_action() {
        let keybind = "ctrl+c=text";
        let value: KeybindValue = keybind.parse().unwrap();
        assert_eq!(value.key, "ctrl+c");
        assert_eq!(value.action, "text");
        assert_eq!(value.param, "");
    }
    #[test]
    fn parse_keybind_param() {
        let keybind = "ctrl+c=text:酷";
        let value: KeybindValue = keybind.parse().unwrap();
        assert_eq!(value.key, "ctrl+c");
        assert_eq!(value.action, "text");
        assert_eq!(value.param, "酷");
    }
    #[test]
    fn serialize_keybind() {
        let keybind = "ctrl+c=text:酷";
        let value: KeybindValue = keybind.parse().unwrap();
        assert_eq!(keybind, value.to_string());
    }
}
