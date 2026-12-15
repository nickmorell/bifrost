use super::*;
use std::io::Write;

/// A fresh folder for one test.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bifrost-update-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A zip holding these files, with their Unix permissions.
fn zip(files: &[(&str, &[u8], u32)]) -> Vec<u8> {
    let mut out = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    for (name, body, mode) in files {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(*mode);
        out.start_file(*name, options).unwrap();
        out.write_all(body).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// A tar.gz holding these files.
fn tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut tar = tar::Builder::new(gz);
    for (name, body) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, name, *body).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

#[test]
fn replaces_the_windows_program() {
    let dir = folder("windows");
    let exe = dir.join("bifrost.exe");
    fs::write(&exe, b"old").unwrap();
    let archive = zip(&[
        ("bifrost-v0.2.0-windows-x86_64/LICENSE", b"licence", 0o644),
        ("bifrost-v0.2.0-windows-x86_64/bifrost.exe", b"new", 0o644),
    ]);
    let layout = Layout::Program {
        name: "bifrost.exe",
        zipped: true,
    };
    assert_eq!(install_over(layout, &archive, &exe).unwrap(), exe);
    assert_eq!(fs::read(&exe).unwrap(), b"new");
    assert!(!dir.join("bifrost.exe.new").exists());
    assert!(!dir.join("bifrost.exe.old").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn replaces_the_linux_program() {
    let dir = folder("linux");
    let exe = dir.join("bifrost");
    fs::write(&exe, b"old").unwrap();
    let archive = tar_gz(&[
        ("bifrost-v0.2.0-linux-x86_64/README.md", b"readme"),
        ("bifrost-v0.2.0-linux-x86_64/bifrost", b"new"),
    ]);
    let layout = Layout::Program {
        name: "bifrost",
        zipped: false,
    };
    install_over(layout, &archive, &exe).unwrap();
    assert_eq!(fs::read(&exe).unwrap(), b"new");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&exe).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn keeps_the_old_program_when_the_download_is_wrong() {
    let dir = folder("broken");
    let exe = dir.join("bifrost");
    fs::write(&exe, b"old").unwrap();
    let layout = Layout::Program {
        name: "bifrost",
        zipped: false,
    };
    let no_program = tar_gz(&[("bifrost-v0.2.0-linux-x86_64/README.md", b"readme")]);
    assert_eq!(
        install_over(layout, &no_program, &exe),
        Err(InstallError::Broken)
    );
    assert_eq!(
        install_over(layout, b"not an archive", &exe),
        Err(InstallError::Broken)
    );
    assert_eq!(fs::read(&exe).unwrap(), b"old");
    let _ = fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn says_when_the_folder_is_out_of_reach() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("locked");
    let exe = dir.join("bifrost");
    fs::write(&exe, b"old").unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    // Root can write anywhere, so there is nothing to check there.
    if fs::write(dir.join("probe"), b"").is_err() {
        let archive = tar_gz(&[("x/bifrost", b"new")]);
        let layout = Layout::Program {
            name: "bifrost",
            zipped: false,
        };
        assert!(matches!(
            install_over(layout, &archive, &exe),
            Err(InstallError::NotWritable(_))
        ));
        assert_eq!(fs::read(&exe).unwrap(), b"old");
    }
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn replaces_the_mac_app() {
    let dir = folder("mac");
    let app = dir.join(APP);
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    fs::write(app.join("Contents/MacOS/bifrost"), b"old").unwrap();
    fs::write(app.join("Contents/Stale.txt"), b"gone after").unwrap();
    let exe = app.join("Contents/MacOS/bifrost");
    let archive = zip(&[
        (
            "bifrost-v0.2.0-macos-arm64/BiFrost.app/Contents/MacOS/bifrost",
            b"new",
            0o755,
        ),
        (
            "bifrost-v0.2.0-macos-arm64/BiFrost.app/Contents/Info.plist",
            b"<plist/>",
            0o644,
        ),
        ("bifrost-v0.2.0-macos-arm64/README.md", b"readme", 0o644),
        ("../escape.txt", b"never written", 0o644),
    ]);
    assert_eq!(install_over(Layout::MacApp, &archive, &exe).unwrap(), app);
    assert_eq!(fs::read(&exe).unwrap(), b"new");
    assert_eq!(
        fs::read(app.join("Contents/Info.plist")).unwrap(),
        b"<plist/>"
    );
    assert!(
        !app.join("Contents/Stale.txt").exists(),
        "the whole app is swapped"
    );
    assert!(!app.join("README.md").exists());
    assert!(!dir.join(".bifrost-update").exists());
    assert!(!dir.join(".bifrost-old.app").exists());
    assert!(!dir.parent().unwrap().join("escape.txt").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&exe).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn needs_an_app_bundle_on_macos() {
    let dir = folder("source");
    let exe = dir.join("target/release/bifrost");
    let archive = zip(&[("x/BiFrost.app/Contents/MacOS/bifrost", b"new", 0o755)]);
    assert_eq!(
        install_over(Layout::MacApp, &archive, &exe),
        Err(InstallError::NotInstalled)
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_mac_download_must_hold_the_app() {
    let dir = folder("macbroken");
    let app = dir.join(APP);
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    fs::write(app.join("Contents/MacOS/bifrost"), b"old").unwrap();
    let exe = app.join("Contents/MacOS/bifrost");
    let archive = zip(&[("x/README.md", b"readme", 0o644)]);
    assert_eq!(
        install_over(Layout::MacApp, &archive, &exe),
        Err(InstallError::Broken)
    );
    assert_eq!(fs::read(&exe).unwrap(), b"old");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn sets_the_old_program_aside_beside_it() {
    assert_eq!(
        set_aside(Path::new("/opt/BiFrost/bifrost.exe")),
        Path::new("/opt/BiFrost/bifrost.exe.old")
    );
}
