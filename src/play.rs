//! Plays without a window and takes pictures, for the farm: a fixed 30 frames a second of game time, as fast as the card draws.
//! Each picture looks at something worth seeing. More arguments than main.rs knows of:
//! `--shots whole,fight,room:den,at:24:20:18:0.3:0.9` what to look at in turn (see [`Look`]; without it by level),
//! `--skip <seconds>` plays so long without drawing first, `--idle` nobody gives orders (else a scripted person plays keeper 0
//! on the levels that need one), `--coarse` long steps between two pictures and small ones only just before each: for computers
//! without a graphics card. `--crowd <n>` fills the dungeon up to so many creatures and lets them dig all round. `--times` takes no
//! pictures but the time of every system ([`crate::times`]); `--every` is then how long the camera stays at one look.
//! `--title` stays on the start screen; `--intro [--from <seconds>]` plays the film before it.
//! `--hands "<script>"` lets scripted hands play with mouse and keys (see `hands.rs`), which
//! also take pictures of their own and move the camera; `--hands-guest "<script>"` is for the one who comes with `--join`.
//! `--host` or `--join` (see main.rs) play a shared game in real time: the scripted person plays the keeper it has at the table, and
//! `--seconds` are seconds of that game. Prints at the ticks of the game go into `smoke.json`, to compare two smokes with each other.
//!
//! The HUD is on the pictures; not with `--bare`, nor where a look begins with `clean:`, as in `clean:fight`.
//!
//! Owner: lane `match`.

use crate::{
    hands::{Hands, HandsPlugin},
    times,
};
use bevy::{
    prelude::*,
    render::render_resource::TextureFormat,
    render::renderer::RenderAdapterInfo,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};
use ug_contract::{Act, Arrive, Creature, CreatureId, Driver, Foe, HEROES, HZ, KindId, Order, Room, RoomKind, ThingKind, Tile};
use ug_figures::Muster;
use ug_sim::player::Player;
use ug_view::{Bare, Eye, Game, Glass, Mode, Rig, Screen, Show, StartGame, TownView, middle, place, tile_at};

/// A shared game that has not ended after this long is given up: the run fails.
const SHARED_LIMIT: Duration = Duration::from_secs(300);
/// A shared game plays on this many game seconds past its goal, so that a guest a little behind comes to the goal before the host leaves.
const SHARED_GRACE: f32 = 4.0;

pub struct PlayPlugin {
    pub start: StartGame,
    pub out: PathBuf,
    /// Game time in all, and between two pictures.
    pub seconds: f32,
    pub every: f32,
}

/// What a picture shows. The camera stands there from the picture before on, so that lights and models have settled.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// `whole`: all that is dug and seen.
    Whole,
    /// `base`: the Ember and what is round it.
    Base,
    /// `fight`: at eye height beside two who fight; another pair each time.
    Fight,
    /// `crowd`: where most of the fighting is, from above.
    Crowd,
    /// `dig`: a worker at work.
    Dig,
    /// `hero`: a hero from the front.
    Hero,
    /// `trap`: a trap or door, another one each time.
    Trap,
    /// `captive`: somebody behind bars.
    Captive,
    /// `room:<kind>`: one of these, close.
    Room(RoomKind),
    /// `town`: the dungeon as the town believes it to be.
    Town,
    /// `muster:<what>:<part>:<row>`: all kinds in rows, doing the same; see [`ug_figures::Muster`].
    Muster(usize),
    /// `at:<x>:<y>:<metres>:<yaw>:<pitch>`: a tile.
    At(Tile, f32, f32, f32),
    /// `fx:<page>:<hundredths>`: many effects side by side, so long after they hit; see `ug_effects::Parade`.
    Effects(u8, i16),
}

