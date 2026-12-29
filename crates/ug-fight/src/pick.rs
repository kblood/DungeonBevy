//! Whom to fight, and with which blow.

use crate::field::{Field, Fighter, Place, clear, main_shot, thing_place};
use crate::heart;
use ug_contract::*;

/// Lower is better; all in parts of a tile.
const CROWDED: i32 = ONE;
const FULL_RING: usize = 6;
const HIT_ME: i32 = 3 * ONE / 2;
const KEEP: i32 = 5 * ONE / 4;
const EASY_PREY: i32 = 3 * ONE;
const CASTER: i32 = 5 * ONE;
const NOT_WORTH: i32 = 3 * ONE;
const PROTECT: i32 = 5 * ONE / 2;
const CORE_LAST: i32 = 5 * ONE / 2;
/// Who knows about traps goes for those of others so far away, when nobody who moves is nearer.
const TRAPS: i32 = 6 * ONE;
/// The dead hear a graveknight from so far.
pub const WAKES: i32 = 4 * ONE;

/// How far it sees now, in parts.
pub fn sight(c: &Creature, rules: &Rules) -> i32 {
    let tiles = i32::from(rules.kind(c.kind).sight);
    match () {
        _ if c.body.has(Status::Blind) => ONE,
        _ if c.act == Act::Sleep => 3 * ONE / 2,
        _ => tiles * ONE,
    }
}

/// Whether it can get there on foot, breaking doors.
pub fn can_reach(w: &World, rules: &Rules, c: &Creature, to: Tile) -> bool {
    let who = Traveller { breaks: true, ..c.traveller(rules) };
    w.links.joined(&w.map, who, c.tile(), to)
}

/// The best foe in sight within `far` parts.
pub fn foe(w: &World, rules: &Rules, field: &Field, me: &Fighter, far: i32) -> Option<Foe> {
    let c = w.creatures.get(me.id)?;
    let kind = rules.kind(me.kind);
    let shuns = c.fight.shuns.filter(|s| s.1 > w.tick).map(|s| s.0);
    let hit_by = c.fight.hit_by.filter(|h| h.1 + 60 > w.tick).map(|h| h.0);
    let shot = main_shot(kind).map_or(0, |s| kind.attack(s).reach);
    let mut best: Vec<(i32, Foe, Pos)> = Vec::new();
    let mut weigh = |f: &Fighter| {
        let foe = Foe::Creature(f.id);
        if f.unseen || f.away || shuns == Some(foe) {
            return;
        }
        let mut score = me.at.dist(f.at) - me.radius - f.radius;
        if !me.ranged {
            let there = field.others_on(me, foe).filter(|o| !o.ranged).count();
            score += there as i32 * CROWDED + if there >= FULL_RING { 8 * ONE } else { 0 };
        }
        score -= if hit_by == Some(f.id) { HIT_ME } else { 0 };
        score -= if c.fight.foe == Some(foe) { KEEP } else { 0 };
        score += if f.runs || f.worker { NOT_WORTH } else { 0 };
        if kind.has(Trick::HuntsCasters) && f.ranged {
            score -= CASTER;
        }
        // Thieves and other sly ones look for who is nearly beaten; the others do so a little.
        if kind.has(Trick::Steals) {
            score += f.share * EASY_PREY / 100;
        } else {
            score += f.share * EASY_PREY / 300;
        }
        // Whoever beats a hurt friend comes first.
        if !me.worker && heart::victim(field, me, f).is_some() {
            score -= PROTECT;
        }
        best.push((score, foe, f.at));
    };
    field.foes(w, me, far).for_each(&mut weigh);
    // Whoever hit it from the dark is known as well.
    if let Some(f) = hit_by.and_then(|id| field.get(id)).filter(|f| w.foes(me.keeper, f.keeper))
        && (far..far.max(12 * ONE)).contains(&me.at.dist(f.at))
    {
        weigh(f);
    }
    for k in (0..OWNERS as u8).map(Keeper).filter(|k| w.foes(me.keeper, *k)) {
        let Some(id) = w.state(k).core else { continue };
        let Some(p) = thing_place(w, id) else { continue };
        let d = me.at.dist(p.at) - me.radius - p.radius;
        if d < far && shuns != Some(Foe::Thing(id)) {
            best.push((d + CORE_LAST, Foe::Thing(id), p.at));
        }
    }
    // The town's own have an errand for this, in `ug-invade`.
    if kind.has(Trick::Disarms) && me.keeper < HEROES {
        for (id, t) in w.things.iter().filter(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Trap { .. }) && w.foes(me.keeper, t.owner)) {
            let d = me.at.dist(t.at);
            if d < far.min(TRAPS) && shuns != Some(Foe::Thing(id)) {
                best.push((d + CORE_LAST, Foe::Thing(id), t.at));
            }
        }
    }
    best.sort_by_key(|b| b.0);
    let sees = |at: Pos, foe: Foe| clear(&w.map, me.at, at) || matches!(foe, Foe::Creature(id) if hit_by == Some(id));
    let gets = |at: Pos| me.at.dist(at) < shot || can_reach(w, rules, c, at.tile());
    best.into_iter().take(8).find(|(_, foe, at)| sees(*at, *foe) && gets(*at)).map(|b| b.1)
}

