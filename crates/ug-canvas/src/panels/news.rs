//! What has happened: seals at the left edge, notes, the banner of a raid; the tasks; and the words beside the mouse.

use crate::{Area, LINE, Sheet, Tip, skin, width, wrap};

#[derive(Clone, Debug, PartialEq)]
pub struct Report<A> {
    pub icon: String,
    pub text: String,
    /// Shown with its words, not only its seal.
    pub open: bool,
    pub urgent: bool,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NewsList<A> {
    pub rows: Vec<Report<A>>,
}
const SEAL: i32 = 24;
const WORDS: i32 = 156;

impl<A: Clone> NewsList<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let open = |r: &Report<A>| if r.open { wrap(&r.text, WORDS) } else { Vec::new() };
        let wide = self.rows.iter().flat_map(|r| open(r).into_iter().map(|l| width(&l) + 12)).max().unwrap_or(0);
        s.begin(SEAL + wide, self.rows.len().max(1) as i32 * (SEAL + 2));
        for (i, r) in self.rows.iter().enumerate() {
            let y = i as i32 * (SEAL + 2);
            let lines = open(r);
            let words = if lines.is_empty() { 0 } else { lines.iter().map(|l| width(l)).max().unwrap_or(0) + 12 };
            let a = Area::new(0, y, SEAL + words, SEAL);
            let lit = s.hit(a, r.act.clone(), r.alt.clone(), r.tip.clone());
            let c = &mut s.canvas;
            if words > 0 {
                skin::parchment(c, Area::new(SEAL - 4, y + 1, words + 4, SEAL - 2));
                let first = y + if lines.len() > 1 { 3 } else { 9 };
                for (k, l) in lines.iter().take(2).enumerate() {
                    c.text(SEAL + 4, first + k as i32 * LINE, l, 1, if r.urgent { skin::RUST } else { skin::SEPIA });
                }
            }
            let seal = Area::new(0, y, SEAL, SEAL);
            skin::plate(c, seal, if lit { skin::State::Lit } else { skin::State::Idle });
            if r.urgent {
                c.frame(seal, [226, 64, 44, 255]);
                c.frame(Area::new(1, y + 1, SEAL - 2, SEAL - 2), [160, 40, 28, 255]);
            }
            skin::put(c, 2, y + 2, &r.icon);
        }
    }
}

