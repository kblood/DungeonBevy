//! Foes, blows, shots, clouds, status effects, being down and dying. Answers [`Asks::hurt`] and [`Asks::afflict`].
//!
//! Owner: lane `fight`. Rules in its brief and docs/PLAN.md.
//!
//! `field` who stands where; `mind` what a fighter wants; `moves` how it gets there; `pick` which blow; `blow` what it does;
//! `shot` what flies and lies about; `settle` what all of it does to bodies; `down` being beaten.

#![forbid(unsafe_code)]

mod blow;
mod down;
mod field;
mod heart;
mod mind;
mod moves;
mod pick;
mod settle;
mod shot;

use field::Field;
use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    settle::time(w, rules);
    down::step(w, rules, out);
    wishes(w, rules, out);
    // Everybody decides on the same picture of the field, so the order of the table gives no advantage.
    let field = Field::of(w, rules);
    for me in &field.rows {
        let Some(c) = w.creatures.get(me.id) else { continue };
        if c.fight.blow.is_some() {
            blow::go_on(w, rules, &field, me, out);
        } else if c.driver != Driver::Player {
            mind::think(w, rules, &field, me, out);
        }
    }
    shot::fly(w, rules, &field, out);
    shot::clouds(w, &field);
    let before = out.len();
    settle::settle(w, rules, out);
    heart::rage(w, rules, &field, before, out);
    moves::throw(w);
}

/// What players want to strike with while they look through a creature's eyes; `ug-magic` keeps the wish for as long as the key is held.
fn wishes(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let wishes = |k: &KeeperState| (0..k.magic.persons()).map(|p| (k.magic.eyes_of(p), k.magic.steer_of(p).strike)).collect::<Vec<_>>();
    for wish in w.keepers.iter().flat_map(wishes).collect::<Vec<_>>() {
        if let (Some(id), Some(slot)) = wish
            && w.creatures.get(id).is_some_and(|c| c.driver == Driver::Player)
        {
            strike(w, rules, id, slot, out);
        }
    }
}

/// A blow in the direction `walk.look`, for a creature the player looks through. Says whether it began: not while another one lasts,
/// before its waiting time is over, below its level, or stunned. `step` carries the blow on; the caller holds the feet still for as long
/// as `fight.blow` is there.
pub fn strike(w: &mut World, rules: &Rules, id: CreatureId, slot: Slot, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let row = rules.kind(c.kind).attack(slot);
    let free = c.about() && c.fight.blow.is_none() && c.fight.thrown.is_none() && !c.body.has(Status::Stun);
    if !free || c.level < row.level || c.fight.ready[slot as usize] > tick {
        return false;
    }
    let field = Field::of(w, rules);
    let Some(me) = field.get(id) else { return false };
    let look = c.walk.look;
    let far = me.radius + row.reach.max(ONE / 2);
    let ahead = me.at.toward(Pos { x: me.at.x + look.x, y: me.at.y + look.y }, far);
    // Helps a little: whoever is nearest to the middle of the view is meant.
    let foe = field
        .foes(w, me, far + 2 * ONE)
        .filter(|f| field::within_cone(me.at, ahead, f.at, far + f.radius, f.radius + far / 5) && field::clear(&w.map, me.at, f.at))
        .min_by_key(|f| me.at.dist(f.at) + ahead.dist(f.at))
        .map(|f| Foe::Creature(f.id))
        .or_else(|| field::thing_ahead(w, me, ahead));
    let aim = foe.and_then(|f| field.place(w, f)).map_or(ahead, |p| p.at);
    blow::begin(w, rules, me, slot, foe, aim, out);
    true
}

#[cfg(test)]
mod tests;
