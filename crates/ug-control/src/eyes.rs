//! Looking through a creature of mine and steering it.

use crate::{Input, Live, camera::View, eyes_of, point::height};
use bevy::prelude::*;
use ug_contract::{Creature, Order, Slot, Steer};
use ug_view::{Game, Mode, Ring, between};

/// Ticks a blow stays wanted, so that a short click is not lost between two ticks.
const WANTED: u32 = 4;

#[derive(Default)]
pub(crate) struct Sent {
    steer: Option<Steer>,
    tick: u32,
    strike: Option<(Slot, u32)>,
}

/// The place of the camera in its head.
pub(crate) fn stands(game: &Game, c: &Creature, look: Vec2, time: f32, calm: bool) -> Transform {
    let turn = Quat::from_rotation_y(look.x) * Quat::from_rotation_x(look.y);
    let ahead = Quat::from_rotation_y(look.x) * Vec3::NEG_Z;
    let mut at = between(c.walk.was, c.walk.at, game.part) + Vec3::Y * (height(game, c) * 0.88).clamp(0.35, 2.05) + ahead * 0.12;
    if !calm && c.walk.was != c.walk.at {
        at.y += (time * 11.0).sin() * 0.025;
    }
    Transform::from_translation(at).with_rotation(turn)
}

pub(crate) fn steer(
    input: Input,
    mode: Res<Mode>,
    live: Res<Live>,
    mut game: ResMut<Game>,
    mut view: ResMut<View>,
    mut ring: MessageWriter<Ring>,
    mut sent: Local<Sent>,
) {
    if *mode != Mode::Play {
        return;
    }
    let eyes = eyes_of(&game);
    if live.new || eyes.is_none() {
        *sent = Sent::default();
        return;
    }
    view.enter(eyes, &game);
    if !live.on {
        return;
    }
    if input.keys.just_pressed(KeyCode::Escape) || input.keys.just_pressed(KeyCode::KeyE) {
        game.order(Order::Release);
        if !game.shared() && game.speed == 0 {
            // Orders wait while time stands still, and nobody shall be locked into a head. At a table the view lets go by itself
            // ([`Game::eyes`]), so that somebody else's pause stays.
            game.set_speed(100);
        }
        ring.write(Ring::Close);
        return;
    }
    view.look.x -= input.motion.delta.x * 0.0024;
    view.look.y = (view.look.y - input.motion.delta.y * 0.0022).clamp(-1.2, 1.1);

    let tick = game.sim.tick;
    let slot = match () {
        _ if input.keys.pressed(KeyCode::Space) => Some(Slot::Special),
        _ if input.buttons.pressed(MouseButton::Right) => Some(Slot::B),
        _ if input.buttons.pressed(MouseButton::Left) => Some(Slot::A),
        _ => None,
    };
    if let Some(slot) = slot {
        sent.strike = Some((slot, tick + WANTED));
    } else if sent.strike.is_some_and(|(_, until)| tick >= until) {
        sent.strike = None;
    }

    use KeyCode::*;
    let axis = |more: [KeyCode; 2], less: [KeyCode; 2]| f32::from(input.any(more)) - f32::from(input.any(less));
    let turn = Quat::from_rotation_y(view.look.x);
    let ahead = turn * Vec3::NEG_Z;
    let go = Vec3::new(axis([KeyD, ArrowRight], [KeyA, ArrowLeft]), 0.0, axis([KeyS, ArrowDown], [KeyW, ArrowUp]));
    let go = turn * go.normalize_or_zero();
    let parts = |v: Vec3| ((v.x * 1024.0).round() as i16, (v.z * 1024.0).round() as i16);
    let now = Steer { go: parts(go), look: parts(ahead), strike: sent.strike.map(|s| s.0) };
    let send = match sent.steer {
        None => true,
        Some(old) if old == now => false,
        Some(old) if old.strike != now.strike || (old.go == (0, 0)) != (now.go == (0, 0)) => true,
        // Turning changes it all the time: once a tick is enough (once a turn at a table), and not for a hair's breadth.
        Some(old) => tick.abs_diff(sent.tick) >= game.steer_gap() && (apart(old.look, now.look) || apart(old.go, now.go)),
    };
    if send {
        game.order(Order::Steer(now));
        sent.steer = Some(now);
        sent.tick = tick;
    }
}
/// More than a degree and a half between two directions.
fn apart(a: (i16, i16), b: (i16, i16)) -> bool {
    let to = |v: (i16, i16)| Vec2::new(v.0.into(), v.1.into()).normalize_or_zero();
    let (a, b) = (to(a), to(b));
    (a != Vec2::ZERO || b != Vec2::ZERO) && a.dot(b) < 0.999_65
}
