//! What all blows, shots, traps and spells of a tick do to bodies, doors and the Ember, together; and what goes on by itself.

use crate::field::Field;
use crate::{down, mind, moves};
use ug_contract::*;

/// Not pushed or pulled again so soon, nor held fast after it was held: nobody shall be a ball or a statue.
const FIRM: u32 = secs(4);
const STEADY: u32 = secs(4);
/// Ticks a push lasts in the air.
const PUSHED: u8 = 5;
const DOOR_ARMOUR: i32 = 20;
/// So many times the harm to a door by one who has no patience with doors, and to a trap by one who knows how it was put together.
const BREAKER: i32 = 3;
const SAME_NEWS: u32 = secs(30);

/// What the power of a status is when it comes from an attack. `full` is the harm of the kind at its level, `harm` that of the hit.
pub fn power_of(status: Status, full: i32, harm: i32, light: bool) -> i32 {
    match status {
        Status::Slow => 60,
        Status::Haste => 140,
        Status::Poison => (full / 4).max(1),
        Status::Burn => (full * 3 / 10).max(1),
        Status::Heal => (full * 4 / 10).max(1),
        Status::Shield => (full * 3).max(12),
        Status::Drain => harm,
        // How far it is thrown; an everyday blow only shoves.
        Status::Push | Status::Pull => ONE * if light { 45 } else { 110 } / 100,
        _ => 0,
    }
}
/// Hundredths of its usual pace, for strikes; `ug-land` does the same for the feet.
pub fn pace(body: &Body) -> u32 {
    let of = |e: &Affliction| if matches!(e.status, Status::Slow | Status::Haste) { e.power.clamp(25, 200) as u32 } else { 100 };
    body.effects.iter().map(of).fold(100, |a, b| a * b / 100).clamp(25, 200)
}

/// Effects end, poison works. (Sleepers are mended by `ug-life`, captives by `ug-cells`.)
pub fn time(w: &mut World, rules: &Rules) {
    let tick = w.tick;
    let mut hurts = Vec::new();
    for (id, c) in w.creatures.iter_mut() {
        let held = |b: &Body| b.has(Status::Stun) || b.has(Status::Root) || b.has(Status::Fear);
        let before = !c.body.effects.is_empty() && held(&c.body);
        c.body.effects.retain(|e| e.until > tick && (e.status != Status::Shield || e.power > 0));
        if before && !held(&c.body) {
            c.fight.steady_until = tick + STEADY;
        }
        if !(tick + id.0).is_multiple_of(HZ) || !c.about() {
            continue;
        }
        for e in &c.body.effects {
            let (harm, element) = match e.status {
                Status::Poison => (e.power, Element::Poison),
                Status::Burn => (e.power, Element::Fire),
                Status::Heal => (-e.power, Element::None),
                _ => continue,
            };
            hurts.push(Hurt { whom: Foe::Creature(id), harm, element, by: e.by, from: None, keeper: NOBODY });
        }
    }
    w.asks.hurt.extend(hurts);
    if tick.is_multiple_of(HZ) {
        mend_cores(w, rules);
    }
}
fn mend_cores(w: &mut World, rules: &Rules) {
    for (k, id) in w.keepers.iter().enumerate().filter_map(|(k, s)| Some((Keeper(k as u8), s.core?))).collect::<Vec<_>>() {
        let Some(at) = w.things.get(id).map(|t| t.at) else { continue };
        let peace = !w.crowd.near(at, 6 * ONE).any(|(c, _)| w.creatures.get(c).is_some_and(|c| w.foes(c.keeper, k)));
        if peace
            && let Some(Thing { kind: ThingKind::Core { health }, .. }) = w.things.get_mut(id)
            && *health > 0
        {
            *health = (*health + rules.base.core_heals).min(rules.base.core.max(*health));
        }
    }
}

pub fn settle(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let mut hurts = std::mem::take(&mut w.asks.hurt);
    let afflicts = std::mem::take(&mut w.asks.afflict);
    // Drains and healing at once are harm, too.
    for a in &afflicts {
        if a.status == Status::Drain
            && let Some(by) = a.by
            && w.creatures.get(a.whom).is_some_and(can_suffer)
        {
            hurts.push(Hurt {
                whom: Foe::Creature(by),
                harm: -(a.power / 2).max(1),
                element: Element::None,
                by: None,
                from: None,
                keeper: NOBODY,
            });
        }
    }
    if !hurts.is_empty() {
        news(w, &hurts, out);
    }
    let mut struck: Vec<(CreatureId, Option<CreatureId>)> = Vec::new();
    let mut nr = 0;
    while let Some(h) = hurts.get(nr).copied() {
        nr += 1;
        // The same luck for everybody: 85 to 115 hundredths.
        let luck = Dice::at(w.seed, w.tick, Stream::Fight, 0x4000_0000 + nr as u32).between(85, 115);
        match h.whom {
            Foe::Creature(id) => {
                if one(w, rules, id, &h, luck, out) {
                    struck.push((id, h.by));
                }
            }
            Foe::Thing(id) => {
                if let Some(back) = thing(w, rules, id, &h, luck, out) {
                    hurts.push(back);
                }
            }
        }
    }
    if !afflicts.is_empty() {
        let field = Field::of(w, rules);
        for a in &afflicts {
            afflict(w, rules, &field, a, out);
        }
    }
    // Only now, when everything is counted, does it show who is beaten.
    for (id, by) in struck {
        down::check(w, rules, id, by, out);
    }
}
fn can_suffer(c: &Creature) -> bool {
    c.about() && !c.body.has(Status::Away)
}

