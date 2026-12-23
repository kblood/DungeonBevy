//! Above: gold, mana, creatures, payday; and the notice from the town, which is what this game is about.

use crate::{Area, Ink, Sheet, Tip, skin, width};

#[derive(Clone, Debug, PartialEq)]
pub struct Gauge<A> {
    pub icon: String,
    pub text: String,
    /// Thousandths; `None` has no bar.
    pub share: Option<i32>,
    pub ink: Ink,
    /// Something is wrong with it.
    pub warn: bool,
    /// Only for a small number: the bar and the sheet of the town share 640 dots.
    pub slim: bool,
    pub act: Option<A>,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Top<A> {
    pub gauges: Vec<Gauge<A>>,
}
impl<A: Clone> Top<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        // Wide enough for one digit more, so that it does not shiver when numbers grow.
        let wide = |g: &Gauge<A>| if g.slim { (width(&g.text) + 28).max(41) } else { ((width(&g.text) + 39) / 6 * 6).max(60) };
        s.begin(self.gauges.iter().map(wide).sum::<i32>() + 8, 28);
        let all = s.canvas.whole();
        skin::board(&mut s.canvas, all);
        let mut x = 5;
        for g in &self.gauges {
            let a = Area::new(x, 4, wide(g) - 2, 20);
            let lit = s.hit(a, g.act.clone(), None, g.tip.clone());
            let c = &mut s.canvas;
            skin::leather(c, a);
            if lit || g.warn {
                c.frame(a, if g.warn { skin::BAD } else { skin::BRASS });
            }
            skin::put(c, a.x, a.y, &g.icon);
            let ink = if g.warn { skin::BAD } else { skin::CREAM };
            if let Some(share) = g.share {
                skin::carved(c, a.x + 22, a.y + 3, &g.text, 1, ink);
                skin::bar(c, Area::new(a.x + 22, a.y + 13, a.w - 26, 5), share, g.ink);
            } else {
                skin::carved(c, a.x + 22, a.y + 7, &g.text, 1, ink);
            }
            x += wide(g);
        }
    }
}

/// A sheet of parchment nailed to the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Town<A> {
    pub knows: String,
    /// Thousandths.
    pub knowledge: i32,
    pub wave: String,
    /// It is about to happen, or happening.
    pub soon: bool,
    pub bounty: String,
    pub bounty_share: i32,
    pub act: Option<A>,
    /// Of the line about the raid.
    pub wave_act: Option<A>,
    pub on: bool,
    pub knows_tip: Tip,
    pub wave_tip: Tip,
    pub bounty_tip: Tip,
}
impl<A: Clone> Town<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let (first, second) = (width(&self.knows) + 46, width(&self.wave) + 44 + width(&self.bounty) + 24 + 46);
        let (w, h) = ((first.max(second).max(230) + 3) / 4 * 4, 46);
        s.begin(w, h);
        let all = s.canvas.whole();
        skin::parchment(&mut s.canvas, all);
        for x in [4, w - 7] {
            s.canvas.rect(Area::new(x, 3, 3, 3), skin::BRASS_DARK);
            s.canvas.dot(x, 3, skin::BRASS_LIGHT);
        }
        let a = Area::new(3, 2, w - 6, 22);
        let lit = s.hit(a, self.act.clone(), None, self.knows_tip.clone());
        let c = &mut s.canvas;
        if lit || self.on {
            c.rect(a, [255, 240, 190, 90]);
        }
        skin::put(c, 8, 2, "ui.town");
        c.text(31, 5, &self.knows, 1, skin::SEPIA);
        // Twice, a dot apart: bold.
        c.text(32, 5, &self.knows, 1, skin::SEPIA);
        skin::bar(c, Area::new(31, 15, w - 42, 6), self.knowledge, [210, 78, 40, 255]);

        let wave = Area::new(3, 25, width(&self.wave) + 30, 19);
        let lit = s.hit(wave, self.wave_act.clone(), None, self.wave_tip.clone());
        let c = &mut s.canvas;
        if lit && self.wave_act.is_some() {
            c.rect(wave, [255, 240, 190, 90]);
        }
        skin::put(c, 8, 24, "ui.wave");
        let ink = if self.soon { skin::RUST } else { skin::SEPIA };
        c.text(31, 31, &self.wave, 1, ink);
        c.text(32, 31, &self.wave, 1, ink);

        let long = width(&self.bounty) + 24 + 46;
        let x = w - long - 4;
        s.hit(Area::new(x, 25, long, 19), None, None, self.bounty_tip.clone());
        let c = &mut s.canvas;
        skin::put(c, x, 24, "ui.bounty");
        c.text(x + 22, 31, &self.bounty, 1, skin::SEPIA);
        for k in 0..5 {
            // Five coins, one for each two hundred of a thousand.
            let on = self.bounty_share > k * 200 + 40;
            let (cx, cy) = (x + 26 + width(&self.bounty) + k * 8, 31);
            c.rect(Area::new(cx + 1, cy, 5, 7), if on { [150, 92, 20, 255] } else { [150, 118, 78, 255] });
            c.rect(Area::new(cx, cy + 1, 7, 5), if on { [150, 92, 20, 255] } else { [150, 118, 78, 255] });
            c.rect(Area::new(cx + 1, cy + 1, 5, 5), if on { [240, 178, 50, 255] } else { [196, 166, 118, 255] });
        }
    }
}
