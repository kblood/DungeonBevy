//! The running game and its clock. Alone the clock is here; in a shared game the table runs the ticks.

use bevy::prelude::*;
use std::{path::PathBuf, time::Duration};
use ug_contract::{ANYBODY, Command, CreatureId, Event, HEROES, HZ, Keeper, Map, Order, Pos, Rules, Tile, World};
use ug_net::{Phase, Room, Table, Who, Why, Wish};
use ug_rules::Sheet;

/// A world at the table that is this much older than the one before is another game, not the same one mended.
const MENDED: u32 = 30 * HZ;

/// Where the lantern of the other person in my dungeon hangs now, its middle; None while it is not there. `ug-control` sets it and
/// `ug-figures` hangs the bodies of their hand under it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Beside(pub Option<Vec3>);

/// Everybody reads it. Written only here and through [`Game::order`].
#[derive(Resource)]
pub struct Game {
    pub sim: ug_contract::World,
    pub rules: Rules,
    /// By [`ug_contract::KindId`]: lengths of clips, colours and bones of attacks. `None` while the model does not exist yet.
    pub sheets: Vec<Option<Sheet>>,
    /// Whose dungeon the player has.
    pub me: Keeper,
    /// Which of the people of that dungeon the player is: 1 for whoever helps in somebody else's, else 0.
    pub person: u8,
    /// What happened in the ticks of this frame, in order.
    pub events: Vec<Event>,
    /// 0 to 1: how far the time of the picture is between the last tick and the next, for [`crate::between`].
    pub part: f32,
    /// Hundredths: 0 stands still (orders are carried out when it goes on), 50, 100, 200, 300. Set it with [`Game::set_speed`];
    /// in a shared game it only says what the room does.
    pub speed: u32,
    /// Another number for another game: drop everything you have drawn and draw all anew when it changes.
    pub round: u32,
    /// Moves only for another game, not when the same one comes anew from the host: what the player has planned lasts until then.
    pub land: u32,
    pub level: String,
    /// Every order of the player so far, for replays. Stays empty in a shared game.
    pub played: Vec<Command>,
    /// The shared game, if there is one. Whoever opens or joins one puts it here; leaving is [`Game::leave`].
    pub table: Option<Table>,
    /// What the table had to say in this frame.
    pub notices: Vec<ug_net::Notice>,
    /// Set in the one frame in which the table ended by itself.
    pub ended: Option<Why>,
    /// The world is the one of the table: it has begun.
    together: bool,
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
            person: 0,
            events: Vec::new(),
            part: 0.0,
            speed: 100,
            round: 0,
            land: 0,
            level,
            played: Vec::new(),
            table: None,
            notices: Vec::new(),
            ended: None,
            together: false,
            ahead: 0.0,
        }
    }
    /// The only way to change the game.
    pub fn order(&mut self, order: Order) {
        if let Some(table) = &mut self.table {
            // It reaches the queue of everybody in the same tick.
            table.order(order);
            return;
        }
        // Alone nobody else is here to give the dungeon up.
        let person = if order == Order::GiveUp { 0 } else { self.person };
        let command = Command { tick: self.sim.tick + 1, by: self.me, person, order };
        self.played.push(command);
        self.sim.queue.push(command);
    }
    /// My orders that are not carried out yet, the oldest first: those in the queue and those still on their way to it.
    pub fn ordered(&self) -> impl DoubleEndedIterator<Item = &Order> {
        let me = (self.me, self.person);
        let queued = self.sim.queue.iter().filter(move |c| (c.by, c.person) == me).map(|c| &c.order);
        queued.chain(self.table.as_ref().map_or(&[][..], Table::under_way))
    }
    /// The creature I look through. At a table letting go takes a moment, or waits for somebody else's pause; my own view does not.
    pub fn eyes(&self) -> Option<CreatureId> {
        let eyes = self.mine().magic.eyes_of(self.person).filter(|id| self.sim.creatures.get(*id).is_some())?;
        let let_go = self.table.is_some() && self.ordered().any(|o| *o == Order::Release);
        (!let_go).then_some(eyes)
    }
    /// 0 stops time, anything else lets it go on. At a table anybody may do both, but only the host says how fast.
    pub fn set_speed(&mut self, speed: u32) {
        let Some(table) = &mut self.table else {
            self.speed = speed;
            return;
        };
        if speed == 0 {
            table.wish(Wish::Pause(true));
            return;
        }
        if table.hosts() {
            table.wish(Wish::Speed(speed));
        }
        table.wish(Wish::Pause(false));
    }
    /// Whether how fast time goes is mine to say.
    pub fn sets_speed(&self) -> bool {
        !self.guest()
    }
    pub fn shared(&self) -> bool {
        self.table.is_some()
    }
    /// At somebody else's table.
    pub fn guest(&self) -> bool {
        self.table.as_ref().is_some_and(|t| !t.hosts())
    }
    pub fn room(&self) -> Option<&Room> {
        self.table.as_ref()?.room()
    }
    /// The host's world is on the way.
    pub fn fetching(&self) -> bool {
        self.table.as_ref().is_some_and(|t| t.phase() == Phase::Fetching)
    }
    /// Ticks between two orders that only say where somebody is heading: at a table more than one a turn would be wasted.
    pub fn steer_gap(&self) -> u32 {
        if self.shared() { ug_net::TURN } else { 1 }
    }
    /// How fast pictures and sounds move, 1 is the usual: the menu over a shared game stops nothing.
    pub fn pace(&self, mode: Mode) -> f32 {
        match mode {
            Mode::Title | Mode::Over => 1.0,
            Mode::Paused if !self.shared() => 0.0,
            Mode::Play | Mode::Paused => self.speed as f32 / 100.0,
        }
    }
    /// The host begins the shared game anew. False for anybody else, and while a person is missing or not ready: the table
    /// would not listen.
    pub fn begin_again(&mut self) -> bool {
        let away = |who: &Who| matches!(who, Who::Person { ready: false, .. } | Who::Person { here: false, .. });
        let all = self.room().is_some_and(|r| !r.seats.iter().any(|s| away(&s.who)));
        let table = self.table.as_mut().filter(|t| all && t.hosts());
        table.map(|t| t.wish(Wish::Begin)).is_some()
    }
    /// Says goodbye and throws the table away, if there is one. `now` as in [`Table::frame`].
    pub fn leave(&mut self, now: Duration) {
        if let Some(mut table) = self.table.take() {
            table.leave();
            table.frame(now, &mut self.sim, &self.rules);
            // The room's clock went with it.
            (self.together, self.speed) = (false, 100);
        }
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
    /// Where my hand is over the land, for the other person in my dungeon. Nothing happens alone.
    pub fn point(&mut self, at: Option<Pos>) {
        if let Some(table) = &mut self.table {
            table.point(at);
        }
    }
    /// Where the hand of the other person in my dungeon is over the land, if it is there.
    pub fn beside(&self) -> Option<Pos> {
        self.table.as_ref()?.beside()
    }
    /// Whom I hold, the last one taken last, and how much gold. The other person in my dungeon has a hand of their own.
    pub fn hand(&self) -> &[CreatureId] {
        self.mine().magic.hand_of(self.person)
    }
    pub fn hand_gold(&self) -> u32 {
        self.mine().magic.gold_of(self.person)
    }
    pub fn hand_full(&self) -> bool {
        !self.hand().is_empty() || self.hand_gold() > 0
    }
    /// Whether this refusal is an answer to me.
    pub fn refuses_me(&self, by: Keeper, person: u8) -> bool {
        by == self.me && (person == self.person || person == ANYBODY)
    }
    /// The others in this dungeon are gone: what they held is let go.
    fn others_let_go(&mut self) {
        for person in (0..self.mine().magic.persons()).filter(|p| *p != self.person) {
            for order in ug_level::let_go(&self.sim, self.me) {
                self.sim.queue.push(Command { tick: self.sim.tick + 1, by: self.me, person, order });
            }
        }
    }
    fn begin(&mut self, sim: ug_contract::World) {
        self.level.clone_from(&sim.story.level);
        (self.me, self.person) = (whose(&sim), 0);
        self.sim = sim;
        self.others_let_go();
        self.events.clear();
        self.played.clear();
        (self.part, self.ahead, self.speed) = (0.0, 0.0, 100);
        self.round += 1;
        self.land += 1;
    }
    /// A frame at a shared table, in every mode: the others don't stop for my menu. Gives what the program shows then.
    fn at_table(&mut self, now: Duration, mut mode: Mode) -> Mode {
        let Some(table) = &mut self.table else { return mode };
        // The game on the screen, to tell its own world sent anew from another one.
        let was = (self.together && self.sim.over.is_none(), self.sim.seed, self.sim.tick);
        let frame = table.frame(now, &mut self.sim, &self.rules);
        let (phase, me, person) = (table.phase(), table.me(), table.person());
        let going = table.room().filter(|r| r.paused.is_none() && phase == Phase::Playing).map_or(0, |r| r.speed);
        if frame.fresh {
            let (running, seed, tick) = was;
            let mended = running && self.sim.seed == seed && self.sim.story.level == self.level && self.sim.tick + MENDED >= tick;
            self.land += u32::from(!mended);
            self.together = true;
            self.level.clone_from(&self.sim.story.level);
            self.played.clear();
            self.round += 1;
            if matches!(mode, Mode::Title | Mode::Over) {
                mode = Mode::Play;
            }
        }
        for notice in &frame.notices {
            if let ug_net::Notice::Mended(part) = notice {
                warn!("out of step with the host, first at {part}");
            }
        }
        (self.events, self.part, self.notices) = (frame.events, frame.part, frame.notices);
        if let Phase::Ended(why) = phase {
            self.go_on_alone(why, mode);
            return mode;
        }
        self.speed = going;
        if self.together {
            self.me = me.unwrap_or(self.me);
            self.person = person.unwrap_or(self.person);
            if phase == Phase::Waiting {
                // Everybody back to the table.
                self.together = false;
                return Mode::Title;
            }
            if self.sim.over.is_some() && matches!(mode, Mode::Play | Mode::Paused) {
                mode = Mode::Over;
            }
        }
        mode
    }
    /// The table is gone. Nothing is lost: the game stands still here, and the computer takes the other persons' dungeons.
    fn go_on_alone(&mut self, why: Why, mode: Mode) {
        self.table = None;
        self.ended = Some(why);
        self.ahead = self.part;
        if !std::mem::take(&mut self.together) || mode == Mode::Title {
            // Nothing of theirs is on the screen: the game behind it is as before.
            self.speed = 100;
            return;
        }
        // As an order: the rules then also let go of what the person held on to, when time goes on.
        for k in (0..HEROES.0).map(Keeper) {
            if k != self.me && persons(&self.sim, k) {
                self.sim.send(k, Order::Computer { on: true });
            }
        }
        self.others_let_go();
        self.speed = 0;
    }
}
/// Whose dungeon a loaded world is played as: alone the first; a saved shared game may have been left by somebody else.
fn whose(sim: &World) -> Keeper {
    if sim.company.alone() {
        return Keeper(0);
    }
    // Who is about to be handed to the computer, in a game saved while it stood still, is no person any more.
    let going = |k: Keeper| sim.queue.iter().any(|c| c.by == k && c.order == Order::Computer { on: true });
    (0..HEROES.0).map(Keeper).find(|k| persons(sim, *k) && !going(*k)).unwrap_or(Keeper(0))
}
/// Whether this dungeon is in the game with a person at its head.
fn persons(sim: &World, k: Keeper) -> bool {
    sim.keepers.get(usize::from(k.0)).is_some_and(|s| s.plays && s.computer.is_none())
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
    real: Res<Time<Real>>,
    mut start: MessageReader<StartGame>,
    mut save: MessageReader<SaveGame>,
    mut load: MessageReader<LoadGame>,
    mut quit: MessageReader<QuitToTitle>,
    mut notice: MessageWriter<Notice>,
) {
    for s in start.read() {
        // A game of one's own: whoever asks for it has left the others.
        game.leave(real.elapsed());
        let sim = ug_level::start(&s.level, s.seed, &game.rules);
        game.begin(sim);
        *mode = Mode::Play;
    }
    for s in save.read() {
        if game.guest() {
            notice.write(Notice("net.save.failed".into()));
            continue;
        }
        let done = folder.slot(s.0).is_some_and(|file| {
            let _ = file.parent().map(std::fs::create_dir_all);
            // First beside the old one: who loses power now keeps that.
            let new = file.with_extension("new");
            std::fs::write(&new, ug_level::save(&game.sim)).and_then(|()| std::fs::rename(&new, file)).is_ok()
        });
        notice.write(Notice(if done { "notice.saved" } else { "notice.save-failed" }.into()));
    }
    for l in load.read() {
        if game.shared() {
            notice.write(Notice("net.load.failed".into()));
            continue;
        }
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
        game.leave(real.elapsed());
        *mode = Mode::Title;
    }
}

/// Lets the simulation catch up with the clock, at most three ticks a frame and nine at three times the speed. At a table the
/// table does that, whatever is on the screen.
pub(crate) fn tick(mut game: ResMut<Game>, mut mode: ResMut<Mode>, time: Res<Time>, real: Res<Time<Real>>) {
    let game = &mut *game;
    game.events.clear();
    game.notices.clear();
    game.ended = None;
    if game.table.is_some() {
        let shown = game.at_table(real.elapsed(), *mode);
        mode.set_if_neq(shown);
        return;
    }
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