/// Harm or healing for one. True when it was harmed.
fn one(w: &mut World, rules: &Rules, id: CreatureId, h: &Hurt, luck: i32, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return false };
    if c.gone {
        return false;
    }
    if h.harm < 0 {
        // Healing reaches everybody but those who are down.
        let by = (-h.harm).min(c.body.full - c.body.health);
        if by > 0 && c.driver != Driver::Down {
            c.body.health += by;
            out.push(Event::Healed { whom: id, by });
        }
        return false;
    }
    if !can_suffer(c) || h.harm == 0 {
        return false;
    }
    let kind = rules.kind(c.kind);
    let armour =
        if matches!(h.element, Element::Magic | Element::Shadow | Element::Holy | Element::None) { 0 } else { i32::from(kind.armour) };
    let mut harm = h.harm * luck / 100 * 100 / (100 + armour);
    if h.element == Element::Fire && kind.fireproof {
        harm /= 4;
    }
    harm = harm.max(1);
    let whole = harm;
    if let Some(shield) = c.body.effects.iter_mut().find(|e| e.status == Status::Shield) {
        let kept = harm.min(shield.power);
        shield.power -= kept;
        harm -= kept;
    }
    c.body.health -= harm;
    // Poison that works on by itself does not make it flinch or turn round.
    if h.from.is_some() {
        c.body.hurt_at = tick;
        if let Some(by) = h.by {
            c.fight.hit_by = Some((by, tick));
        }
    }
    out.push(Event::Hit { whom: h.whom, harm: whole, element: h.element, at: c.walk.at });
    true
}

/// Doors, traps, the Ember. Gives back what a rune door returns.
fn thing(w: &mut World, rules: &Rules, id: ThingId, h: &Hurt, luck: i32, out: &mut Vec<Event>) -> Option<Hurt> {
    let t = w.things.get(id).filter(|t| !t.gone)?;
    if h.harm <= 0 || h.element == Element::None || w.company.friends(h.keeper, t.owner) {
        return None;
    }
    let can = |trick| h.by.and_then(|b| w.creatures.get(b)).is_some_and(|c| rules.kind(c.kind).has(trick));
    let (breaks, disarms) = (can(Trick::BreaksDoors), can(Trick::Disarms));
    let t = w.things.get_mut(id).filter(|t| !t.gone)?;
    let strong = match t.kind {
        ThingKind::Door { .. } if breaks => BREAKER,
        ThingKind::Trap { .. } if disarms => BREAKER,
        _ => 1,
    };
    let harm = (h.harm * strong * luck / 100 * 100 / (100 + DOOR_ARMOUR)).max(1);
    let (at, owner) = (t.at, t.owner);
    let mut back = None;
    let broken = match &mut t.kind {
        ThingKind::Door { kind, health } => {
            *health -= harm;
            let row = rules.device(Device::Door(*kind));
            if row.power > 0 && h.by.is_some() {
                back = h.by.map(|by| Hurt {
                    whom: Foe::Creature(by),
                    harm: row.power,
                    element: Element::Magic,
                    by: None,
                    from: None,
                    keeper: owner,
                });
            }
            *health <= 0
        }
        ThingKind::Trap { health, .. } => {
            *health -= harm;
            *health <= 0
        }
        ThingKind::Core { health } => {
            let quarter = |h: i32| h * 4 / rules.base.core.max(1);
            let before = *health;
            *health -= harm;
            out.push(Event::CoreHit(owner));
            if before >= rules.base.core || quarter(before) != quarter(*health) {
                out.push(Event::Alarm(owner, at.tile(), News::CoreUnderAttack));
            }
            *health <= 0
        }
        _ => return None,
    };
    t.gone = broken;
    let kind = t.kind;
    out.push(Event::Hit { whom: h.whom, harm, element: h.element, at });
    if broken {
        match kind {
            ThingKind::Door { .. } => {
                w.asks.land.push(LandAsk::Latch { at: at.tile(), latch: Latch::None });
                out.push(Event::DoorBroken(at.tile()));
            }
            ThingKind::Core { .. } => out.push(Event::CoreLost(owner)),
            _ => {}
        }
    }
    back
}

