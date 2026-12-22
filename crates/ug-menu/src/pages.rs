//! Draws the open page and says where its buttons are. No engine in here, so pages can be looked at without one.

use crate::{
    book::{Act, Book, Opt, Page, Slot, clock},
    logo::{Logo, curtain},
    words::word,
};
use ug_canvas::{Area, Canvas, Sheet, Tip, cut, skin, skin::State, width, wrap};
use ug_text::Lang;

type Paper = Sheet<Act>;

pub fn draw(s: &mut Paper, logo: &mut Logo, b: &Book, w: i32, h: i32) {
    s.begin(w, h);
    match b.page {
        Page::None => {}
        Page::Title => title(s, logo, b),
        Page::New => new_game(s, b),
        Page::Load => saves(s, b, false),
        Page::Save => saves(s, b, true),
        Page::Options => options(s, b),
        Page::Help => help(s, b),
        Page::Pause => pause(s, b),
        Page::Result => result(s, b),
        Page::Aside => {
            let l = b.choices.lang();
            button(s, Area::new(w / 2 - 70, h - 60, 140, 20), Some(Act::Go(Page::Result)), &word(l, "paper"), "ui.town", 1);
        }
    }
}

fn dim(c: &mut Canvas) {
    let whole = c.whole();
    c.rect(whole, [12, 6, 12, 135]);
}

/// A plate with an icon and letters; without `act` it can't be pushed.
fn button(s: &mut Paper, a: Area, act: Option<Act>, label: &str, icon: &str, scale: i32) -> bool {
    let lit = s.hit(a, act, None, Tip::default());
    let state = match act {
        None => State::Off,
        _ if lit => State::Lit,
        _ => State::Idle,
    };
    let c = &mut s.canvas;
    skin::plate(c, a, state);
    let mut x = a.x + 6;
    if !icon.is_empty() {
        if a.h >= 24 {
            skin::put(c, a.x + 5, a.y + (a.h - 20) / 2, icon);
            x = a.x + 31;
        } else {
            skin::put_small(c, a.x + 5, a.y + (a.h - 10) / 2, icon);
            x = a.x + 19;
        }
    }
    let ink = match state {
        State::Off => skin::shade(skin::SAND, -80),
        State::Lit => skin::BRASS_LIGHT,
        _ => skin::CREAM,
    };
    let room = a.x + a.w - 5 - x;
    let scale = if width(label) * scale > room { 1 } else { scale };
    let label = cut(label, room / scale);
    // Without an icon the words stand in the middle.
    let x = if icon.is_empty() { a.x + (a.w - width(&label) * scale) / 2 } else { x };
    skin::carved(c, x, a.y + (a.h - 7 * scale) / 2, &label, scale, ink);
    lit
}
/// The label, or "sure?" while it waits for the second push.
fn sure(b: &Book, l: Lang, act: Act, label: &str) -> String {
    word(l, if b.asked == Some(act) { "sure" } else { label })
}
fn paragraph(c: &mut Canvas, x: i32, y: i32, text: &str, room: i32, ink: ug_canvas::Ink) -> i32 {
    let lines = wrap(text, room);
    for (i, line) in lines.iter().enumerate() {
        c.text(x, y + i as i32 * 10, line, 1, ink);
    }
    y + lines.len() as i32 * 10
}
/// A board in the middle with a heading; returns the area inside.
fn board(s: &mut Paper, w: i32, h: i32, heading: &str) -> Area {
    let whole = s.canvas.whole();
    let (w, h) = (w.min(whole.w - 12), h.min(whole.h - 8));
    let a = Area::new((whole.w - w) / 2, (whole.h - h) / 2, w, h);
    let c = &mut s.canvas;
    c.rect(Area::new(a.x + 3, a.y + a.h, a.w - 2, 4), [0, 0, 0, 90]);
    skin::board(c, a);
    skin::leather(c, Area::new(a.x + 8, a.y + 7, a.w - 16, 20));
    skin::text_mid(c, a.x + a.w / 2, a.y + 11, &cut(heading, (a.w - 30) / 2), 2, skin::GOLD);
    Area::new(a.x + 10, a.y + 32, a.w - 20, a.h - 40)
}
fn back(s: &mut Paper, b: &Book, a: Area) {
    let l = b.choices.lang();
    button(s, Area::new(a.x, a.y + a.h - 20, 92, 20), Some(Act::Back), &word(l, "back"), "ui.close", 1);
    if let Some(note) = b.note {
        s.canvas.text(a.x + 100, a.y + a.h - 13, &word(l, note), 1, skin::GOLD);
    }
}

