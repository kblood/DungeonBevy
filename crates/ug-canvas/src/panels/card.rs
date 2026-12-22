//! Right: one creature, who it is, how it feels and why.

use super::Choice;
use crate::{Area, Ink, LINE, Sheet, Tip, cut, icon, skin, width, wrap};

/// A reason for its mood, or an attack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub icon: String,
    pub text: String,
    pub right: String,
    pub ink: Ink,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub icon: String,
    pub share: i32,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Card<A> {
    pub icon: String,
    pub name: String,
    /// Kind, and what side it is on.
    pub kind: String,
    pub level: String,
    /// Experience in thousandths of the next level.
    pub growth: i32,
    pub level_tip: Tip,
    pub kind_tip: Tip,
    pub enemy: bool,
    pub health: i32,
    pub health_text: String,
    pub statuses: Vec<(String, Tip)>,
    pub doing: String,
    /// Icon, word and share in thousandths.
    pub mood: Option<(String, String, i32)>,
    pub mood_tip: Tip,
    pub reasons: Vec<Line>,
    pub needs: Vec<Need>,
    /// Something to be said in red.
    pub warn: String,
    pub attacks_title: String,
    pub attacks: Vec<Line>,
    pub buttons: Vec<Choice<A>>,
    pub close: Option<Choice<A>>,
}
const WIDE: i32 = 172;

