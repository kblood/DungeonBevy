//! One sentence about what the mouse rests on in the world.

use super::Make;
use ug_canvas::Tip;
use ug_contract::{Device, ThingId, ThingKind, Tile};

impl Make<'_> {
    pub fn place(&self, at: Tile, thing: Option<ThingId>) -> Option<Tip> {
        let game = self.game;
        if !game.sees(at) {
            return None;
        }
        let device = |d: Device| match d {
            Device::Door(k) => ug_text::key("door", k),
            Device::Trap(k) => ug_text::key("trap", k),
        };
        let thing = thing.and_then(|id| game.sim.things.get(id)).and_then(|t| match t.kind {
            ThingKind::Door { kind, .. } => Some(self.tip(&device(Device::Door(kind)))),
            ThingKind::Trap { kind, shots, .. } => {
                let row = game.rules.device(Device::Trap(kind));
                Some(Tip { foot: format!("{shots}/{}", row.shots), ..self.tip(&device(Device::Trap(kind))) })
            }
            ThingKind::Blueprint { what, left, .. } => {
                let all = game.rules.device(what).craft.max(1);
                let done = all.saturating_sub(left) * 100 / all;
                Some(Tip { foot: self.count("cells.progress", done), ..self.tip(&device(what)) })
            }
            _ => None,
        });
        thing.or_else(|| game.sim.room_at(at).map(|(_, r)| self.tip(&ug_text::key("room", r.kind))))
    }
}
