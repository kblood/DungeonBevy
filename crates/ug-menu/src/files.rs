//! Options and the list of saves on the disk. What cannot be read is as if it were not there.

use crate::book::Slot;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use ug_view::{Folder, Options};

/// Written when somebody leaves a game; the other numbers are the quick save and three places.
pub const LEFT: u8 = 9;
const SLOTS: [u8; 5] = [0, 1, 2, 3, LEFT];

/// A save is large; what the menu shows of it stands beside it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Line {
    pub level: String,
    pub seconds: u32,
    pub wave: u16,
}

fn list(folder: &Path) -> PathBuf {
    folder.join("saves.json")
}
fn lines(folder: &Path) -> BTreeMap<u8, Line> {
    std::fs::read(list(folder)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn read_options(folder: &Folder) -> Option<Options> {
    let bytes = std::fs::read(folder.0.as_ref()?.join("options.json")).ok()?;
    let mut o: Options = serde_json::from_slice(&bytes).ok()?;
    (o.sound, o.music, o.quality, o.hud) = (o.sound.min(10), o.music.min(10), o.quality.min(2), o.hud.min(5));
    Some(o)
}
pub fn write_options(folder: &Folder, options: &Options) {
    if let Some(folder) = &folder.0
        && let Ok(text) = serde_json::to_vec_pretty(options)
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(folder.join("options.json"), text);
    }
}

pub fn note(folder: &Folder, nr: u8, line: Line) {
    if let Some(folder) = &folder.0 {
        let mut all = lines(folder);
        all.insert(nr, line);
        if let Ok(text) = serde_json::to_vec(&all) {
            let _ = std::fs::write(list(folder), text);
        }
    }
}

/// Levels won, and how hard at the most.
pub fn won(folder: &Folder) -> BTreeMap<String, u8> {
    let bytes = folder.0.as_ref().and_then(|f| std::fs::read(f.join("won.json")).ok());
    bytes.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn write_won(folder: &Folder, won: &BTreeMap<String, u8>) {
    if let Some(folder) = &folder.0
        && let Ok(text) = serde_json::to_vec(won)
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(folder.join("won.json"), text);
    }
}

/// The saves that are there, newest first.
pub fn slots(folder: &Folder) -> Vec<Slot> {
    let Some(home) = &folder.0 else { return Vec::new() };
    let lines = lines(home);
    let mut found: Vec<(u64, Slot)> = SLOTS
        .into_iter()
        .filter_map(|nr| {
            let written = std::fs::metadata(folder.slot(nr)?).ok()?.modified().ok()?;
            let age = written.elapsed().map_or(0, |d| d.as_secs());
            let line = lines.get(&nr).cloned().unwrap_or_default();
            Some((age, Slot { nr, level: line.level, seconds: line.seconds, wave: line.wave, age: age / 60 }))
        })
        .collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}
