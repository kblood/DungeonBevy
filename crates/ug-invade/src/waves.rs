//! Who comes, when, and into which party.

use ug_contract::*;

/// Ticks between two heroes at the entrance.
const APART: u32 = 14;
/// With more heroes than this about, the next wave waits.
const CROWDED: usize = 20;
/// No wave is larger.
const MOST: usize = 18;

/// The heart of each wave; from the ninth on the last four take turns, with higher levels.
const WAVES: [&[&str]; 8] = [
    &["levyman", "levyman", "lockfinger"],
    &["levyman", "levyman", "levyman", "greenwarden"],
    &["oathguard", "levyman", "levyman", "greenwarden", "dawnpriest"],
    &["stormreaver", "oathguard", "levyman", "levyman", "levyman", "greenwarden", "powderbeard"],
    &["oathguard", "stormreaver", "levyman", "levyman", "levyman", "starscribe", "dawnpriest", "greenwarden", "lockfinger"],
    &["oathguard", "horncaller", "stormreaver", "levyman", "levyman", "levyman", "boltwright", "starscribe", "dawnpriest", "greenwarden", "powderbeard"],
    &["oathguard", "oathguard", "stormreaver", "bellfist", "bellfist", "levyman", "levyman", "starscribe", "dawnpriest", "greenwarden", "powderbeard", "horncaller"],
    &["lionmarshal", "oathguard", "oathguard", "horncaller", "bellfist", "stormreaver", "stormreaver", "levyman", "levyman", "starscribe", "dawnpriest", "dawnpriest", "greenwarden", "powderbeard"],
];
/// What they have learned by then; after the last one a level more for every second wave.
const LEVELS: [u16; 8] = [1, 1, 2, 2, 3, 3, 4, 5];
/// One more hero for so much of the bounty, and one level more for so much of it.
const HEAD: u16 = 170;
const VETERANS: u16 = 600;
/// For so much knowledge one of the plain ones stays at home for somebody who fits what waits below.
const FITS: u16 = 90;
/// Who else answers a high bounty.
const MORE: [&str; 6] = ["levyman", "greenwarden", "stormreaver", "bellfist", "oathguard", "starscribe"];

/// Not the dice of the tick: the HUD may ask before the wave is there and gets the same answer.
fn compose(seed: u64, town: &Town) -> Vec<&'static str> {
    let wave = usize::from(town.wave.max(1));
    let nr = if wave <= WAVES.len() { wave - 1 } else { 4 + (wave - 1) % 4 };
    // A level that names its heroes only gets those who answer the bounty and what the town knows.
    let named = town.cast.get(wave - 1).map_or(0, Vec::len);
    let mut who = if named > 0 { Vec::new() } else { WAVES[nr].to_vec() };
    let mut dice = Dice::new(seed ^ (wave as u64).wrapping_mul(0x9E37_79B9));
    if named == 0 && wave <= 2 && dice.chance(500) {
        who.push("levyman");
    }
    for _ in 0..town.bounty / HEAD {
        who.push(dice.pick(&MORE).copied().unwrap_or("levyman"));
    }
    prepare(town, &mut who);
    let traps = town.known.iter().filter(|r| matches!(r, Rumour::Trap(_))).count();
    let vault = town.known.contains(&Rumour::Room(RoomKind::Vault));
    if (vault || traps > 0) && !who.contains(&"lockfinger") {
        who.push("lockfinger");
    }
    if traps > 3 && !who.contains(&"boltwright") {
        who.push("boltwright");
    }
    if town.needs_digger && !who.contains(&"powderbeard") {
        who.push("powderbeard");
    }
    // Easy games have fewer, hard ones more.
    let force = if town.force == 0 { 100 } else { usize::from(town.force) };
    let heads = ((named + who.len()) * force).div_ceil(100).clamp(1, MOST.max(named));
    while named + who.len() < heads {
        who.push(dice.pick(&MORE).copied().unwrap_or("levyman"));
    }
    who.truncate(heads.saturating_sub(named));
    who
}
/// The heroes of the next wave whom the level has named.
fn named(town: &Town) -> &[(KindId, u8)] {
    town.cast.get(usize::from(town.wave.max(1)) - 1).map_or(&[], Vec::as_slice)
}

