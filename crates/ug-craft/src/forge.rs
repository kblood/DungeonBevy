//! The forge: points of the anvil go into blueprints, the oldest first, and then into empty traps.

use crate::{Labour, players, points};
use ug_contract::*;

/// Hundredths of a point a second that any forge gives without a smith, so that a paid blueprint is always finished one day.
const EMBERS: u32 = 20;
/// All shots of a trap together cost this part of its own price in points.
const REFILL: u32 = 2;

pub fn step(w: &mut World, rules: &Rules, labour: &Labour) {
    for k in players(w) {
        let job = job(w, rules, k);
        w.keeper(k).craft.job = job;
        let Some(job) = job else { continue };
        if !w.rooms_of(k, RoomKind::Forge).any(|(_, r)| !r.spots.is_empty()) {
            continue;
        }
        let craft = &mut w.keeper(k).craft;
        let new = points(&mut craft.forge_rest, labour[usize::from(k.0)] + EMBERS);
        if new == 0 {
            continue;
        }
        let shot = match w.things.get_mut(job).map(|t| &mut t.kind) {
            Some(ThingKind::Blueprint { left, .. }) => {
                *left = left.saturating_sub(new);
                continue;
            }
            Some(ThingKind::Trap { kind, shots, .. }) => {
                let row = rules.device(Device::Trap(*kind));
                // Chance instead of a counter for each trap: on average a shot costs its price.
                let price = (row.craft / (REFILL * u32::from(row.shots.max(1)))).max(1);
                Some((shots, new * 1000 / price))
            }
            _ => None,
        };
        let Some((_, chance)) = shot else { continue };
        if w.dice(Stream::Craft, job.0).chance(chance)
            && let Some(ThingKind::Trap { shots, .. }) = w.things.get_mut(job).map(|t| &mut t.kind)
        {
            *shots = shots.saturating_add(1);
        }
    }
}

/// The oldest blueprint that needs work, or else the trap with the smallest part of its shots.
fn job(w: &World, rules: &Rules, k: Keeper) -> Option<ThingId> {
    let mine = || w.things.iter().filter(|(_, t)| t.owner == k && !t.gone);
    let draft = mine().find(|(_, t)| matches!(t.kind, ThingKind::Blueprint { left: 1.., .. }));
    let empty = || {
        mine()
            .filter_map(|(id, t)| match t.kind {
                ThingKind::Trap { kind, shots, .. } => {
                    let full = rules.device(Device::Trap(kind)).shots;
                    (shots < full).then(|| (u32::from(shots) * 1000 / u32::from(full), id))
                }
                _ => None,
            })
            .min()
            .map(|(_, id)| id)
    };
    draft.map(|(id, _)| id).or_else(empty)
}
