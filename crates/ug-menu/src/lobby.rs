//! What the menu shows of a shared game, read from the table. The menu changes the table only through `gather`.

use crate::book::{self, Lobby, SeatKind, SeatRow};
use std::collections::BTreeSet;
use ug_view::{
    Game,
    net::{Phase, Room, Seat, Who},
};

/// Skill of a computer that a host seats.
pub const COMPUTER: u16 = 500;
/// The skills a chair goes through, one click at a time: easy, fair, hard; then open again.
pub const SKILLS: [u16; 3] = [200, 500, 800];
/// The waves to hold out through, one click at a time, for a game together against the town.
pub const GOALS: [u16; 4] = [4, 8, 12, 16];

/// The table as the pages show it; `address` is the one that is knocked at. Empty when there is no table.
pub fn view(game: &Game, address: &str) -> Lobby {
    let Some(table) = game.table.as_ref() else { return Lobby::default() };
    let phase = table.phase();
    let mut lobby = Lobby {
        on: true,
        host: table.hosts(),
        knocking: phase == Phase::Knocking,
        address: address.to_owned(),
        playing: phase == Phase::Playing,
        mine: table.seat(),
        status: match phase {
            Phase::Knocking => "knocking",
            Phase::Fetching => "net.fetching",
            _ => "",
        },
        ..Lobby::default()
    };
    let Some(room) = table.room() else { return lobby };
    let me = table.seat();
    lobby.land = room.land.clone();
    lobby.seed = room.seed;
    lobby.difficulty = room.difficulty;
    lobby.raids = room.raids;
    lobby.goal = room.goal;
    lobby.paused = room.paused.and_then(|s| match &room.seats.get(usize::from(s))?.who {
        Who::Person { name, .. } => Some(name.clone()),
        _ => None,
    });
    // The page lists a dungeon's chair first and its helper right under it; the places stay those of the room.
    let mut order: Vec<(usize, &Seat)> = room.seats.iter().enumerate().collect();
    order.sort_by_key(|(_, s)| (s.keeper.0, s.person));
    lobby.seats = order.into_iter().map(|(i, s)| row(room, i, s, me)).collect();
    lobby.ready = lobby.seats.iter().any(|r| Some(r.seat) == me && r.ready);
    lobby.helping = me.and_then(|i| room.seats.get(usize::from(i))).is_some_and(|s| s.person > 0);
    lobby.resumed = room.saved;
    lobby.stranded = room.stranded;
    let all_here = room.seats.iter().all(|s| !matches!(s.who, Who::Person { ready: false, .. } | Who::Person { here: false, .. }));
    lobby.again = lobby.host && all_here;
    // Two sides, or one side together against the town: the same rule as the table's. A saved game goes on as it is.
    let together = room.raids && room.goal > 0 && sides(room) >= 1;
    lobby.together = together && sides(room) == 1;
    lobby.can_begin = lobby.again && !room.stranded && (sides(room) >= 2 || together || room.saved);
    lobby
}

fn row(room: &Room, i: usize, seat: &Seat, me: Option<u8>) -> SeatRow {
    let (kind, name, ready, here, ping) = match &seat.who {
        Who::Open => (SeatKind::Open, String::new(), false, false, 0),
        Who::Computer(skill) => (SeatKind::Computer(*skill), String::new(), true, true, 0),
        // Names of the others come from outside: only letters the font has, as with our own.
        Who::Person { name, ready, here, ping } => {
            let shown: String = name.chars().filter(|c| book::letter_ok(*c)).collect();
            (SeatKind::Person, if shown.trim().is_empty() { "?".into() } else { shown }, *ready, *here, *ping)
        }
    };
    let second = seat.person == 0 && room.takes_second(seat.keeper);
    SeatRow {
        keeper: seat.keeper.0,
        person: seat.person,
        seat: i as u8,
        side: seat.side,
        kind,
        name,
        ready,
        here,
        ping,
        mine: me == Some(i as u8),
        second,
    }
}

/// How many sides have somebody sitting in them. Counted by dungeons: a second person is no side of their own.
fn sides(room: &Room) -> usize {
    room.chairs().iter().filter(|s| s.who != Who::Open).map(|s| s.side).collect::<BTreeSet<u8>>().len()
}
