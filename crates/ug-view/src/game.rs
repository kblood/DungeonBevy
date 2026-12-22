//! The running game and its clock.

use bevy::prelude::*;
use std::path::PathBuf;
use ug_contract::{Command, Event, HZ, Keeper, Map, Order, Rules, Tile};
use ug_rules::Sheet;

/// Everybody reads it. Written only here and through [`Game::order`].
#[derive(Resource)]
pub struct Game {
    pub sim: ug_contract::World,
    pub rules: Rules,
    /// By [`ug_contract::KindId`]: lengths of clips, colours and bones of attacks. `None` while the model does not exist yet.
    pub sheets: Vec<Option<Sheet>>,
    /// Whose dungeon the player has.
    pub me: Keeper,
    /// What happened in the ticks of this frame, in order.
    pub events: Vec<Event>,
    /// 0 to 1: how far the time of the picture is between the last tick and the next, for [`crate::between`].
    pub part: f32,
    /// Hundredths: 0 stands still (orders are carried out when it goes on), 50, 100, 200, 300.
    pub speed: u32,
    /// Another number for another game: drop everything you have drawn and draw all anew when it changes.
    pub round: u32,
    pub level: String,
    /// Every order of the player so far, for replays.
    pub played: Vec<Command>,
    ahead: f32,
}
impl Game {
    pub fn new(assets: &std::path::Path) -> Game {
        let (rules, sheets) = ug_rules::load(assets);
        let level = ug_level::levels()[0].key.to_owned();
        let sim = ug_level::start(&level, 1, &rules);
        Game {
            sim,
            rules,
            sheets,
            me: Keeper(0),
            events: Vec::new(),
            part: 0.0,
            speed: 100,
            round: 0,
            level,
            played: Vec::new(),
            ahead: 0.0,
        }
    }
    /// The only way to change the game.
    pub fn order(&mut self, order: Order) {
        let command = Command { tick: self.sim.tick + 1, by: self.me, order };
        self.played.push(command);
        self.sim.queue.push(command);
    }
    pub fn map(&self) -> &Map {
        &self.sim.map
    }
    pub fn inside(&self, at: Vec3) -> Option<Tile> {
        let (x, y) = crate::tile_at(at)?;
        self.sim.map.at(x, y)
    }
    pub fn sees(&self, t: Tile) -> bool {
        self.sim.map[t].seen.has(self.me)
    }
    /// My own household.
    pub fn mine(&self) -> &ug_contract::KeeperState {
        self.sim.state(self.me)
    }
    fn begin(&mut self, sim: ug_contract::World) {
        self.level.clone_from(&sim.story.level);
        self.sim = sim;
        self.events.clear();
        self.played.clear();
        (self.part, self.ahead, self.speed) = (0.0, 0.0, 100);
        self.round += 1;
    }
}

/// What the program shows. `Paused` is the menu over the game.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Title,
    Play,
    Paused,
    Over,
}
/// Run condition for whatever only makes sense while there is a game on the screen.
pub fn in_game(mode: Res<Mode>) -> bool {
    *mode != Mode::Title
}

#[derive(Message, Clone, Debug)]
pub struct StartGame {
    pub level: String,
    pub seed: u64,
}
/// Slots 0 to 9; 0 is the quick save.
#[derive(Message, Clone, Copy, Debug)]
pub struct SaveGame(pub u8);
#[derive(Message, Clone, Copy, Debug)]
pub struct LoadGame(pub u8);
#[derive(Message, Clone, Copy, Debug)]
pub struct QuitToTitle;
/// Whether a save or load worked, for the HUD: key of a text.
#[derive(Message, Clone, Debug)]
pub struct Notice(pub String);

/// Where saves and options go; `None` for runs that play by themselves: they keep nothing.
#[derive(Resource, Clone, Debug, Default)]
pub struct Folder(pub Option<PathBuf>);
impl Folder {
    pub fn slot(&self, nr: u8) -> Option<PathBuf> {
        Some(self.0.as_ref()?.join(format!("save-{nr}.json")))
    }
}

pub(crate) fn manage(
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    folder: Res<Folder>,
    mut start: MessageReader<StartGame>,
    mut save: MessageReader<SaveGame>,
    mut load: MessageReader<LoadGame>,
    mut quit: MessageReader<QuitToTitle>,
    mut notice: MessageWriter<Notice>,
) {
    for s in start.read() {
        let sim = ug_level::start(&s.level, s.seed, &game.rules);
        game.begin(sim);
        *mode = Mode::Play;
    }
    for s in save.read() {
        let done = folder.slot(s.0).is_some_and(|file| {
            let _ = file.parent().map(std::fs::create_dir_all);
            // First beside the old one: who loses power now keeps that.
            let new = file.with_extension("new");
            std::fs::write(&new, ug_level::save(&game.sim)).and_then(|()| std::fs::rename(&new, file)).is_ok()
        });
        notice.write(Notice(if done { "notice.saved" } else { "notice.save-failed" }.into()));
    }
    for l in load.read() {
        let read = folder.slot(l.0).and_then(|f| std::fs::read(f).ok()).ok_or(String::new()).and_then(|b| ug_level::load(&b));
        match read {
            Ok(sim) => {
                game.begin(sim);
                *mode = Mode::Play;
            }
            Err(_) => {
                notice.write(Notice("notice.load-failed".into()));
            }
        }
    }
    if quit.read().count() > 0 {
        *mode = Mode::Title;
    }
}

/// Lets the simulation catch up with the clock, at most three ticks a frame and nine at three times the speed.
pub(crate) fn tick(mut game: ResMut<Game>, mut mode: ResMut<Mode>, time: Res<Time>) {
    let game = &mut *game;
    game.events.clear();
    if *mode != Mode::Play {
        return;
    }
    game.ahead += time.delta_secs().min(0.15) * game.speed as f32 / 100.0 * HZ as f32;
    while game.ahead >= 1.0 {
        game.ahead -= 1.0;
        game.events.extend(ug_sim::step(&mut game.sim, &game.rules));
    }
    game.part = game.ahead;
    if game.sim.over.is_some() {
        *mode = Mode::Over;
    }
}