fn title(s: &mut Paper, logo: &mut Logo, b: &Book) {
    let l = b.choices.lang();
    let (w, h) = (s.canvas.width as i32, s.canvas.height as i32);
    curtain(&mut s.canvas, w * 58 / 100);
    let name = word(l, "title");
    let left = (w / 22).max(16);
    let scale = (w * 46 / 100 / width(&name).max(1)).clamp(2, 6);
    let top = (h / 13).max(10);
    logo.draw(&mut s.canvas, left, top, &name, scale);
    let mut y = top + logo.high + 1;
    let tag = word(l, "tag");
    let room = (w * 2 / 5).max(200);
    for line in wrap(&tag, room) {
        s.canvas.edged(left + 2, y, &line, 1, skin::CREAM);
        y += 10;
    }

    let newest = b.slots.first();
    let mut list: Vec<(Act, &str, &str)> = Vec::new();
    if newest.is_some() {
        list.push((Act::Continue, "continue", "ui.play"));
    }
    list.push((Act::Go(Page::New), "new", "ui.work"));
    if newest.is_some() {
        list.push((Act::Go(Page::Load), "load", "room.Vault"));
    }
    list.extend([
        (Act::Go(Page::Help), "help", "ui.hint"),
        (Act::Go(Page::Options), "options", "room.Forge"),
        (Act::Quit, "quit", "door.Wood"),
    ]);
    let (wide, foot) = (208, 26);
    let n = list.len() as i32;
    let step = ((h - foot - y - 10) / n).clamp(23, 32);
    let mut at = (y + 8).max((h - foot - step * n + y) / 2);
    for (act, label, icon) in list {
        let a = Area::new(left, at, wide, (step - 4).min(27));
        button(s, a, Some(act), &word(l, label), icon, 2);
        if act == Act::Continue
            && let Some(slot) = newest
        {
            let c = &mut s.canvas;
            c.edged(a.x + a.w + 8, a.y + a.h / 2 - 9, &level_name(l, slot), 1, skin::GOLD);
            c.edged(a.x + a.w + 8, a.y + a.h / 2 + 2, &story_of(l, slot), 1, skin::SAND);
        }
        at += step;
    }
    let other = word(l, "other-language");
    button(s, Area::new(left, h - 22, width(&other) + 34, 16), Some(Act::Language), &other, "ui.town", 1);
    if let Some(note) = b.note {
        s.canvas.edged(left + 110, h - 18, &word(l, note), 1, skin::GOLD);
    }
}

fn level_name(l: Lang, slot: &Slot) -> String {
    if slot.level.is_empty() { word(l, "load") } else { word(l, &format!("level.{}", slot.level)) }
}
fn story_of(l: Lang, slot: &Slot) -> String {
    let age = match slot.age {
        0 => word(l, "just-now"),
        1..60 => format!("{} {}", slot.age, word(l, "minutes-ago")),
        60..2880 => format!("{} {}", (slot.age / 60).max(1), word(l, "hours-ago")),
        _ => format!("{} {}", slot.age / 1440, word(l, "days-ago")),
    };
    if slot.level.is_empty() { age } else { format!("{} · {} {} · {age}", clock(slot.seconds), word(l, "wave"), slot.wave) }
}

