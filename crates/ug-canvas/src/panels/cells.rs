//! Tab with the prisoners: what becomes of each, how far it is, and how near he is to breaking out.

use super::Choice;
use crate::{Area, FAINT, Sheet, Tip, cut, skin, width};

#[derive(Clone, Debug, PartialEq)]
pub struct Prisoner<A> {
    pub icon: String,
    pub name: String,
    pub level: String,
    /// Thousandths: how far the fate has come, and his nerve.
    pub done: i32,
    pub nerve: i32,
    pub fates: Vec<Choice<A>>,
    pub find: Option<A>,
    pub tip: Tip,
    pub done_tip: Tip,
    pub nerve_tip: Tip,
    /// The one the player has clicked on.
    pub chosen: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Cells<A> {
    pub rule: String,
    pub rule_tip: Tip,
    pub rules: Vec<Choice<A>>,
    pub count: String,
    pub count_tip: Tip,
    pub prisoners: Vec<Prisoner<A>>,
    /// Said when there are none.
    pub empty: String,
    pub more: Option<Choice<A>>,
}
const ROW: i32 = 32;
const HEAD: i32 = 20;

impl<A: Clone> Cells<A> {
    fn across(w: i32) -> i32 {
        if w >= 400 { 2 } else { 1 }
    }
    pub(super) fn high(&self, w: i32) -> i32 {
        HEAD + 2 + ((self.prisoners.len() as i32 + Self::across(w) - 1) / Self::across(w)).max(1) * ROW
    }
    pub(super) fn draw(&self, s: &mut Sheet<A>, within: Area) {
        s.canvas.text(within.x + 2, within.y + 5, &self.rule, 1, skin::CREAM);
        let mut x = within.x + 6 + width(&self.rule);
        s.hit(Area::new(within.x, within.y, x - within.x, 16), None, None, self.rule_tip.clone());
        for r in &self.rules {
            let a = Area::new(x, within.y, width(&r.label) + 22, 16);
            let state = r.state(s, a);
            skin::plate(&mut s.canvas, a, state);
            skin::put_small(&mut s.canvas, a.x + 4, a.y + 3, &r.icon);
            skin::carved(&mut s.canvas, a.x + 16, a.y + 5, &r.label, 1, if r.on { skin::BRASS_LIGHT } else { skin::CREAM });
            x += a.w + 2;
        }
        let mut right = within.x + within.w - 2;
        if let Some(m) = &self.more {
            let a = Area::new(right - width(&m.label) - 10, within.y, width(&m.label) + 10, 16);
            let state = m.state(s, a);
            skin::plate(&mut s.canvas, a, state);
            s.canvas.text(a.x + 5, a.y + 5, &m.label, 1, skin::GOLD);
            right = a.x - 4;
        }
        if right - x > 30 {
            let text = cut(&self.count, right - x - 4);
            skin::text_right(&mut s.canvas, right, within.y + 5, &text, 1, skin::SAND);
            s.hit(Area::new(x, within.y, right - x, 16), None, None, self.count_tip.clone());
        }

        let top = within.y + HEAD;
        if self.prisoners.is_empty() {
            let a = Area::new(within.x, top, within.w, ROW);
            skin::leather(&mut s.canvas, a);
            for (i, line) in crate::wrap(&self.empty, a.w - 40).iter().take(2).enumerate() {
                s.canvas.text(a.x + 32, a.y + 7 + i as i32 * crate::LINE, line, 1, skin::SAND);
            }
            return skin::put(&mut s.canvas, a.x + 6, a.y + 6, "room.Cells");
        }
        let across = Self::across(within.w);
        let wide = within.w / across;
        for (i, p) in self.prisoners.iter().enumerate() {
            let i = i as i32;
            p.draw(s, Area::new(within.x + i % across * wide, top + i / across * ROW, wide - 2, ROW - 2));
        }
    }
}

impl<A: Clone> Prisoner<A> {
    fn draw(&self, s: &mut Sheet<A>, a: Area) {
        let lit = s.hit(a, self.find.clone(), None, self.tip.clone());
        let c = &mut s.canvas;
        skin::leather(c, a);
        if lit || self.chosen {
            c.frame(a, if self.chosen { skin::BRASS_LIGHT } else { skin::BRASS });
        }
        // His face behind bars.
        let cell = Area::new(a.x + 3, a.y + 4, 22, 22);
        c.rect(cell, [22, 16, 20, 255]);
        skin::put(c, cell.x + 1, cell.y + 1, &self.icon);
        for k in 0..4 {
            c.rect(Area::new(cell.x + 2 + k * 6, cell.y, 1, 22), [170, 176, 192, 255]);
        }
        c.frame(cell, [120, 126, 142, 255]);

        let fates = self.fates.len() as i32 * 25;
        let (x, long) = (a.x + 29, a.w - 32 - fates - 2);
        let level = width(&self.level);
        c.text(x, a.y + 3, &cut(&self.name, long - level - 4), 1, skin::CREAM);
        skin::text_right(c, x + long, a.y + 3, &self.level, 1, skin::GOLD);
        let done = Area::new(x + 12, a.y + 13, long - 12, 6);
        let chosen = self.fates.iter().find(|f| f.on);
        if let Some(f) = chosen {
            skin::put_small(c, x, a.y + 11, &f.icon);
        }
        skin::bar(c, done, self.done, chosen.map_or(FAINT, |f| f.price_ink));
        let nerve = Area::new(x + 12, a.y + 21, long - 12, 6);
        skin::put_small(c, x, a.y + 20, "ui.nerve");
        skin::bar(c, nerve, self.nerve, if self.nerve > 660 { skin::BAD } else { [214, 150, 60, 255] });
        s.hit(Area::new(x, done.y - 2, long, 9), None, None, self.done_tip.clone());
        s.hit(Area::new(x, nerve.y - 1, long, 9), None, None, self.nerve_tip.clone());
        for (k, f) in self.fates.iter().enumerate() {
            f.small(s, Area::new(a.x + a.w - fates + k as i32 * 25 - 1, a.y + 3, 24, 24));
        }
    }
}
