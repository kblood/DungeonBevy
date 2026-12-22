//! Drawing panels and letters into a picture on the CPU, for HUD and menus. `canvas.rs` comes from our OpenCityBevy.
//!
//! Owner: lane `hud`. Read by `menu`.

#![forbid(unsafe_code)]

mod canvas;

pub use canvas::*;

/// A small picture; `dots` is RGBA from the top left. What is see-through shows the panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub dots: Vec<u8>,
}
