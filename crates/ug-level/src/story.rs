//! Triggers, finds, tasks, waves, and who has won: writes [`World::story`] and [`World::over`].

use crate::{arena, fall, showcase};
use ug_contract::*;

const ME: Keeper = Keeper(0);
/// How often triggers, waves and finds are looked at. Nobody sees half a second.
const EVERY: u32 = 10;
/// A wave of which nobody was seen by then, or which still stands about somewhere after so long, counts as beaten: no level hangs.
const NOBODY_CAME: u32 = secs(15);
const TOO_LONG: u32 = secs(600);
/// From middle to middle.
const PICK: i32 = ONE * 7 / 10;
/// So near somebody has to come to wake a sleeper.
const WAKES: i32 = ONE * 3 / 2;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.over.is_some() {
        return;
    }
    fall::hand_over(w);
    let winner = if w.company.alone() { decided(w) } else { fall::fallen(w, rules, out) };
    if let Some(winner) = winner {
        end(w, winner, out);
        return;
    }
    if !w.company.alone() {
        fall::silence(w);
        fall::aim_waves(w);
        fall::turn_entrance(w);
        if let Some(winner) = goal_won(w) {
            end(w, winner, out);
            return;
        }
    }
    match w.story.level.as_str() {
        "arena" => arena::step(w, rules),
        "showcase" => showcase::step(w),
        _ => {}
    }
    if w.tick.is_multiple_of(EVERY) {
        waves(w);
        raids(w);
        pick_up(w, rules);
        wake(w, rules, out);
        count(w, rules);
        triggers(w, rules, out);
    }
}

fn end(w: &mut World, winner: Keeper, out: &mut Vec<Event>) {
    if w.over.is_none() {
        w.over = Some(winner);
        out.push(Event::Over { winner });
    }
}

/// A side whose goal of beaten waves is reached has won; the lowest of its people who still stands names it.
fn goal_won(w: &World) -> Option<Keeper> {
    let goal = usize::from(w.company.goal);
    if goal == 0 {
        return None;
    }
    let beaten = w.story.waves.iter().filter(|n| n.beaten).count();
    if beaten < goal || w.story.waves.len() < goal {
        return None;
    }
    // The same rule as `fall::fallen`: the lowest of the side's people, standing or fallen, who is a friend of the lowest standing one.
    let first = (0..HEROES.0).map(Keeper).find(|k| w.state(*k).plays)?;
    (0..HEROES.0).map(Keeper).find(|k| (w.state(*k).plays || w.company.is_out(*k)) && w.company.friends(first, *k))
}

fn core_health(w: &World, k: Keeper) -> Option<i32> {
    match w.things.get(w.state(k).core?)? {
        Thing { kind: ThingKind::Core { health }, gone: false, .. } => Some(*health),
        _ => None,
    }
}
pub fn lost(w: &World, k: Keeper) -> bool {
    w.state(k).plays && core_health(w, k).is_none_or(|h| h <= 0)
}
fn decided(w: &World) -> Option<Keeper> {
    let alive = |k: &Keeper| w.state(*k).plays && !lost(w, *k);
    let mut others = (1..HEROES.0).map(Keeper);
    let gave_up = w.queue.iter().any(|c| c.tick == w.tick && c.by == ME && c.order == Order::GiveUp);
    if gave_up || lost(w, ME) {
        return Some(others.find(alive).unwrap_or(HEROES));
    }
    let had_rival = (1..HEROES.0).any(|k| w.state(Keeper(k)).plays);
    (had_rival && !others.any(|k| alive(&k))).then_some(ME)
}

