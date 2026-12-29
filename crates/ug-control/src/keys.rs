//! The keyboard, except what moves the camera.

use crate::{Input, Live, camera::View, eyes_of, tools::Drag};
use bevy::{input::keyboard::Key, prelude::*};
use ug_contract::{Device, Event, Goods, Order, RoomKind, SpellKind};
use ug_view::{Game, LoadGame, Mode, Pointer, Ring, SaveGame, Tool, TownView, middle};

/// What the digits choose from. It follows the tool in hand, so HUD and keys need not tell each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    Rooms,
    Spells,
    Devices,
}
impl Group {
    /// On the keys F1, F2, F3.
    pub const ALL: [Group; 3] = [Group::Rooms, Group::Spells, Group::Devices];
}
pub fn group_of(tool: Tool) -> Group {
    match tool {
        Tool::Hand | Tool::Build(_) | Tool::Sell => Group::Rooms,
        Tool::Cast(_) | Tool::Flag => Group::Spells,
        Tool::Place(_) => Group::Devices,
    }
}
/// The tools of a group, in the order of the contract: the first is on the key 1, the tenth on 0, the eleventh on Shift + 1.
pub fn choice(group: Group) -> Vec<Tool> {
    match group {
        Group::Rooms => RoomKind::BUILT.into_iter().map(Tool::Build).collect(),
        Group::Spells => SpellKind::ALL.into_iter().map(Tool::Cast).collect(),
        Group::Devices => Device::ALL.into_iter().map(Tool::Place).collect(),
    }
}
/// Digit and whether Shift belongs to it, for the entry `nr` of a group, counted from 0.
pub fn key_name(nr: usize) -> Option<(char, bool)> {
    (nr < 20).then(|| (char::from(b'0' + ((nr + 1) % 10) as u8), nr >= 10))
}

fn known(game: &Game, tool: Tool) -> bool {
    let what = match tool {
        Tool::Build(r) => Goods::Room(r),
        Tool::Cast(s) => Goods::Spell(s),
        Tool::Place(d) => Goods::Device(d),
        Tool::Hand | Tool::Sell | Tool::Flag => return true,
    };
    game.mine().knows(what)
}

const DIGITS: [KeyCode; 10] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];
const SPEEDS: [u32; 4] = [50, 100, 200, 300];

/// Places of the last alarms, the newest last, and how many `G` has gone back.
#[derive(Default)]
pub(crate) struct Alarms {
    places: Vec<Vec3>,
    back: usize,
}