#[derive(Resource)]
struct Run {
    start: StartGame,
    out: PathBuf,
    seconds: f32,
    every: f32,
    frames: u32,
    /// Seconds of game time drawn so far.
    clock: f32,
    /// How long this frame is, and whether it may be longer than a thirtieth of a second.
    step: f32,
    coarse: bool,
    taken: u32,
    /// A picture was asked for in the frame before.
    shot: bool,
    skip: u32,
    crowd: usize,
    times: bool,
    looks: Vec<Look>,
    /// Which of them are without HUD.
    clean: Vec<bool>,
    names: Vec<String>,
    /// Whom the camera follows for this picture.
    whom: Option<CreatureId>,
    player: Option<Player>,
    /// Milliseconds of real time between two frames.
    took: Vec<f32>,
    last: Option<Instant>,
    began: Instant,
    busy: u32,
    /// How many pictures of the scripted person are known.
    seen: usize,
    /// Frames since the time was up.
    ending: u32,
    title: bool,
    /// A shared game: the clock is real and the game ends by its own ticks.
    shared: bool,
    /// When the shared game began to play here.
    game_began: Option<Instant>,
    /// The round of the game the scripted person plays.
    player_round: Option<u32>,
    /// Print of the shared world at each tick it was seen at, while it plays.
    prints: BTreeMap<u32, u64>,
    last_tick: u32,
    /// Counters of the table, as they were the last time it was there.
    reading: Option<(ug_view::net::Stats, ug_view::net::Traffic)>,
}
const FRAMES: f32 = 30.0;
/// With `--coarse`: one frame far from a picture, one near it, and how near that is. In seconds.
const LONG: f32 = 0.15;
const SHORT: f32 = 0.1;
const NEAR: f32 = 1.0;
/// Frames for loading models before the game starts, and for the last pictures to be written.
const LOAD: u32 = 90;
const LAST: u32 = 30;
/// These frames after the start and after a picture do not count: pipelines are made, the picture is read back.
const WARM: u32 = 45;
const AFTER_SHOT: u32 = 4;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        let _ = std::fs::create_dir_all(&self.out);
        let args: Vec<String> = std::env::args().skip(1).collect();
        let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
        let level = self.start.level.as_str();
        let mut looks: Vec<Look> = Vec::new();
        let mut clean = Vec::new();
        for s in value("--shots").map(|s| s.split(',')).into_iter().flatten() {
            let s = s.trim();
            if let Some(look) = look_named(s.strip_prefix("clean:").unwrap_or(s)) {
                looks.push(look);
                clean.push(s.starts_with("clean:"));
            }
        }
        if looks.is_empty() {
            looks = looks_of(level);
        }
        app.init_resource::<ug_effects::Parade>();
        let times = args.iter().any(|a| a == "--times");
        if times {
            small_picture(app);
            times::build(app);
        }
        let joins = args.iter().any(|a| a == "--join");
        let script = value("--hands-guest").filter(|_| joins).or(value("--hands"));
        let shared = args.iter().any(|a| a == "--host" || a == "--join");
        // A shared game has the clock of the computer; the scripted person gets its keeper once the game has begun.
        let plays = lived_in(level) && !args.iter().any(|a| a == "--idle") && script.is_none() && !shared;
        if let Some(script) = script {
            app.insert_resource(Hands::new(script, self.out.clone())).add_plugins(HandsPlugin);
        }
        let clock = if shared {
            TimeUpdateStrategy::Automatic
        } else {
            TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / FRAMES))
        };
        app.insert_resource(clock)
            .insert_resource(Run {
                shared,
                game_began: None,
                player_round: None,
                prints: BTreeMap::new(),
                last_tick: u32::MAX,
                reading: None,
                start: self.start.clone(),
                out: self.out.clone(),
                seconds: self.seconds,
                // Hands take their own pictures, unless both are asked for.
                every: if script.is_some() && value("--every").is_none() { f32::INFINITY } else { self.every.max(0.2) },
                frames: 0,
                clock: 0.0,
                step: 1.0 / FRAMES,
                coarse: args.iter().any(|a| a == "--coarse") && !times,
                times,
                crowd: value("--crowd").and_then(|s| s.parse().ok()).unwrap_or(0),
                taken: 0,
                shot: false,
                skip: value("--skip").and_then(|s| s.parse().ok()).unwrap_or(0),
                looks,
                clean,
                names: Vec::new(),
                whom: None,
                player: plays.then(|| Player::new(ug_contract::Keeper(0))),
                took: Vec::new(),
                last: None,
                began: Instant::now(),
                busy: 0,
                seen: 0,
                ending: 0,
                title: args.iter().any(|a| a == "--title" || a == "--intro"),
            })
            .add_systems(Update, run.before(Show::Sim))
            // After ug-control, which keeps the camera within what a player may do.
            .add_systems(Update, aim.after(Show::Control).before(Show::World));
    }
    fn finish(&self, app: &mut App) {
        if app.world().contains_resource::<times::Times>() {
            times::wrap(app);
        }
    }
}

