use std::io::ErrorKind;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use chewing::SearchPath;
use windows::Foundation::Uri;
use windows::System::Launcher;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_FLAGS_AND_ATTRIBUTES, SetFileAttributesW,
};
use windows::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CREATE_DEFAULT_ERROR_MODE, CREATE_NEW_PROCESS_GROUP,
};
use windows::core::BSTR;

use scoped_error::{ErrorExt, impl_context_error};
use scoped_error::{bail, expect_error};

// On Windows if a low integrity process tries to write to a higher integrity
// process, it fails with PermissionDenied error. Current `fs::exists()` in Rust
// happens to use CreateFile to check if a file exists that triggers this error.
pub fn file_exists(path: &Path) -> bool {
    match fs::exists(path) {
        Ok(true) => true,
        Ok(false) => false,
        Err(error) => matches!(error.kind(), ErrorKind::PermissionDenied),
    }
}

pub fn should_migrate_user_dir() -> bool {
    let default_data_dir = env::home_dir().map(|path| path.join("Chewing"));
    if let Some(path) = default_data_dir
        && file_exists(&path)
        && path.is_dir()
    {
        return false;
    }
    if let Ok(path) = env::var("APPDATA") {
        let path = PathBuf::from(path).join("Chewing");
        if file_exists(&path) && path.is_dir() {
            return true;
        }
    }
    false
}

pub fn migrate_user_dir() -> Result<(), ShellError> {
    expect_error("Failed to migrate Windows data dir", || {
        let Some(home_dir) = env::home_dir() else {
            bail!("Failed to get USERPROFILE dir");
        };

        let Ok(path) = env::var("APPDATA") else {
            bail!("Failed to get APPDATA dir");
        };
        let path = PathBuf::from(path).join("Chewing");
        if !file_exists(&path) || !path.is_dir() {
            bail!("%APPDATA%/Chewing is not a valid directory");
        }

        let options = uu_cp::Options {
            recursive: true,
            ..Default::default()
        };
        if let Err(error) = uu_cp::copy(&[path.clone()], &home_dir, &options) {
            log::error!(
                "Failed to copy files from {} to {}: {}",
                home_dir.display(),
                path.display(),
                error.report()
            );
        }

        // hide the data dir by default
        if let Ok(metadata) = path.metadata() {
            let attributes = metadata.file_attributes();
            let user_dir_w: Vec<u16> = path.as_os_str().encode_wide().collect();
            unsafe {
                if let Err(error) = SetFileAttributesW(
                    &BSTR::from_wide(&user_dir_w),
                    FILE_FLAGS_AND_ATTRIBUTES(attributes | FILE_ATTRIBUTE_HIDDEN.0),
                ) {
                    log::error!("Failed to set file attributes: {}", error.report());
                }
            };
        } else {
            log::error!("Failed to get file metadata");
        }

        Ok(())
    })
}

pub fn user_dir() -> Result<PathBuf, ShellError> {
    expect_error("Unable to determine user dir", || {
        let sp = SearchPath::from_env();
        let user_dir = sp.user_datadir().ok_or("Unsupported operating system")?;

        if !file_exists(&user_dir) {
            std::fs::create_dir(&user_dir)?;
            let metadata = user_dir.metadata()?;
            let attributes = metadata.file_attributes();
            let user_dir_w: Vec<u16> = user_dir.as_os_str().encode_wide().collect();
            unsafe {
                SetFileAttributesW(
                    &BSTR::from_wide(&user_dir_w),
                    FILE_FLAGS_AND_ATTRIBUTES(attributes | FILE_ATTRIBUTE_HIDDEN.0),
                )?;
            };
        }

        Ok(user_dir.to_path_buf())
    })
}

pub fn program_dir() -> Result<PathBuf, ShellError> {
    expect_error("Failed to determine Program Files path", || {
        Ok(PathBuf::from(
            std::env::var("ProgramW6432")
                .or_else(|_| std::env::var("ProgramFiles"))
                .or_else(|_| std::env::var("ProgramFiles(x86)"))?,
        )
        .join("ChewingTextService"))
    })
}

pub fn open_url(url: &str) {
    if let Ok(uri) = Uri::CreateUri(&url.into()) {
        let _ = Launcher::LaunchUriAsync(&uri);
    }
}

pub fn launch_tip_host() -> Result<(), ShellError> {
    expect_error("Unable to launch chewing_tip_host.exe", || {
        let path = program_dir()?.join("chewing_tip_host.exe");
        let mut child = Command::new(path)
            .env_clear()
            .creation_flags(
                CREATE_BREAKAWAY_FROM_JOB.0
                    | CREATE_DEFAULT_ERROR_MODE.0
                    | CREATE_NEW_PROCESS_GROUP.0,
            )
            .arg("-d")
            .spawn()?;
        child.wait()?;
        Ok(())
    })
}

impl_context_error!(pub ShellError);
