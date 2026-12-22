//! The roster of docs/ROSTER.md in numbers. Reaches and times of the attacks are only used until the model's own file says better.

use ug_contract::{AttackKind::*, Element as E, RoomKind::*, Status::*, Trick::*, *};

/// A name, what it does, what follows for how long (tenths of a second), reach and radius (centimetres), power (hundredths of the
/// harm, for each hit), pause (tenths of a second), hits (hundredths of a second), length (hundredths of a second), from which level.
#[rustfmt::skip]
fn a(label: &str, kind: AttackKind, element: E, status: Option<(Status, u32)>, reach: i32, radius: i32, power: i32, wait: u32, hits: &[u16], length: u16, level: u8) -> AttackRow {
    AttackRow {
        label: label.into(), kind, element, status: status.map(|s| s.0), lasts: status.map_or(0, |s| s.1 * HZ / 10),
        power, hits: hits.iter().map(|h| (h / 5).max(1)).collect(), length: length / 5, reach: reach * ONE / 200, radius: radius * ONE / 200,
        wait: wait * HZ / 10, level,
    }
}

/// The speed is a walk: on its own floor (a tenth faster) a model shows it running from 1.25 times the middle of its walk and run.
/// id, health, harm, armour, speed (hundredths of a tile a second), half width (cm), sight, flees below %,
/// wage, train, study, craft, likes, how common.
#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
fn k(id: &str, health: i32, harm: i32, armour: u8, pace: i32, wide: i32, sight: u8, flees: u8, pay: u32,
     train: u16, study: u16, craft: u16, likes: Option<RoomKind>, common: u16, attacks: [AttackRow; 3]) -> KindRow {
    KindRow {
        id: id.into(), health, harm, grows: 120, armour, speed: speed(pace), radius: wide * ONE / 200, sight, flees, pay, train, study, craft,
        likes, common, eats: secs(300), sleeps: secs(420), attacks, ..KindRow::default()
    }
}
fn wants(mut k: KindRow, wants: &[(RoomKind, u16)]) -> KindRow {
    k.wants = wants.to_vec();
    k
}
fn can(mut k: KindRow, tricks: &[Trick]) -> KindRow {
    k.tricks = tricks.to_vec();
    if k.has(NeedsNothing) {
        (k.eats, k.sleeps, k.pay) = (0, 0, 0);
    }
    k
}
fn flies(mut k: KindRow) -> KindRow {
    k.flies = true;
    k
}
fn fireproof(mut k: KindRow) -> KindRow {
    k.fireproof = true;
    k
}
fn hero(mut k: KindRow) -> KindRow {
    k.hero = true;
    // Raiders need nothing. Whoever has changed sides brings his own bread, but he needs a bed: sleep is what heals wounds.
    k.eats = 0;
    k
}

