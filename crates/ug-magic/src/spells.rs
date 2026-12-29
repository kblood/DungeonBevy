//! Spells: who may cast what where, and what comes of it.

use crate::{eyes, sees};
use ug_contract::*;

/// A click this near to a creature means the creature.
const NEAR: i32 = ONE * 3 / 2;
/// The first blast of a firestorm does so much of its power, in hundredths; the fire on the floor does the rest.
const BLAST: i32 = 50;

/// What the next worker costs this keeper.
pub fn worker_price(w: &World, rules: &Rules, by: Keeper) -> u32 {
    let mine = |c: &Creature| c.keeper == by && c.captive.is_none() && !c.gone && rules.kind(c.kind).worker;
    let have = w.creatures.iter().filter(|(_, c)| mine(c)).count() as u32;
    rules.base.worker_cost + rules.base.worker_more * have.saturating_sub(rules.base.free_workers.into())
}

/// Whether this keeper may cast this spell there now, and why not. `whom` may be `None`: then the nearest fitting creature counts.
pub fn can(w: &World, rules: &Rules, by: Keeper, spell: SpellKind, at: Tile, whom: Option<CreatureId>) -> Result<(), Why> {
    if usize::from(by.0) >= w.keepers.len() || by == HEROES || by == NOBODY {
        return Err(Why::NotKnown);
    }
    let state = w.state(by);
    if !state.knows(Goods::Spell(spell)) {
        return Err(Why::NotKnown);
    }
    if state.magic.ready.get(&spell).is_some_and(|t| *t > w.tick) {
        return Err(Why::TooSoon);
    }
    if state.magic.mana < rules.spell(spell).mana * 10 {
        return Err(Why::NoMana);
    }
    match spell {
        SpellKind::CallWorker => {
            beside_core(w, by).ok_or(Why::NotThere)?;
            if state.stock.gold < worker_price(w, rules, by) { Err(Why::NoGold) } else { Ok(()) }
        }
        // The only one for the dark: that is what it is for.
        SpellKind::Reveal => {
            if at.x < w.map.w && at.y < w.map.h {
                Ok(())
            } else {
                Err(Why::NotThere)
            }
        }
        SpellKind::Possess | SpellKind::Mend | SpellKind::Hurry | SpellKind::Ward | SpellKind::Spark => {
            target(w, by, spell, at, whom).map(|_| ())
        }
        SpellKind::Firestorm | SpellKind::Frost | SpellKind::Dread => {
            if sees(w, by, at) && w.map[at].ground.open() {
                Ok(())
            } else {
                Err(Why::NotThere)
            }
        }
        SpellKind::CaveIn => {
            if sees(w, by, at) && !falls(w, by, at, rules.spell(spell).radius).is_empty() {
                Ok(())
            } else {
                Err(Why::NotThere)
            }
        }
    }
}

/// Harm of the frost spell. Its power is the speed that is left; half as much harm as the blast of the firestorm.
const BITE: i32 = 15;

pub fn cast(
    w: &mut World,
    rules: &Rules,
    by: Keeper,
    spell: SpellKind,
    at: Tile,
    whom: Option<CreatureId>,
    out: &mut Vec<Event>,
) -> Result<(), Why> {
    can(w, rules, by, spell, at, whom)?;
    let row = rules.spell(spell);
    let from = Some(Source::Spell(spell));
    let hurt = |whom, harm, element| Hurt { whom: Foe::Creature(whom), harm, element, by: None, from, keeper: by };
    let afflict = |whom, status| Afflict { whom, status, ticks: row.lasts, power: row.power, by: None };
    let mut who = None;
    let mut place = at.middle();
    match spell {
        SpellKind::CallWorker => {
            let at = beside_core(w, by).ok_or(Why::NotThere)?;
            let price = worker_price(w, rules, by);
            if !w.keeper(by).spend(price) {
                return Err(Why::NoGold);
            }
            w.asks.arrive.push(Arrive { kind: rules.worker(), level: 1, keeper: by, at });
            place = at.middle();
        }
        SpellKind::Reveal => w.asks.land.push(LandAsk::See { at, radius: row.radius, by }),
        SpellKind::Possess | SpellKind::Mend | SpellKind::Hurry | SpellKind::Ward | SpellKind::Spark => {
            let id = target(w, by, spell, at, whom)?;
            let (full, pos) = w.creatures.get(id).map(|c| (c.body.full, c.walk.at)).ok_or(Why::NotThere)?;
            (who, place) = (Some(id), pos);
            match spell {
                SpellKind::Mend => w.asks.hurt.push(hurt(id, -(full * row.power / 100).max(1), Element::Magic)),
                SpellKind::Hurry => w.asks.afflict.push(afflict(id, Status::Haste)),
                SpellKind::Ward => w.asks.afflict.push(afflict(id, Status::Shield)),
                SpellKind::Spark => w.asks.hurt.push(hurt(id, row.power, Element::Magic)),
                _ => eyes::enter(w, rules, by, id),
            }
        }
        SpellKind::Firestorm => {
            let blast = row.power * BLAST / 100;
            let hurts: Vec<Hurt> = foes(w, by, at, row.radius).into_iter().map(|id| hurt(id, blast, Element::Fire)).collect();
            w.asks.hurt.extend(hurts);
            // A burn counts health each second.
            let power = (row.power * HZ as i32 / row.lasts.max(1) as i32).max(1);
            let cloud = ThingKind::Cloud {
                from: Source::Spell(spell),
                status: Status::Burn,
                power,
                radius: wide(row.radius),
                until: w.tick + row.lasts,
                by: None,
            };
            w.add_thing(cloud, place, by);
        }
        SpellKind::Frost | SpellKind::Dread => {
            let cold = spell == SpellKind::Frost;
            let status = if cold { Status::Slow } else { Status::Fear };
            let all = foes(w, by, at, row.radius);
            if cold {
                w.asks.hurt.extend(all.iter().map(|id| hurt(*id, BITE, Element::Cold)));
            }
            w.asks.afflict.extend(all.iter().map(|id| afflict(*id, status)));
        }
        SpellKind::CaveIn => {
            for at in falls(w, by, at, row.radius) {
                w.asks.land.push(LandAsk::Turn { at, ground: Ground::Earth, owner: NOBODY });
            }
        }
    }
    let ready = w.tick + row.wait;
    let magic = &mut w.keeper(by).magic;
    magic.mana = magic.mana.saturating_sub(row.mana * 10);
    magic.ready.insert(spell, ready);
    out.push(Event::Strike { from: Source::Spell(spell), who, at: place, aim: place });
    Ok(())
}

