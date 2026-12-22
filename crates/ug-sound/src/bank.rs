//! Every sound of the game in one table, and how it is made.

use crate::{dsp::*, effects as e, music, voices};
use voices::Throat;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Pick,
    Mine,
    Crumble,
    Tile,
    Chime,
    Coins,
    Payday,
    Hammer,
    Anvil,
    Page,
    Creak,
    Splinter,
    Bars,
    Spring,
    Gong,
    Hiss,
    Rumble,
    Swing,
    Heave,
    Thud,
    Clang,
    Fire,
    Frost,
    Splat,
    Zap,
    Dusk,
    Holy,
    Blast,
    Bow,
    Cast,
    Heal,
    LevelUp,
    Learned,
    Turned,
    Escaped,
    Built,
    Horn,
    Alarm,
    Heart,
    Won,
    Lost,
    Bones,
    Drip,
    Giggle,
    Lift,
    Drop,
    Click,
    Hover,
    Open,
    Close,
    Refused,
    Say(Throat),
    // Music.
    Bell,
    Pluck,
    Bed,
    Tension,
}

/// Buttons first: they are wanted at once. Music, which takes longest, last.
const ROWS: [(Cue, u32, fn(u32) -> Wave); 51] = [
    (Cue::Click, 1, e::click),
    (Cue::Hover, 1, e::hover),
    (Cue::Open, 1, e::open),
    (Cue::Close, 1, e::close),
    (Cue::Refused, 1, e::refused),
    (Cue::Heart, 1, e::heart),
    (Cue::Pick, 4, e::pick),
    (Cue::Mine, 4, e::mine),
    (Cue::Crumble, 3, e::crumble),
    (Cue::Tile, 3, e::lay_stone),
    (Cue::Chime, 4, e::chime),
    (Cue::Coins, 4, e::coins),
    (Cue::Payday, 1, e::payday),
    (Cue::Hammer, 3, e::hammer),
    (Cue::Anvil, 3, e::anvil),
    (Cue::Page, 3, e::page),
    (Cue::Creak, 3, e::creak),
    (Cue::Splinter, 2, e::splinter),
    (Cue::Bars, 1, e::bars),
    (Cue::Spring, 2, e::spring),
    (Cue::Gong, 1, e::gong),
    (Cue::Hiss, 2, e::hiss),
    (Cue::Rumble, 2, e::rumble),
    (Cue::Swing, 4, e::swing),
    (Cue::Heave, 3, e::heave),
    (Cue::Thud, 4, e::thud),
    (Cue::Clang, 3, e::clang),
    (Cue::Fire, 3, e::fire),
    (Cue::Frost, 3, e::frost),
    (Cue::Splat, 3, e::splat),
    (Cue::Zap, 3, e::zap),
    (Cue::Dusk, 2, e::dusk),
    (Cue::Holy, 2, e::holy),
    (Cue::Blast, 2, e::blast),
    (Cue::Bow, 3, e::bow),
    (Cue::Cast, 2, e::cast),
    (Cue::Heal, 1, e::heal),
    (Cue::LevelUp, 1, e::level_up),
    (Cue::Learned, 1, e::learned),
    (Cue::Turned, 1, e::turned),
    (Cue::Escaped, 1, e::escaped),
    (Cue::Built, 1, e::built),
    (Cue::Horn, 1, e::horn),
    (Cue::Alarm, 1, e::alarm),
    (Cue::Won, 1, e::won),
    (Cue::Lost, 1, e::lost),
    (Cue::Bones, 3, e::bones),
    (Cue::Drip, 3, e::drip),
    (Cue::Giggle, 4, voices::giggle),
    (Cue::Lift, 1, e::lift),
    (Cue::Drop, 2, e::drop),
];

/// Makes all sounds one after another and hands each over as a WAV file, until nobody wants them any more.
pub fn make_all(mut give: impl FnMut(Cue, Vec<u8>) -> bool) {
    for (cue, takes, make) in ROWS {
        for take in 0..takes {
            if !give(cue, wav(&even(make(take), RATE), RATE)) {
                return;
            }
        }
    }
    for throat in Throat::ALL {
        for take in 0..4 {
            if !give(Cue::Say(throat), wav(&even(voices::voice(throat, take), RATE), RATE)) {
                return;
            }
        }
    }
    let _ = give(Cue::Bell, wav(&music::bell(), MUSIC))
        && give(Cue::Pluck, wav(&music::pluck(), MUSIC))
        && give(Cue::Bed, wav(&music::bed(), MUSIC))
        && give(Cue::Tension, wav(&music::tension(), MUSIC));
}

impl Cue {
    /// Heard all day long.
    pub fn is_work(self) -> bool {
        matches!(self, Cue::Pick | Cue::Mine | Cue::Tile | Cue::Hammer | Cue::Anvil | Cue::Page)
    }
    /// Seconds until the same may be heard again, and how many of it at a time.
    pub fn limits(self) -> (f64, usize) {
        match self {
            Cue::Pick | Cue::Mine | Cue::Tile | Cue::Hammer | Cue::Anvil | Cue::Page => (0.13, 2),
            Cue::Swing | Cue::Heave | Cue::Bow | Cue::Zap => (0.07, 3),
            Cue::Thud | Cue::Clang | Cue::Fire | Cue::Frost | Cue::Splat => (0.05, 4),
            Cue::Say(_) => (0.12, 3),
            Cue::Chime => (0.18, 2),
            Cue::Coins | Cue::Crumble | Cue::Bones | Cue::Creak => (0.12, 3),
            Cue::Hover => (0.04, 2),
            Cue::Click | Cue::Open | Cue::Close => (0.03, 3),
            Cue::Refused => (0.35, 1),
            Cue::Horn | Cue::Alarm | Cue::Gong => (3.0, 1),
            Cue::Payday | Cue::Won | Cue::Lost | Cue::Escaped => (1.0, 1),
            Cue::Bell | Cue::Pluck => (0.0, 6),
            _ => (0.12, 2),
        }
    }
}
