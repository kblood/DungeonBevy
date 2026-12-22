//! `assets/creatures/<id>.json`, written by art/forge.py. The only place with fractions; everything is rounded to whole ticks and parts.

use serde::Deserialize;
use std::collections::BTreeMap;
use ug_contract::*;

#[derive(Clone, Debug, Deserialize)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    /// Metres.
    pub height: f32,
    #[serde(default)]
    pub about: String,
    pub clips: BTreeMap<String, ClipSheet>,
    #[serde(default)]
    pub attacks: BTreeMap<String, AttackSheet>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct ClipSheet {
    pub seconds: f32,
    #[serde(rename = "loop", default)]
    pub looped: bool,
    /// Metres a second at which the feet don't slide (walk, run).
    #[serde(default)]
    pub speed: Option<f32>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct AttackSheet {
    pub label: String,
    pub kind: String,
    /// Seconds into the clip.
    pub hit_at: Vec<f32>,
    /// Metres.
    pub reach: f32,
    pub radius: f32,
    /// "#rrggbb"
    pub color: String,
    pub damage: String,
    pub effect: Option<String>,
    /// Bone the shot or cone comes from, and its place in Blender's axes at rest (x left, y back, z up).
    pub bone: Option<String>,
    pub at: [f32; 3],
    #[serde(default)]
    pub about: String,
}
/// How long an effect lasts that only the model file names, in ticks.
fn usual(status: Status) -> u32 {
    match status {
        Status::Push | Status::Pull | Status::Drain => 1,
        Status::Stun => 12 * HZ / 10,
        Status::Fear | Status::Blind => 2 * HZ,
        Status::Rally => 6 * HZ,
        _ => 3 * HZ,
    }
}
impl Sheet {
    pub fn attack(&self, slot: Slot) -> Option<&AttackSheet> {
        self.attacks.get(match slot {
            Slot::A => "attack_a",
            Slot::B => "attack_b",
            Slot::Special => "special",
        })
    }
    /// Lets the model decide moment, length, reach and kind. Power, waiting time and level stay ours.
    pub fn apply(&self, kind: &mut KindRow) {
        for (row, clip) in kind.attacks.iter_mut().zip(["attack_a", "attack_b", "special"]) {
            let Some(a) = self.attacks.get(clip) else { continue };
            let ticks = |s: f32| (s * HZ as f32).round().max(1.0) as u16;
            // One tile is two metres.
            let parts = |m: f32| (m * ONE as f32 / 2.0).round() as i32;
            row.label = a.label.clone();
            row.kind = match a.kind.as_str() {
                "projectile" => AttackKind::Projectile,
                "cone" => AttackKind::Cone,
                "area" => AttackKind::Area,
                "beam" => AttackKind::Beam,
                "self" => AttackKind::OnSelf,
                "leap" => AttackKind::Leap,
                _ => AttackKind::Melee,
            };
            row.element = match a.damage.as_str() {
                "fire" => Element::Fire,
                "cold" | "frost" => Element::Cold,
                "poison" | "acid" => Element::Poison,
                "magic" | "arcane" => Element::Magic,
                "shadow" => Element::Shadow,
                "holy" => Element::Holy,
                "none" => Element::None,
                _ => Element::Physical,
            };
            let before = row.status;
            row.status = a.effect.as_deref().and_then(|e| {
                Some(match e {
                    "slow" => Status::Slow,
                    "root" => Status::Root,
                    "stun" => Status::Stun,
                    "blind" => Status::Blind,
                    "poison" => Status::Poison,
                    "burn" => Status::Burn,
                    "pull" => Status::Pull,
                    "heal" => Status::Heal,
                    "drain" => Status::Drain,
                    "push" => Status::Push,
                    "shield" => Status::Shield,
                    "fear" => Status::Fear,
                    "rally" => Status::Rally,
                    _ => return None,
                })
            });
            // The time in the table is for the effect in the table: a push is over at once, a stun is not.
            if row.status != before {
                row.lasts = row.status.map_or(0, usual);
            }
            row.length = self.clips.get(clip).map_or(row.length, |c| ticks(c.seconds)).max(2);
            // The power of the table is for the whole blow; more hits share it.
            let whole = row.power * row.hits.len().max(1) as i32;
            row.hits = a.hit_at.iter().map(|s| ticks(*s).min(row.length - 1)).collect();
            row.power = whole / row.hits.len().max(1) as i32;
            row.reach = parts(a.reach);
            row.radius = parts(a.radius);
            row.wait = row.wait.max(u32::from(row.length));
        }
    }
}
