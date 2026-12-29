//! The others at a shared table: one line each with the colour of their keeper, the name, how it goes, friend or foe, and the ping.
//! Only in a shared game. A click on the title folds the list away.

use crate::clicks::Do;
use ug_canvas::{Area, Ink, LINE, Sheet, Tip, skin, width};

/// The ping, in dim letters.
const DIM: Ink = [176, 166, 150, 255];
const PAD: i32 = 6;
const SWATCH: i32 = 6;
const GAP: i32 = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub colour: Ink,
    pub name: String,
    pub state: String,
    pub state_ink: Ink,
    pub stance: String,
    pub stance_ink: Ink,
    pub ping: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Players {
    pub title: String,
    pub rows: Vec<Row>,
    pub folded: bool,
}

impl Players {
    /// Painted anew only when it changes. The title is the button that folds it.
    pub fn draw(&self, s: &mut Sheet<Do>) {
        let shown: &[Row] = if self.folded { &[] } else { &self.rows };
        let name_w = shown.iter().map(|r| width(&r.name)).max().unwrap_or(0);
        let state_w = shown.iter().map(|r| width(&r.state)).max().unwrap_or(0);
        let stance_w = shown.iter().map(|r| width(&r.stance)).max().unwrap_or(0);
        let ping_w = shown.iter().map(|r| width(&r.ping)).max().unwrap_or(0);
        let inner = SWATCH + GAP + name_w + GAP + state_w + GAP + stance_w + GAP + ping_w;
        let wide = (2 * PAD + inner).max(width(&self.title) + 2 * PAD);
        let high = PAD + LINE + 3 + shown.len() as i32 * LINE + PAD;
        s.begin(wide, high);
        s.hit(Area::new(0, 0, wide, PAD + LINE + 3), Some(Do::Fold), None, Tip::default());
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::board(c, all);
        skin::carved(c, PAD, PAD, &self.title, 1, skin::BRASS_LIGHT);
        let (x_name, x_state) = (PAD + SWATCH + GAP, PAD + SWATCH + GAP + name_w + GAP);
        let x_stance = x_state + state_w + GAP;
        for (i, r) in shown.iter().enumerate() {
            let y = PAD + LINE + 3 + i as i32 * LINE;
            c.rect(Area::new(PAD, y + 1, SWATCH, SWATCH), r.colour);
            skin::carved(c, x_name, y, &r.name, 1, skin::CREAM);
            skin::carved(c, x_state, y, &r.state, 1, r.state_ink);
            skin::carved(c, x_stance, y, &r.stance, 1, r.stance_ink);
            skin::text_right(c, wide - PAD, y, &r.ping, 1, DIM);
        }
    }
}
