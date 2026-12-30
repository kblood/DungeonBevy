//! What the menu knows and which page is open. No engine in here.

use crate::sketch::Sketch;
use std::collections::BTreeMap;
use ug_contract::Difficulty;
use ug_text::Lang;
use ug_view::SavedChair;

/// Longest name; the same as `ug_net::words::NAME`, so that pages can be drawn without the network.
pub const NAME: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    None,
    Title,
    New,
    Load,
    Save,
    Options,
    Help,
    Pause,
    Result,
    /// The result is put aside to look at the dungeon; only a small button is left.
    Aside,
    /// Play with others: the name, opening a game, joining one by its address.
    Others,
    /// The table of a shared game: settings, chairs and ready, before and between games.
    Table,
    /// The people at the table during a game, to look at only.
    Players,
}

/// A text field that takes the keys once it has been clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Address,
    Seed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opt {
    Language,
    Sound,
    Music,
    Quality,
    Hud,
    Edge,
    Full,
    Calm,
}
impl Opt {
    pub const ALL: [Opt; 8] = [Opt::Language, Opt::Sound, Opt::Music, Opt::Quality, Opt::Hud, Opt::Edge, Opt::Full, Opt::Calm];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Go(Page),
    Back,
    /// The newest of the saves.
    Continue,
    Level(usize),
    /// How hard: one further, and round again.
    Harder,
    Another,
    /// The line of the land's number: digits go there.
    Seed,
    Begin,
    Load(u8),
    Save(u8),
    /// One further, and round again at the end.
    Turn(Opt),
    /// A small arrow or a place on a bar: the keyboard passes over these.
    Nudge(Opt, i8),
    Set(Opt, u8),
    Language,
    Resume,
    GiveUp,
    Leave,
    /// The film once more.
    Film,
    Quit,
    Again,
    /// The level that this win has opened.
    Next,
    /// Opens a game here, with the name and the land of the menu.
    Open,
    /// Knocks at the address that is typed.
    Join,
    /// Knocks at one of the last addresses that worked.
    Recent(usize),
    /// Knocks at the last address again, with the same seat.
    Rejoin,
    /// Puts the keys into a text field.
    Field(Field),
    /// Says "ready", or takes it back.
    Ready,
    /// Sits down in an open chair (a guest).
    Sit(u8),
    /// The host's chair: open, the computer, or open again.
    Chair(u8),
    /// The host's raids on or off.
    Raids,
    /// Everybody back to the table (the host).
    Lobby,
    /// Goes on with the saved shared game of this slot.
    GoOn(u8),
    /// The next land of the table (the host).
    Land,
    /// The next side of a chair: one's own, or the host's for any chair.
    Side(u8),
    /// Sends the person of this chair away (the host).
    Away(u8),
    /// The host: a seat for a second person beside the chair of this keeper (true), or that seat goes (false).
    Second(u8, bool),
    /// The next goal of a game together against the town (the host).
    Goal,
}
impl Act {
    pub fn by_keys(self) -> bool {
        !matches!(self, Act::Nudge(..) | Act::Set(..))
    }
}

