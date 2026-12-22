//! Who comes, when, and into which party.

use ug_contract::*;

/// Ticks between two heroes at the entrance.
const APART: u32 = 14;
/// With more heroes than this about, the next wave waits.
const CROWDED: usize = 20;
/// No wave is larger.
const MOST: usize = 16;

/// The heart of each wave; from the ninth on the last four take turns, with higher levels.
const WAVES: [&[&str]; 8] = [
    &["levyman", "levyman", "lockfinger"],
    &["levyman", "levyman", "levyman", "greenwarden"],
    &["oathguard", "levyman", "levyman", "dawnpriest", "lockfinger"],
    &["stormreaver", "levyman", "levyman", "greenwarden", "powderbeard"],
    &["oathguard", "levyman", "levyman", "starscribe", "dawnpriest", "greenwarden"],
    &["oathguard", "horncaller", "levyman", "levyman", "levyman", "boltwright", "lockfinger"],
    &["oathguard", "stormreaver", "bellfist", "starscribe", "dawnpriest", "greenwarden", "powderbeard"],
    &["lionmarshal", "oathguard", "horncaller", "bellfist", "starscribe", "dawnpriest", "greenwarden", "powderbeard"],
];
/// Who else answers a high bounty.
const MORE: [&str; 6] = ["levyman", "greenwarden", "stormreaver", "bellfist", "oathguard", "starscribe"];

/// Not the dice of the tick: the HUD may ask before the wave is there and gets the same answer.
fn compose(seed: u64, town: &Town) -> Vec<&'static str> {
    let wave = usize::from(town.wave.max(1));
    let nr = if wave <= WAVES.len() { wave - 1 } else { 4 + (wave - 1) % 4 };
    let mut who = WAVES[nr].to_vec();
    let mut dice = Dice::new(seed ^ (wave as u64).wrapping_mul(0x9E37_79B9));
    if wave <= 2 && dice.chance(500) {
        who.push("levyman");
    }
    for _ in 0..town.bounty / 180 {
        who.push(dice.pick(&MORE).copied().unwrap_or("levyman"));
    }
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
    if town.knowledge > 600 {
        who.push("stormreaver");
    }
    who.truncate(MOST);
    who
}

/// For the HUD: ticks until the next wave and how many it will be, as things are now. `None` when no more come.
pub fn next(w: &World) -> Option<(u32, u8)> {
    if w.town.entrance.is_none() || w.town.next_wave == u32::MAX {
        return None;
    }
    Some((w.town.next_wave.saturating_sub(w.tick), compose(w.seed, &w.town).len() as u8))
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
    let level = (1 + (wave - 1) / 3 + w.town.bounty / 500).min(10) as u8;
    let who = compose(w.seed, &w.town);
    let mut heroes: Vec<(KindId, u8)> = who.iter().filter_map(|id| rules.find(id)).map(|k| (k, level)).collect();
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
    w.town.next_wave = w.tick + rules.base.waves.max(secs(30));
}

/// New heroes join the wave that is gathering; those a level has put there make a party of their own.
pub fn adopt(w: &mut World) {
    let strays: Vec<CreatureId> = w
        .creatures
        .iter()
        .filter(|(_, c)| c.keeper == HEROES && !c.gone && c.captive.is_none() && !c.raid.going_home && c.driver == Driver::Raid)
        .map(|(id, _)| id)
        .filter(|id| !w.town.parties.iter().any(|p| p.members.contains(id)))
        .collect();
    for id in strays {
        let at_the_door = w.town.entrance.zip(w.creatures.get(id)).is_some_and(|(e, c)| crate::hero::near(e, c.tile(), 2));
        let (tick, parties) = (w.tick, &mut w.town.parties);
        let mut open = parties.iter().rposition(|p| p.mood == PartyMood::Gather && (p.wave > 0) == at_the_door);
        if open.is_none() {
            open = parties.iter().rposition(|p| p.mood == PartyMood::Gather);
        }
        let nr = open.unwrap_or_else(|| {
            // Late ones go where a level has sent the first.
            let first = parties.iter().rfind(|p| p.wave == 0 && p.against == NOBODY);
            let aim = first.and_then(|p| p.aim);
            parties.push(Party { aim, ..Party::default() });
            parties.len() - 1
        });
        let p = &mut parties[nr];
        p.members.push(id);
        p.came += 1;
        p.since = tick;
    }
}
