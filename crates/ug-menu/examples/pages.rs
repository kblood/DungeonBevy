//! Draws every page of the menu into picture files, without a window: `pages <folder>`.
#![allow(dead_code)]

#[path = "../src/book.rs"]
mod book;
#[path = "../src/logo.rs"]
mod logo;
#[path = "../src/pages.rs"]
mod pages;
#[path = "../src/sketch.rs"]
mod sketch;
#[path = "../src/words.rs"]
mod words;

use book::{Act, Book, Name, Page, Report, Slot};
use std::path::Path;
use ug_canvas::Sheet;

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "test-results/pages".into());
    std::fs::create_dir_all(&folder).expect("a folder to write to");
    let (rules, _) = ug_rules::load(Path::new("assets"));
    let levels: Vec<(String, bool)> = ug_level::levels().iter().map(|l| (l.key.to_owned(), l.rival)).collect();
    let slot = |nr, level: &str, seconds, wave, age| Slot { nr, level: level.into(), seconds, wave, age };
    let slots = vec![slot(9, "meadow", 1475, 5, 3), slot(0, "neighbours", 4210, 11, 200), slot(2, "arena", 61, 0, 9000)];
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
    let shots: [(&str, Page, bool, i32, i32); 20] = [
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
