//! Each board has a canvas, an image and a sprite of its own. Where they lie, and when they are painted.

use crate::clicks::Do;
use crate::players::Players;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use ug_canvas::{Banner, Bar, Bubble, Card, Guide, NewsList, Note, Plot, Sheet, Tasks, Top, Town};

/// From the back to the front; the numbers are places in [`Panes::all`].
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Board {
    Top,
    Tasks,
    News,
    Plot,
    Bar,
    Town,
    Card,
    Note,
    Guide,
    /// The others at a shared table; alone there is none.
    Players,
    Banner,
    Tip,
}
pub(crate) const BOARDS: [Board; 12] = [
    Board::Top,
    Board::Tasks,
    Board::News,
    Board::Plot,
    Board::Bar,
    Board::Town,
    Board::Card,
    Board::Note,
    Board::Guide,
    Board::Players,
    Board::Banner,
    Board::Tip,
];
impl Board {
    /// The mouse goes through these.
    fn airy(self) -> bool {
        matches!(self, Board::Guide | Board::Banner | Board::Tip)
    }
}

#[derive(Clone, PartialEq)]
pub(crate) enum Model {
    Top(Top<Do>),
    Tasks(Tasks),
    News(NewsList<Do>),
    Plot(Plot<Do>),
    Bar(Bar<Do>),
    Town(Town<Do>),
    Card(Box<Card<Do>>),
    Note(Note<Do>),
    Guide(Guide),
    Players(Players),
    Banner(Banner),
    Tip(Bubble),
}
impl Model {
    fn draw(&self, s: &mut Sheet<Do>) {
        match self {
            Model::Top(m) => m.draw(s),
            Model::Tasks(m) => m.draw(s),
            Model::News(m) => m.draw(s),
            Model::Plot(m) => m.draw(s),
            Model::Bar(m) => m.draw(s),
            Model::Town(m) => m.draw(s),
            Model::Card(m) => m.draw(s),
            Model::Note(m) => m.draw(s),
            Model::Guide(m) => m.draw(s),
            Model::Players(m) => m.draw(s),
            Model::Banner(m) => m.draw(s),
            Model::Tip(m) => m.draw(s),
        }
    }
}

pub(crate) struct Pane {
    pub board: Board,
    entity: Entity,
    image: Handle<Image>,
    pub sheet: Sheet<Do>,
    /// `None` is hidden.
    model: Option<Model>,
    stale: bool,
    /// Size of the image as it is now.
    size: UVec2,
    /// Left upper corner, in dots of the HUD.
    pub at: IVec2,
}
impl Pane {
    pub fn seen(&self) -> bool {
        self.model.is_some()
    }
    pub fn set(&mut self, model: Option<Model>) {
        if self.model != model {
            if model.is_none() || self.model.is_none() {
                self.sheet.lit = None;
            }
            self.model = model;
            self.stale = true;
        }
    }
    pub fn light(&mut self, lit: Option<usize>) -> bool {
        let new = self.sheet.lit != lit;
        if new {
            self.sheet.lit = lit;
            self.stale = true;
        }
        new
    }
    fn wide(&self) -> i32 {
        if self.seen() { self.sheet.canvas.width as i32 } else { 0 }
    }
    fn high(&self) -> i32 {
        if self.seen() { self.sheet.canvas.height as i32 } else { 0 }
    }
    /// Paints it if it has to be, and says so.
    fn paint(&mut self) -> bool {
        let Some(model) = self.model.as_ref().filter(|_| self.stale) else { return false };
        model.draw(&mut self.sheet);
        self.stale = false;
        true
    }
}

