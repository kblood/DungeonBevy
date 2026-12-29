//! Why a click here would come to nothing, or what one ought to know before it: into [`Pointer::say`], and the HUD writes it beside
//! the mouse. Without such words a red preview is a riddle.

use crate::{
    Live, eyes_of,
    plans::{Plans, waits},
    solid,
    tools::{Drag, Task, aim, devices, rectangle, within},
};
use bevy::prelude::*;
use ug_contract::{CreatureId, Device, Goods, Ground, RoomKind, SpellKind, Tile, Why};
use ug_view::{Game, Pointer, Tool};

/// Key of a text, and whether nothing would come of the click.
type Say = Option<(&'static str, bool)>;

pub(crate) fn say(game: Res<Game>, live: Res<Live>, tool: Res<Tool>, drag: Res<Drag>, plans: Res<Plans>, mut pointer: ResMut<Pointer>) {
    let at = if drag.going() { Some(drag.to) } else { pointer.tile.filter(|_| !pointer.on_panel) };
    let new = at.filter(|_| live.on && eyes_of(&game).is_none()).and_then(|to| {
        let from = if drag.going() { drag.from } else { to };
        let planned = matches!(*tool, Tool::Hand | Tool::Sell) && !drag.going() && pointer.creature.is_none() && plans.at(&game, to);
        if planned { know("say.planned") } else { words(&game, *tool, drag.task, from, to, pointer.creature) }
    });
    if pointer.say != new {
        pointer.say = new;
    }
}

fn no(key: &'static str) -> Say {
    Some((key, true))
}
fn know(key: &'static str) -> Say {
    Some((key, false))
}
fn because(why: Why) -> Say {
    no(match why {
        Why::NotYours => "why.NotYours",
        Why::NoGold => "why.NoGold",
        Why::NoMana => "why.NoMana",
        Why::NotKnown => "why.NotKnown",
        Why::NotThere => "why.NotThere",
        Why::HandFull => "why.HandFull",
        Why::TooSoon => "why.TooSoon",
    })
}

fn words(game: &Game, tool: Tool, task: Option<Task>, from: Tile, to: Tile, whom: Option<CreatureId>) -> Say {
    let (w, me) = (&game.sim, game.me);
    match tool {
        Tool::Hand if task.is_some() => None,
        Tool::Hand => {
            let magic = &game.mine().magic;
            let full = !magic.hand.is_empty() || magic.hand_gold > 0;
            if whom.is_some() {
                None
            } else if solid(game, to) {
                let cell = &w.map[to];
                match cell.ground {
                    _ if ug_land::markable(w, me, to) || !game.sees(to) => None,
                    Ground::Wall => know("say.wall"),
                    _ => know("say.rock"),
                }
            } else if full && w.company.friends(me, w.map[to].owner) && w.map[to].owner != me
                && matches!(w.map[to].ground, Ground::Land | Ground::Bridge)
            {
                know("say.gift")
            } else {
                (full && !ug_magic::may_drop(w, me, to)).then_some(("say.drop", true))
            }
        }
        Tool::Build(room) => {
            if !game.mine().knows(Goods::Room(room)) {
                return because(Why::NotKnown);
            }
            let (fit, cost) = ug_rooms::plan(w, &game.rules, me, room, from, to);
            let gold = game.mine().stock.gold;
            let later = rectangle(from, to).any(|t| waits(game, t, false));
            if fit.is_empty() && later {
                know("say.later")
            } else if fit.is_empty() {
                floor(game, to, true).or(no("say.taken"))
            } else if gold < cost / fit.len() as u32 {
                because(Why::NoGold)
            } else if gold < cost {
                no("say.part")
            } else {
                let narrow = from.x.abs_diff(to.x).min(from.y.abs_diff(to.y)) < 2;
                // One that grows on to a room of its kind may be narrow.
                let grows = || fit.iter().any(|t| w.map.sides(*t).any(|s| w.room_at(s).is_some_and(|(_, r)| r.kind == room && r.owner == me)));
                (narrow && !grows()).then_some(("say.small", false))
            }
        }
        Tool::Place(what) => match ug_craft::fits(w, &game.rules, me, what, to) {
            Ok(()) => w.rooms_of(me, RoomKind::Forge).next().is_none().then_some(("say.noforge", false)),
            Err(Why::NotThere | Why::NotYours) => floor(game, to, !matches!(what, Device::Trap(_))).or_else(|| {
                if devices(w, me, to, to).next().is_none() && matches!(what, Device::Door(_)) { no("say.frame") } else { no("say.taken") }
            }),
            Err(why) => because(why),
        },
        Tool::Cast(spell) => match aim(game, spell, to, whom) {
            Ok(_) => None,
            Err(Why::NotThere | Why::NotYours) => match spell {
                SpellKind::Spark => know("say.foe"),
                SpellKind::Mend if whom.is_some_and(|id| w.creatures.get(id).is_some_and(|c| c.keeper == me)) => no("say.well"),
                SpellKind::Mend | SpellKind::Hurry | SpellKind::Ward | SpellKind::Possess => know("say.own"),
                _ => no("say.floor"),
            },
            // It has just been cast: nothing went wrong.
            Err(Why::TooSoon) => know("why.TooSoon"),
            Err(why) => because(why),
        },
        Tool::Flag => (solid(game, to) || w.map[to].ground == Ground::Lava).then_some(("say.floor", true)),
        Tool::Sell => {
            let room = w.rooms.iter().any(|(_, r)| r.owner == me && r.tiles.iter().any(|t| within(*t, from, to)));
            (!room && devices(w, me, from, to).next().is_none()).then_some(("say.sell", false))
        }
    }
}

/// What is wrong with a tile as a place for a room, door or trap. `claimed`: bare floor will not do.
fn floor(game: &Game, t: Tile, claimed: bool) -> Say {
    let (w, me) = (&game.sim, game.me);
    let cell = &w.map[t];
    if !game.sees(t) {
        no("say.dark")
    } else if !cell.ground.open() {
        no("say.solid")
    } else if w.room_at(t).is_some() {
        no("say.room")
    } else if matches!(cell.ground, Ground::Path) && claimed {
        no("say.bare")
    } else if cell.owner != me && cell.ground == Ground::Land {
        because(Why::NotYours)
    } else if matches!(cell.ground, Ground::Water | Ground::Lava | Ground::Bridge) {
        because(Why::NotThere)
    } else {
        None
    }
}
