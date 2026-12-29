//! A blow from its beginning to its last hit: all seven kinds of attack, and the tricks that hang on them.

use crate::field::{Field, Fighter, clear, within_cone};
use crate::moves;
use crate::{mind, pick, settle, shot};
use ug_contract::*;

/// Breath after a blow, so that one does not flow into the next.
const PAUSE: u32 = 4;
/// Ticks in the air before the hit of a leap, and under the floor before one who burrows comes up.
const LEAP: u16 = 7;
const BURROW: u16 = 12;
/// A foe may slip away so far while the arm comes down.
const SLACK: i32 = ONE / 3;
/// Hundredths of the harm for those who stand beside the one that was meant.
const BESIDE: i32 = 50;
const RAISES: usize = 3;
/// Walls one keg brings down at most.
const BREACH: usize = 2;

pub fn begin(w: &mut World, rules: &Rules, me: &Fighter, slot: Slot, foe: Option<Foe>, aim: Pos, out: &mut Vec<Event>) {
    let tick = w.tick;
    let kind = rules.kind(me.kind);
    let row = kind.attack(slot);
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    let aim =
        if pick::helps(row) || row.kind == AttackKind::OnSelf || row.kind == AttackKind::Area && row.reach == 0 { me.at } else { aim };
    if c.driver == Driver::Player {
        c.halt();
    } else {
        moves::stand(c, tick, Some(aim));
    }
    c.fight.blow = Some(Blow { slot, began: tick, next: 0, foe, aim });
    c.fight.ready[slot as usize] = tick + row.wait * 100 / settle::pace(&c.body).max(25);
    // Set anew even when it is the same attack again: the view starts the clip when `act_since` changes.
    (c.act, c.act_since) = (Act::Attack(slot), tick);
    if slot == Slot::Special && kind.has(Trick::Dives) && row.kind == AttackKind::Area {
        let hit = u32::from(row.hits.first().copied().unwrap_or(1));
        let under = Affliction { status: Status::Away, until: tick + hit.saturating_sub(1), power: 0, by: None };
        c.body.effects.push(under);
    }
    out.push(Event::Swing { who: me.id, slot });
}

pub fn go_on(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    let Some(blow) = c.fight.blow else { return };
    let kind = rules.kind(me.kind);
    let row = kind.attack(blow.slot);
    if c.body.has(Status::Stun) {
        c.fight.blow = None;
        c.body.effects.retain(|e| e.status != Status::Away);
        c.does(Act::Stand, tick);
        return;
    }
    let past = (tick - blow.began).min(u32::from(u16::MAX)) as u16;
    let first = row.hits.first().copied().unwrap_or(1);
    let dives = blow.slot == Slot::Special && kind.has(Trick::Dives) && row.kind == AttackKind::Area;
    let lead = match row.kind {
        AttackKind::Leap => LEAP,
        _ if dives => BURROW,
        _ => 0,
    };
    if lead > 0 && past == first.saturating_sub(lead).max(1) {
        jump(w, rules, field, me, &blow, row, first.saturating_sub(past).max(1) as u8, dives);
    }
    // The face follows the foe until the first hit.
    if past < first
        && let Some(place) = blow.foe.and_then(|f| field.place(w, f))
        && let Some(c) = w.creatures.get_mut(me.id)
        && c.driver != Driver::Player
        && place.at != c.walk.at
        && !matches!(row.kind, AttackKind::OnSelf)
    {
        c.walk.look = Pos { x: place.at.x - c.walk.at.x, y: place.at.y - c.walk.at.y };
    }
    let mut next = blow.next;
    while row.hits.get(usize::from(next)).is_some_and(|h| *h <= past) {
        next += 1;
        let now = w.creatures.get(me.id).and_then(|c| c.fight.blow).unwrap_or(blow);
        land(w, rules, field, me, &now, row, out);
    }
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    if let Some(b) = &mut c.fight.blow {
        b.next = next;
    }
    if past >= row.length && usize::from(next) >= row.hits.len() {
        c.fight.blow = None;
        c.fight.pause_until = tick + PAUSE;
        c.does(Act::Stand, tick);
    }
}

/// Into the air, or on under the floor, to where the foe is now.
fn jump(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, blow: &Blow, row: &AttackRow, left: u8, under: bool) {
    let place = blow.foe.and_then(|f| field.place(w, f));
    let aim = place.map_or(blow.aim, |p| p.at);
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    let who = c.traveller(rules);
    let from = c.walk.at;
    if c.body.has(Status::Root) || aim == from {
        return;
    }
    let touch = me.radius + place.map_or(0, |p| p.radius);
    let far = (from.dist(aim) - touch).clamp(0, row.reach + ONE);
    let to = from.toward(aim, far);
    let free = moves::stands(&w.map, who, to.tile())
        && if under { w.links.joined(&w.map, who, from.tile(), to.tile()) } else { clear(&w.map, from, to) };
    if free {
        c.fight.thrown = Some(Thrown { to, left, own: true });
        if let Some(b) = &mut c.fight.blow {
            b.aim = if under { to } else { aim };
        }
    }
}