#[derive(Resource, Default)]
pub(crate) struct Panes {
    /// Empty until [`hang`], then in the order of [`BOARDS`].
    pub all: Vec<Pane>,
    /// Dots of the screen for one of the HUD.
    pub dot: i32,
}
impl Panes {
    pub fn pane(&self, board: Board) -> Option<&Pane> {
        self.all.get(board as usize)
    }
    pub fn set(&mut self, board: Board, model: Option<Model>) {
        if let Some(pane) = self.all.get_mut(board as usize) {
            pane.set(model);
        }
    }
    pub fn dots(&self, mouse: Vec2) -> IVec2 {
        (mouse / self.dot.max(1) as f32).as_ivec2()
    }
    /// The board under the mouse, and its button there.
    pub fn at(&self, p: IVec2) -> Option<(usize, Option<usize>)> {
        self.all.iter().enumerate().rev().find_map(|(i, pane)| {
            let q = p - pane.at;
            let there = pane.seen() && !pane.board.airy() && pane.sheet.solid(q.x, q.y);
            there.then(|| (i, pane.sheet.at(q.x, q.y)))
        })
    }
    /// Lays them out on a screen of `w` by `h` dots.
    fn lay(&mut self, w: i32, h: i32, mouse: Option<IVec2>) {
        let size = |b: Board| self.pane(b).map_or((0, 0), |p| (p.wide(), p.high()));
        let (top, tasks, plot, bar, town, card) =
            (size(Board::Top), size(Board::Tasks), size(Board::Plot), size(Board::Bar), size(Board::Town), size(Board::Card));
        let (note, guide, banner, tip) = (size(Board::Note), size(Board::Guide), size(Board::Banner), size(Board::Tip));
        let players = size(Board::Players);
        let town_x = ((w - town.0) / 2).max(top.0 + 6).min(w - town.0 - 2);
        let card_x = w - card.0 - 2;
        let below = 2 + top.1.max(town.1) + 4;
        let card_y = if town_x + town.0 > card_x { below } else { 2 };
        let task_y = 2 + top.1 + 3;
        // Between the messages, the longest task and the card.
        let most = if card.0 > 0 { card_x } else { w } - note.0 - 2;
        let note_x = ((w - note.0) / 2).max(198).max(2 + tasks.0 + 4).min(most);
        for pane in &mut self.all {
            pane.at = match pane.board {
                Board::Top => IVec2::new(2, 2),
                Board::Tasks => IVec2::new(2, task_y),
                Board::News => IVec2::new(2, task_y + if tasks.1 > 0 { tasks.1 + 4 } else { 1 }),
                Board::Plot => IVec2::new(2, h - plot.1 - 2),
                Board::Bar => IVec2::new(2 + plot.0 + 2, h - bar.1 - 2),
                Board::Town => IVec2::new(town_x, 2),
                Board::Card => IVec2::new(card_x, card_y),
                Board::Note => IVec2::new(note_x.max(2), below),
                Board::Guide => IVec2::new(2 + plot.0 + 2, h - bar.1 - guide.1 - 5),
                // Bottom right, and above the toolbar and the words of the hand where they would meet on a small screen.
                Board::Players => {
                    let meets = |wide: i32| wide > 0 && 2 + plot.0 + 2 + wide > w - players.0 - 2;
                    let y = if meets(guide.0) {
                        h - bar.1 - guide.1 - players.1 - 8
                    } else if meets(bar.0) {
                        h - bar.1 - players.1 - 6
                    } else {
                        h - players.1 - 2
                    };
                    IVec2::new(w - players.0 - 2, y.max(2))
                }
                Board::Banner => IVec2::new((w - banner.0) / 2, (h / 4 + 14).max(below + note.1 + 4)),
                Board::Tip => {
                    let m = mouse.unwrap_or(IVec2::new(w / 2, h / 2));
                    let y = if m.y > h / 2 { m.y - tip.1 - 6 } else { m.y + 16 };
                    let y = y.min(h - tip.1 - 2).max(2);
                    // Beside the card and not on it: a click on the raid opens the card of a hero, and the tip still hangs there.
                    let beside = card.0 > 0 && m.x < card_x && y < card_y + card.1 && y + tip.1 > card_y;
                    let right = if beside { card_x } else { w };
                    IVec2::new((m.x + 8).min(right - tip.0 - 2).max(2), y)
                }
            };
        }
    }
}

