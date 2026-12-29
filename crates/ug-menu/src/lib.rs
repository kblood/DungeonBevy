//! Start screen, choice of the level, options, saves, pause and the result.
//!
//! `book` is what the menu knows, `pages` draws it and names the buttons, `words` its texts, `sketch` the map of a level, `logo` the
//! name of the game: all without the engine. Here: mouse, keys, what a button does, and the picture. Owner: lane `shell`.
//! Systems go into `Update`, in `Show::Panels` and `Show::Hud`.

#![forbid(unsafe_code)]

mod book;
mod files;
mod logo;
mod pages;
mod sketch;
mod sparks;
mod words;

pub use logo::Logo;
pub use pages::logo_place;

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    image::ImageSampler,
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use book::{Act, Book, Choices, Name, Opt, Page, Report, Slot, clock};
use sketch::Sketch;
use ug_canvas::Sheet;
use ug_contract::{Difficulty, Driver, HEROES, HZ, Order};
use ug_view::{
    Film, Folder, Game, LoadGame, Mode, Mouse, Notice, Options, PlayFilm, Pointer, QuitToTitle, Ring, SaveGame, Screen, Show, StartGame, net,
};

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // Before anything starts, so that window, sound and pictures begin as the player left them.
        let folder = app.world().get_resource::<Folder>().cloned().unwrap_or_default();
        if let Some(options) = files::read_options(&folder) {
            app.insert_resource(options);
        }
        let mut book = Book {
            won: files::won(&folder),
            keeps: folder.0.is_some(),
            levels: ug_level::levels().iter().map(|l| (l.key.to_owned(), l.rival)).collect(),
            seed: 1 + chance() % 1_000_000,
            ..Book::default()
        };
        book.at_the_next();
        app.insert_resource(Menu {
            book,
            sheet: Sheet::default(),
            logo: Logo::default(),
            image: Handle::default(),
            dot: 1.0,
            stale: true,
            mode: None,
            mouse: None,
            sketched: None,
        })
        .add_systems(Startup, picture)
        .add_systems(Update, (follow, push).chain().in_set(Show::Panels))
        .add_systems(Update, (draw, sparks::rise).in_set(Show::Hud));
    }
}

/// For the number of a new land; nothing in the simulation asks the clock.
fn chance() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
    now.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20
}

#[derive(Resource)]
struct Menu {
    book: Book,
    sheet: Sheet<Act>,
    logo: Logo,
    image: Handle<Image>,
    /// Dots of the screen for one of ours.
    dot: f32,
    /// Must be drawn anew.
    stale: bool,
    mode: Option<Mode>,
    mouse: Option<Vec2>,
    /// The land that is on the sketch.
    sketched: Option<(usize, u64)>,
}
#[derive(Component)]
struct Paper;

fn picture(mut commands: Commands, mut menu: ResMut<Menu>, mut images: ResMut<Assets<Image>>) {
    menu.image = images.add(blank(1, 1, vec![0; 4]));
    commands.spawn((Paper, Sprite::from_image(menu.image.clone()), Transform::from_xyz(0.0, 0.0, 20.0), Visibility::Hidden));
}
fn blank(w: u32, h: u32, dots: Vec<u8>) -> Image {
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD;
    let mut image = Image::new(size, TextureDimension::D2, dots, TextureFormat::Rgba8UnormSrgb, usage);
    image.sampler = ImageSampler::nearest();
    image
}

fn choices(o: &Options) -> Choices {
    Choices {
        danish: o.danish,
        sound: o.sound,
        music: o.music,
        quality: o.quality,
        hud: o.hud,
        edge: o.edge_scroll,
        full: o.full_screen,
        calm: o.calm,
    }
}

