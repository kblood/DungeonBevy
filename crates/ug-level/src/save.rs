use ug_contract::*;

/// Counts up when old saves can no longer be read.
const SAVE: u32 = 2;

pub fn save(w: &World) -> Vec<u8> {
    serde_json::to_vec(&(SAVE, w)).unwrap_or_default()
}
pub fn load(bytes: &[u8]) -> Result<World, String> {
    // The number alone first: the rest of an old save may not even have the right shape.
    let (version, _): (u32, serde::de::IgnoredAny) = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if version != SAVE {
        return Err(format!("save of version {version}, this game reads {SAVE}"));
    }
    let (_, mut w): (u32, World) = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if w.map.cells.len() != usize::from(w.map.w) * usize::from(w.map.h) || w.map.cells.is_empty() || w.keepers.len() != OWNERS {
        return Err("damaged save".into());
    }
    w.links.closed();
    w.links.refresh(&w.map);
    Ok(w)
}