/// Keeps account of who came with which wave.
fn waves(w: &mut World) {
    let tick = w.tick;
    let notes = &mut w.story.waves;
    if w.town.wave != w.story.town_wave {
        w.story.town_wave = w.town.wave;
        // In the first seconds the town may only be setting its count.
        if tick > secs(10) {
            notes.push(WaveNote { came: tick, ..WaveNote::default() });
        }
    }
    let known: std::collections::BTreeSet<CreatureId> =
        notes.iter().filter(|n| !n.beaten).flat_map(|n| n.members.iter().copied()).collect();
    if let Some(last) = notes.last_mut().filter(|n| !n.beaten) {
        let free = |c: &Creature| c.keeper == HEROES && c.captive.is_none() && c.driver != Driver::Down;
        last.members.extend(w.creatures.iter().filter(|(id, c)| free(c) && !known.contains(id)).map(|(id, _)| id));
    }
    // Heroes still at the stairs have not all come: with a goal to reach the last wave is not beaten until they have gone.
    let queued = !w.company.alone() && !w.town.waiting.is_empty();
    let last = notes.len().saturating_sub(1);
    for (nr, note) in notes.iter_mut().enumerate().filter(|(_, n)| !n.beaten) {
        let up = |id: &CreatureId| {
            w.creatures.get(*id).is_some_and(|c| c.keeper == HEROES && !c.gone && c.captive.is_none() && c.driver != Driver::Down)
        };
        let age = tick - note.came;
        note.beaten = if queued && nr == last {
            age > TOO_LONG
        } else if note.members.is_empty() {
            age > NOBODY_CAME
        } else {
            age > TOO_LONG || !note.members.iter().any(up)
        };
    }
}

/// How it goes with the captains of the raids a level has called.
fn raids(w: &mut World) {
    let Story { raids, waves, .. } = &mut w.story;
    for raid in raids.iter_mut().filter(|r| r.end == RaidEnd::Coming) {
        let Some(note) = waves.get(usize::from(raid.wave.max(1)) - 1) else { continue };
        if raid.who.is_none() {
            raid.who = note.members.iter().copied().find(|id| w.creatures.get(*id).is_some_and(|c| c.kind == raid.captain));
        }
        // He lies for a while before he is gone: whoever is not there any more has walked home.
        raid.end = match raid.who.map(|id| w.creatures.get(id)) {
            Some(None) => RaidEnd::Home,
            Some(Some(c)) if c.driver == Driver::Down || c.captive.is_some() || c.keeper != HEROES => RaidEnd::Beaten,
            _ => continue,
        };
    }
}

/// Those who sleep in caves join whoever finds them.
fn wake(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let sleepers: Vec<(CreatureId, Pos)> = w.creatures.iter().filter(|(_, c)| c.keeper == NOBODY).map(|(id, c)| (id, c.walk.at)).collect();
    for (id, at) in sleepers {
        let finder = |c: &Creature| c.keeper < HEROES && c.about();
        let found = w.crowd.near(at, WAKES).filter_map(|(id, _)| w.creatures.get(id)).find(|c| finder(c)).map(|c| c.keeper);
        let (Some(keeper), tick) = (found, w.tick) else { continue };
        let Some(c) = w.creatures.get_mut(id) else { continue };
        c.keeper = keeper;
        c.life = Life { mood: 800, joy: tick + secs(5), ..Life::default() };
        c.does(Act::Stand, tick);
        c.driver = c.home(rules);
        out.push(Event::Came(id, keeper));
        if keeper == ME {
            set_flag(&mut w.story, FLAG_WOKEN, 1);
        }
    }
}

/// Whoever of a keeper's people walks over a find has it.
fn pick_up(w: &mut World, rules: &Rules) {
    let finds: Vec<(ThingId, FindKind, Pos)> = w
        .things
        .iter()
        .filter_map(|(id, t)| match t.kind {
            ThingKind::Find(find) if !t.gone => Some((id, find, t.at)),
            _ => None,
        })
        .collect();
    for (id, find, at) in finds {
        let by = w
            .crowd
            .near(at, PICK)
            .filter_map(|(id, _)| Some((id, w.creatures.get(id)?)))
            .find(|(_, c)| c.keeper < HEROES && c.about())
            .map(|(id, c)| (id, c.keeper, c.level, c.life.xp));
        let Some((who, keeper, level, xp)) = by else { continue };
        if let Some(t) = w.things.get_mut(id) {
            t.gone = true;
        }
        let nr = match find {
            FindKind::Gold(gold) => {
                let rest = w.keeper(keeper).earn(gold.into());
                if rest > 0 {
                    w.add_thing(ThingKind::Gold(rest as u16), at, NOBODY);
                }
                0
            }
            FindKind::LevelUp => {
                // As experience, so that growing stays in one place.
                let need = (u32::from(level) * rules.base.xp).saturating_sub(xp).max(1);
                w.asks.mood.push((who, Mood::Learned(need.min(u32::from(u16::MAX)) as u16)));
                1
            }
            FindKind::ShowMap => {
                w.asks.land.push(LandAsk::See { at: at.tile(), radius: 16, by: keeper });
                2
            }
            FindKind::Worker => {
                w.asks.arrive.push(Arrive { kind: rules.worker(), level: 3, keeper, at: at.tile() });
                3
            }
        };
        if keeper == ME {
            set_flag(&mut w.story, FLAG_FIND + nr, 1);
        }
    }
}

