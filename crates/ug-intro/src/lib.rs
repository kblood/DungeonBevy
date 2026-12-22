//! The film before the start screen, played by the figures of the game. It runs inside `Mode::Title`: menu and parade wait while
//! [`Film`] is set. Any key ends it; "Intro" on the start screen shows it again.
//!
//! What happens stands in [`film`], where in [`sets`]; here is the projector.

mod curtain;
mod film;
mod sets;
mod shapes;

use bevy::{
    app::AnimationSystems,
    platform::collections::HashMap,
    prelude::*,
    transform::TransformSystems,
};
use film::{Do, Lamp, Scene, Shot, Thing, Where};
use sets::{SETS, Set, smooth};
use ug_effects::Puff;
use ug_figures::{Actor, Cast, Clip, Want, enter};
use ug_props::Parts;
use ug_sound::Noise;
use ug_text::Lang;
use ug_view::{Eye, Film, Folder, Game, Mode, Options, Paints, PlayFilm, Screen, Show, mesh};

/// Seconds: a key fades the picture out, the start screen waits in the dark for its figures, and comes up.
const OUT: f32 = 0.35;
const WAIT: f32 = 0.45;
const RISE: f32 = 0.9;
/// If a figure has not been read by then, the film goes on without it.
const PATIENCE: f32 = 15.0;
/// In the player's folder once he has seen it.
const SEEN: &str = "intro-seen";

pub struct IntroPlugin;
impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Reel>()
            .add_systems(Startup, curtain::hang)
            .add_systems(Update, begin.after(Show::Sim).before(Show::Panels))
            .add_systems(Update, direct.after(Show::Control).before(Show::World))
            .add_systems(Update, air.after(Show::Effects).before(Show::Hud))
            .add_systems(Update, curtain::draw.after(Show::Hud).before(Show::Sound))
            .add_systems(PostUpdate, hide.after(AnimationSystems).before(TransformSystems::Propagate));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    #[default]
    Off,
    /// Dark, until all figures have come. Seconds.
    Loading(f32),
    /// Runs. If somebody has had enough: seconds since then.
    Rolling(Option<f32>),
    /// Over; the start screen comes up. Seconds.
    Rising(f32),
}

#[derive(Resource, Default)]
pub(crate) struct Reel {
    stage: Stage,
    asked: bool,
    pub t: f32,
    /// Everything up to here has been heard and thrown.
    done: f32,
    shots: Vec<Shot>,
    scenes: Vec<Scene>,
    actors: Vec<Option<Entity>>,
    bones: HashMap<(usize, &'static str), Entity>,
    hidden: Vec<Entity>,
    sets: Vec<Entity>,
    things: Vec<(Thing, Entity)>,
    points: Vec<Entity>,
    spots: Vec<Entity>,
    sun: Option<Entity>,
    /// Haze and background as they were.
    old: Option<(Color, Color)>,
}
impl Reel {
    /// How black the picture is, and whether the film is on.
    pub fn dark(&self) -> (f32, bool) {
        match self.stage {
            Stage::Off => (0.0, false),
            Stage::Loading(_) => (1.0, true),
            Stage::Rolling(skip) => {
                let t = self.t;
                let cut = f32::from(t > film::BLINK.0 && t < film::BLINK.1);
                // In the cells and in the morning it is later.
                let later = [50.9, 55.0].map(|c: f32| 1.0 - smooth((t - c).abs() / 0.35)).into_iter().fold(0.0, f32::max);
                let own = (1.0 - smooth(t / 1.4)).max(smooth((t - film::DARK) / (film::END - film::DARK - 0.1))).max(cut).max(later);
                (own.max(skip.map_or(0.0, |s| smooth(s / OUT))), true)
            }
            Stage::Rising(s) => (1.0 - smooth((s - WAIT) / RISE), false),
        }
    }
    fn shot(&self) -> usize {
        self.shots.iter().rposition(|s| s.from <= self.t).unwrap_or(0)
    }
}

/// Lights of the film. Those of the dungeon are turned down meanwhile.
#[derive(Component)]
struct Mine;

fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, paints: &Paints, parts: Parts, at: Transform) -> Entity {
    let root = commands.spawn((at, Visibility::Hidden)).id();
    for (shape, paint) in [
        (parts.solid, &paints.solid),
        (parts.metal, &paints.metal),
        (parts.glow, &paints.glow),
        (parts.water, &paints.water),
        (parts.ghost, &paints.ghost),
        (parts.spark, &paints.spark),
    ] {
        if !shape.is_empty() {
            commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(paint.clone()), Transform::default(), ChildOf(root)));
        }
    }
    root
}

