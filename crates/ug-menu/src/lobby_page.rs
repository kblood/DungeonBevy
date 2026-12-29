//! The pages of shared games: play with others, the table and the players at it. No engine in here.

use crate::{
    book::{Act, Book, Field, SeatKind},
    pages::{back, board, button},
    words::word,
};
use ug_canvas::{Area, Ink, Sheet, Tip, cut, skin, width, wrap};

type Paper = Sheet<Act>;

/// The colour of a keeper's dungeon, by keeper.
const COLOURS: [Ink; 4] = [[196, 64, 48, 255], [64, 124, 206, 255], [110, 168, 72, 255], [198, 158, 60, 255]];
const HIGHLIGHT: Ink = [255, 200, 110, 34];

/// Play with others: the name, opening a game, joining one by its address and the addresses that worked.
pub fn others(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let a = board(s, 440, 300, &word(l, "others"));
    let w = a.w;
    s.canvas.text(a.x, a.y + 7, &word(l, "others.name"), 1, skin::CREAM);
    entry(s, Area::new(a.x + 112, a.y + 2, w - 112, 18), Some(Act::Field(Field::Name)), &b.name, b.typing == Some(Field::Name));
    button(s, Area::new(a.x, a.y + 32, w, 22), Some(Act::Open), &word(l, "others.open"), "room.Gate", 1);
    s.canvas.text(a.x, a.y + 68, &word(l, "others.address"), 1, skin::SAND);
    let focus = b.typing == Some(Field::Address);
    entry(s, Area::new(a.x, a.y + 80, w - 80, 18), Some(Act::Field(Field::Address)), &b.address, focus);
    button(s, Area::new(a.x + w - 74, a.y + 80, 74, 18), Some(Act::Join), &word(l, "join"), "ui.play", 1);
    s.canvas.text(a.x, a.y + 108, &word(l, "others.recent"), 1, skin::SAND);
    if b.recent.is_empty() {
        s.canvas.text(a.x, a.y + 120, &word(l, "empty"), 1, skin::SAND);
    }
    for (i, address) in b.recent.iter().take(3).enumerate() {
        button(s, Area::new(a.x, a.y + 118 + i as i32 * 18, w, 16), Some(Act::Recent(i)), address, "ui.town", 1);
    }
    for (i, line) in wrap(&word(l, "others.about"), w).iter().take(2).enumerate() {
        s.canvas.text(a.x, a.y + a.h - 46 + 10 * i as i32, line, 1, skin::SAND);
    }
    back(s, b, a);
    if b.rejoin {
        button(s, Area::new(a.x + a.w - 120, a.y + a.h - 20, 120, 20), Some(Act::Rejoin), &word(l, "join.again"), "ui.play", 1);
    }
}

/// The table of a shared game: the land and its settings, a row for each chair, and the buttons of the table.
pub fn table(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let lobby = &b.lobby;
    let heading = if lobby.knocking {
        word(l, "table.knock")
    } else if lobby.host {
        word(l, "table.host")
    } else {
        word(l, "table.guest")
    };
    let rows = lobby.seats.len().max(1) as i32;
    let a = board(s, 540, 152 + 24 * rows, &heading);
    if !lobby.land.is_empty() {
        s.canvas.text(a.x, a.y + 7, &word(l, &format!("level.{}", lobby.land)), 1, skin::GOLD);
    }
    // The number of the land: typed by the host, shown to the rest.
    s.canvas.text(a.x + a.w - 300, a.y + 7, &word(l, "seed"), 1, skin::SAND);
    let typed = if lobby.host { Some(Act::Field(Field::Seed)) } else { None };
    let seed = if lobby.host { b.seed } else { lobby.seed };
    entry(s, Area::new(a.x + a.w - 226, a.y + 2, 90, 18), typed, &seed.to_string(), lobby.host && b.typing == Some(Field::Seed));
    if lobby.host {
        button(s, Area::new(a.x + a.w - 130, a.y + 2, 130, 18), Some(Act::Another), &word(l, "another"), "ui.sell", 1);
    }
    let difficulty = format!("{}: {}", word(l, "difficulty"), word(l, &format!("difficulty.{:?}", lobby.difficulty)));
    let host = |act: Act| if lobby.host { Some(act) } else { None };
    button(s, Area::new(a.x, a.y + 26, 250, 20), host(Act::Harder), &difficulty, "ui.fight", 1);
    let raids = format!("{}: {}", word(l, "raids"), word(l, if lobby.raids { "yes" } else { "no" }));
    button(s, Area::new(a.x + 260, a.y + 26, a.w - 260, 20), host(Act::Raids), &raids, "ui.crown", 1);
    seats(s, b, a.x, a.y + 54, a.w, true);
    if lobby.knocking || lobby.seats.is_empty() {
        s.canvas.text(a.x, a.y + 54, &format!("{} {}", word(l, "knocking"), lobby.address), 1, skin::CREAM);
    }
    let foot = a.y + a.h - 22;
    if !lobby.knocking && !lobby.status.is_empty() {
        s.canvas.text(a.x, a.y + a.h - 46, &word(l, lobby.status), 1, skin::GOLD);
    } else if !lobby.knocking {
        let about = word(l, if lobby.host { "table.host.about" } else { "table.guest.about" });
        for (i, line) in wrap(&about, a.w).iter().take(2).enumerate() {
            s.canvas.text(a.x, a.y + a.h - 50 + 10 * i as i32, line, 1, skin::SAND);
        }
    }
    if lobby.knocking {
        button(s, Area::new(a.x, foot, 120, 20), Some(Act::Leave), &word(l, "cancel"), "ui.close", 1);
        return;
    }
    let ready = word(l, if lobby.ready { "unready" } else { "ready" });
    button(s, Area::new(a.x, foot, 120, 20), lobby.mine.map(|_| Act::Ready), &ready, "ui.play", 1);
    let begin = if lobby.host && lobby.can_begin { Some(Act::Begin) } else { None };
    button(s, Area::new(a.x + 126, foot, 120, 20), begin, &word(l, "table.begin"), "ui.work", 1);
    button(s, Area::new(a.x + a.w - 150, foot, 150, 20), Some(Act::Leave), &word(l, "net.leave"), "door.Wood", 1);
}

