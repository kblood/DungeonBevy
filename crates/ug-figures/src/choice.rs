//! Which clip a creature plays, and where in it. No engine.

use ug_contract::{Act, Creature, Driver, Fate, HZ, Slot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Idle,
    Walk,
    Run,
    AttackA,
    AttackB,
    Special,
    Hit,
    Death,
    Sleep,
    Eat,
    Work,
    Carried,
    Cheer,
    Spawn,
}
pub const CLIPS: [&str; 14] =
    ["idle", "walk", "run", "attack_a", "attack_b", "special", "hit", "death", "sleep", "eat", "work", "carried", "cheer", "spawn"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// Round and round, so many times as fast as it was made.
    Loop(f32),
    /// Seconds into the clip; stays on the last picture.
    At(f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub clip: Clip,
    /// Another number starts the same clip anew.
    pub key: u32,
    pub pace: Pace,
}
impl Want {
    pub fn round(clip: Clip, rate: f32) -> Want {
        Want { clip, key: 0, pace: Pace::Loop(rate) }
    }
    pub fn at(clip: Clip, key: u32, seconds: f32) -> Want {
        Want { clip, key, pace: Pace::At(seconds) }
    }
}

/// What the choice needs of the model.
#[derive(Clone, Copy, Debug)]
pub struct Gait {
    /// Metres a second at which the feet do not slide.
    pub walk: f32,
    pub run: f32,
    pub seconds: [f32; 14],
}
impl Default for Gait {
    fn default() -> Self {
        Gait { walk: 1.0, run: 3.0, seconds: [1.0; 14] }
    }
}
impl Gait {
    pub fn long(&self, clip: Clip) -> f32 {
        self.seconds[clip as usize].max(0.05)
    }
}

/// What the picture remembers of a creature between two choices.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    pub runs: bool,
    pub lay: bool,
    /// Seconds left of standing up.
    pub rising: f32,
    /// Tick of the last flinch.
    pub flinch: u32,
}
const RISING: f32 = 0.8;

/// `now`: ticks with the part of the next; `pace`: metres a second over the floor; `dt`: seconds of the game since the last call.
pub fn choose(c: &Creature, id: u32, now: f32, pace: f32, dt: f32, gait: &Gait, m: &mut Memory) -> Want {
    let since = |tick: u32| (now - tick as f32).max(0.0) / HZ as f32;
    if c.driver == Driver::Down || c.act == Act::Lie {
        (m.lay, m.rising) = (true, 0.0);
        return Want::at(Clip::Death, c.act_since, since(c.act_since));
    }
    if m.lay {
        (m.lay, m.rising) = (false, RISING);
    }
    if c.driver == Driver::Hand || c.act == Act::Dangle {
        return Want::round(Clip::Carried, 1.0);
    }
    if let Act::Attack(slot) = c.act {
        m.rising = 0.0;
        let clip = match slot {
            Slot::A => Clip::AttackA,
            Slot::B => Clip::AttackB,
            Slot::Special => Clip::Special,
        };
        let began = c.fight.blow.map_or(c.act_since, |b| b.began);
        return Want::at(clip, began, since(began));
    }
    if c.act == Act::Rise {
        return Want::at(Clip::Spawn, c.act_since, since(c.act_since));
    }

    let walks = pace > 0.25 && matches!(c.act, Act::Go | Act::Stand | Act::Guard);
    if walks {
        m.rising = 0.0;
        return stride(c.walk.hurry > 1400, pace, gait, m);
    }
    m.runs = false;
    if m.rising > 0.0 {
        // The fall backwards is a good way to stand up.
        m.rising -= dt;
        return Want::at(Clip::Death, u32::MAX, gait.long(Clip::Death) * (m.rising / RISING).clamp(0.0, 1.0));
    }

    let hurt = c.body.hurt_at;
    if hurt > 0 && hurt >= m.flinch + HZ && since(hurt) < 0.1 {
        m.flinch = hurt;
    }
    if m.flinch > 0 && since(m.flinch) < gait.long(Clip::Hit) && now >= m.flinch as f32 {
        return Want::at(Clip::Hit, m.flinch, since(m.flinch));
    }

    // No two breathe in step.
    let own = 0.92 + (c.seed % 17) as f32 * 0.01;
    match c.act {
        Act::Dig | Act::Mine | Act::Claim | Act::Fortify | Act::Install | Act::Craft | Act::Study | Act::Pray => {
            Want::round(Clip::Work, own)
        }
        Act::Train => {
            // A breath between two blows.
            let (long, t) = (gait.long(Clip::AttackA), since(c.act_since));
            let turn = long + 0.45;
            Want::at(Clip::AttackA, 1, (t % turn).min(long))
        }
        Act::Eat => Want::round(Clip::Eat, own),
        Act::Sleep => Want::round(Clip::Sleep, own),
        Act::Cheer => Want::round(Clip::Cheer, own),
        _ => match c.captive {
            // Tickled in the parlour: laughs, gets its breath back, laughs.
            Some(p) if p.fate == Fate::Persuade && (now / HZ as f32 + id as f32 * 1.7) % 6.0 < 4.0 => Want::round(Clip::Cheer, own),
            Some(p) if p.fate != Fate::Persuade => Want::round(Clip::Idle, own * 0.45),
            _ => Want::round(Clip::Idle, own),
        },
    }
}

/// Walk or run, so fast that the feet stay where they are. Few of the models walk as fast as their creature does, so it is not only
/// the hurry that makes it run.
fn stride(hurries: bool, pace: f32, gait: &Gait, m: &mut Memory) -> Want {
    let (walk, run) = (gait.walk.max(0.2), gait.run.max(0.3));
    let middle = (walk * run).sqrt();
    // Two borders, or it would change its mind at each step.
    m.runs = hurries || pace > middle * if m.runs { 1.0 } else { 1.25 };
    let (clip, made) = if m.runs { (Clip::Run, run) } else { (Clip::Walk, walk) };
    Want::round(clip, (pace / made).clamp(0.45, 2.6))
}

/// Seconds from one clip to the next.
pub fn fade(from: Option<Clip>, to: Clip) -> f32 {
    use Clip::*;
    match (from, to) {
        (None, _) => 0.01,
        (_, AttackA | AttackB | Special | Hit) => 0.1,
        (Some(Walk | Run), Walk | Run) => 0.2,
        (Some(Death), _) | (_, Sleep) => 0.25,
        (_, Spawn) => 0.01,
        _ => 0.16,
    }
}
