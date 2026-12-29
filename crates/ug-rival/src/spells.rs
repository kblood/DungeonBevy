//! Spells in real fights. A slow keeper comes late.

use crate::{
    note, reaction,
    view::{View, strength},
};
use ug_contract::*;

/// So long after the last blow a fight still counts as one.
const HOT: u32 = secs(3);

pub fn cast(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    let hot = |c: &Creature| c.fight.foe.is_some() && c.body.hurt_at > 0 && w.tick.saturating_sub(c.body.hurt_at) < HOT;
    let mine: Vec<(CreatureId, &Creature)> =
        v.fighters.iter().filter_map(|id| Some((*id, w.creatures.get(*id)?))).filter(|(_, c)| hot(c)).collect();
    // Strangers beside the Ember count as a fight, too, even when nobody is there to fight.
    let close = v.threat_at.filter(|t| t.far(v.core) < 50);
    if mine.is_empty() && close.is_none() {
        mind.fight_since = 0;
        return;
    }
    if mind.fight_since == 0 {
        mind.fight_since = w.tick;
    }
    if w.tick < mind.fight_since + reaction(mind) || w.tick < mind.next_spell {
        return;
    }
    let sees = |c: &Creature| w.map[c.tile()].seen.has(v.me) && !c.body.has(Status::Unseen) && !c.body.has(Status::Away);
    let places: Vec<Pos> = mine.iter().map(|(_, c)| c.walk.at).chain(close.map(Tile::middle)).take(6).collect();
    let mut foes: Vec<CreatureId> = places.iter().flat_map(|p| w.crowd.near(*p, 5 * ONE)).map(|n| n.0).collect();
    foes.sort();
    foes.dedup();
    let foes: Vec<(CreatureId, &Creature)> =
        foes.into_iter().filter_map(|id| Some((id, w.creatures.get(id)?))).filter(|(_, c)| w.foes(c.keeper, v.me) && sees(c)).collect();
    if foes.is_empty() {
        return;
    }
    let friends = |at: Pos, far: i32| mine.iter().filter(|(_, c)| c.walk.at.dist(at) < far).count();
    // The foe with the most others round it.
    let crowd = foes.iter().map(|(id, c)| (foes.iter().filter(|(_, o)| o.walk.at.dist(c.walk.at) < 2 * ONE).count(), *id, c.walk.at));
    let crowd = crowd.max_by_key(|n| (n.0, n.1));
    let strong = |c: &Creature| rules.strength(c.kind, c.level);
    let weak = mine.iter().filter(|(_, c)| c.body.share() < 45).max_by_key(|(id, c)| (strong(c), *id));
    let best = mine.iter().max_by_key(|(id, c)| (strength(rules, c), *id));
    let has = |c: &Creature, s: Status| c.body.has(s);

    let mut wishes: Vec<(SpellKind, Tile, Option<CreatureId>)> = Vec::new();
    if let Some((id, c)) = weak {
        wishes.push((SpellKind::Mend, c.tile(), Some(*id)));
    }
    if let Some((many, _, at)) = crowd
        && many >= 3
    {
        if friends(at, 3 * ONE) == 0 {
            wishes.push((SpellKind::Firestorm, at.tile(), None));
        }
        wishes.push((SpellKind::Frost, at.tile(), None));
        if v.threat > v.force {
            wishes.push((SpellKind::Dread, at.tile(), None));
        }
    }
    // Lightning finishes off the strongest of the hurt ones.
    if let Some((id, c)) = foes.iter().max_by_key(|(id, c)| (c.body.health <= rules.spell(SpellKind::Spark).power, strong(c), *id)) {
        wishes.push((SpellKind::Spark, c.tile(), Some(*id)));
    }
    if let Some((id, c)) = best {
        if !has(c, Status::Shield) && c.body.share() < 85 {
            wishes.push((SpellKind::Ward, c.tile(), Some(*id)));
        }
        if !has(c, Status::Haste) && mine.len() > 1 {
            wishes.push((SpellKind::Hurry, c.tile(), Some(*id)));
        }
    }
    let good = wishes.into_iter().find(|(s, at, whom)| ug_magic::allowed(w, rules, v.me, *s, *at, *whom).is_ok());
    if let Some((spell, at, whom)) = good {
        w.send(v.me, Order::Cast { spell, at, whom });
        mind.next_spell = w.tick + reaction(mind);
        note(mind, w.tick, format!("{spell:?} at {},{}", at.x, at.y));
    }
}
