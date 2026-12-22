//! Which plan: every plan gets points, the best one that has a place wins. What it does now has a bonus, so nobody dithers.

use crate::{feels, needs::FURIOUS, places::Book, plans, whims};
use ug_contract::*;

/// Under this mood it grumbles and works less gladly.
const GRUMBLES: u16 = 400;
/// So long furious, and it goes.
const PATIENCE: u32 = secs(30);
/// Between the warning and the leaving, and how long a warning counts.
const NOTICE: u32 = secs(40);
const FORGETS: u32 = secs(300);
/// Paydays without pay before it goes.
const MISSED: u8 = 3;
/// A plan is kept at least so long, unless something matters much more.
const KEEPS: u32 = secs(6);
/// Gold that training leaves for other things.
const SPARE_GOLD: u32 = 100;

/// 0 up to `low`, 1000 from `high` on.
fn ramp(x: i32, low: i32, high: i32) -> u32 {
    ((x - low).clamp(0, high - low) * 1000 / (high - low)) as u32
}

pub fn think(w: &mut World, rules: &Rules, book: &mut Book, id: CreatureId, out: &mut Vec<Event>) {
    book.open(w);
    let tick = w.tick;
    let mut dice = w.dice(Stream::Life, id.0);
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.life.think_at = tick + HZ + dice.below(HZ);
    c.life.barred.retain(|b| b.1 > tick);
    if std::mem::take(&mut c.life.dropped) {
        ask(w, rules, id);
    }
    let Some(c) = w.creatures.get(id) else { return };
    let (kind, life, now) = (rules.kind(c.kind), &c.life, c.life.plan);
    let barred = |p: Plan| life.barred.iter().any(|b| b.0 == p);

    // What does not wait for any weighing up.
    // With gold in the vault it fetches its pay instead.
    let unpaid = life.missed >= MISSED && life.owed > w.state(c.keeper).stock.gold;
    let mut fed_up = feels(kind, c.keeper) && (unpaid || angry_for(life, tick) > PATIENCE);
    if fed_up && now != Plan::Leave && (life.warned_at == 0 || life.warned_at + FORGETS < tick) {
        // First it says so, before the Ember; then its keeper has some time to make up for it.
        return whims::warn(w, rules, id, out);
    }
    fed_up &= life.warned_at + NOTICE < tick;
    if now == Plan::Leave && (fed_up || life.mood < 2 * FURIOUS) {
        return;
    }
    if fed_up && !book.leaving.has(c.keeper) && !barred(Plan::Leave) && plans::begin(w, rules, book, id, Plan::Leave, &mut dice) {
        book.leaving.set(w.creatures.get(id).map_or(NOBODY, |c| c.keeper), true);
        return;
    }
    let Some(c) = w.creatures.get(id) else { return };
    let (life, share) = (&c.life, c.body.share());
    if let Some(flag) = w.state(c.keeper).magic.flag
        && life.hunger < 950
        && share > 35
        && !life.barred.iter().any(|b| b.0 == Plan::Rally)
    {
        let near = |t: Tile| t.x.abs_diff(flag.x) <= 2 && t.y.abs_diff(flag.y) <= 2;
        if life.plan == Plan::Rally && life.place.is_some_and(near) || plans::begin(w, rules, book, id, Plan::Rally, &mut dice) {
            return;
        }
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    if let Some((plan, until)) = c.life.asked {
        if until > tick && (c.life.plan == plan || plans::begin(w, rules, book, id, plan, &mut dice)) {
            return;
        }
        if let Some(c) = w.creatures.get_mut(id) {
            (c.life.asked, c.life.asked_room) = (None, None);
        }
    }

    let Some(c) = w.creatures.get(id) else { return };
    let life = &c.life;
    if life.plan == Plan::Sleep && life.there && life.until > tick {
        return;
    }
    let mut wishes: Vec<(u32, Plan)> = Vec::with_capacity(12);
    let fresh = life.plan_since + KEEPS > tick;
    for (plan, points) in points(w, rules, c) {
        if points == 0 || life.barred.iter().any(|b| b.0 == plan) {
            continue;
        }
        let mut points = points * (90 + dice.below(21)) / 100;
        if plan == life.plan {
            points = points * if fresh { 3 } else { 5 } / if fresh { 2 } else { 4 };
        } else if plan == life.last {
            points = points * 7 / 10;
        }
        wishes.push((points, plan));
    }
    wishes.sort_unstable_by_key(|w| std::cmp::Reverse(*w));
    let now = life.plan;
    for (_, plan) in wishes {
        if plan == now || plans::begin(w, rules, book, id, plan, &mut dice) {
            return;
        }
    }
    plans::idle(w, id, secs(2));
}

fn angry_for(life: &Life, tick: u32) -> u32 {
    if life.angry_since == 0 { 0 } else { tick.saturating_sub(life.angry_since) }
}

fn points(w: &World, rules: &Rules, c: &Creature) -> [(Plan, u32); 11] {
    let (kind, life, state) = (rules.kind(c.kind), &c.life, w.state(c.keeper));
    let feels = feels(kind, c.keeper);
    let hurt = 100 - c.body.share();
    let glad = if life.mood < GRUMBLES { 6 } else { 10 };
    let likes = |room| if kind.likes == Some(room) { 300 } else { 0 };
    // A skill of 0 means it can't.
    let job = |skill: u16, room| if skill == 0 { 0 } else { (300 + u32::from(skill.min(120)) * 4 + likes(room)) * glad / 10 };
    let when = |yes: bool, points: u32| if yes { points } else { 0 };

    let sleepy = ramp(life.tired.into(), 550, 950).max(ramp(hurt, 35, 80));
    let trains = c.level < rules.base.train_cap && state.stock.gold >= SPARE_GOLD;
    let orders = state.craft.job.is_some()
        || w.things.iter().any(|(_, t)| t.owner == c.keeper && matches!(t.kind, ThingKind::Blueprint { left: 1.., .. }));
    let watches = kind.has(Trick::GuardsVault) as u32 * 500 + when(state.jail.captives > 0, 250) + when(kind.armour >= 30, 150);
    // Whoever has had a part gets the rest only when all of it is there.
    let pays = state.stock.gold > 0 && (life.missed == 0 || state.stock.gold >= life.owed);
    [
        (Plan::FindBed, when(feels && life.bed.is_none(), 900 + u32::from(life.tired) / 2)),
        (Plan::Sleep, when(feels, sleepy * 9 / 5)),
        (Plan::Eat, when(feels && kind.eats > 0, ramp(life.hunger.into(), 450, 900) * 2)),
        (Plan::FetchPay, when(feels && life.owed > 0 && pays, 1600)),
        (Plan::Train, when(trains, job(kind.train, RoomKind::DrillYard))),
        (Plan::Study, job(kind.study, RoomKind::Study) / if state.craft.topic.is_some() { 1 } else { 3 }),
        (Plan::Craft, when(orders, job(kind.craft, RoomKind::Forge))),
        (Plan::Guard, (350 + watches) * glad / 10),
        (Plan::Pray, 250 + likes(RoomKind::Shrine) * 2 + when(life.mood < GRUMBLES, 300)),
        (Plan::Bathe, (100 + ramp(hurt, 10, 60)) * if likes(RoomKind::Pool) > 0 { 3 } else { 1 } / 2 + likes(RoomKind::Pool)),
        // Everybody wants a walk after a while at work.
        (Plan::Wander, 200 + when(life.last != Plan::Wander && life.last != Plan::Idle, 250)),
    ]
}

/// What the hand meant by letting go of it here.
fn ask(w: &mut World, rules: &Rules, id: CreatureId) {
    let until = w.tick + secs(60);
    let Some(c) = w.creatures.get(id) else { return };
    let kind = rules.kind(c.kind);
    let own = w.room_at(c.tile()).filter(|(_, r)| r.owner == c.keeper).map(|(id, r)| (id, r.kind));
    let feels = feels(kind, c.keeper);
    let wish = own.and_then(|(room, of)| {
        let plan = match of {
            RoomKind::Core | RoomKind::Vault if c.life.owed > 0 => Plan::FetchPay,
            RoomKind::Vault if kind.has(Trick::GuardsVault) => Plan::Guard,
            RoomKind::Den if feels && c.life.bed.is_none_or(|b| w.map[b].room != Some(room)) => Plan::FindBed,
            RoomKind::Den if feels => Plan::Sleep,
            RoomKind::Larder if feels && c.life.hunger > 100 => Plan::Eat,
            RoomKind::DrillYard if kind.train > 0 && c.level < rules.base.train_cap => Plan::Train,
            // Too good to learn anything there, but not to teach.
            RoomKind::DrillYard if kind.has(Trick::Leads) => Plan::Guard,
            RoomKind::Study if kind.study > 0 => Plan::Study,
            RoomKind::Forge if kind.craft > 0 => Plan::Craft,
            RoomKind::GuardPost | RoomKind::Cells | RoomKind::Parlour => Plan::Guard,
            RoomKind::Shrine => Plan::Pray,
            RoomKind::Pool => Plan::Bathe,
            _ => return None,
        };
        Some((plan, room))
    });
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.life.asked = wish.map(|(plan, _)| (plan, until));
    c.life.asked_room = wish.map(|(_, room)| room);
    if let Some((plan, _)) = wish {
        c.life.barred.retain(|b| b.0 != plan);
        c.life.plan = Plan::Idle;
    }
}
