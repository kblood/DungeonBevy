//! Gold in the sack, on the floor and on its way to the vault.

use ug_contract::*;

/// One heap holds no more.
const HEAP: u16 = 60_000;
/// The same news not more often than this.
const NEWS_APART: u32 = secs(30);

/// How much the core and the vaults still take.
pub fn room(w: &World, k: Keeper) -> u32 {
    let stock = &w.state(k).stock;
    stock.room_for_gold.saturating_sub(stock.gold)
}
/// Whether gold can be handed in here: in a vault, or round the core.
pub fn takes(w: &World, k: Keeper, t: Tile) -> bool {
    w.core(k).is_some_and(|c| c != t && c.x.abs_diff(t.x) <= 1 && c.y.abs_diff(t.y) <= 1)
        || w.room_at(t).is_some_and(|(_, r)| r.owner == k && r.kind == RoomKind::Vault)
}
/// Where this worker brings its gold.
pub fn nearest(w: &World, rules: &Rules, id: CreatureId) -> Option<Tile> {
    let c = w.creatures.get(id)?;
    let who = c.traveller(rules);
    let way = search(&w.map, who, c.tile(), u32::MAX / 2, |_| 0, |t, _| takes(w, c.keeper, t))?;
    let end = *way.tiles.last()?;
    // Not all to the first tile of the vault.
    let other = w
        .room_at(end)
        .filter(|(_, r)| r.kind == RoomKind::Vault)
        .and_then(|(_, r)| r.tiles.get(id.0 as usize % r.tiles.len().max(1)))
        .copied()
        .filter(|t| w.links.joined(&w.map, who, c.tile(), *t));
    Some(other.unwrap_or(end))
}

/// Lets gold fall; joins a heap that lies there already.
pub fn spill(w: &mut World, at: Pos, gold: u16) -> Option<ThingId> {
    if gold == 0 {
        return None;
    }
    let tile = at.tile();
    let heap = w.things.iter_mut().find_map(|(id, t)| match &mut t.kind {
        ThingKind::Gold(n) if !t.gone && t.at.tile() == tile && *n <= HEAP - gold.min(HEAP) => Some((id, n)),
        _ => None,
    });
    if let Some((id, n)) = heap {
        *n += gold;
        return Some(id);
    }
    Some(w.add_thing(ThingKind::Gold(gold), at, NOBODY))
}
/// The sack is full and nobody takes it.
pub fn throw_down(w: &mut World, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let (at, gold) = (c.walk.at, std::mem::take(&mut c.work.gold));
    if let Some(heap) = spill(w, at, gold)
        && let Some(c) = w.creatures.get_mut(id)
    {
        crate::avoid(&mut c.work, Task::Haul(heap), tick + NEWS_APART);
    }
    complain(w, id, out);
}
pub fn hand_in(w: &mut World, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get_mut(id) else { return };
    let (at, k, gold) = (c.walk.at, c.keeper, std::mem::take(&mut c.work.gold));
    let rest = w.keeper(k).earn(u32::from(gold)) as u16;
    if gold > rest {
        out.push(Event::GoldBanked(k, gold - rest, at.tile()));
    }
    if rest > 0 {
        spill(w, at, rest);
        complain(w, id, out);
    }
}
fn complain(w: &mut World, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let (k, at) = (c.keeper, c.tile());
    // Each worker remembers its own complaint; the latest one of the household counts.
    let last = w.creatures.iter().filter(|(_, c)| c.keeper == k).map(|(_, c)| c.work.told_at).max().unwrap_or(0);
    if last == 0 || tick >= last + NEWS_APART {
        out.push(Event::Alarm(k, at, News::NowhereForGold));
        if let Some(c) = w.creatures.get_mut(id) {
            c.work.told_at = tick;
        }
    }
}