/// The map pays: in the place of levymen come those who fit what is drawn on it. The party grows no larger by it, but better.
fn prepare(town: &Town, who: &mut [&'static str]) {
    let mut swaps = town.knowledge / FITS;
    let drawn = |what: Rumour| town.known.contains(&what);
    let room = |kind| drawn(Rumour::Room(kind));
    let wishes = [
        (drawn(Rumour::Door), "stormreaver"),
        (room(RoomKind::Study) || room(RoomKind::Shrine), "bellfist"),
        (room(RoomKind::DrillYard) || room(RoomKind::GuardPost), "oathguard"),
        (room(RoomKind::Crypt), "dawnpriest"),
        (room(RoomKind::Den), "starscribe"),
        (room(RoomKind::Core), "stormreaver"),
        (true, "oathguard"),
        (true, "greenwarden"),
    ];
    let mut fits = wishes.iter().filter(|(there, _)| *there).map(|(_, id)| *id);
    for plain in who.iter_mut().filter(|id| **id == "levyman") {
        let Some(better) = fits.next().filter(|_| swaps > 0) else { return };
        *plain = better;
        swaps -= 1;
    }
}

/// For the HUD: ticks until the next wave and how many it will be, as things are now. `None` when no more come.
pub fn next(w: &World) -> Option<(u32, u8)> {
    if w.town.entrance.is_none() || w.town.next_wave == u32::MAX {
        return None;
    }
    Some((w.town.next_wave.saturating_sub(w.tick), (named(&w.town).len() + compose(w.seed, &w.town).len()) as u8))
}

/// Sets out a wave when it is time, and lets its heroes in one by one.
pub fn come(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    w.town.wave = w.town.wave.max(1);
    let Some(entrance) = w.town.entrance else { return };
    if w.tick >= w.town.next_wave && w.town.next_wave != u32::MAX && w.town.waiting.is_empty() {
        if w.creatures.iter().filter(|(_, c)| c.keeper == HEROES && c.about()).count() > CROWDED {
            w.town.next_wave = w.tick + secs(10);
        } else {
            set_out(w, rules, entrance, out);
        }
    }
    if w.tick < w.town.next_in {
        return;
    }
    let Some((kind, level)) = w.town.waiting.pop() else { return };
    w.town.next_in = w.tick + APART;
    if !w.map[entrance].ground.open() {
        // Somebody let the entrance fall in: the town digs it free, and the hero comes a moment later.
        w.asks.land.push(LandAsk::Turn { at: entrance, ground: Ground::Path, owner: NOBODY });
        w.town.waiting.push((kind, level));
        return;
    }
    let free = |t: &Tile| w.map[*t].ground == Ground::Path && w.map[*t].latch == Latch::None;
    let places: Vec<Tile> = w.map.sides(entrance).filter(free).chain([entrance]).collect();
    let at = w.dice(Stream::Invade, w.town.next_in).pick(&places).copied().unwrap_or(entrance);
    w.asks.arrive.push(Arrive { kind, level, keeper: HEROES, at });
}

fn set_out(w: &mut World, rules: &Rules, entrance: Tile, out: &mut Vec<Event>) {
    crate::eyes::count(w);
    let wave = w.town.wave;
    let more = w.town.bounty / VETERANS + u16::from(w.town.force >= 130);
    let learned = LEVELS.get(usize::from(wave - 1)).copied().unwrap_or(LEVELS[7] + wave.saturating_sub(8) / 2);
    let level = (learned + more).min(10) as u8;
    let who = compose(w.seed, &w.town);
    let mut heroes: Vec<(KindId, u8)> = named(&w.town).iter().map(|(k, l)| (*k, l.saturating_add(more as u8).clamp(1, 10))).collect();
    heroes.extend(who.iter().filter_map(|id| rules.find(id)).map(|k| (k, level)));
    heroes.reverse();
    let targets: Vec<Keeper> = (0..4).map(Keeper).filter(|k| w.state(*k).plays && w.core(*k).is_some()).collect();
    let against = targets.get(usize::from(wave - 1) % targets.len().max(1)).copied().unwrap_or_default();
    out.push(Event::WaveComes { wave, at: entrance, size: heroes.len() as u8 });
    out.extend(targets.iter().map(|k| Event::Alarm(*k, entrance, News::HeroesCome)));
    w.town.waiting = heroes;
    w.town.next_in = w.tick;
    w.town.needs_digger = false;
    w.town.parties.push(Party { wave, against, since: w.tick, ..Party::default() });
    w.town.wave = wave.saturating_add(1);
    // Every dungeon that stands meets the waves as often as in the duel: with two standing the waits are as they are.
    let base = if w.town.between > 0 { w.town.between } else { rules.base.waves };
    let between = if w.company.alone() { base } else { base * 2 / targets.len().max(1) as u32 };
    w.town.next_wave = w.tick + between.max(secs(30));
}

/// What a hero has in his pocket; it falls out when he is beaten. So nobody who can still win a fight is ever without gold.
pub fn purse(rules: &Rules, c: &Creature) -> u16 {
    (rules.kind(c.kind).pay / 2 + 10 * u32::from(c.level)) as u16
}

/// New heroes join the wave that is gathering; those a level has put there make a party of their own.
pub fn adopt(w: &mut World, rules: &Rules) {
    let strays: Vec<CreatureId> = w
        .creatures
        .iter()
        .filter(|(_, c)| c.keeper == HEROES && !c.gone && c.captive.is_none() && !c.raid.going_home && c.driver == Driver::Raid)
        .map(|(id, _)| id)
        .filter(|id| !w.town.parties.iter().any(|p| p.members.contains(id)))
        .collect();
    for id in strays {
        let at_the_door = w.town.entrance.zip(w.creatures.get(id)).is_some_and(|(e, c)| crate::hero::near(e, c.tile(), 2));
        let (tick, alone, parties) = (w.tick, w.company.alone(), &mut w.town.parties);
        let mut open = parties.iter().rposition(|p| p.mood == PartyMood::Gather && (p.wave > 0) == at_the_door);
        if open.is_none() {
            open = parties.iter().rposition(|p| p.mood == PartyMood::Gather);
        }
        let nr = open.unwrap_or_else(|| {
            // Late ones go where a level has sent the first.
            let first = parties.iter().rfind(|p| p.wave == 0 && p.against == NOBODY);
            let aim = first.and_then(|p| p.aim);
            // Where several play no chair is the first: they look for the nearest themselves.
            let against = if alone { Keeper::default() } else { NOBODY };
            parties.push(Party { aim, against, ..Party::default() });
            parties.len() - 1
        });
        let p = &mut parties[nr];
        if p.wave > 0
            && let Some(c) = w.creatures.get_mut(id).filter(|c| c.raid.gold == 0)
        {
            c.raid.gold = purse(rules, c);
        }
        p.members.push(id);
        p.came += 1;
        p.since = tick;
    }
}