/// What the situation is, for choosing a blow.
pub struct Sees {
    pub foe: Option<Foe>,
    pub place: Place,
    /// From edge to edge.
    pub gap: i32,
    pub clear: bool,
}

pub fn helps(row: &AttackRow) -> bool {
    row.power < 0 || matches!(row.status, Some(Status::Heal | Status::Rally | Status::Haste | Status::Shield))
}

/// The blow that makes sense now.
pub fn slot(w: &World, rules: &Rules, field: &Field, me: &Fighter, s: &Sees) -> Option<Slot> {
    let c = w.creatures.get(me.id)?;
    let kind = rules.kind(me.kind);
    // The same luck for most of a second, or a chance asked every tick would soon be a certainty.
    let mut dice = Dice::at(w.seed, (w.tick + me.id.0) / 16, Stream::Fight, me.id.0);
    let ready = |s: Slot| c.level >= kind.attack(s).level && c.fight.ready[s as usize] <= w.tick;
    [(Slot::Special, dice.below(100)), (Slot::B, dice.below(100)), (Slot::A, 0)]
        .into_iter()
        .find(|(slot, luck)| ready(*slot) && fits(w, field, me, c, kind, *slot, *luck, s))
        .map(|f| f.0)
}

fn fits(w: &World, field: &Field, me: &Fighter, c: &Creature, kind: &KindRow, slot: Slot, luck: u32, s: &Sees) -> bool {
    let row = kind.attack(slot);
    let main = slot == Slot::A || main_shot(kind) == Some(slot);
    let creature = matches!(s.foe, Some(Foe::Creature(_)));
    let round = |at: Pos| field.foes_at(w, me.keeper, at, row.radius + ONE / 4).count();
    if slot == Slot::Special && kind.has(Trick::Blinks) {
        return field.foes(w, me, 2 * ONE).any(|f| !f.ranged);
    }
    if helps(row) {
        return match row.status {
            _ if row.power < 0 || row.status == Some(Status::Heal) => worst_friend(w, field, me, row.radius).is_some(),
            Some(Status::Shield) => c.body.hurt_at + 30 > w.tick && c.body.hurt_at > 0 && me.share < 85 && !c.body.has(Status::Shield),
            _ if c.body.has(Status::Rally) || !creature => false,
            _ if row.kind == AttackKind::OnSelf => s.gap < 3 * ONE,
            // Itself is one of them. A whistle is for those who are not here yet.
            _ => {
                let far = if kind.has(Trick::CallsGang) { crate::mind::HEARS } else { row.radius };
                s.gap < 6 * ONE && field.friends(w, me, far).filter(|f| !f.worker).count() >= 2
            }
        };
    }
    // The great blow is wasted on one who falls at the next small one.
    if slot == Slot::Special
        && let Some(Foe::Creature(id)) = s.foe
        && field.get(id).is_some_and(|f| f.share < 15)
        && round(s.place.at) < 2
        && !kind.has(Trick::RaisesDead)
    {
        return false;
    }
    let reaches = s.gap <= row.reach && s.clear;
    match row.kind {
        AttackKind::OnSelf => c.body.hurt_at + 20 > w.tick && me.share < 60,
        AttackKind::Area if slot == Slot::Special && kind.has(Trick::RaisesDead) && !corpses(w, me.at, row.radius.max(WAKES)).is_empty() => true,
        AttackKind::Area if row.reach == 0 => s.gap <= row.radius * 3 / 4 && (luck < 30 || round(me.at) >= 2),
        AttackKind::Area => reaches && (luck < 40 || round(s.place.at) >= 2),
        AttackKind::Cone => s.gap <= row.reach * 4 / 5 && s.clear && (luck < 45 || round(s.place.at) >= 2),
        AttackKind::Leap => reaches && s.gap > ONE / 2 && !c.body.has(Status::Root),
        // A net is for feet that still walk.
        AttackKind::Projectile | AttackKind::Beam if row.power == 0 => reaches && creature && luck < 60,
        AttackKind::Projectile | AttackKind::Beam => reaches && (main || s.gap > ONE && luck < 70 || luck < 25),
        AttackKind::Melee => reaches && (main || luck < 65),
    }
}

/// The friend who needs healing most, near enough.
pub fn worst_friend<'a>(w: &'a World, field: &'a Field, me: &Fighter, parts: i32) -> Option<&'a Fighter> {
    field.friends(w, me, parts).filter(|f| f.share < 70 && !f.away).min_by_key(|f| (f.share, f.id))
}
pub fn corpses(w: &World, at: Pos, parts: i32) -> Vec<(ThingId, Tile, u8)> {
    let near = |t: &Thing| !t.gone && t.at.dist(at) <= parts;
    let mut all = Vec::new();
    for (id, t) in w.things.iter() {
        if let ThingKind::Corpse { level, .. } = t.kind
            && near(t)
        {
            all.push((id, t.at.tile(), level));
        }
    }
    all
}