fn wide(tiles: u8) -> i32 {
    i32::from(tiles) * ONE + ONE / 2
}

/// The creature a spell for one falls on.
fn target(w: &World, by: Keeper, spell: SpellKind, at: Tile, whom: Option<CreatureId>) -> Result<CreatureId, Why> {
    let fits = |id: CreatureId| -> Result<CreatureId, Why> {
        let c = w.creatures.get(id).filter(|c| c.about() && sees(w, by, c.tile())).ok_or(Why::NotThere)?;
        match spell {
            SpellKind::Spark if !w.foes(by, c.keeper) || c.body.has(Status::Away) => Err(Why::NotThere),
            SpellKind::Spark => Ok(id),
            _ if c.keeper != by => Err(Why::NotYours),
            SpellKind::Mend if c.body.health >= c.body.full => Err(Why::NotThere),
            SpellKind::Possess if c.driver == Driver::Player => Err(Why::NotThere),
            _ => Ok(id),
        }
    };
    if let Some(id) = whom {
        return fits(id);
    }
    let middle = at.middle();
    let near = w.crowd.near(middle, NEAR).filter(|(id, _)| fits(*id).is_ok());
    near.min_by_key(|(id, p)| (p.dist2(middle), *id)).map(|(id, _)| id).ok_or(Why::NotThere)
}

fn foes(w: &World, by: Keeper, at: Tile, radius: u8) -> Vec<CreatureId> {
    let foe = |id: &CreatureId| w.creatures.get(*id).is_some_and(|c| c.about() && w.foes(by, c.keeper) && sees(w, by, c.tile()));
    w.crowd.near(at.middle(), wide(radius)).map(|(id, _)| id).filter(foe).collect()
}

/// A place for a new worker: own floor round the core, an empty one if there is any.
fn beside_core(w: &World, by: Keeper) -> Option<Tile> {
    let core = w.core(by)?;
    let good = |t: &Tile| *t != core && w.map[*t].ground == Ground::Land && w.map[*t].owner == by && w.map[*t].latch == Latch::None;
    let (x, y) = (i32::from(core.x), i32::from(core.y));
    let tiles: Vec<Tile> =
        (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).filter_map(|(dx, dy)| w.map.at(x + dx, y + dy)).filter(good).collect();
    let empty: Vec<Tile> = tiles.iter().copied().filter(|t| w.crowd.near(t.middle(), ONE / 2).next().is_none()).collect();
    let mut dice = w.dice(Stream::Magic, u32::from(by.0));
    dice.pick(if empty.is_empty() { &tiles } else { &empty }).copied()
}

/// Tiles that a cave-in closes: floor without room, door, thing or creature, bare or one's own.
fn falls(w: &World, by: Keeper, at: Tile, radius: u8) -> Vec<Tile> {
    let r = i32::from(radius);
    let (x, y) = (i32::from(at.x), i32::from(at.y));
    let bare = |t: &Tile| {
        let cell = &w.map[*t];
        let floor = cell.ground == Ground::Path || (cell.ground == Ground::Land && cell.owner == by);
        floor && cell.room.is_none() && cell.latch == Latch::None && cell.seen.has(by) && w.town.entrance != Some(*t)
    };
    let mut tiles: Vec<Tile> =
        (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).filter_map(|(dx, dy)| w.map.at(x + dx, y + dy)).filter(bare).collect();
    for (_, t) in w.things.iter().filter(|(_, t)| !t.gone && !matches!(t.kind, ThingKind::Cloud { .. } | ThingKind::Shot { .. })) {
        tiles.retain(|tile| *tile != t.at.tile());
    }
    // A little wider than the tile: somebody may walk in before the earth comes down at the end of the tick.
    let wide = ONE / 2 + ONE / 3;
    for (id, c) in w.creatures.iter().filter(|(_, c)| !c.gone) {
        if c.driver == Driver::Hand && w.keepers.iter().any(|k| k.magic.hand.contains(&id)) {
            continue;
        }
        tiles.retain(|t| (t.middle().x - c.walk.at.x).abs() > wide || (t.middle().y - c.walk.at.y).abs() > wide);
    }
    tiles
}
