//! Four dungeons, one in each corner of a square land, and the hall of the heroes in the middle. Every quarter is the same quarter
//! turned a quarter round, so the four are alike in ground, gold, finds and the ways between them.

use crate::paint::Brush;
use ug_contract::*;

/// The key of this land in [`crate::company::lands`].
pub const KEY: &str = "corners";
/// Side of the land: even, so that the middle lies between tiles and a quarter turn maps the land onto itself.
pub const SIDE: u8 = 64;
/// The Ember of keeper 0; the others stand where this one is turned. The map is drawn for the north-west quarter.
const EMBER: Tile = Tile::new(10, 10);
/// The gate of keeper 0, six tiles short of his floor.
const GATE: Tile = Tile::new(18, 12);
/// The stairs of the heroes, in the hall; keeper 0's copy is in his quarter, the others are turned from it.
const STAIRS: Tile = Tile::new(30, 30);

/// The same tile in the quarter of keeper `k`: turned `k` quarter rounds, as [`Brush::turn`] turns it.
pub fn turned(t: Tile, k: usize) -> Tile {
    (0..k % 4).fold(t, |t, _| Tile::new(SIDE - 1 - t.y, t.x))
}
/// The quarter of keeper `k` in this land. The number of the land says who sits where: what little a corner is worth more than
/// another goes round among the chairs. Another part of the number says whom the first wave is for (see `fall::whom`).
pub fn quarter(seed: u64, k: Keeper) -> usize {
    usize::from(k.0) + (seed / 4 % 4) as usize
}
pub fn ember(k: usize) -> Tile {
    turned(EMBER, k)
}
pub fn gate(k: usize) -> Tile {
    turned(GATE, k)
}
pub fn stairs(k: usize) -> Tile {
    turned(STAIRS, k)
}

/// The way from the hall to the gate of keeper 0, which is dug before the first wave comes, not before.
pub fn breach_ways() -> Vec<Tile> {
    let near: Vec<Tile> = (18..=20).map(|x| Tile::new(x, 26)).chain((14..=25).map(|y| Tile::new(18, y))).collect();
    (0..4usize).flat_map(|k| near.iter().map(move |t| turned(*t, k))).collect()
}

/// Seed and everything between the four dungeons. The dungeons themselves come with [`dungeon`].
pub fn land(seed: u64, rules: &Rules) -> Brush<'_> {
    let mut b = Brush::new(seed, SIDE, SIDE, rules);
    b.turn = true;
    // The hall in the middle, and a way out of it towards each corner that is dug by the heroes at their first wave.
    b.rect((27, 27), (36, 36), Ground::Path);
    b.rect((21, 26), (27, 26), Ground::Path);
    b.w.town.entrance = Some(stairs(0));
    // Between two neighbours: a lake on the north side of the middle, a little lava beside the way, gold and gems in the corners.
    b.blob((31, 12), 3, 3, Ground::Water);
    b.blob((23, 19), 1, 1, Ground::Lava);
    b.rect((2, 2), (3, 3), Ground::Gems);
    for (at, rx, ry) in [((5, 28), 2, 2), ((16, 4), 3, 2), ((25, 16), 1, 2)] {
        b.blob(at, rx, ry, Ground::Gold);
    }
    b.blob((7, 17), 1, 2, Ground::Rock);
    for (at, find) in [((31, 4), FindKind::Gold(400)), ((6, 22), FindKind::LevelUp), ((20, 31), FindKind::Worker)] {
        b.cave(at, Some(find));
    }
    b.sleeper("gloop", 2, (22, 8));
    b.turn = false;
    b
}

/// The Ember of one corner and the seams that shine through to it.
pub fn dungeon(b: &mut Brush, k: Keeper) {
    let core = ember(quarter(b.w.seed, k));
    b.base(k, core);
    b.shine(k, core, 90);
}

/// The gate of one corner, which the keeper knows of from the start: it is what he digs for first.
pub fn gates(b: &mut Brush, k: Keeper, known_to: Keeper) {
    b.gate(gate(quarter(b.w.seed, k)), known_to);
}

