//! Small worlds from a drawing, for the tests of all crates, and drawings of a world for people and agents.

use crate::*;

/// `R` rock, `#` earth, `$` gold, `*` gems, `H` wall of keeper 0, `.` path, `,` floor of keeper 0, `;` floor of keeper 1,
/// `~` water, `^` lava, `D` shut door of keeper 0, `L` locked one. All of it is seen by everybody.
pub fn draw(rows: &[&str]) -> World {
    let mut w = World::new(1, rows[0].len() as u8, rows.len() as u8);
    for (y, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), rows[0].len(), "row {y} has another length");
        for (x, sign) in row.bytes().enumerate() {
            let (ground, owner, latch) = match sign {
                b'R' => (Ground::Rock, NOBODY, Latch::None),
                b'#' => (Ground::Earth, NOBODY, Latch::None),
                b'$' => (Ground::Gold, NOBODY, Latch::None),
                b'*' => (Ground::Gems, NOBODY, Latch::None),
                b'H' => (Ground::Wall, Keeper(0), Latch::None),
                b'.' => (Ground::Path, NOBODY, Latch::None),
                b',' => (Ground::Land, Keeper(0), Latch::None),
                b';' => (Ground::Land, Keeper(1), Latch::None),
                b'~' => (Ground::Water, NOBODY, Latch::None),
                b'^' => (Ground::Lava, NOBODY, Latch::None),
                b'D' => (Ground::Land, Keeper(0), Latch::Shut),
                b'L' => (Ground::Land, Keeper(0), Latch::Locked),
                _ => panic!("unknown sign {:?}", char::from(sign)),
            };
            let cell = Cell { ground, owner, latch, left: 500, hard: 100, seen: Keepers(0b11_1111), ..Cell::default() };
            w.map[Tile::new(x as u8, y as u8)] = cell;
        }
    }
    w.keepers[0].plays = true;
    w.keepers[1].plays = true;
    w.links.refresh(&w.map);
    w
}

/// The world as text, one row for each row of tiles; creatures are the first letter of their kind.
pub fn show(w: &World, rules: &Rules) -> String {
    let mut out = String::new();
    for y in 0..w.map.h {
        for x in 0..w.map.w {
            let t = Tile::new(x, y);
            let cell = &w.map[t];
            let on = w.creatures.iter().find(|(_, c)| c.about() && c.walk.at.tile() == t);
            let sign = match (on, cell.room, cell.latch, cell.ground) {
                (Some((_, c)), ..) => rules.kind(c.kind).id.chars().next().unwrap_or('?'),
                (_, Some(room), ..) => char::from(b'0' + (room.0 % 10) as u8),
                (_, _, Latch::Shut, _) => 'D',
                (_, _, Latch::Locked, _) => 'L',
                (.., Ground::Rock) => 'R',
                (.., Ground::Earth) => '#',
                (.., Ground::Gold) => '$',
                (.., Ground::Gems) => '*',
                (.., Ground::Wall) => 'H',
                (.., Ground::Path) => '.',
                (.., Ground::Land | Ground::Bridge) => {
                    if cell.owner == Keeper(0) {
                        ','
                    } else {
                        ';'
                    }
                }
                (.., Ground::Water) => '~',
                (.., Ground::Lava) => '^',
            };
            out.push(sign);
        }
        out.push('\n');
    }
    out
}