/// The people at the table during a game: to look at only.
pub fn players(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let rows = b.lobby.seats.len().max(1) as i32;
    let a = board(s, 540, 70 + 24 * rows, &word(l, "players"));
    seats(s, b, a.x, a.y, a.w, false);
    back(s, b, a);
}

/// A row for each chair. Live rows are buttons: the host's chairs, and open chairs for a guest who has none.
fn seats(s: &mut Paper, b: &Book, x: i32, y: i32, w: i32, live: bool) {
    let l = b.choices.lang();
    let lobby = &b.lobby;
    for (i, row) in lobby.seats.iter().enumerate() {
        let at = Area::new(x, y + i as i32 * 24, w, 22);
        let act = match (live, lobby.host, row.kind) {
            (true, true, _) if !row.mine => Some(Act::Chair(i as u8)),
            (true, false, SeatKind::Open) if lobby.mine.is_none() => Some(Act::Sit(i as u8)),
            _ => None,
        };
        let lit = s.hit(at, act, None, Tip::default());
        if lit && act.is_some() {
            s.canvas.rect(at, HIGHLIGHT);
        }
        let keeper = COLOURS[usize::from(row.keeper) % COLOURS.len()];
        s.canvas.rect(Area::new(x + 4, at.y + 5, 12, 12), keeper);
        s.canvas.text(x + 24, at.y + 7, &format!("{} {}", word(l, "side"), row.side + 1), 1, skin::SAND);
        let (who, ink) = match row.kind {
            SeatKind::Open => (word(l, "open"), skin::SAND),
            SeatKind::Computer(skill) => (format!("{} ({} {skill})", word(l, "computer"), word(l, "skill")), skin::SAND),
            SeatKind::Person => (cut(&row.name, w - 240), if row.mine { skin::GOLD } else { skin::CREAM }),
        };
        s.canvas.text(x + 100, at.y + 7, &who, 1, ink);
        if row.kind == SeatKind::Person {
            let state = match (row.here, row.ready) {
                (false, _) => word(l, "away"),
                (true, false) => word(l, "not-ready"),
                (true, true) if row.ping > 0 => format!("{} ms  {}", row.ping, word(l, "ready")),
                (true, true) => word(l, "ready"),
            };
            let ink = if row.here && row.ready { skin::GOOD } else { skin::SAND };
            skin::text_right(&mut s.canvas, x + w - 6, at.y + 7, &state, 1, ink);
        }
    }
}

/// A box to type in. Clicked, it takes the keys; the end of what is typed stays in view.
fn entry(s: &mut Paper, a: Area, act: Option<Act>, text: &str, focus: bool) {
    let lit = s.hit(a, act, None, Tip::default());
    skin::leather(&mut s.canvas, a);
    if lit || focus {
        s.canvas.frame(a, skin::BRASS);
    }
    let cursor = if focus { "_" } else { "" };
    let shown = tail(&format!("{text}{cursor}"), a.w - 10);
    s.canvas.text(a.x + 5, a.y + (a.h - 7) / 2, &shown, 1, skin::CREAM);
}

/// The end of a text, as much of it as fits.
fn tail(text: &str, room: i32) -> String {
    let mut shown = text.to_owned();
    while width(&shown) > room && !shown.is_empty() {
        shown.remove(0);
    }
    shown
}
