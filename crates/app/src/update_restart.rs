//! Pornește versiunea nouă după ce se închide aceasta. Un mic proces de ajutor
//! așteaptă să dispară procesul nostru și abia apoi pornește executabilul nou, ca
//! două Noctura să nu folosească în același timp biblioteca și portul torrentelor.
//! Executabilul se pornește direct (nu prin `open` pe Mac), deci moștenește mediul,
//! inclusiv un HOME de test.

use std::path::Path;
use std::process::Command;

use anyhow::Result;

#[cfg(unix)]
pub fn start_after_exit(exe: &Path) -> Result<()> {
    let wait = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; exec "$1""#;
    let mut command = Command::new("/bin/sh");
    command
        .arg("-c")
        .arg(wait)
        .arg(std::process::id().to_string())
        .arg(exe);
    // Variabilele puse de AppImage-ul vechi ar trimite la folderul lui, care dispare.
    for name in ["APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
        command.env_remove(name);
    }
    forget_dev_hooks(&mut command);
    command.spawn()?;
    Ok(())
}

#[cfg(windows)]
pub fn start_after_exit(exe: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    // Fără fereastră de consolă pentru PowerShell.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = exe.display().to_string().replace('\'', "''");
    let script = format!(
        "Wait-Process -Id {} -ErrorAction SilentlyContinue; Start-Process -FilePath '{exe}'",
        std::process::id()
    );
    let mut command = Command::new("powershell");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW);
    forget_dev_hooks(&mut command);
    command.spawn()?;
    Ok(())
}

/// Cu cârligele de test moștenite, versiunea nouă s-ar actualiza din nou, la nesfârșit.
fn forget_dev_hooks(command: &mut Command) {
    command.env_remove("NOCTURA_UPDATE_NOW");
    command.env_remove("NOCTURA_PRETEND_VERSION");
}
