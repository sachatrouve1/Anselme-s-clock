//! Sauvegarde locale (JSON). Rien ne quitte la machine.

use crate::state::State;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn path() -> PathBuf {
    data_dir().join("anselmes-clock").join("save.json")
}

/// Reprend une sauvegarde faite sous l'ancien nom du jeu.
fn migrate_old_save() {
    let old = data_dir().join("gagner-du-temps");
    let new = data_dir().join("anselmes-clock");
    if old.join("save.json").exists() && !new.exists() {
        let _ = std::fs::rename(old, new);
    }
}

pub fn load() -> Option<State> {
    migrate_old_save();
    let data = std::fs::read_to_string(path()).ok()?;
    serde_json::from_str(&data).ok()
}

pub fn store(s: &State) -> std::io::Result<()> {
    let p = path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string(s).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, p)
}

pub fn delete() {
    let _ = std::fs::remove_file(path());
}
