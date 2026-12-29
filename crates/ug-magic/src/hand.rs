//! Picking up, holding, dropping and scolding.

use crate::{eyes, forget, sees};
use ug_contract::*;

/// Held longer than this it complains, and again after the same time.
const PATIENCE: u32 = secs(20);
/// How long it lies dazed after the fall.
const DAZED: u32 = 8;
/// So long it does what it was dropped for.
const ASKED: u32 = secs(60);
const SCOLDED: u32 = secs(20);
/// Hundredths of the usual speed of a scolded one.
const SCOLDED_SPEED: i32 = 140;
/// A present, at most; the rest stays in the hand.
const GIFT: u32 = 100;
/// More gold than this the hand can't hold.
const HAND_GOLD: u32 = 5000;

/// Whether this keeper's hand can take the creature now.
pub fn may_pick(w: &World, rules: &Rules, by: Keeper, id: CreatureId) -> Result<(), Why> {
    let c = w.creatures.get(id).filter(|c| !c.gone && c.driver != Driver::Hand).ok_or(Why::NotThere)?;
    match c.captive {
        Some(jail) if jail.of != by => return Err(Why::NotYours),
        None if c.keeper != by => return Err(Why::NotYours),
        _ => {}
    }
    if w.state(by).magic.hand.len() >= usize::from(rules.base.hand) { Err(Why::HandFull) } else { Ok(()) }
}

/// Whether the hand may open here: on own or a friend's floor, or on bare floor beside it. A friend's floor is a gift.
pub fn may_drop(w: &World, by: Keeper, at: Tile) -> bool {
    if !sees(w, by, at) {
        return false;
    }
    let mine = |t: Tile| w.company.friends(by, w.map[t].owner) && matches!(w.map[t].ground, Ground::Land | Ground::Bridge);
    match w.map[at].ground {
        Ground::Land | Ground::Bridge => mine(at),
        Ground::Path => w.map.sides(at).any(mine),
        _ => false,
    }
}

pub fn pick_up(w: &mut World, rules: &Rules, by: Keeper, id: CreatureId, out: &mut Vec<Event>) -> Result<(), Why> {
    may_pick(w, rules, by, id)?;
    if w.state(by).magic.eyes == Some(id) {
        eyes::release(w, rules, by);
    }
    // Whoever was dragging it has empty hands now.
    for (_, c) in w.creatures.iter_mut().filter(|(_, c)| c.work.drags == Some(id)) {
        (c.work.drags, c.work.task) = (None, None);
    }
    let tick = w.tick;
    if let Some(c) = w.creatures.get_mut(id) {
        forget(c, tick);
        c.give(Driver::Hand);
        c.does(Act::Dangle, tick);
    }
    let magic = &mut w.keeper(by).magic;
    magic.hand.push(id);
    magic.held.push((id, tick + PATIENCE));
    out.push(Event::Picked(by, id));
    Ok(())
}

pub fn pick_gold(w: &mut World, by: Keeper, id: ThingId) -> Result<(), Why> {
    let thing = w.things.get(id).filter(|t| !t.gone).ok_or(Why::NotThere)?;
    let ThingKind::Gold(gold) = thing.kind else { return Err(Why::NotThere) };
    let at = thing.at.tile();
    if !sees(w, by, at) {
        return Err(Why::NotThere);
    }
    if w.map[at].owner != by && w.map[at].owner != NOBODY {
        return Err(Why::NotYours);
    }
    if w.state(by).magic.hand_gold + u32::from(gold) > HAND_GOLD {
        return Err(Why::HandFull);
    }
    w.keeper(by).magic.hand_gold += u32::from(gold);
    if let Some(thing) = w.things.get_mut(id) {
        thing.gone = true;
    }
    Ok(())
}

pub fn drop(w: &mut World, by: Keeper, at: Tile, all: bool, out: &mut Vec<Event>) -> Result<(), Why> {
    if w.state(by).magic.hand.is_empty() && w.state(by).magic.hand_gold == 0 {
        return Ok(());
    }
    if !may_drop(w, by, at) {
        return Err(Why::NotThere);
    }
    let empty = w.state(by).magic.hand.is_empty();
    // One after the other, so that they don't land as one heap.
    let mut nr = 0;
    while let Some(id) = w.keeper(by).magic.hand.pop() {
        let_go(w, by, id, at, nr * 3);
        nr += 1;
        if !all {
            break;
        }
    }
    if all || empty {
        drop_gold(w, by, at, all, out);
    }
    Ok(())
}

fn let_go(w: &mut World, by: Keeper, id: CreatureId, at: Tile, later: u32) {
    let mut dice = w.dice(Stream::Magic, id.0);
    let middle = at.middle();
    let to = Pos { x: middle.x + dice.between(-ONE / 4, ONE / 4), y: middle.y + dice.between(-ONE / 4, ONE / 4) };
    if let Some(c) = w.creatures.get_mut(id) {
        (c.walk.at, c.walk.was, c.walk.last) = (to, to, to);
    }
    let lands = w.tick + Falling::TIME + later;
    let magic = &mut w.keeper(by).magic;
    magic.held.retain(|h| h.0 != id);
    magic.falling.push(Falling { who: id, lands });
}