/// Runs that look at nothing draw into a tiny picture: all the work of a frame but the dots.
pub(crate) fn small_picture(app: &mut App) {
    let image = Image::new_target_texture(64, 36, TextureFormat::Rgba8UnormSrgb, None);
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.world_mut().resource_mut::<Screen>().image = Some(image);
}

/// Creatures of all kinds on my floor until there are so many, and work for all of them.
fn fill(game: &mut Game, many: usize) {
    let (sim, rules, me) = (&mut game.sim, &game.rules, game.me);
    let floor: Vec<Tile> = sim.map.tiles().filter(|t| sim.map[*t].owner == me && sim.map[*t].ground.open()).collect();
    let kinds: Vec<KindId> = (0..rules.kinds.len() as u8).map(KindId).filter(|k| !rules.kind(*k).hero).collect();
    let mut nr = 0;
    while sim.creatures.len() < many && !floor.is_empty() && !kinds.is_empty() {
        let kind = if nr % 6 == 0 { rules.worker() } else { kinds[nr % kinds.len()] };
        let at = floor[nr * 7 % floor.len()];
        sim.add_creature(rules, Arrive { kind, level: 1 + (nr % 5) as u8, keeper: me, at });
        nr += 1;
    }
    if let Some(core) = sim.core(me) {
        let from = Tile::new(core.x.saturating_sub(16).max(1), core.y.saturating_sub(16).max(1));
        let to = Tile::new((core.x + 16).min(sim.map.w - 2), (core.y + 16).min(sim.map.h - 2));
        game.order(Order::Mark { from, to, on: true });
    }
}

/// What the looks at a muster ask for, by number.
static MUSTERS: std::sync::Mutex<Vec<Muster>> = std::sync::Mutex::new(Vec::new());

fn look_named(s: &str) -> Option<Look> {
    let mut parts = s.trim().split(':');
    let look = match parts.next()? {
        "whole" => Look::Whole,
        "base" => Look::Base,
        "fight" => Look::Fight,
        "crowd" => Look::Crowd,
        "dig" => Look::Dig,
        "hero" => Look::Hero,
        "trap" => Look::Trap,
        "captive" => Look::Captive,
        "town" => Look::Town,
        "room" => {
            let name = parts.next()?;
            let kind =
                RoomKind::BUILT.into_iter().chain([RoomKind::Core, RoomKind::Gate]).find(|k| format!("{k:?}").eq_ignore_ascii_case(name));
            Look::Room(kind?)
        }
        "muster" => {
            let mut musters = MUSTERS.lock().ok()?;
            let what = parts.next().map(String::from);
            let mut number = || parts.next().and_then(|p| p.parse::<f32>().ok()).unwrap_or(0.0);
            musters.push(Muster { what, part: number(), row: number() as usize });
            Look::Muster(musters.len() - 1)
        }
        "at" => {
            let numbers: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
            let [x, y, far, yaw, pitch] = numbers[..] else { return None };
            Look::At(Tile::new(x as u8, y as u8), far, yaw, pitch)
        }
        "fx" => {
            let numbers: Vec<i16> = parts.filter_map(|p| p.parse().ok()).collect();
            let [page, moment] = numbers[..] else { return None };
            Look::Effects(page as u8, moment)
        }
        other => {
            eprintln!("--shots: don't know {other:?}");
            return None;
        }
    };
    Some(look)
}

