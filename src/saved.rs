//! Remembers the last applied DPI per mouse (mice forget it on power loss)
//! and registers a login autostart entry that re-applies it.

use std::path::PathBuf;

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
        .map_err(|e| format!("Cannot save DPI: {e}"))
}