fn set_flag(story: &mut Story, nr: u8, to: i32) {
    let nr = usize::from(nr);
    if story.flags.len() <= nr {
        story.flags.resize(nr + 1, 0);
    }
    story.flags[nr] = to;
}

fn count(w: &mut World, rules: &Rules) {
    let beaten = w.story.waves.iter().filter(|n| n.beaten).count() as i32;
    if !w.company.alone() {
        // Hints go to everybody: the one about the gate only while nobody at all has one.
        let gate = (0..HEROES.0).map(Keeper).any(|k| w.state(k).plays && w.rooms_of(k, RoomKind::Gate).next().is_some());
        set_flag(&mut w.story, FLAG_WAVES_BEATEN, beaten);
        let come = w.story.waves.len() as i32;
        set_flag(&mut w.story, FLAG_WAVES_COME, come);
        set_flag(&mut w.story, FLAG_GATE, gate.into());
        return;
    }
    let jail = &w.state(ME).jail;
    let had = i32::from(jail.turned) + i32::from(jail.withered) + i32::from(jail.fled);
    let captives = had + w.creatures.iter().filter(|(_, c)| c.captive.is_some_and(|c| c.of == ME)).count() as i32;
    let health = core_health(w, ME).unwrap_or(0).max(0);
    let hurt = 100 - (i64::from(health) * 100 / i64::from(rules.base.core.max(1))) as i32;
    let gate = i32::from(w.rooms_of(ME, RoomKind::Gate).next().is_some());
    let turned = jail.turned.into();
    // Those on their feet now, out of a cell or out of a grave.
    let guard = rules.kinds.iter().position(|r| r.has(Trick::OnlyRises)).map(|i| KindId(i as u8));
    let bones = w.creatures.iter().filter(|(_, c)| c.keeper == ME && !c.gone && Some(c.kind) == guard).count() as i32;
    let ember = w.core(ME).is_some_and(|t| w.town.known.get(w.map.nr(t)) == Some(&Rumour::Room(RoomKind::Core)));
    let last = w.story.raids.last().map_or(RaidEnd::Coming, |r| r.end);
    for (nr, value) in [
        (FLAG_WAVES_BEATEN, beaten),
        (FLAG_WAVES_COME, w.story.waves.len() as i32),
        (FLAG_DUG, w.story.tally.dug as i32),
        (FLAG_CAPTIVES, captives),
        (FLAG_ESCAPED, w.town.escaped.into()),
        (FLAG_CORE_HURT, hurt),
        (FLAG_GATE, gate),
        (FLAG_BONES, bones),
        (FLAG_TURNED, turned),
        (FLAG_EMBER_KNOWN, ember.into()),
        (FLAG_RAID_BEATEN, (last == RaidEnd::Beaten).into()),
        (FLAG_RAID_HOME, (last == RaidEnd::Home).into()),
    ] {
        set_flag(&mut w.story, nr, value);
    }
}

