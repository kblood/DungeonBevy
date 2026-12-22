//! What the effects need to know of the running game: who stands where, and what the player can see.

use crate::{flying, hits::Blow, looks::*, paper::*, pool::*};
use bevy::{ecs::system::SystemParam, platform::collections::HashMap, prelude::*};
use ug_contract::{Creature, CreatureId, Foe, Pos, Rumour, Slot, ThingId, ThingKind};
use ug_view::{Bodies, Game, Rig, between, middle, place};

/// Everything that is shown now and what waits to be shown.
#[derive(Resource, Default)]
pub struct Effects {
    pub pool: Pool,
    pub looks: Looks,
    pub later: Vec<(f32, Cue)>,
    pub flows: Vec<Flow>,
    pub papers: Vec<Paper>,
    pub flights: HashMap<ThingId, Flight>,
    /// Drawn for this [`Game::round`].
    pub round: Option<u32>,
    /// Seconds until the core may flash again.
    pub core_rests: f32,
}
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// Shortly before one of the hits.
    Swing(CreatureId, Slot, usize),
    /// Strength runs together in the hand.
    Gather(CreatureId, Slot),
    Jump(CreatureId, Slot),
    /// A blow is coming: a glint on the weapon, a circle on the floor.
    Warn(CreatureId, Slot),
    /// Out of the dust of the withered.
    Rise(Vec3),
    Paid(CreatureId),
}
/// A cone, beam or whirl that lasts.
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub who: CreatureId,
    pub slot: Slot,
    pub wait: f32,
    pub left: f32,
}
#[derive(Clone, Debug)]
pub struct Flight {
    pub look: Look,
    /// The hand it left, and the place on the floor from which it is counted.
    pub start: Vec3,
    pub first: Vec3,
    pub age: f32,
    pub entity: Option<Entity>,
    /// A trap's stone rolls instead of flying.
    pub rolls: bool,
}

/// Finds bones by name, where the last frame left them.
#[derive(SystemParam)]
pub struct Bones<'w, 's> {
    bodies: Res<'w, Bodies>,
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    places: Query<'w, 's, &'static GlobalTransform>,
}
impl Bones<'_, '_> {
    fn find(&self, who: CreatureId, bone: &str) -> Option<Vec3> {
        let body = *self.bodies.0.get(&who)?;
        let e = self.children.iter_descendants(body).find(|e| self.names.get(*e).is_ok_and(|n| n.as_str() == bone))?;
        Some(self.places.get(e).ok()?.translation())
    }
}

/// One frame's view of the game.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    pub game: &'a Game,
    pub focus: Vec3,
    pub far: f32,
}
impl<'a> Stage<'a> {
    pub fn new(game: &'a Game, rig: &Rig) -> Stage<'a> {
        Stage { game, focus: rig.focus, far: rig.far * 1.3 + 16.0 }
    }
    /// Near enough to be on the screen, and known to the player.
    pub fn shows(&self, at: Vec3) -> bool {
        let (x, z) = (at.x - self.focus.x, at.z - self.focus.z);
        x * x + z * z < self.far * self.far && self.game.inside(at).is_some_and(|t| self.game.sees(t))
    }
    pub fn who(&self, id: CreatureId) -> Option<&'a Creature> {
        self.game.sim.creatures.get(id)
    }
    pub fn feet(&self, c: &Creature) -> Vec3 {
        between(c.walk.was, c.walk.at, self.game.part)
    }
    /// On the floor, and how high it is.
    pub fn foe(&self, foe: Foe, looks: &Looks) -> Option<(Vec3, f32)> {
        match foe {
            Foe::Creature(id) => {
                let c = self.who(id)?;
                Some((self.feet(c), looks.tall.get(usize::from(c.kind.0)).copied().unwrap_or(1.6)))
            }
            Foe::Thing(id) => {
                let t = self.game.sim.things.get(id)?;
                Some((place(t.at), if matches!(t.kind, ThingKind::Core { .. }) { 3.0 } else { 1.6 }))
            }
        }
    }
    /// The blow of a creature as it is drawn. Without an aim it is the foe's place.
    pub fn blow(&self, looks: &Looks, bones: &Bones, id: CreatureId, slot: Slot, aim: Option<Pos>, nr: usize) -> Option<Blow> {
        let c = self.who(id)?;
        let look = looks.of(c.kind, slot)?;
        let feet = self.feet(c);
        let foe = c.fight.blow.and_then(|b| b.foe).or(c.fight.foe).and_then(|f| self.foe(f, looks)).map(|f| f.0);
        let turn = if c.walk.look == Pos::default() { 0.0 } else { (c.walk.look.x as f32).atan2(c.walk.look.y as f32) };
        let aim = aim.map(place).or(foe).unwrap_or(feet + ahead(turn) * look.reach.max(1.0));
        let turn = if aim.distance_squared(feet) > 0.04 { (aim.x - feet.x).atan2(aim.z - feet.z) } else { turn };
        let rest = feet + Quat::from_rotation_y(turn) * look.from;
        // A model that sleeps or is not there yet leaves its bones somewhere else.
        let bone = look.bone.as_ref().and_then(|b| bones.find(id, b)).filter(|b| b.distance_squared(feet) < 16.0);
        let tall = looks.tall.get(usize::from(c.kind.0)).copied().unwrap_or(1.6);
        Some(Blow { feet, turn, tall, from: bone.unwrap_or(rest), aim, nr })
    }
}