/// Starts it, lets a key end it, and clears up.
#[allow(clippy::too_many_arguments)]
fn begin(
    mut commands: Commands,
    mut reel: ResMut<Reel>,
    mut on: ResMut<Film>,
    mut asks: MessageReader<PlayFilm>,
    (time, mode, screen, folder, options): (Res<Time>, Res<Mode>, Res<Screen>, Res<Folder>, Res<Options>),
    (keys, buttons): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    (paints, game, cast): (Res<Paints>, Res<Game>, Res<Cast>),
    mut meshes: ResMut<Assets<Mesh>>,
    actors: Query<&Actor>,
    mut eye: Query<(&mut Projection, Option<&mut DistanceFog>), With<Eye>>,
    mut clear: ResMut<ClearColor>,
) {
    let reel = &mut *reel;
    let dt = time.delta_secs();
    let mut wanted = asks.read().count() > 0;
    if !reel.asked {
        reel.asked = true;
        let told = std::env::args().any(|a| a == "--intro");
        let mark = folder.0.as_ref().map(|f| f.join(SEEN));
        wanted |= *mode == Mode::Title && (told || !screen.automatic && mark.as_ref().is_some_and(|m| !m.exists()));
        if let (true, Some(mark)) = (wanted, mark) {
            // Seen once is enough, also for whoever leaves in the middle.
            let _ = mark.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(mark, "The film before the start screen has been shown. Delete this file to see it again.\n");
        }
    }
    let over = match reel.stage {
        Stage::Off => {
            if wanted && *mode == Mode::Title {
                let lang = if options.danish { Lang::Danish } else { Lang::English };
                *reel = Reel { asked: true, stage: Stage::Loading(0.0), shots: film::shots(), scenes: film::scenes(), ..default() };
                reel.actors = vec![None; film::CAST.len()];
                for set in SETS {
                    reel.sets.push(spawn(&mut commands, &mut meshes, &paints, set.build(lang), Transform::from_translation(set.place())));
                }
                for thing in film::things() {
                    reel.things.push((thing, spawn(&mut commands, &mut meshes, &paints, thing.build(), Transform::default())));
                }
                for _ in 0..8 {
                    reel.points.push(commands.spawn((PointLight { intensity: 0.0, ..default() }, Transform::default(), Mine)).id());
                }
                for nr in 0..3 {
                    let light = SpotLight { intensity: 0.0, shadow_maps_enabled: nr == 0 && options.quality > 0, ..default() };
                    reel.spots.push(commands.spawn((light, Transform::default(), Mine)).id());
                }
                let sun = DirectionalLight { illuminance: 0.0, shadow_maps_enabled: options.quality > 0, ..default() };
                reel.sun = Some(commands.spawn((sun, Transform::default(), Mine)).id());
                on.0 = true;
            }
            false
        }
        Stage::Loading(waited) => {
            let mut all = true;
            for (nr, id) in film::CAST.into_iter().enumerate() {
                match reel.actors[nr] {
                    Some(actor) => all &= actors.get(actor).is_ok_and(|a| a.there(&cast)),
                    None => {
                        all = false;
                        if let Some(kind) = game.rules.find(id) {
                            let far = Transform::from_translation(Set::Hill.place() - Vec3::Y * 60.0);
                            reel.actors[nr] = enter(&mut commands, &cast, &paints, kind, nr as u32 + 3, far);
                        }
                    }
                }
            }
            // Runs without a window take their pictures from the third second on: so the film's clock is that of the pictures.
            let ready = !screen.automatic || time.elapsed_secs() >= 2.96;
            reel.stage = Stage::Loading(waited + dt);
            if (all || waited > PATIENCE) && ready {
                let mut args = std::env::args().skip_while(|a| a != "--from").skip(1);
                reel.t = args.next().filter(|_| screen.automatic).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                reel.done = reel.t;
                reel.stage = Stage::Rolling(None);
            }
            *mode != Mode::Title
        }
        Stage::Rolling(skip) => {
            reel.t += dt;
            let enough = keys.get_just_pressed().next().is_some() || buttons.get_just_pressed().next().is_some();
            let skip = skip.map(|s| s + dt).or(enough.then_some(0.0));
            reel.stage = Stage::Rolling(skip);
            reel.t >= film::END || skip.is_some_and(|s| s > OUT) || *mode != Mode::Title
        }
        Stage::Rising(s) => {
            reel.stage = if s > WAIT + RISE { Stage::Off } else { Stage::Rising(s + dt) };
            false
        }
    };
    if !over {
        return;
    }
    let all = reel.actors.drain(..).flatten().chain(reel.sets.drain(..)).chain(reel.things.drain(..).map(|(_, e)| e));
    for entity in all.chain(reel.points.drain(..)).chain(reel.spots.drain(..)).chain(reel.sun.take()) {
        commands.entity(entity).despawn();
    }
    reel.bones.clear();
    reel.hidden.clear();
    for (mut lens, fog) in &mut eye {
        if let Projection::Perspective(p) = &mut *lens {
            p.fov = 0.75;
        }
        if let (Some(mut fog), Some((haze, _))) = (fog, reel.old) {
            fog.color = haze;
        }
    }
    if let Some((_, back)) = reel.old.take() {
        clear.0 = back;
    }
    reel.stage = Stage::Rising(0.0);
    on.0 = false;
}