fn new_game(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    let a = board(s, 468, 262, &word(l, "choose"));
    let list = 176;
    let high = ((a.h - 30) / b.levels.len().max(1) as i32).clamp(22, 40);
    for (i, (key, rival)) in b.levels.iter().enumerate() {
        let plate = Area::new(a.x, a.y + i as i32 * high, list, high - 4);
        let lit = s.hit(plate, Some(Act::Level(i)), None, Tip::default());
        let state = if i == b.level {
            State::On
        } else if lit {
            State::Lit
        } else {
            State::Idle
        };
        let c = &mut s.canvas;
        skin::plate(c, plate, state);
        skin::put(c, plate.x + 5, plate.y + (plate.h - 20) / 2, if *rival { "ui.crown" } else { "ui.creatures" });
        let name = word(l, &format!("level.{key}"));
        let scale = if width(&name) * 2 <= list - 36 { 2 } else { 1 };
        let ink = if i == b.level || lit { skin::BRASS_LIGHT } else { skin::CREAM };
        skin::carved(c, plate.x + 31, plate.y + (plate.h - 7 * scale) / 2, &cut(&name, (list - 36) / scale), scale, ink);
    }

    let right = Area::new(a.x + list + 10, a.y, a.w - list - 10, a.h);
    let paper = Area::new(right.x, right.y, right.w, (right.h - 88).max(80));
    skin::parchment(&mut s.canvas, paper);
    skin::text_mid(&mut s.canvas, paper.x + paper.w / 2, paper.y + 6, &cut(&word(l, "survey"), paper.w - 16), 1, skin::SEPIA);
    b.sketch.draw(&mut s.canvas, Area::new(paper.x + 6, paper.y + 15, paper.w - 12, paper.h - 20));

    let mut y = paper.y + paper.h + 5;
    if let Some((key, rival)) = b.levels.get(b.level) {
        let lines = wrap(&word(l, &format!("level.{key}.about")), right.w);
        for line in lines.iter().take(3) {
            s.canvas.text(right.x, y, line, 1, skin::CREAM);
            y += 10;
        }
        let who = word(l, if *rival { "rival" } else { "no-rival" });
        s.canvas.text(right.x, y, &cut(&who, right.w), 1, if *rival { skin::BAD } else { skin::GOOD });
    }
    let y = a.y + a.h - 41;
    // The number of the land: click and type, or let chance choose.
    let field = Area::new(right.x, y, right.w - 118, 17);
    let lit = s.hit(field, Some(Act::Seed), None, Tip::default());
    skin::leather(&mut s.canvas, field);
    if lit {
        s.canvas.frame(field, skin::BRASS);
    }
    s.canvas.text(field.x + 5, field.y + 5, &cut(&word(l, "seed"), field.w - 66), 1, skin::SAND);
    skin::text_right(
        &mut s.canvas,
        field.x + field.w - 6,
        field.y + 5,
        &format!("{}{}", b.seed, if lit { "_" } else { "" }),
        1,
        skin::GOLD,
    );
    button(s, Area::new(right.x + right.w - 113, y, 113, 17), Some(Act::Another), &word(l, "another"), "ui.sell", 1);
    back(s, b, a);
    button(s, Area::new(a.x + a.w - 150, a.y + a.h - 21, 150, 22), Some(Act::Begin), &word(l, "begin"), "ui.work", 2);
}

