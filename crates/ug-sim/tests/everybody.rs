//! Everybody on the roster, one by one, in the whole game without pictures and with the attack data of the real models: it fights, it
//! can be beaten and dies, it learns, its blows come at their levels and do what they say, and prison makes bones or friends of it.
//!
//! `cargo test -p ug-sim --test everybody -- --nocapture` prints a line for each.

use std::collections::{BTreeMap, BTreeSet};
use ug_contract::{testing::draw, *};

const ME: Keeper = Keeper(0);
const RIVAL: Keeper = Keeper(1);
const SLOTS: [Slot; 3] = [Slot::A, Slot::B, Slot::Special];
const STURDY: i32 = 1_000_000;

fn rules() -> Rules {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let (rules, sheets) = ug_rules::load(&assets);
    let without: Vec<&str> = rules.kinds.iter().zip(&sheets).filter(|(_, s)| s.is_none()).map(|(k, _)| k.id.as_str()).collect();
    assert!(without.is_empty(), "no model file for {without:?}");
    rules
}
fn everybody(rules: &Rules) -> Vec<KindId> {
    (0..rules.kinds.len()).map(|i| KindId(i as u8)).collect()
}
/// All at once on as many threads as there are; the lines come back in order.
fn each<T: Send>(kinds: &[KindId], work: impl Fn(KindId) -> T + Sync) -> Vec<(KindId, T)> {
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let work = &work;
    let mut all: Vec<(KindId, T)> = std::thread::scope(|s| {
        let lanes: Vec<_> = (0..threads)
            .map(|n| s.spawn(move || kinds.iter().skip(n).step_by(threads).map(|k| (*k, work(*k))).collect::<Vec<_>>()))
            .collect();
        lanes.into_iter().flat_map(|l| l.join().expect("a lane panicked")).collect()
    });
    all.sort_by_key(|(k, _)| k.0);
    all
}
/// Prints what is said about each and fails with all faults together.
fn verdict(rules: &Rules, title: &str, rows: Vec<(KindId, Result<String, String>)>) {
    println!("\n{title}");
    let mut faults = Vec::new();
    for (kind, row) in rows {
        let name = &rules.kind(kind).id;
        match row {
            Ok(line) => println!("  ok    {name:<13} {line}"),
            Err(line) => {
                println!("  FAULT {name:<13} {line}");
                faults.push(format!("{name}: {line}"));
            }
        }
    }
    assert!(faults.is_empty(), "{title}: {} faults\n{}", faults.len(), faults.join("\n"));
}

// ---- a hall --------------------------------------------------------------------------------------------------------------------

