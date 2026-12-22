//! Throats: a buzz whose pitch bends, through three hollows of a mouth. Grunts, squeaks, croaks; never words.

use crate::dsp::*;

/// Families of voices. Kinds of one family differ in pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Throat {
    /// Small and busy.
    Squeak,
    /// Goblins and dwarfs.
    Grumble,
    /// People: effort without words.
    Gruff,
    /// Young and quick ones: hey, hup, ha.
    Clear,
    /// Old and learned ones, a little out of breath: hm, oho.
    Elder,
    /// Four legs and horns.
    Roar,
    Stone,
    /// Toads and fish.
    Croak,
    Blub,
    /// Many legs.
    Chitter,
    /// Birds and wings.
    Caw,
    /// Nobody is in there.
    Moan,
}
impl Throat {
    pub const ALL: [Throat; 12] = [
        Throat::Squeak,
        Throat::Grumble,
        Throat::Gruff,
        Throat::Clear,
        Throat::Elder,
        Throat::Roar,
        Throat::Stone,
        Throat::Croak,
        Throat::Blub,
        Throat::Chitter,
        Throat::Caw,
        Throat::Moan,
    ];
}

/// The family of a kind and its pitch. Unknown kinds get a voice by their size (half their width in parts).
pub fn throat_of(id: &str, hero: bool, radius: i32) -> (Throat, f32) {
    match id {
        "moldling" => (Throat::Squeak, 1.0),
        "kobold" => (Throat::Squeak, 0.82),
        "goblin" => (Throat::Grumble, 1.35),
        "powderbeard" => (Throat::Grumble, 0.85),
        "chestnapper" => (Throat::Grumble, 1.1),
        "levyman" => (Throat::Gruff, 1.15),
        "oathguard" => (Throat::Gruff, 0.92),
        "stormreaver" => (Throat::Gruff, 0.78),
        "greenwarden" => (Throat::Clear, 1.12),
        "starscribe" => (Throat::Elder, 1.0),
        "dawnpriest" => (Throat::Elder, 1.28),
        "lockfinger" => (Throat::Clear, 0.92),
        "bellfist" => (Throat::Clear, 0.78),
        "boltwright" => (Throat::Grumble, 0.72),
        "horncaller" => (Throat::Gruff, 0.86),
        "lionmarshal" => (Throat::Gruff, 0.7),
        "slagmaw" => (Throat::Roar, 1.1),
        "cinderhound" => (Throat::Roar, 1.35),
        "anvilhorn" => (Throat::Roar, 0.8),
        "gravelback" => (Throat::Stone, 1.0),
        "mirebelly" => (Throat::Croak, 0.85),
        "lanternjaw" => (Throat::Croak, 1.2),
        "gloop" => (Throat::Blub, 1.0),
        "rotcap" => (Throat::Blub, 1.35),
        "skitterloom" => (Throat::Chitter, 1.0),
        "coilmaw" => (Throat::Chitter, 0.6),
        "gloomwing" => (Throat::Caw, 1.5),
        "hexcrow" => (Throat::Caw, 1.0),
        "candlewraith" => (Throat::Moan, 1.4),
        "ironhusk" => (Throat::Moan, 0.95),
        "graveknight" => (Throat::Moan, 0.78),
        "hollowregent" => (Throat::Moan, 0.6),
        "boneguard" => (Throat::Moan, 1.7),
        "boneclerk" => (Throat::Elder, 0.7),
        _ if hero => (Throat::Gruff, 1.0),
        _ if radius < 300 => (Throat::Squeak, 0.9),
        _ if radius < 450 => (Throat::Grumble, 1.0),
        _ => (Throat::Roar, 1.0),
    }
}
/// Those that rattle when they move, fight or fall.
pub fn bony(id: &str) -> bool {
    matches!(id, "boneguard" | "boneclerk" | "graveknight")
}
/// Those on whom blows ring.
pub fn armoured(id: &str) -> bool {
    matches!(id, "ironhusk" | "graveknight" | "oathguard" | "lionmarshal" | "horncaller" | "boltwright" | "chestnapper")
}

const AH: [f32; 3] = [730.0, 1090.0, 2440.0];
const OH: [f32; 3] = [500.0, 840.0, 2410.0];
const OO: [f32; 3] = [310.0, 720.0, 2240.0];
const EH: [f32; 3] = [530.0, 1840.0, 2480.0];
const EE: [f32; 3] = [290.0, 2290.0, 3010.0];

struct Call {
    long: f32,
    /// Hertz at the start, the middle and the end.
    pitch: [f32; 3],
    /// The mouth moves from one to the other.
    mouth: [[f32; 3]; 2],
    /// Hollows are smaller in small ones: above 1.
    size: f32,
    rough: f32,
    breath: f32,
    /// Beats a second and their depth.
    trill: (f32, f32),
}