/// What the paper says about this game and no other.
fn note(game: &Game) -> &'static str {
    let (w, jail) = (&game.sim, &game.mine().jail);
    let tally = w.tally(game.me);
    match w.over {
        Some(_) if w.won(game.me) => match () {
            _ if w.town.escaped == 0 && tally.slain >= 5 => "won.none",
            _ if jail.turned >= 3 => "won.turned",
            _ if jail.withered >= 4 => "won.bones",
            _ => "won.note",
        },
        Some(k) if k != HEROES => "lost.rival",
        _ if tally.lost * 2 > tally.came && tally.lost >= 4 => "lost.alone",
        _ if w.town.knowledge >= 400 => "lost.note",
        _ => "lost.brave",
    }
}
/// Mine, the most experienced first; no workers, nobody who lies on the floor.
fn best(game: &Game) -> Vec<Name> {
    let mut mine: Vec<_> = game
        .sim
        .creatures
        .iter()
        .filter(|(_, c)| c.keeper == game.me && c.captive.is_none() && c.driver != Driver::Down && !game.rules.kind(c.kind).worker)
        .map(|(_, c)| (std::cmp::Reverse((c.level, c.life.xp)), c.seed, c.kind))
        .collect();
    mine.sort_unstable_by_key(|m| (m.0, m.1));
    let name = |(level, seed, kind): (std::cmp::Reverse<(u8, u32)>, u32, _)| Name {
        kind: game.rules.kind(kind).id.clone(),
        seed,
        level: level.0.0,
    };
    mine.into_iter().take(3).map(name).collect()
}

fn report(game: &Game) -> Report {
    let (w, me) = (&game.sim, game.mine());
    let tally = w.tally(game.me);
    Report {
        won: w.won(game.me),
        note: note(game),
        names: best(game),
        level: game.level.clone(),
        next: ug_level::next_chapter(&game.level).filter(|_| w.won(game.me) && w.company.alone()),
        rows: vec![
            ("tally.time", clock(w.tick / HZ)),
            ("tally.wave", w.town.wave.saturating_sub(1).to_string()),
            ("tally.dug", tally.dug.to_string()),
            ("tally.gold", tally.gold.to_string()),
            ("tally.came", tally.came.to_string()),
            ("tally.lost", tally.lost.to_string()),
            ("tally.slain", tally.slain.to_string()),
            ("tally.escaped", w.town.escaped.to_string()),
            ("tally.known", format!("{} %", (w.town.knowledge / 10).min(100))),
            ("tally.turned", me.jail.turned.to_string()),
            ("tally.withered", me.jail.withered.to_string()),
            ("tally.fled", me.jail.fled.to_string()),
        ],
    }
}

fn why_key(why: net::Why) -> &'static str {
    match why {
        net::Why::Version => "net.why.version",
        net::Why::Rules => "net.why.rules",
        net::Why::Full => "net.why.full",
        net::Why::Closed => "net.why.closed",
        net::Why::Silent => "net.why.silent",
        net::Why::Address => "net.why.address",
        net::Why::Out => "net.why.out",
    }
}

/// Keeps the book in step with the game, the options and the disk.
fn follow(
    mut menu: ResMut<Menu>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    folder: Res<Folder>,
    mut saved: MessageReader<SaveGame>,
    mut notices: MessageReader<Notice>,
) {
    let menu = &mut *menu;
    if options.is_changed() {
        // Also when somebody else changed them, such as F11.
        if menu.mode.is_some() && menu.book.choices != choices(&options) {
            files::write_options(&folder, &options);
        }
        menu.book.choices = choices(&options);
        menu.stale = true;
    }
    let mut look = false;
    for SaveGame(nr) in saved.read() {
        // A guest writes no save, so the list keeps what it says.
        if game.guest() {
            continue;
        }
        let line = files::Line { level: game.level.clone(), seconds: game.sim.tick / HZ, wave: game.sim.town.wave.saturating_sub(1) };
        files::note(&folder, *nr, line);
        look = true;
    }
    for Notice(key) in notices.read() {
        menu.book.note = match key.as_str() {
            "notice.saved" => Some("saved"),
            "notice.save-failed" | "net.save.failed" => Some("save-failed"),
            "notice.load-failed" | "net.load.failed" => Some("load-failed"),
            _ => continue,
        };
        menu.stale = true;
    }
    if menu.mode != Some(*mode) {
        menu.mode = Some(*mode);
        menu.book.page = Page::None;
        menu.book.go(match *mode {
            Mode::Title => Page::Title,
            Mode::Play => Page::None,
            Mode::Paused => Page::Pause,
            Mode::Over => Page::Result,
        });
        if *mode == Mode::Over {
            menu.book.report = report(&game);
            // What is won with others opens no chapter of the campaign.
            if menu.book.report.won && !game.shared() && game.sim.company.alone() {
                let how = Difficulty::ALL.iter().position(|d| *d == game.sim.story.difficulty).unwrap_or(0) as u8;
                let best = menu.book.won.entry(game.level.clone()).or_default();
                *best = how.max(*best);
                files::write_won(&folder, &menu.book.won);
                menu.book.at_the_next();
            }
        }
        if *mode == Mode::Paused {
            menu.book.stand =
                Slot { level: game.level.clone(), seconds: game.sim.tick / HZ, wave: game.sim.town.wave.saturating_sub(1), ..Slot::default() };
        }
        menu.sheet.lit = None;
        look |= *mode != Mode::Play;
        menu.stale = true;
    }
    // The HUD is hidden on the title and the result, so the pages say what has happened to the table. After the change of page,
    // which clears the line at the foot.
    if let Some(why) = game.ended {
        (menu.book.note, menu.book.report.note) = (Some(why_key(why)), why_key(why));
        menu.stale = true;
    }
    if *mode == Mode::Over && game.notices.iter().any(|n| matches!(n, net::Notice::Left(_))) {
        menu.book.report.note = "net.left.result";
        menu.stale = true;
    }
    if look {
        menu.book.slots = files::slots(&folder);
        menu.stale = true;
    }
    // A land is made only for the page that shows it.
    let land = (menu.book.level, menu.book.seed);
    if menu.book.page == Page::New
        && menu.sketched != Some(land)
        && let Some((level, _)) = menu.book.levels.get(land.0)
    {
        menu.book.sketch = Sketch::of(&ug_level::start(level, land.1, &game.rules));
        menu.sketched = Some(land);
        menu.stale = true;
    }
}

