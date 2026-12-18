//! What the installer does, without any UI: install, update in place and
//! uninstall Riffle for the current user.
//!
//! Riffle installs per user (no administrator prompt) into
//! `%LOCALAPPDATA%\Programs\Riffle`, next to a copy of this program named
//! `uninstall.exe`. It adds a Start menu shortcut, optionally a desktop
//! shortcut, and an entry in Settings › Apps so it can be removed like any
//! other app. Shortcuts are made by Windows' own PowerShell (no COM code
//! here) and the registry is written through `windows-registry`, so the
//! installer contains no `unsafe` code.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use thiserror::Error;

/// The app's file name inside the install folder.
pub(crate) const APP_EXE: &str = "riffle.exe";
/// This program's copy inside the install folder.
pub(crate) const UNINSTALL_EXE: &str = "uninstall.exe";
/// Shown in Settings › Apps and on shortcuts.
pub(crate) const DISPLAY_NAME: &str = "Riffle";
/// The version being installed.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where Windows lists per-user apps for removal.
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Riffle";
/// The project page, linked from Settings › Apps.
const HOME_PAGE: &str = "https://github.com/theclocker/riffle";

/// Why installing or removing failed.
#[derive(Debug, Error)]
pub(crate) enum SetupError {
    /// This build carries no copy of Riffle (a development build).
    #[error("this installer was built without Riffle inside it")]
    NoPayload,
    /// The embedded copy of Riffle could not be unpacked.
    #[error("the installer is damaged; please download it again")]
    Corrupt,
    /// Riffle kept running, so its file could not be replaced.
    #[error("Riffle is still open. Close it and try again.")]
    InUse,
    /// A file or folder operation failed.
    #[error("{action}: {source}")]
    Io {
        action: String,
        #[source]
        source: std::io::Error,
    },
    /// A shortcut or registry step failed.
    #[error("{0}")]
    System(String),
}

impl SetupError {
    fn io(action: impl Into<String>) -> impl FnOnce(std::io::Error) -> Self {
        let action = action.into();
        move |source| Self::Io { action, source }
    }
}

/// How far an install or removal has got, for the progress bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Stage {
    Waiting = 0,
    Copying = 1,
    Shortcuts = 2,
    Registering = 3,
    Done = 4,
}

impl Stage {
    /// What the progress screen says during this stage.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Waiting => "Waiting for Riffle to close…",
            Self::Copying => "Copying Riffle…",
            Self::Shortcuts => "Adding shortcuts…",
            Self::Registering => "Finishing up…",
            Self::Done => "Done",
        }
    }

    /// Progress from 0 to 100.
    pub(crate) fn percent(self) -> f32 {
        f32::from(self as u8) * 25.0
    }

    /// The stage stored in `cell`.
    pub(crate) fn load(cell: &AtomicU8) -> Self {
        match cell.load(Ordering::Relaxed) {
            0 => Self::Waiting,
            1 => Self::Copying,
            2 => Self::Shortcuts,
            3 => Self::Registering,
            _ => Self::Done,
        }
    }

    fn store(self, cell: &AtomicU8) {
        cell.store(self as u8, Ordering::Relaxed);
    }
}

/// What to install and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstallOptions {
    /// The install folder.
    pub(crate) dir: PathBuf,
    /// Add a desktop shortcut (fresh installs only).
    pub(crate) desktop_shortcut: bool,
    /// Wait up to this long for a running Riffle to let go of its file.
    pub(crate) wait: Duration,
}

/// `%LOCALAPPDATA%\Programs\Riffle`, or the folder recorded by an earlier
/// install so updates land in the same place.
#[must_use]
pub(crate) fn default_dir() -> PathBuf {
    installed_dir().unwrap_or_else(|| {
        std::env::var_os("LOCALAPPDATA")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join("Programs")
            .join(DISPLAY_NAME)
    })
}

/// Installs (or updates) Riffle from the deflate-compressed `payload`.
///
/// # Errors
///
/// [`SetupError`] if any step fails; earlier steps are left in place, and
/// running the installer again repairs them.
pub(crate) fn install(
    options: &InstallOptions,
    payload: &[u8],
    stage: &AtomicU8,
) -> Result<(), SetupError> {
    if payload.is_empty() {
        return Err(SetupError::NoPayload);
    }
    Stage::Waiting.store(stage);
    let app = options.dir.join(APP_EXE);
    wait_until_replaceable(&app, options.wait)?;

    Stage::Copying.store(stage);
    std::fs::create_dir_all(&options.dir).map_err(SetupError::io(format!(
        "Could not create {}",
        options.dir.display()
    )))?;
    let bytes =
        miniz_oxide::inflate::decompress_to_vec(payload).map_err(|_corrupt| SetupError::Corrupt)?;
    let staged = options.dir.join("riffle.exe.new");
    std::fs::write(&staged, &bytes).map_err(SetupError::io("Could not write Riffle"))?;
    std::fs::rename(&staged, &app).map_err(SetupError::io("Could not replace Riffle"))?;
    copy_self(&options.dir.join(UNINSTALL_EXE))?;

    Stage::Shortcuts.store(stage);
    system::create_shortcuts(&app, options.desktop_shortcut)?;

    Stage::Registering.store(stage);
    let size_kb = u32::try_from(bytes.len() / 1024).unwrap_or(u32::MAX);
    system::register(&options.dir, size_kb)?;

    Stage::Done.store(stage);
    Ok(())
}