fn call(c: &Call, seed: u32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut hollows = [Filter::new(RATE), Filter::new(RATE), Filter::new(RATE)];
    let (mut turn, mut shake, mut growl) = (0.0f32, 0.0f32, 0.0f32);
    let out = make(c.long, |t| {
        let part = t / c.long;
        let [a, b, z] = c.pitch;
        let hz = if part < 0.4 { a + (b - a) * part / 0.4 } else { b + (z - b) * (part - 0.4) / 0.6 };
        shake += (dice.noise() - shake) * 0.004;
        growl = (growl + hz * 0.5 / RATE as f32).fract();
        turn = (turn + hz * (1.0 + shake * c.rough * 6.0) / RATE as f32).fract();
        // The folds shut quickly: a saw with a rounded edge.
        let folds = (1.0 - turn * 2.0) - 0.4 * (std::f32::consts::TAU * turn).sin();
        let source = folds * (1.0 - c.rough * 0.5 * (growl * 2.0).floor()) + dice.noise() * c.breath;
        let voice: f32 = (0..3)
            .map(|i| {
                let hollow = (c.mouth[0][i] + (c.mouth[1][i] - c.mouth[0][i]) * part) * c.size;
                hollows[i].step(source, hollow, 6.0 + 2.0 * i as f32).band * [1.0, 0.75, 0.35][i]
            })
            .sum();
        let beat = 1.0 - c.trill.1 * (0.5 + 0.5 * sine(c.trill.0, t));
        (voice + folds * 0.06) * swell(t, c.long, 0.025, c.long * 0.45) * beat
    });
    finish(out, 0.8)
}

