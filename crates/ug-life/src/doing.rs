//! What it does where the plan has led it.

use crate::{
    mood, needs,
    plans::{fail, finish, look, room_for},
    whims,
};
use ug_contract::*;

/// Hundredths of what they learn under the eyes of one who leads.
const DRILLED: u32 = 150;
/// Lessons rest while there is less gold than this: wages come first.
pub const LESSON_GOLD: u32 = 300;
/// Between two hints that the dummies can't teach any more.
const HINT_AGAIN: u32 = secs(600);

/// Whether a master teaches it: only who was dropped in the yard for that, up to the next level.
pub fn pupil(rules: &Rules, c: &Creature) -> bool {
    (rules.base.train_cap..rules.base.master_cap).contains(&c.level) && c.life.lessons > c.level
}

/// It is where it wanted to be.
pub fn stay(w: &mut World, rules: &Rules, id: CreatureId, second: bool, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let (plan, place, over) = (c.life.plan, c.life.place, tick >= c.life.until);
    if place.is_some_and(|t| c.tile().far(t) > 14) {
        // Pushed away: back to it.
        (c.life.there, c.life.plan_since) = (false, tick);
        return;
    }
    let Some(c) = w.creatures.get(id) else { return };
    // The room may have been sold under its feet.
    let kind = place.and_then(|t| w.room_at(t)).filter(|(_, r)| r.owner == c.keeper).map(|(_, r)| (r.kind, r.worth));
    let act = match plan {
        Plan::Idle => {
            if over && let Some(c) = w.creatures.get_mut(id) {
                c.does(Act::Stand, tick);
                c.life.think_at = c.life.think_at.min(tick + 1);
            }
            return;
        }
        Plan::Leave => {
            let Some(c) = w.creatures.get_mut(id) else { return };
            c.gone = true;
            out.push(Event::Left(id, c.keeper));
            return;
        }
        Plan::Eat => return eat(w, id, over),
        Plan::FetchPay => {
            if c.life.owed == 0 {
                return finish(w, id, Act::Cheer);
            }
            Act::Stand
        }
        Plan::FindBed => {
            let bed = place.filter(|t| needs::is_bed(w, c.keeper, *t));
            let free = bed.filter(|b| !w.creatures.iter().any(|(other, o)| other != id && !o.gone && o.life.bed == Some(*b)));
            let Some(c) = w.creatures.get_mut(id) else { return };
            c.life.bed = free;
            if free.is_none() {
                return fail(w, id);
            }
            // Tries the pillow.
            Act::Sleep
        }
        Plan::Sleep => {
            if c.life.tired == 0 && c.body.share() >= 95 {
                return finish(w, id, Act::Stand);
            }
            Act::Sleep
        }
        Plan::Wander => return loiter(w, rules, id, over),
        Plan::Whim => return,
        Plan::Rally => {
            if w.state(c.keeper).magic.flag.is_none() {
                return finish(w, id, Act::Stand);
            }
            Act::Guard
        }
        Plan::Guard => Act::Guard,
        Plan::Train | Plan::Study | Plan::Craft | Plan::Pray | Plan::Bathe => {
            let Some((_, worth)) = kind.filter(|k| Some(k.0) == room_for(plan)) else { return fail(w, id) };
            if second && !work(w, rules, id, plan, worth, out) {
                return finish(w, id, Act::Stand);
            }
            match plan {
                Plan::Train => Act::Train,
                Plan::Study => Act::Study,
                Plan::Craft => Act::Craft,
                Plan::Pray => Act::Pray,
                _ => Act::Stand,
            }
        }
    };
    if over {
        // Not paid in all this time: the till is empty.
        return if plan == Plan::FetchPay { fail(w, id) } else { finish(w, id, Act::Stand) };
    }
    let turns = (act == Act::Guard && w.turn_of(id.0.wrapping_mul(13), secs(4))).then(|| w.dice(Stream::Life, !id.0));
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.does(act, tick);
    if let Some(mut dice) = turns {
        c.walk.look = Pos { x: dice.between(-ONE, ONE), y: dice.between(1, ONE) };
    }
}

