//! Left below: the map, the plain tools beside it and the speed under it.

use super::Choice;
use crate::{Area, Picture, Sheet, Tip, skin};

#[derive(Clone, Debug, PartialEq)]
pub struct Plot<A> {
    /// At most [`Plot::SIDE`] dots each way.
    pub picture: Picture,
    pub act: Option<A>,
    pub tip: Tip,
    pub tools: Vec<Choice<A>>,
    pub speeds: Vec<Choice<A>>,
}
impl<A: Clone> Plot<A> {
    pub const SIDE: i32 = 96;
    /// Where the map lies on the panel. The first hit is this area.
    pub const MAP: Area = Area::new(6, 6, Self::SIDE, Self::SIDE);

    pub fn draw(&self, s: &mut Sheet<A>) {
        let side = Self::SIDE;
        s.begin(side + 12 + 28, side + 12 + 18);
        let all = s.canvas.whole();
        skin::board(&mut s.canvas, all);
        s.hit(Self::MAP, self.act.clone(), None, self.tip.clone());
        let c = &mut s.canvas;
        c.rect(Area::new(5, 5, side + 2, side + 2), [10, 8, 12, 255]);
        c.picture(6 + (side - self.picture.wide as i32) / 2, 6 + (side - self.picture.high as i32) / 2, &self.picture);
        for (i, t) in self.tools.iter().enumerate() {
            t.small(s, Area::new(side + 9, 5 + i as i32 * 25, 24, 24));
        }
        for (i, t) in self.speeds.iter().enumerate() {
            t.small(s, Area::new(6 + i as i32 * 20, side + 9, 18, 16));
        }
    }
}
