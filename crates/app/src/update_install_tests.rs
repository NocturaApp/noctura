//! Teste pentru înlocuirea aplicației (`update_mac.rs`, `update_windows.rs`,
//! `update_appimage.rs`), pe foldere de probă din folderul temporar. Arhivele le
//! face `ditto`, ca în `build.yml`, deci testele cu zip merg doar pe macOS; logica
//! de Windows e doar redenumiri și `tar`, care există și aici.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{update_appimage, update_mac, update_windows};

fn fresh(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("noctura-update-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn zip(folder: &Path, zip: &Path) {
    let status = Command::new("/usr/bin/ditto")
        .args(["-c", "-k", "--keepParent"])
        .arg(folder)
        .arg(zip)
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(target_os = "macos")]
#[test]
fn the_mac_app_is_swapped_for_the_new_one() {
    let dir = fresh("mac");
    let app = dir.join("Applications/Noctura.app");
    write(&app.join("Contents/MacOS/noctura"), "vechi");
    write(&dir.join("build/Noctura.app/Contents/MacOS/noctura"), "nou");
    zip(&dir.join("build/Noctura.app"), &dir.join("new.zip"));
    let exe = update_mac::install(&app, &dir.join("new.zip")).unwrap();
    assert_eq!(fs::read_to_string(exe).unwrap(), "nou");
    assert!(!dir.join("Applications/.noctura-update").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(target_os = "macos")]
#[test]
fn the_windows_folder_gets_new_files_and_keeps_the_old_aside() {
    let dir = fresh("windows");
    let folder = dir.join("Noctura");
    write(&folder.join("noctura.exe"), "vechi");
    write(&folder.join("assets/a.svg"), "vechi");
    write(&dir.join("build/Noctura/noctura.exe"), "nou");
    write(&dir.join("build/Noctura/assets/b.svg"), "nou");
    zip(&dir.join("build/Noctura"), &dir.join("new.zip"));
    let exe = update_windows::install(&folder, &dir.join("new.zip")).unwrap();
    assert_eq!(fs::read_to_string(exe).unwrap(), "nou");
    assert!(folder.join("assets/b.svg").exists());
    assert!(folder.join("noctura.exe.old").exists());
    update_windows::remove_old(&folder);
    assert!(!folder.join("noctura.exe.old").exists());
    assert!(!folder.join("assets.old").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn the_appimage_is_replaced_and_runnable() {
    use std::os::unix::fs::PermissionsExt;
    let dir = fresh("appimage");
    let appimage = dir.join("Noctura-x86_64.AppImage");
    write(&appimage, "vechi");
    write(&dir.join("download"), "nou");
    update_appimage::install(&appimage, &dir.join("download")).unwrap();
    assert_eq!(fs::read_to_string(&appimage).unwrap(), "nou");
    let mode = fs::metadata(&appimage).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111);
    let _ = fs::remove_dir_all(&dir);
}
