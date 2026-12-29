//! Options, the list of saves and the name of the player on the disk. What cannot be read is as if it were not there.

use crate::book::{self, Slot};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use ug_view::{Folder, Options, SavedChair};

/// Written when somebody leaves a game alone; the other numbers are the quick save and three places.
pub const LEFT: u8 = 9;
/// Written when the host of a shared game leaves it: the table, to go on with later.
pub const TABLE: u8 = 8;
const SLOTS: [u8; 6] = [0, 1, 2, 3, TABLE, LEFT];

/// A save is large; what the menu shows of it stands beside it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Line {
    pub level: String,
    pub seconds: u32,
    pub wave: u16,
    /// Written at a table; older saves have none.
    #[serde(default)]
    pub table: bool,
    /// Who sat where at a table; older saves have none.
    #[serde(default)]
    pub chairs: Vec<SavedChair>,
    /// The game was over.
    #[serde(default)]
    pub over: bool,
}

/// The name and the last addresses that worked, in `shared.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shared {
    pub name: String,
    pub recent: Vec<String>,
}
impl Default for Shared {
    fn default() -> Self {
        Shared { name: "Keeper".into(), recent: Vec::new() }
    }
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

/// The name and the addresses; a name that cannot be shown is the default one.
pub fn read_shared(folder: &Folder) -> Shared {
    let read: Option<Shared> = folder.0.as_ref().and_then(|f| std::fs::read(f.join("shared.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok());
    let mut shared = read.unwrap_or_default();
    shared.name = shared.name.chars().filter(|c| book::letter_ok(*c)).take(book::NAME).collect::<String>().trim().to_owned();
    if shared.name.is_empty() {
        shared.name = "Keeper".into();
    }
    shared.recent.retain(|a| !a.trim().is_empty());
    shared.recent.truncate(3);
    shared
}
pub fn write_shared(folder: &Folder, shared: &Shared) {
    if let Some(folder) = &folder.0
        && let Ok(text) = serde_json::to_vec_pretty(shared)
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(folder.join("shared.json"), text);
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
            let slot = Slot {
                nr,
                level: line.level,
                seconds: line.seconds,
                wave: line.wave,
                age: age / 60,
                table: line.table,
                chairs: line.chairs,
                over: line.over,
            };
            Some((age, slot))
        })
        .collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}
