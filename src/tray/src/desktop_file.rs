//! Find the desktop file needed to run UniOS-Update

use anyhow::Context;
use std::env;
use std::fs::File;
use std::path::PathBuf;

// GUI first, terminal version as a fallback
const DESKTOP_FILES: [&str; 2] = ["unios-update-gui.desktop", "unios-update.desktop"];

pub fn get_desktop_file() -> anyhow::Result<PathBuf> {
    let dirs = [
        env::var_os("XDG_DATA_HOME").map(|path| PathBuf::from(path).join("applications")),
        env::var_os("HOME").map(|path| PathBuf::from(path).join(".local/share/applications")),
        // Purposely only searching the first XDG_DATA_DIRS entry for simplification
        // This can be updated if this ever becomes an issue
        env::var_os("XDG_DATA_DIRS").map(|path| {
            PathBuf::from(path.to_string_lossy().split(':').next().unwrap_or(""))
                .join("applications")
        }),
        Some(PathBuf::from("/usr/local/share/applications")),
        Some(PathBuf::from("/usr/share/applications")),
    ];

    DESKTOP_FILES
        .iter()
        .find_map(|file| {
            dirs.iter()
                .flatten()
                .map(|dir| dir.join(file))
                .find(|path| File::open(path).is_ok())
        })
        .context("Failed to access the desktop file")
}