pub(crate) fn keys(
    input: Input,
    live: Res<Live>,
    pointer: Res<Pointer>,
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    mut tool: ResMut<Tool>,
    mut town: ResMut<TownView>,
    mut drag: ResMut<Drag>,
    mut view: ResMut<View>,
    mut ring: MessageWriter<Ring>,
    mut save: MessageWriter<SaveGame>,
    mut load: MessageWriter<LoadGame>,
    mut alarms: Local<Alarms>,
    mut resume: Local<u32>,
    mut opened: Local<bool>,
) {
    if live.new {
        *alarms = Alarms::default();
    }
    for e in &game.events {
        if let Event::Alarm(k, at, _) = e
            && *k == game.me
        {
            let at = middle(*at);
            alarms.places.retain(|p| p.distance(at) > 6.0);
            alarms.places.push(at);
            if alarms.places.len() > 8 {
                alarms.places.remove(0);
            }
            alarms.back = 0;
        }
    }
    if game.speed > 0 {
        *resume = game.speed;
    }
    if !live.on {
        return;
    }
    let keys = &input.keys;
    let hit = |k: KeyCode| keys.just_pressed(k);
    let sign = |wanted: &str| input.signs.get_just_pressed().any(|k| matches!(k, Key::Character(c) if c.as_str() == wanted));

    if hit(KeyCode::F5) {
        save.write(SaveGame(0));
    }
    if hit(KeyCode::F9) {
        load.write(LoadGame(0));
    }
    // By the letter on the key, not its place: they are elsewhere on a Danish keyboard.
    let faster = sign("+") || sign("=") && hit(KeyCode::Equal);
    if faster || sign("-") {
        if game.sets_speed() {
            let now = if game.speed == 0 { *resume } else { game.speed };
            let step = SPEEDS.iter().position(|s| *s >= now).unwrap_or(1);
            let step = if faster { (step + 1).min(SPEEDS.len() - 1) } else { step.saturating_sub(1) };
            game.set_speed(SPEEDS[step]);
            ring.write(Ring::Click);
        } else {
            ring.write(Ring::Refused);
        }
    }
    if eyes_of(&game).is_some() {
        return;
    }
    if hit(KeyCode::Space) {
        let to = if game.speed == 0 { (*resume).max(50) } else { 0 };
        game.set_speed(to);
        ring.write(Ring::Click);
    }
    if hit(KeyCode::Tab) && !keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        town.0 = !town.0;
        ring.write(if town.0 { Ring::Open } else { Ring::Close });
    }
    if hit(KeyCode::KeyH)
        && let Some(core) = game.sim.core(game.me)
    {
        view.go(middle(core));
    }
    if hit(KeyCode::KeyG) {
        let nr = alarms.places.len().checked_sub(1 + alarms.back);
        if let Some(at) = nr.and_then(|n| alarms.places.get(n)).copied() {
            view.go(at);
            alarms.back = (alarms.back + 1) % alarms.places.len();
        } else {
            ring.write(Ring::Refused);
        }
    }
    if hit(KeyCode::KeyP) {
        let mine = |c: &&ug_contract::Creature| c.keeper == game.me;
        let whom = pointer.creature.and_then(|id| Some((id, game.sim.creatures.get(id).filter(mine)?.tile())));
        if let Some((id, at)) = whom {
            game.order(Order::Cast { spell: SpellKind::Possess, at, whom: Some(id) });
        } else {
            ring.write(Ring::Refused);
        }
    }

    let mut chosen = None;
    // F1 takes the first of its group, and 1 after it shall not lay that down again.
    let just_opened = *opened;
    for (key, group) in [KeyCode::F1, KeyCode::F2, KeyCode::F3].into_iter().zip(Group::ALL) {
        if hit(key) {
            // CallWorker works at once, so it is not what opens the spells.
            chosen = Some(choice(group).into_iter().find(|t| known(&game, *t) && *t != Tool::Cast(SpellKind::CallWorker)));
            *opened = true;
        }
    }
    if let Some(nr) = DIGITS.iter().position(|k| hit(*k)) {
        let nr = nr + if input.shift() { 10 } else { 0 };
        chosen = Some(choice(group_of(*tool)).get(nr).copied().filter(|t| known(&game, *t)));
        *opened = false;
        if just_opened && chosen == Some(Some(*tool)) {
            chosen = None;
        }
    }
    if hit(KeyCode::KeyX) {
        chosen = Some(Some(Tool::Sell));
    }
    if hit(KeyCode::KeyF) {
        if *tool == Tool::Flag || game.mine().magic.flag.is_some() {
            game.order(Order::Flag { at: None });
            chosen = Some(Some(Tool::Hand));
        } else {
            chosen = Some(Some(Tool::Flag));
        }
    }
    match chosen {
        Some(Some(new)) => {
            drag.stop();
            // The same key again lays it down.
            *tool = if *tool == new { Tool::Hand } else { new };
            ring.write(Ring::Click);
        }
        Some(None) => {
            ring.write(Ring::Refused);
        }
        None => {}
    }

    if hit(KeyCode::Escape) {
        if drag.going() {
            drag.stop();
        } else if *tool != Tool::Hand {
            *tool = Tool::Hand;
            ring.write(Ring::Close);
        } else if town.0 {
            town.0 = false;
            ring.write(Ring::Close);
        } else {
            *mode = Mode::Paused;
            ring.write(Ring::Open);
        }
    }
}
