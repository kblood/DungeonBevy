//! One keeper under a quiet meadow, and heroes who come every few minutes.

use crate::{paint::Brush, story, story::*};
use ug_contract::*;

const ME: Keeper = Keeper(0);
const GATE: Tile = Tile::new(15, 20);

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 48, 48, rules);
    let gold = Ground::Gold;
    // The way in for heroes: long, with two halls on it, and it ends six tiles before the player's floor.
    b.rect((33, 43), (44, 44), Ground::Path);
    b.rect((33, 37), (34, 44), Ground::Path);
    b.rect((27, 37), (34, 38), Ground::Path);
    b.rect((26, 31), (27, 38), Ground::Path);
    b.rect((23, 31), (27, 31), Ground::Path);
    b.blob((39, 43), 3, 3, Ground::Path);
    b.blob((30, 37), 3, 2, Ground::Path);
    b.w.town.entrance = Some(Tile::new(44, 44));
    // Water in the east, and the fire in the far corner that keeps the gems.
    b.blob((36, 26), 5, 4, Ground::Water);
    b.blob((21, 41), 2, 2, Ground::Water);
    b.rect((40, 6), (41, 7), Ground::Gems);
    b.blob((36, 9), 2, 3, Ground::Lava);
    b.blob((42, 12), 3, 1, Ground::Lava);
    // Gold: two seams beside the Ember, more farther out.
    b.rect((7, 28), (8, 30), gold);
    b.rect((15, 35), (17, 36), gold);
    for (at, rx, ry) in
        [((8, 29), 2, 3), ((16, 36), 3, 2), ((24, 24), 3, 2), ((7, 14), 2, 3), ((31, 15), 3, 3), ((42, 34), 2, 3), ((20, 7), 3, 2)]
    {
        b.blob(at, rx, ry, gold);
    }
    for at in [(5, 21), (27, 19), (13, 43), (38, 19), (28, 4)] {
        b.blob(at, 2, 2, Ground::Rock);
    }
    for (at, find) in [
        ((6, 38), Some(FindKind::Gold(500))),
        ((25, 13), Some(FindKind::LevelUp)),
        ((42, 29), Some(FindKind::Worker)),
        ((8, 6), Some(FindKind::ShowMap)),
        ((32, 6), Some(FindKind::Gold(900))),
        ((21, 17), None),
        ((14, 9), None),
    ] {
        b.cave(at, find);
    }
    b.sleeper("lanternjaw", 2, (36, 26));
    b.gate(GATE, ME);
    b.base(ME, Tile::new(14, 30));
    // The nearest seams shine through the earth.
    for t in b.w.map.tiles() {
        if b.w.map[t].ground == gold && t.far(Tile::new(14, 30)) <= 90 {
            b.w.map[t].seen.set(ME, true);
        }
    }
    b.w.town.next_wave = rules.base.first_wave;
    let mut w = b.w;
    story::tasks(&mut w.story, 8);
    let s = &mut w.story;
    say(s, vec![When::After(secs(2))], "hint.meadow.hello");
    say(s, vec![When::After(secs(25)), not_yet(FLAG_DUG)], "hint.dig");
    say(s, vec![When::After(secs(80)), not_yet(FLAG_GATE)], "hint.gate");
    say(s, vec![When::After(secs(210))], "hint.train");
    say(s, vec![has(RoomKind::Larder, 4), When::Creatures { keeper: ME, at_least: 1 }], "hint.study");
    say(s, vec![has(RoomKind::Forge, 4)], "hint.forge");
    few_hints(s, rules);
    say(s, vec![flag(FLAG_WAVES_COME, 1)], "hint.wave");
    say(s, vec![When::Waves(1)], "hint.cells");
    say(s, vec![flag(FLAG_CAPTIVES, 1)], "hint.captive");
    say(s, vec![flag(FLAG_ESCAPED, 1)], "hint.escaped");
    // Somebody up there has had enough of porridge.
    let who = vec![("oathguard".into(), 3)];
    let deserter = vec![Then::Bring { keeper: ME, at: GATE, who }, Then::Say("hint.meadow.deserter".into())];
    rule(s, vec![When::Waves(3), flag(FLAG_GATE, 1)], deserter);
    say(s, vec![When::Waves(5)], "hint.meadow.five");
    say(s, vec![When::Waves(7)], "hint.meadow.last");
    story::breach(&mut w.story, rules.base.first_wave, &(17..=22).map(|x| Tile::new(x, 31)).collect::<Vec<_>>());
    story::rule(&mut w.story, vec![When::Waves(8)], vec![Then::Win(ME)]);
    w
}
