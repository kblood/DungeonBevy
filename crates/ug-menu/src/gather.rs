//! Opening and joining a shared game from the menu, and steering the table as the buttons ask: the message `Gather` becomes a table.

use crate::lobby::{self, COMPUTER};
use std::time::Duration;
use ug_contract::Difficulty;
use ug_view::{
    Game, Gather,
    net::{self, Phase, Room, Table, Who, Why, Wish},
};

/// What the menu has asked for and must still carry out.
#[derive(Default)]
pub struct Wants {
    /// Made when the program began: who comes back with it gets the same seat.
    pub pass: u64,
    /// Say "ready" once seated.
    pub ready: bool,
    /// Begin by itself when this many persons sit ready.
    pub begin: Option<u8>,
    /// The address of a join that is not seated yet; remembered once it is.
    pub joined: Option<String>,
    /// The address of the last join: "Join again" goes there.
    pub last: Option<String>,
}

/// Opens or joins the game that `ask` names, leaving the table before. An address that cannot be used is said in words.
pub fn open(game: &mut Game, wants: &mut Wants, program: &str, now: Duration, ask: &Gather) -> Result<(), Why> {
    if game.table.is_some() {
        game.leave(now);
    }
    match ask {
        Gather::Host { port, land, seed, name, computers, begin } => {
            let link = net::udp::open(*port)?;
            let mut room = Room::new(land, *seed, name);
            let seats = room.seats.len();
            // The last seats are the computer's; the host keeps the first.
            for seat in seats.saturating_sub(usize::from(*computers)).max(1)..seats {
                room.seats[seat].who = Who::Computer(COMPUTER);
            }
            game.table = Some(Table::host(link, program, room, None));
            (wants.begin, wants.ready, wants.joined) = (*begin, false, None);
        }
        Gather::Join { address, name, ready } => {
            let link = net::udp::join(address)?;
            game.table = Some(Table::join(link, program, name, wants.pass));
            (wants.ready, wants.joined, wants.last) = (*ready, Some(address.clone()), Some(address.clone()));
        }
    }
    Ok(())
}

/// Carries out what was asked, as soon as it is possible. Returns the address of a join that has just seated us.
pub fn steer(game: &mut Game, wants: &mut Wants) -> Option<String> {
    let view = lobby::view(game, "");
    let table = game.table.as_mut()?;
    if table.seat().is_some() && std::mem::take(&mut wants.ready) {
        table.wish(Wish::Ready(true));
    }
    let persons = view.seats.iter().filter(|s| s.kind == crate::book::SeatKind::Person && s.ready && s.here).count();
    if let Some(n) = wants.begin
        && view.host
        && !view.playing
        && view.can_begin
        && persons >= usize::from(n)
    {
        wants.begin = None;
        table.wish(Wish::Begin);
    }
    if table.seat().is_some() { wants.joined.take() } else { None }
}

/// A wish of mine at the table; nothing without one.
pub fn wish(game: &mut Game, wish: Wish) {
    if let Some(table) = game.table.as_mut() {
        table.wish(wish);
    }
}

/// The host's settings for the table: seed, how hard, raids. Whatever is `None` stays as it is.
pub fn retune(game: &mut Game, seed: Option<u64>, difficulty: Option<Difficulty>, raids: Option<bool>) {
    let Some(table) = game.table.as_mut() else { return };
    let wish = match table.room() {
        Some(room) if table.hosts() => Wish::Setting {
            land: room.land.clone(),
            seed: seed.unwrap_or(room.seed),
            difficulty: difficulty.unwrap_or(room.difficulty),
            raids: raids.unwrap_or(room.raids),
            goal: room.goal,
        },
        _ => return,
    };
    table.wish(wish);
}

/// Whether the table is one the pages show: knocking, waiting or fetching.
pub fn lobby_phase(game: &Game) -> bool {
    game.table.as_ref().is_some_and(|t| matches!(t.phase(), Phase::Knocking | Phase::Waiting | Phase::Fetching))
}