/// Removes Riffle: shortcuts, the Apps entry and its files, and with
/// `remove_data` also its settings and thumbnail cache. The install folder
/// itself is deleted a moment after this program exits, and only if nothing
/// but Riffle's own files were in it.
///
/// # Errors
///
/// [`SetupError`] if Riffle is running or a file cannot be removed.
pub(crate) fn uninstall(dir: &Path, remove_data: bool) -> Result<(), SetupError> {
    let app = dir.join(APP_EXE);
    wait_until_replaceable(&app, Duration::from_secs(3))?;
    system::remove_shortcuts()?;
    system::unregister()?;
    match std::fs::remove_file(&app) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(SetupError::io("Could not remove Riffle")(error));
        }
        _ => {}
    }
    if remove_data {
        for folder in data_dirs() {
            match std::fs::remove_dir_all(&folder) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(SetupError::io(format!(
                        "Could not remove {}",
                        folder.display()
                    ))(error));
                }
                _ => {}
            }
        }
    }
    system::remove_after_exit(dir, only_our_files(dir));
    Ok(())
}

/// Starts the installed Riffle.
///
/// # Errors
///
/// [`SetupError::Io`] if it cannot be started.
pub(crate) fn launch(dir: &Path) -> Result<(), SetupError> {
    std::process::Command::new(dir.join(APP_EXE))
        .current_dir(dir)
        .spawn()
        .map(drop)
        .map_err(SetupError::io("Could not start Riffle"))
}

/// Riffle's settings and cache folders (as the app computes them).
fn data_dirs() -> Vec<PathBuf> {
    let Some(project) = directories::ProjectDirs::from("app", "Riffle", "Riffle") else {
        return Vec::new();
    };
    // `config_dir`/`cache_dir` are `…\Riffle\Riffle\config` and `…\cache`;
    // their parent `…\Riffle\Riffle` holds nothing else.
    [project.config_dir(), project.cache_dir()]
        .into_iter()
        .filter_map(Path::parent)
        .map(Path::to_path_buf)
        .collect()
}

/// Whether `dir` holds only files this installer put there.
fn only_our_files(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().all(|entry| {
            let name = entry.file_name();
            name.eq_ignore_ascii_case(UNINSTALL_EXE)
                || name.eq_ignore_ascii_case(APP_EXE)
                || name.eq_ignore_ascii_case("riffle.exe.new")
        })
    })
}

/// Waits until `path` can be opened for writing (or does not exist yet).
#[expect(
    clippy::disallowed_methods,
    reason = "runs on the installer's worker thread, never the UI thread"
)]
fn wait_until_replaceable(path: &Path, patience: Duration) -> Result<(), SetupError> {
    let start = Instant::now();
    loop {
        match std::fs::OpenOptions::new().write(true).open(path) {
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) if start.elapsed() < patience => {
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(_) => return Err(SetupError::InUse),
        }
    }
}

/// Copies this program to `target` (it becomes the uninstaller), unless it
/// is already running from there.
fn copy_self(target: &Path) -> Result<(), SetupError> {
    let current =
        std::env::current_exe().map_err(SetupError::io("Could not find the installer"))?;
    let same = std::fs::canonicalize(&current).ok() == std::fs::canonicalize(target).ok();
    if !same {
        std::fs::copy(&current, target).map_err(SetupError::io("Could not add the uninstaller"))?;
    }
    Ok(())
}

/// The folder recorded by a previous install, if any.
fn installed_dir() -> Option<PathBuf> {
    system::recorded_dir()
}

