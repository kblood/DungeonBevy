//! What others tell us of a creature: reasons for its mood, and experience.

use crate::feels;
use ug_contract::*;

const MOST_LEVEL: u8 = 10;
const MOST_REASONS: usize = 8;
/// Mood with no reason for anything else.
pub const CONTENT: i32 = 600;

/// The same reason again takes the place of the old one.
pub fn because(life: &mut Life, why: Reason, amount: i32, until: u32) {
    life.reasons.retain(|r| r.0 != why);
    if amount == 0 {
        return;
    }
    if life.reasons.len() >= MOST_REASONS
        && let Some(least) = (0..life.reasons.len()).min_by_key(|i| life.reasons[*i].1.unsigned_abs())
    {
        life.reasons.remove(least);
    }
    life.reasons.push((why, amount.clamp(-1000, 1000) as i16, until));
}
/// The same reason again adds up, to `most`.
fn piles(life: &mut Life, why: Reason, amount: i32, most: i32, until: u32) {
    let had = life.reasons.iter().find(|r| r.0 == why).map_or(0, |r| i32::from(r.1));
    let sum = (had + amount).clamp(-most, most);
    because(life, why, sum, until);
}

pub fn answer(w: &mut World, rules: &Rules, id: CreatureId, what: Mood, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id).filter(|c| !c.gone) else { return };
    let kind = rules.kind(c.kind);
    let life = &mut c.life;
    // What even those without moods notice.
    match what {
        Mood::Learned(xp) => return learn(rules, id, c, xp, out),
        Mood::Dropped => (life.dropped, life.think_at) = (true, tick),
        Mood::WonFight => life.joy = tick + secs(6),
        Mood::Scolded if life.plan == Plan::Sleep => {
            life.barred.push((Plan::Sleep, tick + secs(20)));
            (life.plan, life.until, life.think_at) = (Plan::Idle, 0, tick);
        }
        // Whoever quarrels or plays instead of working stops at once.
        Mood::Scolded if life.plan == Plan::Whim => (life.plan, life.whim, life.until, life.think_at) = (Plan::Idle, None, 0, tick),
        _ => {}
    }
    if !feels(kind, c.keeper) {
        return;
    }
    match what {
        Mood::Scolded => piles(life, Reason::Scolded, -60, 300, tick + secs(90)),
        Mood::HeldLong => piles(life, Reason::HeldLong, -40, 200, tick + secs(60)),
        Mood::Gift(gold) => {
            let pay = kind.pay.max(1);
            let much = 100 + 250 * u32::from(gold).min(pay) / pay;
            because(life, Reason::Gift, much as i32, tick + secs(180));
        }
        Mood::WonFight => because(life, Reason::WonFight, 100, tick + secs(90)),
        Mood::SawDeath => piles(life, Reason::LostFriend, -80, 240, tick + secs(120)),
        Mood::Paid => {
            life.reasons.retain(|r| r.0 != Reason::Unpaid);
            because(life, Reason::Paid, 150, tick + secs(120));
        }
        Mood::Unpaid => because(life, Reason::Unpaid, -250, tick + secs(60)),
        Mood::Possessed => because(life, Reason::Possessed, 100, tick + secs(120)),
        Mood::Dropped | Mood::Learned(_) => {}
    }
}

pub fn learn(rules: &Rules, id: CreatureId, c: &mut Creature, xp: u16, out: &mut Vec<Event>) {
    if c.level >= MOST_LEVEL {
        return;
    }
    c.life.xp += u32::from(xp);
    loop {
        let need = rules.base.xp.max(1) * u32::from(c.level.max(1));
        if c.level >= MOST_LEVEL || c.life.xp < need {
            break;
        }
        c.life.xp -= need;
        let health = rules.kind(c.kind).health;
        let (old, new) = (rules.grown(c.kind, health, c.level), rules.grown(c.kind, health, c.level + 1));
        // In proportion, because a creature that has split has only half.
        let full = (i64::from(c.body.full) * i64::from(new) / i64::from(old.max(1))) as i32;
        if c.driver != Driver::Down {
            c.body.health += full - c.body.full;
        }
        c.body.full = full;
        c.level += 1;
        out.push(Event::LevelUp(id));
    }
    if c.level >= MOST_LEVEL {
        c.life.xp = 0;
    }
}
