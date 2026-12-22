//! The last one: a marshal with a drum, a river with a ford, a fire with gems in it, two gates and two stairs.

use crate::{paint::Brush, story::*};
use ug_contract::{RoomKind as R, *};

const ME: Keeper = Keeper(0);
const CORE: Tile = Tile::new(28, 30);
/// The stairs the player learns of too late.
const BACK_STAIRS: Tile = Tile::new(54, 48);
/// The wave the marshal leads.
const MARSHAL: u16 = 6;

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 60, 56, rules);
    b.way(&[(1, 17), (14, 20), (26, 15), (41, 19), (58, 13)], 3, Ground::Water);
    b.blob((46, 17), 4, 3, Ground::Water);
    // The stairs, a hall of pillars, and the road through the ford.
    b.way(&[(30, 3), (30, 5)], 2, Ground::Path);
    b.hall((23, 5), (37, 11), true);
    b.way(&[(30, 11), (30, 21)], 2, Ground::Path);
    b.w.town.entrance = Some(Tile::new(30, 3));
    b.way(&[(54, 48), (47, 48), (47, 41), (41, 39)], 2, Ground::Path);
    b.blob((54, 48), 2, 2, Ground::Path);
    // Gems on an island in the fire; the way there is one tile wide.
    b.rect((9, 45), (11, 47), Ground::Gems);
    b.rect((10, 39), (10, 44), Ground::Path);
    b.blob((10, 46), 6, 5, Ground::Lava);
    b.blob((20, 50), 4, 2, Ground::Lava);
    // The toll house: its watch has gone, its traps have not.
    b.floor((7, 7), (14, 12), HEROES);
    b.floor((11, 13), (11, 15), HEROES);
    for at in [(9, 9), (12, 9), (9, 11), (12, 11)] {
        b.put(at.0, at.1, Ground::Rock);
    }
    b.device(Device::Trap(TrapKind::Dart), (11, 10), HEROES);
    b.device(Device::Trap(TrapKind::Snap), (11, 14), HEROES);
    b.device(Device::Trap(TrapKind::Gas), (8, 10), HEROES);
    b.w.add_thing(ThingKind::Find(FindKind::Gold(1500)), Tile::new(13, 8).middle(), NOBODY);
    b.w.add_thing(ThingKind::Find(FindKind::LevelUp), Tile::new(8, 12).middle(), NOBODY);
    b.sleeper("hollowregent", 1, (8, 8));
    b.rect((21, 31), (22, 33), Ground::Gold);
    for (at, rx, ry) in [
        ((35, 35), 2, 2),
        ((37, 24), 3, 2),
        ((51, 24), 3, 3),
        ((6, 27), 2, 3),
        ((29, 46), 4, 2),
        ((51, 7), 3, 2),
        ((18, 8), 2, 3),
        ((52, 36), 3, 2),
        ((15, 25), 2, 2),
    ] {
        b.blob(at, rx, ry, Ground::Gold);
    }
    for at in [(22, 40), (38, 46), (44, 8), (4, 34), (55, 30)] {
        b.blob(at, 2, 2, Ground::Rock);
    }
    for (at, find) in [
        ((35, 52), FindKind::LevelUp),
        ((56, 20), FindKind::ShowMap),
        ((23, 44), FindKind::Worker),
        ((44, 33), FindKind::Gold(600)),
        ((5, 52), FindKind::Gold(1200)),
    ] {
        b.cave(at, Some(find));
    }
    b.sleeper("lanternjaw", 3, (46, 17));
    b.sleeper("cinderhound", 3, (17, 45));
    b.gate(Tile::new(16, 33), ME);
    b.gate(Tile::new(43, 28), ME);
    b.base(ME, CORE);
    b.shine(ME, CORE, 100);
    let mut w = b.w;
    let state = w.keeper(ME);
    state.craft.knows.extend([Goods::Room(R::Cells), Goods::Room(R::Forge), Goods::Room(R::GuardPost)]);
    state.stock.gold = 3000;
    w.town.next_wave = rules.base.first_wave;
    w.town.between = rules.base.waves * 9 / 10;
    let marshal = [
        ("lionmarshal", 9),
        ("oathguard", 8),
        ("oathguard", 8),
        ("horncaller", 7),
        ("starscribe", 7),
        ("dawnpriest", 7),
        ("bellfist", 7),
        ("stormreaver", 7),
        ("levyman", 7),
        ("levyman", 7),
        ("greenwarden", 7),
        ("powderbeard", 7),
        ("bellfist", 7),
    ];
    raid(&mut w, rules, MARSHAL, &marshal);
    let first = w.town.next_wave;
    let s = &mut w.story;
    say(s, vec![When::After(secs(3))], "hint.siege.letter");
    say(s, vec![When::After(secs(30))], "hint.siege.gates");
    say(s, vec![When::After(secs(150))], "hint.siege.toll");
    // While everybody looks north, somebody comes up the back stairs.
    let sappers = [("powderbeard", 5), ("stormreaver", 5), ("bellfist", 4), ("lockfinger", 4), ("levyman", 5)];
    let who = sappers.iter().map(|(id, level)| ((*id).into(), *level)).collect();
    let back = vec![
        Then::Say("hint.siege.stairs".into()),
        Then::Show { at: BACK_STAIRS, radius: 6 },
        Then::Bring { keeper: HEROES, at: BACK_STAIRS, who },
    ];
    rule(s, vec![When::Waves(3)], back);
    say(s, vec![When::Waves(MARSHAL - 1)], "hint.siege.marshal");
    let again = marshal.iter().map(|(id, level)| ((*id).into(), *level)).collect();
    let back = vec![Then::Say("hint.raid.home".into()), Then::Raid { who: again, after: secs(150) }];
    s.rows.push(Trigger { when: vec![flag(FLAG_RAID_HOME, 1)], then: back, again: 1, done_at: None });
    say(s, vec![flag(FLAG_ESCAPED, 1)], "hint.escaped");
    few_hints(s, rules);
    for (key, when) in [
        ("task.gate", flag(FLAG_GATE, 1)),
        ("task.siege.gates", has(R::Gate, 18)),
        ("task.wave1", When::Waves(1)),
        ("task.wave5", When::Waves(MARSHAL - 1)),
        ("task.siege.marshal", flag(FLAG_RAID_BEATEN, 1)),
    ] {
        task(s, key, vec![when]);
    }
    breach(s, first, &(22..=27).map(|y| Tile::new(30, y)).collect::<Vec<_>>());
    rule(s, vec![flag(FLAG_RAID_BEATEN, 1)], vec![Then::Win(ME)]);
    w
}