fn holds(w: &World, rules: &Rules, when: &When) -> bool {
    let flag = |nr: u8| w.story.flags.get(usize::from(nr)).copied().unwrap_or(0);
    let people = |k: Keeper| {
        w.creatures.iter().filter(|(_, c)| c.keeper == k && !c.gone && c.captive.is_none() && !rules.kind(c.kind).worker).count()
    };
    match *when {
        When::After(ticks) => w.tick >= ticks,
        When::Room { keeper, kind, tiles } => {
            w.rooms_of(keeper, kind).map(|(_, r)| r.tiles.len()).sum::<usize>() >= usize::from(tiles).max(1)
        }
        When::Creatures { keeper, at_least } => people(keeper) >= usize::from(at_least),
        When::Gold { keeper, at_least } => w.keepers.get(usize::from(keeper.0)).is_some_and(|k| k.stock.gold >= at_least),
        When::CoreLost(k) => k < HEROES && lost(w, k),
        When::NoneLeft(k) => people(k) == 0,
        When::Waves(n) => flag(FLAG_WAVES_BEATEN) >= i32::from(n),
        When::Flag { nr, at_least } => flag(nr) >= at_least,
        When::FlagBelow { nr, limit } => flag(nr) < limit,
        When::Known(t) => {
            let known = w.map.at(t.x.into(), t.y.into()).and_then(|t| w.town.known.get(w.map.nr(t)));
            !matches!(known, None | Some(Rumour::Unknown | Rumour::Solid))
        }
    }
}

fn triggers(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for i in 0..w.story.rows.len() {
        let row = &w.story.rows[i];
        let ripe = row.done_at.is_none_or(|t| row.again > 0 && w.tick >= t.saturating_add(row.again));
        if !ripe || !row.when.iter().all(|when| holds(w, rules, when)) {
            continue;
        }
        let then = row.then.clone();
        w.story.rows[i].done_at = Some(w.tick);
        for what in then {
            act(w, rules, i, what, out);
        }
    }
}

fn act(w: &mut World, rules: &Rules, row: usize, what: Then, out: &mut Vec<Event>) {
    let plays = |k: Keeper| k < HEROES;
    match what {
        Then::Bring { keeper, at, who } => {
            let Some(at) = w.map.at(at.x.into(), at.y.into()) else { return };
            let near = w.map.fill(at, |t, c| c.ground.open() && c.ground != Ground::Lava && t.far(at) <= 40);
            for (i, (id, level)) in who.iter().enumerate() {
                if let Some(kind) = rules.find(id) {
                    w.asks.arrive.push(Arrive { kind, level: *level, keeper, at: near[i % near.len()] });
                }
            }
        }
        Then::Say(_) => out.push(Event::Say(row as u16)),
        Then::Teach { keeper, what } if plays(keeper) => {
            if w.keeper(keeper).craft.knows.insert(what) {
                out.push(Event::Learned(keeper, what));
            }
        }
        Then::Give { keeper, gold } if plays(keeper) => {
            w.keeper(keeper).earn(gold);
        }
        Then::Teach { .. } | Then::Give { .. } => {}
        Then::SetFlag { nr, to } => set_flag(&mut w.story, nr, to),
        Then::Turn { at, ground, owner } => {
            let Some(at) = w.map.at(at.x.into(), at.y.into()) else { return };
            let now = &w.map[at];
            if now.ground != Ground::Wall && now.owner == NOBODY && now.room.is_none() && now.ground != ground {
                w.asks.land.push(LandAsk::Turn { at, ground, owner });
            }
        }
        Then::Task { nr, done } => {
            if let Some(task) = w.story.tasks.get_mut(usize::from(nr)) {
                task.1 = done;
            }
        }
        Then::Win(k) => end(w, k, out),
        Then::Raid { who, after } => {
            let (nr, tick) = (w.town.wave.max(1), w.tick);
            let easy = w.story.difficulty == Difficulty::Easy;
            let who: Vec<(String, u8)> = who.into_iter().map(|(id, l)| (id, if easy { milder(l) } else { l })).collect();
            raid(w, rules, nr, &who);
            w.town.next_wave = tick + after;
        }
        Then::Show { at, radius } => w.asks.land.push(LandAsk::See { at, radius, by: ME }),
    }
}

/// The level of a hero whom a level has named, in an easy game: the town's own waves are smaller there, but these are counted out.
pub fn milder(level: u8) -> u8 {
    (level * 2).div_ceil(3)
}

