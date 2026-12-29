//! The contract: everything the crates of the simulation, the picture and the sound know of each other.
//! No engine, no floats, no clock, no files. Every system is a function called once a tick by `ug-sim` in a fixed order.
//! A system writes only its own parts (table in docs/PLAN.md) and asks for the rest through [`Asks`].
//!
//! `part/<lane>.rs` belongs to that lane: it may add fields there, always with a `Default`. All other files are the coordinator's.

#![forbid(unsafe_code)]

mod base;
mod beings;
mod land;
mod nav;
mod orders;
pub mod part;
mod rules;
pub mod testing;
mod world;

pub use base::*;
pub use beings::*;
pub use land::*;
pub use nav::*;
pub use orders::*;
pub use part::{cells::*, company::*, craft::*, fight::*, invade::*, life::*, magic::*, rival::*, rooms::*, story::*, walk::*, work::*};
pub use rules::*;
pub use world::*;

#[cfg(test)]
mod tests {
    use super::*;

    const ME: Traveller = Traveller { keeper: Keeper(0), fireproof: false, breaks: false };
    const FOE: Traveller = Traveller { keeper: Keeper(1), fireproof: false, breaks: false };

    #[test]
    fn a_wall_parts_and_a_dug_tile_joins() {
        let mut w = testing::draw(&["RRRRR", "R,#,R", "RRRRR"]);
        let (a, mid, b) = (Tile::new(1, 1), Tile::new(2, 1), Tile::new(3, 1));
        assert!(!w.links.joined(&w.map, ME, a, b));
        assert!(w.links.beside(&w.map, ME, a, mid));
        w.map[mid].ground = Ground::Path;
        w.links.opened(&w.map, mid);
        assert!(w.links.joined(&w.map, ME, a, b));
        assert_eq!(way_to(&w.map, &w.links, ME, a, b).unwrap().tiles, [a, mid, b]);
    }

    #[test]
    fn a_shut_door_lets_only_its_owner_pass_and_a_locked_one_nobody() {
        let mut w = testing::draw(&["RRRRR", "R,D,R", "RRRRR"]);
        let (a, door, b) = (Tile::new(1, 1), Tile::new(2, 1), Tile::new(3, 1));
        assert!(w.links.joined(&w.map, ME, a, b));
        assert!(!w.links.joined(&w.map, FOE, a, b));
        assert!(w.links.joined(&w.map, Traveller { breaks: true, ..FOE }, a, b));
        w.map[door].latch = Latch::Locked;
        w.links.closed();
        w.links.refresh(&w.map);
        assert!(!w.links.joined(&w.map, ME, a, b));
    }

    #[test]
    fn ways_do_not_cut_corners() {
        let w = testing::draw(&["RRRR", "R.#R", "R..R", "RRRR"]);
        let way = way_to(&w.map, &w.links, ME, Tile::new(1, 1), Tile::new(2, 2)).unwrap();
        assert_eq!((way.tiles.len(), way.cost), (3, 20));
    }

    #[test]
    fn dead_ids_find_nothing() {
        let mut t: Table<CreatureId, u8> = Table::default();
        let (a, b) = (t.add(1), t.add(2));
        t.retain(|id, _| id != a);
        assert_eq!((t.get(a), t.get(b)), (None, Some(&2)));
        assert_ne!(t.add(3), a);
    }
}
