//! The host's side of the table. Owner: lane `line`.

use crate::{link::*, table::*, words::*};
use std::time::Duration;
use ug_contract::{Order, Rules, World};

pub(crate) struct Host {
    link: Box<dyn Link>,
    room: Room,
}
impl Host {
    pub fn new(link: Box<dyn Link>, _program: &str, room: Room, _world: Option<World>) -> Host {
        Host { link, room }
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
    pub fn room(&self) -> &Room {
        &self.room
    }
    pub fn seat(&self) -> Option<u8> {
        Some(0)
    }
    pub fn phase(&self) -> Phase {
        Phase::Waiting
    }
    pub fn traffic(&self) -> Traffic {
        self.link.traffic()
    }
    pub fn leave(&mut self) {}
}
