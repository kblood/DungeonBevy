//! Fills the boards with what the game says. Reads only.

mod bar;
mod card;
mod lists;
mod thought;
mod top;
mod world;

pub(crate) use lists::activity;

use crate::{clicks::Do, desk::Desk};
use std::fmt::Debug;
use ug_canvas::Tip;
use ug_contract::{Creature, Order};
use ug_text::{Lang, name};
use ug_view::{Game, Tool};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Rooms,
    Magic,
    Devices,
    Creatures,
    Cells,
}
impl Tab {
    const ALL: [Tab; 5] = [Tab::Rooms, Tab::Magic, Tab::Devices, Tab::Creatures, Tab::Cells];
    /// Where a tool is found. Hand and hammer are beside the map.
    pub fn of(tool: Tool) -> Option<Tab> {
        match tool {
            Tool::Build(_) => Some(Tab::Rooms),
            Tool::Cast(_) => Some(Tab::Magic),
            Tool::Place(_) => Some(Tab::Devices),
            Tool::Hand | Tool::Sell | Tool::Flag => None,
        }
    }
    /// The digits choose from the group of the tool in hand (`ug_control::group_of`); only that tab shows them.
    fn has_digits(self, tool: Tool) -> bool {
        let group = match tool {
            Tool::Flag => Tab::Magic,
            _ => Tab::of(tool).unwrap_or(Tab::Rooms),
        };
        self == group
    }
}

pub(crate) struct Make<'a> {
    pub game: &'a Game,
    pub desk: &'a Desk,
    pub lang: Lang,
    pub tool: Tool,
    pub town: bool,
    pub now: f32,
    /// Dots of the screen.
    pub w: i32,
    pub h: i32,
}
impl Make<'_> {
    fn text(&self, key: &str) -> String {
        ug_text::text(self.lang, key)
    }
    fn with(&self, key: &str, put: &[(&str, &str)]) -> String {
        ug_text::with(self.lang, key, put)
    }
    /// One number put in for `{n}`.
    fn count(&self, key: &str, n: impl ToString) -> String {
        self.with(key, &[("n", &n.to_string())])
    }
    /// Name and explanation under one key.
    fn tip(&self, key: &str) -> Tip {
        Tip::new(self.text(key), self.text(&format!("{key}.about")))
    }
    fn key(&self, group: &str, what: impl Debug) -> String {
        self.text(&ug_text::key(group, what))
    }
    fn name(&self, c: &Creature) -> String {
        name(&self.game.rules.kind(c.kind).id, c.seed, self.lang)
    }
    /// Orders are carried out in the next tick, and time may stand still: so what is ordered counts as done here.
    fn ordered<T>(&self, wanted: impl Fn(&Order) -> Option<T>) -> Option<T> {
        self.game.sim.queue.iter().rev().filter(|c| c.by == self.game.me).find_map(|c| wanted(&c.order))
    }
}

/// Seconds as 3:07.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
fn thousandths(part: u32, of: u32) -> i32 {
    (u64::from(part) * 1000 / u64::from(of.max(1))).min(1000) as i32
}
/// A small square button.
fn small(icon: &str, act: Option<Do>, on: bool, tip: Tip) -> ug_canvas::Choice<Do> {
    ug_canvas::Choice { icon: icon.into(), act, on, tip, ..ug_canvas::Choice::default() }
}
