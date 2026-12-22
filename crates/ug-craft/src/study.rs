//! Research: what is learned, in which order, and how it goes on by itself.

use crate::{Labour, players, points};
use ug_contract::*;

/// Everything that can be learned, in the order of the menu.
pub fn menu() -> impl Iterator<Item = Goods> {
    let rooms = RoomKind::BUILT.into_iter().map(Goods::Room);
    let devices = Device::ALL.into_iter().map(Goods::Device);
    rooms.chain(devices).chain(SpellKind::ALL.into_iter().map(Goods::Spell))
}

/// The cheapest thing not known yet; doors and traps only when there can be a forge to make them.
/// What costs no study is known from the start, or the level itself teaches it.
fn next(craft: &Craft, rules: &Rules) -> Option<Goods> {
    let forge = craft.knows.contains(&Goods::Room(RoomKind::Forge));
    menu()
        .filter(|g| !craft.knows.contains(g) && rules.study(*g) > 0 && (forge || !matches!(g, Goods::Device(_))))
        // What was begun is finished first: the rest counts, not the price.
        .min_by_key(|g| rules.study(*g).saturating_sub(craft.done(*g)))
}

pub fn choose(w: &mut World, by: Keeper, what: Goods) {
    let craft = &mut w.keeper(by).craft;
    if !craft.knows.contains(&what) {
        craft.topic = Some(what);
    }
}

pub fn step(w: &mut World, rules: &Rules, labour: &Labour, out: &mut Vec<Event>) {
    for k in players(w) {
        let craft = &mut w.keeper(k).craft;
        if craft.topic.is_none_or(|t| craft.knows.contains(&t) || rules.study(t) == 0) {
            craft.topic = next(craft, rules);
        }
        let Some(topic) = craft.topic else { continue };
        let new = points(&mut craft.study_rest, labour[usize::from(k.0)]);
        let done = craft.done(topic) + new;
        if done >= rules.study(topic) {
            craft.points.remove(&topic.key());
            craft.knows.insert(topic);
            craft.topic = next(craft, rules);
            out.push(Event::Learned(k, topic));
        } else if new > 0 {
            craft.points.insert(topic.key(), done);
        }
    }
}
