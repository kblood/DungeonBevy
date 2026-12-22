//! The first cellar: one thing at a time, and one new room for each thing done.

use crate::{paint::Brush, story, story::*};
use ug_contract::{RoomKind as R, *};

const ME: Keeper = Keeper(0);
const CORE: Tile = Tile::new(10, 22);
const GATE: Tile = Tile::new(10, 12);

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 36, 34, rules);
    // An old brewery: three round vaults on a string, from the stairs down to the last one beside the player's floor.
    b.way(&[(32, 4), (27, 4), (24, 9), (25, 17), (21, 23)], 2, Ground::Path);
    for (at, rx, ry) in [((24, 9), 4, 3), ((25, 16), 3, 3), ((21, 24), 2, 2)] {
        b.blob(at, rx, ry, Ground::Path);
    }
    for at in [(23, 8), (26, 10), (26, 15)] {
        b.put(at.0, at.1, Ground::Rock);
    }
    b.w.town.entrance = Some(Tile::new(32, 4));
    // The spring they brewed with.
    b.blob((31, 23), 3, 3, Ground::Water);
    b.rect((4, 21), (5, 23), Ground::Gold);
    b.blob((14, 29), 3, 2, Ground::Gold);
    b.blob((4, 8), 2, 2, Ground::Gold);
    b.blob((17, 5), 2, 2, Ground::Rock);
    b.cave((22, 30), Some(FindKind::Gold(300)));
    b.cave((5, 29), Some(FindKind::LevelUp));
    b.cave((31, 30), Some(FindKind::Worker));
    b.sleeper("rotcap", 2, (16, 11));
    b.gate(GATE, ME);
    b.base(ME, CORE);
    b.shine(ME, CORE, 90);
    let mut w = b.w;
    let knows = &mut w.keeper(ME).craft.knows;
    knows.retain(|g| !matches!(g, Goods::Room(_)));
    knows.insert(Goods::Room(R::Vault));
    w.town.next_wave = rules.base.first_wave * 5 / 6;
    w.town.between = rules.base.waves * 3 / 4;
    story::cast(
        &mut w,
        rules,
        &[
            &[("levyman", 1), ("lockfinger", 1)],
            &[("levyman", 1), ("levyman", 1), ("greenwarden", 1)],
            &[("oathguard", 1), ("levyman", 1), ("levyman", 1), ("dawnpriest", 1)],
        ],
    );
    let first = w.town.next_wave;
    let s = &mut w.story;
    let creature = || When::Creatures { keeper: ME, at_least: 1 };
    let teach = |what| Then::Teach { keeper: ME, what: Goods::Room(what) };
    let tell = |key: &str| Then::Say(key.into());
    say(s, vec![When::After(secs(2))], "hint.cellar.welcome");
    say(s, vec![When::After(secs(20)), not_yet(FLAG_DUG)], "hint.dig");
    rule(s, vec![flag(FLAG_DUG, 4)], vec![tell("hint.vault")]);
    rule(s, vec![has(R::Vault, 4)], vec![teach(R::Den), tell("hint.den")]);
    rule(s, vec![has(R::Den, 4)], vec![teach(R::Larder), tell("hint.larder")]);
    rule(s, vec![has(R::Larder, 4)], vec![Then::Show { at: GATE, radius: 3 }, tell("hint.gate")]);
    rule(s, vec![creature()], vec![teach(R::DrillYard), tell("hint.creature")]);
    rule(s, vec![has(R::DrillYard, 4)], vec![teach(R::Study), tell("hint.cellar.hand")]);
    // Whoever does it his own way shall not stand there without rooms when they come.
    let all = [R::Den, R::Larder, R::DrillYard, R::Study].map(teach);
    rule(s, vec![When::After(first * 2 / 3)], all.into());
    say(s, vec![When::After(first.saturating_sub(secs(50)))], "hint.wave_soon");
    say(s, vec![flag(FLAG_WAVES_COME, 1)], "hint.wave");
    rule(s, vec![When::Waves(1)], vec![teach(R::Cells), teach(R::Study), tell("hint.cells")]);
    say(s, vec![flag(FLAG_CAPTIVES, 1)], "hint.captive");
    say(s, vec![flag(FLAG_ESCAPED, 1)], "hint.escaped");
    say(s, vec![When::Waves(2)], "hint.cellar.last");
    say(s, vec![flag(FLAG_CORE_HURT, 50)], "hint.core");
    finds(s);
    for (key, when) in [
        ("task.dig", flag(FLAG_DUG, 1)),
        ("task.vault", has(R::Vault, 4)),
        ("task.den", has(R::Den, 4)),
        ("task.larder", has(R::Larder, 4)),
        ("task.gate", flag(FLAG_GATE, 1)),
        ("task.creature", creature()),
        ("task.yard", has(R::DrillYard, 4)),
        ("task.wave1", When::Waves(1)),
        ("task.wave3", When::Waves(3)),
    ] {
        task(s, key, vec![when]);
    }
    breach(s, first, &(13..=20).map(|x| Tile::new(x, 23)).collect::<Vec<_>>());
    rule(s, vec![When::Waves(3)], vec![Then::Win(ME)]);
    w
}