#[derive(SystemParam)]
struct Hands<'w, 's> {
    mouse: Res<'w, Mouse>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    typed: MessageReader<'w, 's, KeyboardInput>,
    film: Res<'w, Film>,
}
#[derive(SystemParam)]
struct Wishes<'w> {
    start: MessageWriter<'w, StartGame>,
    save: MessageWriter<'w, SaveGame>,
    load: MessageWriter<'w, LoadGame>,
    quit: MessageWriter<'w, QuitToTitle>,
    exit: MessageWriter<'w, AppExit>,
    ring: MessageWriter<'w, Ring>,
    film: MessageWriter<'w, PlayFilm>,
}

/// Mouse and keys while a page is open; the world gets neither.
fn push(
    mut menu: ResMut<Menu>,
    mut hands: Hands,
    mut wishes: Wishes,
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    mut options: ResMut<Options>,
    mut pointer: ResMut<Pointer>,
) {
    let menu = &mut *menu;
    let page = menu.book.page;
    if page == Page::None || hands.film.0 {
        hands.typed.clear();
        menu.mouse = hands.mouse.0;
        return;
    }
    let spot = hands.mouse.0.map(|m| (m / menu.dot).as_ivec2());
    if page != Page::Aside || spot.is_some_and(|p| menu.sheet.solid(p.x, p.y)) {
        pointer.on_panel = true;
    }

    // What is lit: the mouse says it when it moves, else the keys.
    let mut lit = menu.sheet.lit;
    let hovered = spot.and_then(|p| menu.sheet.at(p.x, p.y));
    let left = hands.buttons.just_pressed(MouseButton::Left);
    let right = hands.buttons.just_pressed(MouseButton::Right);
    if menu.mouse != hands.mouse.0 || left || right {
        menu.mouse = hands.mouse.0;
        lit = hovered;
    }
    use KeyCode::*;
    let keys = &hands.keys;
    let seeding = lit.and_then(|i| menu.sheet.hits.get(i)?.act) == Some(Act::Seed);
    for (key, way) in [(ArrowUp, (0, -1)), (ArrowDown, (0, 1)), (ArrowLeft, (-1, 0)), (ArrowRight, (1, 0))] {
        if keys.just_pressed(key) {
            let turns = lit.and_then(|i| menu.sheet.hits.get(i)?.act);
            if let (Some(Act::Turn(opt)), true) = (turns, way.0 != 0) {
                carry_out(Act::Nudge(opt, way.0 as i8), menu, &mut wishes, &mut game, &mut mode, &mut options);
            } else {
                lit = neighbour(&menu.sheet, lit, way).or(lit);
            }
        }
    }
    for key in hands.typed.read() {
        if !seeding || key.state != ButtonState::Pressed {
            continue;
        }
        if let Some(digit) = key.text.as_ref().and_then(|t| t.chars().next()).and_then(|c| c.to_digit(10)) {
            menu.book.type_digit(u64::from(digit));
        } else if key.key_code == Backspace {
            menu.book.seed /= 10;
        }
        menu.stale = true;
    }
    if lit != menu.sheet.lit {
        menu.sheet.lit = lit;
        menu.stale = true;
        if lit.and_then(|i| menu.sheet.hits.get(i)?.act).is_some_and(Act::by_keys) {
            wishes.ring.write(Ring::Hover);
        }
    }

    let hit = lit.and_then(|i| menu.sheet.hits.get(i));
    let enter = keys.any_just_pressed([Enter, NumpadEnter]) || keys.just_pressed(Space) && !seeding;
    let act = if keys.just_pressed(Escape) {
        match menu.book.back() {
            Some(_) => Some(Act::Back),
            None if page == Page::Pause => Some(Act::Resume),
            None if page == Page::Result => Some(Act::Go(Page::Aside)),
            None => None,
        }
    } else if right {
        hit.and_then(|h| h.alt)
    } else if left || enter {
        hit.and_then(|h| h.act)
    } else {
        None
    };
    if let Some(act) = act {
        carry_out(act, menu, &mut wishes, &mut game, &mut mode, &mut options);
    }
}

