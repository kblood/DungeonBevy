//! What the mouse buttons do.

use crate::{Input, Live, eyes_of, plans::Plans, solid};
use bevy::prelude::*;
use ug_contract::{CreatureId, Driver, Keeper, Latch, Order, RoomKind, SpellKind, ThingKind, Tile, Why, World};
use ug_view::{Game, Pointer, Ring, Tool, WALL};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Task {
    /// To dig, or no longer.
    Mark(bool),
    Build(RoomKind),
    Sell,
}
/// The rectangle that is being drawn, and what the lantern has to tell.
#[derive(Resource, Default)]
pub(crate) struct Drag {
    pub task: Option<Task>,
    pub from: Tile,
    pub to: Tile,
    /// Height of the level the rectangle lies on.
    high: f32,
    /// Seconds the lantern still shakes.
    pub scold: f32,
}
impl Drag {
    pub fn going(&self) -> bool {
        self.task.is_some()
    }
    pub fn stop(&mut self) {
        self.task = None;
    }
    /// Height of the level the rectangle lies on.
    pub fn level(&self) -> Option<f32> {
        self.task.map(|_| self.high)
    }
    fn begin(&mut self, task: Task, at: Tile, high: f32) {
        (self.task, self.from, self.to, self.high) = (Some(task), at, at, high);
    }
}

pub(crate) fn within(t: Tile, a: Tile, b: Tile) -> bool {
    (a.x.min(b.x)..=a.x.max(b.x)).contains(&t.x) && (a.y.min(b.y)..=a.y.max(b.y)).contains(&t.y)
}
pub(crate) fn rectangle(a: Tile, b: Tile) -> impl Iterator<Item = Tile> {
    (a.y.min(b.y)..=a.y.max(b.y)).flat_map(move |y| (a.x.min(b.x)..=a.x.max(b.x)).map(move |x| Tile::new(x, y)))
}
/// Doors, traps and blueprints of mine in a rectangle.
pub(crate) fn devices(w: &World, me: Keeper, a: Tile, b: Tile) -> impl Iterator<Item = (Tile, &ThingKind)> {
    w.things
        .iter()
        .filter(move |(_, t)| t.owner == me && !t.gone && within(t.at.tile(), a, b))
        .filter(|(_, t)| matches!(t.kind, ThingKind::Door { .. } | ThingKind::Trap { .. } | ThingKind::Blueprint { .. }))
        .map(|(_, t)| (t.at.tile(), &t.kind))
}

pub(crate) fn tools(
    time: Res<Time>,
    input: Input,
    live: Res<Live>,
    mut game: ResMut<Game>,
    mut pointer: ResMut<Pointer>,
    mut tool: ResMut<Tool>,
    mut drag: ResMut<Drag>,
    mut plans: ResMut<Plans>,
    mut ring: MessageWriter<Ring>,
) {
    drag.scold = (drag.scold - time.delta_secs()).max(0.0);
    if !live.on || eyes_of(&game).is_some() {
        drag.stop();
        pointer.from = None;
        return;
    }
    // A worker comes to the Ember, wherever the mouse is.
    if *tool == Tool::Cast(SpellKind::CallWorker) {
        if let Some(at) = game.sim.core(game.me) {
            game.order(Order::Cast { spell: SpellKind::CallWorker, at, whom: None });
        }
        *tool = Tool::Hand;
        return;
    }
    let left = input.buttons.just_pressed(MouseButton::Left);
    let right = input.buttons.just_pressed(MouseButton::Right);

    if let Some(task) = drag.task {
        let fits = match task {
            Task::Mark(_) => *tool == Tool::Hand,
            Task::Build(room) => *tool == Tool::Build(room),
            Task::Sell => *tool == Tool::Sell,
        };
        if right || !fits {
            drag.stop();
            pointer.from = None;
            return;
        }
        if let Some(t) = pointer.tile {
            drag.to = t;
        }
        if !input.buttons.pressed(MouseButton::Left) {
            let (from, to) = (drag.from, drag.to);
            finish(&mut game, &mut plans, task, from, to);
            drag.stop();
            pointer.from = None;
        }
        return;
    }
    pointer.from = None;
    if pointer.on_panel {
        return;
    }
    if right {
        if *tool == Tool::Hand {
            shake(&mut game, &pointer, &mut drag, input.shift());
        } else {
            *tool = Tool::Hand;
            ring.write(Ring::Close);
        }
        return;
    }
    let Some(at) = pointer.tile.filter(|_| left) else { return };
    match *tool {
        Tool::Hand => {
            if let Some(on) = grasp(&mut game, &pointer, at, input.shift()) {
                // On the tops of the blocks, or on the floor when one draws from there into the earth.
                let high = if solid(&game, at) { WALL } else { 0.0 };
                drag.begin(Task::Mark(on), at, high);
                pointer.from = Some(at);
            }
        }
        Tool::Build(room) => {
            drag.begin(Task::Build(room), at, if solid(&game, at) { WALL } else { 0.0 });
            pointer.from = Some(at);
        }
        Tool::Sell => {
            drag.begin(Task::Sell, at, 0.0);
            pointer.from = Some(at);
        }
        // The order goes out even if the preview is red: the answer says why not.
        Tool::Place(what) => game.order(Order::Place { what, at }),
        Tool::Cast(spell) => {
            // Even a refused one goes out: the answer says why.
            let whom = aim(&game, spell, at, pointer.creature).unwrap_or(pointer.creature);
            game.order(Order::Cast { spell, at, whom });
            if spell == SpellKind::Possess {
                *tool = Tool::Hand;
            }
        }
        Tool::Flag => {
            let there = game.mine().magic.flag == Some(at);
            game.order(Order::Flag { at: (!there).then_some(at) });
            *tool = Tool::Hand;
        }
    }
}

