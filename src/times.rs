//! `--times`: what each system costs in each frame, how much is on the stage, and how much of it is made anew, as a table in the log.
//! Every system of every schedule is put into a wrapper with a watch, just before the program starts; without `--times` nothing is.
//! The engine is built without names of systems, so ours are called by crate and place in its `build`, those of the engine by set.

use bevy::{
    ecs::{
        change_detection::{CheckChangeTicks, Tick},
        schedule::{ApplyDeferred, InternedSystemSet, NodeId, Schedules, SystemWithAccess, graph::Direction},
        system::{RunSystemError, System, SystemAccess, SystemIn, SystemStateFlags},
        world::{DeferredWorld, unsafe_world_cell::UnsafeWorldCell},
    },
    mesh::skinning::SkinnedMesh,
    platform::collections::HashSet,
    prelude::*,
    render::RenderApp,
    utils::prelude::DebugName,
};
use std::{
    any::TypeId,
    fmt::Write,
    sync::{
        Arc,
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use ug_view::{Bodies, Game};

/// Which of the systems in `Update` are whose.
#[derive(Resource, Default)]
struct Owners(Vec<(&'static str, usize, usize)>);

/// Adds one of our plugins and remembers which systems it brought.
pub fn add<P: Plugin>(app: &mut App, plugin: P) {
    let count = |app: &App| app.get_schedule(Update).map_or(0, |s| s.graph().systems.len());
    let from = count(app);
    app.add_plugins(plugin);
    let to = count(app);
    let name = std::any::type_name::<P>().split("::").next().unwrap_or_default();
    app.world_mut().get_resource_or_init::<Owners>().0.push((name, from, to));
}

struct Row {
    name: String,
    schedule: String,
    ours: bool,
    spent: Arc<AtomicU64>,
    /// Milliseconds, by frame.
    each: Vec<f32>,
}
#[derive(Resource, Default)]
pub struct Times {
    /// Whether these frames count: not while the first ones load models and make pipelines.
    pub on: bool,
    rows: Vec<Row>,
    frames: usize,
    /// Meshes, images, materials: how many were added or changed; and bytes of images.
    fresh: [usize; 4],
}

struct Timed {
    inner: SystemWithAccess,
    spent: Arc<AtomicU64>,
    busy: Arc<AtomicBool>,
}
/// Who is at work now, for [`guard`].
static AT_WORK: Mutex<Vec<(String, Arc<AtomicBool>)>> = Mutex::new(Vec::new());

/// Ends a run that hangs, and says in which systems.
pub fn guard(seconds: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        let busy = AT_WORK.lock().map(|all| all.iter().filter(|w| w.1.load(Ordering::Relaxed)).map(|w| w.0.clone()).collect::<Vec<_>>());
        eprintln!("BROKEN: no end after {seconds} s; at work: {:?}", busy.unwrap_or_default());
        std::process::exit(3);
    });
}
impl Timed {
    fn note(&self, since: Instant) {
        self.spent.fetch_add(since.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}
impl System for Timed {
    type In = ();
    type Out = ();
    fn name(&self) -> DebugName {
        self.inner.name()
    }
    fn system_type(&self) -> TypeId {
        self.inner.system_type()
    }
    fn flags(&self) -> SystemStateFlags {
        self.inner.flags()
    }
    unsafe fn run_unsafe(&mut self, input: SystemIn<'_, Self>, world: UnsafeWorldCell) -> Result<(), RunSystemError> {
        let since = Instant::now();
        self.busy.store(true, Ordering::Relaxed);
        // SAFETY: the caller keeps the same promises for the system inside.
        let done = unsafe { self.inner.run_unsafe(input, world) };
        self.busy.store(false, Ordering::Relaxed);
        self.note(since);
        done
    }
    fn apply_deferred(&mut self, world: &mut World) {
        let since = Instant::now();
        self.inner.apply_deferred(world);
        self.note(since);
    }
    fn queue_deferred(&mut self, world: DeferredWorld) {
        self.inner.queue_deferred(world);
    }
    fn initialize(&mut self, world: &mut World) -> SystemAccess {
        self.inner.initialize(world)
    }
    fn check_change_tick(&mut self, check: CheckChangeTicks) {
        self.inner.check_change_tick(check);
    }
    fn default_system_sets(&self) -> Vec<InternedSystemSet> {
        self.inner.default_system_sets()
    }
    fn get_last_run(&self) -> Tick {
        self.inner.get_last_run()
    }
    fn set_last_run(&mut self, last_run: Tick) {
        self.inner.set_last_run(last_run);
    }
}

/// Call it from `Plugin::build` of the last plugin, and [`wrap`] from its `finish`.
pub fn build(app: &mut App) {
    guard(130);
    app.init_resource::<Times>().add_systems(First, collect).add_systems(Last, count);
}

pub fn wrap(app: &mut App) {
    let owners = std::mem::take(&mut app.world_mut().get_resource_or_init::<Owners>().0);
    let mut rows = Vec::new();
    watch(app.world_mut(), "", &owners, &mut rows);
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        watch(render.world_mut(), "render ", &[], &mut rows);
    }
    app.world_mut().resource_mut::<Times>().rows = rows;
}

fn watch(world: &mut World, side: &str, owners: &[(&'static str, usize, usize)], rows: &mut Vec<Row>) {
    let Some(mut schedules) = world.get_resource_mut::<Schedules>() else { return };
    for (label, schedule) in schedules.iter_mut() {
        let place = format!("{side}{label:?}");
        let graph = schedule.graph_mut();
        let found: Vec<_> = (graph.systems.iter().enumerate())
            .map(|(nr, (key, ..))| {
                let owner = owners.iter().find(|(_, from, to)| place == "Update" && (*from..*to).contains(&nr));
                let name = match owner {
                    Some((name, from, _)) => format!("{name} {}", nr - from + 1),
                    None => {
                        let sets = graph.hierarchy().graph().neighbors_directed(NodeId::System(key), Direction::Incoming);
                        let sets = sets.filter_map(|set| match set {
                            NodeId::Set(set) => graph.system_sets.get(set).map(|s| format!("{s:?}")),
                            NodeId::System(_) => None,
                        });
                        let sets: Vec<String> = sets.filter(|s| !s.starts_with("SystemTypeSet") && !s.starts_with("Anonymous")).collect();
                        format!("{nr} {}", sets.join("+"))
                    }
                };
                (key, name, owner.is_some())
            })
            .collect();
        for (key, name, ours) in found {
            let Some(slot) = graph.systems.get_mut(key) else { continue };
            // The engine knows these by their type and treats them in its own way.
            if slot.system_type() == TypeId::of::<ApplyDeferred>() {
                continue;
            }
            let (spent, busy) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
            let inner = std::mem::replace(slot, SystemWithAccess::new(Box::new(ApplyDeferred)));
            *slot = SystemWithAccess::new(Box::new(Timed { inner, spent: spent.clone(), busy: busy.clone() }));
            if let Ok(mut all) = AT_WORK.lock() {
                all.push((format!("{place} / {name}"), busy));
            }
            rows.push(Row { name, schedule: place.clone(), ours, spent, each: Vec::new() });
        }
    }
}

/// Takes the watches of the frame before.
fn collect(mut times: ResMut<Times>) {
    let on = times.on;
    for row in &mut times.rows {
        let spent = row.spent.swap(0, Ordering::Relaxed) as f32 / 1e6;
        if on {
            row.each.push(spent);
        }
    }
    times.frames += usize::from(on);
}

fn count(
    mut times: ResMut<Times>,
    mut meshes: MessageReader<AssetEvent<Mesh>>,
    mut images: MessageReader<AssetEvent<Image>>,
    mut materials: MessageReader<AssetEvent<StandardMaterial>>,
    pictures: Res<Assets<Image>>,
) {
    fn new<A: Asset>(e: &AssetEvent<A>) -> Option<AssetId<A>> {
        match e {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id),
            _ => None,
        }
    }
    let changed: Vec<_> = images.read().filter_map(new).collect();
    let bytes = changed.iter().filter_map(|id| pictures.get(*id)?.data.as_ref()).map(Vec::len).sum::<usize>();
    let add = [meshes.read().filter_map(new).count(), changed.len(), materials.read().filter_map(new).count(), bytes];
    if times.on {
        times.fresh.iter_mut().zip(add).for_each(|(sum, n)| *sum += n);
    }
}

struct Sums {
    mean: f32,
    high: f32,
    most: f32,
}
fn sums(each: &[f32]) -> Sums {
    let mut sorted = each.to_vec();
    sorted.sort_by(f32::total_cmp);
    let at = |share: f32| sorted.get(((sorted.len() as f32 * share) as usize).min(sorted.len().saturating_sub(1))).copied().unwrap_or(0.0);
    Sums { mean: each.iter().sum::<f32>() / each.len().max(1) as f32, high: at(0.98), most: at(1.0) }
}

/// The table, printed at the end of a run.
pub fn report(world: &mut World) -> String {
    let mut out = String::new();
    let stage = stage(world);
    let times = world.resource::<Times>();
    let n = times.frames.max(1);
    let line = |out: &mut String, name: &str, each: &[f32]| {
        let s = sums(each);
        let _ = writeln!(out, "TIMES {:>9.4} {:>9.4} {:>9.4}  {name}", s.mean, s.high, s.most);
    };
    let _ = writeln!(out, "TIMES {} frames; {stage}", times.frames);
    let [meshes, images, materials, bytes] = times.fresh.map(|sum| sum as f32 / n as f32);
    let _ = writeln!(out, "TIMES new or changed a frame: meshes {meshes:.2}, images {images:.2} ({bytes:.0} bytes), materials {materials:.2}");
    let _ = writeln!(out, "TIMES      mean       98%      most  milliseconds a frame");
    let total = |wanted: &dyn Fn(&Row) -> bool| -> Vec<f32> {
        let mut sum = vec![0.0; times.frames];
        for row in times.rows.iter().filter(|r| wanted(r)) {
            sum.iter_mut().zip(&row.each).for_each(|(s, e)| *s += e);
        }
        sum
    };
    let ours = total(&|r| r.ours);
    line(&mut out, "ALL OF OURS", &ours);
    let mut crates: Vec<&str> = times.rows.iter().filter(|r| r.ours).filter_map(|r| r.name.split(' ').next()).collect();
    crates.dedup();
    for name in crates {
        line(&mut out, name, &total(&|r| r.ours && r.name.split(' ').next() == Some(name)));
    }
    let mean = |r: &Row| r.each.iter().sum::<f32>() / n as f32;
    let list = |out: &mut String, ours: bool, many: usize| {
        let mut rows: Vec<&Row> = times.rows.iter().filter(|r| r.ours == ours && mean(r) > 0.001).collect();
        rows.sort_by(|a, b| mean(b).total_cmp(&mean(a)));
        for row in rows.into_iter().take(many) {
            line(out, &if ours { row.name.clone() } else { format!("{} / {}", row.schedule, row.name) }, &row.each);
        }
    };
    let _ = writeln!(out, "TIMES -- each of ours");
    list(&mut out, true, 60);
    let _ = writeln!(out, "TIMES -- the dearest frames");
    let mut order: Vec<usize> = (0..times.frames).collect();
    order.sort_by(|a, b| ours[*b].total_cmp(&ours[*a]));
    for frame in order.into_iter().take(6) {
        let mut rows: Vec<&Row> = times.rows.iter().filter(|r| r.ours).collect();
        rows.sort_by(|a, b| b.each[frame].total_cmp(&a.each[frame]));
        let most: Vec<String> = rows.iter().take(4).map(|r| format!("{} {:.2}", r.name, r.each[frame])).collect();
        let _ = writeln!(out, "TIMES frame {frame}: {:.2} ms: {}", ours[frame], most.join(", "));
    }
    let _ = writeln!(out, "TIMES -- schedules (some run inside others)");
    let mut schedules: Vec<&str> = times.rows.iter().map(|r| r.schedule.as_str()).collect();
    schedules.dedup();
    for name in schedules {
        let each = total(&|r| !r.ours && r.schedule == name);
        if sums(&each).mean > 0.01 {
            line(&mut out, name, &each);
        }
    }
    let _ = writeln!(out, "TIMES -- the engine's own");
    list(&mut out, false, 40);
    out
}

fn stage(world: &mut World) -> String {
    let creatures = world.resource::<Game>().sim.creatures.len();
    let bodies = world.resource::<Bodies>().0.len();
    let entities = world.entities().count_spawned();
    let assets = [
        world.resource::<Assets<Mesh>>().len(),
        world.resource::<Assets<Image>>().len(),
        world.resource::<Assets<StandardMaterial>>().len(),
    ];
    let (mut pieces, mut seen, mut skinned, mut skinned_seen, mut pairs) = (0, 0, 0, 0, HashSet::new());
    let mut all = world.query::<(&ViewVisibility, &Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>, Has<SkinnedMesh>)>();
    for (visible, mesh, material, bones) in all.iter(world) {
        (pieces, skinned) = (pieces + 1, skinned + usize::from(bones));
        if visible.get() {
            (seen, skinned_seen) = (seen + 1, skinned_seen + usize::from(bones));
            // Bodies have a material of their own kind; two for all of them.
            pairs.insert((mesh.0.id(), material.map(|m| m.0.id())));
        }
    }
    let (mut lights, mut shadows) = (0, 0);
    for (visible, light) in world.query::<(&ViewVisibility, &PointLight)>().iter(world) {
        if visible.get() && light.intensity > 0.0 {
            (lights, shadows) = (lights + 1, shadows + usize::from(light.shadow_maps_enabled));
        }
    }
    let moving = world.query::<&AnimationGraphHandle>().iter(world).filter(|g| g.0 != Handle::default()).count();
    let [meshes, images, materials] = assets;
    format!(
        "creatures {creatures}, bodies {bodies}, entities {entities}; meshes {meshes}, images {images}, materials {materials}; pieces \
         {pieces}, seen {seen} as {} kinds; skinned {skinned}, seen {skinned_seen}, bones moving {moving}; lights {lights}, with shadow \
         {shadows}",
        pairs.len()
    )
}
