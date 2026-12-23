//! Tab with all kinds: how many there are, what they do, and who is not wanted at the gate.

use crate::{Area, Sheet, Tip, cut, skin, width};

#[derive(Clone, Debug, PartialEq)]
pub struct Kind<A> {
    pub icon: String,
    pub name: String,
    pub count: u32,
    /// At work, fighting, resting, idle.
    pub doing: [u32; 4],
    /// `None` where it makes no sense, as with workers.
    pub refused: Option<bool>,
    pub find: Option<A>,
    /// Right click on the row. Turning a kind away is only on the small gate, where nobody clicks by mistake.
    pub grab: Option<A>,
    pub refuse: Option<A>,
    pub tip: Tip,
    pub refuse_tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd<A> {
    pub kinds: Vec<Kind<A>>,
}
const CELL: (i32, i32) = (121, 25);

impl<A: Clone> Crowd<A> {
    fn across(w: i32) -> i32 {
        (w / CELL.0).max(1)
    }
    pub(super) fn high(&self, w: i32) -> i32 {
        (self.kinds.len() as i32 + Self::across(w) - 1) / Self::across(w) * CELL.1
    }
    pub(super) fn draw(&self, s: &mut Sheet<A>, within: Area) {
        let across = Self::across(within.w);
        let wide = within.w / across;
        for (i, k) in self.kinds.iter().enumerate() {
            let i = i as i32;
            let a = Area::new(within.x + i % across * wide, within.y + i / across * CELL.1, wide - 2, CELL.1 - 2);
            let lit = s.hit(a, k.find.clone(), k.grab.clone(), k.tip.clone());
            let c = &mut s.canvas;
            let there = k.count > 0;
            if there {
                skin::plate(c, a, if lit { skin::State::Lit } else { skin::State::Idle });
            } else {
                skin::leather(c, a);
            }
            let icon = crate::icon(&k.icon);
            if there {
                c.picture(a.x + 2, a.y + 1, &icon);
            } else {
                c.picture(a.x + 2, a.y + 1, &skin::grey(&icon));
            }
            let gate = if k.refused.is_some() { 14 } else { 2 };
            let count = if there { k.count.to_string() } else { String::new() };
            let room = a.w - 27 - gate;
            c.text(a.x + 25, a.y + 4, &cut(&k.name, room), 1, if there { skin::CREAM } else { skin::SAND });
            c.edged_right(a.x + 23, a.y + 14, &count, 1, skin::BRASS_LIGHT);
            let mut x = a.x + 25;
            for (n, sign) in k.doing.iter().zip(["ui.work", "ui.fight", "ui.rest", "ui.bored"]) {
                if *n > 0 {
                    let text = n.to_string();
                    skin::put_small(c, x, a.y + 12, sign);
                    c.text(x + 11, a.y + 14, &text, 1, skin::CREAM);
                    x += 14 + width(&text);
                }
            }
            if let Some(refused) = k.refused {
                let g = Area::new(a.x + a.w - 14, a.y + 3, 12, 12);
                let lit = s.hit(g, k.refuse.clone(), None, k.refuse_tip.clone());
                let c = &mut s.canvas;
                skin::put_small(c, g.x + 1, g.y + 1, if refused { "ui.close" } else { "room.Gate" });
                if lit {
                    c.frame(g, skin::BRASS_LIGHT);
                }
            }
        }
    }
}
