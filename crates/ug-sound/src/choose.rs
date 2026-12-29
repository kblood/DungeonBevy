//! What happened, as sounds. Knows the contract, not the engine.

use crate::{
    bank::Cue,
    dsp::Chance,
    voices::{armoured, bony, throat_of},
};
use ug_contract::{
    ANYBODY, Act, AttackKind, CreatureId, Element, Event, Foe, HEROES, Keeper, KindId, News, Pos, Rules, Slot, Source, SpellKind, ThingKind, Tile,
    TrapKind, World,
};

#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub cue: Cue,
    /// `None` is heard everywhere.
    pub at: Option<Pos>,
    pub loud: f32,
    pub pitch: f32,
}

pub struct Ear<'a> {
    pub world: &'a World,
    pub rules: &'a Rules,
    pub me: Keeper,
    /// Which of the people of that dungeon.
    pub person: u8,
    pub dice: &'a mut Chance,
    /// Where each keeper's Ember stood: a fallen one is gone from the world, but it was there a tick before.
    pub cores: [Option<Tile>; HEROES.0 as usize],
    pub out: Vec<Play>,
}
impl Ear<'_> {
    pub fn play(&mut self, cue: Cue, at: Option<Pos>, loud: f32, pitch: f32) {
        self.out.push(Play { cue, at, loud, pitch });
    }
    fn here(&mut self, cue: Cue, at: Pos, loud: f32) {
        self.play(cue, Some(at), loud, 1.0);
    }
    fn chance(&mut self, share: f32) -> bool {
        self.dice.unit() < share
    }
    fn say_kind(&mut self, kind: KindId, at: Pos, loud: f32, pitch: f32) {
        let Some(row) = self.rules.kinds.get(usize::from(kind.0)) else { return };
        let (throat, own) = throat_of(&row.id, row.hero, row.radius);
        self.play(Cue::Say(throat), Some(at), loud, own * pitch);
        if bony(&row.id) {
            self.here(Cue::Bones, at, loud * 0.6);
        }
    }
    pub fn say(&mut self, who: CreatureId, loud: f32, pitch: f32) {
        if let Some(c) = self.world.creatures.get(who) {
            self.say_kind(c.kind, c.walk.at, loud, pitch);
        }
    }
    fn place(&self, who: CreatureId) -> Option<Pos> {
        Some(self.world.creatures.get(who)?.walk.at)
    }

    pub fn hear(&mut self, event: &Event) {
        let me = self.me;
        match *event {
            Event::Stroke { at, act, .. } => {
                let (cue, loud) = match act {
                    Act::Dig => (Cue::Pick, 0.36),
                    Act::Mine => (Cue::Mine, 0.38),
                    Act::Claim => (Cue::Tile, 0.24),
                    Act::Fortify | Act::Install => (Cue::Hammer, 0.32),
                    Act::Craft => (Cue::Anvil, 0.36),
                    Act::Study => (Cue::Page, 0.35),
                    Act::Train => (Cue::Thud, 0.26),
                    _ => return,
                };
                self.here(cue, at.middle(), loud);
            }
            Event::Dug(t, _) => self.here(Cue::Crumble, t.middle(), 0.65),
            Event::Claimed(t, k) => self.here(if k == me { Cue::Chime } else { Cue::Tile }, t.middle(), 0.24),
            Event::Built(room, k) if k == me => {
                if let Some(t) = self.world.rooms.get(room).and_then(|r| r.tiles.get(r.tiles.len() / 2)) {
                    self.here(Cue::Built, t.middle(), 0.7);
                }
            }
            Event::Sold(t, k) if k == me => self.here(Cue::Coins, t.middle(), 0.6),
            Event::Came(who, _) => {
                if let Some(at) = self.place(who) {
                    self.here(Cue::Rumble, at, 0.55);
                }
                self.say(who, 0.7, 1.0);
            }
            Event::Left(who, _) => self.say(who, 0.6, 0.8),
            Event::LevelUp(who) => {
                if let Some(at) = self.place(who) {
                    self.here(Cue::LevelUp, at, 0.5);
                }
            }
            Event::Swing { who, slot } => self.swing(who, slot),
            Event::Strike { from, who, aim, .. } => self.strike(from, who, aim),
            Event::Shot(id) => {
                if let Some(thing) = self.world.things.get(id)
                    && let ThingKind::Shot { from, .. } = thing.kind
                {
                    self.shot(from, thing.at);
                }
            }
            Event::Hit { whom, harm, element, at } if harm > 0 => self.hit(whom, harm, element, at),
            Event::Healed { whom, by } if by > 0 => {
                if let Some(at) = self.place(whom) {
                    self.here(Cue::Heal, at, 0.28);
                }
            }
            Event::Missed(who) => {
                if let Some(at) = self.place(who) {
                    self.play(Cue::Swing, Some(at), 0.25, 1.2);
                }
            }
            Event::Downed(who, at) => {
                self.say(who, 0.8, 0.76);
                self.here(Cue::Drop, at, 0.6);
            }
            Event::Died { kind, at, .. } => {
                if self.rules.kinds.get(usize::from(kind.0)).is_some_and(|k| bony(&k.id)) {
                    self.here(Cue::Bones, at, 0.7);
                } else {
                    self.play(Cue::Dusk, Some(at), 0.2, 1.3);
                }
            }
            Event::Jailed(who, _) => {
                if let Some(at) = self.place(who) {
                    self.here(Cue::Bars, at, 0.8);
                }
                self.say(who, 0.5, 0.95);
            }
            Event::Withered { at, .. } => {
                self.play(Cue::Bones, Some(at), 0.9, 0.85);
                self.play(Cue::Dusk, Some(at), 0.35, 0.9);
            }
            Event::Turned(who, _) => {
                if let Some(at) = self.place(who) {
                    self.here(Cue::Turned, at, 0.7);
                    self.here(Cue::Giggle, at, 0.7);
                }
            }
            Event::BrokeOut(who, k) => {
                if let Some(at) = self.place(who) {
                    self.play(Cue::Bars, Some(at), 0.9, 1.15);
                }
                if k == me {
                    self.play(Cue::Alarm, None, 0.35, 1.0);
                }
            }
            Event::Picked(k, who) if k == me => {
                self.play(Cue::Lift, None, 0.3, 1.0);
                self.say(who, 0.6, 1.25);
            }
            Event::Dropped(k, who, at) if k == me => {
                self.here(Cue::Drop, at, 0.6);
                self.say(who, 0.5, 1.05);
            }
            Event::Scolded(who) => {
                if let Some(at) = self.place(who) {
                    self.play(Cue::Bars, Some(at), 0.3, 1.9);
                }
                self.say(who, 0.6, 1.2);
            }
            Event::TrapSprung(_, kind, at) => match kind {
                TrapKind::Gong => self.here(Cue::Gong, at, 0.9),
                TrapKind::Dart => self.here(Cue::Spring, at, 0.6),
                TrapKind::Gas => self.here(Cue::Hiss, at, 0.7),
                TrapKind::Frost => self.here(Cue::Frost, at, 0.8),
                TrapKind::Boulder => {
                    self.play(Cue::Rumble, Some(at), 1.0, 1.35);
                    self.here(Cue::Crumble, at, 0.6);
                }
                TrapKind::Snap => self.play(Cue::Spring, Some(at), 0.7, 0.8),
            },
            Event::DoorBroken(t) => self.here(Cue::Splinter, t.middle(), 0.95),
            Event::CoreHit(k) => {
                if k == me {
                    self.play(Cue::Alarm, None, 0.6, 1.0);
                }
                if let Some(t) = self.world.core(k) {
                    self.play(Cue::Heart, Some(t.middle()), 1.0, 1.3);
                }
            }
            // Loud for my own Ember, one in sight, or any in a game alone; another's, out of sight, is far away and soft.
            Event::CoreLost(k) => {
                let at = self.world.core(k).or_else(|| self.cores.get(usize::from(k.0)).copied().flatten());
                let seen = at.is_some_and(|t| self.world.map[t].seen.has(me));
                if self.world.company.alone() || k == me || seen {
                    self.play(Cue::Blast, None, 0.8, 0.8);
                } else if let Some(t) = at {
                    self.play(Cue::Blast, Some(t.middle()), 0.25, 0.8);
                }
            }
            Event::Payday(k, ..) if k == me => self.play(Cue::Payday, None, 0.5, 1.0),
            Event::GoldBanked(k, _, t) if k == me => self.here(Cue::Coins, t.middle(), 0.45),
            Event::Learned(k, _) if k == me => self.play(Cue::Learned, None, 0.5, 1.0),
            Event::Refused(k, person, _) if k == me && (person == self.person || person == ANYBODY) => self.play(Cue::Refused, None, 0.45, 1.0),
            Event::Alarm(k, _, news) if k == me => match news {
                News::CoreUnderAttack => self.play(Cue::Alarm, None, 0.7, 1.0),
                News::UnderAttack | News::WallBroken => self.play(Cue::Gong, None, 0.4, 1.2),
                // The horn of WaveComes and the bars of BrokeOut say it already.
                News::HeroesCome | News::BreakOut => {}
                _ => self.play(Cue::Chime, None, 0.4, 0.6),
            },
            Event::Escaped(..) => self.play(Cue::Escaped, None, 0.6, 1.0),
            Event::WaveComes { .. } => self.play(Cue::Horn, None, 0.75, 1.0),
            Event::Say(_) => self.play(Cue::Page, None, 0.35, 1.0),
            Event::Over { .. } => self.play(if self.world.won(me) { Cue::Won } else { Cue::Lost }, None, 0.8, 1.0),
            _ => {}
        }
    }

    fn swing(&mut self, who: CreatureId, slot: Slot) {
        let Some(c) = self.world.creatures.get(who) else { return };
        let (at, kind) = (c.walk.at, c.kind);
        let Some(row) = self.rules.kinds.get(usize::from(kind.0)) else { return };
        let (big, melee) = (row.radius > 420, matches!(row.attack(slot).kind, AttackKind::Melee | AttackKind::Leap));
        if melee {
            self.here(if big { Cue::Heave } else { Cue::Swing }, at, 0.4);
        }
        if slot == Slot::Special || self.chance(0.15) {
            self.say_kind(kind, at, if slot == Slot::Special { 0.65 } else { 0.4 }, 1.05);
        }
    }

    fn strike(&mut self, from: Source, who: Option<CreatureId>, aim: Pos) {
        match from {
            Source::Attack(kind, slot) => {
                let Some(row) = self.rules.kinds.get(usize::from(kind.0)) else { return };
                let attack = row.attack(slot);
                match (row.id.as_str(), slot) {
                    ("horncaller", Slot::B | Slot::Special) => return self.play(Cue::Horn, Some(aim), 0.6, 1.4),
                    ("bellfist", Slot::Special) => return self.play(Cue::Gong, Some(aim), 0.7, 1.7),
                    ("graveknight", Slot::Special) => return self.play(Cue::Bones, Some(aim), 0.8, 0.8),
                    ("chestnapper", Slot::Special) => return self.play(Cue::Coins, Some(aim), 0.8, 1.0),
                    ("boneclerk", Slot::Special) => return self.play(Cue::Page, Some(aim), 0.9, 0.9),
                    _ => {}
                }
                let wide = matches!(attack.kind, AttackKind::Area | AttackKind::Cone | AttackKind::Beam) || attack.radius > 0;
                if wide {
                    let at = if attack.kind == AttackKind::Beam { who.and_then(|w| self.place(w)).unwrap_or(aim) } else { aim };
                    self.element(attack.element, at, 0.6, Cue::Blast);
                }
            }
            Source::Spell(spell) => {
                let (cue, loud, pitch) = match spell {
                    SpellKind::Spark => (Cue::Zap, 0.9, 0.8),
                    SpellKind::Firestorm => (Cue::Blast, 0.9, 1.0),
                    SpellKind::Frost => (Cue::Frost, 0.9, 0.9),
                    SpellKind::Mend => (Cue::Heal, 0.6, 1.0),
                    SpellKind::Hurry => (Cue::Cast, 0.6, 1.3),
                    SpellKind::Ward => (Cue::Holy, 0.6, 0.9),
                    SpellKind::Dread => (Cue::Dusk, 0.9, 0.7),
                    SpellKind::CaveIn => (Cue::Crumble, 1.0, 0.7),
                    SpellKind::Reveal => (Cue::Learned, 0.5, 1.2),
                    SpellKind::CallWorker | SpellKind::Possess => (Cue::Cast, 0.7, 1.0),
                };
                self.play(cue, Some(aim), loud, pitch);
                if spell == SpellKind::Firestorm {
                    self.here(Cue::Fire, aim, 0.8);
                }
            }
            // TrapSprung has said it.
            Source::Trap(_) => {}
        }
    }

    fn shot(&mut self, from: Source, at: Pos) {
        match from {
            Source::Attack(kind, slot) => {
                let element = self.rules.kinds.get(usize::from(kind.0)).map_or(Element::Physical, |k| k.attack(slot).element);
                self.element(element, at, 0.4, Cue::Bow);
            }
            Source::Trap(_) => self.here(Cue::Bow, at, 0.5),
            Source::Spell(_) => self.here(Cue::Zap, at, 0.5),
        }
    }

    fn element(&mut self, element: Element, at: Pos, loud: f32, plain: Cue) {
        let cue = match element {
            Element::Physical | Element::None => plain,
            Element::Fire => Cue::Fire,
            Element::Cold => Cue::Frost,
            Element::Poison => Cue::Splat,
            Element::Magic => Cue::Zap,
            Element::Shadow => Cue::Dusk,
            Element::Holy => Cue::Holy,
        };
        self.here(cue, at, loud);
    }

    fn hit(&mut self, whom: Foe, harm: i32, element: Element, at: Pos) {
        let loud = (0.32 + harm as f32 / 90.0).min(0.75);
        let Foe::Creature(id) = whom else {
            return self.here(Cue::Hammer, at, 0.7);
        };
        let Some(c) = self.world.creatures.get(id) else {
            return self.here(Cue::Thud, at, loud);
        };
        let (kind, worst) = (c.kind, c.body.share() < 30);
        let id = self.rules.kinds.get(usize::from(kind.0)).map_or("", |k| k.id.as_str());
        let plain = if armoured(id) { Cue::Clang } else { Cue::Thud };
        if element == Element::Physical && bony(id) {
            self.here(Cue::Bones, at, loud * 0.8);
        }
        self.element(element, at, loud, plain);
        if self.chance(if worst { 0.4 } else { 0.16 }) {
            self.say_kind(kind, at, 0.5, 1.12);
        }
    }
}
