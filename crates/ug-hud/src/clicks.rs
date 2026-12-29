//! What the buttons do.

use crate::{
    desk::Desk,
    make::{Tab, activity},
    panes::{Board, Panes},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use ug_canvas::Plot;
use ug_contract::{Creature, CreatureId, Driver, Fate, Goods, HEROES, KindId, Order, RoomKind, SpellKind};
use ug_text::Lang;
use ug_view::{Game, LookAt, Mode, Mouse, Options, Pointer, Ring, Tool, TownView, middle, place};

/// The meaning of a click on a board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Do {
    Tab(Tab),
    Take(Tool),
    Study(Goods),
    /// The next one of a kind.
    Next(KindId),
    /// Takes the best free one of a kind in the hand, from wherever it is.
    Grab(KindId),
    /// The next hero one can see.
    NextHero,
    Refuse(KindId, bool),
    Find(CreatureId),
    Judge(CreatureId, Fate),
    Rule(Fate),
    /// More prisoners.
    Page,
    Map,
    TownMap,
    Speed(u32),
    /// Messages by number.
    Look(u32),
    Drop(u32),
    NoNote,
    Pick(CreatureId),
    Eyes(CreatureId),
    Scold(CreatureId),
    /// The list of the others at a shared table.
    Fold,
    Close,
}

#[derive(SystemParam)]
pub(crate) struct Input<'w> {
    mouse: Res<'w, Mouse>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mode: Res<'w, Mode>,
    time: Res<'w, Time>,
}
#[derive(SystemParam)]
pub(crate) struct Reach<'w> {
    game: ResMut<'w, Game>,
    tool: ResMut<'w, Tool>,
    town: ResMut<'w, TownView>,
    look: MessageWriter<'w, LookAt>,
    ring: MessageWriter<'w, Ring>,
    options: Res<'w, Options>,
    time: Res<'w, Time>,
}

pub(crate) fn hands(input: Input, mut reach: Reach, mut desk: ResMut<Desk>, mut panes: ResMut<Panes>, mut pointer: ResMut<Pointer>) {
    let (desk, panes) = (&mut *desk, &mut *panes);
    // `awake`: a click that closed a menu is not meant for us too. After loading, the pointer still speaks of the old map.
    let ours = *input.mode == Mode::Play && desk.awake && desk.round == Some(reach.game.round);
    if !ours || reach.game.eyes().is_some() {
        desk.point(None, input.time.elapsed_secs());
        desk.scrolls = false;
        return;
    }
    let left = input.buttons.just_pressed(MouseButton::Left);
    let right = input.buttons.just_pressed(MouseButton::Right);
    let dots = input.mouse.0.map(|m| panes.dots(m));

    for (key, tab) in [(KeyCode::F4, Tab::Creatures), (KeyCode::F6, Tab::Cells)] {
        if input.keys.just_pressed(key) {
            desk.open(tab);
            reach.ring.write(Ring::Open);
        }
    }

    // While a rectangle is drawn on the floor, the boards let the mouse pass.
    let over = dots.filter(|_| pointer.from.is_none()).and_then(|p| panes.at(p));
    pointer.on_panel = pointer.on_panel || over.is_some() || desk.scrolls;
    let mut lit = None;
    for (i, pane) in panes.all.iter_mut().enumerate() {
        let hit = over.filter(|o| o.0 == i && !desk.scrolls).and_then(|o| o.1);
        let news = pane.light(hit);
        let button = hit.and_then(|h| pane.sheet.hits.get(h));
        if let Some(b) = button {
            lit = Some((b.act, b.alt));
            if news && b.act.is_some_and(|a| a != Do::Map) {
                reach.ring.write(Ring::Hover);
            }
        }
    }
    desk.point(over.and_then(|(i, hit)| Some((i, hit?))), input.time.elapsed_secs());

    if !input.buttons.pressed(MouseButton::Left) {
        desk.scrolls = false;
    }
    if desk.scrolls
        && let (Some(p), Some(plot)) = (dots, panes.pane(Board::Plot))
    {
        scroll(p - plot.at, desk, &mut reach);
    }
    if over.is_none() {
        if left && *reach.tool == Tool::Hand {
            choose(&pointer, desk, &reach.game);
        }
        return;
    }
    let act = lit.and_then(|(act, alt)| if left { act } else { alt.filter(|_| right) });
    if let Some(act) = act {
        carry_out(act, desk, &mut reach);
        desk.stale = true;
        if act == Do::Map
            && let (Some(p), Some(plot)) = (dots, panes.pane(Board::Plot))
        {
            scroll(p - plot.at, desk, &mut reach);
        }
    }
}

/// Clicks on the world stay with `ug-control`; we only note on whom.
fn choose(pointer: &Pointer, desk: &mut Desk, game: &Game) {
    let w = &game.sim;
    if let Some(id) = pointer.creature {
        desk.chosen = Some(id);
        if w.creatures.get(id).is_some_and(|c| c.captive.is_some_and(|p| p.of == game.me)) {
            desk.open(Tab::Cells);
        }
    } else if let Some((_, room)) = pointer.tile.and_then(|t| w.room_at(t))
        && room.owner == game.me
        && room.kind == RoomKind::Cells
    {
        desk.open(Tab::Cells);
    }
    desk.stale = true;
}

/// The camera goes to the place on the map.
fn scroll(at: IVec2, desk: &Desk, reach: &mut Reach) {
    let (side, map) = (Plot::<Do>::SIDE, reach.game.map());
    let (wide, high) = (desk.map.wide.max(1) as i32, desk.map.high.max(1) as i32);
    let corner = IVec2::new(Plot::<Do>::MAP.x + (side - wide) / 2, Plot::<Do>::MAP.y + (side - high) / 2);
    let p = at - corner;
    let (x, y) = (p.x.clamp(0, wide - 1) * i32::from(map.w) / wide, p.y.clamp(0, high - 1) * i32::from(map.h) / high);
    if let Some(t) = map.at(x, y) {
        reach.look.write(LookAt(middle(t)));
    }
}