fn drop_gold(w: &mut World, by: Keeper, at: Tile, all: bool, out: &mut Vec<Event>) {
    let mut gold = std::mem::take(&mut w.keeper(by).magic.hand_gold);
    let lucky = w
        .crowd
        .near(at.middle(), ONE)
        .find(|(id, p)| p.tile() == at && w.creatures.get(*id).is_some_and(|c| c.about() && c.keeper == by && c.driver != Driver::Work))
        .map(|(id, _)| id);
    if let Some(id) = lucky {
        let gift = gold.min(GIFT);
        gold -= gift;
        w.asks.mood.push((id, Mood::Gift(gift as u16)));
        if !all {
            w.keeper(by).magic.hand_gold = gold;
            return;
        }
    }
    let friend = w.map[at].owner;
    if friend != by && w.company.friends(by, friend) {
        // A friend's purse takes what its vaults have room for; the rest stays in the hand.
        let rest = w.keeper(friend).earn(gold);
        if gold > rest {
            out.push(Event::GoldBanked(friend, (gold - rest).min(u16::MAX.into()) as u16, at));
        }
        w.keeper(by).magic.hand_gold = rest;
        return;
    }
    let banks = w.room_at(at).is_some_and(|(_, r)| r.owner == by && matches!(r.kind, RoomKind::Vault | RoomKind::Core));
    if banks {
        let rest = w.keeper(by).earn(gold);
        if gold > rest {
            out.push(Event::GoldBanked(by, (gold - rest).min(u16::MAX.into()) as u16, at));
        }
        gold = rest;
    }
    if gold > 0 {
        w.add_thing(ThingKind::Gold(gold.min(u16::MAX.into()) as u16), at.middle(), NOBODY);
    }
}

pub fn scold(w: &mut World, by: Keeper, id: CreatureId, out: &mut Vec<Event>) -> Result<(), Why> {
    let tick = w.tick;
    let c = w.creatures.get_mut(id).filter(|c| c.about()).ok_or(Why::NotThere)?;
    if c.keeper != by {
        return Err(Why::NotYours);
    }
    // One shake a second is enough for anybody.
    if c.body.effects.iter().any(|e| e.status == Status::Scolded && e.until > tick + SCOLDED - HZ) {
        return Err(Why::TooSoon);
    }
    if c.driver == Driver::Life {
        // It wakes sleepers, too: that is life's answer to the mood.
        c.life.think_at = tick;
    }
    if c.driver == Driver::Work {
        c.work.think_at = tick;
    }
    w.asks.afflict.push(Afflict { whom: id, status: Status::Scolded, ticks: SCOLDED, power: SCOLDED_SPEED, by: None });
    w.asks.mood.push((id, Mood::Scolded));
    out.push(Event::Scolded(id));
    Ok(())
}

/// Once a tick: whoever hangs in a hand complains, and whoever falls lands.
pub fn keep(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let tick = w.tick;
    for nr in 0..w.keepers.len() {
        let by = Keeper(nr as u8);
        if w.keepers[nr].magic.hand.is_empty() && w.keepers[nr].magic.falling.is_empty() {
            continue;
        }
        let hangs = |w: &World, id| w.creatures.get(id).is_some_and(|c| !c.gone && c.driver == Driver::Hand);
        let mut hand = std::mem::take(&mut w.keepers[nr].magic.hand);
        hand.retain(|id| hangs(w, *id));
        // A keeper who is out holds nobody, and the hand does not keep the beaten alive.
        let slips: Vec<CreatureId> = hand
            .iter()
            .copied()
            .filter(|id| !w.keepers[nr].plays || w.creatures.get(*id).is_some_and(|c| c.body.health <= 0 && c.body.dies_at <= tick))
            .collect();
        hand.retain(|id| !slips.contains(id));
        let mut held = std::mem::take(&mut w.keepers[nr].magic.held);
        held.retain(|h| hand.contains(&h.0));
        for (id, next) in &mut held {
            if *next <= tick {
                *next = tick + PATIENCE;
                if w.creatures.get(*id).is_some_and(|c| c.captive.is_none() && c.body.health > 0) {
                    w.asks.mood.push((*id, Mood::HeldLong));
                }
            }
        }
        (w.keepers[nr].magic.hand, w.keepers[nr].magic.held) = (hand, held);
        for id in slips {
            let at = w.creatures.get(id).map(Creature::tile).unwrap_or_default();
            let_go(w, by, id, at, 0);
        }
        let mut falling = std::mem::take(&mut w.keepers[nr].magic.falling);
        falling.retain(|f| hangs(w, f.who));
        for f in falling.iter().filter(|f| f.lands <= tick) {
            land(w, rules, by, f.who, out);
        }
        falling.retain(|f| f.lands > tick);
        w.keepers[nr].magic.falling = falling;
    }
}

