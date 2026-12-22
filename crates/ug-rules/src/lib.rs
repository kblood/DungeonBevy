//! All numbers of the game, our own. Pure tables: `creatures.rs`, `places.rs`; `sheet.rs` reads what the model files say about their
//! attacks (moment of the hit, reach, colour), so that rules and pictures agree.
//!
//! Owner: lane `match` (balance). Everybody reads.

#![forbid(unsafe_code)]

mod creatures;
mod places;
mod sheet;

pub use sheet::{AttackSheet, ClipSheet, Sheet};

use std::path::Path;
use ug_contract::Rules;

/// The tables alone, without any file. For tests.
pub fn rules() -> Rules {
    let mut rules = Rules { kinds: creatures::kinds(), ..Rules::default() };
    places::fill(&mut rules);
    creatures::quarrels(&mut rules);
    rules
}

/// The tables with the attack data of `<assets>/creatures/<id>.json` where there is one, and those files by kind number.
/// The game and the match program both use this.
pub fn load(assets: &Path) -> (Rules, Vec<Option<Sheet>>) {
    let mut rules = rules();
    let sheets = rules
        .kinds
        .iter_mut()
        .map(|kind| {
            let text = std::fs::read_to_string(assets.join("creatures").join(format!("{}.json", kind.id))).ok()?;
            let sheet: Sheet = serde_json::from_str(&text).map_err(|e| eprintln!("{}.json: {e}", kind.id)).ok()?;
            sheet.apply(kind);
            Some(sheet)
        })
        .collect();
    (rules, sheets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ug_contract::*;

    #[test]
    fn the_roster_is_whole() {
        let r = rules();
        assert_eq!(r.kinds.iter().filter(|k| !k.hero).count(), 22);
        assert_eq!(r.kinds.iter().filter(|k| k.hero).count(), 12);
        for k in &r.kinds {
            for a in &k.attacks {
                assert!(
                    !a.hits.is_empty() && a.hits.iter().all(|h| *h < a.length) && a.wait >= u32::from(a.length),
                    "{} {}",
                    k.id,
                    a.label
                );
            }
        }
        assert!(r.kind(r.worker()).id == "moldling");
        assert!(RoomKind::BUILT.iter().all(|k| r.room(*k).cost > 0));
    }

    #[test]
    fn every_model_file_that_is_there_can_be_read() {
        let (_, sheets) = load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")));
        assert!(sheets[0].is_some());
    }
}
