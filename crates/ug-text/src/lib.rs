//! All words the player sees, in Danish and English. Keys: `room.Vault`, `spell.Mend`, `trap.Dart`, `door.Iron`, `kind.<id>`,
//! `kind.<id>.about`, `level.<key>`, `news.GoldLow`, `why.NoGold`, `mood.Unpaid`, `menu.start` ... For enums: `key("room", kind)`.
//!
//! Owner: lane `hud`. Read by `menu`. Nobody else writes words into code; ask the owner for a key.

#![forbid(unsafe_code)]

mod attacks;
mod hints;
mod household;
mod kinds;
mod levels;
mod menus;
mod names;
mod panels;
mod thoughts;

pub use names::name;

use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    Danish,
}

/// Key, English, Danish. Sorted by key is not needed.
type Words = &'static [(&'static str, &'static str, &'static str)];
const ALL: [Words; 8] = [
    attacks::WORDS,
    household::WORDS,
    kinds::WORDS,
    levels::WORDS,
    menus::WORDS,
    hints::WORDS,
    panels::WORDS,
    thoughts::WORDS,
];

fn find(key: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    static BOOK: OnceLock<HashMap<&'static str, &'static (&'static str, &'static str, &'static str)>> = OnceLock::new();
    BOOK.get_or_init(|| ALL.iter().flat_map(|w| w.iter()).map(|w| (w.0, w)).collect()).get(key).copied()
}

/// The text of a key; a missing one shows its key, so that one can see it.
pub fn text(lang: Lang, key: &str) -> String {
    find(key).map_or_else(|| key.to_owned(), |w| if lang == Lang::Danish { w.2 } else { w.1 }.to_owned())
}
/// The same with something put in: `{n}` in the text becomes the value beside `"n"`.
pub fn with(lang: Lang, key: &str, put: &[(&str, &str)]) -> String {
    put.iter().fold(text(lang, key), |all, (name, value)| all.replace(&format!("{{{name}}}"), value))
}
/// Whether there is a text for it.
pub fn knows(key: &str) -> bool {
    find(key).is_some()
}
/// `key("room", RoomKind::Vault)` is `room.Vault`.
pub fn key(group: &str, what: impl std::fmt::Debug) -> String {
    format!("{group}.{what:?}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use ug_contract::*;

    #[test]
    fn no_key_stands_twice_and_both_languages_have_the_same_holes() {
        let mut seen = BTreeSet::new();
        for (key, english, danish) in ALL.iter().flat_map(|w| w.iter()) {
            assert!(seen.insert(key), "{key} stands twice");
            let holes = |s: &str| s.split('{').skip(1).filter_map(|p| Some(p.split_once('}')?.0.to_owned())).collect::<BTreeSet<_>>();
            assert_eq!(holes(english), holes(danish), "{key}");
            assert!(!english.is_empty() && !danish.is_empty(), "{key}");
        }
    }

    #[test]
    fn everything_has_a_name_and_a_description() {
        let mut keys: Vec<String> = RoomKind::BUILT.into_iter().chain([RoomKind::Core, RoomKind::Gate]).map(|r| key("room", r)).collect();
        keys.extend(SpellKind::ALL.map(|s| key("spell", s)));
        keys.extend(Device::ALL.map(|d| match d {
            Device::Door(d) => key("door", d),
            Device::Trap(t) => key("trap", t),
        }));
        keys.extend(Fate::ALL.map(|f| key("fate", f)));
        keys.extend(["cellar", "meadow", "whisper", "bones", "neighbours", "siege", "arena", "showcase"].map(|l| format!("level.{l}")));
        keys.extend(kinds::IDS.map(|k| format!("kind.{k}")));
        for k in &keys {
            assert!(knows(k) && knows(&format!("{k}.about")), "{k}");
        }
        use News::*;
        for n in [
            UnderAttack,
            CoreUnderAttack,
            NowhereForGold,
            GoldLow,
            NoBeds,
            NoFood,
            PaydaySoon,
            Unpaid,
            Angry,
            HeroesCome,
            WallBroken,
            CellsFull,
            BreakOut,
            GateFull,
            ShowOut,
            TrainedOut,
            Lessons,
            NothingToLearn,
        ] {
            assert!(knows(&key("news", n)), "{n:?}");
        }
        for w in [Why::NotYours, Why::NoGold, Why::NoMana, Why::NotKnown, Why::NotThere, Why::HandFull, Why::TooSoon] {
            assert!(knows(&key("why", w)), "{w:?}");
        }
        for id in kinds::IDS {
            assert!(!name(id, 7, Lang::Danish).contains('.'), "{id}");
        }
    }
}