/// One hit.
fn land(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, blow: &Blow, row: &AttackRow, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(me.id) else { return };
    let from = Source::Attack(me.kind, blow.slot);
    let mut load = shot::load(rules, from, c.level);
    let blind = c.body.has(Status::Blind);
    if c.body.has(Status::Rally) {
        load.harm = load.harm * 125 / 100;
    }
    // Where it is now: a leap has moved it since the picture was taken.
    let me = &Fighter { at: c.walk.at, ..*me };
    let look = c.walk.look;
    let place = blow.foe.and_then(|f| field.place(w, f));
    let gap = place.map_or(0, |p| me.at.dist(p.at) - me.radius - p.radius);
    let ahead = me.at.toward(Pos { x: me.at.x + look.x, y: me.at.y + look.y }, me.radius + row.reach.max(ONE / 4));
    let shown = match (row.kind, place) {
        (AttackKind::Cone, _) => ahead,
        (AttackKind::Melee | AttackKind::Beam | AttackKind::Leap, Some(p)) => p.at,
        _ => blow.aim,
    };
    out.push(Event::Strike { from, who: Some(me.id), at: me.at, aim: shown });
    if blind && w.dice(Stream::Fight, me.id.0).chance(500) {
        out.push(Event::Missed(me.id));
        return;
    }
    let special = blow.slot == Slot::Special;
    if special {
        tricks(w, rules, field, me, blow, row);
    }
    if pick::helps(row) {
        let whom: Vec<CreatureId> =
            if row.kind == AttackKind::OnSelf { vec![me.id] } else { field.friends(w, me, row.radius.max(ONE)).map(|f| f.id).collect() };
        for id in whom {
            hit(w, me, Foe::Creature(id), &load, 100, from);
        }
        return;
    }
    let mut whom: Vec<(Foe, i32)> = Vec::new();
    let reached = gap <= row.reach + SLACK && place.is_some_and(|p| clear(&w.map, me.at, p.at));
    let meant = blow.foe.filter(|f| match f {
        Foe::Creature(id) => field.get(*id).is_some_and(|f| !f.away && w.foes(me.keeper, f.keeper)),
        Foe::Thing(_) => place.is_some_and(|p| w.foes(me.keeper, p.owner)),
    });
    let round = |w: &World, at: Pos, radius: i32| {
        field
            .foes_at(w, me.keeper, at, radius + ONE)
            .filter(|f| f.at.dist(at) <= radius + f.radius && clear(&w.map, at, f.at))
            .map(|f| Foe::Creature(f.id))
            .collect::<Vec<_>>()
    };
    let thing_near =
        |at: Pos, radius: i32| meant.filter(|f| matches!(f, Foe::Thing(_)) && place.is_some_and(|p| p.at.dist(at) <= radius + p.radius));
    match row.kind {
        AttackKind::Melee => {
            if reached && let Some(foe) = meant {
                whom.push((foe, 100));
            }
            if row.radius > 0 {
                let long = me.radius + row.reach + SLACK;
                let sweep = field.foes(w, me, long + ONE).filter(|f| {
                    let d = me.at.dist(f.at) - f.radius;
                    let middle = place.map_or(ahead, |p| p.at);
                    d <= long && (f.at.dist(middle) <= row.radius + f.radius) && ahead_of(me.at, look, f.at) && clear(&w.map, me.at, f.at)
                });
                whom.extend(sweep.map(|f| (Foe::Creature(f.id), BESIDE)));
            }
        }
        AttackKind::Beam => {
            if reached && let Some(foe) = meant {
                whom.push((foe, 100));
            }
        }
        AttackKind::Cone => {
            let long = me.radius + row.reach;
            let wide = row.radius.max(row.reach / 4);
            let cone = field
                .foes(w, me, long + ONE)
                .filter(|f| within_cone(me.at, ahead, f.at, long + f.radius, wide + f.radius) && clear(&w.map, me.at, f.at));
            whom.extend(cone.map(|f| (Foe::Creature(f.id), 100)));
            whom.extend(thing_near(me.at, long).map(|f| (f, 100)));
        }
        AttackKind::Area | AttackKind::Leap => {
            let middle = if row.kind == AttackKind::Leap || row.reach == 0 { me.at } else { blow.aim };
            let radius = row.radius.max(ONE / 3) + if row.kind == AttackKind::Leap { me.radius } else { 0 };
            whom.extend(round(w, middle, radius).into_iter().map(|f| (f, 100)));
            whom.extend(thing_near(middle, radius).map(|f| (f, 100)));
            shot::leave_cloud(w, me.keeper, Some(me.id), from, &load, row.radius, middle);
            if special && rules.kind(me.kind).has(Trick::Tunnels) {
                breach(w, me.keeper, middle, row.radius);
            }
        }
        AttackKind::Projectile => {
            let target = blow.foe.and_then(|f| field.place(w, f)).map_or(blow.aim, |p| p.at);
            let went = match blow.foe {
                Some(Foe::Creature(id)) => field.get(id).map_or(Pos::default(), |f| f.went),
                _ => Pos::default(),
            };
            shot::send(w, me, blow, &load, target, went, out);
        }
        AttackKind::OnSelf => {
            if let Some((status, ticks, power)) = load.status {
                w.asks.afflict.push(Afflict { whom: me.id, status, ticks, power, by: Some(me.id) });
            }
        }
    }
    // Who is meant and stands in the sweep as well is hit once.
    let mut done: Vec<Foe> = Vec::new();
    for (foe, share) in whom {
        if !done.contains(&foe) {
            done.push(foe);
            hit(w, me, foe, &load, share, from);
        }
    }
    if done.is_empty() && matches!(row.kind, AttackKind::Melee | AttackKind::Beam | AttackKind::Leap) {
        out.push(Event::Missed(me.id));
    }
}
/// A keg brings down the strong walls of others that stand beside it. Its own side's walls and bare earth stay.
fn breach(w: &mut World, by: Keeper, at: Pos, radius: i32) {
    let mut walls: Vec<(i32, Tile)> = w
        .map
        .around(at.tile())
        .filter(|t| w.map[*t].ground == Ground::Wall && w.foes(by, w.map[*t].owner))
        .map(|t| (at.dist(t.middle()), t))
        .filter(|(far, _)| *far <= radius.max(ONE) + ONE / 4)
        .collect();
    walls.sort_unstable();
    w.asks.land.extend(walls.into_iter().take(BREACH).map(|(_, at)| LandAsk::Dig { at, by, points: u16::MAX }));
}
fn ahead_of(at: Pos, look: Pos, point: Pos) -> bool {
    i64::from(look.x) * i64::from(point.x - at.x) + i64::from(look.y) * i64::from(point.y - at.y) >= 0
}