fn saves(s: &mut Paper, b: &Book, write: bool) {
    let l = b.choices.lang();
    if b.from == Page::Pause {
        dim(&mut s.canvas);
    }
    let list: &[u8] = if write { &[1, 2, 3] } else { &[0, 9, 1, 2, 3] };
    let a = board(s, 380, 73 + 29 * list.len() as i32, &word(l, if write { "save" } else { "load" }));
    for (i, nr) in list.iter().enumerate() {
        let slot = b.slot(*nr);
        let act = if write { Act::Save(*nr) } else { Act::Load(*nr) };
        let row = Area::new(a.x, a.y + 2 + i as i32 * 29, a.w, 26);
        let can = write || slot.is_some();
        let lit = s.hit(row, can.then_some(act), None, Tip::default());
        let c = &mut s.canvas;
        skin::plate(
            c,
            row,
            if !can {
                State::Off
            } else if lit {
                State::Lit
            } else {
                State::Idle
            },
        );
        if slot.is_some() || !write {
            skin::put(c, row.x + 5, row.y + 3, if slot.is_some() { "room.Vault" } else { "ui.lock" });
        }
        let name = match nr {
            0 | 9 => word(l, &format!("slot.{nr}")),
            _ => format!("{} {nr}", word(l, "slot")),
        };
        let quiet = skin::shade(skin::SAND, -60);
        c.text(row.x + 31, row.y + 9, &name, 1, if can { skin::CREAM } else { quiet });
        let (x, room) = (row.x + 128, row.w - 134);
        if b.asked == Some(act) {
            c.text(x, row.y + 9, &word(l, "sure"), 1, skin::BAD);
        } else if let Some(slot) = slot {
            c.text(x, row.y + 4, &cut(&level_name(l, slot), room), 1, skin::GOLD);
            c.text(x, row.y + 15, &cut(&story_of(l, slot), room), 1, skin::SAND);
        } else {
            c.text(x, row.y + 9, &word(l, "empty"), 1, if can { skin::SAND } else { quiet });
        }
    }
    back(s, b, a);
}

fn options(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    if b.from == Page::Pause {
        dim(&mut s.canvas);
    }
    let a = board(s, 384, 250, &word(l, "options"));
    let half = a.w * 54 / 100;
    for (i, opt) in Opt::ALL.into_iter().enumerate() {
        let row = Area::new(a.x, a.y + i as i32 * 22, a.w, 20);
        let lit = s.hit(row, Some(Act::Turn(opt)), Some(Act::Nudge(opt, -1)), Tip::default());
        if lit {
            s.canvas.rect(row, [255, 200, 110, 34]);
        }
        let name = match opt {
            Opt::Language => "opt.language",
            Opt::Sound => "opt.sound",
            Opt::Music => "opt.music",
            Opt::Quality => "opt.quality",
            Opt::Hud => "opt.hud",
            Opt::Edge => "opt.edge",
            Opt::Full => "opt.full",
            Opt::Calm => "opt.calm",
        };
        let ink = if lit { skin::BRASS_LIGHT } else { skin::CREAM };
        skin::carved(&mut s.canvas, row.x + 6, row.y + 7, &cut(&word(l, name), half - 10), 1, ink);
        let field = Area::new(row.x + half, row.y + 2, row.w - half - 2, 16);
        let (now, most) = b.choices.of(opt);
        for (x, by) in [(field.x, -1), (field.x + field.w - 14, 1)] {
            let arrow = Area::new(x, field.y, 14, 16);
            let lit = s.hit(arrow, Some(Act::Nudge(opt, by)), None, Tip::default());
            skin::plate(&mut s.canvas, arrow, if lit { State::Lit } else { State::Idle });
            s.canvas.text(arrow.x + 5, arrow.y + 5, if by < 0 { "<" } else { ">" }, 1, skin::CREAM);
        }
        let inner = Area::new(field.x + 16, field.y, field.w - 32, 16);
        skin::leather(&mut s.canvas, inner);
        if most == 10 {
            let (step, left) = ((inner.w - 6) / 11, inner.x + 3);
            for k in 0..=most {
                // A place for silence, then ten bars that grow.
                let pip = Area::new(left + i32::from(k) * step, inner.y, step, 16);
                s.hit(pip, Some(Act::Set(opt, k)), None, Tip::default());
                let high = 3 + i32::from(k);
                let ink = match k {
                    0 => skin::BRASS_DARK,
                    _ if k <= now => skin::mix(skin::BRASS, skin::BRASS_LIGHT, i32::from(k), 10),
                    _ => [78, 54, 42, 255],
                };
                s.canvas.rect(Area::new(pip.x + 1, inner.y + 14 - high, step - 2, high), ink);
            }
        } else {
            let text = match opt {
                Opt::Language => word(l, if b.choices.danish { "Dansk" } else { "English" }),
                Opt::Quality => word(l, ["quality.0", "quality.1", "quality.2"][usize::from(now.min(2))]),
                Opt::Hud if now == 0 => word(l, "auto"),
                Opt::Hud => format!("x {now}"),
                _ => word(l, if now > 0 { "yes" } else { "no" }),
            };
            skin::text_mid(&mut s.canvas, inner.x + inner.w / 2, inner.y + 5, &cut(&text, inner.w - 4), 1, skin::GOLD);
        }
    }
    back(s, b, a);
}