/// The nearest button that way; without one to start from, the first.
fn neighbour(sheet: &Sheet<Act>, from: Option<usize>, way: (i32, i32)) -> Option<usize> {
    let can = |act: &Option<Act>| act.is_some_and(Act::by_keys);
    let mid = |i: usize| {
        let a = sheet.hits[i].area;
        (a.x + a.w / 2, a.y + a.h / 2)
    };
    let Some(from) = from.filter(|i| *i < sheet.hits.len()) else {
        return sheet.hits.iter().position(|h| can(&h.act));
    };
    let start = mid(from);
    let cost = |i: usize| {
        let (dx, dy) = (mid(i).0 - start.0, mid(i).1 - start.1);
        let ahead = dx * way.0 + dy * way.1;
        let aside = (dx * way.1).abs() + (dy * way.0).abs();
        (ahead > 3 && (way.0 == 0 || aside <= ahead * 2)).then_some(ahead + aside / 2)
    };
    (0..sheet.hits.len()).filter(|i| can(&sheet.hits[*i].act)).filter_map(|i| Some((cost(i)?, i))).min().map(|n| n.1)
}

fn carry_out(act: Act, menu: &mut Menu, wishes: &mut Wishes, game: &mut Game, mode: &mut Mode, options: &mut ResMut<Options>) {
    menu.stale = true;
    if menu.book.asks(act) {
        wishes.ring.write(Ring::Refused);
        return;
    }
    let book = &mut menu.book;
    let mut ring = Ring::Click;
    let before = book.page;
    match act {
        Act::Go(page) => {
            ring = Ring::Open;
            book.go(page);
        }
        Act::Back => {
            ring = Ring::Close;
            if let Some(page) = book.back() {
                book.go(page);
            }
        }
        Act::Continue => {
            if let Some(slot) = book.slots.first() {
                wishes.load.write(LoadGame(slot.nr));
            }
        }
        Act::Load(nr) => {
            wishes.load.write(LoadGame(nr));
        }
        Act::Save(nr) => {
            wishes.save.write(SaveGame(nr));
        }
        Act::Level(nr) => book.level = nr,
        Act::Another => book.seed = 1 + chance() % 1_000_000,
        Act::Seed => {}
        Act::Begin => {
            if let Some((level, _)) = book.levels.get(book.level) {
                wishes.start.write(StartGame { level: ug_level::key_with(level, book.difficulty), seed: book.seed });
            }
        }
        // A shared world is begun anew by its host, and by nobody else.
        Act::Again | Act::Next if game.shared() || !game.sim.company.alone() => {
            if !game.begin_again() {
                ring = Ring::Refused;
                if game.shared() && !game.guest() {
                    book.report.note = "net.again.waits";
                }
            }
        }
        Act::Again => {
            wishes.start.write(StartGame { level: ug_level::key_of(&game.sim), seed: game.sim.seed });
        }
        Act::Next => {
            if let Some(level) = book.report.next {
                let level = ug_level::key_with(level, game.sim.story.difficulty);
                wishes.start.write(StartGame { level, seed: book.seed });
            }
        }
        Act::Harder => {
            let now = Difficulty::ALL.iter().position(|d| *d == book.difficulty).unwrap_or(0);
            book.difficulty = Difficulty::ALL[(now + 1) % Difficulty::ALL.len()];
        }
        Act::Turn(_) | Act::Nudge(..) | Act::Set(..) | Act::Language => {
            let mut c = book.choices;
            match act {
                Act::Turn(opt) => c.turn(opt),
                Act::Nudge(opt, by) => c.nudge(opt, by),
                Act::Set(opt, to) => c.set(opt, to),
                _ => c.turn(Opt::Language),
            }
            // `follow` sees the change, takes it into the book and writes it down.
            (options.danish, options.sound, options.music, options.quality) = (c.danish, c.sound, c.music, c.quality);
            (options.hud, options.edge_scroll, options.full_screen, options.calm) = (c.hud, c.edge, c.full, c.calm);
        }
        Act::Resume => {
            ring = Ring::Close;
            *mode = Mode::Play;
        }
        Act::GiveUp => {
            // The order is carried out in the next tick, so time must go on. A shared game goes on by itself.
            game.order(Order::GiveUp);
            if !game.shared() {
                let speed = game.speed.max(100);
                game.set_speed(speed);
            }
            *mode = Mode::Play;
        }
        Act::Leave => {
            ring = Ring::Close;
            if book.keeps && game.sim.over.is_none() && !game.guest() {
                wishes.save.write(SaveGame(files::LEFT));
            }
            wishes.quit.write(QuitToTitle);
        }
        Act::Film => {
            wishes.film.write(PlayFilm);
        }
        Act::Quit => {
            wishes.exit.write(AppExit::Success);
        }
    }
    if book.page != before {
        menu.sheet.lit = None;
    }
    wishes.ring.write(ring);
}

