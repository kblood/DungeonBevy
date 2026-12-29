//! Mining, looking for things, the way to the gate and to the neighbour.

use crate::{field::carve, note, view::View};
use ug_contract::*;

/// Marks as much gold as its workers can dig, the nearest first.
pub fn gold(w: &mut World, mind: &mut Rival, v: &View) {
    let stock = &w.state(v.me).stock;
    let room = stock.room_for_gold.saturating_sub(stock.gold);
    if stock.room_for_gold > 0 && room < 200 {
        return;
    }
    let most = (v.workers * (10 + u32::from(mind.skill) / 100) / 10).clamp(2, 14) as usize;
    let who = Traveller { keeper: v.me, fireproof: false, breaks: false };
    for (i, (cost, t)) in v.gold.iter().copied().take(most).enumerate() {
        if !w.map[t].marked.has(v.me) {
            note(mind, w.tick, format!("gold at {},{} for {cost}", t.x, t.y));
            w.send(v.me, Order::Mark { from: t, to: t, on: true });
        }
        // Only the ways to the first ones: the others mostly lie behind them.
        if i < 3 && !w.links.beside(&w.map, who, v.core, t) {
            carve(w, v.me, &v.field, t, 8);
        }
    }
}

pub fn joined(w: &World, v: &View, to: Tile, breaks: bool) -> bool {
    w.links.joined(&w.map, Traveller { keeper: v.me, fireproof: false, breaks }, v.core, to)
}

/// The long tunnels: to the gate, into the dark, to the neighbour. One after another.
pub fn ways(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    if v.workers == 0 {
        return;
    }
    if let Some(gate) = v.gate.filter(|_| v.my_gate.is_none())
        && !joined(w, v, gate, false)
        && carve(w, v.me, &v.field, gate, 10)
    {
        note(mind, w.tick, "a way to the gate, so that somebody comes");
    }
    let housed = [RoomKind::Vault, RoomKind::Den, RoomKind::Larder].iter().all(|k| w.rooms_of(v.me, *k).next().is_some());
    let reason = match () {
        // Gems never end, and four tiles of gold keep the workers busy for a while.
        _ if v.gold.len() < 4 => "looks for gold",
        _ if v.gate.is_none() && v.my_gate.is_none() => "looks for a gate",
        _ if v.foe_core.is_none() && housed && has_rival(w, v.me) => "looks for the neighbour",
        _ => {
            mind.scout_since = 0;
            return;
        }
    };
    let spots = lookouts(w, v.core);
    let late = mind.scout_since != 0 && w.tick > mind.scout_since + secs(100);
    for more in u8::from(late)..=spots.len() as u8 {
        let nr = (mind.scout.wrapping_add(more)) % spots.len().max(1) as u8;
        let Some(at) = spots.get(usize::from(nr)).copied() else { return };
        // Known already, or not to be had.
        if w.map[at].seen.has(v.me) || v.field.to(&w.map, at).is_none() {
            continue;
        }
        if nr != mind.scout || mind.scout_since == 0 || late {
            (mind.scout, mind.scout_since) = (nr, w.tick);
            note(mind, w.tick, format!("{reason} towards {},{}", at.x, at.y));
        }
        let reveal = SpellKind::Reveal;
        if w.state(v.me).magic.mana >= rules.spell(reveal).mana * 25 && ug_magic::allowed(w, rules, v.me, reveal, at, None).is_ok() {
            w.send(v.me, Order::Cast { spell: reveal, at, whom: None });
        }
        carve(w, v.me, &v.field, at, 6);
        return;
    }
}

pub fn has_rival(w: &World, me: Keeper) -> bool {
    (0..HEROES.0).any(|k| w.foes(me, Keeper(k)) && w.state(Keeper(k)).plays)
}

/// Where a person would look: the middle first, then round about, then the corner across. The same list every time.
fn lookouts(w: &World, core: Tile) -> Vec<Tile> {
    let (wide, high) = (i32::from(w.map.w), i32::from(w.map.h));
    let (x, y) = (i32::from(core.x), i32::from(core.y));
    let inside = |x: i32, y: i32| Tile::new(x.clamp(2, (wide - 3).max(2)) as u8, y.clamp(2, (high - 3).max(2)) as u8);
    let middle = inside(wide / 2, high / 2);
    let mut out = vec![middle];
    for far in [8, 15] {
        let mut ring: Vec<Tile> = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)]
            .into_iter()
            .map(|(dx, dy)| inside(x + dx * far, y + dy * far))
            .collect();
        ring.sort_by_key(|t| (t.far(middle), *t));
        out.extend(ring);
    }
    out.extend([inside(wide - 1 - x, high - 1 - y), inside(wide - 1 - x, y), inside(x, high - 1 - y)]);
    out
}
