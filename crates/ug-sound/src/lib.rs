//! Sounds and music, all made by ourselves when the program starts. Opens the device only when this run may be heard.
//!
//! `dsp`, `effects`, `voices` and `music` make waves, `bank` is the table of all sounds, `choose` turns events into sounds; here they
//! are played: where in the dungeon, how loud, not too many. Owner: lane `shell`.

#![forbid(unsafe_code)]

mod bank;
mod choose;
mod dsp;
mod effects;
mod music;
mod score;
mod tape;
mod voices;

pub use bank::Cue;
pub use voices::Throat;
use bevy::{
    audio::{AudioPlugin, SpatialScale, Volume},
    prelude::*,
};
use choose::{Ear, Play};
use dsp::Chance;
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Mutex, mpsc},
};
use ug_contract::{Driver, Event, Fate, HEROES, Keeper, Latch, RoomKind, ThingId, ThingKind, Tile};
use ug_view::{Eye, Game, Mode, Options, Rig, Ring, Screen, Show, place};

/// A sound of the film: heard everywhere, loudness from 0 to 1.
#[derive(Message, Clone, Copy, Debug)]
pub struct Noise {
    pub cue: Cue,
    pub loud: f32,
    pub pitch: f32,
}

pub struct SoundPlugin;
impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Noise>();
        // Runs that play by themselves never touch the sound device.
        if app.world().get_resource::<Screen>().is_none_or(|s| s.automatic) {
            if let Some(tape) = tape::Tape::wanted() {
                app.insert_resource(tape)
                    .insert_resource(Bank { made: Mutex::new(mpsc::channel().1), clips: HashMap::new() })
                    .insert_resource(Mind::default())
                    .insert_resource(score::Score::default())
                    .add_systems(Update, (listen, score::conduct).chain().in_set(Show::Sound))
                    .add_systems(Last, tape::keep);
            }
            return;
        }
        if !app.is_plugin_added::<AudioPlugin>() {
            app.add_plugins(AudioPlugin::default());
        }
        let (send, made) = mpsc::channel();
        let work = move || bank::make_all(|cue, file| send.send((cue, file)).is_ok());
        if let Err(e) = std::thread::Builder::new().name("sounds".into()).spawn(work) {
            warn!("no thread for making sounds: {e}");
        }
        app.insert_resource(Bank { made: Mutex::new(made), clips: HashMap::new() })
            .insert_resource(Mind::default())
            .insert_resource(score::Score::default())
            .add_systems(Update, (take_in, listen, score::conduct).chain().in_set(Show::Sound));
    }
}

/// Sounds come in from the thread that makes them.
#[derive(Resource)]
pub(crate) struct Bank {
    made: Mutex<mpsc::Receiver<(Cue, Vec<u8>)>>,
    clips: HashMap<Cue, Vec<Handle<AudioSource>>>,
}
impl Bank {
    /// Begins a sound, or writes it on the tape. `now` is the second it begins.
    fn sound(
        &self,
        commands: &mut Commands,
        tape: Option<&mut tape::Tape>,
        dice: &mut Chance,
        cue: Cue,
        loud: f32,
        speed: f32,
        pan: Option<f32>,
        now: f64,
    ) -> bool {
        if let Some(tape) = tape {
            return tape.sound(cue, dice, loud, speed, pan, now);
        }
        let Some(clip) = self.clip(cue, dice) else { return false };
        let mut one = commands.spawn((AudioPlayer::new(clip), heard(loud, speed, pan), ear_place(pan.unwrap_or(0.0))));
        // The notes of the music do not count as one of the many.
        if !matches!(cue, Cue::Bell | Cue::Pluck) {
            one.insert(Sounding(cue));
        }
        true
    }
    pub(crate) fn clip(&self, cue: Cue, dice: &mut Chance) -> Option<Handle<AudioSource>> {
        let takes = self.clips.get(&cue)?;
        takes.get(dice.below(takes.len())).cloned()
    }
}

/// One sound that is being heard.
#[derive(Component)]
pub(crate) struct Sounding(Cue);

/// Sounds at a time, without the music; the last few places are kept for signals.
const MOST: usize = 20;
/// With so many already heard, only louder ones than this are added: the near and the weighty stay clear in a crowd.
const CROWD: [(usize, f32); 3] = [(15, 0.34), (10, 0.2), (6, 0.1)];

#[derive(Resource)]
struct Mind {
    dice: Chance,
    /// When each sound was last begun.
    last: HashMap<Cue, f64>,
    /// How much of each sound of work there has been lately: ears stop minding it.
    tired: HashMap<Cue, f32>,
    round: u32,
    /// Doors with somebody in them.
    open: BTreeSet<ThingId>,
    next_door: f64,
    next_heart: f64,
    next_murmur: f64,
    next_giggle: f64,
    next_drip: f64,
    /// Where each keeper's Ember stood, as far as the ear last saw it.
    cores: [Option<Tile>; HEROES.0 as usize],
}
impl Default for Mind {
    fn default() -> Self {
        Mind {
            dice: Chance::new(4711),
            last: HashMap::new(),
            tired: HashMap::new(),
            round: u32::MAX,
            open: BTreeSet::new(),
            next_door: 0.0,
            next_heart: 0.0,
            next_murmur: 3.0,
            next_giggle: 0.0,
            next_drip: 5.0,
            cores: [None; HEROES.0 as usize],
        }
    }
}

