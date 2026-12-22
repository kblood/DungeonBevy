//! Mana, spells, the hand, the flag, and looking through a creature's eyes.
//!
//! Owner: lane `magic`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

/// Orders PickUp to Steer. Writes hands, flags and mana; moves the creature a player steers.
pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Whether this spell may be cast there now. For the preview, too.
pub fn allowed(w: &World, rules: &Rules, by: Keeper, spell: SpellKind, at: Tile, whom: Option<CreatureId>) -> Result<(), Why> {
    let state = w.state(by);
    let _ = (at, whom);
    match () {
        _ if !state.knows(Goods::Spell(spell)) => Err(Why::NotKnown),
        _ if state.magic.mana < rules.spell(spell).mana * 10 => Err(Why::NoMana),
        _ if state.magic.ready.get(&spell).is_some_and(|t| *t > w.tick) => Err(Why::TooSoon),
        _ => Ok(()),
    }
}
/// What the next worker costs this keeper.
pub fn worker_price(w: &World, rules: &Rules, by: Keeper) -> u32 {
    let have = w.creatures.iter().filter(|(_, c)| c.keeper == by && rules.kind(c.kind).worker).count() as u32;
    rules.base.worker_cost + rules.base.worker_more * have.saturating_sub(rules.base.free_workers.into())
}