/// `ug_view::Options`, without the engine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Choices {
    pub danish: bool,
    pub sound: u8,
    pub music: u8,
    pub quality: u8,
    pub hud: u8,
    pub edge: bool,
    pub full: bool,
    pub calm: bool,
}
impl Choices {
    /// The value of a choice and the highest it can have.
    pub fn of(&self, opt: Opt) -> (u8, u8) {
        match opt {
            Opt::Language => (u8::from(self.danish), 1),
            Opt::Sound => (self.sound, 10),
            Opt::Music => (self.music, 10),
            Opt::Quality => (self.quality, 2),
            Opt::Hud => (self.hud, 5),
            Opt::Edge => (u8::from(self.edge), 1),
            Opt::Full => (u8::from(self.full), 1),
            Opt::Calm => (u8::from(self.calm), 1),
        }
    }
    pub fn set(&mut self, opt: Opt, to: u8) {
        let to = to.min(self.of(opt).1);
        match opt {
            Opt::Language => self.danish = to > 0,
            Opt::Sound => self.sound = to,
            Opt::Music => self.music = to,
            Opt::Quality => self.quality = to,
            Opt::Hud => self.hud = to,
            Opt::Edge => self.edge = to > 0,
            Opt::Full => self.full = to > 0,
            Opt::Calm => self.calm = to > 0,
        }
    }
    /// One further; past the end it begins again.
    pub fn turn(&mut self, opt: Opt) {
        let (now, most) = self.of(opt);
        self.set(opt, if now >= most { 0 } else { now + 1 });
    }
    /// One up or down; what has only two values changes in either direction.
    pub fn nudge(&mut self, opt: Opt, by: i8) {
        let (now, most) = self.of(opt);
        if most == 1 { self.turn(opt) } else { self.set(opt, now.saturating_add_signed(by)) }
    }
    pub fn lang(&self) -> Lang {
        if self.danish { Lang::Danish } else { Lang::English }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub nr: u8,
    /// Key of the level; empty when the list of saves does not know it.
    pub level: String,
    pub seconds: u32,
    pub wave: u16,
    /// Minutes since it was written.
    pub age: u64,
    /// Written at a table: its others stay persons, so it is not taken up alone.
    pub table: bool,
    /// Who sat where when it was written, for a table save.
    pub chairs: Vec<SavedChair>,
    /// The game was over when it was written: nothing to go on with.
    pub over: bool,
}

/// Somebody of the dungeon: id of the kind, seed of the name, level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Name {
    pub kind: String,
    pub seed: u32,
    pub level: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub won: bool,
    /// Key of the sentence below the heading.
    pub note: &'static str,
    /// The best ones left, at most three.
    pub names: Vec<Name>,
    pub level: String,
    /// What a win opens.
    pub next: Option<&'static str>,
    /// Key of the text and what stands behind it.
    pub rows: Vec<(&'static str, String)>,
}

/// What a seat is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatKind {
    Open,
    /// With this skill.
    Computer(u16),
    Person,
}

/// One seat at the table, as the pages show it: a chair, or the seat of a second person beside one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatRow {
    /// Number of the keeper: the colour of the dungeon.
    pub keeper: u8,
    /// 0 in the chair of the dungeon, 1 for a second person who helps there.
    pub person: u8,
    /// Place in the room: what the acts carry. The rows of the page are in another order.
    pub seat: u8,
    pub side: u8,
    pub kind: SeatKind,
    pub name: String,
    pub ready: bool,
    pub here: bool,
    /// Milliseconds there and back; 0 for the host and the computer.
    pub ping: u16,
    pub mine: bool,
    /// A second person may be asked beside this chair.
    pub second: bool,
}

