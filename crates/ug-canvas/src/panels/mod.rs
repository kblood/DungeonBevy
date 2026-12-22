//! The boards of the HUD. Each is plain data that somebody fills in (`A` is whatever a click shall mean to him) and draws itself
//! on a [`crate::Sheet`]. Drawing it again is only needed when the data has changed.

mod bar;
mod card;
mod cells;
mod crowd;
mod news;
mod plot;
mod top;

pub use bar::Bar;
pub use card::{Card, Line, Need};
pub use cells::{Cells, Prisoner};
pub use crowd::{Crowd, Kind};
pub use news::{Banner, Bubble, Guide, NewsList, Note, Report, Tasks};
pub use plot::Plot;
pub use top::{Gauge, Top, Town};

use crate::{Area, Sheet, Tip, skin};

/// A button.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice<A> {
    pub icon: String,
    /// Written on it, for tabs and wide buttons.
    pub label: String,
    /// Price, and in which colour.
    pub price: String,
    pub price_ink: crate::Ink,
    pub key: String,
    pub on: bool,
    /// Can't be used now, whatever the reason.
    pub off: bool,
    /// Not known yet: grey, with how far the study has come in thousandths.
    pub unknown: Option<i32>,
    /// The study works on it.
    pub topic: bool,
    /// Shines: this is what the next task wants.
    pub calls: bool,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}
impl<A> Default for Choice<A> {
    fn default() -> Self {
        Choice {
            icon: String::new(),
            label: String::new(),
            price: String::new(),
            price_ink: skin::GOLD,
            key: String::new(),
            on: false,
            off: false,
            unknown: None,
            topic: false,
            calls: false,
            act: None,
            alt: None,
            tip: Tip::default(),
        }
    }
}
impl<A: Clone> Choice<A> {
    /// Notes the area and says how to draw it.
    fn state(&self, s: &mut Sheet<A>, a: Area) -> skin::State {
        let lit = s.hit(a, self.act.clone(), self.alt.clone(), self.tip.clone());
        match () {
            _ if self.on => skin::State::On,
            _ if self.off || self.unknown.is_some() => skin::State::Off,
            _ if lit => skin::State::Lit,
            _ => skin::State::Idle,
        }
    }
    /// A square with only the icon.
    fn small(&self, s: &mut Sheet<A>, a: Area) {
        let state = self.state(s, a);
        let c = &mut s.canvas;
        skin::plate(c, a, state);
        if a.w >= 24 {
            skin::put(c, a.x + (a.w - 20) / 2, a.y + (a.h - 20) / 2, &self.icon);
        } else {
            skin::put_small(c, a.x + (a.w - 10) / 2, a.y + (a.h - 10) / 2, &self.icon);
        }
    }
}