#[rustfmt::skip]
pub fn kinds() -> Vec<KindRow> {
    let p = E::Physical;
    let mut out = vec![
        // ---- the dungeon's side
        can(KindRow { worker: true, dig: 5, carries: 150, ..k("moldling", 60, 4, 0, 125, 30, 5, 60, 0, 0, 0, 0, Some(Vault), 0, [
            a("Claw scratch", Melee, p, None, 90, 0, 50, 12, &[30, 55], 90, 1),
            a("Pebble toss", Projectile, p, None, 600, 0, 60, 25, &[54], 100, 1),
            a("Panic burrow", OnSelf, E::None, Some((Shield, 20)), 0, 0, 0, 150, &[70], 180, 1)]) }, &[Dives, NeedsNothing]),
        wants(fireproof(k("slagmaw", 190, 15, 15, 86, 60, 7, 15, 55, 100, 0, 20, Some(Forge), 100, [
            a("Tusk gore", Melee, p, Some((Push, 1)), 170, 0, 100, 16, &[46], 100, 1),
            a("Stamping charge", Leap, p, Some((Stun, 10)), 450, 140, 130, 90, &[112], 170, 2),
            a("Flame breath", Cone, E::Fire, Some((Burn, 30)), 350, 160, 45, 110, &[95, 115, 135, 155], 200, 3)])), &[(Forge, 6)]),
        wants(k("rotcap", 130, 9, 5, 54, 45, 6, 20, 30, 70, 20, 0, Some(Larder), 100, [
            a("Headbutt", Melee, p, None, 110, 0, 100, 16, &[47], 100, 1),
            a("Spore puff", Cone, E::Poison, Some((Poison, 50)), 260, 120, 70, 60, &[77], 140, 1),
            a("Mushroom ring", Area, E::Poison, Some((Slow, 60)), 0, 260, 60, 120, &[105], 180, 2)]), &[(Larder, 6)]),
        flies(wants(k("gloomwing", 75, 8, 0, 130, 45, 10, 35, 24, 90, 40, 0, Some(Study), 120, [
            a("Dive kick", Melee, p, None, 130, 0, 100, 11, &[50], 90, 1),
            a("Wing gust", Cone, p, Some((Push, 1)), 350, 200, 60, 70, &[56], 110, 1),
            a("Blinding dust", Area, E::Magic, Some((Blind, 50)), 0, 280, 30, 120, &[80], 150, 2)]), &[(Den, 1)])),
        wants(k("gravelback", 260, 17, 40, 75, 65, 6, 10, 65, 80, 0, 20, Some(DrillYard), 80, [
            a("Fist slam", Melee, p, Some((Push, 1)), 170, 70, 100, 21, &[65], 120, 1),
            a("Boulder throw", Projectile, p, Some((Stun, 8)), 800, 90, 110, 80, &[122], 200, 2),
            a("Ground quake", Area, p, Some((Slow, 40)), 0, 260, 120, 140, &[120], 200, 3)]), &[(DrillYard, 9)]),
        wants(k("lanternjaw", 170, 18, 10, 85, 60, 7, 15, 60, 80, 30, 0, Some(Pool), 70, [
            a("Huge bite", Melee, p, None, 160, 0, 100, 17, &[53], 110, 1),
            a("Tail slap", Melee, p, Some((Push, 1)), 190, 190, 80, 50, &[53], 110, 1),
            a("Lure hypnosis", Beam, E::Magic, Some((Stun, 35)), 600, 0, 20, 130, &[145], 220, 2)]), &[(Pool, 6)]),
        wants(k("skitterloom", 105, 11, 5, 87, 60, 8, 25, 38, 90, 10, 30, Some(WebNest), 90, [
            a("Needle one-two", Melee, p, None, 130, 0, 60, 14, &[31, 51], 90, 1),
            a("Web shot", Projectile, p, Some((Root, 25)), 700, 0, 40, 70, &[65], 110, 1),
            a("Thread trap", Area, p, Some((Root, 40)), 150, 160, 20, 130, &[96], 150, 2)]), &[(WebNest, 6)]),
        wants(k("boneclerk", 80, 12, 0, 85, 35, 7, 35, 42, 40, 100, 10, Some(Study), 110, [
            a("Quill stab", Melee, p, None, 180, 0, 80, 16, &[41], 100, 1),
            a("Ink bolt", Projectile, E::Magic, Some((Slow, 20)), 800, 50, 100, 20, &[69], 130, 1),
            a("Page storm", Area, E::Magic, None, 0, 250, 55, 120, &[125, 155, 180], 230, 3)]), &[(Study, 6)]),
        wants(k("mirebelly", 300, 20, 10, 66, 75, 6, 10, 80, 70, 0, 0, Some(Larder), 50, [
            a("Tongue lash", Melee, p, Some((Pull, 1)), 300, 0, 80, 24, &[55], 120, 1),
            a("Belly flop", Area, p, Some((Stun, 12)), 100, 220, 110, 90, &[104], 180, 2),
            a("Swallow", Melee, E::Poison, Some((Drain, 1)), 160, 0, 220, 200, &[99], 260, 4)]), &[(Larder, 12), (Den, 9)]),
        wants(k("hexcrow", 90, 15, 0, 95, 40, 8, 30, 65, 40, 70, 0, Some(Shrine), 60, [
            a("Staff peck", Melee, p, None, 170, 0, 45, 16, &[46, 67], 110, 1),
            a("Hex bolt", Projectile, E::Magic, Some((Slow, 30)), 900, 0, 100, 19, &[75], 130, 1),
            a("Feather fan", Cone, E::Magic, Some((Push, 1)), 400, 160, 110, 100, &[85], 150, 3)]), &[(Study, 9), (Shrine, 4)]),
        can(wants(k("ironhusk", 230, 21, 55, 85, 45, 7, 0, 90, 110, 0, 0, Some(DrillYard), 40, [
            a("Overhead cleave", Melee, p, None, 210, 60, 100, 19, &[74], 130, 1),
            a("Shoulder ram", Melee, p, Some((Push, 1)), 140, 70, 80, 60, &[56], 110, 1),
            a("Come apart", Area, p, Some((Push, 1)), 0, 260, 140, 150, &[95], 240, 3)]), &[(DrillYard, 16), (Vault, 9)]), &[]),
        can(flies(wants(k("candlewraith", 95, 13, 0, 106, 35, 8, 25, 60, 60, 40, 0, Some(Crypt), 60, [
            a("Cold touch", Melee, E::Cold, Some((Slow, 15)), 130, 0, 80, 15, &[47], 100, 1),
            a("Wax glob", Projectile, E::Fire, Some((Root, 15)), 700, 60, 70, 45, &[67], 120, 1),
            a("Soul drain", Beam, E::Shadow, Some((Drain, 1)), 500, 0, 45, 100, &[95, 120, 145, 170], 220, 2)]), &[(Crypt, 6)])), &[PassesDoors]),
        wants(fireproof(k("anvilhorn", 240, 20, 25, 80, 65, 6, 10, 75, 80, 0, 120, Some(Forge), 70, [
            a("Hammer swing", Melee, p, Some((Push, 1)), 250, 160, 100, 22, &[59], 130, 1),
            a("Hot-iron throw", Projectile, E::Fire, Some((Burn, 40)), 900, 40, 80, 60, &[77], 140, 1),
            a("Anvil drop", Area, p, Some((Stun, 15)), 340, 300, 140, 160, &[140], 240, 3)])), &[(Forge, 9)]),
        can(wants(k("coilmaw", 165, 19, 15, 97, 55, 6, 15, 55, 80, 0, 0, None, 60, [
            a("Lunge bite", Melee, p, None, 230, 50, 100, 18, &[60], 120, 1),
            a("Acid spit", Projectile, E::Poison, Some((Poison, 40)), 800, 50, 70, 40, &[74], 130, 1),
            a("Burrow and erupt", Area, p, Some((Push, 1)), 500, 160, 150, 130, &[198], 280, 2)]), &[(Den, 6), (Larder, 6)]), &[Dives]),
        can(wants(k("chestnapper", 150, 16, 30, 60, 45, 6, 10, 40, 50, 0, 0, Some(Vault), 60, [
            a("Snap", Melee, p, None, 120, 0, 100, 15, &[45], 100, 1),
            a("Tongue whip", Melee, p, Some((Pull, 1)), 280, 0, 70, 50, &[55], 110, 1),
            a("Coin spray", Cone, p, Some((Blind, 15)), 400, 180, 90, 90, &[70], 150, 2)]), &[(Vault, 9)]), &[GuardsVault]),
        can(k("boneguard", 95, 10, 10, 86, 35, 6, 0, 0, 60, 0, 0, Some(Crypt), 0, [
            a("Sword chop", Melee, p, None, 150, 0, 100, 15, &[45], 95, 1),
            a("Skull throw", Projectile, p, None, 700, 0, 90, 60, &[70], 160, 1),
            a("Fall apart", OnSelf, E::None, Some((Away, 20)), 0, 0, 0, 200, &[50], 220, 2)]), &[OnlyRises, NeedsNothing]),
        can(wants(k("graveknight", 270, 23, 50, 76, 55, 7, 0, 110, 100, 0, 0, Some(Crypt), 30, [
            a("Flail swing", Melee, p, None, 220, 140, 100, 20, &[65], 130, 1),
            a("Coffin bash", Melee, p, Some((Stun, 15)), 150, 0, 70, 70, &[55], 110, 1),
            a("Raise the dead", Area, E::Shadow, Some((Fear, 20)), 0, 400, 40, 250, &[140], 260, 1)]), &[(Crypt, 12), (DrillYard, 9)]), &[RaisesDead]),
        can(wants(k("gloop", 180, 11, 0, 75, 50, 5, 0, 25, 50, 0, 0, Some(Pool), 90, [
            a("Pseudopod slap", Melee, p, None, 160, 0, 100, 15, &[50], 100, 1),
            a("Acid spit", Projectile, E::Poison, Some((Poison, 40)), 600, 40, 70, 45, &[65], 120, 1),
            a("Engulf", Melee, E::Poison, Some((Root, 30)), 120, 0, 150, 130, &[90], 200, 2)]), &[(Pool, 4)]), &[Splits]),
        fireproof(wants(k("cinderhound", 185, 19, 10, 128, 60, 9, 15, 75, 90, 0, 0, Some(Forge), 45, [
            a("Triple bite", Melee, p, None, 150, 90, 42, 16, &[35, 50, 65], 105, 1),
            a("Pounce", Leap, p, Some((Stun, 8)), 600, 60, 110, 70, &[70], 120, 1),
            a("Three-way fire breath", Cone, E::Fire, Some((Burn, 40)), 400, 260, 50, 120, &[80, 100, 120], 190, 3)]), &[(Forge, 9), (Larder, 9)])),
        can(wants(k("goblin", 70, 8, 0, 89, 30, 7, 40, 16, 90, 10, 30, Some(Den), 110, [
            a("Knife flurry", Melee, p, None, 100, 0, 38, 12, &[25, 40, 55], 85, 1),
            a("Thrown bottle", Projectile, E::Poison, Some((Poison, 30)), 600, 60, 70, 45, &[55], 100, 1),
            a("Gang whistle", Area, E::None, Some((Rally, 80)), 0, 600, 0, 200, &[60], 130, 2)]), &[(Den, 4)]), &[Gang(3), CallsGang, Steals]),
        can(wants(k("kobold", 75, 8, 5, 86, 30, 7, 35, 22, 60, 20, 80, Some(Forge), 100, [
            a("Spear poke", Melee, p, None, 190, 0, 100, 14, &[40], 90, 1),
            a("Sling shot", Projectile, p, None, 800, 0, 90, 20, &[60], 110, 1),
            a("Snap trap", Area, p, Some((Root, 30)), 100, 80, 80, 160, &[70], 140, 1)]), &[(Forge, 4)]), &[Tinkers]),
        can(wants(k("hollowregent", 620, 34, 30, 85, 80, 9, 0, 200, 60, 40, 0, Some(Shrine), 15, [
            a("Root claw", Melee, p, Some((Push, 1)), 260, 190, 100, 22, &[76], 150, 1),
            a("Void orb", Projectile, E::Shadow, Some((Drain, 1)), 1100, 140, 90, 50, &[124], 190, 1),
            a("Crown of tendrils", Area, E::Shadow, Some((Root, 30)), 0, 320, 70, 140, &[160, 200], 290, 1)]), &[(Shrine, 12), (Crypt, 6), (Vault, 16)]), &[Unique, Heartens]),
    ];
    // ---- the heroes' side: the wage is what they ask for when they have changed sides.
    let heroes = [
        k("levyman", 85, 8, 10, 99, 35, 6, 45, 20, 60, 0, 10, None, 0, [
            a("Spear thrust", Melee, p, None, 190, 0, 100, 16, &[45], 100, 1),
            a("Shield shove", Melee, p, Some((Push, 1)), 100, 0, 50, 60, &[45], 95, 1),
            a("Brave shout", OnSelf, E::None, Some((Rally, 60)), 0, 0, 0, 200, &[60], 140, 1)]),
        can(k("oathguard", 210, 14, 50, 85, 45, 6, 10, 60, 90, 0, 0, None, 0, [
            a("Slash", Melee, p, None, 170, 80, 100, 17, &[50], 105, 1),
            a("Shield bash", Melee, p, Some((Stun, 12)), 120, 0, 60, 70, &[50], 100, 1),
            a("Shield wall", OnSelf, E::None, Some((Shield, 50)), 0, 0, 0, 160, &[50], 150, 2)]), &[Leads]),
        can(k("stormreaver", 190, 20, 10, 110, 50, 7, 0, 60, 100, 0, 0, None, 0, [
            a("Double chop", Melee, p, None, 160, 0, 55, 16, &[45, 65], 110, 1),
            a("Leap", Leap, p, Some((Push, 1)), 500, 120, 110, 80, &[80], 140, 1),
            a("Whirlwind", Area, p, None, 0, 220, 45, 120, &[50, 80, 110, 140], 190, 2)]), &[BreaksDoors]),
        k("greenwarden", 95, 14, 5, 115, 35, 10, 35, 45, 80, 20, 0, None, 0, [
            a("Bow shot", Projectile, p, None, 1100, 0, 100, 19, &[106], 150, 1),
            a("Knife stab", Melee, p, None, 140, 0, 60, 13, &[45], 90, 1),
            a("Arrow rain", Area, p, Some((Slow, 20)), 900, 220, 110, 130, &[175], 240, 3)]),
        can(k("starscribe", 85, 17, 0, 83, 35, 8, 30, 70, 40, 100, 0, None, 0, [
            a("Star bolt", Projectile, E::Magic, None, 900, 40, 100, 20, &[70], 125, 1),
            a("Frost ring", Area, E::Cold, Some((Slow, 40)), 0, 280, 70, 90, &[80], 150, 1),
            a("Blink", OnSelf, E::None, Some((Away, 6)), 0, 0, 0, 120, &[50], 110, 2)]), &[Blinks]),
        can(k("dawnpriest", 120, 9, 10, 60, 45, 7, 25, 50, 50, 40, 0, None, 0, [
            a("Mace hit", Melee, p, None, 140, 0, 100, 16, &[50], 105, 1),
            a("Sun ray", Beam, E::Holy, Some((Blind, 15)), 700, 0, 120, 45, &[80], 150, 1),
            a("Healing circle", Area, E::Holy, Some((Heal, 30)), 0, 350, -220, 90, &[100], 190, 1)]), &[Heals]),
        can(k("lockfinger", 85, 11, 0, 97, 30, 9, 60, 40, 80, 20, 40, None, 0, [
            a("Stab combo", Melee, p, None, 110, 0, 55, 13, &[30, 50], 90, 1),
            a("Thrown knife", Projectile, p, None, 700, 0, 90, 30, &[45], 85, 1),
            a("Smoke bomb", Area, E::None, Some((Blind, 40)), 0, 260, 0, 150, &[50], 110, 1)]), &[Steals, Disarms]),
        can(KindRow { dig: 8, ..k("powderbeard", 150, 13, 20, 55, 40, 6, 20, 45, 70, 0, 90, None, 0, [
            a("Pickaxe swing", Melee, p, None, 110, 0, 100, 17, &[59], 110, 1),
            a("Thrown bomb", Projectile, E::Fire, Some((Burn, 20)), 600, 100, 110, 55, &[75], 130, 1),
            a("Powder keg", Area, E::Fire, Some((Push, 1)), 62, 240, 240, 220, &[180], 280, 2)]) }, &[Tunnels]),
        can(k("bellfist", 130, 13, 5, 124, 35, 8, 15, 50, 110, 20, 0, None, 0, [
            a("Three-beat combo", Melee, p, None, 120, 0, 40, 14, &[28, 48, 80], 110, 1),
            a("Flying kick", Leap, p, Some((Push, 1)), 350, 60, 120, 60, &[55], 110, 1),
            a("Bell toll", Area, E::Holy, Some((Stun, 18)), 0, 300, 40, 140, &[146], 230, 2)]), &[HuntsCasters]),
        can(k("boltwright", 170, 19, 30, 75, 60, 9, 15, 65, 60, 0, 110, None, 0, [
            a("Heavy crossbow", Projectile, p, None, 900, 0, 100, 26, &[56], 160, 1),
            a("Machine stomp", Area, p, Some((Push, 1)), 50, 130, 70, 50, &[67], 120, 1),
            a("Net shot", Projectile, E::None, Some((Root, 40)), 700, 100, 0, 110, &[90], 150, 1)]), &[Disarms]),
        can(k("horncaller", 140, 10, 25, 90, 40, 7, 10, 50, 60, 0, 0, None, 0, [
            a("Banner jab", Melee, p, None, 200, 0, 100, 17, &[50], 105, 1),
            a("Horn blast", Cone, p, Some((Push, 1)), 400, 200, 60, 70, &[70], 140, 1),
            a("Rally banner", Area, E::Holy, Some((Rally, 100)), 0, 500, 0, 180, &[90], 170, 1)]), &[Heartens]),
        can(k("lionmarshal", 520, 30, 45, 95, 60, 9, 0, 200, 80, 0, 0, None, 0, [
            a("Wide sweep", Melee, p, Some((Push, 1)), 210, 190, 100, 20, &[61], 125, 1),
            a("Light wave", Projectile, E::Holy, None, 900, 90, 110, 60, &[78], 150, 1),
            a("Sword from the sky", Area, E::Holy, Some((Stun, 15)), 600, 260, 160, 140, &[167], 260, 1)]), &[Leads, Unique, Heartens]),
    ];
    out.extend(heroes.into_iter().map(hero));
    out
}