/// Whom a spell would hit. In a crowd the one right under the mouse is often of the wrong side; then the nearest who fits is meant.
pub(crate) fn aim(game: &Game, spell: SpellKind, at: Tile, whom: Option<CreatureId>) -> Result<Option<CreatureId>, Why> {
    let may = |whom| ug_magic::allowed(&game.sim, &game.rules, game.me, spell, at, whom).map(|()| whom);
    may(whom).or_else(|why| if whom.is_some() { may(None).map_err(|_| why) } else { Err(why) })
}

fn finish(game: &mut Game, plans: &mut Plans, task: Task, from: Tile, to: Tile) {
    match task {
        // A click on bare floor: nothing was meant.
        Task::Mark(true) if from == to && !solid(game, from) => {}
        Task::Mark(on) => game.order(Order::Mark { from, to, on }),
        Task::Build(room) => plans.draw(game, room, from, to),
        Task::Sell => {
            let mine: Vec<Tile> = devices(&game.sim, game.me, from, to).map(|(t, _)| t).collect();
            // A click on a trap alone shall not be answered with "no room there".
            let rooms = game.sim.rooms.iter().any(|(_, r)| r.owner == game.me && r.tiles.iter().any(|t| within(*t, from, to)));
            let wiped = plans.wipe(game, from, to);
            if rooms || mine.is_empty() && !wiped {
                game.order(Order::Sell { from, to });
            }
            for at in mine {
                game.order(Order::Remove { at });
            }
        }
    }
}

/// Left click with the empty tool. Says whether a rectangle of marks begins, and whether they are set or taken away.
fn grasp(game: &mut Game, pointer: &Pointer, at: Tile, all: bool) -> Option<bool> {
    let me = game.me;
    let magic = &game.mine().magic;
    let (holds, gold) = (!magic.hand.is_empty(), magic.hand_gold > 0);
    if let Some(id) = pointer.creature
        && let Some(c) = game.sim.creatures.get(id).filter(|c| c.keeper == me && c.captive.is_none())
    {
        // Whoever clicks into a battle with a full hand wants to send help, not to take a fighter out of it.
        let order = if holds && c.driver == Driver::Fight {
            let there = c.tile();
            Order::Drop { at: if ug_magic::may_drop(&game.sim, me, there) { there } else { at }, all }
        } else {
            Order::PickUp { creature: id }
        };
        game.order(order);
        return None;
    }
    if solid(game, at) {
        let marked = game.map()[at].marked.has(me);
        return (marked || ug_land::markable(&game.sim, me, at)).then_some(!marked);
    }
    if holds {
        game.order(Order::Drop { at, all });
        return None;
    }
    if let Some(thing) = pointer.thing
        && game.sim.things.get(thing).is_some_and(|t| matches!(t.kind, ThingKind::Gold(_)))
    {
        game.order(Order::PickGold { thing });
        return None;
    }
    if gold {
        game.order(Order::Drop { at, all });
        return None;
    }
    let cell = &game.map()[at];
    if cell.latch != Latch::None && cell.owner == me {
        let on = cell.latch != Latch::Locked;
        game.order(Order::Lock { door: at, on });
        return None;
    }
    // One may begin on the floor and draw into the earth.
    Some(true)
}

/// Right click with the empty tool: lets the last one go, else shakes the lantern at whom it hangs over.
fn shake(game: &mut Game, pointer: &Pointer, drag: &mut Drag, all: bool) {
    let magic = &game.mine().magic;
    if !magic.hand.is_empty() || magic.hand_gold > 0 {
        if let Some(at) = pointer.tile {
            game.order(Order::Drop { at, all });
        }
    } else if let Some(id) = pointer.creature
        && game.sim.creatures.get(id).is_some_and(|c| c.keeper == game.me && c.captive.is_none())
    {
        game.order(Order::Scold { creature: id });
        drag.scold = 0.5;
    }
}