/// The registry values for Settings › Apps.
pub(crate) fn uninstall_entry(dir: &Path, size_kb: u32) -> Vec<(&'static str, EntryValue)> {
    let uninstaller = dir.join(UNINSTALL_EXE);
    vec![
        ("DisplayName", EntryValue::Text(DISPLAY_NAME.to_owned())),
        ("DisplayVersion", EntryValue::Text(VERSION.to_owned())),
        ("Publisher", EntryValue::Text(DISPLAY_NAME.to_owned())),
        (
            "DisplayIcon",
            EntryValue::Text(dir.join(APP_EXE).display().to_string()),
        ),
        (
            "InstallLocation",
            EntryValue::Text(dir.display().to_string()),
        ),
        (
            "UninstallString",
            EntryValue::Text(format!("\"{}\" --uninstall", uninstaller.display())),
        ),
        (
            "QuietUninstallString",
            EntryValue::Text(format!(
                "\"{}\" --uninstall --silent",
                uninstaller.display()
            )),
        ),
        ("URLInfoAbout", EntryValue::Text(HOME_PAGE.to_owned())),
        ("EstimatedSize", EntryValue::Number(size_kb)),
        ("NoModify", EntryValue::Number(1)),
        ("NoRepair", EntryValue::Number(1)),
    ]
}

/// A registry value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryValue {
    Text(String),
    Number(u32),
}

/// Platform plumbing. Only Windows is supported; elsewhere every step fails
/// politely so the crate still builds and tests run.
#[cfg(windows)]
mod system {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::{
        DISPLAY_NAME, EntryValue, SetupError, UNINSTALL_EXE, UNINSTALL_KEY, uninstall_entry,
    };

    /// `CREATE_NO_WINDOW`: helper processes never flash a console.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub(super) fn recorded_dir() -> Option<PathBuf> {
        windows_registry::CURRENT_USER
            .open(UNINSTALL_KEY)
            .and_then(|key| key.get_string("InstallLocation"))
            .ok()
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
    }

    pub(super) fn register(dir: &Path, size_kb: u32) -> Result<(), SetupError> {
        let fail = |error: windows_registry::Result<()>| {
            error.map_err(|error| SetupError::System(format!("Could not register Riffle: {error}")))
        };
        let key = windows_registry::CURRENT_USER
            .create(UNINSTALL_KEY)
            .map_err(|error| SetupError::System(format!("Could not register Riffle: {error}")))?;
        for (name, value) in uninstall_entry(dir, size_kb) {
            fail(match value {
                EntryValue::Text(text) => key.set_string(name, text),
                EntryValue::Number(number) => key.set_u32(name, number),
            })?;
        }
        Ok(())
    }

    pub(super) fn unregister() -> Result<(), SetupError> {
        match windows_registry::CURRENT_USER.remove_tree(UNINSTALL_KEY) {
            Ok(()) => Ok(()),
            // Already gone (a second uninstall) is fine.
            Err(error) if error.code().0 == windows_not_found() => Ok(()),
            Err(error) => Err(SetupError::System(format!(
                "Could not remove Riffle from Settings: {error}"
            ))),
        }
    }

    /// `HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)`.
    const fn windows_not_found() -> i32 {
        0x8007_0002_u32.cast_signed()
    }

    pub(super) fn create_shortcuts(app: &Path, desktop: bool) -> Result<(), SetupError> {
        // Paths travel as environment variables, never spliced into the
        // script, so no quoting can break it.
        let script = r"
            $ErrorActionPreference = 'Stop'
            $shell = New-Object -ComObject WScript.Shell
            $targets = @([Environment]::GetFolderPath('Programs'))
            if ($env:RIFFLE_DESKTOP -eq '1') { $targets += [Environment]::GetFolderPath('Desktop') }
            foreach ($folder in $targets) {
                $link = $shell.CreateShortcut((Join-Path $folder ($env:RIFFLE_NAME + '.lnk')))
                $link.TargetPath = $env:RIFFLE_APP
                $link.WorkingDirectory = Split-Path $env:RIFFLE_APP
                $link.IconLocation = $env:RIFFLE_APP + ',0'
                $link.Description = 'Your guitar tab library and reader'
                $link.Save()
            }
        ";
        powershell(script)
            .env("RIFFLE_APP", app)
            .env("RIFFLE_NAME", DISPLAY_NAME)
            .env("RIFFLE_DESKTOP", if desktop { "1" } else { "0" })
            .status()
            .ok()
            .filter(std::process::ExitStatus::success)
            .map(drop)
            .ok_or_else(|| SetupError::System("Could not add the Start menu shortcut".to_owned()))
    }

    pub(super) fn remove_shortcuts() -> Result<(), SetupError> {
        let script = r"
            foreach ($folder in @([Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop'))) {
                $link = Join-Path $folder ($env:RIFFLE_NAME + '.lnk')
                if (Test-Path -LiteralPath $link) { Remove-Item -LiteralPath $link -Force }
            }
        ";
        powershell(script)
            .env("RIFFLE_NAME", DISPLAY_NAME)
            .status()
            .ok()
            .filter(std::process::ExitStatus::success)
            .map(drop)
            .ok_or_else(|| SetupError::System("Could not remove the shortcuts".to_owned()))
    }

    /// Deletes the uninstaller (and, when `whole_folder`, the install folder)
    /// a few seconds after this process exits, since a running program
    /// cannot delete itself.
    pub(super) fn remove_after_exit(dir: &Path, whole_folder: bool) {
        use std::os::windows::process::CommandExt as _;
        let target = if whole_folder {
            format!("rmdir /S /Q \"{}\"", dir.display())
        } else {
            format!("del /F /Q \"{}\"", dir.join(UNINSTALL_EXE).display())
        };
        let spawned = Command::new(system32("cmd.exe"))
            .raw_arg(format!("/D /C \"ping -n 4 127.0.0.1 >NUL & {target}\""))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not schedule removal of the install folder");
        }
    }

    fn powershell(script: &str) -> Command {
        use std::os::windows::process::CommandExt as _;
        let mut command = Command::new(system32(r"WindowsPowerShell\v1.0\powershell.exe"));
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
            ])
            .args(["-Command", script])
            .creation_flags(CREATE_NO_WINDOW);
        command
    }

    /// A program in `System32`, never one found on `PATH`.
    fn system32(program: &str) -> PathBuf {
        std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
            .join("System32")
            .join(program)
    }
}

