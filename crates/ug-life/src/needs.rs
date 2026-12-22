//! Once a second for each creature: hunger, sleep, boredom, and the mood that follows from the reasons.

use crate::{
    feels,
    mood::{CONTENT, because},
};
use ug_contract::*;

/// Points a second the mood goes towards what the reasons say.
const SWAY: i32 = 25;
/// Below this it is furious.
pub const FURIOUS: u16 = 200;
/// Points a second of sleep in a bed and on the bare floor.
const BED: u16 = 25;
const FLOOR: u16 = 8;
/// Beds nearer than this are neighbours, in units of [`Tile::far`].
const NEXT_BED: u32 = 34;

/// What a need that fills in `full` ticks grows in this second. Whole numbers, and still exact over a long time.
fn grows(tick: u32, full: u32) -> u16 {
    if full == 0 {
        return 0;
    }
    let sum = |n: u32| u64::from(n) * 1000 * u64::from(HZ) / u64::from(full);
    let n = tick / HZ;
    (sum(n + 1) - sum(n)) as u16
}

pub fn second(w: &mut World, rules: &Rules, id: CreatureId) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let (kind, keeper) = (rules.kind(c.kind), c.keeper);
    if !feels(kind, keeper) {
        // Nothing to eat and no bed: it mends slowly by itself.
        if c.driver == Driver::Life && w.turn_of(id.0, 2 * HZ) {
            heal(w, id, 1);
        }
        return;
    }
    let bed_good = c.life.bed.is_some_and(|bed| is_bed(w, keeper, bed));
    let in_liked = kind.likes.is_some() && w.room_at(c.tile()).is_some_and(|(_, r)| Some(r.kind) == kind.likes && r.owner == keeper);
    let quarrel = w.turn_of(id.0, 8 * HZ).then(|| bed_good && bad_neighbour(w, kind, id, c));
    let Some(c) = w.creatures.get_mut(id) else { return };
    let working = c.life.there && matches!(c.life.plan, Plan::Train | Plan::Study | Plan::Craft | Plan::Pray | Plan::Bathe);
    let sleeping = c.driver == Driver::Life && c.life.plan == Plan::Sleep && c.life.there;
    let lies_in_bed = sleeping && bed_good && c.life.bed == Some(c.tile());
    let share = c.body.share();
    let life = &mut c.life;
    if !bed_good {
        life.bed = None;
    }

    life.hunger = life.hunger.saturating_add(grows(tick, kind.eats)).min(1000);
    if sleeping {
        life.tired = life.tired.saturating_sub(if lies_in_bed { BED } else { FLOOR });
    } else {
        let more = grows(tick, kind.sleeps);
        let hard = life.plan == Plan::Train && life.there || c.driver == Driver::Fight;
        life.tired = life.tired.saturating_add(if hard { more + more / 2 } else { more }).min(1000);
    }
    if working || c.driver == Driver::Fight {
        life.bored = life.bored.saturating_sub(100);
    } else if matches!(life.plan, Plan::Idle | Plan::Wander) && c.driver == Driver::Life {
        life.bored = (life.bored + if in_liked { 2 } else { 5 }).min(1000);
    }

    let soon = tick + 2 * HZ;
    let hungry = match life.hunger {
        1000.. => -350,
        800.. => -150,
        _ => 0,
    };
    // It has some time to look for a bed before the lack of one counts.
    let homeless = !bed_good && kind.sleeps > 0 && life.tired > 100;
    because(life, Reason::LikedRoom, if in_liked { 100 } else { 0 }, soon);
    because(life, Reason::NoBed, if homeless { -200 } else { 0 }, soon);
    because(life, Reason::Hungry, hungry, soon);
    because(life, Reason::Bored, if life.bored > 700 { -100 } else { 0 }, soon);
    if let Some(yes) = quarrel {
        because(life, Reason::BadNeighbour, if yes { -120 } else { 0 }, tick + 9 * HZ);
    }
    if life.owed == 0 {
        life.reasons.retain(|r| r.0 != Reason::Unpaid);
    } else if life.missed > 0 {
        because(life, Reason::Unpaid, -200 * i32::from(life.missed.min(4)), soon);
    }

    life.reasons.retain(|r| r.2 > tick);
    let aim = (CONTENT + life.reasons.iter().map(|r| i32::from(r.1)).sum::<i32>()).clamp(0, 1000);
    let mood = i32::from(life.mood);
    life.mood = (mood + (aim - mood).clamp(-SWAY, SWAY)) as u16;
    match (life.mood < FURIOUS, life.angry_since) {
        (true, 0) => life.angry_since = tick.max(1),
        (false, _) => life.angry_since = 0,
        _ => {}
    }
    if sleeping && share < 100 && w.turn_of(id.0, 2 * HZ) {
        heal(w, id, if lies_in_bed { 5 } else { 2 });
    }
}

/// Hundredths of its full health, through `ug-fight`, which owns the health.
pub fn heal(w: &mut World, id: CreatureId, share: i32) {
    let Some(c) = w.creatures.get(id) else { return };
    if c.body.health >= c.body.full {
        return;
    }
    let harm = -(c.body.full * share / 100).max(1);
    w.asks.hurt.push(Hurt { whom: Foe::Creature(id), harm, element: Element::None, by: None, from: None, keeper: c.keeper });
}

pub fn is_bed(w: &World, k: Keeper, t: Tile) -> bool {
    w.room_at(t).is_some_and(|(_, r)| r.kind == RoomKind::Den && r.owner == k && r.spots.binary_search(&t).is_ok())
}

/// Somebody it can't stand sleeps close to it.
fn bad_neighbour(w: &World, kind: &KindRow, id: CreatureId, me: &Creature) -> bool {
    let Some(bed) = me.life.bed.filter(|_| !kind.dislikes.is_empty()) else { return false };
    w.creatures.iter().any(|(other, c)| {
        other != id
            && c.keeper == me.keeper
            && kind.dislikes.contains(&c.kind)
            && c.life.bed.is_some_and(|b| b.far(bed) < NEXT_BED && w.map[b].room == w.map[bed].room)
    })
}

/// Tells each keeper at most every 30 seconds that somebody has had enough.
pub fn news(w: &World, out: &mut Vec<Event>) {
    if !w.tick.is_multiple_of(secs(30)) {
        return;
    }
    let mut told = Keepers::default();
    for (_, c) in w.creatures.iter() {
        if c.life.angry_since > 0 && c.driver == Driver::Life && c.keeper < HEROES && !told.has(c.keeper) {
            told.set(c.keeper, true);
            out.push(Event::Alarm(c.keeper, c.tile(), News::Angry));
        }
    }
}