/// Levels that somebody has to play; the others go on by themselves.
fn lived_in(level: &str) -> bool {
    !level.starts_with("arena") && !level.starts_with("showcase")
}

fn looks_of(level: &str) -> Vec<Look> {
    use Look::*;
    match level {
        "arena" => vec![Whole, Crowd, Fight, Fight, Hero, Fight, Crowd, Fight, Fight, Whole],
        "showcase" => {
            let mut looks = vec![Whole, Base];
            looks.extend(RoomKind::BUILT.map(Look::Room));
            looks.extend([Look::Room(RoomKind::Gate), Captive, Trap, Trap, Trap, Trap, Trap, Trap, Trap, Trap, Trap, Dig, Fight, Town]);
            looks
        }
        _ => vec![Base, Dig, Whole, Room(RoomKind::Den), Dig, Room(RoomKind::Larder), Room(RoomKind::Vault), Fight, Base, Town],
    }
}

fn run(
    mut run: ResMut<Run>,
    mut commands: Commands,
    screen: Res<Screen>,
    mut game: ResMut<Game>,
    mut time: ResMut<TimeUpdateStrategy>,
    mut cameras: Query<&mut Camera>,
    mut hands: Option<ResMut<Hands>>,
    mode: Res<Mode>,
    mut times: Option<ResMut<times::Times>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    mut start: MessageWriter<StartGame>,
    mut exit: MessageWriter<AppExit>,
    real: Res<Time<Real>>,
) {
    let run = &mut *run;
    run.frames += 1;
    // Only now does the camera go on: the picture shows the frame in which it was asked for.
    if std::mem::take(&mut run.shot) {
        run.taken += 1;
        run.whom = None;
    }
    if run.frames < LOAD {
        // Drawing nothing yet: give the loader threads some real time.
        std::thread::sleep(Duration::from_millis(15));
    }
    if run.frames == LOAD && !run.title && !run.shared {
        start.write(run.start.clone());
    }
    let since = run.frames.saturating_sub(LOAD);
    if since == 0 {
        return;
    }
    if run.shared && run.game_began.is_none() && game.room().is_some_and(|r| r.playing) {
        run.game_began = Some(Instant::now());
    }
    if let Some(hands) = &mut hands
        && !hands.go
        && (!run.shared || run.game_began.is_some())
    {
        hands.go = true;
    }
    if since == 1 && run.skip > 0 && !run.title && !run.shared {
        // With scripted hands the scripted person builds the dungeon they find.
        if hands.is_some() && lived_in(&run.start.level) {
            run.player = Some(Player::new(ug_contract::Keeper(0)));
        }
        while game.sim.tick < run.skip * HZ && game.sim.over.is_none() {
            ask(run, &mut game);
            let game = &mut *game;
            ug_sim::step(&mut game.sim, &game.rules);
        }
        if hands.is_some() {
            run.player = None;
        }
        // Whoever draws has missed all that; this lets them begin anew.
        game.round += 1;
    }
    if since == 2 && run.crowd > 0 {
        fill(&mut game, run.crowd);
    }
    if *mode == Mode::Play {
        ask(run, &mut game);
    }
    if let Some(times) = &mut times {
        times.on = since > 2 * WARM && run.ending == 0;
        // Without a card the processor draws too, and that takes ten times as long as all the rest: few frames are drawn,
        // and it gets some time to finish.
        for mut camera in &mut cameras {
            camera.is_active = since.is_multiple_of(40);
        }
        std::thread::sleep(Duration::from_millis(5));
        if since.is_multiple_of(100) {
            println!("TIMES frame {since} after {:.0} s", run.began.elapsed().as_secs_f32());
        }
    }

    let now = Instant::now();
    if let Some(last) = run.last.replace(now)
        && since > WARM
        && run.busy == 0
    {
        run.took.push(now.duration_since(last).as_secs_f32() * 1000.0);
    }
    run.busy = run.busy.saturating_sub(1);
    if run.shared {
        sample(run, &game);
        run.clock = run.game_began.map_or(0.0, |t| t.elapsed().as_secs_f32());
    } else {
        run.clock += run.step;
    }
    let next = (run.taken + 1) as f32 * run.every;
    let due = run.clock + 0.001 >= next;
    // Long enough for the table, even on a slow computer.
    let late = run.times && run.began.elapsed() > Duration::from_secs(80);
    // The last picture may be due a part of a step late.
    let over = if run.shared { run.finished(&game) } else { run.clock > run.seconds + run.step || late };
    if due && !over && run.times {
        (run.taken, run.whom) = (run.taken + 1, None);
    } else if due
        && !over
        && let Some(image) = &screen.image
    {
        let look = run.look();
        (run.busy, run.shot) = (AFTER_SHOT, true);
        run.names.push(format!("{:02}.png: {look:?} at tick {}", run.taken + 1, game.sim.tick));
        let file = run.out.join(format!("{:02}.png", run.taken + 1));
        commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(file));
    }
    // Pictures the scripted person took since the last frame: keep drawing until they are saved.
    if let Some(hands) = &hands
        && hands.shots.len() > run.seen
    {
        (run.seen, run.busy) = (hands.shots.len(), AFTER_SHOT);
    }
    if run.coarse {
        let left = if due { run.every } else { next - run.clock };
        let left = left.min(hands.as_ref().and_then(|h| h.next()).unwrap_or(f32::INFINITY));
        run.step = if left > NEAR + LONG { LONG } else { SHORT };
        // A shared game keeps the clock of the computer.
        if !run.shared {
            *time = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(run.step));
        }
        // Far from a picture nothing is drawn at all.
        for mut camera in &mut cameras {
            let on = run.step < LONG || due || run.busy > 0;
            if camera.is_active != on {
                camera.is_active = on;
            }
        }
    }
    run.ending += u32::from(over);
    if run.ending > LAST {
        let shots = hands.as_ref().map(|h| h.shots.clone()).unwrap_or_default();
        run.taken += shots.len() as u32;
        run.names.extend(shots);
        let sim = &game.sim;
        run.took.sort_by(f32::total_cmp);
        let at = |hundredths: usize| run.took.get((run.took.len() * hundredths / 100).min(run.took.len().saturating_sub(1))).copied();
        let mean = run.took.iter().sum::<f32>() / run.took.len().max(1) as f32;
        let mut watch = ug_sim::check::Watch::default();
        let (stats, traffic) = run.reading.unwrap_or_default();
        // A shared game fails when it never began, was mended, or left its table before its goal (a lost link looks like a goodbye).
        let reached = sim.tick as f32 >= run.seconds * HZ as f32 || sim.over.is_some();
        let pass = run.taken > 0 && (!run.shared || (run.game_began.is_some() && stats.mended == 0 && reached));
        let prints: BTreeMap<String, String> = run.prints.iter().map(|(t, p)| (t.to_string(), format!("{p:016x}"))).collect();
        let report = serde_json::json!({
            "schema": "dungeon-bevy.smoke.v3", "pass": pass, "pictures": run.names, "level": game.level, "seed": sim.seed,
            "shared": run.shared, "mended": stats.mended, "worlds": stats.worlds, "stall_ms": stats.stall.as_millis() as u64,
            "traffic": [traffic.sent, traffic.received], "prints": prints,
            "tick": sim.tick, "print": format!("{:016x}", ug_sim::print_of(sim)), "over": sim.over.map(|k| k.0),
            "creatures": sim.creatures.len(), "heroes": sim.creatures.iter().filter(|(_, c)| c.keeper == HEROES).count(),
            "rooms": sim.rooms.len(), "wave": sim.town.wave, "broken": watch.look(sim, &game.rules),
            "adapter": adapter.as_ref().map(|a| a.name.clone()), "backend": adapter.as_ref().map(|a| format!("{:?}", a.backend)),
            "size": [screen.size.x, screen.size.y],
            "frame_ms": { "frames": run.took.len(), "mean": mean, "median": at(50), "p95": at(95), "p99": at(99), "most": run.took.last() },
        });
        let written = std::fs::write(run.out.join("smoke.json"), format!("{report:#}")).is_ok();
        println!("{report:#}");
        if run.times {
            commands.queue(|world: &mut World| println!("{}", times::report(world)));
        }
        // Goodbye, so that the other machine's report does not wait for this one.
        game.leave(real.elapsed());
        exit.write(if written && pass { AppExit::Success } else { AppExit::error() });
    }
}

