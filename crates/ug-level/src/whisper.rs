//! The painted vault: the town shall hear of a hall that is worth nothing, and of nothing else. Somebody has to get home for that.

use crate::{paint::Brush, story::*};
use ug_contract::{RoomKind as R, *};

const ME: Keeper = Keeper(0);
const CORE: Tile = Tile::new(11, 32);
/// In the middle of the bait.
pub const BAIT: Tile = Tile::new(32, 19);
/// The town has swallowed it.
const FOOLED: u8 = FLAG_FREE;
/// It has found out that the gold is paint, or never believed it: now they want the Ember.
const ANGRY: u8 = FLAG_FREE + 1;

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 48, 46, rules);
    // The underground river parts the player's land from the hall.
    b.way(&[(22, 1), (18, 12), (22, 22), (18, 34), (22, 44)], 2, Ground::Water);
    b.blob((22, 40), 3, 2, Ground::Water);
    // Down the stairs, round two corners, into the hall with the painted vault.
    b.way(&[(44, 4), (40, 4), (40, 9), (32, 9), (32, 14)], 2, Ground::Path);
    b.blob((44, 4), 2, 2, Ground::Path);
    b.hall((27, 14), (38, 25), true);
    b.floor((30, 17), (35, 22), ME);
    b.room(R::Vault, (31, 18), (34, 21), ME);
    b.w.town.entrance = Some(Tile::new(44, 4));
    b.rect((43, 41), (44, 42), Ground::Gems);
    b.blob((39, 40), 2, 3, Ground::Lava);
    b.blob((43, 37), 3, 1, Ground::Lava);
    b.rect((5, 31), (6, 33), Ground::Gold);
    for (at, rx, ry) in [((13, 40), 3, 2), ((5, 12), 2, 3), ((31, 36), 3, 2), ((42, 29), 2, 3), ((29, 5), 3, 2)] {
        b.blob(at, rx, ry, Ground::Gold);
    }
    for at in [(4, 24), (12, 6), (25, 31)] {
        b.blob(at, 2, 2, Ground::Rock);
    }
    for (at, find) in [
        ((8, 6), FindKind::LevelUp),
        ((27, 41), FindKind::Worker),
        ((42, 17), FindKind::Gold(800)),
        ((6, 41), FindKind::Gold(300)),
        ((15, 13), FindKind::ShowMap),
    ] {
        b.cave(at, Some(find));
    }
    b.sleeper("skitterloom", 2, (36, 32));
    b.sleeper("gloomwing", 3, (5, 18));
    b.gate(Tile::new(11, 21), ME);
    b.base(ME, CORE);
    b.shine(ME, CORE, 90);
    crate::paint::see(&mut b.w, ME, BAIT, 7);
    let mut w = b.w;
    w.town.next_wave = rules.base.first_wave;
    cast(
        &mut w,
        rules,
        &[
            &[("levyman", 1), ("levyman", 1), ("lockfinger", 1)],
            &[("levyman", 2), ("levyman", 2), ("greenwarden", 2), ("lockfinger", 2)],
        ],
    );
    let s = &mut w.story;
    let raid = |who: &[(&str, u8)], after| Then::Raid { who: who.iter().map(|(id, l)| ((*id).into(), *l)).collect(), after };
    let greedy =
        [("stormreaver", 6), ("levyman", 5), ("levyman", 5), ("lockfinger", 5), ("greenwarden", 5), ("levyman", 5), ("oathguard", 5)];
    let angry = [
        ("oathguard", 7),
        ("stormreaver", 6),
        ("bellfist", 6),
        ("dawnpriest", 6),
        ("starscribe", 6),
        ("levyman", 6),
        ("levyman", 6),
        ("levyman", 6),
        ("greenwarden", 6),
        ("powderbeard", 6),
    ];
    say(s, vec![When::After(secs(3))], "hint.whisper.hall");
    say(s, vec![When::After(secs(25))], "hint.whisper.plan");
    say(s, vec![When::After(secs(100))], "hint.whisper.walls");
    say(s, vec![flag(FLAG_WAVES_COME, 1)], "hint.whisper.come");
    let ember = || flag(FLAG_EMBER_KNOWN, 1);
    let secret = || not_yet(FLAG_EMBER_KNOWN);
    let swallowed = vec![Then::SetFlag { nr: FOOLED, to: 1 }, Then::Say("hint.whisper.fooled".into()), raid(&greedy, secs(150))];
    rule(s, vec![When::Known(BAIT), secret(), not_yet(FOOLED)], swallowed);
    // The other way to the end: they know where the Ember is, and send the best they have at once.
    let both = || [Then::SetFlag { nr: FOOLED, to: 1 }, Then::SetFlag { nr: ANGRY, to: 1 }];
    let known = both().into_iter().chain([Then::Say("hint.whisper.known".into()), raid(&angry, secs(150))]).collect();
    rule(s, vec![ember(), not_yet(FOOLED)], known);
    for (who, when) in [(&greedy[..], not_yet(ANGRY)), (&angry[..], flag(ANGRY, 1))] {
        let back = vec![Then::Say("hint.raid.home".into()), raid(who, secs(120))];
        s.rows.push(Trigger { when: vec![flag(FLAG_RAID_HOME, 1), when], then: back, again: 1, done_at: None });
    }
    few_hints(s, rules);
    task(s, "task.gate", vec![flag(FLAG_GATE, 1)]);
    task(s, "task.whisper.told", vec![flag(FOOLED, 1)]);
    task(s, "task.whisper.captain", vec![flag(FLAG_RAID_BEATEN, 1)]);
    task(s, "task.whisper.angry", vec![flag(ANGRY, 1), flag(FLAG_RAID_BEATEN, 1)]);
    rule(s, vec![flag(ANGRY, 1), flag(FLAG_RAID_BEATEN, 1)], vec![Then::Win(ME)]);
    // After the end above, or beating the first captain would count for both.
    let rubbed = vec![Then::SetFlag { nr: ANGRY, to: 1 }, Then::Say("hint.whisper.angry".into()), raid(&angry, secs(180))];
    rule(s, vec![flag(FLAG_RAID_BEATEN, 1), not_yet(ANGRY)], rubbed);
    w
}
