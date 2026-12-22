//! Two keepers in opposite corners of a fair map, and the stairs of the heroes between them.

use crate::{paint::Brush, story};
use ug_contract::*;

const ME: Keeper = Keeper(0);
const OTHER: Keeper = Keeper(1);
const HOLLOW_WAY: Tile = Tile::new(20, 38);

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 48, 48, rules);
    b.mirror = true;
    // The hall in the middle and a crooked way towards each keeper, which ends six tiles before his floor.
    b.rect((21, 21), (26, 26), Ground::Path);
    b.rect((14, 25), (21, 26), Ground::Path);
    b.rect((14, 25), (15, 31), Ground::Path);
    b.rect((11, 31), (15, 31), Ground::Path);
    for at in [(22, 22), (25, 22)] {
        b.put(at.0, at.1, Ground::Rock);
    }
    b.w.town.entrance = Some(Tile::new(23, 23));
    // Between the two: a lake on either side, fire where it is shortest.
    b.blob((9, 11), 5, 4, Ground::Water);
    b.blob((18, 17), 2, 2, Ground::Lava);
    b.rect((3, 3), (4, 4), Ground::Gems);
    for (at, rx, ry) in [((4, 39), 1, 3), ((17, 43), 3, 1), ((22, 34), 3, 2), ((5, 27), 2, 2), ((30, 43), 3, 2), ((17, 5), 3, 2)] {
        b.blob(at, rx, ry, Ground::Gold);
    }
    b.rect((4, 38), (4, 40), Ground::Gold);
    b.rect((16, 43), (18, 43), Ground::Gold);
    for at in [(28, 34), (3, 19), (38, 44)] {
        b.blob(at, 2, 2, Ground::Rock);
    }
    for (at, find) in [((24, 43), FindKind::Gold(400)), ((5, 21), FindKind::LevelUp), ((26, 5), FindKind::Worker)] {
        b.cave(at, Some(find));
    }
    b.sleeper("gloop", 2, (9, 11));
    b.mirror = false;
    b.gate(HOLLOW_WAY, ME);
    b.gate(Tile::new(27, 9), OTHER);
    let cores = [(ME, Tile::new(10, 39)), (OTHER, Tile::new(37, 8))];
    for (k, at) in cores {
        b.base(k, at);
        for t in b.w.map.tiles() {
            if b.w.map[t].ground == Ground::Gold && t.far(at) <= 90 {
                b.w.map[t].seen.set(k, true);
            }
        }
    }
    b.w.town.next_wave = rules.base.first_wave;
    let mut w = b.w;
    w.keeper(OTHER).computer = Some(Rival { skill: 120, ..Rival::default() });
    story::tasks(&mut w.story, 3);
    story::few_hints(&mut w.story, rules);
    story::say(&mut w.story, vec![When::After(secs(120)), story::not_yet(FLAG_GATE)], "hint.gate");
    story::say(&mut w.story, vec![story::flag(FLAG_ESCAPED, 1)], "hint.escaped");
    let mut ways: Vec<Tile> = (32..=36).map(|y| Tile::new(11, y)).collect();
    ways.extend((11..=15).map(|y| Tile::new(36, y)));
    story::breach(&mut w.story, rules.base.first_wave, &ways);
    let s = &mut w.story;
    story::say(s, vec![When::After(secs(75))], "hint.rival");
    // He writes.
    story::say(s, vec![When::After(secs(230))], "hint.rival.noise");
    story::say(s, vec![When::After(secs(520))], "hint.rival.cake");
    let who = vec![("coilmaw".into(), 3)];
    let quits = vec![Then::Bring { keeper: ME, at: HOLLOW_WAY, who }, Then::Say("hint.rival.quits".into())];
    story::rule(s, vec![When::After(secs(660)), story::flag(FLAG_GATE, 1)], quits);
    story::say(s, vec![story::flag(FLAG_CORE_HURT, 20)], "hint.rival.sorry");
    w
}
