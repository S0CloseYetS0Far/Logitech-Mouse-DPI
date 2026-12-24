//! Remembers the last applied DPI per mouse (mice forget it on power loss)
//! and keeps a background `--restore` process that re-applies it.

use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
}

fn file(name: &str) -> PathBuf {
    config_dir().join("logitech-dpi").join(name.replace('/', "_"))
}

pub fn load(name: &str) -> Option<u16> {
    std::fs::read_to_string(file(name)).ok()?.trim().parse().ok()
}

pub fn save(name: &str, dpi: u16) -> Result<(), String> {
    let path = file(name);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let autostart = config_dir().join("autostart");
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Logitech Mouse DPI (restore)\n\
         Exec=\"{}\" --restore\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n",
        exe.display()
    );
    std::fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| std::fs::write(&path, dpi.to_string()))
        .and_then(|_| std::fs::create_dir_all(&autostart))
        .and_then(|_| std::fs::write(autostart.join("logitech-dpi-restore.desktop"), entry))
        .map_err(|e| format!("Cannot save DPI: {e}"))?;
    // Exits by itself if one is already running.
    Command::new(exe)
        .arg("--restore")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0) // survive closing the terminal
        .spawn()
        .map_err(|e| format!("DPI saved, but cannot start the restore process: {e}"))?;
    Ok(())
}

/// Held by the running `--restore` process; None if there already is one.
pub fn lock_restore() -> Option<File> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(config_dir);
    let file = File::create(dir.join("logitech-dpi-restore.lock")).ok()?;
    file.try_lock().ok()?;
    Some(file)
}