/// A small room without a way out, the Ember behind rock: nobody has anything better to do than to fight.
fn pit(seed: u64, wide: usize, deep: usize) -> World {
    let rock = "R".repeat(28);
    let mut rows = vec![rock.clone(); 2];
    rows.extend(vec![format!("R{}{}", ".".repeat(wide), "R".repeat(27 - wide)); deep]);
    rows.extend(vec![rock; 16 - deep]);
    drawn(seed, &rows)
}
fn hall(seed: u64, floor: &str) -> World {
    let rock = "R".repeat(28);
    let mut rows = vec![rock.clone()];
    rows.extend(vec![format!("R{}R", floor.repeat(26)); 16]);
    rows.push(rock);
    drawn(seed, &rows)
}
fn drawn(seed: u64, rows: &[String]) -> World {
    let mut w = draw(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    w.seed = seed;
    // Nobody comes from the town, and the dungeon can't be lost: only those who are put here matter.
    w.town.next_wave = u32::MAX;
    w.keepers[1].plays = false;
    let core = w.add_thing(ThingKind::Core { health: STURDY }, Tile::new(25, 15).middle(), ME);
    w.keepers[0].core = Some(core);
    w
}
fn put(w: &mut World, rules: &Rules, kind: KindId, level: u8, keeper: Keeper, (x, y): (u8, u8)) -> CreatureId {
    w.add_creature(rules, Arrive { kind, level, keeper, at: Tile::new(x, y) })
}
fn named(w: &mut World, rules: &Rules, kind: &str, level: u8, keeper: Keeper, at: (u8, u8)) -> CreatureId {
    put(w, rules, rules.find(kind).unwrap(), level, keeper, at)
}
fn sides(row: &KindRow) -> (Keeper, Keeper) {
    if row.hero { (HEROES, ME) } else { (ME, HEROES) }
}

// ---- fighting and dying --------------------------------------------------------------------------------------------------------

/// Stronger than a beginner it beats him, and he dies of it.
fn beats_somebody(rules: &Rules, kind: KindId) -> Result<String, String> {
    let row = rules.kind(kind);
    let (mine, theirs) = sides(row);
    let weak = if row.hero { "goblin" } else { "levyman" };
    let mut last = String::new();
    for seed in 1..=3 {
        let mut w = hall(seed, ".");
        let me = put(&mut w, rules, kind, 5, mine, (8, 8));
        let foe = named(&mut w, rules, weak, 1, theirs, (13, 8));
        let (mut hits, mut harm, mut down) = (0, 0, 0);
        for t in 0..secs(200) {
            for e in ug_sim::step(&mut w, rules) {
                match e {
                    Event::Hit { whom: Foe::Creature(id), harm: h, .. } if id == foe => (hits, harm) = (hits + 1, harm + h),
                    Event::Downed(id, _) if id == foe => down = t,
                    Event::Died { who, .. } if who == foe => {
                        return Ok(format!(
                            "beat a {weak} in {} s with {hits} hits for {harm}; he was dead {} s later",
                            down / HZ,
                            (t - down) / HZ
                        ));
                    }
                    _ => {}
                }
            }
        }
        last = format!(
            "{hits} hits for {harm} in 200 s and the {weak} lives; it is {:?}",
            w.creatures.get(me).map(|c| (c.driver, c.act, c.body.health))
        );
    }
    Err(last)
}
/// Against two far above it, it goes down and is gone. Who rises by itself does so once.
fn can_die(rules: &Rules, kind: KindId) -> Result<String, String> {
    let row = rules.kind(kind);
    let (mine, theirs) = sides(row);
    let strong = if row.hero { "hollowregent" } else { "lionmarshal" };
    let mut w = hall(1, ".");
    let me = put(&mut w, rules, kind, 1, mine, (8, 8));
    for y in [7, 9] {
        named(&mut w, rules, strong, 8, theirs, (13, y));
    }
    let mut downs = Vec::new();
    for t in 0..secs(300) {
        for e in ug_sim::step(&mut w, rules) {
            match e {
                Event::Downed(id, _) if id == me => downs.push(t / HZ),
                Event::Died { who, .. } if who == me => {
                    let rises = usize::from(row.has(Trick::OnlyRises));
                    let bodies = w.things.iter().filter(|(_, t)| matches!(t.kind, ThingKind::Corpse { of, .. } if of == kind)).count();
                    return match () {
                        _ if downs.len() != 1 + rises => Err(format!("down at {downs:?} s before it died")),
                        _ if (bodies == 0) != row.has(Trick::NeedsNothing) => Err(format!("{bodies} bodies left")),
                        _ => Ok(format!("beaten after {} s, dead after {} s", downs[downs.len() - 1], t / HZ)),
                    };
                }
                _ => {}
            }
        }
    }
    Err(format!("alive after 300 s, down at {downs:?}"))
}

#[test]
fn everybody_beats_a_beginner_who_dies_of_it() {
    let rules = rules();
    // Workers run; they only scratch with their back to the wall, see below.
    let fighters: Vec<KindId> = everybody(&rules).into_iter().filter(|k| !rules.kind(*k).worker).collect();
    verdict(&rules, "Fights and wins", each(&fighters, |k| beats_somebody(&rules, k)));
}
#[test]
fn everybody_can_die() {
    let rules = rules();
    verdict(&rules, "Can be beaten and dies", each(&everybody(&rules), |k| can_die(&rules, k)));
}

// ---- learning and abilities ----------------------------------------------------------------------------------------------------

/// What was seen of one blow.
#[derive(Clone, Debug, Default)]
struct Seen {
    swings: u32,
    lowest: u8,
    hits: u32,
    harm: i32,
    healed: i32,
    status: BTreeSet<Status>,
    moved: bool,
    away: bool,
    raised: u32,
}
/// One with two dazed friends against three who hurt but never fall, or fall at the first touch.
struct Scene<'a> {
    rules: &'a Rules,
    w: World,
    kind: KindId,
    me: CreatureId,
    friends: Vec<CreatureId>,
    foes: Vec<CreatureId>,
    /// The foes fall at a touch and others come: experience.
    easy: bool,
    seen: BTreeMap<Slot, Seen>,
    ups: Vec<u8>,
    /// Swings below the level of the blow.
    early: Vec<(Slot, u8)>,
}
impl<'a> Scene<'a> {
    fn new(rules: &'a Rules, kind: KindId, seed: u64) -> Scene<'a> {
        let (mine, _) = sides(rules.kind(kind));
        let row = rules.kind(kind);
        // A worker runs as long as it can: it stands at the end of a blind tunnel, alone.
        let mut w = if row.worker { pit(seed, 4, 1) } else { pit(seed, 9, 7) };
        let me = put(&mut w, rules, kind, 1, mine, if row.worker { (1, 2) } else { (4, 5) });
        let friend = if mine == ME { "ironhusk" } else { "oathguard" };
        let friends = if row.worker { Vec::new() } else { [(3, 4), (3, 6)].map(|at| named(&mut w, rules, friend, 1, mine, at)).to_vec() };
        Scene {
            rules,
            w,
            kind,
            me,
            friends,
            foes: Vec::new(),
            easy: false,
            seen: BTreeMap::new(),
            ups: Vec::new(),
            early: Vec::new(),
        }
    }
    fn level(&self) -> u8 {
        self.w.creatures.get(self.me).map_or(0, |c| c.level)
    }
    /// The same start for all blows: hurt a little, so that shields, healing and last resorts have a reason.
    fn prepare(&mut self) {
        let row = self.rules.kind(self.kind);
        let (_, theirs) = sides(row);
        // No shots, no fire, no fear: what is seen then comes from the one who is looked at.
        let foe = if row.hero { "lanternjaw" } else { "levyman" };
        self.foes.retain(|id| self.w.creatures.get(*id).is_some_and(|c| c.driver != Driver::Down));
        let places: &[(u8, u8)] = if row.worker { &[(3, 2)] } else { &[(8, 3), (9, 5), (8, 7)] };
        while self.foes.len() < places.len() {
            let at = places[self.foes.len()];
            let level = if self.easy { 5 } else { 1 };
            let id = named(&mut self.w, self.rules, foe, level, theirs, at);
            self.foes.push(id);
        }
        let share = match () {
            _ if row.has(Trick::Splits) => 90,
            _ if row.flees >= 50 => 70,
            _ => 55,
        };
        let easy = self.easy;
        for id in &self.foes {
            if let Some(c) = self.w.creatures.get_mut(*id) {
                c.body.full = if easy { 1 } else { STURDY };
                c.body.health = c.body.full;
            }
        }
        for id in &self.friends {
            if let Some(c) = self.w.creatures.get_mut(*id) {
                c.body.health = c.body.full * 40 / 100;
                if !c.body.has(Status::Stun) {
                    c.body.effects.push(Affliction { status: Status::Stun, until: u32::MAX, power: 0, by: None });
                }
            }
        }
        if let Some(c) = self.w.creatures.get_mut(self.me) {
            c.body.health = c.body.full * share / 100;
            c.raid.going_home = false;
        }
        if row.has(Trick::RaisesDead) && self.w.tick % secs(20) == 1 {
            let of = self.rules.find("levyman").unwrap();
            self.w.add_thing(ThingKind::Corpse { of, level: 4 }, Tile::new(7, 9).middle(), HEROES);
        }
        // Whoever was raised has done his part.
        let bones = self.rules.find("boneguard").unwrap();
        for (id, c) in self.w.creatures.iter_mut() {
            c.gone |= id != self.me && c.kind == bones;
        }
    }
    fn tick(&mut self) {
        self.prepare();
        let before = self.w.creatures.get(self.me).map(|c| c.walk.at).unwrap_or_default();
        let bones = self.rules.find("boneguard").unwrap();
        let out = ug_sim::step(&mut self.w, self.rules);
        let level = self.level();
        for e in &out {
            match *e {
                Event::Swing { who, slot } if who == self.me => {
                    let s = self.seen.entry(slot).or_default();
                    s.lowest = if s.swings == 0 { level } else { s.lowest.min(level) };
                    s.swings += 1;
                    if level < self.rules.kind(self.kind).attack(slot).level {
                        self.early.push((slot, level));
                    }
                }
                Event::LevelUp(id) if id == self.me => self.ups.push(level),
                _ => {}
            }
        }
        let struck = out.iter().find_map(|e| match *e {
            Event::Strike { from: Source::Attack(kind, slot), who, .. } if kind == self.kind && who == Some(self.me) => Some(slot),
            _ => None,
        });
        let c = self.w.creatures.get(self.me);
        // A dive is under the floor before it strikes.
        if let Some(b) = c.and_then(|c| c.fight.blow.filter(|_| c.body.has(Status::Away))) {
            self.seen.entry(b.slot).or_default().away = true;
        }
        let Some(slot) = struck else { return };
        let after = c.map(|c| c.walk.at).unwrap_or_default();
        let element = self.rules.kind(self.kind).attack(slot).element;
        let s = self.seen.entry(slot).or_default();
        s.moved |= before.dist(after) > ONE;
        for e in &out {
            match *e {
                Event::Hit { whom: Foe::Creature(id), harm, element: of, .. } if self.foes.contains(&id) && of == element => {
                    (s.hits, s.harm) = (s.hits + 1, s.harm + harm);
                }
                Event::Healed { by, .. } => s.healed += by,
                Event::Afflicted(_, status) => {
                    s.status.insert(status);
                }
                _ => {}
            }
        }
        s.raised += self.w.asks.arrive.iter().filter(|a| a.kind == bones).count() as u32;
    }
    /// What this blow promises and has not shown yet.
    fn owes(&self, slot: Slot) -> Vec<String> {
        let row = self.rules.kind(self.kind);
        let blow = row.attack(slot);
        let none = Seen::default();
        let s = self.seen.get(&slot).unwrap_or(&none);
        let mut owes = Vec::new();
        if s.swings == 0 {
            return vec!["never used".into()];
        }
        if blow.power > 0 && s.harm == 0 {
            owes.push("no harm".into());
        }
        if blow.power < 0 && s.healed == 0 {
            owes.push("heals nobody".into());
        }
        match blow.status {
            // Both show as health that comes back.
            Some(status @ (Status::Drain | Status::Heal)) if s.healed == 0 => owes.push(format!("no {status:?}")),
            Some(Status::Drain | Status::Heal) | None => {}
            Some(status) if !s.status.contains(&status) => owes.push(format!("no {status:?}")),
            Some(_) => {}
        }
        let instant = matches!(blow.status, Some(Status::Push | Status::Pull | Status::Drain) | None) || blow.power < 0;
        if !instant && blow.lasts < HZ * 7 / 10 {
            owes.push(format!("{:?} for {} ticks only", blow.status, blow.lasts));
        }
        if slot == Slot::Special {
            if row.has(Trick::Blinks) && !s.moved {
                owes.push("does not blink away".into());
            }
            if slips(row) && !s.away {
                owes.push("can be hit all the time".into());
            }
            if row.has(Trick::RaisesDead) && s.raised == 0 {
                owes.push("raises nobody".into());
            }
        }
        if blow.power == 0 && blow.status.is_none() && !row.has(Trick::Blinks) {
            owes.push("does nothing at all".into());
        }
        owes
    }
}

/// Those whose special takes them out of reach for a moment, as its description says.
fn slips(row: &KindRow) -> bool {
    [Trick::Dives, Trick::Blinks, Trick::OnlyRises].iter().any(|t| row.has(*t)) || row.has(Trick::Steals) && row.has(Trick::Disarms)
}

/// A whole life: from level 1 it wins experience, and each blow is there from its level on, not before, and works.
fn grows_into_its_blows(rules: &Rules, kind: KindId) -> Result<String, String> {
    let row = rules.kind(kind);
    let last = if row.worker { 1 } else { SLOTS.map(|s| row.attack(s).level).into_iter().max().unwrap_or(1).max(2) };
    let mut said = Vec::new();
    let mut seen: BTreeMap<Slot, Seen> = BTreeMap::new();
    let mut ups = Vec::new();
    for seed in 1..=4 {
        let mut s = Scene::new(rules, kind, seed);
        while s.level() < last {
            // Long enough at each level to be tempted by what it can't do yet.
            let level = s.level();
            s.easy = false;
            for _ in 0..secs(25) {
                s.tick();
            }
            let full = s.w.creatures.get(s.me).map_or(0, |c| c.body.full);
            s.easy = true;
            let began = s.w.tick;
            while s.level() == level {
                s.tick();
                if s.w.tick > began + secs(180) {
                    let c = s.w.creatures.get(s.me);
                    return Err(format!("still level {level} after 180 s of easy wins: {:?}", c.map(|c| (c.life.xp, c.driver, c.act))));
                }
            }
            let c = s.w.creatures.get(s.me).ok_or("gone")?;
            if c.body.full <= full || s.level() != level + 1 {
                return Err(format!("level {level} to {} with health {full} to {}", s.level(), c.body.full));
            }
        }
        s.easy = false;
        // Those who fall at a touch go, the sturdy ones come.
        for id in std::mem::take(&mut s.foes) {
            if let Some(c) = s.w.creatures.get_mut(id) {
                c.gone = true;
            }
        }
        for _ in 0..secs(90) {
            s.tick();
            if SLOTS.iter().all(|slot| s.owes(*slot).is_empty()) {
                break;
            }
        }
        if !s.early.is_empty() {
            return Err(format!("used below its level: {:?}", s.early));
        }
        ups = s.ups.clone();
        said = SLOTS
            .iter()
            .flat_map(|slot| s.owes(*slot).into_iter().map(move |o| format!("{} ({slot:?}): {o}", row.attack(*slot).label)))
            .collect();
        seen = s.seen;
        if said.is_empty() {
            break;
        }
    }
    let line = SLOTS
        .iter()
        .map(|slot| {
            let (blow, s) = (row.attack(*slot), seen.get(slot).cloned().unwrap_or_default());
            format!(
                "{} from level {}: used {} times first at {}, harm {}, healed {} {:?}{}{}{}",
                blow.label,
                blow.level,
                s.swings,
                s.lowest,
                s.harm,
                s.healed,
                s.status,
                if s.moved { " moved" } else { "" },
                if s.away { " dived" } else { "" },
                if s.raised > 0 { " raised" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if said.is_empty() { Ok(format!("levels {ups:?}; {line}")) } else { Err(format!("{}. Seen: {line}", said.join(", "))) }
}

#[test]
fn everybody_learns_and_every_blow_comes_at_its_level_and_works() {
    let rules = rules();
    verdict(&rules, "Learns, and its blows work", each(&everybody(&rules), |k| grows_into_its_blows(&rules, k)));
}

#[test]
fn a_blob_becomes_two_a_whistle_calls_a_friend_and_axes_open_doors() {
    let rules = rules();
    let mut w = hall(1, ".");
    let gloop = rules.find("gloop").unwrap();
    let blob = put(&mut w, &rules, gloop, 3, ME, (8, 8));
    named(&mut w, &rules, "levyman", 3, HEROES, (10, 8));
    let blobs = |w: &World| w.creatures.iter().filter(|(_, c)| c.kind == gloop && c.keeper == ME).count();
    w.creatures.get_mut(blob).unwrap().body.health /= 2;
    let mut most = 0;
    for _ in 0..secs(30) {
        ug_sim::step(&mut w, &rules);
        most = most.max(blobs(&w));
    }
    assert_eq!(most, 2, "a blob that is half beaten is two, and not more");

    let mut w = hall(1, ".");
    let goblin = named(&mut w, &rules, "goblin", 2, ME, (10, 8));
    // Sees six tiles far, and the foe is nine away.
    let friend = named(&mut w, &rules, "rotcap", 1, ME, (3, 8));
    let foe = named(&mut w, &rules, "levyman", 1, HEROES, (12, 8));
    let mut came = false;
    for _ in 0..secs(20) {
        w.creatures.get_mut(foe).unwrap().body = Body { health: STURDY, full: STURDY, ..Body::default() };
        let out = ug_sim::step(&mut w, &rules);
        let whistles = out.iter().any(|e| matches!(e, Event::Strike { from: Source::Attack(_, Slot::Special), who, .. } if *who == Some(goblin)));
        if whistles {
            came = w.creatures.get(friend).unwrap().fight.foe == Some(Foe::Creature(foe));
            break;
        }
    }
    assert!(came, "the whistle brings nobody");

    // The same hero, with and without his trick.
    let opens = |rules: &Rules| {
        let mut w = draw(&["RRRRRRRRRRRR", "R,,,,D,,,,,R", "RRRRRRRRRRRR"]);
        w.town.next_wave = u32::MAX;
        w.keepers[1].plays = false;
        w.keepers[0].core = Some(w.add_thing(ThingKind::Core { health: STURDY }, Tile::new(10, 1).middle(), ME));
        w.add_thing(ThingKind::Door { kind: DoorKind::Iron, health: 900 }, Tile::new(5, 1).middle(), ME);
        named(&mut w, rules, "stormreaver", 3, HEROES, (2, 1));
        (1..=secs(200)).find(|_| ug_sim::step(&mut w, rules).iter().any(|e| matches!(e, Event::DoorBroken(_))))
    };
    let mut patient = rules.clone();
    let reaver = usize::from(rules.find("stormreaver").unwrap().0);
    patient.kinds[reaver].tricks.retain(|t| *t != Trick::BreaksDoors);
    let (fast, slow) = (opens(&rules), opens(&patient));
    println!("  the door is broken after {fast:?} ticks, by others after {slow:?}");
    assert!(fast.is_some_and(|f| slow.is_none_or(|s| f * 2 < s)), "{fast:?} {slow:?}");
}

/// A dwarf who has changed sides digs what is marked and then goes his own way again; his keg opens the walls of others, not ours.
#[test]
fn a_powderbeard_digs_for_his_keeper_and_his_keg_breaks_walls() {
    let rules = rules();
    let mut w = draw(&["RRRRRRRRRRRR", "R,,,,,,####R", "RRRRRRRRRRRR"]);
    w.town.next_wave = u32::MAX;
    w.keepers[1].plays = false;
    w.keepers[0].core = Some(w.add_thing(ThingKind::Core { health: STURDY }, Tile::new(1, 1).middle(), ME));
    let dwarf = named(&mut w, &rules, "powderbeard", 2, ME, (3, 1));
    let marked = [7, 8, 9].map(|x| Tile::new(x, 1));
    for t in marked {
        w.map[t].marked.set(ME, true);
    }
    let dug = (1..=secs(120)).find(|_| {
        ug_sim::step(&mut w, &rules);
        marked.iter().all(|t| w.map[*t].ground.open())
    });
    println!("  the dwarf has dug three tiles after {:?} s", dug.map(|t| t / HZ));
    assert!(dug.is_some(), "{:?}", w.creatures.get(dwarf).map(|c| (c.driver, c.work.task, c.life.plan)));
    for _ in 0..secs(3) {
        ug_sim::step(&mut w, &rules);
    }
    assert_eq!(w.creatures.get(dwarf).unwrap().driver, Driver::Life, "nothing more to dig");

    for (owner, falls) in [(RIVAL, true), (ME, false)] {
        let mut w = pit(1, 9, 1);
        let walls: Vec<Tile> = (1..=9).flat_map(|x| [Tile::new(x, 1), Tile::new(x, 3)]).collect();
        for t in &walls {
            (w.map[*t].ground, w.map[*t].owner) = (Ground::Wall, owner);
        }
        let dwarf = named(&mut w, &rules, "powderbeard", 2, ME, (2, 2));
        let foe = named(&mut w, &rules, "levyman", 1, HEROES, (5, 2));
        let mut kegs = 0;
        for _ in 0..secs(60) {
            for id in [dwarf, foe] {
                if let Some(c) = w.creatures.get_mut(id) {
                    (c.body.health, c.body.full) = (STURDY, STURDY);
                }
            }
            for e in ug_sim::step(&mut w, &rules) {
                kegs += u32::from(matches!(e, Event::Strike { from: Source::Attack(_, Slot::Special), who, .. } if who == Some(dwarf)));
            }
        }
        let open = walls.iter().filter(|t| w.map[**t].ground.open()).count();
        println!("  {kegs} kegs opened {open} walls of keeper {}", owner.0);
        assert!(kegs > 0 && (open > 0) == falls, "{kegs} kegs, {open} walls of {owner:?}");
    }
}
#[test]
fn those_who_know_traps_break_them_leaders_teach_and_clouds_teach_their_maker() {
    let rules = rules();
    for (kind, breaks) in [("lockfinger", true), ("boltwright", true), ("levyman", false)] {
        let mut w = hall(1, ".");
        w.keepers[1].core = Some(w.add_thing(ThingKind::Core { health: STURDY }, Tile::new(25, 2).middle(), RIVAL));
        let row = rules.device(Device::Trap(TrapKind::Snap));
        let trap = ThingKind::Trap { kind: TrapKind::Snap, health: row.health, shots: row.shots, ready_at: 0 };
        let trap = w.add_thing(trap, Tile::new(8, 8).middle(), RIVAL);
        let me = named(&mut w, &rules, kind, 1, ME, (4, 8));
        let gone = (1..=secs(90)).find(|_| {
            // It stays where it can see it, whatever it would like to do today.
            if let Some(c) = w.creatures.get_mut(me)
                && c.driver == Driver::Life
            {
                (c.life.plan, c.life.there, c.life.until, c.life.place) = (Plan::Idle, true, u32::MAX, None);
            }
            ug_sim::step(&mut w, &rules);
            w.things.get(trap).is_none_or(|t| t.gone)
        });
        println!("  a {kind} has broken the trap after {:?} s", gone.map(|t| t / HZ));
        assert_eq!(gone.is_some(), breaks, "{kind}: {:?}", w.creatures.get(me).map(|c| (c.driver, c.act, c.tile(), c.fight.foe)));
    }

    let learned = |teacher: bool| {
        let mut w = hall(1, ",");
        room(&mut w, RoomKind::DrillYard, (6, 6), (9, 9));
        w.keepers[0].stock.gold = 5000;
        let (yard, _) = w.room_at(Tile::new(7, 7)).unwrap();
        let ask = |w: &mut World, id: CreatureId, plan: Plan| {
            let life = &mut w.creatures.get_mut(id).unwrap().life;
            (life.asked, life.asked_room) = (Some((plan, u32::MAX)), Some(yard));
        };
        let recruit = named(&mut w, &rules, "levyman", 1, ME, (7, 7));
        ask(&mut w, recruit, Plan::Train);
        if teacher {
            let knight = named(&mut w, &rules, "oathguard", 6, ME, (8, 8));
            ask(&mut w, knight, Plan::Guard);
        }
        for _ in 0..secs(30) {
            ug_sim::step(&mut w, &rules);
        }
        let c = w.creatures.get(recruit).unwrap();
        c.life.xp + rules.base.xp * u32::from(c.level) * u32::from(c.level - 1) / 2
    };
    let (alone, taught) = (learned(false), learned(true));
    println!("  in half a minute a recruit learns {alone}, beside an oathguard {taught}");
    assert!(alone > 0 && taught * 100 > alone * 125, "{alone} {taught}");

    // Far from its maker somebody dies of a cloud.
    let mut w = hall(1, ".");
    let maker = named(&mut w, &rules, "goblin", 1, ME, (3, 3));
    let foe = named(&mut w, &rules, "levyman", 2, HEROES, (20, 12));
    w.creatures.get_mut(foe).unwrap().body.health = 1;
    let from = Source::Attack(rules.find("goblin").unwrap(), Slot::B);
    let cloud = ThingKind::Cloud { from, status: Status::Poison, power: 5, radius: 3 * ONE, until: secs(20), by: Some(maker) };
    w.add_thing(cloud, Tile::new(20, 12).middle(), ME);
    for _ in 0..secs(8) {
        ug_sim::step(&mut w, &rules);
    }
    let xp = w.creatures.get(maker).unwrap().life.xp;
    println!("  the maker of a cloud learns {xp} from who dies in it");
    assert!(xp > 0);
}

// ---- prison --------------------------------------------------------------------------------------------------------------------

fn room(w: &mut World, kind: RoomKind, (x0, y0): (u8, u8), (x1, y1): (u8, u8)) {
    let tiles: Vec<Tile> = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| Tile::new(x, y))).collect();
    let id = w.rooms.add(Room { kind, owner: ME, tiles: tiles.clone(), worth: 1024, spots: tiles.clone(), fittings: Vec::new() });
    for t in tiles {
        w.map[t].room = Some(id);
    }
}
/// Beaten by a guard, carried off by a worker, and then what the keeper has ordered.
fn goes_through_prison(rules: &Rules, kind: KindId, fate: Fate) -> Result<String, String> {
    let row = rules.kind(kind);
    let mut w = hall(1, ",");
    for (kind, from, to) in [
        (RoomKind::Cells, (2, 2), (4, 4)),
        (RoomKind::Parlour, (7, 2), (9, 4)),
        (RoomKind::GuardPost, (4, 6), (6, 7)),
        (RoomKind::Den, (20, 2), (23, 5)),
    ] {
        room(&mut w, kind, from, to);
    }
    w.keepers[0].stock.gold = 5000;
    let guard = named(&mut w, rules, "ironhusk", 8, ME, (12, 9));
    let worker = put(&mut w, rules, rules.worker(), 1, ME, (10, 9));
    let captive = put(&mut w, rules, kind, 4, if row.hero { HEROES } else { RIVAL }, (14, 9));
    w.creatures.get_mut(captive).unwrap().body.health = 1;
    w.send(ME, Order::CellRule { fate });
    // Whoever puts itself together again has to be beaten twice, and a blob is two.
    let bones = rules.find("boneguard").unwrap();
    let (mut downed, mut jailed, mut ended) = (0, 0, None);
    for t in 1..=secs(900) {
        for e in ug_sim::step(&mut w, rules) {
            match e {
                Event::Downed(id, _) if id == captive => downed = t,
                Event::Jailed(id, ME) if id == captive => jailed = t,
                Event::Withered { who, rises, .. } if who == captive => ended = Some((t, rises)),
                Event::Turned(id, ME) if id == captive => ended = Some((t, true)),
                Event::BrokeOut(id, _) if id == captive => return Err("broke out under the eyes of a guard".into()),
                Event::Died { who, .. } if who == captive => return Err(format!("died: down at {} s, jailed at {} s", downed / HZ, jailed / HZ)),
                _ => {}
            }
        }
        if ended.is_some() {
            break;
        }
        // Fresh, so that neither hunger nor wages come between.
        if let Some(c) = w.creatures.get_mut(guard) {
            c.body.health = c.body.full;
        }
    }
    let Some((end, true)) = ended else {
        let c = w.creatures.get(captive);
        return Err(format!(
            "down at {} s, jailed at {} s, then {ended:?}: {:?}",
            downed / HZ,
            jailed / HZ,
            c.map(|c| (c.driver, c.captive, c.tile()))
        ));
    };
    for _ in 0..3 {
        ug_sim::step(&mut w, rules);
    }
    let (want, level) = if fate == Fate::Wither { (bones, 2) } else { (kind, 4) };
    let recruit = w.creatures.iter().find(|(id, c)| *id != guard && c.kind == want && c.keeper == ME).map(|(id, c)| (id, c.clone()));
    let Some((recruit, c)) = recruit else { return Err(format!("nobody joined after {} s", end / HZ)) };
    if c.level != level || c.captive.is_some() || c.driver != Driver::Life {
        return Err(format!("joined as level {} {:?} {:?}", c.level, c.driver, c.captive));
    }
    // Alone against somebody from the town: it fights for its new keeper.
    for id in [guard, worker] {
        w.creatures.get_mut(id).unwrap().gone = true;
    }
    let at = Tile::new(12, 12);
    let c = w.creatures.get_mut(recruit).unwrap();
    c.body.health = c.body.full;
    (c.walk.at, c.walk.was, c.walk.last) = (Tile::new(9, 12).middle(), Tile::new(9, 12).middle(), Tile::new(9, 12).middle());
    c.halt();
    let foe = w.add_creature(rules, Arrive { kind: rules.find("levyman").unwrap(), level: 1, keeper: HEROES, at });
    let mut harm = 0;
    for t in 0..secs(120) {
        for e in ug_sim::step(&mut w, rules) {
            match e {
                Event::Hit { whom: Foe::Creature(id), harm: h, .. } if id == foe => harm += h,
                Event::Downed(id, _) if id == foe => {
                    return Ok(format!(
                        "beaten {} s, behind bars {} s, {} {} s, beat a levyman {} s after that",
                        downed / HZ,
                        jailed / HZ,
                        if fate == Fate::Wither { "bones" } else { "a friend" },
                        end / HZ,
                        t / HZ
                    ));
                }
                _ => {}
            }
        }
    }
    // Two of the same strength: it need not win, but it has to be a fight.
    if harm >= 50 {
        return Ok(format!("jailed after {} s, joined after {} s, a hard fight with {harm} harm", jailed / HZ, end / HZ));
    }
    let c = w.creatures.get(recruit);
    Err(format!("the recruit beats nobody, harm {harm}: {:?}", c.map(|c| (c.driver, c.act, c.body.health, c.fight.foe))))
}
/// Workers and hollow bones are no captives one can starve; the bones have a test of their own in `ug-cells`.
fn captives(rules: &Rules) -> Vec<KindId> {
    everybody(rules).into_iter().filter(|k| !rules.kind(*k).has(Trick::NeedsNothing)).collect()
}
/// Wounded and with a den, nobody after him: he gets well.
fn gets_well(rules: &Rules, kind: KindId) -> Result<String, String> {
    let mut w = hall(1, ",");
    room(&mut w, RoomKind::Den, (20, 2), (23, 5));
    w.keepers[0].stock.gold = 500;
    let me = put(&mut w, rules, kind, 2, ME, (12, 9));
    let c = w.creatures.get_mut(me).unwrap();
    c.body.health = c.body.full * 40 / 100;
    let mut best = 0;
    for t in 0..secs(700) {
        ug_sim::step(&mut w, rules);
        let Some(c) = w.creatures.get(me) else { return Err("gone".into()) };
        best = best.max(c.body.share());
        if best >= 95 {
            return Ok(format!("from 40 to {best} hundredths in {} s", t / HZ));
        }
    }
    Err(format!("at most {best} hundredths of its health in 700 s: {:?}", w.creatures.get(me).map(|c| (c.life.plan, c.life.tired, c.life.bed))))
}
#[test]
fn everybody_gets_well_in_the_keepers_den() {
    let rules = rules();
    verdict(&rules, "Gets well", each(&captives(&rules), |k| gets_well(&rules, k)));
}
#[test]
fn everybody_starves_to_a_boneguard_who_fights_for_the_keeper() {
    let rules = rules();
    verdict(&rules, "Starves and rises as bones", each(&captives(&rules), |k| goes_through_prison(&rules, k, Fate::Wither)));
}
#[test]
fn everybody_can_be_talked_round_and_fights_for_the_keeper() {
    let rules = rules();
    verdict(&rules, "Talked round", each(&captives(&rules), |k| goes_through_prison(&rules, k, Fate::Persuade)));
}