/// The value between two keys, and how far along.
fn between<T>(keys: &[T], t: f32, when: impl Fn(&T) -> f32) -> (usize, usize, f32) {
    let next = keys.iter().position(|k| when(k) > t).unwrap_or(keys.len());
    if next == 0 {
        return (0, 0, 0.0);
    }
    if next == keys.len() {
        return (next - 1, next - 1, 0.0);
    }
    let (a, b) = (when(&keys[next - 1]), when(&keys[next]));
    (next - 1, next, (t - a) / (b - a).max(0.001))
}
/// Place in the set, the way it looks, and metres a second.
fn stand(s: &Scene, set: Set, t: f32) -> (Vec3, f32, f32) {
    let (a, b, by) = between(&s.way, t, |k| k.0);
    let ((t0, x0, z0, y0), (t1, x1, z1, y1)) = (s.way[a], s.way[b]);
    let (x, z) = (x0 + (x1 - x0) * by, z0 + (z1 - z0) * by);
    let turn = (y1 - y0 + 540.0).rem_euclid(360.0) - 180.0;
    let yaw = y0 + turn * smooth(by);
    let pace = Vec2::new(x1 - x0, z1 - z0).length() / (t1 - t0).max(0.001);
    let up = if s.up.is_empty() {
        0.0
    } else {
        let (a, b, by) = between(&s.up, t, |k| k.0);
        s.up[a].1 + (s.up[b].1 - s.up[a].1) * by
    };
    (Vec3::new(x, set.floor(x, z) + up, z), yaw, if a == b { 0.0 } else { pace })
}
fn turned(degrees: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, degrees.x.to_radians(), degrees.y.to_radians(), degrees.z.to_radians())
}

type Lights<'w, 's> = (
    Query<'w, 's, &'static mut PointLight, With<Mine>>,
    Query<'w, 's, &'static mut SpotLight, With<Mine>>,
    Query<'w, 's, &'static mut DirectionalLight, With<Mine>>,
);

