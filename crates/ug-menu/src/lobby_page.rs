//! The pages of shared games: play with others, the table and the players at it. No engine in here.

use crate::{
    book::{self, Act, Book, Field, Lobby, SeatKind, Slot},
    pages::{back, board, button},
    words::word,
};
use std::collections::BTreeMap;
use ug_canvas::{Area, Ink, Sheet, Tip, cut, skin, width, wrap};
use ug_contract::COLOURS;
use ug_text::Lang;

type Paper = Sheet<Act>;

/// Saved games listed on the page: as many as fit above the text about the address, at the smallest board of 640x360.
const LISTED: usize = 2;

/// The colour of a keeper's dungeon: the one table of the contract.
fn ink_of(keeper: u8) -> Ink {
    let rgb = COLOURS[usize::from(keeper) % COLOURS.len()];
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

/// Play with others: the name, opening a game, joining one by its address, the addresses that worked and the saved games to go on with.
pub fn others(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let saved: Vec<&Slot> = b.slots.iter().filter(|x| x.table && !x.over).collect();
    // A board of 640x360 is at most about 298 high: the rows of the saved games fit above the about text.
    let a = board(s, 440, 300, &word(l, "others"));
    // On a short board the saved rows stop above the back button; a row that does not fit is not drawn.
    let room = (a.h - 24 - 197) / 16 + 1;
    let shown = saved.len().min(LISTED).min(room.max(0) as usize);
    let w = a.w;
    s.canvas.text(a.x, a.y + 7, &word(l, "others.name"), 1, skin::CREAM);
    entry(s, Area::new(a.x + 112, a.y + 2, w - 112, 18), Some(Act::Field(Field::Name)), &b.name, b.typing == Some(Field::Name));
    button(s, Area::new(a.x, a.y + 30, w, 22), Some(Act::Open), &word(l, "others.open"), "room.Gate", 1);
    s.canvas.text(a.x, a.y + 64, &word(l, "others.address"), 1, skin::SAND);
    let focus = b.typing == Some(Field::Address);
    entry(s, Area::new(a.x, a.y + 74, w - 80, 18), Some(Act::Field(Field::Address)), &b.address, focus);
    button(s, Area::new(a.x + w - 74, a.y + 74, 74, 18), Some(Act::Join), &word(l, "join"), "ui.play", 1);
    s.canvas.text(a.x, a.y + 100, &word(l, "others.recent"), 1, skin::SAND);
    if b.recent.is_empty() {
        s.canvas.text(a.x, a.y + 110, &word(l, "empty"), 1, skin::SAND);
    }
    for (i, address) in b.recent.iter().take(3).enumerate() {
        button(s, Area::new(a.x, a.y + 110 + i as i32 * 18, w, 16), Some(Act::Recent(i)), address, "ui.town", 1);
    }
    // Shared games that were saved at a table and are not over: who sat where is what the names say.
    if !saved.is_empty() {
        let label = if saved.len() > shown {
            word(l, "others.saved.some").replacen("{}", &shown.to_string(), 1).replacen("{}", &saved.len().to_string(), 1)
        } else {
            word(l, "others.saved")
        };
        s.canvas.text(a.x, a.y + 170, &label, 1, skin::SAND);
    }
    for (i, slot) in saved.iter().take(shown).enumerate() {
        let level = if slot.level.is_empty() { word(l, "load") } else { word(l, &format!("level.{}", slot.level)) };
        let who: Vec<&str> = slot.chairs.iter().filter_map(|c| c.name.as_deref()).collect();
        let text = format!("{level} · {} · {}", book::clock(slot.seconds), who.join(", "));
        button(s, Area::new(a.x, a.y + 182 + i as i32 * 16, w, 15), Some(Act::GoOn(slot.nr)), &text, "ui.play", 1);
    }
    // The about text gives way to the saved rows on a short board.
    let rows_end = if shown == 0 { 162 } else { 197 + 16 * (shown as i32 - 1) };
    if a.h - 42 >= rows_end + 4 {
        for (i, line) in wrap(&word(l, "others.about"), w).iter().take(2).enumerate() {
            s.canvas.text(a.x, a.y + a.h - 42 + 10 * i as i32, line, 1, skin::SAND);
        }
    }
    back(s, b, a);
    if b.rejoin {
        button(s, Area::new(a.x + a.w - 120, a.y + a.h - 20, 120, 20), Some(Act::Rejoin), &word(l, "join.again"), "ui.play", 1);
    }
}

/// The table of a shared game: the land and its settings, the sketch of the land, a row for each seat, and the buttons of the table.
/// The board is at most 298 high, so that 4 chairs and 4 helpers fit at 640x360: the rows get tighter as there are more of them.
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
    let a = board(s, 600, (220 + 24 * rows).min(298), &heading);
    let (mut top, step, bh) = rows_fit(a.h, rows);
    // Nothing of the land is shown before the table has one: a guest knocking sees only the wait.
    if lobby.land.is_empty() {
        top = 0;
    } else {
        settings(s, b, a, top);
    }
    // On a board too short for every seat the first ones are shown: the rest would lie over the foot buttons.
    let room = a.h - 24 - top - bh - 2;
    let most = if room < 0 { 0 } else { (room / step + 1) as usize };
    seats(s, b, a.x, a.y + top, a.w, true, (step, bh, most));
    if lobby.knocking || lobby.seats.is_empty() {
        s.canvas.text(a.x, a.y + top, &format!("{} {}", word(l, "knocking"), lobby.address), 1, skin::CREAM);
    }
    let foot = a.y + a.h - 22;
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

/// The rows of the table, as roomy as the board lets them be: where they begin (below the settings), how far apart, how high.
/// `inner` is the height inside the board; the last row ends above the foot buttons.
fn rows_fit(inner: i32, rows: i32) -> (i32, i32, i32) {
    [(150, 24, 20), (126, 18, 16), (106, 16, 14)]
        .into_iter()
        .find(|&(top, step, bh)| top + step * (rows - 1) + bh + 2 <= inner - 24)
        .unwrap_or((106, 16, 14))
}

/// The land of the table with its settings: the host's buttons, greyed while a saved game waits, and the sketch of the land.
/// `top` is where the rows begin; the settings are laid out to fit above them, in the same three sizes as the rows.
fn settings(s: &mut Paper, b: &Book, a: Area, top: i32) {
    let l = b.choices.lang();
    let lobby = &b.lobby;
    let host = |act: Act| if lobby.host && !lobby.resumed { Some(act) } else { None };
    let left = 300;
    let (bh, seed_h) = if top >= 150 { (20, 18) } else { (16, 16) };
    let (about_y, seed_y, diff_y, kind_y, goal_y, note_y) = match top {
        150.. => (24, 36, 62, 90, 110, 134),
        126.. => (18, 30, 50, 70, 84, 104),
        _ => (18, 28, 46, 66, 78, 96),
    };
    let land = format!("{}: {}", word(l, "table.land"), word(l, &format!("level.{}", lobby.land)));
    button(s, Area::new(a.x, a.y, 220, bh), host(Act::Land), &land, "room.Gate", 1);
    s.canvas.text(a.x, a.y + about_y, &cut(&word(l, &format!("level.{}.about", lobby.land)), left), 1, skin::SAND);
    // The number of the land: typed by the host, shown to the rest.
    s.canvas.text(a.x, a.y + seed_y + (seed_h - 7) / 2, &word(l, "seed"), 1, skin::SAND);
    let typed = host(Act::Field(Field::Seed));
    let seed = if typed.is_some() { b.seed } else { lobby.seed };
    entry(s, Area::new(a.x + 84, a.y + seed_y, 90, seed_h), typed, &seed.to_string(), lobby.host && b.typing == Some(Field::Seed));
    button(s, Area::new(a.x + 180, a.y + seed_y, 120, seed_h), host(Act::Another), &word(l, "another"), "ui.sell", 1);
    let difficulty = format!("{}: {}", word(l, "difficulty"), word(l, &format!("difficulty.{:?}", lobby.difficulty)));
    button(s, Area::new(a.x, a.y + diff_y, 146, bh), host(Act::Harder), &difficulty, "ui.fight", 1);
    let raids = format!("{}: {}", word(l, "raids"), word(l, if lobby.raids { "yes" } else { "no" }));
    button(s, Area::new(a.x + 152, a.y + diff_y, 148, bh), host(Act::Raids), &raids, "ui.crown", 1);
    s.canvas.text(a.x, a.y + kind_y, &cut(&kind_line(l, lobby), left), 1, skin::GOLD);
    if lobby.together {
        let goal = word(l, "table.goal").replace("{}", &lobby.goal.to_string());
        button(s, Area::new(a.x, a.y + goal_y, 180, bh), host(Act::Goal), &goal, "ui.work", 1);
    }
    let note = if lobby.stranded {
        word(l, "table.stranded")
    } else if lobby.resumed {
        word(l, "table.resumed")
    } else if !lobby.status.is_empty() && !lobby.knocking {
        word(l, lobby.status)
    } else {
        String::new()
    };
    if !note.is_empty() {
        s.canvas.text(a.x, a.y + note_y, &cut(&note, left), 1, skin::SAND);
    }
    // The land with every chair's Ember in its colour, to the right of the settings.
    let sketch = match top {
        150.. => 146,
        126.. => 120,
        _ => 100,
    };
    b.table_sketch.draw(&mut s.canvas, Area::new(a.x + left + 12, a.y, a.w - left - 12, sketch));
}

/// What the table plays, in a line: everybody for themselves, teams against each other, or together against the town.
/// Counted by dungeons: a second person beside a chair is no one of their own.
fn kind_line(l: Lang, lobby: &Lobby) -> String {
    let mut sides: BTreeMap<u8, usize> = BTreeMap::new();
    for row in lobby.seats.iter().filter(|r| r.kind != SeatKind::Open && r.person == 0) {
        *sides.entry(row.side).or_default() += 1;
    }
    let groups: Vec<usize> = sides.values().copied().collect();
    if groups.len() >= 2 && groups.iter().all(|n| *n == 1) {
        word(l, "table.solo")
    } else if groups.len() >= 2 {
        let sizes: Vec<String> = groups.iter().map(usize::to_string).collect();
        let against = word(l, "table.against");
        word(l, "table.teams").replace("{}", &sizes.join(against.as_str()))
    } else if lobby.together {
        word(l, "table.together").replace("{}", &lobby.goal.to_string())
    } else {
        word(l, "table.why")
    }
}

/// The people at the table during a game: to look at only.
pub fn players(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let rows = b.lobby.seats.len().max(1) as i32;
    let a = board(s, 540, 70 + 24 * rows, &word(l, "players"));
    seats(s, b, a.x, a.y, a.w, false, (24, 20, usize::MAX));
    back(s, b, a);
}

/// A row for each chair: the colour of its dungeon, its side, and who sits there. The host's chairs are buttons (computer skill,
/// open), with a cross at a person's; a guest may sit in an open chair, and choose their own side. Neither changes while a game runs,
/// nor the sides of a saved game.
fn seats(s: &mut Paper, b: &Book, x: i32, y: i32, w: i32, live: bool, (step, bh, most): (i32, i32, usize)) {
    let l = b.choices.lang();
    let lobby = &b.lobby;
    let pad = (bh - 6) / 2;
    for (i, row) in lobby.seats.iter().enumerate().take(most) {
        // A second person stands a little to the right, under the chair they help, in the colour of its dungeon.
        let indent = 14 * i32::from(row.person);
        let (x, w) = (x + indent, w - indent);
        let at = Area::new(x, y + i as i32 * step, w, bh + 2);
        let seat = row.seat;
        s.canvas.rect(Area::new(x + 4, at.y + (bh - 12) / 2 + 1, 12, 12), ink_of(row.keeper));
        let side = format!("{} {}", word(l, "side"), row.side + 1);
        if row.person > 0 {
            // A second person has the side of their chair: text only.
            s.canvas.text(x + 22, at.y + pad, &side, 1, skin::SAND);
        } else {
            let act = match (live, row.mine, lobby.host) {
                (true, true, _) if !lobby.playing && !lobby.resumed => Some(Act::Side(seat)),
                (true, false, true) if !lobby.playing && !lobby.resumed => Some(Act::Side(seat)),
                _ => None,
            };
            button(s, Area::new(x + 22, at.y, 72, bh), act, &side, "", 1);
        }
        match row.kind {
            SeatKind::Open if row.person > 0 => {
                // Guests sit down in a free seat for a second person; the host stays in the chair they have.
                let sit = (live && !lobby.host && !lobby.playing).then_some(Act::Sit(seat));
                button(s, Area::new(x + 98, at.y, 250, bh), sit, &word(l, "table.helper.open"), "", 1);
                if live && lobby.host && !lobby.playing {
                    button(s, Area::new(x + w - 22, at.y + 1, 18, 18), Some(Act::Second(row.keeper, false)), "X", "", 1);
                }
            }
            SeatKind::Open | SeatKind::Computer(_) => {
                let label = match row.kind {
                    SeatKind::Computer(skill) => format!("{} ({} {skill})", word(l, "computer"), word(l, "skill")),
                    _ => word(l, "open"),
                };
                let act = match (live, lobby.host, row.kind, lobby.mine) {
                    (true, true, _, _) if !lobby.playing => Some(Act::Chair(seat)),
                    (true, false, SeatKind::Open, _) if !lobby.playing => Some(Act::Sit(seat)),
                    _ => None,
                };
                button(s, Area::new(x + 98, at.y, 250, bh), act, &label, "", 1);
            }
            SeatKind::Person => {
                // The host may add a second person beside a chair that has none; the name makes room for the button.
                let add = live && lobby.host && row.second && !lobby.playing;
                let ink = if row.mine { skin::GOLD } else { skin::CREAM };
                s.canvas.text(x + 98, at.y + pad, &cut(&row.name, if add { 170 } else { 240 - indent }), 1, ink);
                if add {
                    button(s, Area::new(x + 272, at.y, 76, bh), Some(Act::Second(row.keeper, true)), &word(l, "table.helper"), "", 1);
                }
            }
        }
        if row.kind == SeatKind::Person {
            let state = match (row.here, row.ready) {
                (false, _) => word(l, "away"),
                (true, false) => word(l, "not-ready"),
                (true, true) if row.ping > 0 => format!("{} ms  {}", row.ping, word(l, "ready")),
                (true, true) => word(l, "ready"),
            };
            let ink = if row.here && row.ready { skin::GOOD } else { skin::SAND };
            skin::text_right(&mut s.canvas, x + w - 26, at.y + pad, &state, 1, ink);
            if live && lobby.host && !row.mine {
                button(s, Area::new(x + w - 22, at.y + 1, 18, 18), Some(Act::Away(seat)), "X", "", 1);
            }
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
