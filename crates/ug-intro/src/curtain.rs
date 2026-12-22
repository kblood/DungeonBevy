//! What lies flat over the film: bars, lines, the dark, and the name of the game, which stays when all else goes.

use crate::{Reel, Stage, film, sets::smooth};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use ug_canvas::{Canvas, LINE, skin, width};
use ug_menu::{Logo, dot_of, logo_place};
use ug_text::{Lang, text};
use ug_view::{Options, Screen};

/// The name of the game comes up while the squire runs.
const NAME: f32 = 57.0;
/// What a wide picture is high of its width.
const WIDE: f32 = 1.0 / 2.39;

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Sheet {
    Above,
    Below,
    Line,
    Hint,
    Dark,
    Name,
}

pub(crate) fn hang(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    for (sheet, z) in [(Sheet::Above, 30.0), (Sheet::Below, 30.0), (Sheet::Line, 31.0), (Sheet::Hint, 31.0), (Sheet::Dark, 32.0), (Sheet::Name, 33.0)] {
        let mut sprite = Sprite { color: Color::BLACK, ..default() };
        if matches!(sheet, Sheet::Line | Sheet::Hint | Sheet::Name) {
            sprite = Sprite { image: images.add(picture(Canvas::new(1, 1))), ..default() };
        }
        commands.spawn((sprite, Transform::from_xyz(0.0, 0.0, z), Visibility::Hidden, sheet));
    }
}
fn picture(c: Canvas) -> Image {
    let size = Extent3d { width: c.width as u32, height: c.height as u32, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD;
    let mut image = Image::new(size, TextureDimension::D2, c.dots, TextureFormat::Rgba8UnormSrgb, usage);
    image.sampler = ImageSampler::nearest();
    image
}

/// What is painted at the moment: line, size of the screen in dots, a dot, language.
type Painted = (Option<&'static str>, i32, i32, u32, bool);

pub(crate) fn draw(
    reel: Res<Reel>,
    screen: Res<Screen>,
    options: Res<Options>,
    mut images: ResMut<Assets<Image>>,
    mut sheets: Query<(&Sheet, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut painted: Local<Option<Painted>>,
    mut logo: Local<Logo>,
) {
    let (dark, rolls) = reel.dark();
    let off = reel.stage == Stage::Off;
    if off && painted.is_none() {
        return;
    }
    let lang = if options.danish { Lang::Danish } else { Lang::English };
    let dot = dot_of(screen.size, options.hud);
    let (w, h) = (screen.size.x.div_ceil(dot).max(1) as i32, screen.size.y.div_ceil(dot).max(1) as i32);
    let t = reel.t;
    let line = film::LINES.iter().find(|(_, from, to)| *from <= t && t < *to);
    let now: Painted = (line.map(|l| l.0), w, h, dot, options.danish);
    let anew = |old: &Option<Painted>, line: bool| old.is_none_or(|o| (o.1, o.2, o.3, o.4) != (w, h, dot, now.4) || line && o.0 != now.0);
    let size = screen.size.as_vec2();
    // At least so high that a line has room.
    let bar = ((size.y - size.x * WIDE) / 2.0).clamp(26.0 * dot as f32, size.y * 0.3).round();
    let show = matches!(reel.stage, Stage::Rolling(_));
    let name = match reel.stage {
        Stage::Rolling(None) => smooth((t - NAME) / 0.9),
        Stage::Rolling(Some(_)) if t < NAME + 0.9 => 0.0,
        // The start screen paints its own in the same place.
        _ => f32::from(t >= NAME + 0.9 && !off),
    };
    for (sheet, mut sprite, mut at, mut seen) in &mut sheets {
        let mut alpha = 1.0;
        let mut on = !off;
        match sheet {
            Sheet::Above | Sheet::Below => {
                on &= show;
                sprite.custom_size = Some(Vec2::new(size.x + 2.0, bar));
                let y = (size.y - bar) / 2.0;
                at.translation.y = if *sheet == Sheet::Above { y } else { -y };
            }
            Sheet::Dark => {
                alpha = if rolls || !off { dark } else { 0.0 };
                sprite.custom_size = Some(size + 4.0);
            }
            Sheet::Line => {
                if anew(&painted, true) {
                    if let Some(key) = now.0 {
                        let words = text(lang, key);
                        let scale = if width(&words) * 2 + 8 <= w { 2 } else { 1 };
                        let mut c = Canvas::new(w as usize, (LINE * 2 + 4) as usize);
                        c.edged_mid(w / 2, 4 + (2 - scale) * 4, &words, scale, skin::CREAM);
                        put(&mut images, &sprite, c);
                    }
                }
                let (_, from, to) = line.copied().unwrap_or(("", 0.0, 0.0));
                on &= show && line.is_some();
                alpha = smooth((t - from) / 0.4).min(smooth((to - t) / 0.4));
                let own = Vec2::new((w * dot as i32) as f32, ((LINE * 2 + 4) * dot as i32) as f32);
                sprite.custom_size = Some(own);
                at.translation.x = (own.x - size.x) / 2.0;
                at.translation.y = (-(size.y - bar) / 2.0).round();
            }
            Sheet::Hint => {
                let words = text(lang, "film.skip");
                let (wide, high) = (width(&words) + 4, LINE + 4);
                if anew(&painted, false) {
                    let mut c = Canvas::new(wide as usize, high as usize);
                    c.edged(2, 2, &words, 1, skin::SAND);
                    put(&mut images, &sprite, c);
                }
                on &= show && (1.5..5.6).contains(&t);
                alpha = 0.75 * smooth((t - 1.5) / 0.5).min(smooth((5.6 - t) / 0.5));
                let own = Vec2::new((wide * dot as i32) as f32, (high * dot as i32) as f32);
                sprite.custom_size = Some(own);
                at.translation.x = ((size.x - own.x) / 2.0 - 8.0 * dot as f32).round();
                at.translation.y = ((size.y - bar) / 2.0).round();
            }
            Sheet::Name => {
                on &= name > 0.0;
                alpha = name;
                if anew(&painted, false) {
                    let mut c = Canvas::new(w as usize, h as usize);
                    let (x, y, wide) = logo_place(w, h);
                    logo.draw(&mut c, x, y, wide);
                    put(&mut images, &sprite, c);
                    let own = Vec2::new((w * dot as i32) as f32, (h * dot as i32) as f32);
                    sprite.custom_size = Some(own);
                    at.translation.x = (own.x - size.x) / 2.0;
                    at.translation.y = (size.y - own.y) / 2.0;
                }
            }
        }
        sprite.color.set_alpha(alpha.clamp(0.0, 1.0));
        seen.set_if_neq(if on && alpha > 0.004 { Visibility::Visible } else { Visibility::Hidden });
    }
    *painted = (!off).then_some(now);
}
fn put(images: &mut Assets<Image>, sprite: &Sprite, c: Canvas) {
    let _ = images.insert(sprite.image.id(), picture(c));
}