/// Heroes on their feet whom the player can see; first those who are on the way home with a map.
pub(crate) fn heroes(game: &Game) -> Vec<CreatureId> {
    let there = |c: &Creature| c.keeper == HEROES && c.about() && game.sees(c.tile());
    let mut all: Vec<(bool, CreatureId)> =
        game.sim.creatures.iter().filter(|(_, c)| there(c)).map(|(id, c)| (!c.raid.going_home, id)).collect();
    all.sort_unstable();
    all.into_iter().map(|(_, id)| id).collect()
}

/// Whom one would send to the front: not those who are there already, idle ones before busy ones, then the highest level.
fn best(game: &Game, kind: KindId) -> Option<CreatureId> {
    // Time may stand still: whoever is ordered into the hand is as good as in it.
    let ordered = |id: CreatureId| game.ordered().any(|o| matches!(*o, Order::PickUp { creature } if creature == id));
    let free = |c: &Creature| !c.gone && !matches!(c.driver, Driver::Hand | Driver::Down | Driver::Fight | Driver::Player | Driver::Captive);
    let mine = |c: &Creature| c.kind == kind && c.keeper == game.me && c.captive.is_none();
    let all = game.sim.creatures.iter().filter(|(id, c)| mine(c) && free(c) && !ordered(*id));
    all.max_by_key(|(_, c)| (activity(c) >= 2, c.level)).map(|(id, _)| id)
}

fn carry_out(act: Do, desk: &mut Desk, reach: &mut Reach) {
    let mut ring = Ring::Click;
    let game = &mut *reach.game;
    let find = |game: &Game, id: CreatureId| game.sim.creatures.get(id).map(|c| place(c.walk.at));
    match act {
        Do::Tab(tab) => {
            ring = Ring::Open;
            desk.open(tab);
        }
        Do::Take(tool) => *reach.tool = if *reach.tool == tool { Tool::Hand } else { tool },
        Do::Study(what) => game.order(Order::Study { what }),
        Do::Next(kind) => {
            let mine = |c: &Creature| c.kind == kind && c.keeper == game.me && c.captive.is_none() && c.driver != Driver::Hand;
            let all: Vec<CreatureId> = game.sim.creatures.iter().filter(|(_, c)| mine(c)).map(|(id, _)| id).collect();
            let next = all.iter().find(|id| desk.chosen.is_some_and(|c| **id > c)).or(all.first()).copied();
            if let Some(id) = next {
                desk.chosen = Some(id);
                reach.look.write_batch(find(game, id).map(LookAt));
            }
        }
        Do::Grab(kind) => match best(game, kind) {
            Some(creature) => game.order(Order::PickUp { creature }),
            None => {
                ring = Ring::Refused;
                let lang = if reach.options.danish { Lang::Danish } else { Lang::English };
                desk.log.refuse(reach.time.elapsed_secs(), "list.nobody", lang);
            }
        },
        Do::NextHero => {
            let all = heroes(game);
            let at = all.iter().position(|id| desk.chosen == Some(*id)).map_or(0, |i| i + 1);
            if let Some(id) = all.get(at).or(all.first()).copied() {
                desk.chosen = Some(id);
                reach.look.write_batch(find(game, id).map(LookAt));
            }
        }
        Do::Refuse(kind, on) => game.order(Order::Refuse { kind, on }),
        Do::Find(id) => {
            desk.chosen = Some(id);
            reach.look.write_batch(find(game, id).map(LookAt));
        }
        Do::Judge(captive, fate) => game.order(Order::Judge { captive, fate }),
        Do::Rule(fate) => game.order(Order::CellRule { fate }),
        Do::Page => desk.page += 1,
        Do::Map => desk.scrolls = true,
        Do::Fold => {
            desk.folded = !desk.folded;
            desk.stale = true;
        }
        Do::TownMap => {
            reach.town.0 = !reach.town.0;
            ring = if reach.town.0 { Ring::Open } else { Ring::Close };
            desk.map_at = 0.0;
        }
        // Only the host of a shared game chooses how fast; anybody may stop time and let it go on.
        Do::Speed(speed) if speed > 0 && game.speed > 0 && speed != game.speed && !game.sets_speed() => ring = Ring::Refused,
        Do::Speed(speed) => game.set_speed(speed),
        Do::Look(nr) => {
            let item = desk.log.items.iter_mut().find(|i| i.nr == nr);
            if let Some(item) = item {
                item.read = true;
                // Whoever it is about may have walked on since.
                let there = item.who.and_then(|id| find(game, id)).or(item.at.map(middle));
                if let Some(id) = item.who.filter(|id| game.sim.creatures.get(*id).is_some()) {
                    desk.chosen = Some(id);
                }
                reach.look.write_batch(there.map(LookAt));
            }
        }
        Do::Drop(nr) => {
            ring = Ring::Close;
            desk.log.items.retain(|i| i.nr != nr);
        }
        Do::NoNote => {
            ring = Ring::Close;
            desk.log.next_note();
        }
        Do::Pick(creature) => game.order(Order::PickUp { creature }),
        Do::Eyes(id) => {
            if let Some(at) = game.sim.creatures.get(id).map(|c| c.tile()) {
                game.order(Order::Cast { spell: SpellKind::Possess, at, whom: Some(id) });
            }
        }
        Do::Scold(creature) => game.order(Order::Scold { creature }),
        Do::Close => {
            ring = Ring::Close;
            desk.chosen = None;
        }
    }
    reach.ring.write(ring);
}
