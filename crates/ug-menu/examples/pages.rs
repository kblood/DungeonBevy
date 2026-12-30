//! Draws every page of the menu into picture files, without a window: `pages <folder>`.
#![allow(dead_code)]

#[path = "../src/book.rs"]
mod book;
#[path = "../src/logo.rs"]
mod logo;
#[path = "../src/lobby_page.rs"]
mod lobby_page;
#[path = "../src/pages.rs"]
mod pages;
#[path = "../src/sketch.rs"]
mod sketch;
#[path = "../src/words.rs"]
mod words;

use book::{Act, Book, Field, Lobby, Name, Page, Report, SeatKind, SeatRow, Slot};
use std::path::Path;
use ug_canvas::Sheet;
use ug_contract::Difficulty;
use ug_view::SavedChair;

/// A seat as the table shows it; the names are made up. The place in the room is the keeper's.
fn seat(keeper: u8, side: u8, kind: SeatKind, name: &str, ready: bool, mine: bool) -> SeatRow {
    SeatRow { keeper, person: 0, seat: keeper, side, kind, name: name.into(), ready, here: true, ping: 14, mine, second: false }
}

/// A table of four chairs with a second person beside three of them (seven seats), or beside all four (`full`).
/// `mine` is the place of the one who looks; `host` whether that one hosts. Iris has no helper yet: the host may add one.
fn helping_table(host: bool, mine: u8, full: bool) -> Lobby {
    use SeatKind::{Open, Person};
    let row = |keeper: u8, person: u8, side: u8, kind: SeatKind, name: &str, at: u8, second: bool| SeatRow {
        keeper,
        person,
        seat: at,
        side,
        kind,
        name: name.into(),
        ready: true,
        here: true,
        ping: 14,
        mine: mine == at,
        second,
    };
    let mut seats = vec![
        row(0, 0, 0, Person, "Mole", 0, false),
        row(1, 0, 0, Person, "Vesper", 1, false),
        row(2, 0, 1, Person, "Dusk", 2, false),
        row(3, 0, 1, Person, "Iris", 3, host && !full),
        row(0, 1, 0, Person, "Ravn", 4, false),
        row(1, 1, 0, Open, "", 5, false),
        row(2, 1, 1, Open, "", 6, false),
    ];
    if full {
        seats[5] = row(1, 1, 0, Person, "Sage", 5, false);
        seats[6] = row(2, 1, 1, Person, "Wren", 6, false);
        seats.push(row(3, 1, 1, Person, "Fen", 7, false));
    }
    // The page lists a chair and its helper together, as the menu does.
    seats.sort_by_key(|r| (r.keeper, r.person));
    let helping = seats.iter().any(|r| r.seat == mine && r.person > 0);
    Lobby {
        on: true,
        host,
        address: "192.0.2.7:47810".into(),
        land: "corners".into(),
        seed: 420_815,
        difficulty: Difficulty::Normal,
        raids: true,
        seats,
        mine: Some(mine),
        ready: true,
        helping,
        can_begin: host,
        again: host,
        ..Lobby::default()
    }
}

/// A table with four seats: `mine` is the seat of the one who looks, `host` whether that one hosts.
fn table(host: bool, mine: u8, status: &'static str, playing: bool) -> Lobby {
    let seats = vec![
        seat(0, 0, SeatKind::Person, "Mole", mine == 0 || host, mine == 0),
        seat(1, 1, SeatKind::Person, "Vesper", true, mine == 1),
        seat(2, 1, SeatKind::Computer(500), "Computer", true, false),
        seat(3, 0, SeatKind::Open, "", false, false),
    ];
    Lobby {
        on: true,
        host,
        address: "192.0.2.7:47810".into(),
        land: "duel".into(),
        seed: 420_815,
        difficulty: Difficulty::Normal,
        raids: true,
        playing,
        seats,
        mine: Some(mine),
        ready: true,
        can_begin: host,
        again: host,
        status,
        ..Lobby::default()
    }
}

/// The same table with every chair on the side given: teams, or one side together against the town.
fn sided(mut lobby: Lobby, sides: [u8; 4]) -> Lobby {
    for (row, side) in lobby.seats.iter_mut().zip(sides) {
        row.side = side;
    }
    lobby
}

