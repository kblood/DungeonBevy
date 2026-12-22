//! What each of the attacks of the roster looks like, from its sheet and its name.

use crate::basics::{hex, of_element};
use bevy::math::Vec3;
use ug_contract::{AttackKind, Element, KindId, Rules, Slot};
use ug_rules::Sheet;
use ug_shape::Ink;

/// The way it is drawn. Kinds of attack without a name of their own fall back to the first of their row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Way {
    // By hand, tooth and tail.
    Slash, Smash, Stab, Bite, Punch, Whip, Engulf, Touch,
    // In front of it.
    Fire, Gust, Horn, Spores, Feathers, Coins,
    // On the floor.
    Stamp, Anvil, Bell, Pages, Erupt, Heal, Blind, Whistle, Hands, Quake, Rain, Roots, Rally, Apart, Trap, SkySword, Smoke, Flop, Keg,
    Mushrooms, Web, Frost, Whirl,
    // Held.
    Ray, Drain, Lure,
    // On itself.
    Shout, Bones, Burrow, Shields, Blink,
    // Leaps.
    Kick, Pounce, Charge, Thunder,
    // Shots.
    Arrow, Bolt, Dagger, Pebble, Slag, Iron, Boulder, Skull, Bomb, Bottle, Acid, Wax, Ink, Hex, Void, Star, Light, Net, Thread,
}

#[derive(Clone, Debug)]
pub struct Look {
    pub way: Way,
    pub kind: AttackKind,
    pub element: Element,
    pub ink: Ink,
    /// Seconds after the beginning at which it hits; never empty.
    pub times: Vec<f32>,
    /// Metres.
    pub reach: f32,
    pub radius: f32,
    pub bone: Option<String>,
    /// Where it comes from at rest: x to its left, y up, z ahead.
    pub from: Vec3,
}

#[derive(Debug, Default)]
pub struct Looks {
    rows: Vec<[Look; 3]>,
    pub tall: Vec<f32>,
}
impl Look {
    pub fn first(&self) -> f32 {
        self.times.first().copied().unwrap_or(0.4)
    }
    pub fn last(&self) -> f32 {
        self.times.last().copied().unwrap_or(0.4)
    }
}
impl Looks {
    pub fn new(rules: &Rules, sheets: &[Option<Sheet>]) -> Looks {
        let sheet = |i: usize| sheets.get(i).and_then(|s| s.as_ref());
        Looks {
            rows: (0..rules.kinds.len()).map(|i| [Slot::A, Slot::B, Slot::Special].map(|slot| look(rules, i, sheet(i), slot))).collect(),
            tall: (0..rules.kinds.len()).map(|i| sheet(i).map_or(1.6, |s| s.height)).collect(),
        }
    }
    pub fn of(&self, kind: KindId, slot: Slot) -> Option<&Look> {
        self.rows.get(usize::from(kind.0)).map(|r| &r[slot as usize])
    }
}

fn look(rules: &Rules, nr: usize, sheet: Option<&Sheet>, slot: Slot) -> Look {
    let row = &rules.kinds[nr];
    let a = row.attack(slot);
    let metres = |parts: i32| parts as f32 * 2.0 / ug_contract::ONE as f32;
    let ours = sheet.and_then(|s| s.attack(slot));
    let ink = ours.and_then(|o| u32::from_str_radix(o.color.trim_start_matches('#'), 16).ok()).map_or(of_element(a.element), hex);
    // Blender's axes: x to its left, -y ahead, z up.
    let from = ours
        .filter(|o| o.bone.is_some())
        .map_or(Vec3::new(0.0, sheet.map_or(1.6, |s| s.height) * 0.6, 0.4), |o| Vec3::new(o.at[0], o.at[2], -o.at[1]));
    Look {
        way: way(&row.id, slot, a.kind, a.element),
        kind: a.kind,
        element: a.element,
        ink,
        times: if a.hits.is_empty() { vec![0.4] } else { a.hits.iter().map(|t| f32::from(*t) / ug_contract::HZ as f32).collect() },
        reach: metres(a.reach),
        radius: metres(a.radius),
        bone: ours.and_then(|o| o.bone.clone()),
        from,
    }
}