fn help(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    if b.from == Page::Pause {
        dim(&mut s.canvas);
    }
    let a = board(s, 468, 264, &word(l, "help"));
    let left = Area::new(a.x, a.y, 262, a.h - 24);
    skin::parchment(&mut s.canvas, left);
    let mut y = left.y + 8;
    for (i, icon) in ["ui.work", "room.Den", "room.Gate", "ui.hand", "room.Cells", "ui.town"].into_iter().enumerate() {
        skin::put(&mut s.canvas, left.x + 6, y - 2, icon);
        let end = paragraph(&mut s.canvas, left.x + 32, y, &word(l, &format!("help.{}", i + 1)), left.w - 40, skin::SEPIA);
        y = (end + 2).max(y + 21);
    }
    let (x, room) = (left.x + left.w + 8, a.w - left.w - 8);
    let mut y = a.y + 2;
    let keys: [(&str, &str); 12] = [
        ("WASD", "key.move"),
        ("Q E", "key.turn"),
        ("key.wheel", "key.zoom"),
        ("key.right", "key.lay"),
        ("F1 F2 F3", "key.tools"),
        ("1 - 9", "key.pick"),
        ("key.space", "key.pause"),
        ("Tab", "key.town"),
        ("H G", "key.home"),
        ("P", "key.eyes"),
        ("F5 F9", "key.save"),
        ("F11", "opt.full"),
    ];
    for (key, what) in keys {
        s.canvas.text(x, y, &word(l, key), 1, skin::GOLD);
        let lines = wrap(&word(l, what), room - 62);
        for line in lines.iter().take(2) {
            s.canvas.text(x + 62, y, line, 1, skin::CREAM);
            y += 9;
        }
        y += 3;
    }
    back(s, b, a);
    s.canvas.text(a.x + 104, a.y + a.h - 13, &word(l, "help.7"), 1, skin::GOLD);
}

fn pause(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    dim(&mut s.canvas);
    let mut list: Vec<(Act, &str, &str)> = vec![(Act::Resume, "resume", "ui.play")];
    if b.keeps {
        list.extend([(Act::Go(Page::Save), "save", "room.Vault"), (Act::Go(Page::Load), "load", "ui.flag")]);
    }
    list.extend([
        (Act::Go(Page::Options), "options", "room.Forge"),
        (Act::Go(Page::Help), "help", "ui.hint"),
        (Act::GiveUp, "give-up", "status.Fear"),
        (Act::Leave, if b.keeps { "to-title" } else { "leave" }, "door.Wood"),
    ]);
    let a = board(s, 236, 50 + 27 * list.len() as i32, &word(l, "paused"));
    let step = ((a.h + 4) / list.len() as i32).min(27);
    for (i, (act, label, icon)) in list.into_iter().enumerate() {
        let label = sure(b, l, act, label);
        button(s, Area::new(a.x + 4, a.y + 2 + i as i32 * step, a.w - 8, step - 3), Some(act), &label, icon, 2);
    }
    if let Some(note) = b.note {
        let (x, y) = (a.x + a.w / 2, a.y + a.h + 20);
        s.canvas.edged_mid(x, y, &word(l, note), 1, skin::GOLD);
    }
}