/// Whole dots of the screen for each of ours, so that letters stay sharp: 640 by 360 of them or more.
pub fn dot_of(size: UVec2, wanted: u8) -> u32 {
    let fits = |w: u32, h: u32| (size.x / w).min(size.y / h).max(1);
    if wanted == 0 { fits(640, 360) } else { u32::from(wanted).min(fits(480, 270)) }
}

fn draw(
    mut menu: ResMut<Menu>,
    screen: Res<Screen>,
    film: Res<Film>,
    mut images: ResMut<Assets<Image>>,
    mut paper: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Paper>>,
) {
    let menu = &mut *menu;
    let Ok((mut sprite, mut at, mut seen)) = paper.single_mut() else { return };
    let open = menu.book.page != Page::None && !film.0;
    seen.set_if_neq(if open { Visibility::Visible } else { Visibility::Hidden });
    if !open {
        return;
    }
    let dot = dot_of(screen.size, menu.book.choices.hud);
    let (w, h) = (screen.size.x.div_ceil(dot).max(1), screen.size.y.div_ceil(dot).max(1));
    let size = Vec2::new((w * dot) as f32, (h * dot) as f32);
    let resized = sprite.custom_size != Some(size) || (menu.sheet.canvas.width, menu.sheet.canvas.height) != (w as usize, h as usize);
    if !resized && !menu.stale {
        return;
    }
    menu.stale = false;
    menu.dot = dot as f32;
    pages::draw(&mut menu.sheet, &mut menu.logo, &menu.book, w as i32, h as i32);
    let dots = menu.sheet.canvas.dots.clone();
    if resized {
        // Our corner lies on the corner of the screen; what is too much hangs over on the right and below.
        let screen = screen.size.as_vec2();
        sprite.custom_size = Some(size);
        at.translation = Vec3::new((size.x - screen.x) / 2.0, (screen.y - size.y) / 2.0, 20.0);
        let _ = images.insert(menu.image.id(), blank(w, h, dots));
    } else if let Some(mut image) = images.get_mut(&menu.image) {
        image.data = Some(dots);
    }
}
