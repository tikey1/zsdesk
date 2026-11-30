use std::{ffi::OsStr, path::Path};

use anyhow::{bail, ensure, Context, Result};

use crate::{quick_search::control::main_window_startup, storage};

// Setup reads these bits from the exit code. Errors must never look like "off".
const STATUS_OK: i32 = 16;

fn choice(value: &OsStr) -> Result<Option<bool>> {
    match value.to_str() {
        Some("keep") => Ok(None),
        Some("on") => Ok(Some(true)),
        Some("off") => Ok(Some(false)),
        _ => bail!("Invalid sign-in option"),
    }
}

fn status(directory: &Path) -> Result<i32> {
    ensure!(directory.is_absolute(), "Expected an absolute install directory");
    let executable = directory.join("ZSDesk.exe");
    let profile = storage::profile_for_install_dir(directory);
    let main = main_window_startup::enabled_for(&profile, &executable)?;
    Ok(STATUS_OK + i32::from(main))
}

fn apply(main: Option<bool>) -> Result<i32> {
    let profile = storage::config_path();
    if let Some(enabled) = main {
        let previous = main_window_startup::enabled(&profile)?;
        if previous != enabled {
            main_window_startup::set_enabled(&profile, enabled)?;
        }
    }
    Ok(0)
}

pub(crate) fn run() -> Option<Result<i32>> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next()?;
    match command.to_str()? {
        "--installer-startup-status" => Some((|| {
            let dir = args.next().context("Missing install directory")?;
            ensure!(args.next().is_none(), "Unexpected sign-in arguments");
            status(Path::new(&dir))
        })()),
        "--installer-startup-apply" => Some((|| {
            let main = args.next().context("Missing window sign-in option")?;
            ensure!(args.next().is_none(), "Unexpected sign-in arguments");
            apply(choice(&main)?)
        })()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::{PCWSTR, HSTRING};
    use windows::Win32::System::Registry::*;

    // This fixture replaces HKCU only in its dedicated test process. A portable
    // copy of the test executable also isolates the application's profile.
    #[test]
    #[ignore = "Run a dedicated test process named ZSDesk.exe beside a portable.flag"]
    fn sign_in_choices_round_trip() -> Result<()> {
        let exe = std::env::current_exe()?;
        let dir = exe.parent().context("No fixture directory")?;
        ensure!(exe.file_name() == Some(OsStr::new("ZSDesk.exe")) && dir.join("portable.flag").is_file());
        let key_name = HSTRING::from(format!("Software\\ZSDesk-SetupTest-{}", std::process::id()));
        let mut key = HKEY::default();
        let mut disposition = REG_CREATE_KEY_DISPOSITION::default();
        unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, &key_name, None, PCWSTR::null(),
                REG_OPTION_NON_VOLATILE, KEY_ALL_ACCESS, None, &mut key, Some(&mut disposition)).ok()?;
        }
        if disposition != REG_CREATED_NEW_KEY {
            unsafe { RegCloseKey(key).ok()?; }
            bail!("Fixture key already exists");
        }
        struct RegistryFixture(HKEY, HSTRING);
        impl Drop for RegistryFixture {
            fn drop(&mut self) {
                unsafe {
                    RegOverridePredefKey(HKEY_CURRENT_USER, None).ok().unwrap();
                    RegCloseKey(self.0).ok().unwrap();
                    RegDeleteTreeW(HKEY_CURRENT_USER, &self.1).ok().unwrap();
                }
            }
        }
        let _fixture = RegistryFixture(key, key_name);
        unsafe { RegOverridePredefKey(HKEY_CURRENT_USER, Some(key)).ok()?; }
        assert_eq!(status(dir)?, STATUS_OK);
        apply(Some(true))?;
        assert_eq!(status(dir)?, STATUS_OK + 1);
        apply(None)?;
        assert_eq!(status(dir)?, STATUS_OK + 1);
        apply(Some(false))?;
        assert_eq!(status(dir)?, STATUS_OK);
        Ok(())
    }
}