/// Keeps the print of the shared world at each tick it is seen at, while the table is there and the game plays.
fn sample(run: &mut Run, game: &Game) {
    let Some(table) = &game.table else { return };
    run.reading = Some((table.stats(), table.traffic()));
    let tick = game.sim.tick;
    if run.game_began.is_some() && table.phase() == ug_view::net::Phase::Playing && tick != run.last_tick {
        run.last_tick = tick;
        run.prints.insert(tick, ug_sim::print_of(&game.sim));
    }
}

impl Run {
    /// A shared game is over when its ticks have come past its goal and the grace, or it has ended, or its table is gone after it began.
    fn finished(&self, game: &Game) -> bool {
        let end = (self.seconds + SHARED_GRACE) * HZ as f32;
        let over = self.game_began.is_some_and(|_| game.sim.tick as f32 >= end || game.sim.over.is_some() || !game.shared());
        over || self.began.elapsed() > SHARED_LIMIT
    }
}

/// The orders of the scripted person go the way of a player's.
fn ask(run: &mut Run, game: &mut Game) {
    if run.shared && game.shared() && game.room().is_some_and(|r| r.playing) && run.player_round != Some(game.round) {
        // The keeper of this table is known only now: a new round may bring another one.
        run.player = Some(if game.person == 1 { Player::helper(game.me) } else { Player::new(game.me) });
        run.player_round = Some(game.round);
    }
    let Some(player) = &mut run.player else { return };
    for order in player.think(&game.sim, &game.rules) {
        game.order(order);
    }
}

