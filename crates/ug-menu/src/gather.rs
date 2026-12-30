//! Opening and joining a shared game from the menu, and steering the table as the buttons ask: the message `Gather` becomes a table.

use crate::lobby::{self, COMPUTER};
use std::{path::Path, time::Duration};
use ug_contract::Difficulty;
use ug_view::{
    Game, Gather, SavedChair,
    c::World,
    net::{self, Phase, Room, Seat, Table, Who, Why, Wish, words::NAME},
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
        Gather::Host { port, land, seed, name, computers, helpers, begin, sides, goal, load } => {
            // A save is read before the door is opened: an unreadable one opens nothing.
            let saved = match load {
                Some((file, chairs)) => Some(saved_table(file, chairs, name)?),
                None => None,
            };
            let link = net::udp::open(*port)?;
            let (room, world) = match saved {
                Some((room, world)) => (room, Some(world)),
                None => (fresh_room(land, *seed, name, sides, *goal, *computers, *helpers), None),
            };
            game.table = Some(Table::host(link, program, room, world));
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

/// The table of a new game: the host in the first chair, the last chairs the computer's, sides and goal as they were asked.
/// Seats for second persons come after all chairs: at the start only the host's chair has a person, so only it gets one.
fn fresh_room(land: &str, seed: u64, name: &str, sides: &[u8], goal: u16, computers: u8, helpers: u8) -> Room {
    let mut room = Room::new(land, seed, name);
    let chairs = room.seats.len();
    // The last chairs are the computer's; the host keeps the first.
    for seat in chairs.saturating_sub(usize::from(computers)).max(1)..chairs {
        room.seats[seat].who = Who::Computer(COMPUTER);
    }
    for (seat, side) in room.seats.iter_mut().zip(sides) {
        seat.side = *side;
    }
    room.goal = goal;
    let beside: Vec<Seat> = room
        .seats
        .iter()
        .filter(|s| matches!(s.who, Who::Person { .. }))
        .take(usize::from(helpers))
        .map(|s| Seat { keeper: s.keeper, person: 1, side: s.side, who: Who::Open })
        .collect();
    room.seats.extend(beside);
    room
}

/// A saved shared game as a table that waits: its chairs as the save tells them, and the host in one of the persons' chairs.
fn saved_table(file: &Path, chairs: &[SavedChair], name: &str) -> Result<(Room, World), Why> {
    let bytes = std::fs::read(file).map_err(|_| Why::Save)?;
    let world = ug_level::load(&bytes).map_err(|_| Why::Save)?;
    let mut room = Room::new(&world.story.level, world.seed, name);
    room.difficulty = world.story.difficulty;
    room.raids = world.town.entrance.is_some();
    room.goal = if world.company.goal > 0 { world.company.goal } else { ug_level::GOAL };
    for (i, seat) in room.seats.iter_mut().enumerate() {
        let chair = chairs.get(i).cloned().unwrap_or_else(|| world_chair(&world, i));
        seat.side = chair.side;
        seat.who = match (chair.name, chair.computer) {
            (Some(person), _) => Who::Person { name: person.chars().take(NAME).collect(), ready: false, here: false, ping: 0 },
            (None, Some(skill)) => Who::Computer(skill),
            (None, None) => Who::Open,
        };
    }
    // The one who opens the game takes the chair of their own name, else the first person's chair.
    let me: String = name.chars().take(NAME).collect();
    let person = |s: &Seat| matches!(s.who, Who::Person { .. });
    let host = room.seats.iter().position(|s| matches!(&s.who, Who::Person { name, .. } if *name == me)).or_else(|| room.seats.iter().position(person));
    if let Some(seat) = room.seats.get_mut(host.unwrap_or(0)) {
        seat.who = Who::Person { name: me, ready: true, here: true, ping: 0 };
    }
    // A chair that had a seat for a second person, and has a person now, gets one back: open, as the save does not say who.
    let beside: Vec<Seat> = room
        .seats
        .iter()
        .enumerate()
        .filter(|(i, s)| matches!(s.who, Who::Person { .. }) && chairs.get(*i).is_some_and(|c| c.helper))
        .map(|(_, s)| Seat { keeper: s.keeper, person: 1, side: s.side, who: Who::Open })
        .collect();
    room.seats.extend(beside);
    Ok((room, world))
}

/// What the world says of chair `i` when the save tells nothing of it: a person's name is not known, so it is a made-up one.
fn world_chair(world: &World, i: usize) -> SavedChair {
    let side = world.company.sides.get(i).copied().unwrap_or(i as u8);
    let helper = false;
    match world.keepers.get(i) {
        Some(k) if k.plays => match &k.computer {
            Some(rival) => SavedChair { name: None, side, computer: Some(rival.skill), helper },
            None => SavedChair { name: Some("Keeper".into()), side, computer: None, helper },
        },
        _ => SavedChair { name: None, side, computer: None, helper },
    }
}

/// Carries out what was asked, as soon as it is possible. Returns the address of a join that has just seated us.
pub fn steer(game: &mut Game, wants: &mut Wants) -> Option<String> {
    let view = lobby::view(game, "");
    let table = game.table.as_mut()?;
    if table.seat().is_some() && std::mem::take(&mut wants.ready) {
        table.wish(Wish::Ready(true));
    }
    // The wish is said again each frame until the game runs: a begin that is not yet possible is not lost.
    if view.playing {
        wants.begin = None;
    }
    let persons = view.seats.iter().filter(|s| s.kind == crate::book::SeatKind::Person && s.ready && s.here).count();
    if let Some(n) = wants.begin
        && view.host
        && !view.playing
        && view.can_begin
        && persons >= usize::from(n)
    {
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