/// A shared game as the menu shows it. Taken from the table every frame; the menu never changes it directly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lobby {
    /// There is a table at all.
    pub on: bool,
    pub host: bool,
    /// Knocking at a door that has not answered yet.
    pub knocking: bool,
    /// The address that is knocked at.
    pub address: String,
    pub land: String,
    pub seed: u64,
    pub difficulty: Difficulty,
    pub raids: bool,
    pub playing: bool,
    /// Whose time stands still, by name.
    pub paused: Option<String>,
    pub seats: Vec<SeatRow>,
    /// My place at the table, when I have one.
    pub mine: Option<u8>,
    /// I am ready.
    pub ready: bool,
    /// I help in a dungeon that is not mine: a second person, who may not give it up.
    pub helping: bool,
    /// The host may begin: everybody here and ready, and two sides with a dungeon, or one side together against the town.
    pub can_begin: bool,
    /// One side only, with raids and a goal: together against the town.
    pub together: bool,
    /// Waves to hold out through, when together; 0 for none.
    pub goal: u16,
    /// The table has a saved game waiting: chairs as they were, settings greyed.
    pub resumed: bool,
    /// A dungeon of the saved game stands with nobody in its chair: the game cannot begin yet.
    pub stranded: bool,
    /// The host may begin anew after a game: everybody here and ready.
    pub again: bool,
    /// Key of what the table waits for, for the foot of the page; empty when nothing.
    pub status: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    pub page: Page,
    /// The page to which Back leads from options, help, saves and the lists.
    pub from: Page,
    pub choices: Choices,
    /// Newest first.
    pub slots: Vec<Slot>,
    /// Runs that play by themselves have nowhere to keep them.
    pub keeps: bool,
    /// Key and whether a rival lives there.
    pub levels: Vec<(String, bool)>,
    pub level: usize,
    pub difficulty: Difficulty,
    /// Levels won, and how hard they were at the most: place in [`Difficulty::ALL`].
    pub won: BTreeMap<String, u8>,
    pub seed: u64,
    pub sketch: Sketch,
    /// The land of the table, with its Embers in the colours of the chairs.
    pub table_sketch: Sketch,
    pub report: Report,
    /// The game under the pause menu.
    pub stand: Slot,
    /// A button that asked "sure?" and waits for the second push.
    pub asked: Option<Act>,
    /// Key of a line at the foot of the page.
    pub note: Option<&'static str>,
    /// The name of the player, as the others see it.
    pub name: String,
    /// The address typed on the page of joining.
    pub address: String,
    /// The last addresses that worked, newest first.
    pub recent: Vec<String>,
    /// The text field that takes the keys.
    pub typing: Option<Field>,
    /// "Join again" is what the last try needs: nobody answered.
    pub rejoin: bool,
    pub lobby: Lobby,
}
impl Book {
    pub fn go(&mut self, page: Page) {
        // The table is never a place to come back to: from it, Back still leads to the page before the list of games.
        let kept = matches!(self.page, Page::Title | Page::Pause | Page::Result | Page::Others);
        if kept && !(self.page == Page::Others && page == Page::Table) {
            self.from = self.page;
        }
        self.page = page;
        (self.asked, self.note, self.typing) = (None, None, None);
    }
    /// Where Escape leads; `None` when the menu closes or nothing happens.
    pub fn back(&self) -> Option<Page> {
        match self.page {
            Page::New | Page::Load | Page::Save | Page::Options | Page::Help | Page::Others | Page::Players => Some(self.from),
            Page::Aside => Some(Page::Result),
            _ => None,
        }
    }
    pub fn slot(&self, nr: u8) -> Option<&Slot> {
        self.slots.iter().find(|s| s.nr == nr)
    }
    /// Whether this push must be repeated before it counts.
    pub fn asks(&mut self, act: Act) -> bool {
        let risky = match act {
            Act::GiveUp => true,
            Act::Save(nr) => self.slot(nr).is_some(),
            Act::Begin => self.page != Page::Table && self.locked(self.level),
            Act::Load(_) => self.from == Page::Pause,
            _ => false,
        };
        let ask = risky && self.asked != Some(act);
        self.asked = ask.then_some(act);
        ask
    }
    /// Whether the chapter before it is still to be won. Whoever insists may play it all the same.
    pub fn locked(&self, level: usize) -> bool {
        let levels = ug_level::levels();
        let chapter = levels.get(level).map_or(0, |l| l.chapter);
        self.keeps && levels.iter().any(|l| l.chapter + 1 == chapter && l.chapter > 0 && !self.won.contains_key(l.key))
    }
    /// The first chapter not won yet.
    pub fn at_the_next(&mut self) {
        let next = ug_level::levels().iter().position(|l| l.chapter > 0 && !self.won.contains_key(l.key));
        self.level = next.unwrap_or(0);
    }
    pub fn type_digit(&mut self, digit: u64) {
        if self.seed < 100_000_000 {
            self.seed = self.seed * 10 + digit;
        }
    }
    /// A character typed into the field that has the keys: names take letters the font has, addresses take no spaces.
    pub fn type_char(&mut self, c: char) {
        match self.typing {
            Some(Field::Name) if self.name.chars().count() < NAME && letter_ok(c) => self.name.push(c),
            Some(Field::Address) if self.address.len() < 260 && (c.is_ascii_alphanumeric() || ".:-[]".contains(c)) => {
                self.address.push(c)
            }
            _ => {}
        }
    }
    /// The name as it goes to the table: never empty.
    pub fn who(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() { "Keeper".into() } else { name.into() }
    }
    /// The address goes to the front of the last ones; at most three.
    pub fn remember(&mut self, address: &str) {
        self.recent.retain(|a| a != address);
        self.recent.insert(0, address.to_owned());
        self.recent.truncate(3);
    }
}

/// Whether the font has this letter, or it is a space: what a name may hold.
pub fn letter_ok(c: char) -> bool {
    !c.is_control() && ug_canvas::letter(c) != "VHHHHHV"
}

pub fn clock(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_from_others_leads_to_the_title_after_a_table_has_ended() {
        let mut book = Book { page: Page::Title, ..Book::default() };
        book.go(Page::Others);
        book.go(Page::Table);
        // The table is gone: the list of games comes back, and Escape still leads to the title.
        book.go(Page::Others);
        assert_eq!(book.back(), Some(Page::Title));
        book.go(Page::Table);
        book.go(Page::Title);
        book.go(Page::Others);
        assert_eq!(book.back(), Some(Page::Title));
    }
}
