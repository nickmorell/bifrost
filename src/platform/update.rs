//! Putting a downloaded BiFrost in place of the one that is running, and starting it.
//!
//! The downloads are the same files people get from the Releases page: on Windows a
//! zip with `bifrost.exe`, on macOS a zip with `BiFrost.app`, on Linux a tar.gz with
//! the `bifrost` program. The new copy is unpacked next to the old one, then moved into
//! its place, so a failure part-way leaves the old copy working. A running program can
//! be renamed on every system (Windows only refuses to delete it), so the old copy is
//! set aside and removed now or, on Windows, at the next start.
//!
//! Files BiFrost downloads itself carry no "downloaded from the internet" mark, so
//! macOS doesn't ask about the new app again and Windows SmartScreen doesn't step in.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Why an update couldn't be put in place.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InstallError {
    /// BiFrost's folder can't be written to, for example one the system manages.
    #[error("BiFrost's folder ({0}) can't be changed from here")]
    NotWritable(String),
    /// This copy wasn't installed from a release, such as a build from source.
    #[error("this copy of BiFrost wasn't installed from a release download")]
    NotInstalled,
    /// The download doesn't hold what a release holds.
    #[error("the download doesn't contain BiFrost")]
    Broken,
    #[error("{0}")]
    Io(String),
}

impl From<io::Error> for InstallError {
    fn from(e: io::Error) -> Self {
        InstallError::Io(e.to_string())
    }
}

/// How a release is packed for this system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    /// A single program, in a zip (Windows) or a tar.gz (Linux).
    Program { name: &'static str, zipped: bool },
    /// `BiFrost.app` in a zip.
    MacApp,
}

const LAYOUT: Layout = if cfg!(target_os = "macos") {
    Layout::MacApp
} else if cfg!(windows) {
    Layout::Program {
        name: "bifrost.exe",
        zipped: true,
    }
} else {
    Layout::Program {
        name: "bifrost",
        zipped: false,
    }
};

const APP: &str = "BiFrost.app";

/// Puts the downloaded release `archive` in place of the running BiFrost. Gives back
/// what to start for the new version (see [`relaunch`]); the running one carries on
/// until then.
pub fn install(archive: &[u8]) -> Result<PathBuf, InstallError> {
    let exe = std::env::current_exe()?;
    install_over(LAYOUT, archive, &exe)
}

/// Starts the new version that [`install`] put at `path`. The caller then quits.
pub fn relaunch(path: &Path) -> io::Result<()> {
    if LAYOUT == Layout::MacApp {
        // `open` starts the app as macOS expects, as if it were opened from Finder.
        std::process::Command::new("open")
            .arg("-n")
            .arg(path)
            .spawn()?;
    } else {
        std::process::Command::new(path).spawn()?;
    }
    Ok(())
}

/// Removes what the last update set aside (Windows can't delete a running program, so
/// the old one waits until the next start). Quietly does nothing when there is none.
pub fn tidy() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(set_aside(&exe));
    }
}

fn install_over(layout: Layout, archive: &[u8], exe: &Path) -> Result<PathBuf, InstallError> {
    match layout {
        Layout::Program { name, zipped } => {
            let program = if zipped {
                zip_file(archive, name)?
            } else {
                tar_file(archive, name)?
            };
            replace_program(exe, &program)?;
            Ok(exe.to_path_buf())
        }
        Layout::MacApp => {
            let app = exe
                .ancestors()
                .find(|p| p.extension().is_some_and(|e| e == "app"))
                .ok_or(InstallError::NotInstalled)?;
            replace_app(app, archive)?;
            Ok(app.to_path_buf())
        }
    }
}