fn take_in(mut bank: ResMut<Bank>, mut sources: ResMut<Assets<AudioSource>>) {
    let bank = &mut *bank;
    let Ok(made) = bank.made.get_mut() else { return };
    while let Ok((cue, file)) = made.try_recv() {
        bank.clips.entry(cue).or_default().push(sources.add(AudioSource { bytes: file.into() }));
    }
}

/// Of the player's choice from 0 to 10: ears hear in powers.
pub(crate) fn loudness(choice: u8) -> f32 {
    (f32::from(choice.min(10)) / 10.0).powf(1.5)
}

fn listen(
    mut commands: Commands,
    bank: Res<Bank>,
    mut mind: ResMut<Mind>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    rig: Res<Rig>,
    time: Res<Time<Real>>,
    eye: Query<&GlobalTransform, With<Eye>>,
    sounding: Query<&Sounding>,
    mut rings: MessageReader<Ring>,
    mut noises: MessageReader<Noise>,
    mut tape: Option<ResMut<tape::Tape>>,
) {
    let mind = &mut *mind;
    let now = time.elapsed_secs_f64();
    if mind.round != game.round {
        mind.round = game.round;
        mind.open.clear();
        mind.cores = [None; HEROES.0 as usize];
    }
    let mut dice = mind.dice.clone();
    let mut ear = Ear { world: &game.sim, rules: &game.rules, me: game.me, person: game.person, dice: &mut dice, cores: mind.cores, out: Vec::new() };
    for ring in rings.read() {
        let (cue, loud) = match ring {
            Ring::Click => (Cue::Click, 0.5),
            Ring::Hover => (Cue::Hover, 0.14),
            Ring::Open => (Cue::Open, 0.45),
            Ring::Close => (Cue::Close, 0.4),
            Ring::Refused => (Cue::Refused, 0.45),
        };
        ear.play(cue, None, loud, 1.0);
    }
    for n in noises.read() {
        ear.play(n.cue, None, n.loud, n.pitch);
    }
    if *mode != Mode::Title {
        game.events.iter().for_each(|e| ear.hear(e));
    }
    // The menu over a shared game silences nothing.
    if (*mode == Mode::Play || *mode == Mode::Paused && game.shared()) && game.speed > 0 {
        around(mind, &game, &mut ear, now);
    }
    // On the start screen a fire burns in a cave.
    if *mode == Mode::Title && now >= mind.next_heart {
        mind.next_heart = now + 2.0;
        ear.play(Cue::Heart, None, 0.16, 1.0);
        if ear.dice.unit() < 0.3 {
            ear.play(Cue::Drip, None, 0.07, 1.0);
        }
    }
    let Ear { out: plays, .. } = ear;
    mind.dice = dice;
    // A fallen Ember is gone from the world at once: the ear keeps where it stood.
    for k in (0..HEROES.0).map(Keeper) {
        if let Some(t) = game.sim.core(k) {
            mind.cores[usize::from(k.0)] = Some(t);
        }
    }
    let rest = (-time.delta_secs() / 4.0).exp();
    mind.tired.values_mut().for_each(|t| *t *= rest);
    if options.sound == 0 || plays.is_empty() {
        return;
    }

    // As loud as it is where the camera looks; nothing is heard from the dark nobody has seen.
    let right = eye.single().map_or(Vec3::X, |t| *t.right());
    let near = 9.0 + rig.far * 0.35;
    let closeness = (24.0 / rig.far.max(1.0)).clamp(0.55, 1.35);
    let mut ready: Vec<(Play, f32)> = Vec::with_capacity(plays.len());
    for mut p in plays {
        let mut pan = 0.0;
        if let Some(at) = p.at {
            let tile = at.tile();
            if game.map().at(i32::from(tile.x), i32::from(tile.y)).is_none_or(|t| !game.sees(t)) {
                continue;
            }
            let from = place(at) - rig.focus;
            pan = (from.dot(right) / near).clamp(-1.0, 1.0) * 0.8;
            p.loud *= closeness / (1.0 + from.length_squared() / (near * near));
        }
        p.loud /= 1.0 + 0.12 * mind.tired.get(&p.cue).copied().unwrap_or(0.0);
        if p.loud > 0.03 {
            ready.push((p, pan));
        }
    }
    ready.sort_by(|a, b| b.0.loud.total_cmp(&a.0.loud));

    let mut count: HashMap<Cue, usize> = HashMap::new();
    let mut total = 0;
    let taped = tape.iter().flat_map(|t| &t.playing).filter(|p| p.1 > now && !matches!(p.0, Cue::Bell | Cue::Pluck)).map(|p| p.0);
    for cue in sounding.iter().map(|s| s.0).chain(taped) {
        *count.entry(cue).or_default() += 1;
        total += 1;
    }
    // In a crowd everybody is a little quieter, so that the sum stays below what the device can do.
    let volume = loudness(options.sound) * 1.85 / (1.0 + total as f32 / 4.0).sqrt();
    for (p, pan) in ready {
        let (gap, most) = p.cue.limits();
        let same = count.entry(p.cue).or_default();
        let room = if p.at.is_none() { MOST } else { MOST - 4 };
        let drowned = CROWD.iter().find(|c| total >= c.0).is_some_and(|c| p.loud < c.1);
        if total >= room || drowned && p.at.is_some() || *same >= most || mind.last.get(&p.cue).is_some_and(|t| now - t < gap) {
            continue;
        }
        let pitch = p.pitch * if p.at.is_some() { mind.dice.between(0.94, 1.06) } else { 1.0 };
        let pan = p.at.map(|_| pan);
        if !bank.sound(&mut commands, tape.as_deref_mut(), &mut mind.dice, p.cue, p.loud * volume, pitch, pan, now) {
            continue;
        }
        if p.cue.is_work() {
            *mind.tired.entry(p.cue).or_default() += 1.0;
        }
        *same += 1;
        total += 1;
        mind.last.insert(p.cue, now);
    }
}

