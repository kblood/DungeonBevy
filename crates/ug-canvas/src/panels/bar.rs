//! Below: tabs, and what the open one has to offer.

use super::{Cells, Choice, Crowd};
use crate::{Area, FAINT, Sheet, cut, skin, width};

const BUTTON: (i32, i32) = (29, 38);
const TAB: i32 = 17;

#[derive(Clone, Debug, PartialEq)]
pub struct Bar<A> {
    pub tabs: Vec<Choice<A>>,
    pub buttons: Vec<Choice<A>>,
    /// What the study works on, with its share in thousandths.
    pub study: Option<(String, i32)>,
    pub crowd: Option<Crowd<A>>,
    pub cells: Option<Cells<A>>,
    /// Dots there are for it.
    pub room: i32,
}

impl<A: Clone> Bar<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let w = self.room.min(502);
        let inner = match (&self.crowd, &self.cells) {
            (Some(c), _) => c.high(w - 12),
            (_, Some(c)) => c.high(w - 12),
            _ => BUTTON.1,
        };
        let h = TAB + inner + 12;
        s.begin(w, h);
        skin::board(&mut s.canvas, Area::new(0, TAB - 1, w, h - TAB + 1));

        let mut x = 6;
        for t in &self.tabs {
            let wide = width(&t.label) + if t.price.is_empty() { 24 } else { 28 + width(&t.price) };
            let a = Area::new(x, if t.on { 0 } else { 2 }, wide, if t.on { TAB + 2 } else { TAB - 2 });
            let state = t.state(s, a);
            let c = &mut s.canvas;
            skin::plate(c, a, state);
            skin::put_small(c, a.x + 5, a.y + 3, &t.icon);
            let ink = if t.on { skin::BRASS_LIGHT } else { skin::CREAM };
            skin::carved(c, a.x + 18, a.y + 5, &t.label, 1, ink);
            if !t.price.is_empty() {
                // A small brass seal with a number: prisoners waiting for a decision.
                let n = width(&t.price) + 6;
                c.rect(Area::new(a.x + a.w - n + 2, a.y - 1, n, 9), skin::RUST);
                c.text(a.x + a.w - n + 5, a.y, &t.price, 1, skin::CREAM);
            }
            x += wide + 2;
        }
        if let Some((what, share)) = &self.study {
            let a = Area::new(x + 6, 3, w - x - 10, 13);
            if a.w > 50 {
                let c = &mut s.canvas;
                skin::leather(c, a);
                skin::put_small(c, a.x + 2, a.y + 1, "room.Study");
                let text = cut(what, a.w - 18);
                c.text(a.x + 14, a.y + 2, &text, 1, skin::SAND);
                if *share > 0 {
                    c.rect(Area::new(a.x + 14, a.y + 11, (a.w - 17) * (*share).clamp(0, 1000) / 1000, 1), skin::BRASS_LIGHT);
                }
                s.hit(a, None, None, crate::Tip::new("", what.clone()));
            }
        }

        let within = Area::new(6, TAB + 5, w - 12, inner);
        if let Some(c) = &self.crowd {
            return c.draw(s, within);
        }
        if let Some(c) = &self.cells {
            return c.draw(s, within);
        }
        skin::leather(&mut s.canvas, Area::new(within.x - 1, within.y - 1, within.w + 2, within.h + 2));
        let step = ((within.w - 2) / self.buttons.len().max(1) as i32).clamp(BUTTON.0, BUTTON.0 + 9);
        for (i, b) in self.buttons.iter().enumerate() {
            button(b, s, Area::new(within.x + 1 + i as i32 * step, within.y, BUTTON.0, BUTTON.1));
        }
    }
}

fn button<A: Clone>(b: &Choice<A>, s: &mut Sheet<A>, a: Area) {
    let state = b.state(s, a);
    let c = &mut s.canvas;
    skin::plate(c, a, state);
    let icon = crate::icon(&b.icon);
    let (x, y) = (a.x + (a.w - 20) / 2, a.y + 6);
    if b.unknown.is_some() || b.off {
        c.picture(x, y, &skin::grey(&icon));
    } else {
        c.picture(x, y, &icon);
    }
    if !b.key.is_empty() {
        c.edged(a.x + 3, a.y + 3, &b.key, 1, if state == skin::State::Off { FAINT } else { skin::CREAM });
    }
    let foot = a.y + a.h - 10;
    if let Some(share) = b.unknown {
        if b.topic {
            skin::put_small(c, a.x + a.w - 12, a.y + 3, "room.Study");
        }
        skin::bar(c, Area::new(a.x + 4, foot + 1, a.w - 8, 5), share, if b.topic { skin::BRASS_LIGHT } else { skin::BRASS });
    } else {
        skin::text_mid(c, a.x + a.w / 2, foot, &b.price, 1, if b.off { skin::BAD } else { b.price_ink });
    }
    if b.calls {
        c.frame(Area::new(a.x - 1, a.y - 1, a.w + 2, a.h + 2), [255, 176, 64, 255]);
        c.frame(a, [255, 236, 170, 255]);
        c.frame(Area::new(a.x + 1, a.y + 1, a.w - 2, a.h - 2), [255, 176, 64, 255]);
    }
}