/// Whole dots, so that letters stay sharp, and always room for 640 by 360 of them.
pub(crate) fn dot_of(size: UVec2, wanted: u8) -> i32 {
    let most = (size.x / 640).min(size.y / 360).max(1);
    let by_itself = match size.y {
        0..600 => 1,
        600..1250 => 2,
        1250..1800 => 3,
        _ => 4,
    };
    (if wanted == 0 { by_itself } else { u32::from(wanted) }).min(most) as i32
}

fn blank(size: UVec2, dots: Vec<u8>) -> Image {
    let size = Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 };
    // The canvas keeps the dots; a second copy of them is of no use.
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new(size, TextureDimension::D2, dots, TextureFormat::Rgba8UnormSrgb, usage);
    image.sampler = ImageSampler::nearest();
    image
}

pub(crate) fn hang(mut commands: Commands, mut panes: ResMut<Panes>, mut images: ResMut<Assets<Image>>) {
    panes.dot = 1;
    panes.all = BOARDS
        .into_iter()
        .map(|board| {
            let image = images.add(blank(UVec2::ONE, vec![0; 4]));
            let z = 10.0 + board as u8 as f32 * 0.1;
            let entity =
                commands.spawn((board, Sprite::from_image(image.clone()), Transform::from_xyz(0.0, 0.0, z), Visibility::Hidden)).id();
            Pane { board, entity, image, sheet: Sheet::default(), model: None, stale: false, size: UVec2::ONE, at: IVec2::ZERO }
        })
        .collect();
}

/// How the banner comes in: how far it still has to fall, and how solid it is.
#[derive(Clone, Copy)]
pub(crate) struct Entry {
    pub fall: i32,
    pub alpha: f32,
}

type Sprites<'w, 's> = Query<'w, 's, (&'static mut Transform, &'static mut Sprite, &'static mut Visibility), With<Board>>;

/// Paints what is stale and puts everything in its place.
pub(crate) fn hang_up(
    panes: &mut Panes,
    screen: UVec2,
    mouse: Option<Vec2>,
    entry: Entry,
    images: &mut Assets<Image>,
    sprites: &mut Sprites,
) {
    let dot = panes.dot.max(1);
    let mut painted = [false; BOARDS.len()];
    for (pane, new) in panes.all.iter_mut().zip(&mut painted) {
        *new = pane.paint();
    }
    let mouse = mouse.map(|m| panes.dots(m));
    panes.lay(screen.x as i32 / dot, screen.y as i32 / dot, mouse);
    for (pane, new) in panes.all.iter_mut().zip(painted) {
        let Ok((mut place, mut sprite, mut visible)) = sprites.get_mut(pane.entity) else { continue };
        visible.set_if_neq(if pane.seen() { Visibility::Visible } else { Visibility::Hidden });
        if !pane.seen() {
            continue;
        }
        let canvas = &pane.sheet.canvas;
        let size = UVec2::new(canvas.width as u32, canvas.height as u32);
        let wide = (size * dot as u32).as_vec2();
        if new {
            if size == pane.size
                && let Some(mut image) = images.get_mut(&pane.image)
            {
                image.data = Some(canvas.dots.clone());
            } else {
                let _ = images.insert(pane.image.id(), blank(size, canvas.dots.clone()));
                pane.size = size;
            }
        }
        if sprite.custom_size != Some(wide) {
            sprite.custom_size = Some(wide);
        }
        let mut corner = pane.at * dot;
        if pane.board == Board::Banner {
            corner.y -= entry.fall * dot;
            let colour = Color::srgba(1.0, 1.0, 1.0, entry.alpha);
            if sprite.color != colour {
                sprite.color = colour;
            }
        }
        // Sprites are held in the middle, and y goes up.
        let at = corner.as_vec2() + (wide - screen.as_vec2()) / 2.0;
        let to = Vec3::new(at.x, -at.y, place.translation.z);
        if place.translation != to {
            place.translation = to;
        }
    }
}