impl<A: Clone> Card<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let doing = wrap(&self.doing, WIDE - 20);
        let warn = if self.warn.is_empty() { Vec::new() } else { wrap(&self.warn, WIDE - 20) };
        let mood = if self.mood.is_some() { 23 + self.reasons.len() as i32 * LINE + if self.needs.is_empty() { 0 } else { 14 } } else { 0 };
        let attacks = if self.attacks.is_empty() { 0 } else { 13 + self.attacks.len() as i32 * 12 };
        let statuses = if self.statuses.is_empty() { 0 } else { 13 };
        let buttons = if self.buttons.is_empty() { 0 } else { 28 };
        let high = 54 + statuses + doing.len() as i32 * LINE + 6 + warn.len() as i32 * LINE + mood + attacks + buttons + 8;
        s.begin(WIDE, high);
        let all = s.canvas.whole();
        skin::board(&mut s.canvas, all);

        // Face, name, kind, level.
        let c = &mut s.canvas;
        let frame = Area::new(7, 7, 44, 44);
        skin::leather(c, frame);
        c.frame(frame, if self.enemy { [214, 70, 48, 255] } else { skin::BRASS });
        c.picture(9, 9, &skin::twice(&icon(&self.icon)));
        s.hit(frame, None, None, self.kind_tip.clone());
        let shut = if self.close.is_some() { 14 } else { 0 };
        let name = wrap(&self.name, WIDE - 62 - shut);
        let c = &mut s.canvas;
        for (i, line) in name.iter().take(2).enumerate() {
            skin::carved(c, 55, 8 + i as i32 * LINE, line, 1, skin::BRASS_LIGHT);
        }
        let y = 8 + name.len().min(2) as i32 * LINE;
        let ink = if self.enemy { skin::BAD } else { skin::SAND };
        // A long name takes a line more, then the level goes beside the kind.
        let level = width(&self.level) + 4;
        let (below, long) = if name.len() > 1 { (y, 0) } else { (y + LINE, WIDE - 62 - level) };
        c.text(55, y, &cut(&self.kind, WIDE - 62 - if name.len() > 1 { level } else { 0 }), 1, ink);
        if name.len() > 1 {
            skin::text_right(c, WIDE - 7, y, &self.level, 1, skin::GOLD);
        } else {
            c.text(55, below, &self.level, 1, skin::GOLD);
        }
        if self.growth >= 0 {
            let grow = if long > 0 { Area::new(55 + level, below + 1, long, 5) } else { Area::new(55, y + 10, WIDE - 62, 4) };
            skin::bar(c, grow, self.growth, skin::BRASS);
        }
        s.hit(Area::new(55, below - 1, WIDE - 62, 11), None, None, self.level_tip.clone());
        let c = &mut s.canvas;
        let bar = Area::new(55, 43, WIDE - 62, 8);
        let ink = if self.health > 600 {
            [104, 190, 76, 255]
        } else if self.health > 300 {
            [226, 168, 52, 255]
        } else {
            [222, 66, 48, 255]
        };
        skin::bar(c, bar, self.health, ink);
        if name.len() < 2 {
            c.edged_right(bar.x + bar.w - 2, bar.y, &self.health_text, 1, skin::CREAM);
        }
        if let Some(b) = &self.close {
            b.small(s, Area::new(WIDE - 19, 6, 13, 13));
        }

        let mut y = 54;
        for (i, (sign, tip)) in self.statuses.iter().take(12).enumerate() {
            let x = 8 + i as i32 * 13;
            skin::put_small(&mut s.canvas, x, y, sign);
            s.hit(Area::new(x, y, 12, 11), None, None, tip.clone());
        }
        y += statuses;
        let c = &mut s.canvas;
        for line in &doing {
            c.text(9, y + 1, line, 1, skin::CREAM);
            y += LINE;
        }
        for line in &warn {
            c.text(9, y + 1, line, 1, skin::BAD);
            y += LINE;
        }
        y += 6;

        if let Some((face, word, share)) = &self.mood {
            c.rect(Area::new(8, y - 3, WIDE - 16, 1), skin::BRASS_DARK);
            skin::put(c, 7, y - 1, face);
            c.text(30, y, word, 1, skin::CREAM);
            let ink = match *share {
                0..250 => skin::BAD,
                250..500 => [236, 160, 62, 255],
                _ => skin::GOOD,
            };
            skin::bar(c, Area::new(30, y + 10, WIDE - 40, 7), *share, ink);
            s.hit(Area::new(7, y - 1, WIDE - 14, 20), None, None, self.mood_tip.clone());
            y += 21;
            for r in &self.reasons {
                let c = &mut s.canvas;
                c.text(12, y, &cut(&r.text, WIDE - 26 - width(&r.right)), 1, skin::SAND);
                skin::text_right(c, WIDE - 9, y, &r.right, 1, r.ink);
                y += LINE;
            }
            if !self.needs.is_empty() {
                let wide = (WIDE - 16) / self.needs.len() as i32;
                for (i, n) in self.needs.iter().enumerate() {
                    let x = 8 + i as i32 * wide;
                    skin::put_small(&mut s.canvas, x, y, &n.icon);
                    let ink = if n.share > 700 { skin::BAD } else { [214, 150, 60, 255] };
                    skin::bar(&mut s.canvas, Area::new(x + 12, y + 2, wide - 17, 6), n.share, ink);
                    s.hit(Area::new(x, y, wide, 11), None, None, n.tip.clone());
                }
                y += 14;
            }
            y += 2;
        }

        if !self.attacks.is_empty() {
            let c = &mut s.canvas;
            c.rect(Area::new(8, y - 3, WIDE - 16, 1), skin::BRASS_DARK);
            c.text(9, y, &self.attacks_title, 1, skin::SAND);
            y += 11;
            for a in &self.attacks {
                let c = &mut s.canvas;
                skin::put_small(c, 8, y - 1, &a.icon);
                c.text(21, y, &cut(&a.text, WIDE - 34 - width(&a.right)), 1, a.ink);
                skin::text_right(c, WIDE - 9, y, &a.right, 1, skin::GOLD);
                s.hit(Area::new(7, y - 2, WIDE - 14, 12), None, None, a.tip.clone());
                y += 12;
            }
            y += 2;
        }
        for (i, b) in self.buttons.iter().enumerate() {
            b.small(s, Area::new(8 + i as i32 * 28, y - 1, 26, 26));
        }
    }
}