impl Run {
    fn look(&self) -> Look {
        self.looks.get(self.taken as usize % self.looks.len().max(1)).copied().unwrap_or(Look::Whole)
    }
    /// How often the same look was taken before.
    fn again(&self) -> usize {
        let look = self.look();
        (0..self.taken as usize).filter(|i| self.looks[i % self.looks.len()] == look).count()
    }
}

struct Stand {
    focus: Vec3,
    far: f32,
    yaw: f32,
    pitch: f32,
}

fn aim(
    mut run: ResMut<Run>,
    game: Res<Game>,
    mode: Res<Mode>,
    mut rig: ResMut<Rig>,
    mut town: ResMut<TownView>,
    hands: Option<Res<Hands>>,
    mut muster: ResMut<Muster>,
    mut bare: ResMut<Bare>,
    mut always: Local<Option<bool>>,
    mut eye: Query<&mut Transform, With<Eye>>,
    mut parade: ResMut<ug_effects::Parade>,
    mut glass: Query<&mut Camera, With<Glass>>,
) {
    if *mode == Mode::Title || hands.is_some() {
        return;
    }
    let look = run.look();
    parade.0 = if let Look::Effects(page, moment) = look { Some((page, moment)) } else { None };
    if parade.0.is_some() || matches!(look, Look::Muster(_)) {
        glass.iter_mut().for_each(|mut c| c.is_active = false);
    }
    let always = *always.get_or_insert(bare.0);
    let clean = always || run.clean.get(run.taken as usize % run.looks.len().max(1)) == Some(&true);
    if bare.0 != clean {
        bare.0 = clean;
    }
    let wanted = TownView(look == Look::Town);
    if *town != wanted {
        *town = wanted;
    }
    let nr = run.again();
    let rows = match look {
        Look::Muster(i) => MUSTERS.lock().ok().and_then(|m| m.get(i).cloned()).unwrap_or_default(),
        _ => Muster::default(),
    };
    muster.set_if_neq(rows);
    let stand = stand(&mut run, &game, look, nr).or_else(|| stand_base(&game)).unwrap_or(Stand {
        focus: Vec3::ZERO,
        far: 30.0,
        yaw: 0.0,
        pitch: 0.9,
    });
    (rig.focus, rig.far, rig.yaw, rig.pitch, rig.eyes) = (stand.focus, stand.far, stand.yaw, stand.pitch, None);
    let back = Quat::from_rotation_y(stand.yaw) * Vec3::new(0.0, stand.pitch.sin(), stand.pitch.cos());
    for mut at in &mut eye {
        *at = Transform::from_translation(stand.focus + back * stand.far).looking_at(stand.focus, Vec3::Y);
    }
}