fn hit(w: &mut World, me: &Fighter, whom: Foe, load: &shot::Load, share: i32, from: Source) {
    shot::strike_one(w, Some(me.id), me.keeper, whom, load, share, from);
}

fn tricks(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, blow: &Blow, row: &AttackRow) {
    let kind = rules.kind(me.kind);
    // In a heap, in the floor, between two places, in her own smoke: until it is about to stand there again nothing can hit it.
    let slips = match row.kind {
        AttackKind::OnSelf => kind.has(Trick::Dives) || kind.has(Trick::OnlyRises) || kind.has(Trick::Blinks),
        _ => kind.has(Trick::Steals) && row.status == Some(Status::Blind),
    };
    if slips {
        let tick = w.tick;
        let left = (blow.began + u32::from(row.length)).saturating_sub(tick);
        if let Some(c) = w.creatures.get_mut(me.id) {
            c.body.effects.push(Affliction { status: Status::Away, until: tick + (left * 2 / 3).max(2), power: 0, by: None });
        }
    }
    if kind.has(Trick::CallsGang)
        && let Some(foe) = blow.foe
    {
        mind::call(w, rules, field, me, foe);
    }
    if kind.has(Trick::Blinks) {
        let Some(c) = w.creatures.get(me.id) else { return };
        let who = c.traveller(rules);
        let to = moves::away_tile(w, field, me, who, 4, None).map(Tile::middle);
        if let (Some(to), Some(c)) = (to, w.creatures.get_mut(me.id)) {
            // At once: `was` goes along, or the view would draw it sliding.
            (c.walk.at, c.walk.was, c.walk.last) = (to, to, to);
            c.walk.path.clear();
            c.walk.sought = None;
        }
    }
    if kind.has(Trick::RaisesDead)
        && let Some(bones) = rules.find("boneguard")
    {
        let level = w.creatures.get(me.id).map_or(1, |c| c.level);
        for (id, at, was) in pick::corpses(w, me.at, row.radius.max(pick::WAKES)).into_iter().take(RAISES) {
            if let Some(t) = w.things.get_mut(id) {
                t.gone = true;
                w.asks.arrive.push(Arrive { kind: bones, level: was.min(level).max(2) / 2, keeper: me.keeper, at });
            }
        }
    }
}