/// How the look of a shot of a trap differs from that of a creature.
pub fn trap_look(kind: ug_contract::TrapKind) -> Look {
    use ug_contract::{AttackKind, Element, TrapKind};
    let (way, element, rgb) = match kind {
        TrapKind::Boulder => (Way::Boulder, Element::Physical, 0x8A7E7A),
        TrapKind::Gas => (Way::Bottle, Element::Poison, 0x9DFF3C),
        TrapKind::Frost => (Way::Star, Element::Cold, 0x8FE0FF),
        _ => (Way::Arrow, Element::Physical, 0xFFE0A0),
    };
    let kind = AttackKind::Projectile;
    Look { way, kind, element, ink: crate::basics::hex(rgb), times: vec![0.1], reach: 8.0, radius: 0.0, bone: None, from: Vec3::Y * 0.5 }
}
/// The height of a flight after `u` of its way.
pub fn height(f: &Flight, u: f32, far: f32) -> f32 {
    if f.rolls {
        return 0.8;
    }
    let u = u.clamp(0.0, 1.0);
    let up = flying::lob(f.look.way) * (far / 8.0).clamp(0.15, 1.3);
    let end = if flying::lob(f.look.way) > 1.5 { 0.25 } else { 0.9 };
    f.start.y + (end - f.start.y) * u + up * 4.0 * u * (1.0 - u)
}

/// What the town knows, as a drawing on a sheet, in the order in which somebody walks in from `from`.
pub fn map_of(game: &Game, from: Vec3, tiles: u32, calm: bool) -> Paper {
    let map = game.map();
    let mut known: Vec<(ug_contract::Tile, Spot)> = Vec::new();
    for (i, what) in game.sim.town.known.iter().enumerate().take(map.cells.len()) {
        let spot = match what {
            Rumour::Unknown | Rumour::Solid => continue,
            Rumour::Floor => Spot::Floor,
            Rumour::Room(ug_contract::RoomKind::Core) => Spot::Ember,
            Rumour::Room(_) | Rumour::Door => Spot::Room,
            Rumour::Trap(_) => Spot::Danger,
        };
        known.push((map.tile(i), spot));
    }
    let (mut low, mut high) = (IVec2::splat(1000), IVec2::ZERO);
    for (t, _) in &known {
        let at = IVec2::new(t.x.into(), t.y.into());
        (low, high) = (low.min(at), high.max(at));
    }
    let size = (high - low + IVec2::ONE).max(IVec2::splat(8)).as_vec2();
    // The writing goes up to 1.2 of the 1.35 to each side, and to 0.75 up and down.
    let square = (2.3 / size.x).min(1.5 / size.y);
    let mid = (low + high).as_vec2() * 0.5;
    // A large map is drawn with every second or third tile.
    let every = (known.len() / 420 + 1) as f32;
    let step = every.sqrt().ceil() as i32;
    let whole = |t: &ug_contract::Tile, s: &Spot| *s != Spot::Floor || (i32::from(t.x) % step == 0 && i32::from(t.y) % step == 0);
    known.retain(|(t, s)| whole(t, s));
    known.sort_by_key(|(t, _)| (middle(*t).distance_squared(from) * 10.0) as i64);
    let spots =
        known.iter().take(700).map(|(t, s)| ((f32::from(t.x) - mid.x) * square / 1.35, (mid.y - f32::from(t.y)) * square, *s)).collect();
    Paper { from, age: 0.0, spots, square: square * if step > 1 { 1.0 + 0.5 * (step - 1) as f32 } else { 1.0 }, tiles, calm }
}
