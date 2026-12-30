//! Start screen, choice of the level, options, saves, pause and the result, and the table of a shared game.
//!
//! `book` is what the menu knows, `pages` draws it and names the buttons, `lobby` reads the table, `gather` opens and steers it,
//! `words` its texts, `sketch` the map of a level, `logo` the name of the game: all without the engine. Here: mouse, keys, what a
//! button does, and the picture. Owner: lane `shell`.
//! Systems go into `Update`, in `Show::Panels` and `Show::Hud`.

#![forbid(unsafe_code)]

mod book;
mod files;
mod gather;
mod lobby;
mod lobby_page;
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
    time::{Real, Time},
};
use book::{Act, Book, Choices, Field, Name, Opt, Page, Report, Slot, clock};
use gather::Wants;
use sketch::Sketch;
use ug_canvas::Sheet;
use ug_contract::{Difficulty, Driver, HEROES, HZ, Keeper, Order};
use ug_view::{
    Film, Folder, Game, Gather, LoadGame, Mode, Mouse, Notice, Options, PlayFilm, Pointer, Program, QuitToTitle, Ring, SaveGame, SavedChair,
    Screen, Show, StartGame, c::Rules, c::World, net,
};

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // Before anything starts, so that window, sound and pictures begin as the player left them.
        let folder = app.world().get_resource::<Folder>().cloned().unwrap_or_default();
        if let Some(options) = files::read_options(&folder) {
            app.insert_resource(options);
        }
        // The name and the last addresses are kept apart from the options; an unreadable file counts as none.
        let shared = files::read_shared(&folder);
        let mut book = Book {
            won: files::won(&folder),
            keeps: folder.0.is_some(),
            levels: ug_level::levels().iter().map(|l| (l.key.to_owned(), l.rival)).collect(),
            seed: 1 + chance() % 1_000_000,
            name: shared.name.clone(),
            recent: shared.recent.clone(),
            ..Book::default()
        };
        book.at_the_next();
        app.insert_resource(Menu {
            book,
            saved: shared,
            wants: Wants { pass: chance(), ..Wants::default() },
            seen_seed: 0,
            ended_seen: false,
            sheet: Sheet::default(),
            logo: Logo::default(),
            image: Handle::default(),
            dot: 1.0,
            stale: true,
            mode: None,
            mouse: None,
            sketched: None,
            table_sketched: None,
            leaving: None,
        })
        .add_systems(Startup, picture)
        .add_systems(Update, (gather, follow, push).chain().in_set(Show::Panels))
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
    /// What is in `shared.json` now; the book is written there when it differs.
    saved: files::Shared,
    /// What the menu has asked for and has still to carry out at a table.
    wants: Wants,
    /// The seed of the table as it was last seen; the book follows it when it changes.
    seen_seed: u64,
    /// Whether the end of a shared game has been shown already; `Game::ended` stays until the next game.
    ended_seen: bool,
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
    /// The land of the table that is on its sketch: key and number.
    table_sketched: Option<(String, u64)>,
    /// The line of a shared game that its host has just left, written as the game left.
    leaving: Option<files::Line>,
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
        net::Why::Save => "net.why.save",
    }
}

/// Opens or joins the games that the buttons ask for, and steers the table once it is there.
fn gather(mut menu: ResMut<Menu>, mut game: ResMut<Game>, mut asks: MessageReader<Gather>, program: Res<Program>, real: Res<Time<Real>>) {
    let menu = &mut *menu;
    for ask in asks.read() {
        match gather::open(&mut game, &mut menu.wants, program.0, real.elapsed(), ask) {
            Ok(()) => menu.book.rejoin = false,
            Err(why) => {
                // Back to the list of games, with the words of why it did not work; "join again" after a silent table.
                let silent = why == net::Why::Silent;
                if menu.book.page != Page::Others {
                    menu.book.go(Page::Others);
                }
                menu.book.note = Some(why_key(why));
                menu.book.rejoin = silent;
            }
        }
        menu.stale = true;
    }
    if let Some(address) = gather::steer(&mut game, &mut menu.wants) {
        menu.book.remember(&address);
        menu.stale = true;
    }
}