/// Who can't stand whom in the same den.
pub fn quarrels(rules: &mut Rules) {
    for (one, other) in [
        ("boneclerk", "goblin"),
        ("boneclerk", "slagmaw"),
        ("hexcrow", "gloomwing"),
        ("gravelback", "anvilhorn"),
        ("mirebelly", "skitterloom"),
        ("cinderhound", "goblin"),
        ("lanternjaw", "candlewraith"),
        ("rotcap", "mirebelly"),
        ("ironhusk", "graveknight"),
        ("kobold", "coilmaw"),
    ] {
        let (Some(a), Some(b)) = (rules.find(one), rules.find(other)) else { continue };
        rules.kinds[usize::from(a.0)].dislikes.push(b);
        rules.kinds[usize::from(b.0)].dislikes.push(a);
    }
    for (one, other) in [
        ("boneclerk", "hexcrow"),
        ("candlewraith", "graveknight"),
        ("gloop", "lanternjaw"),
        ("goblin", "kobold"),
        ("cinderhound", "slagmaw"),
        ("cinderhound", "gravelback"),
        ("anvilhorn", "kobold"),
        ("rotcap", "gloop"),
        ("mirebelly", "chestnapper"),
        ("ironhusk", "gravelback"),
        ("skitterloom", "gloomwing"),
        ("coilmaw", "mirebelly"),
        ("graveknight", "hollowregent"),
    ] {
        let (Some(a), Some(b)) = (rules.find(one), rules.find(other)) else { continue };
        rules.kinds[usize::from(a.0)].friends.push(b);
        rules.kinds[usize::from(b.0)].friends.push(a);
    }
}
