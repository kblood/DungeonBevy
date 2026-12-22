//! What the menu knows and which page is open. No engine in here.

use crate::sketch::Sketch;
use std::collections::BTreeMap;
use ug_contract::Difficulty;
use ug_text::Lang;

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

#[derive(Clone, Debug, Default)]
pub struct Book {
    pub page: Page,
    /// The page to which Back leads from options, help and saves.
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
    pub report: Report,
    /// The game under the pause menu.
    pub stand: Slot,
    /// A button that asked "sure?" and waits for the second push.
    pub asked: Option<Act>,
    /// Key of a line at the foot of the page.
    pub note: Option<&'static str>,
}
impl Book {
    pub fn go(&mut self, page: Page) {
        if matches!(self.page, Page::Title | Page::Pause | Page::Result) {
            self.from = self.page;
        }
        self.page = page;
        (self.asked, self.note) = (None, None);
    }
    /// Where Escape leads; `None` when the menu closes or nothing happens.
    pub fn back(&self) -> Option<Page> {
        match self.page {
            Page::New | Page::Load | Page::Save | Page::Options | Page::Help => Some(self.from),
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
            Act::Begin => self.locked(self.level),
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
}

pub fn clock(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