fn result(s: &mut Paper, b: &Book) {
    let l = b.choices.lang();
    dim(&mut s.canvas);
    let whole = s.canvas.whole();
    let (w, h) = (396.min(whole.w - 12), 258.min(whole.h - 8));
    let a = Area::new((whole.w - w) / 2, (whole.h - h) / 2, w, h);
    s.canvas.rect(Area::new(a.x + 4, a.y + 4, a.w, a.h), [0, 0, 0, 110]);
    skin::parchment(&mut s.canvas, a);
    let r = &b.report;
    let c = &mut s.canvas;
    c.text(a.x + 12, a.y + 9, &word(l, "form"), 1, skin::shade(skin::SEPIA, 40));
    skin::text_right(c, a.x + a.w - 12, a.y + 9, &word(l, &format!("level.{}", r.level)), 1, skin::shade(skin::SEPIA, 40));
    c.rect(Area::new(a.x + 12, a.y + 19, a.w - 24, 1), skin::SEPIA);
    let head = word(l, if r.won { "won" } else { "lost" });
    let scale = if width(&head) * 3 <= a.w - 90 { 3 } else { 2 };
    c.text(a.x + 12, a.y + 28, &head, scale, if r.won { [44, 92, 36, 255] } else { skin::RUST });
    let y = paragraph(c, a.x + 12, a.y + 30 + 9 * scale, &word(l, if r.won { "won.note" } else { "lost.note" }), a.w - 96, skin::SEPIA);

    // The seal: green wax with the Ember, or red with a skull.
    let (sx, sy) = (a.x + a.w - 66, a.y + 26);
    let wax: ug_canvas::Ink = if r.won { [74, 128, 52, 255] } else { [172, 36, 26, 255] };
    for j in -25i32..=25 {
        for i in -25i32..=25 {
            let (d, wave) = (((i * i + j * j) as f32).sqrt(), ((j as f32).atan2(i as f32) * 9.0).sin());
            if d < 22.5 + wave * 1.6 {
                let light = if d > 18.0 {
                    -26
                } else if d > 16.5 {
                    34
                } else {
                    0
                } - (i + j) / 2;
                c.dot(sx + 25 + i, sy + 25 + j, skin::shade(wax, light));
            }
        }
    }
    skin::put(c, sx + 15, sy + 15, if r.won { "room.Core" } else { "room.Crypt" });

    // Two columns of figures.
    let top = (y + 10).max(a.y + 84);
    let half = (a.w - 36) / 2;
    let rows = r.rows.len().div_ceil(2);
    let step = ((a.y + a.h - 36 - top) / rows.max(1) as i32).clamp(11, 19);
    for (i, (key, value)) in r.rows.iter().enumerate() {
        let (column, row) = ((i / rows.max(1)) as i32, (i % rows.max(1)) as i32);
        let (x, y) = (a.x + 12 + column * (half + 12), top + row * step);
        let name = cut(&word(l, key), half - width(value) - 8);
        c.text(x, y, &name, 1, skin::SEPIA);
        skin::text_right(c, x + half, y, value, 1, skin::RUST);
        let mut dot = x + width(&name) + 4;
        while dot < x + half - width(value) - 4 {
            c.dot(dot, y + 6, [120, 84, 54, 255]);
            dot += 3;
        }
    }
    let list = [
        (Act::Again, "again", "ui.play"),
        (Act::Go(Page::New), "another", "ui.work"),
        (Act::Go(Page::Aside), "look", "spell.Reveal"),
        (Act::Leave, "leave", "door.Wood"),
    ]
    .map(|(act, label, icon)| (act, word(l, label), icon));
    // Each as wide as its words, and all together as wide as the paper.
    let spare = (a.w - 24 - 18 - list.iter().map(|b| width(&b.1)).sum::<i32>()) / 4;
    let mut x = a.x + 12;
    for (act, label, icon) in list {
        let wide = width(&label) + spare;
        button(s, Area::new(x, a.y + a.h - 30, wide, 22), Some(act), &label, icon, 1);
        x += wide + 6;
    }
}
