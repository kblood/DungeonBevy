//! Where the furniture of a room stands, and where one can sleep, eat and work in it.

use ug_contract::*;

/// Spots and fittings, both sorted. A creature that works stands on a spot beside a fitting.
pub fn furnish(kind: RoomKind, tiles: &[Tile]) -> (Vec<Tile>, Vec<Tile>) {
    use RoomKind::*;
    match kind {
        Core | Gate => (vec![], vec![]),
        Vault | Pool => (tiles.to_vec(), vec![]),
        Den => (tiles.to_vec(), tiles.to_vec()),
        Larder | GuardPost => (tiles.to_vec(), islands(tiles, 0).1),
        Cells | Crypt => (every_second(tiles), every_second(tiles)),
        WebNest => (every_second(tiles), islands(tiles, 0).1),
        DrillYard | Study | Forge | Parlour => islands(tiles, 2),
        Shrine => islands(tiles, 4),
    }
}

/// Like the black squares of a chess board; a room of one or two tiles still has one.
fn every_second(tiles: &[Tile]) -> Vec<Tile> {
    let black: Vec<Tile> = tiles.iter().copied().filter(|t| (t.x ^ t.y) & 1 == 0).collect();
    if black.is_empty() { tiles.iter().copied().take(1).collect() } else { black }
}

/// Furniture on inner tiles with a way round each, and up to `seats` places beside each. A room without inner tiles has it at the
/// edge, so that a narrow one is poor but not useless.
fn islands(tiles: &[Tile], seats: usize) -> (Vec<Tile>, Vec<Tile>) {
    let sides = |t: Tile| {
        [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(move |(dx, dy)| {
            let side = Tile::new(t.x.checked_add_signed(dx)?, t.y.checked_add_signed(dy)?);
            tiles.binary_search(&side).is_ok().then_some(side)
        })
    };
    let mut fittings: Vec<Tile> = Vec::new();
    for least in [4, 1] {
        for t in tiles {
            let apart = fittings.iter().all(|f| f.x.abs_diff(t.x).max(f.y.abs_diff(t.y)) >= 2);
            if apart && sides(*t).count() >= least {
                fittings.push(*t);
            }
        }
        if !fittings.is_empty() {
            break;
        }
    }
    let mut spots: Vec<Tile> = Vec::new();
    for f in &fittings {
        let free: Vec<Tile> = sides(*f).filter(|s| !spots.contains(s) && !fittings.contains(s)).take(seats).collect();
        spots.extend(free);
    }
    if spots.is_empty() && seats > 0 {
        spots.extend(tiles.first());
    }
    spots.sort();
    (spots, fittings)
}