/// `None` when there is no such thing to see now; then the base is shown.
fn stand(run: &mut Run, game: &Game, look: Look, nr: usize) -> Option<Stand> {
    let sim = &game.sim;
    match look {
        Look::Whole | Look::Town => {
            let open: Vec<Tile> = sim.map.tiles().filter(|t| sim.map[*t].ground.open() && game.sees(*t)).collect();
            let (low, high) = open
                .iter()
                .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(low, high), t| (low.min(middle(*t)), high.max(middle(*t))));
            let size = high - low;
            // The picture is wider than high, and what is far away gets smaller.
            (!open.is_empty()).then(|| Stand {
                focus: (low + high) / 2.0,
                far: 10.0 + size.z.max(size.x * 0.62) * 1.35,
                yaw: 0.0,
                pitch: 1.0,
            })
        }
        Look::Base => stand_base(game),
        Look::Crowd => {
            let fighters: Vec<Vec3> =
                sim.creatures.iter().filter(|(_, c)| c.driver == Driver::Fight).map(|(_, c)| place(c.walk.at)).collect();
            let best = fighters.iter().max_by_key(|a| fighters.iter().filter(|b| a.distance(**b) < 7.0).count())?;
            Some(Stand { focus: *best, far: 16.0, yaw: 0.5, pitch: 0.75 })
        }
        Look::Fight => {
            let old = run.whom.filter(|id| sim.creatures.get(*id).is_some_and(|c| fights(game, c).is_some()));
            let whom = old.or_else(|| {
                let pairs: Vec<CreatureId> = sim.creatures.iter().filter(|(_, c)| fights(game, c).is_some()).map(|(id, _)| id).collect();
                pairs.get((nr * 7 + 3) % pairs.len().max(1)).copied()
            })?;
            run.whom = Some(whom);
            let c = sim.creatures.get(whom)?;
            let (a, b) = (place(c.walk.at), place(fights(game, c)?.walk.at));
            let across = (b - a).normalize_or(Vec3::X);
            let focus = (a + b) / 2.0 + Vec3::Y * 0.8;
            let yaw = free_yaw(game, focus, (-across.z).atan2(across.x), 4);
            Some(Stand { focus, far: 5.0 + a.distance(b), yaw, pitch: 0.22 })
        }
        Look::Dig => {
            let works = |c: &Creature| matches!(c.act, Act::Dig | Act::Mine | Act::Fortify | Act::Claim);
            let old = run.whom.filter(|id| sim.creatures.get(*id).is_some_and(works));
            let whom = old.or_else(|| {
                let all: Vec<CreatureId> =
                    sim.creatures.iter().filter(|(_, c)| c.keeper == game.me && works(c)).map(|(id, _)| id).collect();
                all.get(nr % all.len().max(1)).copied()
            })?;
            run.whom = Some(whom);
            follow(game, whom, 7.0, 0.65)
        }
        Look::Hero => {
            let heroes: Vec<CreatureId> = sim.creatures.iter().filter(|(_, c)| c.keeper == HEROES && c.about()).map(|(id, _)| id).collect();
            let whom = run.whom.filter(|id| heroes.contains(id)).or_else(|| heroes.get(nr * 5 % heroes.len().max(1)).copied())?;
            run.whom = Some(whom);
            follow(game, whom, 5.0, 0.3)
        }
        Look::Captive => {
            let (id, _) = sim.creatures.iter().find(|(_, c)| c.captive.is_some())?;
            follow(game, id, 7.0, 0.7)
        }
        Look::Trap => {
            let devices: Vec<Vec3> = sim
                .things
                .iter()
                .filter(|(_, t)| matches!(t.kind, ThingKind::Trap { .. } | ThingKind::Door { .. }))
                .map(|(_, t)| place(t.at))
                .collect();
            let focus = devices.get(nr % devices.len().max(1))? + Vec3::Y * 0.5;
            Some(Stand { focus, far: 7.5, yaw: free_yaw(game, focus, 0.5, 2), pitch: 0.75 })
        }
        Look::Room(kind) => {
            let room =
                sim.rooms.iter().filter(|(_, r)| r.kind == kind).map(|(_, r)| r).max_by_key(|r| (r.owner == game.me, r.tiles.len()))?;
            stand_room(room)
        }
        Look::Effects(page, _) => Some(Stand { focus: ug_effects::PLACE, far: ug_effects::far(page), yaw: 0.0, pitch: 0.95 }),
        Look::Muster(i) => {
            let (focus, far, yaw, pitch) = MUSTERS.lock().ok()?.get(i)?.stand();
            Some(Stand { focus, far, yaw, pitch })
        }
        Look::At(t, far, yaw, pitch) => Some(Stand { focus: middle(t), far, yaw, pitch }),
    }
}