/// A chair of a saved game: a person's name, a computer's skill, or open.
fn chair(name: Option<&str>, side: u8, computer: Option<u16>) -> SavedChair {
    SavedChair { name: name.map(Into::into), side, computer, helper: false }
}

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "test-results/pages".into());
    std::fs::create_dir_all(&folder).expect("a folder to write to");
    let (rules, _) = ug_rules::load(Path::new("assets"));
    let levels: Vec<(String, bool)> = ug_level::levels().iter().map(|l| (l.key.to_owned(), l.rival)).collect();
    let slot = |nr, level: &str, seconds, wave, age| Slot {
        nr,
        level: level.into(),
        seconds,
        wave,
        age,
        table: false,
        chairs: Vec::new(),
        over: false,
    };
    // A shared game saved at a table: who sat where, and the game is not over.
    let saved_table = Slot {
        table: true,
        chairs: vec![chair(Some("Mole"), 0, None), chair(Some("Vesper"), 1, None), chair(None, 1, Some(500)), chair(None, 0, None)],
        ..slot(4, "duel", 1210, 0, 12)
    };
    let mut slots = vec![slot(9, "meadow", 1475, 5, 3), slot(0, "neighbours", 4210, 11, 200), slot(2, "arena", 61, 0, 9000)];
    slots.insert(0, saved_table);
    let rows = |won: bool| {
        let n = if won { 1 } else { 3 };
        vec![
            ("tally.time", "42:17".to_owned()),
            ("tally.wave", (8 / n).to_string()),
            ("tally.dug", (312 / n).to_string()),
            ("tally.gold", (18_450 / n).to_string()),
            ("tally.came", "27".into()),
            ("tally.lost", (4 * n).to_string()),
            ("tally.slain", "31".into()),
            ("tally.escaped", (2 * n).to_string()),
            ("tally.known", "38 %".into()),
            ("tally.turned", "3".into()),
            ("tally.withered", "6".into()),
            ("tally.fled", "1".into()),
        ]
    };
    // Name, page, Danish, width, height.
    let shots: Vec<(&str, Page, bool, i32, i32)> = vec![
        ("title-en", Page::Title, false, 640, 360),
        ("title-da", Page::Title, true, 640, 360),
        ("title-small", Page::Title, true, 480, 270),
        ("title-wide", Page::Title, false, 960, 400),
        ("new-en", Page::New, false, 640, 360),
        ("new-da", Page::New, true, 640, 360),
        ("new-small", Page::New, true, 480, 270),
        ("load-en", Page::Load, false, 640, 360),
        ("save-da", Page::Save, true, 640, 360),
        ("options-en", Page::Options, false, 640, 360),
        ("options-da", Page::Options, true, 640, 360),
        ("options-small", Page::Options, true, 480, 270),
        ("help-en", Page::Help, false, 640, 360),
        ("help-da", Page::Help, true, 640, 360),
        ("help-small", Page::Help, true, 480, 270),
        ("pause-en", Page::Pause, false, 640, 360),
        ("pause-da", Page::Pause, true, 640, 360),
        ("result-en", Page::Result, false, 640, 360),
        ("result-da", Page::Result, true, 640, 360),
        ("result-small", Page::Result, true, 480, 270),
        ("others-en", Page::Others, false, 640, 360),
        ("others-da", Page::Others, true, 640, 360),
        ("others-small", Page::Others, true, 480, 270),
        ("table-host-en", Page::Table, false, 640, 360),
        ("table-guest-da", Page::Table, true, 640, 360),
        ("table-knock-en", Page::Table, false, 640, 360),
        ("table-fetch-small", Page::Table, true, 480, 270),
        ("table-teams-en", Page::Table, false, 640, 360),
        ("table-together-en", Page::Table, true, 640, 360),
        ("table-resumed-da", Page::Table, true, 640, 360),
        ("table-wide", Page::Table, false, 960, 400),
        ("table-helpers-host-en", Page::Table, false, 640, 360),
        ("table-helpers-host-da", Page::Table, true, 640, 360),
        ("table-helpers-guest-da", Page::Table, true, 640, 360),
        ("table-helpers-full-en", Page::Table, false, 640, 360),
        ("table-helpers-full-small-da", Page::Table, true, 480, 270),
        ("players-en", Page::Players, false, 640, 360),
        ("pause-shared-host-en", Page::Pause, false, 640, 360),
        ("result-shared-host-en", Page::Result, false, 640, 360),
        ("result-shared-guest-da", Page::Result, true, 640, 360),
    ];
    for (name, page, danish, w, h) in shots {
        let mut b = Book { page, from: Page::Title, levels: levels.clone(), level: usize::from(danish), seed: 420_815, keeps: true, ..Book::default() };
        (b.choices.danish, b.choices.sound, b.choices.music, b.choices.quality, b.choices.edge) = (danish, 7, 5, 1, true);
        if !name.ends_with("title-en") {
            b.slots.clone_from(&slots);
        }
        if page == Page::New {
            b.sketch = sketch::Sketch::of(&ug_level::start(&levels[b.level].0, b.seed, &rules));
        }
        b.won = [("cellar".to_owned(), 2), ("meadow".to_owned(), 1)].into();
        b.stand = slot(0, "neighbours", 4210, 11, 0);
        let names = [("gravelback", 12, 7), ("goblin", 3, 5), ("dawnpriest", 44, 4)].map(|(k, seed, level)| Name { kind: k.into(), seed, level }).into();
        b.report = Report { won: !danish, note: if danish { "lost.brave" } else { "won.turned" }, names, level: "meadow".into(), next: (!danish).then_some("whisper"), rows: rows(!danish) };
        // The pages of others: the name, the addresses that worked, the table and its seats.
        if name.starts_with("others") {
            b.name = if danish { "Ravn".into() } else { "Mole".into() };
            b.address = "192.0.2.7".into();
            b.recent = vec!["192.0.2.7".into(), "198.51.100.4".into(), "203.0.113.20".into()];
            b.typing = (name == "others-da").then_some(Field::Name);
            b.rejoin = name == "others-small";
            b.note = b.rejoin.then_some("net.why.silent");
        }
        b.lobby = match name {
            "table-host-en" => table(true, 0, "", false),
            "table-guest-da" => table(false, 1, "", false),
            "table-knock-en" => Lobby { on: true, knocking: true, address: "192.0.2.7:47810".into(), status: "knocking", ..Lobby::default() },
            "table-fetch-small" => Lobby { status: "net.fetching", ..table(false, 1, "", false) },
            "table-teams-en" => sided(table(true, 0, "", false), [0, 0, 1, 1]),
            "table-together-en" => {
                let lobby = sided(table(true, 0, "", false), [0, 0, 0, 0]);
                Lobby { together: true, goal: 8, can_begin: true, ..lobby }
            }
            "table-resumed-da" => Lobby { resumed: true, ..table(true, 0, "", false) },
            "table-helpers-host-en" | "table-helpers-host-da" => helping_table(true, 0, false),
            "table-helpers-guest-da" => helping_table(false, 4, false),
            "table-helpers-full-en" => helping_table(true, 0, true),
            "table-helpers-full-small-da" => helping_table(false, 5, true),
            "table-wide" => sided(table(true, 1, "", false), [0, 1, 1, 0]),
            "players-en" => table(false, 1, "", true),
            "pause-shared-host-en" | "result-shared-host-en" => Lobby { again: true, ..table(true, 0, "", true) },
            "result-shared-guest-da" => table(false, 1, "", true),
            _ => Lobby::default(),
        };
        if name.starts_with("table") || name.starts_with("players") || name.contains("shared") {
            b.from = Page::Others;
            // The land as the table draws it: its Embers in the colours of the chairs.
            let setup = ug_level::Setup {
                land: "duel".into(),
                seed: b.seed,
                difficulty: Difficulty::Normal,
                raids: true,
                goal: 0,
                chairs: vec![ug_level::Chair { keeper: ug_contract::Keeper(0), side: 0, computer: None }, ug_level::Chair { keeper: ug_contract::Keeper(1), side: 1, computer: None }],
            };
            b.table_sketch = sketch::Sketch::of(&ug_level::start_company(&setup, &rules));
        }
        if name == "table-host-en" {
            b.typing = Some(Field::Seed);
        }
        let (mut sheet, mut logo) = (Sheet::<Act>::default(), logo::Logo::default());
        pages::draw(&mut sheet, &mut logo, &b, w, h);
        // As if the mouse were on the first button.
        sheet.lit = sheet.hits.iter().position(|h| h.act.is_some());
        pages::draw(&mut sheet, &mut logo, &b, w, h);
        let mut file = format!("P6 {w} {h} 255\n").into_bytes();
        for (i, dot) in sheet.canvas.dots.chunks_exact(4).enumerate() {
            // Something of middle brightness behind it.
            let back = 34 + 14 * ((i % w as usize / 32 + i / w as usize / 32) % 2) as u32;
            let part = u32::from(dot[3]);
            file.extend([0, 1, 2].map(|k| ((u32::from(dot[k]) * part + back * (255 - part)) / 255) as u8));
        }
        std::fs::write(format!("{folder}/{name}.ppm"), file).expect("written");
    }
}