/// A second at the dummy, on the knees or in the water. Desks and anvils are counted by `ug-craft`. False when it has to stop.
fn work(w: &mut World, rules: &Rules, id: CreatureId, plan: Plan, worth: u16, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let (keeper, kind) = (c.keeper, rules.kind(c.kind));
    match plan {
        Plan::Train => {
            let (level, base) = (c.level, &rules.base);
            let price = match () {
                _ if level < base.train_cap => base.train_cost,
                _ if pupil(rules, c) && w.state(keeper).stock.gold >= LESSON_GOLD => base.master_cost,
                _ => return false,
            };
            if !w.keeper(keeper).spend(price.into()) {
                return false;
            }
            let drilled = led(w, rules, id, keeper);
            let Some(c) = w.creatures.get_mut(id) else { return false };
            let mood = match c.life.mood {
                750.. => 110,
                400.. => 100,
                _ => 80,
            };
            let xp = u32::from(rules.base.train_xp) * u32::from(kind.train) * u32::from(worth) / 1024 * mood / 10_000 * if drilled { DRILLED } else { 100 } / 100;
            mood::learn(rules, id, c, xp.max(1) as u16, out);
            let (now, at) = (c.level, c.tile());
            let said = &mut w.keeper(keeper).stock.said;
            if level < base.train_cap && now >= base.train_cap && said.get(&News::TrainedOut).is_none_or(|t| tick >= t + HINT_AGAIN) {
                said.insert(News::TrainedOut, tick);
                out.push(Event::Alarm(keeper, at, News::TrainedOut));
            }
        }
        Plan::Pray => {
            if let Some(c) = w.creatures.get_mut(id) {
                // Whoever kneels forgets a shaken lantern sooner.
                for r in c.life.reasons.iter_mut().filter(|r| matches!(r.0, Reason::Scolded | Reason::HeldLong | Reason::LostFriend)) {
                    r.2 = r.2.saturating_sub(secs(3));
                }
            }
        }
        Plan::Bathe if kind.likes == Some(RoomKind::Pool) => needs::heal(w, id, 2),
        _ => {}
    }
    true
}

/// Whether somebody who leads stands in the same yard and looks on, or trains there as well.
fn led(w: &World, rules: &Rules, id: CreatureId, keeper: Keeper) -> bool {
    let room = |c: &Creature| w.map[c.tile()].room;
    let Some(yard) = w.creatures.get(id).and_then(room) else { return false };
    w.creatures.iter().any(|(other, c)| {
        other != id
            && c.keeper == keeper
            && c.driver == Driver::Life
            && c.life.there
            && matches!(c.life.plan, Plan::Train | Plan::Guard)
            && room(c) == Some(yard)
            && rules.kind(c.kind).has(Trick::Leads)
    })
}

fn eat(w: &mut World, id: CreatureId, over: bool) {
    let tick = w.tick;
    let meal = w.creatures.get(id).and_then(|c| c.life.meal);
    let Some(food) = meal.and_then(|m| w.things.get_mut(m)).filter(|t| !t.gone) else {
        return fail(w, id);
    };
    // The plate is empty at the end, so that a meal broken off is not lost.
    food.gone = over;
    let at = food.at;
    if let Some(c) = w.creatures.get_mut(id) {
        look(c, at);
        c.does(Act::Eat, tick);
        if over {
            c.life.hunger = 0;
            finish(w, id, Act::Stand);
        }
    }
}

/// Nothing to do: looks about, and greets whoever has nothing to do either.
fn loiter(w: &mut World, rules: &Rules, id: CreatureId, over: bool) {
    let tick = w.tick;
    if over {
        return finish(w, id, Act::Stand);
    }
    let Some(c) = w.creatures.get(id) else { return };
    if c.act == Act::Cheer {
        if c.act_since + HZ * 3 / 2 < tick
            && let Some(c) = w.creatures.get_mut(id)
        {
            c.does(Act::Stand, tick);
        }
        return;
    }
    let (at, keeper) = (c.walk.at, c.keeper);
    let mut friend = None;
    let mut dice = w.dice(Stream::Life, !id.0);
    if w.turn_of(id.0, 2 * HZ) {
        let idle = |c: &Creature| c.driver == Driver::Life && c.keeper == keeper && c.life.there && c.life.plan == Plan::Wander;
        friend = w.crowd.near(at, 2 * ONE).find(|(other, _)| *other != id && w.creatures.get(*other).is_some_and(idle));
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.does(Act::Stand, tick);
    let Some((other, there)) = friend else {
        if tick.wrapping_add(id.0).is_multiple_of(2 * HZ) {
            c.walk.look = Pos { x: dice.between(-ONE, ONE), y: dice.between(1, ONE) };
        }
        return;
    };
    look(c, there);
    c.does(Act::Cheer, tick);
    // Company is half the cure against boredom.
    c.life.bored = c.life.bored.saturating_sub(100);
    let friends = &rules.kind(c.kind).friends;
    if let Some(o) = w.creatures.get_mut(other) {
        look(o, at);
        o.does(Act::Cheer, tick);
        o.life.bored = o.life.bored.saturating_sub(100);
        if friends.contains(&o.kind) {
            for id in [id, other] {
                whims::feel(w, rules, id, Reason::Company, 60, secs(60));
            }
        }
    }
}