/// Keeps the book in step with the game, the options and the disk.
fn follow(
    mut menu: ResMut<Menu>,
    game: Res<Game>,
    mut mode: ResMut<Mode>,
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
        // A game that its host has just left is written as it was when it left, with its table.
        let left = if *nr == files::LEFT || *nr == files::TABLE { menu.leaving.take() } else { None };
        files::note(&folder, *nr, left.unwrap_or_else(|| line_of(&game)));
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

    // A shared game that ends while we play stops the time, so that the pause page can say why.
    let ended = game.ended;
    let fresh = ended.filter(|_| !menu.ended_seen);
    menu.ended_seen = ended.is_some();
    if fresh.is_some() && *mode == Mode::Play {
        *mode = Mode::Paused;
    }
    let now = *mode;

    // The table's settings: the seed of the land is the one the book shows, once it changes.
    let lobby = lobby::view(&game, menu.wants.joined.as_deref().unwrap_or(""));
    if lobby.seed != menu.seen_seed {
        menu.seen_seed = lobby.seed;
        if lobby.on {
            menu.book.seed = lobby.seed;
        }
    }
    if menu.book.lobby != lobby {
        menu.book.lobby = lobby;
        menu.stale = true;
    }
    // The land of the table is drawn once for each land and number, with every Ember in its chair's colour.
    if menu.book.page == Page::Table
        && let Some(room) = game.room()
    {
        let key = (room.land.clone(), room.seed);
        if menu.table_sketched.as_ref() != Some(&key) {
            menu.book.table_sketch = Sketch::of(&table_world(room, &game.rules));
            menu.table_sketched = Some(key);
            menu.stale = true;
        }
    }

    if menu.mode != Some(now) {
        menu.mode = Some(now);
        menu.book.page = Page::None;
        menu.book.go(match now {
            Mode::Title => Page::Title,
            Mode::Play => Page::None,
            Mode::Paused => Page::Pause,
            Mode::Over => Page::Result,
        });
        if now == Mode::Over {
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
        if now == Mode::Paused {
            menu.book.stand =
                Slot { level: game.level.clone(), seconds: game.sim.tick / HZ, wave: game.sim.town.wave.saturating_sub(1), ..Slot::default() };
        }
        menu.sheet.lit = None;
        look |= now != Mode::Play;
        menu.stale = true;
    }

    // The table opens its page while it knocks, waits or fetches; it goes back to the list when it is gone.
    let at_table = gather::lobby_phase(&game);
    match menu.book.page {
        Page::Title | Page::Others if at_table && now == Mode::Title => menu.book.go(Page::Table),
        Page::Table if !at_table && now == Mode::Title => menu.book.go(Page::Others),
        _ => {}
    }

    if now == Mode::Over && game.notices.iter().any(|n| matches!(n, net::Notice::Left(_))) {
        menu.book.report.note = "net.left.result";
        menu.stale = true;
    }
    // The end of a shared game: the words go on the page that is open. After the change of page, which clears the line at the foot.
    if let Some(why) = fresh {
        if now == Mode::Title && menu.book.page != Page::Others {
            menu.book.go(Page::Others);
        }
        menu.book.note = Some(why_key(why));
        menu.book.rejoin = why == net::Why::Silent;
        if now == Mode::Over {
            menu.book.report.note = why_key(why);
        }
        menu.stale = true;
    }
    if look {
        menu.book.slots = files::slots(&folder);
        menu.stale = true;
    }
    // The name and the addresses go to the disk when they change.
    let shared = files::Shared { name: menu.book.name.clone(), recent: menu.book.recent.clone() };
    if shared != menu.saved {
        files::write_shared(&folder, &shared);
        menu.saved = shared;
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
    gather: MessageWriter<'w, Gather>,
    real: Res<'w, Time<Real>>,
    folder: Res<'w, Folder>,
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

    // The keys of a text field that has been clicked: letters, digits, Backspace. Nothing else takes them.
    for key in hands.typed.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        let Some(field) = menu.book.typing else { continue };
        if key.key_code == Backspace {
            match field {
                Field::Name => _ = menu.book.name.pop(),
                Field::Address => _ = menu.book.address.pop(),
                Field::Seed => menu.book.seed /= 10,
            }
        } else if let Some(text) = key.text.as_ref() {
            for c in text.chars() {
                match field {
                    Field::Seed => {
                        if let Some(digit) = c.to_digit(10) {
                            menu.book.type_digit(u64::from(digit));
                        }
                    }
                    Field::Name | Field::Address => menu.book.type_char(c),
                }
            }
        }
        menu.stale = true;
        // On the table the host's seed is set at once, so the others see it.
        if field == Field::Seed && page == Page::Table {
            gather::retune(&mut game, Some(menu.book.seed), None, None);
        }
    }
    if lit != menu.sheet.lit {
        menu.sheet.lit = lit;
        menu.stale = true;
        if lit.and_then(|i| menu.sheet.hits.get(i)?.act).is_some_and(Act::by_keys) {
            wishes.ring.write(Ring::Hover);
        }
    }

    let hit = lit.and_then(|i| menu.sheet.hits.get(i));
    let typing = menu.book.typing;
    // Space is a key of the game, and of the pages when nothing is typed; while typing it is a letter.
    let enter = keys.any_just_pressed([Enter, NumpadEnter]) || keys.just_pressed(Space) && typing.is_none();
    let act = if keys.just_pressed(Escape) {
        match menu.book.back() {
            Some(_) => Some(Act::Back),
            None if page == Page::Pause => Some(Act::Resume),
            None if page == Page::Result => Some(Act::Go(Page::Aside)),
            None if page == Page::Table => Some(Act::Leave),
            None => None,
        }
    } else if enter && typing == Some(Field::Address) && page == Page::Others {
        // Enter in the address knocks.
        Some(Act::Join)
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

/// Asks to join the address with this name; the table takes it from there.
fn ask_join(wishes: &mut Wishes, name: String, address: String) {
    wishes.gather.write(Gather::Join { address, name, ready: false });
}

/// The host's chair, one click at a time: open, the computer easy, fair, hard, then open again. A person is moved by their own cross.
fn chair(game: &Game, seat: u8) -> Option<net::Wish> {
    if !game.table.as_ref()?.hosts() {
        return None;
    }
    let room = game.room()?;
    let s = room.seats.get(usize::from(seat))?;
    let who = match &s.who {
        net::Who::Open => net::Who::Computer(lobby::SKILLS[0]),
        net::Who::Computer(skill) => match lobby::SKILLS.iter().position(|k| k == skill) {
            Some(at) if at + 1 < lobby::SKILLS.len() => net::Who::Computer(lobby::SKILLS[at + 1]),
            _ => net::Who::Open,
        },
        net::Who::Person { .. } => return None,
    };
    Some(net::Wish::Chair { seat, who, side: s.side })
}

/// The host's cross at a person's chair: the person is sent away and the chair is open again.
fn away_of(game: &Game, seat: u8) -> Option<net::Wish> {
    if !game.table.as_ref()?.hosts() {
        return None;
    }
    let s = game.room()?.seats.get(usize::from(seat))?;
    match &s.who {
        net::Who::Person { .. } => Some(net::Wish::Chair { seat, who: net::Who::Open, side: s.side }),
        _ => None,
    }
}

/// The next side of a chair: one's own chair is a wish of its own; the host may change any chair, with whoever sits there.
fn side_of(game: &Game, seat: u8) -> Option<net::Wish> {
    let table = game.table.as_ref()?;
    let room = game.room()?;
    let s = room.seats.get(usize::from(seat))?;
    // A second person has the side of the chair they help: there is nothing to choose.
    if s.person > 0 {
        return None;
    }
    let sides = room.chairs().len().max(1) as u16;
    let side = ((u16::from(s.side) + 1) % sides) as u8;
    if table.seat() == Some(seat) {
        return Some(net::Wish::Side(side));
    }
    table.hosts().then(|| net::Wish::Chair { seat, who: s.who.clone(), side })
}

/// The next land of the table that has a chair for everybody sitting at it, round again at the end.
fn land_of(game: &Game) -> Option<net::Wish> {
    if !game.table.as_ref()?.hosts() {
        return None;
    }
    let room = game.room()?;
    let lands = ug_level::lands();
    let at = lands.iter().position(|l| l.key == room.land)?;
    let next = (1..lands.len())
        .map(|step| &lands[(at + step) % lands.len()])
        .find(|l| room.seats.iter().all(|s| s.keeper.0 < l.keepers || !matches!(s.who, net::Who::Person { .. })))?;
    Some(net::Wish::Setting {
        land: next.key.into(),
        seed: room.seed,
        difficulty: room.difficulty,
        raids: room.raids,
        goal: room.goal,
    })
}

/// The next goal of a game together against the town: 4, 8, 12, 16 waves, and 4 again after 16.
fn goal_of(game: &Game) -> Option<net::Wish> {
    if !game.table.as_ref()?.hosts() {
        return None;
    }
    let room = game.room()?;
    let goal = match lobby::GOALS.iter().position(|g| *g == room.goal) {
        Some(at) => lobby::GOALS[(at + 1) % lobby::GOALS.len()],
        None => lobby::GOALS[0],
    };
    Some(net::Wish::Setting {
        land: room.land.clone(),
        seed: room.seed,
        difficulty: room.difficulty,
        raids: room.raids,
        goal,
    })
}

/// What the save list keeps of the game as it is: its level, time, wave and, at a table, who sat where.
fn line_of(game: &Game) -> files::Line {
    files::Line {
        level: game.level.clone(),
        seconds: game.sim.tick / HZ,
        wave: game.sim.town.wave.saturating_sub(1),
        table: game.shared(),
        chairs: game.room().map_or_else(Vec::new, |room| room.chairs().iter().map(|c| saved_chair(room, c)).collect()),
        over: game.sim.over.is_some(),
    }
}
/// One chair as the save keeps it; whether a second person had a seat beside it is kept, not who sat there.
fn saved_chair(room: &net::Room, chair: &net::Seat) -> SavedChair {
    let (name, computer) = match &chair.who {
        net::Who::Open => (None, None),
        net::Who::Computer(skill) => (None, Some(*skill)),
        net::Who::Person { name, .. } => (Some(name.clone()), None),
    };
    let helper = room.seats.iter().any(|s| s.person > 0 && s.keeper == chair.keeper);
    SavedChair { name, side: chair.side, computer, helper }
}

/// The land of a table with every chair filled, for its sketch: each Ember there is in the colour of its chair.
fn table_world(room: &net::Room, rules: &Rules) -> World {
    let chairs = room
        .chairs()
        .iter()
        .map(|s| ug_level::Chair { keeper: s.keeper, side: s.side, computer: None })
        .collect();
    let setup = ug_level::Setup {
        land: room.land.clone(),
        seed: room.seed,
        difficulty: room.difficulty,
        raids: room.raids,
        goal: room.goal,
        chairs,
    };
    ug_level::start_company(&setup, rules)
}

fn carry_out(act: Act, menu: &mut Menu, wishes: &mut Wishes, game: &mut Game, mode: &mut Mode, options: &mut ResMut<Options>) {
    menu.stale = true;
    // A game saved at a table is not taken up alone: its others would stand still with nobody to drive them.
    let table_save = match act {
        Act::Continue => menu.book.slots.first().is_some_and(|s| s.table),
        Act::Load(nr) => menu.book.slot(nr).is_some_and(|s| s.table),
        _ => false,
    };
    if table_save {
        menu.book.note = Some("net.load.table");
        wishes.ring.write(Ring::Refused);
        return;
    }
    if menu.book.asks(act) {
        wishes.ring.write(Ring::Refused);
        return;
    }
    // A button, or anything else, leaves the text field it was typed into.
    if !matches!(act, Act::Field(_)) {
        menu.book.typing = None;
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
        Act::Another if book.page == Page::Table => gather::retune(game, Some(1 + chance() % 1_000_000), None, None),
        Act::Another => book.seed = 1 + chance() % 1_000_000,
        Act::Seed => {}
        Act::Field(field) => book.typing = Some(field),
        Act::Open => {
            let land = ug_level::lands().first().map_or("duel", |l| l.key).to_owned();
            wishes.gather.write(Gather::Host {
                port: net::PORT,
                land,
                seed: book.seed,
                name: book.who(),
                computers: 0,
                helpers: 0,
                begin: None,
                sides: Vec::new(),
                goal: ug_level::GOAL,
                load: None,
            });
        }
        // A saved shared game goes on: its chairs as the save has them, the host in one of the persons' chairs.
        Act::GoOn(nr) => match (book.slot(nr).cloned(), wishes.folder.slot(nr)) {
            (Some(slot), Some(file)) => {
                wishes.gather.write(Gather::Host {
                    port: net::PORT,
                    land: String::new(),
                    seed: book.seed,
                    name: book.who(),
                    computers: 0,
                    helpers: 0,
                    begin: None,
                    sides: Vec::new(),
                    goal: ug_level::GOAL,
                    load: Some((file, slot.chairs)),
                });
            }
            _ => ring = Ring::Refused,
        },
        Act::Land => {
            if let Some(wish) = land_of(game) {
                gather::wish(game, wish);
            }
        }
        Act::Goal => {
            if let Some(wish) = goal_of(game) {
                gather::wish(game, wish);
            }
        }
        Act::Side(seat) => {
            if let Some(wish) = side_of(game, seat) {
                gather::wish(game, wish);
            }
        }
        Act::Away(seat) => {
            if let Some(wish) = away_of(game, seat) {
                gather::wish(game, wish);
            }
        }
        Act::Second(keeper, on) => {
            if game.table.as_ref().is_some_and(|t| t.hosts()) {
                gather::wish(game, net::Wish::Second { keeper: Keeper(keeper), on });
            }
        }
        Act::Join => {
            let address = book.address.trim().to_owned();
            if address.is_empty() {
                ring = Ring::Refused;
            } else {
                ask_join(wishes, book.who(), address);
            }
        }
        Act::Recent(i) => {
            if let Some(address) = book.recent.get(i).cloned() {
                book.address = address.clone();
                ask_join(wishes, book.who(), address);
            }
        }
        Act::Rejoin => {
            if let Some(address) = menu.wants.last.clone() {
                ask_join(wishes, book.who(), address);
            }
        }
        Act::Ready => gather::wish(game, net::Wish::Ready(!book.lobby.ready)),
        Act::Sit(seat) => gather::wish(game, net::Wish::Sit(seat)),
        Act::Chair(seat) => {
            if let Some(wish) = chair(game, seat) {
                gather::wish(game, wish);
            }
        }
        Act::Raids => {
            let on = game.room().is_some_and(|r| !r.raids);
            gather::retune(game, None, None, Some(on));
        }
        Act::Lobby => gather::wish(game, net::Wish::End),
        Act::Begin if book.page == Page::Table => gather::wish(game, net::Wish::Begin),
        Act::Harder if book.page == Page::Table => {
            let now = game.room().map_or(0, |r| Difficulty::ALL.iter().position(|d| *d == r.difficulty).unwrap_or(0));
            let next = Difficulty::ALL[(now + 1) % Difficulty::ALL.len()];
            gather::retune(game, None, Some(next), None);
        }
        Act::Harder => {
            let now = Difficulty::ALL.iter().position(|d| *d == book.difficulty).unwrap_or(0);
            book.difficulty = Difficulty::ALL[(now + 1) % Difficulty::ALL.len()];
        }
        Act::Begin => {
            if let Some((level, _)) = book.levels.get(book.level) {
                wishes.start.write(StartGame { level: ug_level::key_with(level, book.difficulty), seed: book.seed });
            }
        }
        // A shared world is begun anew by its host, and by nobody else. A game that was shared and is alone now starts alone.
        Act::Again | Act::Next if game.shared() => {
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
            // A shared game that ended while we played is left standing still: time goes on again, alone.
            if !game.shared() && game.speed == 0 {
                game.set_speed(100);
            }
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
            // A shared game that its host plays is saved as it stands, with its chairs, to go on with later. Nobody else saves.
            let hosting = game.shared() && !game.guest() && game.room().is_some_and(|r| r.playing);
            // A host's shared game has its own place, so that a solo game left before is not written over.
            if book.keeps && game.sim.over.is_none() && (!game.shared() || hosting) {
                menu.leaving = Some(line_of(game));
                let place = if game.shared() { files::TABLE } else { files::LEFT };
                wishes.save.write(SaveGame(place));
            }
            if game.shared() {
                game.leave(wishes.real.elapsed());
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