/// Bevy's stereo is made for ears in the world. We have worked out side and distance ourselves, so the sound sits just in front of
/// ears at the origin (2 to each side; the scale halves it all), where only the side counts.
fn ear_place(pan: f32) -> Transform {
    Transform::from_xyz(2.0 * pan, 0.0, 2.0)
}
pub(crate) fn heard(loud: f32, speed: f32, pan: Option<f32>) -> PlaybackSettings {
    PlaybackSettings {
        // The two ears get about 0.4 each of what sits in the middle.
        volume: Volume::Linear(if pan.is_some() { loud * 2.2 } else { loud }),
        speed: speed.clamp(0.4, 2.5),
        spatial: pan.is_some(),
        spatial_scale: pan.map(|_| SpatialScale::new(0.5)),
        ..PlaybackSettings::DESPAWN
    }
}

/// What is heard without anything special happening: the Ember, doors, a grumble here and there, drops, the parlour.
fn around(mind: &mut Mind, game: &Game, ear: &mut Ear, now: f64) {
    let w = &game.sim;
    if now >= mind.next_heart
        && let Some(core) = w.state(game.me).core.and_then(|id| w.things.get(id))
        && let ThingKind::Core { health } = core.kind
    {
        let share = (health as f32 / game.rules.base.core.max(1) as f32).clamp(0.0, 1.0);
        ear.play(Cue::Heart, Some(core.at), 0.5 + 0.4 * (1.0 - share), 1.15 - 0.15 * share);
        mind.next_heart = now + f64::from(0.75 + 1.25 * share);
    }
    if now >= mind.next_door {
        mind.next_door = now + 0.1;
        for (id, thing) in w.things.iter() {
            if !matches!(thing.kind, ThingKind::Door { .. }) || w.map[thing.at.tile()].latch == Latch::Locked {
                continue;
            }
            if w.crowd.near(thing.at, 760).next().is_none() {
                mind.open.remove(&id);
            } else if mind.open.insert(id) {
                ear.play(Cue::Creak, Some(thing.at), 0.4, 1.0);
            }
        }
    }
    if now >= mind.next_murmur {
        mind.next_murmur = now + f64::from(ear.dice.between(0.9, 2.6));
        let nr = ear.dice.below(w.creatures.len().max(1));
        if let Some((id, c)) = w.creatures.iter().nth(nr)
            && c.driver != Driver::Down
        {
            let asleep = c.act == ug_contract::Act::Sleep;
            ear.say(id, if asleep { 0.14 } else { 0.24 }, if asleep { 0.62 } else { 0.95 });
        }
    }
    if now >= mind.next_giggle {
        mind.next_giggle = now + f64::from(ear.dice.between(1.6, 3.8));
        let tickled = w.creatures.iter().find(|(id, c)| {
            c.captive.is_some_and(|c| c.fate == Fate::Persuade)
                && w.room_at(c.tile()).is_some_and(|(_, r)| r.kind == RoomKind::Parlour)
                && (id.0 + now as u32) % 2 == 0
        });
        if let Some((_, c)) = tickled {
            ear.play(Cue::Giggle, Some(c.walk.at), 0.5, 1.0);
        }
    }
    if now >= mind.next_drip {
        mind.next_drip = now + f64::from(ear.dice.between(3.0, 11.0));
        let loud = ear.dice.between(0.04, 0.1);
        ear.play(Cue::Drip, None, loud, 1.0);
    }
}

/// How much of a fight there is in this frame, for the music.
pub(crate) fn blows(game: &Game) -> usize {
    let mine = |id| game.sim.creatures.get(id).is_some_and(|c| game.sees(c.tile()));
    game.events
        .iter()
        .filter(|e| match e {
            Event::Swing { who, .. } | Event::Downed(who, _) => mine(*who),
            Event::CoreHit(k) => *k == game.me,
            _ => false,
        })
        .count()
}