/// Puts everything where it belongs at this moment.
#[allow(clippy::too_many_arguments)]
fn direct(
    mut reel: ResMut<Reel>,
    (options, screen, cast): (Res<Options>, Res<Screen>, Res<Cast>),
    mut places: Query<&mut Transform>,
    globals: Query<&GlobalTransform>,
    mut seen: Query<&mut Visibility>,
    mut actors: Query<&mut Actor>,
    mut eye: Query<(Entity, &mut Projection), With<Eye>>,
    (children, names): (Query<&Children>, Query<&Name>),
    (mut points, mut spots, mut suns): Lights,
    (mut puffs, mut noises): (MessageWriter<Puff>, MessageWriter<Noise>),
) {
    let reel = &mut *reel;
    let Stage::Rolling(skip) = reel.stage else { return };
    let t = reel.t;
    let nr = reel.shot();
    let (shot, till) = (&reel.shots[nr], reel.shots.get(nr + 1).map_or(film::END, |s| s.from));
    let (set, home) = (shot.set, shot.set.place());
    let show = |on: bool| if on { Visibility::Visible } else { Visibility::Hidden };

    // The camera: sets off and arrives softly, and somebody breathes behind it.
    let by = ((t - shot.from) / (till - shot.from)).clamp(0.0, 1.0);
    let by = 0.55 * by + 0.45 * smooth(by);
    let mix = |p: &[Vec3; 2]| p[0].lerp(p[1], by);
    let (mut from, mut to) = (mix(&shot.eye), mix(&shot.look));
    if !options.calm {
        from += Vec3::new((t * 0.9).sin() * 0.012, (t * 1.3).sin() * 0.009, 0.0);
        for (nr, (at, much)) in film::JOLTS.into_iter().enumerate() {
            let s = t - at;
            if (0.0..1.2).contains(&s) {
                let k = much * (-5.5 * s).exp();
                from += Vec3::new((s * 47.0 + nr as f32).sin(), (s * 61.0).sin(), (s * 39.0).cos()) * k;
                to += Vec3::new((s * 53.0).cos(), (s * 43.0 + nr as f32).sin(), 0.0) * k * 0.8;
            }
        }
    }
    let shape = screen.size.x.max(1) as f32 / screen.size.y.max(1) as f32;
    let lens = shot.lens[0] + (shot.lens[1] - shot.lens[0]) * by;
    for (entity, mut projection) in &mut eye {
        if let Ok(mut at) = places.get_mut(entity) {
            *at = Transform::from_translation(home + from).looking_at(home + to, Vec3::Y);
        }
        if let Projection::Perspective(p) = &mut *projection {
            // In a narrow window the same is seen from side to side.
            p.fov = 2.0 * ((lens / 2.0).tan() * (16.0 / 9.0 / shape).max(1.0)).atan().min(1.2);
        }
    }
    for (entity, own) in reel.sets.iter().zip(SETS) {
        if let Ok(mut v) = seen.get_mut(*entity) {
            v.set_if_neq(show(own == set));
        }
    }

    // The figures.
    let mut bodies = [None; film::CAST.len()];
    let mut before = [None; film::CAST.len()];
    for (who, entity) in reel.actors.iter().enumerate() {
        let Some(entity) = *entity else { continue };
        before[who] = globals.get(entity).ok().map(GlobalTransform::affine);
        let scene = reel.scenes.iter().find(|s| s.who == who && s.from <= t && t < s.to);
        if let Ok(mut v) = seen.get_mut(entity) {
            v.set_if_neq(show(scene.is_some()));
        }
        let Ok(mut actor) = actors.get_mut(entity) else { continue };
        actor.awake = scene.is_some();
        let Some(scene) = scene else { continue };
        let (at, yaw, pace) = stand(scene, set, t);
        let place = Transform::from_translation(home + at).with_rotation(sets::ry(yaw));
        bodies[who] = Some(place);
        if let Ok(mut at) = places.get_mut(entity) {
            *at = place;
        }
        let act = scene.acts.iter().rposition(|(from, _)| *from <= t).unwrap_or(0);
        let gait = cast.part(actor.kind).map(|p| p.gait).unwrap_or_default();
        actor.want = match &scene.acts[act] {
            (_, Do::Go) if pace < 0.12 => Want::round(Clip::Idle, 1.0),
            (_, Do::Go) if pace < gait.walk + 0.4 * (gait.run - gait.walk) => Want::round(Clip::Walk, pace / gait.walk),
            (_, Do::Go) => Want::round(Clip::Run, pace / gait.run),
            (_, Do::Round(clip, rate)) => Want::round(*clip, *rate),
            (from, Do::Play(clip, start, rate)) => {
                let at = (start + (t - from) * rate).clamp(0.0, gait.long(*clip) - 0.01);
                Want::at(*clip, (scene.from * 10.0) as u32 + act as u32 + 1, at)
            }
        };
    }

    // Bones by name, once.
    let wanted = |who: usize, bone: &'static str, bones: &mut HashMap<(usize, &'static str), Entity>| {
        if let Some(e) = bones.get(&(who, bone)) {
            return Some(*e);
        }
        let mut open = vec![reel.actors[who]?];
        while let Some(e) = open.pop() {
            if names.get(e).is_ok_and(|n| n.as_str() == bone) {
                bones.insert((who, bone), e);
                return Some(e);
            }
            if let Ok(more) = children.get(e) {
                open.extend(more.iter());
            }
        }
        None
    };
    for (who, bone, ..) in film::HIDDEN {
        wanted(who, bone, &mut reel.bones);
    }
    let mut find = |w: Where| -> Option<Transform> {
        match w {
            Where::At(at, turn, size) => {
                Some(Transform::from_translation(home + at).with_rotation(turned(turn)).with_scale(Vec3::splat(size)))
            }
            Where::On { who, bone, at, turn, size, fixed } => {
                let bone = globals.get(wanted(who, bone, &mut reel.bones)?).ok()?.affine();
                let (body, was) = (bodies[who]?, before[who]?);
                // Where the bone was in the body a frame ago, on the body as it stands now.
                let (_, spin, middle) = (was.inverse() * bone).to_scale_rotation_translation();
                let own = if fixed { spin } else { Quat::IDENTITY };
                Some(Transform {
                    translation: body.transform_point(middle + own * at),
                    rotation: body.rotation * own * turned(turn),
                    scale: Vec3::splat(size),
                })
            }
        }
    };

    for (thing, entity) in &reel.things {
        let place = thing.place(t).and_then(&mut find);
        if let Ok(mut v) = seen.get_mut(*entity) {
            v.set_if_neq(show(place.is_some()));
        }
        if let (Some(place), Ok(mut at)) = (place, places.get_mut(*entity)) {
            *at = place;
        }
    }

    // The lamps.
    let (mut round, mut cones): (Vec<Lamp>, Vec<Lamp>) = film::lamps(t, options.calm).into_iter().partition(|l| l.cone.is_none());
    round.retain(|l| l.power > 0.5);
    cones.retain(|l| l.power > 0.5);
    for (nr, entity) in reel.points.iter().enumerate() {
        let Ok(mut light) = points.get_mut(*entity) else { continue };
        let lamp = round.get(nr).and_then(|l| Some((l, find(l.at)?)));
        light.intensity = lamp.as_ref().map_or(0.0, |(l, _)| l.power * 1000.0);
        if let Some((lamp, place)) = lamp {
            light.color = Color::linear_rgb(lamp.ink[0], lamp.ink[1], lamp.ink[2]);
            light.range = lamp.range;
            if let Ok(mut at) = places.get_mut(*entity) {
                at.translation = place.translation;
            }
        }
    }
    for (nr, entity) in reel.spots.iter().enumerate() {
        let Ok(mut light) = spots.get_mut(*entity) else { continue };
        let lamp = cones.get(nr).and_then(|l| Some((l, find(l.at)?, l.cone?)));
        light.intensity = lamp.as_ref().map_or(0.0, |(l, ..)| l.power * 1000.0);
        if let Some((lamp, place, (to, half))) = lamp {
            light.color = Color::linear_rgb(lamp.ink[0], lamp.ink[1], lamp.ink[2]);
            light.range = lamp.range;
            light.outer_angle = half;
            light.inner_angle = half * 0.55;
            if let Ok(mut at) = places.get_mut(*entity) {
                *at = Transform::from_translation(place.translation).looking_at(home + to, Vec3::Y);
            }
        }
    }
    let (from, ink, lux) = film::air(t, set).sky;
    if let Some(sun) = reel.sun {
        if let Ok(mut light) = suns.get_mut(sun) {
            light.color = Color::linear_rgb(ink[0], ink[1], ink[2]);
            light.illuminance = lux;
        }
        if let Ok(mut at) = places.get_mut(sun) {
            *at = Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::X);
        }
    }

    // What happens once: after a long step only what is not long past.
    if skip.is_none() {
        let since = reel.done.max(t - 0.6);
        let now = |at: f32| since <= at && at < t;
        for (at, kind, place, way, size) in film::puffs() {
            if now(at) {
                puffs.write(Puff { kind, at: home + place, way, size });
            }
        }
        for (kind, at, way, size) in film::streams(t) {
            if let Some(place) = find(at) {
                puffs.write(Puff { kind, at: place.translation, way, size });
            }
        }
        for (at, cue, loud, pitch) in film::noises() {
            if now(at) {
                noises.write(Noise { cue, loud, pitch });
            }
        }
    }
    reel.done = t;
}