fn stand_base(game: &Game) -> Option<Stand> {
    Some(Stand { focus: middle(game.sim.core(game.me)?), far: 24.0, yaw: 0.0, pitch: 0.95 })
}
fn stand_room(room: &Room) -> Option<Stand> {
    let sum: Vec3 = room.tiles.iter().map(|t| middle(*t)).sum();
    let many = room.tiles.len() as f32;
    (many > 0.0).then(|| Stand { focus: sum / many + Vec3::Y * 0.4, far: 6.0 + 2.6 * many.sqrt(), yaw: 0.35, pitch: 0.85 })
}
/// Before its face, a little to the side.
fn follow(game: &Game, whom: CreatureId, far: f32, pitch: f32) -> Option<Stand> {
    let c = game.sim.creatures.get(whom)?;
    let focus = place(c.walk.at) + Vec3::Y * 0.8;
    let yaw = (c.walk.look.x as f32).atan2(c.walk.look.y as f32) + 0.6;
    Some(Stand { focus, far, yaw: free_yaw(game, focus, yaw, (far * pitch.cos() / 2.0).ceil() as u32), pitch })
}
/// The one it fights, when both are close to each other.
fn fights<'a>(game: &'a Game, c: &Creature) -> Option<&'a Creature> {
    let Some(Foe::Creature(id)) = c.fight.foe else { return None };
    let foe = game.sim.creatures.get(id)?;
    let near = place(c.walk.at).distance(place(foe.walk.at)) < 6.0;
    (c.driver == Driver::Fight && c.about() && foe.about() && near).then_some(foe)
}
/// The turn nearest to the wanted one at which no wall stands between camera and focus, looking so many tiles back.
fn free_yaw(game: &Game, focus: Vec3, wanted: f32, tiles: u32) -> f32 {
    let open = |yaw: f32| {
        let back = Quat::from_rotation_y(yaw) * Vec3::Z;
        (0..=tiles * 2)
            .take_while(|i| {
                let at = focus + back * *i as f32;
                tile_at(at).and_then(|(x, y)| game.sim.map.at(x, y)).is_some_and(|t| game.sim.map[t].ground.open())
            })
            .count()
    };
    let turns = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6, 2.2, -2.2, 3.1];
    // The first of the best: max_by_key would take the last.
    let best = turns.iter().map(|t| open(wanted + t)).max().unwrap_or(0);
    wanted + turns.into_iter().find(|t| open(wanted + t) == best).unwrap_or(0.0)
}
