//! One sentence about what the mouse rests on in the world.

use super::Make;
use ug_canvas::Tip;
use ug_contract::{Device, Ground, HEROES, Keeper, Room, RoomKind, ThingId, ThingKind, Tile};

/// A room of this worth (256 to 1024) or less is badly built: about 60 percent.
const POOR: u16 = 614;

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
            ThingKind::Door { kind, .. } => Some(self.owned(self.tip(&device(Device::Door(kind))), t.owner)),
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
        thing
            .or_else(|| game.sim.room_at(at).map(|(_, r)| self.room(r)))
            .or_else(|| self.floor(at))
    }
    /// Another person's ground names them, and says friend or foe. Nobody's and my own have no words.
    fn floor(&self, at: Tile) -> Option<Tip> {
        let cell = &self.game.map()[at];
        if cell.ground != Ground::Land {
            return None;
        }
        self.stance(cell.owner).map(|words| Tip::new(words, ""))
    }
    /// "Name, a friend" or "Name, a foe" for somebody else's keeper at the table. None for me, the heroes and the computer.
    fn stance(&self, owner: Keeper) -> Option<String> {
        let game = self.game;
        if owner == game.me || owner >= HEROES {
            return None;
        }
        let who = crate::log::keeper_name(game, owner)?;
        let key = if game.sim.company.friends(game.me, owner) { "card.friend" } else { "card.foe" };
        Some(self.with(key, &[("name", &who)]))
    }
    /// The same tip, with the words of whose it is in the foot.
    fn owned(&self, tip: Tip, owner: Keeper) -> Tip {
        match self.stance(owner) {
            Some(words) => Tip { foot: words, ..tip },
            None => tip,
        }
    }
    /// What it is for, and how well it does that: so one sees what to enlarge.
    fn room(&self, r: &Room) -> Tip {
        let (game, stock) = (self.game, &self.game.mine().stock);
        let tip = self.tip(&ug_text::key("room", r.kind));
        if r.owner != game.me {
            return self.owned(tip, r.owner);
        }
        if matches!(r.kind, RoomKind::Core | RoomKind::Gate) {
            return tip;
        }
        let of = |key: &str, a: usize, b: usize| self.with(key, &[("a", &a.to_string()), ("b", &b.to_string())]);
        let folk = || game.sim.creatures.iter().map(|(_, c)| c).filter(|c| !c.gone);
        let within = |t: Option<Tile>| t.is_some_and(|t| r.spots.binary_search(&t).is_ok());
        let more = match r.kind {
            RoomKind::Den => of("room.beds", folk().filter(|c| within(c.life.bed)).count(), r.spots.len()),
            RoomKind::Larder => {
                let food = |t: &ug_contract::Thing| t.kind == ThingKind::Food && !t.gone && r.tiles.binary_search(&t.at.tile()).is_ok();
                self.count("room.meals", game.sim.things.iter().filter(|(_, t)| food(t)).count())
            }
            RoomKind::Vault => of("room.gold", stock.gold as usize, stock.room_for_gold as usize),
            RoomKind::Cells => {
                let n = folk().filter(|c| c.captive.is_some_and(|p| p.of == game.me)).count();
                let free = game.mine().jail.places_free.to_string();
                self.with(if n == 1 { "cells.count.one" } else { "cells.count" }, &[("n", &n.to_string()), ("m", &free)])
            }
            RoomKind::DrillYard
            | RoomKind::Study
            | RoomKind::Forge
            | RoomKind::GuardPost
            | RoomKind::Shrine
            | RoomKind::Pool
            | RoomKind::Parlour => of("room.places", folk().filter(|c| within(c.spot)).count(), r.spots.len()),
            _ => String::new(),
        };
        let size = of("room.size", r.tiles.len(), usize::from(r.worth) * 100 / 1024);
        let warn = if r.worth <= POOR { self.text("room.poor") } else { String::new() };
        Tip { foot: format!("{size}\n{more}"), warn, ..tip }
    }
}
