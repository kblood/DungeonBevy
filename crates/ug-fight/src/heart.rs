//! What a fight does to them: rage over a fallen friend, panic among too many foes, a hand for a hurt friend, and the way round
//! when friends stand in the way.

use crate::field::{Field, Fighter};
use crate::{mind, moves};
use ug_contract::*;

const RAGE: u32 = secs(8);
/// Between two of the same creature.
const RAGE_AGAIN: u32 = secs(45);
const TELLS_AGAIN: u32 = secs(25);
/// Friends in the way: the detour may be so much longer, in units of a way's cost.
const DETOUR: u32 = 220;

/// A friend goes down: one of those who like it, or are never afraid, sees red.
pub fn rage(w: &mut World, rules: &Rules, field: &Field, from: usize, out: &mut Vec<Event>) {
    let tick = w.tick;
    let fallen: Vec<(CreatureId, Pos)> =
        out[from.min(out.len())..].iter().filter_map(|e| if let Event::Downed(id, at) = e { Some((*id, *at)) } else { None }).collect();
    for (id, at) in fallen {
        let Some(friend) = w.creatures.get(id).map(|c| (c.keeper, c.kind)) else { continue };
        let angry = |f: &&Fighter| {
            let kind = rules.kind(f.kind);
            f.keeper == friend.0
                && f.id != id
                && !f.worker
                && !f.runs
                && f.at.dist(at) < 6 * ONE
                && (kind.friends.contains(&friend.1) || f.kind == friend.1 || kind.flees <= 10)
                && w.creatures.get(f.id).is_some_and(|c| {
                    c.driver == Driver::Fight && c.life.last_whim.is_none_or(|l| l.0 != Whim::Rage || l.1 + RAGE_AGAIN < tick)
                })
        };
        let near = field.rows.iter().filter(angry).min_by_key(|f| (!rules.kind(f.kind).friends.contains(&friend.1), f.at.dist2(at), f.id));
        if let Some(f) = near.map(|f| f.id) {
            w.asks.afflict.push(Afflict { whom: f, status: Status::Rally, ticks: RAGE, power: 100, by: None });
            w.whim(f, Whim::Rage, Some(id), out);
        }
    }
}

/// Alone among many, hurt, and not of the bravest.
pub fn panics(w: &World, rules: &Rules, field: &Field, me: &Fighter) -> bool {
    let kind = rules.kind(me.kind);
    if kind.flees < 20 || me.share > 65 || mind::heartened(w, rules, field, me) {
        return false;
    }
    let near = 7 * ONE / 2;
    let foes = field.foes(w, me, near).filter(|f| !f.worker && !f.runs).count();
    let friends = field.friends(w, me, near).filter(|f| !f.worker && !f.runs).count();
    foes >= 3 && foes >= 3 * friends
}

/// The hurt friend whom this foe is after.
pub fn victim(field: &Field, me: &Fighter, foe: &Fighter) -> Option<CreatureId> {
    let Some(Foe::Creature(id)) = foe.foe else { return None };
    let friend = field.get(id)?;
    (id != me.id && friend.keeper == me.keeper && friend.share < 45 && !friend.away && friend.at.dist(me.at) < 6 * ONE).then_some(id)
}
/// Has taken on a foe for the sake of a friend.
pub fn tell_protect(w: &mut World, field: &Field, me: &Fighter, foe: Foe, out: &mut Vec<Event>) {
    let Foe::Creature(id) = foe else { return };
    let Some(friend) = field.get(id).and_then(|f| victim(field, me, f)) else { return };
    if quiet(w, me.id) {
        w.whim(me.id, Whim::Protect, Some(friend), out);
    }
}
fn quiet(w: &World, id: CreatureId) -> bool {
    w.creatures.get(id).is_some_and(|c| c.life.last_whim.is_none_or(|l| l.1 + TELLS_AGAIN < w.tick))
}

/// Friends stand between it and the foe: looks for a way round them, once in a while.
pub fn detour(w: &mut World, field: &Field, me: &Fighter, who: Traveller, foe: Pos, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    if !w.turn_of(me.id.0, HZ) {
        return false;
    }
    let Some(c) = w.creatures.get(me.id) else { return false };
    let mine = me.at.dist(foe);
    // Hasn't come near for a while, and is not far.
    if c.fight.near_at.max(c.fight.foe_since) + secs(3) / 2 > tick || mine > 7 * ONE {
        return false;
    }
    let before = |f: &&Fighter| f.id != me.id && !f.runs && f.at.dist(foe) < mine && f.at.dist(me.at) < 2 * ONE;
    if field.friends(w, me, 2 * ONE).filter(before).count() == 0 {
        return false;
    }
    let (here, there) = (me.at.tile(), foe.tile());
    let mut dream = w.map.clone();
    for f in field.friends(w, me, 6 * ONE).filter(|f| f.id != me.id && f.at.dist(foe) < 3 * ONE) {
        let t = f.at.tile();
        if t != here && t != there {
            dream[t].ground = Ground::Rock;
        }
    }
    let who = Traveller { breaks: false, ..who };
    let straight = here.far(there);
    let Some(way) = search(&dream, who, here, straight + DETOUR, |t| t.far(there).saturating_sub(14), |t, _| t == there) else { return false };
    if way.cost < straight + 25 || way.tiles.len() < 4 {
        // Not a way round, only past an elbow.
        return false;
    }
    let mut points: Vec<Tile> = way.tiles[1..way.tiles.len() - 1].iter().skip(1).step_by(2).copied().collect();
    points.reverse();
    let tells = quiet(w, me.id);
    if let Some(c) = w.creatures.get_mut(me.id) {
        c.fight.detour = points;
        c.fight.near_at = tick;
    }
    if tells {
        w.whim(me.id, Whim::Flank, None, out);
    }
    true
}
/// On its way round. False when it is over.
pub fn goes_round(w: &mut World, me: &Fighter, foe: Pos) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(me.id) else { return false };
    while c.fight.detour.last().is_some_and(|t| t.middle().dist(me.at) < ONE * 3 / 4) {
        c.fight.detour.pop();
    }
    let blocked = matches!(c.walk.state, Going::NoWay | Going::Door(_)) || c.walk.stuck > 1;
    let moved = c.fight.detour.first().is_some_and(|t| t.middle().dist(foe) > 4 * ONE);
    let Some(next) = c.fight.detour.last().copied().filter(|_| !blocked && !moved) else {
        c.fight.detour.clear();
        return false;
    };
    moves::go(c, tick, Goal::To(next), moves::RUN);
    true
}
