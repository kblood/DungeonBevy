//! All words the player sees, in Danish and English. Keys: `room.Vault`, `spell.Mend`, `trap.Dart`, `door.Iron`, `kind.<id>`,
//! `kind.<id>.about`, `level.<key>`, `news.GoldLow`, `why.NoGold`, `mood.Unpaid`, `menu.start` ... For enums: `key("room", kind)`.
//!
//! Owner: lane `hud`. Read by `menu`. Nobody else writes words into code; ask the owner for a key.

#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    Danish,
}

/// Key, English, Danish. Sorted by key is not needed.
const WORDS: &[(&str, &str, &str)] = &[("title", "Let One Go", "Lad én slippe væk"), ("menu.start", "New game", "Nyt spil")];

/// The text of a key; a missing one shows its key, so that one can see it.
pub fn text(lang: Lang, key: &str) -> String {
    WORDS.iter().find(|w| w.0 == key).map_or_else(|| key.to_owned(), |w| if lang == Lang::Danish { w.2 } else { w.1 }.to_owned())
}
/// `key("room", RoomKind::Vault)` is `room.Vault`.
pub fn key(group: &str, what: impl std::fmt::Debug) -> String {
    format!("{group}.{what:?}")
}
