//! What the HUD remembers, and the system that shows it.

use crate::{
    chart,
    log::{HANGS, Log},
    make::{Make, Tab},
    panes::{Board, Entry, Model, Panes, dot_of, hang_up},
};
use bevy::prelude::*;
use ug_canvas::{Bubble, Picture, Tip};
use ug_contract::{CreatureId, Tile};
use ug_text::Lang;
use ug_view::{Bare, Game, Mode, Mouse, Notice, Options, Pointer, Rig, Screen, Tool, TownView};

#[derive(Resource, Default)]
pub(crate) struct Desk {
    pub tab: Tab,
    /// Of the prisoners.
    pub page: usize,
    /// Whom the player clicked on, and whom the mouse is on.
    pub chosen: Option<CreatureId>,
    hover: (Option<CreatureId>, f32),
    pub log: Log,
    /// The small map, and when it is drawn again.
    pub map: Picture,
    pub map_at: f32,
    /// Runs after the real number, so that one sees gold come and go.
    pub gold: u32,
    /// Fill in all boards anew in this frame; else ten times a second.
    pub stale: bool,
    next: f32,
    /// The game was running at the end of the last frame.
    pub awake: bool,
    /// The mouse is held down on the map.
    pub scrolls: bool,
    /// The list of the others at the table is folded to its title.
    pub folded: bool,
    /// Board and button under the mouse, and since when.
    over: (Option<(usize, usize)>, f32),
    /// The tile the mouse rests on.
    rest: (Option<Tile>, f32),
    tool: Tool,
    pub round: Option<u32>,
    size: IVec2,
}
impl Desk {
    pub fn open(&mut self, tab: Tab) {
        if self.tab != tab {
            (self.tab, self.page) = (tab, 0);
        }
        self.stale = true;
    }
    pub fn point(&mut self, over: Option<(usize, usize)>, now: f32) {
        if self.over.0 != over {
            self.over = (over, now);
        }
    }
}

/// Seconds the mouse must rest until words appear: on a button, on the world, and on a creature until its card opens.
const TIP: f32 = 0.35;
const TIP_WORLD: f32 = 0.8;
const CARD: f32 = 0.12;