#[cfg(not(windows))]
mod system {
    use std::path::{Path, PathBuf};

    use super::SetupError;

    fn unsupported() -> SetupError {
        SetupError::System("Riffle's installer runs on Windows only".to_owned())
    }

    pub(super) const fn recorded_dir() -> Option<PathBuf> {
        None
    }

    pub(super) fn register(_: &Path, _: u32) -> Result<(), SetupError> {
        Err(unsupported())
    }

    pub(super) fn unregister() -> Result<(), SetupError> {
        Err(unsupported())
    }

    pub(super) fn create_shortcuts(_: &Path, _: bool) -> Result<(), SetupError> {
        Err(unsupported())
    }

    pub(super) fn remove_shortcuts() -> Result<(), SetupError> {
        Err(unsupported())
    }

    pub(super) const fn remove_after_exit(_: &Path, _: bool) {}
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::AtomicU8;
    use std::time::Duration;

    use super::{
        EntryValue, InstallOptions, SetupError, Stage, install, only_our_files, uninstall_entry,
        wait_until_replaceable,
    };

    #[test]
    fn stages_round_trip_and_fill_the_bar() {
        let cell = AtomicU8::new(0);
        for stage in [
            Stage::Waiting,
            Stage::Copying,
            Stage::Shortcuts,
            Stage::Registering,
            Stage::Done,
        ] {
            stage.store(&cell);
            assert_eq!(Stage::load(&cell), stage);
        }
        assert!((Stage::Done.percent() - 100.0).abs() < f32::EPSILON);
    }

    #[test]
    fn uninstall_entry_points_at_our_files() {
        let entry = uninstall_entry(Path::new(r"C:\Apps\Riffle"), 2048);
        let text = |name: &str| {
            entry
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            text("UninstallString"),
            Some(EntryValue::Text(format!(
                "\"{}\" --uninstall",
                Path::new(r"C:\Apps\Riffle").join("uninstall.exe").display()
            )))
        );
        assert_eq!(text("EstimatedSize"), Some(EntryValue::Number(2048)));
        assert_eq!(text("DisplayName"), Some(EntryValue::Text("Riffle".into())));
    }

    #[test]
    fn empty_payload_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let options = InstallOptions {
            dir: directory.path().to_path_buf(),
            desktop_shortcut: false,
            wait: Duration::ZERO,
        };
        assert!(matches!(
            install(&options, &[], &AtomicU8::new(0)),
            Err(SetupError::NoPayload)
        ));
    }

    #[test]
    fn corrupt_payload_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let options = InstallOptions {
            dir: directory.path().to_path_buf(),
            desktop_shortcut: false,
            wait: Duration::ZERO,
        };
        assert!(matches!(
            install(&options, b"not deflate", &AtomicU8::new(0)),
            Err(SetupError::Corrupt)
        ));
    }

    #[test]
    fn folder_cleanup_only_when_it_is_ours() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("uninstall.exe"), b"").unwrap();
        assert!(only_our_files(directory.path()));
        std::fs::write(directory.path().join("notes.txt"), b"mine").unwrap();
        assert!(!only_our_files(directory.path()));
    }

    #[test]
    fn missing_files_are_replaceable() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("riffle.exe");
        assert!(wait_until_replaceable(&path, Duration::ZERO).is_ok());
        std::fs::write(&path, b"x").unwrap();
        assert!(wait_until_replaceable(&path, Duration::ZERO).is_ok());
    }
}
