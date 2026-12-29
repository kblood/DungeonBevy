//! A guest's side of the table. Owner: lane `line`.

use crate::{link::*, table::*, words::*};
use std::time::Duration;
use ug_contract::{Order, Rules, World};

pub(crate) struct Guest {
    link: Box<dyn Link>,
}
impl Guest {
    pub fn new(link: Box<dyn Link>, _program: &str, _name: &str, _pass: u64) -> Guest {
        Guest { link }
    }
    pub fn frame(&mut self, now: Duration, _world: &mut World, _rules: &Rules) -> Frame {
        self.link.pump(now);
        Frame::default()
    }
    pub fn order(&mut self, _order: Order) {}
    pub fn under_way(&self) -> &[Order] {
        &[]
    }
    pub fn wish(&mut self, _wish: Wish) {}
    pub fn room(&self) -> Option<&Room> {
        None
    }
    pub fn seat(&self) -> Option<u8> {
        None
    }
    pub fn phase(&self) -> Phase {
        Phase::Knocking
    }
    pub fn traffic(&self) -> Traffic {
        self.link.traffic()
    }
    pub fn leave(&mut self) {}
}