pub(crate) fn show(
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    tool: Res<Tool>,
    town: Res<TownView>,
    pointer: Res<Pointer>,
    mouse: Res<Mouse>,
    (screen, bare): (Res<Screen>, Res<Bare>),
    rig: Res<Rig>,
    time: Res<Time>,
    mut notices: MessageReader<Notice>,
    mut desk: ResMut<Desk>,
    mut panes: ResMut<Panes>,
    mut images: ResMut<Assets<Image>>,
    mut sprites: Query<(&'static mut Transform, &'static mut Sprite, &'static mut Visibility), With<Board>>,
) {
    let (desk, panes) = (&mut *desk, &mut *panes);
    let now = time.elapsed_secs();
    let lang = if options.danish { Lang::Danish } else { Lang::English };
    if desk.round != Some(game.round) {
        *desk = Desk { round: Some(game.round), stale: true, gold: game.mine().stock.gold, ..Desk::default() };
    }
    desk.awake = *mode == Mode::Play;
    panes.dot = dot_of(screen.size, options.hud);
    let still = Entry { fall: 0, alpha: 1.0 };
    if bare.0 || matches!(*mode, Mode::Title | Mode::Over) {
        notices.clear();
        for pane in &mut panes.all {
            pane.set(None);
        }
        return hang_up(panes, screen.size, None, still, &mut images, &mut sprites);
    }

    desk.stale |= desk.log.hear(&game, lang, now);
    for Notice(key) in notices.read() {
        desk.log.notice(now, key, lang);
        desk.stale = true;
    }
    desk.stale |= desk.log.age(now) || options.is_changed() || town.is_changed();
    if desk.tool != *tool {
        desk.tool = *tool;
        if let Some(tab) = Tab::of(*tool) {
            desk.open(tab);
        }
        desk.stale = true;
    }
    let size = screen.size.as_ivec2() / panes.dot.max(1);
    if desk.size != size {
        desk.size = size;
        desk.stale = true;
    }

    // Whose card is open: the one under the mouse, else the one chosen.
    let eyes = game.eyes();
    let hover = pointer.creature.filter(|_| !pointer.on_panel && eyes.is_none());
    if desk.hover.0 != hover {
        desk.hover = (hover, now);
    }
    if desk.chosen.is_some_and(|id| game.sim.creatures.get(id).is_none()) {
        desk.chosen = None;
    }
    let shown = eyes.or(hover.filter(|_| now - desk.hover.1 > CARD)).or(desk.chosen);

    if now >= desk.map_at {
        desk.map_at = now + 0.25;
        desk.map = chart::draw(&game, &desk.log, town.0, rig.focus, now);
        desk.log.look(&game, lang, now);
        desk.log.forget(&game.sim.story.tasks);
    }
    if desk.stale || now >= desk.next {
        desk.stale = false;
        desk.next = now + 0.1;
        let gold = game.mine().stock.gold;
        let step = (gold.abs_diff(desk.gold) / 3).max(1);
        desk.gold = if gold > desk.gold { (desk.gold + step).min(gold) } else { desk.gold.saturating_sub(step).max(gold) };
        let make = Make { game: &game, desk, lang, tool: *tool, town: town.0, now, w: size.x, h: size.y };
        let free = panes.pane(Board::News).map_or(0, |p| p.at.y);
        let play = eyes.is_none();
        let card = shown.and_then(|id| make.card(id));
        panes.set(Board::Top, Some(Model::Top(make.top())));
        panes.set(Board::Town, Some(Model::Town(make.town())));
        panes.set(Board::Tasks, make.tasks().filter(|_| play).map(Model::Tasks));
        panes.set(Board::News, make.news(free).map(Model::News));
        panes.set(Board::Plot, play.then(|| Model::Plot(make.plot())));
        panes.set(Board::Bar, play.then(|| Model::Bar(make.bar())));
        panes.set(Board::Card, card.map(|c| Model::Card(Box::new(c))));
        panes.set(Board::Note, make.note().map(Model::Note));
        panes.set(Board::Guide, make.guide().filter(|_| play).map(Model::Guide));
        panes.set(Board::Players, make.players(make.desk.folded).map(Model::Players));
        panes.set(Board::Banner, desk.log.banner.as_ref().map(|b| Model::Banner(b.0.clone())));
    }

    let tile = pointer.tile.filter(|_| !pointer.on_panel && eyes.is_none());
    if desk.rest.0 != tile {
        desk.rest = (tile, now);
    }
    // What holds under the mouse now is more use than the answer to a click elsewhere.
    let tip = if let Some((key, true)) = pointer.say.filter(|_| *mode == Mode::Play) {
        Some(Tip { warn: ug_text::text(lang, key), ..Tip::default() })
    } else if let Some(said) = &desk.log.refused {
        Some(Tip { warn: said.text.clone(), ..Tip::default() })
    } else if let (Some((pane, hit)), since) = desk.over {
        let hit = panes.all.get(pane).filter(|p| p.seen()).and_then(|p| p.sheet.hits.get(hit));
        hit.filter(|h| now - since > TIP && !h.tip.is_empty()).map(|h| h.tip.clone())
    } else {
        let make = Make { game: &game, desk, lang, tool: *tool, town: town.0, now, w: size.x, h: size.y };
        let tile = tile.filter(|_| (TIP_WORLD..TIP_WORLD + 8.0).contains(&(now - desk.rest.1)) && *mode == Mode::Play);
        if let (Some(_), Some((key, _))) = (tile, pointer.say) {
            Some(Tip { body: ug_text::text(lang, key), ..Tip::default() })
        } else {
            tile.filter(|_| *tool == Tool::Hand && pointer.creature.is_none()).and_then(|t| make.place(t, pointer.thing))
        }
    };
    panes.set(Board::Tip, tip.map(|t| Model::Tip(Bubble(t))));

    let entry = desk.log.banner.as_ref().map_or(still, |(_, born)| {
        let age = now - born;
        let late = (1.0 - age / 0.3).clamp(0.0, 1.0);
        let alpha = (age / 0.2).min((HANGS - age) / 0.6).clamp(0.0, 1.0);
        Entry { fall: if options.calm { 0 } else { (late * late * 26.0) as i32 }, alpha }
    });
    hang_up(panes, screen.size, mouse.0, entry, &mut images, &mut sprites);
}