/// Where the old program waits to be removed.
fn set_aside(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

/// Writes `program` beside `exe`, then swaps the two.
fn replace_program(exe: &Path, program: &[u8]) -> Result<(), InstallError> {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    let new = exe.with_file_name(name);
    fs::write(&new, program).map_err(|e| writable(e, exe))?;
    runnable(&new, 0o755)?;
    let old = set_aside(exe);
    let _ = fs::remove_file(&old);
    let swapped = fs::rename(exe, &old).and_then(|()| {
        fs::rename(&new, exe).inspect_err(|_| {
            let _ = fs::rename(&old, exe);
        })
    });
    if let Err(e) = swapped {
        let _ = fs::remove_file(&new);
        return Err(writable(e, exe));
    }
    // Windows keeps the running program until it quits; `tidy` removes it later.
    let _ = fs::remove_file(&old);
    Ok(())
}

/// Unpacks the new `BiFrost.app` beside `app`, then swaps the two.
fn replace_app(app: &Path, archive: &[u8]) -> Result<(), InstallError> {
    let parent = app.parent().ok_or(InstallError::NotInstalled)?;
    let staging = parent.join(".bifrost-update");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir(&staging).map_err(|e| writable(e, app))?;
    let result = unzip_app(archive, &staging).and_then(|new| {
        let old = parent.join(".bifrost-old.app");
        let _ = fs::remove_dir_all(&old);
        fs::rename(app, &old).map_err(|e| writable(e, app))?;
        if let Err(e) = fs::rename(&new, app) {
            let _ = fs::rename(&old, app);
            return Err(writable(e, app));
        }
        let _ = fs::remove_dir_all(&old);
        Ok(())
    });
    let _ = fs::remove_dir_all(&staging);
    result
}

/// A refusal to write is worded as the folder being out of reach.
fn writable(e: io::Error, path: &Path) -> InstallError {
    if e.kind() == io::ErrorKind::PermissionDenied || e.kind() == io::ErrorKind::ReadOnlyFilesystem
    {
        let folder = path.parent().unwrap_or(path);
        InstallError::NotWritable(folder.display().to_string())
    } else {
        e.into()
    }
}

/// The file called `name` in the zip, wherever its folder.
fn zip_file(archive: &[u8], name: &str) -> Result<Vec<u8>, InstallError> {
    let mut zip =
        zip::ZipArchive::new(io::Cursor::new(archive)).map_err(|_| InstallError::Broken)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|_| InstallError::Broken)?;
        let matches = entry.name().is_ok_and(|n| last_part(&n) == Some(name));
        if entry.is_file() && matches {
            let mut out = Vec::new();
            entry.read_to_end(&mut out)?;
            return Ok(out);
        }
    }
    Err(InstallError::Broken)
}

/// The file called `name` in the tar.gz, wherever its folder.
fn tar_file(archive: &[u8], name: &str) -> Result<Vec<u8>, InstallError> {
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    for entry in tar.entries().map_err(|_| InstallError::Broken)? {
        let mut entry = entry.map_err(|_| InstallError::Broken)?;
        let path = entry.path().map_err(|_| InstallError::Broken)?;
        if entry.header().entry_type().is_file() && path.file_name().is_some_and(|n| n == name) {
            let mut out = Vec::new();
            entry.read_to_end(&mut out)?;
            return Ok(out);
        }
    }
    Err(InstallError::Broken)
}

/// Unpacks the zip's `BiFrost.app` into `into`, keeping each file's permissions, and
/// gives back where it went.
fn unzip_app(archive: &[u8], into: &Path) -> Result<PathBuf, InstallError> {
    let mut zip =
        zip::ZipArchive::new(io::Cursor::new(archive)).map_err(|_| InstallError::Broken)?;
    let app = into.join(APP);
    let mut found = false;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|_| InstallError::Broken)?;
        // Only what is inside the app, and never anything that climbs out of it.
        let Some(inside) = entry.enclosed_name().and_then(|p| {
            let mut parts = p.components();
            parts.position(|c| c.as_os_str() == APP)?;
            Some(parts.as_path().to_path_buf())
        }) else {
            continue;
        };
        found = true;
        let target = app.join(&inside);
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut out = Vec::new();
        entry.read_to_end(&mut out)?;
        fs::write(&target, out)?;
        if let Some(mode) = entry.unix_mode() {
            runnable(&target, mode & 0o777)?;
        }
    }
    if found && app.join("Contents").join("MacOS").is_dir() {
        Ok(app)
    } else {
        Err(InstallError::Broken)
    }
}

fn last_part(name: &str) -> Option<&str> {
    name.rsplit(['/', '\\']).next()
}

/// Gives the file these Unix permissions. Windows has none to set.
#[cfg(unix)]
fn runnable(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the Unix version"
)]
fn runnable(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests;