/// A hint on parchment. A click takes it away.
#[derive(Clone, Debug, PartialEq)]
pub struct Note<A> {
    pub icon: String,
    pub text: String,
    pub act: Option<A>,
    pub tip: Tip,
}
impl<A: Clone> Note<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let lines = wrap(&self.text, 218);
        let (w, h) = (264, (lines.len() as i32 * LINE + 14).max(32));
        s.begin(w, h);
        let all = s.canvas.whole();
        let lit = s.hit(all, self.act.clone(), None, self.tip.clone());
        let c = &mut s.canvas;
        skin::parchment(c, all);
        skin::put(c, 6, (h - 20) / 2, &self.icon);
        for (i, l) in lines.iter().enumerate() {
            c.text(30, 8 + i as i32 * LINE, l, 1, skin::SEPIA);
        }
        skin::put_small(c, w - 14, 4, if lit { "ui.close" } else { "ui.done" });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banner {
    pub title: String,
    pub lines: Vec<String>,
    pub icon: String,
}
impl Banner {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let wide = self.lines.iter().map(|l| width(l)).max().unwrap_or(0).max(width(&self.title) * 3);
        let (w, h) = (wide + 116, 43 + self.lines.len() as i32 * LINE);
        s.begin(w, h);
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::board(c, all);
        c.rect(Area::new(3, 3, w - 6, h - 6), [120, 24, 14, 120]);
        let face = skin::twice(&crate::icon(&self.icon));
        c.picture(10, (h - 40) / 2, &face);
        c.picture(w - 50, (h - 40) / 2, &face);
        c.edged_mid(w / 2, 9, &self.title, 3, skin::BRASS_LIGHT);
        for (i, l) in self.lines.iter().enumerate() {
            skin::text_mid(c, w / 2, 39 + i as i32 * LINE, l, 1, skin::CREAM);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tasks {
    pub title: String,
    pub rows: Vec<(String, bool)>,
    /// For each row: how to do it.
    pub tips: Vec<Tip>,
}
impl Tasks {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let next = self.rows.iter().position(|r| !r.1);
        let wide = self.rows.iter().map(|r| width(&r.0) + 15).max().unwrap_or(0).max(width(&self.title));
        s.begin(wide + 16, 19 + self.rows.len() as i32 * 11);
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::parchment(c, all);
        c.text(8, 5, &self.title, 1, skin::RUST);
        for (i, (text, done)) in self.rows.iter().enumerate() {
            let y = 16 + i as i32 * 11;
            if next == Some(i) {
                c.rect(Area::new(5, y - 2, all.w - 10, 11), [255, 240, 190, 110]);
            }
            c.frame(Area::new(8, y - 1, 9, 9), skin::SEPIA);
            if *done {
                skin::put_small(c, 8, y - 2, "ui.done");
            }
            c.text(21, y, text, 1, if *done { [146, 116, 78, 255] } else { skin::SEPIA });
        }
        for (i, tip) in self.tips.iter().enumerate() {
            s.hit(Area::new(4, 14 + i as i32 * 11, all.w - 8, 11), None, None, tip.clone());
        }
    }
}

/// So wide that a card has room beside it on the smallest screen.
const GUIDE: i32 = 276;

/// What the tool in hand does, above the bar. The mouse goes through it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guide {
    pub icon: String,
    pub title: String,
    pub text: String,
    /// Why it will not work, in red.
    pub warn: String,
}
impl Guide {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let lines = wrap(&self.text, GUIDE);
        let warn = if self.warn.is_empty() { Vec::new() } else { wrap(&self.warn, GUIDE) };
        let wide = lines.iter().chain(&warn).map(|l| width(l)).max().unwrap_or(0).max(width(&self.title));
        let rows = 1 + (lines.len() + warn.len()) as i32;
        s.begin(wide + 42, (rows * LINE + 12).max(30));
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::board(c, all);
        skin::put(c, 8, (all.h - 20) / 2, &self.icon);
        skin::carved(c, 33, 7, &self.title, 1, skin::BRASS_LIGHT);
        let mut y = 7;
        for (line, ink) in lines.iter().map(|l| (l, skin::CREAM)).chain(warn.iter().map(|l| (l, skin::BAD))) {
            y += LINE;
            skin::carved(c, 33, y, line, 1, ink);
        }
    }
}

/// The words beside the mouse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bubble(pub Tip);
impl Bubble {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let t = &self.0;
        let room = 210;
        let title = wrap(&t.title, room);
        let (body, foot, warn) = (wrap(&t.body, room), wrap(&t.foot, room), wrap(&t.warn, room));
        let rows: Vec<(&String, crate::Ink)> = title
            .iter()
            .map(|l| (l, skin::BRASS_LIGHT))
            .chain(body.iter().map(|l| (l, skin::CREAM)))
            .chain(foot.iter().map(|l| (l, skin::GOLD)))
            .chain(warn.iter().map(|l| (l, skin::BAD)))
            .filter(|r| !r.0.is_empty())
            .collect();
        let wide = rows.iter().map(|r| width(r.0)).max().unwrap_or(0);
        s.begin(wide + 14, rows.len() as i32 * LINE + 11);
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::leather(c, all);
        c.frame(all, [14, 8, 7, 255]);
        c.frame(Area::new(1, 1, all.w - 2, all.h - 2), skin::BRASS);
        for (i, (line, ink)) in rows.iter().enumerate() {
            skin::carved(c, 7, 6 + i as i32 * LINE, line, 1, *ink);
        }
    }
}