pub fn voice(throat: Throat, take: u32) -> Wave {
    let n = take as f32;
    let one = |long: f32, pitch: [f32; 3], mouth: [[f32; 3]; 2], size: f32, rough: f32, breath: f32, trill: (f32, f32)| {
        call(&Call { long, pitch, mouth, size, rough, breath, trill }, 700 + take * 17 + throat as u32 * 131)
    };
    match throat {
        Throat::Squeak => match take {
            0 => one(0.16, [620.0, 880.0, 700.0], [EE, AH], 1.7, 0.1, 0.1, (0.0, 0.0)),
            1 => all(&[
                (0.0, 0.8, one(0.1, [700.0, 760.0, 640.0], [EH, EE], 1.7, 0.1, 0.1, (0.0, 0.0))),
                (0.13, 1.0, one(0.14, [760.0, 980.0, 820.0], [EE, EH], 1.7, 0.1, 0.1, (0.0, 0.0))),
            ]),
            2 => one(0.2, [560.0, 700.0, 1040.0], [OO, EE], 1.7, 0.1, 0.1, (0.0, 0.0)),
            _ => one(0.24, [820.0, 640.0, 520.0], [EE, OO], 1.7, 0.15, 0.1, (24.0, 0.4)),
        },
        Throat::Grumble => match take {
            0 => one(0.26, [190.0, 230.0, 150.0], [EH, OH], 1.25, 0.7, 0.2, (0.0, 0.0)),
            1 => all(&[
                (0.0, 0.8, one(0.13, [220.0, 250.0, 210.0], [AH, EH], 1.25, 0.7, 0.2, (0.0, 0.0))),
                (0.16, 1.0, one(0.2, [240.0, 200.0, 140.0], [EH, OO], 1.25, 0.7, 0.2, (0.0, 0.0))),
            ]),
            2 => one(0.17, [150.0, 300.0, 280.0], [OH, EE], 1.25, 0.7, 0.25, (0.0, 0.0)),
            _ => one(0.38, [170.0, 260.0, 160.0], [OO, AH], 1.25, 0.8, 0.2, (17.0, 0.35)),
        },
        // Breath and effort, mouth half shut: no language.
        Throat::Gruff if take == 3 => one(0.14, [110.0, 185.0, 170.0], [OO, AH], 1.0, 0.3, 0.4, (0.0, 0.0)),
        Throat::Gruff => one(
            0.17 + 0.06 * n,
            [135.0 + 12.0 * n, 160.0 + 8.0 * n, 100.0],
            [[OH, AH, EH][take as usize % 3], OO],
            1.0,
            0.35,
            0.35,
            (0.0, 0.0),
        ),
        Throat::Clear => match take {
            0 => one(0.2, [250.0, 330.0, 290.0], [EH, EE], 1.16, 0.08, 0.25, (0.0, 0.0)),
            1 => one(0.13, [240.0, 380.0, 360.0], [OO, AH], 1.16, 0.08, 0.3, (0.0, 0.0)),
            2 => all(&[
                (0.0, 0.7, one(0.09, [260.0, 290.0, 270.0], [AH, AH], 1.16, 0.08, 0.35, (0.0, 0.0))),
                (0.12, 1.0, one(0.17, [310.0, 340.0, 230.0], [AH, EH], 1.16, 0.08, 0.25, (0.0, 0.0))),
            ]),
            _ => one(0.24, [330.0, 270.0, 200.0], [AH, OH], 1.16, 0.12, 0.35, (0.0, 0.0)),
        },
        Throat::Elder => match take {
            0 => one(0.42, [150.0, 170.0, 125.0], [OO, OO], 1.06, 0.2, 0.2, (6.5, 0.45)),
            1 => all(&[
                (0.0, 0.7, one(0.16, [165.0, 160.0, 150.0], [OH, OO], 1.06, 0.2, 0.3, (0.0, 0.0))),
                (0.2, 1.0, one(0.4, [160.0, 215.0, 135.0], [OH, AH], 1.06, 0.2, 0.3, (7.0, 0.4))),
            ]),
            2 => one(0.36, [190.0, 180.0, 130.0], [AH, OO], 1.06, 0.25, 0.4, (7.5, 0.5)),
            _ => all(&[
                (0.0, 1.0, one(0.14, [150.0, 175.0, 140.0], [EH, EH], 1.06, 0.2, 0.3, (0.0, 0.0))),
                (0.17, 0.9, one(0.13, [155.0, 180.0, 140.0], [EH, EH], 1.06, 0.2, 0.3, (0.0, 0.0))),
                (0.34, 0.8, one(0.22, [150.0, 160.0, 115.0], [EH, OH], 1.06, 0.2, 0.3, (0.0, 0.0))),
            ]),
        },
        Throat::Roar => {
            let deep = one(0.5 + 0.12 * n, [85.0, 125.0 + 12.0 * n, 62.0], [OO, AH], 0.72, 1.0, 0.7, (31.0 + 3.0 * n, 0.45));
            room(&deep, RATE, 0.2, 0.2)
        }
        Throat::Stone => {
            let low = one(0.55 + 0.1 * n, [58.0, 74.0 + 6.0 * n, 46.0], [OO, OH], 0.55, 1.0, 0.9, (19.0, 0.5));
            all(&[(0.0, 1.0, low), (0.03, 0.25, crate::effects::crumble(take + 4))])
        }
        Throat::Croak => one(0.34 + 0.08 * n, [88.0, 104.0 + 9.0 * n, 78.0], [OH, AH], 0.85, 0.5, 0.15, (33.0 - 4.0 * n, 0.9)),
        Throat::Blub => {
            let mut dice = Chance::new(900 + take);
            let mut out = one(0.3, [150.0, 210.0, 130.0], [OO, OH], 0.9, 0.2, 0.1, (11.0, 0.8));
            for _ in 0..4 {
                let (hz, mut turn) = (dice.between(190.0, 460.0), 0.0f32);
                let bubble = make(0.12, |t| {
                    turn += hz * (1.0 + 7.0 * t) / RATE as f32;
                    sine(1.0, turn) * fade(t, 24.0) * (t * 300.0).min(1.0)
                });
                lay(&mut out, &bubble, dice.between(0.0, 0.3), 0.7);
            }
            out
        }
        Throat::Chitter => {
            let mut dice = Chance::new(930 + take);
            let mut out = Wave::new();
            let mut at = 0.0;
            for i in 0..7 + 2 * take {
                let hz = 1900.0 + 260.0 * (i % 3) as f32;
                lay(&mut out, &puff(940 + i, 0.035, hz * 1.4, hz, 9.0, 60.0), at, 1.0);
                lay(&mut out, &one(0.03, [410.0, 520.0, 380.0], [EE, EH], 1.5, 0.6, 0.3, (0.0, 0.0)), at, 0.3);
                at += dice.between(0.028, 0.06);
            }
            out
        }
        Throat::Caw if take % 2 == 1 => all(&[
            (0.0, 0.8, one(0.15, [450.0, 540.0, 380.0], [EH, AH], 1.35, 1.0, 0.5, (41.0, 0.3))),
            (0.2, 1.0, one(0.24, [440.0, 510.0, 290.0], [EH, AH], 1.35, 1.0, 0.5, (37.0, 0.35))),
        ]),
        Throat::Caw => one(0.2 + 0.07 * n, [430.0, 520.0 + 40.0 * n, 330.0], [EH, AH], 1.35, 1.0, 0.5, (41.0, 0.3)),
        Throat::Moan => {
            let sigh = one(0.8 + 0.15 * n, [140.0, 175.0 + 12.0 * n, 105.0], [OO, OH], 0.9, 0.15, 0.9, (5.0, 0.35));
            room(&sigh, RATE, 0.6, 0.5)
        }
    }
}
/// For the parlour: hi-hi-hi, falling, short of breath.
pub fn giggle(take: u32) -> Wave {
    let mut out = Wave::new();
    let top = [330.0, 450.0, 270.0, 390.0][take as usize % 4];
    let mut at = 0.0;
    for i in 0..6 + take % 3 {
        let hz = top * (1.0 - 0.05 * i as f32) * if i == 1 { 1.12 } else { 1.0 };
        let hi =
            Call { long: 0.09, pitch: [hz * 1.1, hz, hz * 0.85], mouth: [EE, EH], size: 1.12, rough: 0.15, breath: 0.5, trill: (0.0, 0.0) };
        lay(&mut out, &call(&hi, 990 + i + take * 7), at, 1.0 - 0.1 * i as f32);
        at += 0.12 + 0.008 * i as f32;
    }
    out
}
