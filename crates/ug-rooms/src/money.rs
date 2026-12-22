//! How much gold there is place for, and wages.

use crate::{household, say};
use ug_contract::*;

/// The warning comes so long before payday.
const WARNING: u32 = secs(60);

/// Core and vaults together.
pub fn capacity(w: &World, rules: &Rules, k: Keeper) -> u32 {
    let core = if w.core(k).is_some() { rules.base.core_gold } else { 0 };
    let tile = rules.room(RoomKind::Vault).per_tile;
    core + w.rooms_of(k, RoomKind::Vault).map(|(_, r)| r.tiles.len() as u32 * tile * u32::from(r.worth) / 1024).sum::<u32>()
}

/// What a creature asks for each payday: a quarter more with each level.
pub fn wage(rules: &Rules, kind: KindId, level: u8) -> u32 {
    let pay = rules.kind(kind).pay;
    pay + pay * u32::from(level.max(1) - 1) / 4
}

pub fn payday(w: &mut World, rules: &Rules, k: Keeper, out: &mut Vec<Event>) {
    let tick = w.tick;
    let at = w.core(k).unwrap_or_default();
    let stock = &mut w.keeper(k).stock;
    if stock.next_payday == 0 {
        stock.next_payday = tick + rules.base.payday;
    }
    if tick + WARNING == stock.next_payday && stock.due > 0 {
        let poor = stock.gold < stock.due + stock.owed;
        say(w, k, at, News::PaydaySoon, out);
        if poor {
            say(w, k, at, News::GoldLow, out);
        }
        return;
    }
    if tick < stock.next_payday {
        return;
    }
    stock.next_payday = tick + rules.base.payday;
    let mut angry = false;
    let mut owed = 0;
    let earners: Vec<CreatureId> = household(w, rules, k).filter(|(_, c)| rules.kind(c.kind).pay > 0).map(|(id, _)| id).collect();
    for id in earners {
        let Some(c) = w.creatures.get_mut(id) else { continue };
        if c.life.owed > 0 {
            c.life.missed = c.life.missed.saturating_add(1);
            w.asks.mood.push((id, Mood::Unpaid));
            angry = true;
        }
        c.life.owed += wage(rules, c.kind, c.level);
        owed += c.life.owed;
    }
    w.keeper(k).stock.owed = owed;
    if owed > 0 {
        out.push(Event::Payday(k, 0, owed));
    }
    if angry {
        say(w, k, at, News::Unpaid, out);
    }
}

/// Whoever has come for its wage and stands in a vault or beside the core gets it.
pub fn pay(w: &mut World, out: &mut Vec<Event>) {
    let come: Vec<(CreatureId, Keeper, Tile)> = w
        .creatures
        .iter()
        .filter(|(_, c)| c.life.owed > 0 && c.life.plan == Plan::FetchPay && c.driver == Driver::Life && !c.gone)
        .map(|(id, c)| (id, c.keeper, c.tile()))
        .collect();
    for (id, k, at) in come {
        let vault = w.room_at(at).is_some_and(|(_, r)| r.owner == k && matches!(r.kind, RoomKind::Vault | RoomKind::Core));
        let core = w.core(k).is_some_and(|c| c.x.abs_diff(at.x).max(c.y.abs_diff(at.y)) <= 2);
        if !vault && !core {
            continue;
        }
        let gold = w.state(k).stock.gold;
        let Some(c) = w.creatures.get_mut(id) else { continue };
        let paid = gold.min(c.life.owed);
        if paid < c.life.owed && c.life.missed > 0 {
            // It has had its share and its grumble; the rest only when there is enough for all of it.
            continue;
        }
        c.life.owed -= paid;
        let full = c.life.owed == 0;
        c.life.missed = u8::from(!full);
        w.asks.mood.push((id, if full { Mood::Paid } else { Mood::Unpaid }));
        w.keeper(k).stock.gold -= paid;
        let owed = &mut w.keeper(k).stock.owed;
        *owed = owed.saturating_sub(paid);
        if !full {
            say(w, k, at, News::Unpaid, out);
        }
    }
}
