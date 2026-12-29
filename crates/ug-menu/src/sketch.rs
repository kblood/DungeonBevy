//! The land of a level as a surveyor would draw it: no gold on it, that is for the player to find.

use ug_canvas::{Area, Canvas, Ink, skin};
use ug_contract::{COLOURS, Ground, HEROES, Keeper, OWNERS, RoomKind, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Earth,
    Rock,
    Way,
    Water,
    Lava,
}
#[derive(Clone, Debug, Default)]
pub struct Sketch {
    wide: i32,
    spots: Vec<Spot>,
    mine: Vec<(i32, i32)>,
    rivals: Vec<(i32, i32)>,
    gates: Vec<(i32, i32)>,
    entrance: Option<(i32, i32)>,
    /// The Ember of every dungeon that has one, by keeper.
    cores: Vec<(usize, (i32, i32))>,
}

const RIVER: Ink = [70, 104, 122, 255];

impl Sketch {
    pub fn of(w: &World) -> Sketch {
        let spots = w.map.cells.iter().map(|c| match c.ground {
            Ground::Rock => Spot::Rock,
            Ground::Water | Ground::Bridge => Spot::Water,
            Ground::Lava => Spot::Lava,
            Ground::Path | Ground::Land => Spot::Way,
            Ground::Earth | Ground::Gold | Ground::Gems | Ground::Wall => Spot::Earth,
        });
        let at = |t: ug_contract::Tile| (i32::from(t.x), i32::from(t.y));
        let gates = w.rooms.iter().filter(|(_, r)| r.kind == RoomKind::Gate).filter_map(|(_, r)| r.tiles.get(r.tiles.len() / 2));
        Sketch {
            wide: i32::from(w.map.w),
            spots: spots.collect(),
            mine: w.core(Keeper(0)).map(at).into_iter().collect(),
            rivals: (1..HEROES.0).filter_map(|k| w.core(Keeper(k))).map(at).collect(),
            gates: gates.map(|t| at(*t)).collect(),
            entrance: w.town.entrance.map(at),
            cores: (0..OWNERS).filter_map(|k| w.core(Keeper(k as u8)).map(|t| (k, at(t)))).collect(),
        }
    }
    fn spot(&self, x: i32, y: i32) -> Option<Spot> {
        if x < 0 || y < 0 || x >= self.wide { None } else { self.spots.get((y * self.wide + x) as usize).copied() }
    }

    pub fn has_rival(&self) -> bool {
        !self.rivals.is_empty()
    }
    pub fn has_entrance(&self) -> bool {
        self.entrance.is_some()
    }

    /// As large as fits into the area, in whole dots for a tile.
    pub fn draw(&self, c: &mut Canvas, a: Area) {
        if self.wide == 0 {
            return;
        }
        let high = self.spots.len() as i32 / self.wide;
        let k = (a.w / self.wide).min(a.h / high.max(1)).max(1);
        let (left, top) = (a.x + (a.w - k * self.wide) / 2, a.y + (a.h - k * high) / 2);
        let ink = |c: Ink, cover: u8| [c[0], c[1], c[2], cover];
        for y in 0..high {
            for x in 0..self.wide {
                let (px, py) = (left + x * k, top + y * k);
                let whole = Area::new(px, py, k, k);
                match self.spot(x, y).unwrap_or(Spot::Earth) {
                    Spot::Rock => {
                        c.rect(whole, ink(skin::SEPIA, 96));
                        if (x + y) % 2 == 0 {
                            c.dot(px + k / 2, py + k / 2, ink(skin::SEPIA, 200));
                        }
                    }
                    Spot::Water => {
                        c.rect(whole, ink(RIVER, 110));
                        if (x + 2 * y) % 3 == 0 {
                            c.rect(Area::new(px, py + k / 2, k, 1), ink(RIVER, 235));
                        }
                    }
                    Spot::Lava => {
                        c.rect(whole, ink(skin::RUST, 120));
                        if (x * 2 + y) % 3 == 0 {
                            c.dot(px + k / 2, py + k / 2, skin::RUST);
                        }
                    }
                    Spot::Way => c.rect(whole, [250, 236, 200, 220]),
                    // Hatching, sparse.
                    Spot::Earth if (x * 7 + y * 13) % 11 == 0 => c.rect(Area::new(px, py, k, 1), ink(skin::SEPIA, 70)),
                    Spot::Earth => {}
                }
                // A line wherever dug and solid meet.
                let way = |s: Option<Spot>| s == Some(Spot::Way);
                if way(self.spot(x, y)) != way(self.spot(x - 1, y)) {
                    c.rect(Area::new(px, py, 1, k), ink(skin::SEPIA, 190));
                }
                if way(self.spot(x, y)) != way(self.spot(x, y - 1)) {
                    c.rect(Area::new(px, py, k, 1), ink(skin::SEPIA, 190));
                }
            }
        }
        // Each Ember in the colour of its chair.
        for (keeper, at) in &self.cores {
            let rgb = COLOURS[*keeper];
            let ink = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
            let (x, y) = (left + at.0 * k + k / 2, top + at.1 * k + k / 2);
            c.rect(Area::new(x - 3, y - 3, 7, 7), ink);
        }
        let mut mark = |at: &(i32, i32), icon: &str| {
            let (x, y) = (left + at.0 * k + k / 2, top + at.1 * k + k / 2);
            let x = (x - 10).clamp(a.x, a.x + a.w - 20);
            skin::put(c, x, (y - 10).clamp(a.y, a.y + a.h - 20), icon);
        };
        self.gates.iter().for_each(|g| mark(g, "room.Gate"));
        self.entrance.iter().for_each(|e| mark(e, "news.HeroesCome"));
        self.rivals.iter().for_each(|r| mark(r, "ui.crown"));
        self.mine.iter().for_each(|m| mark(m, "room.Core"));
    }
}
