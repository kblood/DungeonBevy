//! Ten chairs: the last keeper left a jail and a crypt behind, and somebody has ordered ten boneguards, all at once.

use crate::{paint::Brush, story::*};
use ug_contract::{RoomKind as R, *};

const ME: Keeper = Keeper(0);
const CORE: Tile = Tile::new(11, 13);
const ORDERED: i32 = 10;

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 48, 44, rules);
    // The town's road goes right through the old jail.
    b.way(&[(44, 38), (38, 38), (38, 30), (42, 25), (42, 18), (35, 18)], 2, Ground::Path);
    b.blob((39, 34), 3, 2, Ground::Path);
    b.blob((42, 21), 2, 3, Ground::Path);
    b.w.town.entrance = Some(Tile::new(44, 38));
    b.floor((19, 18), (34, 19), ME);
    b.room(R::Cells, (22, 13), (26, 16), ME);
    b.floor((24, 17), (24, 17), ME);
    b.room(R::GuardPost, (29, 14), (32, 16), ME);
    b.floor((30, 17), (30, 17), ME);
    b.room(R::Crypt, (22, 21), (26, 24), ME);
    b.floor((24, 20), (24, 20), ME);
    b.device(Device::Door(DoorKind::Iron), (24, 17), ME);
    b.device(Device::Trap(TrapKind::Gong), (34, 18), ME);
    b.device(Device::Trap(TrapKind::Snap), (32, 19), ME);
    b.device(Device::Trap(TrapKind::Dart), (28, 18), ME);
    // A river that nobody has named, and what it left in the bend.
    b.way(&[(1, 30), (12, 34), (24, 32), (31, 42)], 2, Ground::Water);
    b.blob((14, 35), 3, 2, Ground::Water);
    b.rect((5, 12), (6, 14), Ground::Gold);
    for (at, rx, ry) in [((17, 6), 3, 2), ((5, 24), 2, 3), ((31, 8), 3, 2), ((43, 10), 2, 3), ((22, 38), 3, 2), ((32, 27), 2, 2)] {
        b.blob(at, rx, ry, Ground::Gold);
    }
    for at in [(24, 5), (18, 27), (37, 11)] {
        b.blob(at, 2, 2, Ground::Rock);
    }
    for (at, find) in
        [((5, 5), FindKind::Gold(500)), ((38, 5), FindKind::LevelUp), ((8, 39), FindKind::Worker), ((29, 37), FindKind::Gold(700))]
    {
        b.cave(at, Some(find));
    }
    b.sleeper("graveknight", 2, (29, 23));
    b.sleeper("boneclerk", 2, (6, 19));
    b.gate(Tile::new(12, 25), ME);
    b.base(ME, CORE);
    b.shine(ME, CORE, 90);
    let mut w = b.w;
    w.keeper(ME).craft.knows.insert(Goods::Room(R::Cells));
    w.town.next_wave = rules.base.first_wave * 5 / 6;
    w.town.between = rules.base.waves * 3 / 4;
    let boys = |n: usize, level: u8| vec![("levyman", level); n];
    let with = |mut all: Vec<(&'static str, u8)>, more: &[(&'static str, u8)]| {
        all.extend(more);
        all
    };
    let waves = [
        boys(4, 1),
        with(boys(4, 2), &[("greenwarden", 2)]),
        with(boys(4, 3), &[("lockfinger", 3), ("bellfist", 3)]),
        with(boys(5, 4), &[("dawnpriest", 4)]),
        with(vec![("oathguard", 5)], &boys(5, 5)),
        with(vec![("horncaller", 5)], &boys(6, 5)),
        with(vec![("stormreaver", 5)], &boys(6, 5)),
        with(vec![("oathguard", 6)], &boys(6, 5)),
        with(vec![("oathguard", 6), ("starscribe", 5)], &boys(6, 6)),
        with(vec![("oathguard", 6), ("dawnpriest", 6)], &boys(7, 6)),
    ];
    // Whoever takes his time meets the last one again and again, not worse.
    let last = &waves[waves.len() - 1];
    let more = std::iter::repeat_n(last, 20);
    cast(&mut w, rules, &waves.iter().chain(more).map(Vec::as_slice).collect::<Vec<_>>());
    let first = w.town.next_wave;
    let s = &mut w.story;
    say(s, vec![When::After(secs(3))], "hint.bones.order");
    say(s, vec![When::After(secs(30))], "hint.bones.jail");
    say(s, vec![flag(FLAG_CAPTIVES, 1)], "hint.bones.wither");
    say(s, vec![flag(FLAG_BONES, 1)], "hint.bones.first");
    // Halfway the town hears of it.
    let priests = [
        ("dawnpriest", 7),
        ("oathguard", 7),
        ("oathguard", 6),
        ("dawnpriest", 6),
        ("stormreaver", 6),
        ("bellfist", 6),
        ("levyman", 6),
        ("levyman", 6),
        ("levyman", 6),
        ("powderbeard", 6),
    ];
    let who: Vec<(String, u8)> = priests.iter().map(|(id, level)| ((*id).into(), *level)).collect();
    let first_try = Then::Raid { who: who.clone(), after: secs(75) };
    rule(s, vec![flag(FLAG_BONES, ORDERED / 2)], vec![Then::Say("hint.bones.half".into()), first_try]);
    let back = vec![Then::Say("hint.raid.home".into()), Then::Raid { who, after: secs(120) }];
    s.rows.push(Trigger { when: vec![flag(FLAG_RAID_HOME, 1)], then: back, again: 1, done_at: None });
    say(s, vec![flag(FLAG_BONES, ORDERED - 1)], "hint.bones.last");
    say(s, vec![flag(FLAG_ESCAPED, 1)], "hint.escaped");
    few_hints(s, rules);
    for (key, when) in [
        ("task.gate", flag(FLAG_GATE, 1)),
        ("task.captive", flag(FLAG_CAPTIVES, 1)),
        ("task.bones.first", flag(FLAG_BONES, 1)),
        ("task.bones.half", flag(FLAG_BONES, ORDERED / 2)),
        ("task.bones.priest", flag(FLAG_RAID_BEATEN, 1)),
        ("task.bones.all", flag(FLAG_BONES, ORDERED)),
    ] {
        task(s, key, vec![when]);
    }
    let way = [(14, 15), (15, 15), (16, 15), (16, 16), (16, 17), (16, 18), (17, 18), (18, 18)];
    breach(s, first, &way.map(|(x, y)| Tile::new(x, y)));
    rule(s, vec![flag(FLAG_BONES, ORDERED), flag(FLAG_RAID_BEATEN, 1)], vec![Then::Win(ME)]);
    w
}