/// Makes the bones small that shall not be seen, after the clips have moved them.
fn hide(mut reel: ResMut<Reel>, mut bones: Query<&mut Transform>) {
    if !matches!(reel.stage, Stage::Rolling(_)) {
        return;
    }
    let reel = &mut *reel;
    for (who, bone, from, to) in film::HIDDEN {
        let Some(entity) = reel.bones.get(&(who, bone)).copied() else { continue };
        let gone = from <= reel.t && reel.t < to;
        let was = reel.hidden.iter().position(|e| *e == entity);
        if !gone && was.is_none() {
            continue;
        }
        if let Ok(mut at) = bones.get_mut(entity) {
            at.scale = if gone { Vec3::splat(0.0001) } else { Vec3::ONE };
        }
        match was {
            None => reel.hidden.push(entity),
            Some(nr) if !gone => drop(reel.hidden.swap_remove(nr)),
            _ => {}
        }
    }
}

/// Haze, background and far lights of the shot instead of the dungeon's, which writes its own again when the film is over.
fn air(
    mut reel: ResMut<Reel>,
    mut eye: Query<(&mut EnvironmentMapLight, &mut DistanceFog), With<Eye>>,
    mut lights: Query<&mut DirectionalLight, Without<Mine>>,
    mut clear: ResMut<ClearColor>,
) {
    if !matches!(reel.stage, Stage::Rolling(_)) {
        return;
    }
    let set = reel.shots[reel.shot()].set;
    let air = film::air(reel.t, set);
    let haze = Color::linear_rgb(air.haze[0], air.haze[1], air.haze[2]);
    for (mut around, mut fog) in &mut eye {
        if reel.old.is_none() {
            reel.old = Some((fog.color, clear.0));
        }
        around.intensity = air.fill;
        fog.color = haze;
        fog.falloff = FogFalloff::Linear { start: air.near, end: air.far };
    }
    clear.0 = haze;
    for mut light in &mut lights {
        light.illuminance = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_is_only_in_one_place() {
        let (shots, scenes) = (film::shots(), film::scenes());
        assert!(shots.windows(2).all(|w| w[0].from < w[1].from));
        for (i, a) in scenes.iter().enumerate() {
            assert!(a.from < a.to && !a.way.is_empty() && !a.acts.is_empty());
            assert!(a.way.windows(2).all(|w| w[0].0 <= w[1].0), "{} at {}", film::CAST[a.who], a.from);
            for b in &scenes[i + 1..] {
                assert!(a.who != b.who || a.to <= b.from || b.to <= a.from, "{} at {} and {}", film::CAST[a.who], a.from, b.from);
            }
            // A stay does not go on in another set.
            let sets: Vec<Set> = shots.iter().filter(|s| s.from >= a.from && s.from < a.to).map(|s| s.set).collect();
            assert!(sets.windows(2).all(|w| w[0] == w[1]), "{} at {}", film::CAST[a.who], a.from);
        }
        assert!((45.0..=60.0).contains(&film::END));
    }

    #[test]
    fn its_words_are_there() {
        for (key, from, to) in film::LINES {
            assert!(from < to);
            for lang in [Lang::English, Lang::Danish] {
                assert_ne!(ug_text::text(lang, key), key);
            }
        }
    }
}