/// This wave shall be these; the first of them is the captain on whom it hangs.
pub fn raid<S: AsRef<str>>(w: &mut World, rules: &Rules, wave: u16, who: &[(S, u8)]) {
    let nr = usize::from(wave.max(1)) - 1;
    if w.town.cast.len() <= nr {
        w.town.cast.resize(nr + 1, Vec::new());
    }
    let heroes: Vec<(KindId, u8)> = who.iter().filter_map(|(id, level)| Some((rules.find(id.as_ref())?, *level))).collect();
    if let Some((captain, _)) = heroes.first().copied() {
        w.story.raids.push(Raid { wave: wave.max(1), captain, ..Raid::default() });
    }
    w.town.cast[nr] = heroes;
}
/// The waves from the first one on, as the level wants them.
pub fn cast(w: &mut World, rules: &Rules, waves: &[&[(&str, u8)]]) {
    let row = |row: &&[(&str, u8)]| row.iter().filter_map(|(id, level)| Some((rules.find(id)?, *level))).collect();
    w.town.cast = waves.iter().map(row).collect();
}

// ---- for the levels ------------------------------------------------------------------------------------------------------------

pub fn rule(story: &mut Story, when: Vec<When>, then: Vec<Then>) {
    story.rows.push(Trigger { when, then, again: 0, done_at: None });
}
pub fn say(story: &mut Story, when: Vec<When>, key: &str) {
    rule(story, when, vec![Then::Say(key.into())]);
}
pub fn flag(nr: u8, at_least: i32) -> When {
    When::Flag { nr, at_least }
}
pub fn not_yet(nr: u8) -> When {
    When::FlagBelow { nr, limit: 1 }
}
pub fn has(kind: RoomKind, tiles: u16) -> When {
    When::Room { keeper: ME, kind, tiles }
}

/// One line of the list in the HUD, ticked off when all this holds.
pub fn task(story: &mut Story, key: &str, when: Vec<When>) {
    let nr = story.tasks.len() as u8;
    story.tasks.push((key.into(), false));
    rule(story, when, vec![Then::Task { nr, done: true }]);
}

/// What the HUD lists; the last one is to live through so many waves.
pub fn tasks(story: &mut Story, waves: u16) {
    let mut task = |key: String, when: When| self::task(story, &key, vec![when]);
    task("task.dig".into(), flag(FLAG_DUG, 1));
    task("task.vault".into(), has(RoomKind::Vault, 4));
    task("task.den".into(), has(RoomKind::Den, 4));
    task("task.larder".into(), has(RoomKind::Larder, 4));
    task("task.gate".into(), flag(FLAG_GATE, 1));
    task("task.creature".into(), When::Creatures { keeper: ME, at_least: 1 });
    task("task.study".into(), has(RoomKind::Study, 4));
    task("task.wave1".into(), When::Waves(1));
    task("task.captive".into(), flag(FLAG_CAPTIVES, 1));
    task(format!("task.wave{waves}"), When::Waves(waves));
}

/// For levels whose player has done all this before: danger and news only.
pub fn few_hints(story: &mut Story, rules: &Rules) {
    say(story, vec![When::After(rules.base.first_wave.saturating_sub(secs(60)))], "hint.wave_soon");
    say(story, vec![flag(FLAG_CORE_HURT, 50)], "hint.core");
    finds(story);
}

pub fn finds(story: &mut Story) {
    let keys = ["hint.find.gold", "hint.find.level", "hint.find.map", "hint.find.worker", "hint.find.sleeper"];
    for (i, key) in keys.into_iter().enumerate() {
        let nr = FLAG_FIND + i as u8;
        let then = vec![Then::Say(key.into()), Then::SetFlag { nr, to: 0 }];
        story.rows.push(Trigger { when: vec![flag(nr, 1)], then, again: 1, done_at: None });
    }
}

/// Before the first wave comes, the heroes have dug the last tiles towards the player, unless he has closed them with walls:
/// a wave that can't get in would be no game.
pub fn breach(story: &mut Story, first_wave: u32, tiles: &[Tile]) {
    let mut then = vec![Then::Say("hint.breach".into())];
    then.extend(tiles.iter().map(|at| Then::Turn { at: *at, ground: Ground::Path, owner: NOBODY }));
    rule(story, vec![When::After(first_wave)], then);
}