/// Tells a keeper that his creatures are attacked, when none of them has been for half a minute: so nobody has to remember it.
fn news(w: &World, hurts: &[Hurt], out: &mut Vec<Event>) {
    let mut told = Keepers::default();
    for h in hurts.iter().filter(|h| h.harm > 0 && h.by.is_some()) {
        let Foe::Creature(id) = h.whom else { continue };
        let Some(c) = w.creatures.get(id) else { continue };
        if c.keeper.0 >= HEROES.0 || told.has(c.keeper) {
            continue;
        }
        told.set(c.keeper, true);
        let lately = |c: &Creature| c.body.hurt_at > 0 && c.body.hurt_at + SAME_NEWS > w.tick;
        if !w.creatures.iter().any(|(_, o)| o.keeper == c.keeper && lately(o)) {
            out.push(Event::Alarm(c.keeper, c.tile(), News::UnderAttack));
        }
    }
}

fn afflict(w: &mut World, rules: &Rules, field: &Field, a: &Afflict, out: &mut Vec<Event>) {
    let tick = w.tick;
    let by = a.by.and_then(|b| w.creatures.get(b)).map(|b| (b.walk.at, rules.kind(b.kind).radius));
    let brave = field.get(a.whom).is_some_and(|me| mind::heartened(w, rules, field, me));
    let Some(c) = w.creatures.get(a.whom) else { return };
    let good = matches!(a.status, Status::Heal | Status::Rally | Status::Haste | Status::Shield | Status::Unseen | Status::Scolded);
    if c.gone || c.driver == Driver::Down || !good && !can_suffer(c) {
        return;
    }
    let kind = rules.kind(c.kind);
    match a.status {
        Status::Drain => return,
        Status::Push | Status::Pull => {
            if c.fight.firm_until > tick || c.fight.thrown.is_some() || !can_suffer(c) {
                return;
            }
            let pulls = a.status == Status::Pull;
            let at = c.walk.at;
            // From nobody: backwards.
            let (dir, room) = match by {
                Some((p, r)) if pulls => (Pos { x: p.x - at.x, y: p.y - at.y }, at.dist(p) - r - kind.radius),
                Some((p, _)) if p != at => (Pos { x: at.x - p.x, y: at.y - p.y }, i32::MAX),
                _ => (Pos { x: -c.walk.look.x, y: -c.walk.look.y }, i32::MAX),
            };
            // The heavy move less.
            let parts = if a.power > 0 { a.power } else { ONE } * (ONE / 4) / kind.radius.max(ONE / 8);
            let parts = if pulls { room.clamp(0, 2 * ONE) } else { parts.min(2 * ONE) };
            let to = moves::slide(&w.map, c.traveller(rules), at, dir, parts, kind.radius);
            if let Some(c) = w.creatures.get_mut(a.whom)
                && to != at
            {
                c.fight.thrown = Some(Thrown { to, left: PUSHED, own: false });
                c.fight.firm_until = tick + FIRM;
                c.fight.step_until = 0;
                out.push(Event::Afflicted(a.whom, a.status));
            }
            return;
        }
        Status::Stun | Status::Root | Status::Fear => {
            let fresh = !c.body.has(a.status);
            if fresh && c.fight.steady_until > tick || a.status == Status::Fear && (brave || kind.flees == 0) {
                return;
            }
        }
        Status::Burn if kind.fireproof => return,
        _ => {}
    }
    if a.ticks == 0 {
        return;
    }
    let Some(c) = w.creatures.get_mut(a.whom) else { return };
    let until = tick + a.ticks;
    match c.body.effects.iter_mut().find(|e| e.status == a.status) {
        // Never adds up: the longer time and the stronger power. Holding effects are not made longer, or a crowd would hold one for ever.
        Some(e) => {
            if !matches!(a.status, Status::Stun | Status::Root | Status::Fear) {
                e.until = e.until.max(until);
            }
            e.power = if a.status == Status::Slow { e.power.min(a.power) } else { e.power.max(a.power) };
            e.by = a.by.or(e.by);
        }
        None => {
            c.body.effects.push(Affliction { status: a.status, until, power: a.power, by: a.by });
            out.push(Event::Afflicted(a.whom, a.status));
        }
    }
    match a.status {
        Status::Stun | Status::Root => c.halt(),
        Status::Fear if matches!(c.driver, Driver::Life | Driver::Work | Driver::Raid | Driver::Fight) => mind::flee(w, a.whom, a.ticks),
        _ => {}
    }
}