#[rustfmt::skip]
fn way(id: &str, slot: Slot, kind: AttackKind, element: Element) -> Way {
    use Slot::{A, B, Special as S};
    match (id, slot) {
        ("anvilhorn", B) => Way::Iron,          ("anvilhorn", S) => Way::Anvil,
        ("bellfist", A) => Way::Punch,          ("bellfist", B) => Way::Kick,          ("bellfist", S) => Way::Bell,
        ("boltwright", A) => Way::Bolt,         ("boltwright", B) => Way::Stamp,       ("boltwright", S) => Way::Net,
        ("boneclerk", A) => Way::Stab,          ("boneclerk", B) => Way::Ink,          ("boneclerk", S) => Way::Pages,
        ("boneguard", A) => Way::Smash,         ("boneguard", B) => Way::Skull,        ("boneguard", S) => Way::Bones,
        ("candlewraith", A) => Way::Touch,      ("candlewraith", B) => Way::Wax,       ("candlewraith", S) => Way::Drain,
        ("chestnapper", A) => Way::Bite,        ("chestnapper", B) => Way::Whip,       ("chestnapper", S) => Way::Coins,
        ("cinderhound", A) => Way::Bite,        ("cinderhound", B) => Way::Pounce,     ("cinderhound", S) => Way::Fire,
        ("coilmaw", A) => Way::Bite,            ("coilmaw", B) => Way::Acid,           ("coilmaw", S) => Way::Erupt,
        ("dawnpriest", A) => Way::Smash,        ("dawnpriest", B) => Way::Ray,         ("dawnpriest", S) => Way::Heal,
        ("gloomwing", A) => Way::Kick,          ("gloomwing", B) => Way::Gust,         ("gloomwing", S) => Way::Blind,
        ("gloop", A) => Way::Whip,              ("gloop", B) => Way::Acid,             ("gloop", S) => Way::Engulf,
        ("goblin", A) => Way::Slash,            ("goblin", B) => Way::Bottle,          ("goblin", S) => Way::Whistle,
        ("graveknight", A | B) => Way::Smash,   ("graveknight", S) => Way::Hands,
        ("gravelback", A) => Way::Smash,        ("gravelback", B) => Way::Boulder,     ("gravelback", S) => Way::Quake,
        ("greenwarden", A) => Way::Arrow,       ("greenwarden", B) => Way::Stab,       ("greenwarden", S) => Way::Rain,
        ("hexcrow", A) => Way::Stab,            ("hexcrow", B) => Way::Hex,            ("hexcrow", S) => Way::Feathers,
        ("hollowregent", A) => Way::Whip,       ("hollowregent", B) => Way::Void,      ("hollowregent", S) => Way::Roots,
        ("horncaller", A) => Way::Stab,         ("horncaller", B) => Way::Horn,        ("horncaller", S) => Way::Rally,
        ("ironhusk", A) => Way::Smash,          ("ironhusk", B) => Way::Punch,         ("ironhusk", S) => Way::Apart,
        ("kobold", A) => Way::Stab,             ("kobold", B) => Way::Slag,            ("kobold", S) => Way::Trap,
        ("lanternjaw", A) => Way::Bite,         ("lanternjaw", B) => Way::Whip,        ("lanternjaw", S) => Way::Lure,
        ("levyman", A) => Way::Stab,            ("levyman", B) => Way::Punch,          ("levyman", S) => Way::Shout,
        ("lionmarshal", A) => Way::Slash,       ("lionmarshal", B) => Way::Light,      ("lionmarshal", S) => Way::SkySword,
        ("lockfinger", A) => Way::Slash,        ("lockfinger", B) => Way::Dagger,      ("lockfinger", S) => Way::Smoke,
        ("mirebelly", A) => Way::Whip,          ("mirebelly", B) => Way::Flop,         ("mirebelly", S) => Way::Engulf,
        ("moldling", A) => Way::Slash,          ("moldling", B) => Way::Pebble,        ("moldling", S) => Way::Burrow,
        ("oathguard", A) => Way::Slash,         ("oathguard", B) => Way::Punch,        ("oathguard", S) => Way::Shields,
        ("powderbeard", A) => Way::Smash,       ("powderbeard", B) => Way::Bomb,       ("powderbeard", S) => Way::Keg,
        ("rotcap", A) => Way::Punch,            ("rotcap", B) => Way::Spores,          ("rotcap", S) => Way::Mushrooms,
        ("skitterloom", A) => Way::Stab,        ("skitterloom", B) => Way::Thread,     ("skitterloom", S) => Way::Web,
        ("slagmaw", A) => Way::Punch,           ("slagmaw", B) => Way::Charge,         ("slagmaw", S) => Way::Fire,
        ("starscribe", A) => Way::Star,         ("starscribe", B) => Way::Frost,       ("starscribe", S) => Way::Blink,
        ("stormreaver", A) => Way::Smash,       ("stormreaver", B) => Way::Thunder,    ("stormreaver", S) => Way::Whirl,
        _ => match (kind, element) {
            (AttackKind::Melee, _) => Way::Slash,
            (AttackKind::Projectile, Element::Fire) => Way::Bomb,
            (AttackKind::Projectile, Element::Poison) => Way::Acid,
            (AttackKind::Projectile, Element::Physical) => Way::Arrow,
            (AttackKind::Projectile, _) => Way::Star,
            (AttackKind::Cone, Element::Fire) => Way::Fire,
            (AttackKind::Cone, Element::Poison) => Way::Spores,
            (AttackKind::Cone, _) => Way::Gust,
            (AttackKind::Area, Element::Cold) => Way::Frost,
            (AttackKind::Area, _) => Way::Stamp,
            (AttackKind::Beam, _) => Way::Ray,
            (AttackKind::OnSelf, _) => Way::Shout,
            (AttackKind::Leap, _) => Way::Pounce,
        },
    }
}