fn land(w: &mut World, rules: &Rules, by: Keeper, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    let (tick, traveller) = (w.tick, c.traveller(rules));
    // The floor may have been closed under it while it fell.
    let open = |t: &Tile| price(&w.map[*t], traveller, w.map.mates_of(traveller.keeper)).is_some();
    let here = c.tile();
    let foot = if open(&here) { here } else { w.map.around(here).find(open).or_else(|| w.core(by)).unwrap_or(here) };
    let at = if foot == here { c.walk.at } else { foot.middle() };
    // On a friend's floor a creature, unless it is possessed or beaten or a captive, joins that friend.
    // A friend with a full house takes no more lodgers: the creature stays with the one who dropped it.
    let owner = w.map[foot].owner;
    let room = w.lodgers(rules, owner) < usize::from(rules.base.most_creatures) || rules.kind(c.kind).worker;
    let gift = owner != by && w.company.friends(by, owner) && room && c.captive.is_none() && c.body.health > 0 && c.driver != Driver::Player;
    let keeper = if gift { owner } else { by };
    let (plan, task) = (plan_for(w, c, foot), task_for(w, keeper, foot));
    let home = c.home(rules);
    let Some(c) = w.creatures.get_mut(id) else { return };
    (c.walk.at, c.walk.was, c.walk.last) = (at, at, at);
    out.push(Event::Dropped(by, id, at));
    forget(c, tick);
    if gift {
        give_to(c, rules, owner, tick);
    }
    if c.body.health <= 0 {
        c.give(Driver::Down);
        c.does(Act::Lie, tick);
        return;
    }
    c.does(Act::Stand, tick);
    if c.captive.is_some() {
        c.give(Driver::Captive);
        return;
    }
    c.give(home);
    match home {
        Driver::Work => c.work.asked = task,
        _ => c.life.asked = plan.map(|p| (p, tick + ASKED)),
    }
    w.asks.afflict.push(Afflict { whom: id, status: Status::Stun, ticks: DAZED, power: 0, by: None });
    w.asks.mood.push((id, Mood::Dropped));
}

/// A creature given to a friend starts afresh for him: no job, bed, mood or fight of the old keeper stays.
fn give_to(c: &mut Creature, rules: &Rules, friend: Keeper, tick: u32) {
    c.keeper = friend;
    c.work = Work::default();
    c.life = Life { mood: 500, xp: c.life.xp, ..Life::default() };
    c.fight = Fight::default();
    c.raid = Raider::default();
    let home = c.home(rules);
    c.give(home);
    c.does(Act::Stand, tick);
}

/// What the room it falls into asks of a creature.
fn plan_for(w: &World, c: &Creature, at: Tile) -> Option<Plan> {
    Some(match w.room_at(at)?.1.kind {
        RoomKind::Den if c.life.bed.is_none() => Plan::FindBed,
        RoomKind::Den => Plan::Sleep,
        RoomKind::Larder => Plan::Eat,
        RoomKind::DrillYard => Plan::Train,
        RoomKind::Study => Plan::Study,
        RoomKind::Forge => Plan::Craft,
        RoomKind::GuardPost => Plan::Guard,
        RoomKind::Shrine => Plan::Pray,
        RoomKind::Pool => Plan::Bathe,
        RoomKind::Vault if c.life.owed > 0 => Plan::FetchPay,
        _ => return None,
    })
}

/// What there is to do for a worker where it lands: the nearest, most useful thing.
fn task_for(w: &World, by: Keeper, at: Tile) -> Option<Task> {
    let solid = w.map.sides(at).find(|t| w.map[*t].marked.has(by) && w.map[*t].ground.diggable());
    if let Some(t) = solid {
        let gold = matches!(w.map[t].ground, Ground::Gold | Ground::Gems);
        return Some(if gold { Task::Mine(t) } else { Task::Dig(t) });
    }
    let near = |p: Pos| p.dist2(at.middle()) <= i64::from(ONE * 3 / 2).pow(2);
    // A friend's gold on his floor and his beaten creatures are his: a worker of another keeper leaves them be.
    let theirs = |owner: Keeper| owner != by && w.company.friends(by, owner);
    let floor_owner = |p: Pos| w.map.at(i32::from(p.tile().x), i32::from(p.tile().y)).map_or(NOBODY, |t| w.map[t].owner);
    let thing = w.things.iter().filter(|(_, t)| !t.gone && near(t.at)).find_map(|(id, t)| match t.kind {
        ThingKind::Gold(_) if !theirs(floor_owner(t.at)) => Some(Task::Haul(id)),
        ThingKind::Blueprint { left: 0, .. } if t.owner == by => Some(Task::Install(id)),
        _ => None,
    });
    let down = || {
        let mut all = w.creatures.iter();
        all.find(|(_, c)| c.driver == Driver::Down && !c.gone && near(c.walk.at) && !theirs(c.keeper)).map(|(id, _)| Task::Drag(id))
    };
    let bare = || {
        let mut tiles = std::iter::once(at).chain(w.map.sides(at));
        tiles.find(|t| w.map[*t].ground == Ground::Path).map(Task::Claim)
    };
    let wall = || w.map.sides(at).find(|t| w.map[*t].ground == Ground::Earth).map(Task::Fortify);
    thing.or_else(down).or_else(bare).or_else(wall)
}
