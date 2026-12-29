//! Do two machines still play the same game? Owner: lane `line`.

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use ug_contract::{Event, Rules, ThingKind, World};

/// Ticks between two quick looks, and between two full ones.
const BRIEF_EVERY: u32 = 40;
const FULL_EVERY: u32 = 400;

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
/// Quick, for every other second: where everybody is and how they are, gold and mana, the Embers. Not all, but a real difference shows
/// here soon. [`ug_sim::print_of`] is the whole truth and slower.
pub fn brief(w: &World) -> u64 {
    let head = [i64::from(w.tick), w.over.map_or(0, |k| i64::from(k.0) + 1), w.rooms.len() as i64];
    let creatures = w.creatures.iter().flat_map(|(id, c)| {
        let at = [i64::from(id.0), i64::from(c.walk.at.x), i64::from(c.walk.at.y)];
        let how = [i64::from(c.body.health), i64::from(c.kind.0), i64::from(c.keeper.0)];
        at.into_iter().chain(how).chain([i64::from(c.level), c.driver as i64, i64::from(c.act_since)])
    });
    let keepers = w.keepers.iter().flat_map(|k| [i64::from(k.stock.gold), i64::from(k.magic.mana), i64::from(k.stock.meals)]);
    let things = w.things.iter().flat_map(|(id, t)| {
        let health = if let ThingKind::Core { health } = t.kind { health } else { 0 };
        [i64::from(id.0), i64::from(t.at.x), i64::from(t.at.y), i64::from(health)]
    });
    fnv(head.into_iter().chain(creatures).chain(keepers).chain(things).flat_map(i64::to_le_bytes))
}
/// The print that is due after this tick, if one is, and whether it is the full one. The last tick of a game always has a full one:
/// no later print would show that the machines ended apart.
pub(crate) fn due(w: &World) -> Option<(u32, u64, bool)> {
    if w.tick.is_multiple_of(FULL_EVERY) || w.over.is_some() {
        Some((w.tick, ug_sim::print_of(w), true))
    } else {
        w.tick.is_multiple_of(BRIEF_EVERY).then(|| (w.tick, brief(w), false))
    }
}
/// One tick of the simulation, shown to whoever watches, its events added to those of the frame.
pub(crate) fn run_tick(w: &mut World, rules: &Rules, see: &mut dyn FnMut(&World, Option<&[Event]>), events: &mut Vec<Event>) {
    see(w, None);
    let news = ug_sim::step(w, rules);
    see(w, Some(&news));
    events.extend(news);
}
/// Of all numbers the simulation goes by.
pub fn of_rules(rules: &Rules) -> u64 {
    fnv(serde_json::to_vec(rules).unwrap_or_default())
}
/// Path of the first part in which two saves differ (`creatures.12.walk.at.x: 5 or 6`), or `None`.
pub fn first_difference(mine: &World, theirs: &World) -> Option<String> {
    let value = |w| serde_json::to_value(w).unwrap_or_default();
    differ(&value(mine), &value(theirs), "")
}
fn differ(a: &Value, b: &Value, path: &str) -> Option<String> {
    if a == b {
        return None;
    }
    let under = |k: &str| if path.is_empty() { k.to_owned() } else { format!("{path}.{k}") };
    let none = Value::Null;
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            // Creatures, things and rooms: by their number, not by their place in the list.
            if let (Some(x), Some(y)) = (rows(x), rows(y)) {
                let ids: BTreeSet<u64> = x.keys().chain(y.keys()).copied().collect();
                let row = ids.into_iter().find_map(|id| {
                    let (a, b) = (x.get(&id).copied().unwrap_or(&none), y.get(&id).copied().unwrap_or(&none));
                    differ(a, b, &under(&id.to_string()))
                });
                if row.is_some() {
                    return row;
                }
            }
            let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            keys.into_iter().find_map(|k| differ(x.get(k).unwrap_or(&none), y.get(k).unwrap_or(&none), &under(k)))
        }
        (Value::Array(x), Value::Array(y)) => {
            (0..x.len().max(y.len())).find_map(|i| differ(x.get(i).unwrap_or(&none), y.get(i).unwrap_or(&none), &under(&i.to_string())))
        }
        _ => {
            let short = |v: &Value| v.to_string().chars().take(60).collect::<String>();
            Some(format!("{path}: {} or {}", short(a), short(b)))
        }
    }
}
/// The rows of a table of the world, by id.
fn rows(o: &Map<String, Value>) -> Option<BTreeMap<u64, &Value>> {
    if o.len() != 2 || !o.contains_key("last") {
        return None;
    }
    o.get("rows")?.as_array()?.iter().map(|r| Some((r.get(0)?.as_u64()?, r.get(1)?))).collect()
}
