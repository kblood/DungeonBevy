//! Tools, stone, coins, blows, spells, signals: all from [`crate::dsp`]. `take` gives another one of the same kind.

use crate::dsp::*;

fn grit(seed: u32, seconds: f32, each: f32, low: f32, high: f32) -> Wave {
    // Small stones that fall: many short puffs, fewer and fewer.
    let mut dice = Chance::new(seed);
    let mut out = Wave::new();
    let mut at = 0.0;
    while at < seconds {
        let hz = dice.between(low, high);
        let long = dice.between(0.02, 0.07);
        let strong = dice.between(0.2, 1.0) * (1.0 - at / seconds).powf(0.7);
        lay(&mut out, &puff(seed ^ (at * 9000.0) as u32, long, hz, hz * 0.7, 3.0, 60.0), at, strong);
        at += dice.between(0.2, 1.8) / each;
    }
    out
}

pub fn pick(take: u32) -> Wave {
    let k = 1.0 + take as f32 * 0.09;
    all(&[
        (0.0, 0.7, puff(10 + take, 0.09, 2600.0 * k, 900.0, 1.6, 45.0)),
        (0.0, 0.35, body(0.16, &[(1240.0 * k, 0.6, 38.0), (2110.0 * k, 0.4, 50.0), (3370.0, 0.2, 60.0)])),
        (0.0, 0.8, thump(0.14, 210.0 * k, 90.0, 30.0)),
        (0.04, 0.9, grit(40 + take, 0.24, 60.0, 700.0, 2600.0)),
    ])
}
/// The pick on ore: it sings.
pub fn mine(take: u32) -> Wave {
    let k = [1.0, 1.122, 0.94, 1.26][take as usize % 4];
    all(&[
        (0.0, 0.8, pick(take + 5)),
        (0.0, 0.3, body(0.7, &[(1870.0 * k, 1.0, 9.0), (2806.0 * k, 0.6, 12.0), (4391.0 * k, 0.4, 16.0), (6120.0 * k, 0.2, 24.0)])),
    ])
}
pub fn crumble(take: u32) -> Wave {
    let fall = all(&[
        (0.0, 0.7, warm(thump(0.4, 170.0, 62.0, 10.0), 2.0)),
        (0.0, 1.0, puff(70 + take, 0.6, 1300.0, 260.0, 0.8, 7.0)),
        (0.02, 2.6, grit(90 + take, 0.85, 60.0, 350.0, 2400.0)),
        (0.3, 1.6, grit(95 + take, 0.7, 22.0, 700.0, 3200.0)),
    ]);
    room(&fall, RATE, 0.25, 0.3)
}
/// Laying a floor tile, a soft scrape and a tap.
pub fn lay_stone(take: u32) -> Wave {
    all(&[
        (0.0, 0.4, puff(120 + take, 0.14, 1500.0, 2300.0, 2.0, 12.0)),
        (0.12, 0.7, body(0.12, &[(640.0 + 40.0 * take as f32, 1.0, 40.0), (1480.0, 0.4, 60.0)])),
        (0.12, 0.6, thump(0.1, 190.0, 110.0, 40.0)),
    ])
}
fn bell_tones(hz: f32) -> [(f32, f32, f32); 6] {
    [(hz, 1.0, 3.2), (hz * 2.0, 0.55, 4.5), (hz * 2.76, 0.4, 6.5), (hz * 5.4, 0.22, 11.0), (hz * 8.9, 0.1, 18.0), (hz * 1.003, 0.6, 3.0)]
}
pub fn chime(take: u32) -> Wave {
    let hz = [784.0, 880.0, 1046.5, 1174.7][take as usize % 4];
    room(&all(&[(0.0, 0.8, body(0.9, &bell_tones(hz))), (0.07, 0.5, body(0.8, &bell_tones(hz * 1.5)))]), RATE, 0.3, 0.4)
}
pub fn coins(take: u32) -> Wave {
    let mut dice = Chance::new(200 + take);
    let mut out = Wave::new();
    let mut at = 0.0;
    for _ in 0..5 + take {
        let hz = dice.between(2900.0, 5200.0);
        let ring = body(0.22, &[(hz, 1.0, 26.0), (hz * 1.52, 0.7, 34.0), (hz * 2.31, 0.35, 48.0)]);
        lay(&mut out, &ring, at, dice.between(0.4, 1.0));
        at += dice.between(0.02, 0.075);
    }
    out
}
pub fn payday(_: u32) -> Wave {
    let mut out = Wave::new();
    for (i, hz) in [587.3f32, 740.0, 880.0, 1174.7].into_iter().enumerate() {
        lay(&mut out, &body(0.9, &bell_tones(hz)), 0.11 * i as f32, 0.5);
    }
    for i in 0..7 {
        lay(&mut out, &coins(i % 4), 0.25 + i as f32 * 0.1, 0.45);
    }
    room(&out, RATE, 0.2, 0.3)
}
pub fn hammer(take: u32) -> Wave {
    let k = 1.0 + take as f32 * 0.06;
    all(&[
        (0.0, 0.8, thump(0.16, 260.0, 120.0, 26.0)),
        (0.0, 0.5, body(0.2, &[(410.0 * k, 1.0, 26.0), (967.0 * k, 0.5, 34.0)])),
        (0.0, 0.4, puff(140 + take, 0.05, 3200.0, 2000.0, 1.0, 70.0)),
    ])
}
pub fn anvil(take: u32) -> Wave {
    let k = 1.0 + take as f32 * 0.03;
    let ring = body(
        0.9,
        &[(1046.0 * k, 0.8, 6.0), (1583.0 * k, 0.7, 7.0), (2712.0 * k, 0.6, 9.0), (4230.0 * k, 0.4, 13.0), (5870.0 * k, 0.2, 20.0)],
    );
    room(&all(&[(0.0, 0.8, ring), (0.0, 0.6, hammer(take))]), RATE, 0.2, 0.2)
}
pub fn page(take: u32) -> Wave {
    let (mut dice, mut filter) = (Chance::new(160 + take), Filter::new(RATE));
    make(0.32, |t| {
        let curl = swell(t, 0.32, 0.12, 0.08) * (0.5 + 0.5 * sine(31.0 + 40.0 * t, t).abs());
        filter.step(dice.noise(), 2300.0 + 6000.0 * t, 1.1).band * curl
    })
}

// ---- doors, bars, traps ----
/// Dry hinges: short slips, faster and faster, through a box of wood.
pub fn creak(take: u32) -> Wave {
    let (mut turn, mut dice) = (0.0f32, Chance::new(180 + take));
    let mut boxes = [Filter::new(RATE), Filter::new(RATE), Filter::new(RATE)];
    let long = 0.62;
    let out = make(long, |t| {
        let speed = 38.0 + 60.0 * (t / long).powf(1.4) + 14.0 * sine(5.0 + take as f32, t);
        turn += speed * (1.0 + 0.06 * dice.noise()) / RATE as f32;
        let slip = if turn >= 1.0 {
            turn -= 1.0;
            1.0
        } else {
            0.0
        } * 14.0;
        let tone: f32 = [420.0, 870.0, 1650.0].iter().zip(&mut boxes).map(|(hz, f)| f.step(slip, hz * (1.0 + 0.25 * t), 9.0).band).sum();
        tone * swell(t, long, 0.05, 0.12)
    });
    all(&[(0.0, 1.0, finish(out, 0.8)), (long - 0.04, 0.5, thump(0.16, 170.0, 80.0, 24.0))])
}
pub fn splinter(take: u32) -> Wave {
    let mut out = all(&[(0.0, 1.0, thump(0.4, 150.0, 55.0, 11.0)), (0.0, 0.8, puff(190 + take, 0.25, 1900.0, 500.0, 0.8, 14.0))]);
    let mut dice = Chance::new(210 + take);
    for _ in 0..12 {
        let hz = dice.between(280.0, 1300.0);
        lay(&mut out, &body(0.1, &[(hz, 1.0, 45.0), (hz * 1.7, 0.6, 55.0)]), dice.between(0.0, 0.45).powf(1.4), dice.between(0.2, 0.7));
    }
    room(&out, RATE, 0.25, 0.3)
}
pub fn bars(_: u32) -> Wave {
    let iron = |k: f32| {
        body(
            1.1,
            &[
                (233.0 * k, 0.9, 5.0),
                (391.0 * k, 0.8, 6.0),
                (617.0 * k, 0.7, 7.0),
                (1130.0 * k, 0.6, 9.0),
                (1964.0 * k, 0.4, 13.0),
                (3110.0 * k, 0.25, 19.0),
            ],
        )
    };
    let out = all(&[
        (0.0, 0.5, puff(220, 0.3, 900.0, 1600.0, 4.0, 3.0)),
        (0.3, 1.0, iron(1.0)),
        (0.3, 0.8, thump(0.2, 180.0, 70.0, 18.0)),
        (0.47, 0.45, iron(1.31)),
        (0.6, 0.2, iron(1.12)),
    ]);
    room(&out, RATE, 0.35, 0.5)
}
pub fn spring(take: u32) -> Wave {
    let mut turn = 0.0f32;
    let twang = make(0.45, |t| {
        turn += (190.0 + 520.0 * fade(t, 14.0) + 26.0 * sine(23.0, t)) / RATE as f32;
        let s = sine(1.0, turn);
        (s + 0.5 * sine(3.0, turn)) * fade(t, 8.0)
    });
    all(&[(0.0, 0.7, twang), (0.0, 0.6, anvil(take + 2)), (0.0, 0.5, puff(230, 0.05, 4000.0, 2500.0, 1.0, 60.0))])
}
pub fn gong(_: u32) -> Wave {
    // The high parts come in late, as in a real one.
    let tones = [
        (98.0, 1.0, 1.1, 0.0),
        (147.3, 0.7, 1.3, 0.0),
        (211.0, 0.6, 1.5, 0.1),
        (293.0, 0.5, 1.9, 0.2),
        (418.0, 0.45, 2.3, 0.28),
        (587.0, 0.35, 2.8, 0.34),
        (861.0, 0.25, 3.4, 0.4),
    ];
    let out = make(2.6, |t| {
        tones
            .iter()
            .map(|(hz, s, speed, late)| sine(*hz + 0.8 * sine(3.1, t), t) * s * fade(t, *speed) * (t / (late + 0.01)).min(1.0))
            .sum()
    });
    room(&all(&[(0.0, 1.0, out), (0.0, 0.7, warm(thump(0.3, 160.0, 70.0, 12.0), 1.8))]), RATE, 0.35, 0.4)
}
pub fn hiss(take: u32) -> Wave {
    let (mut dice, mut f) = (Chance::new(240 + take), Filter::new(RATE));
    make(0.8, |t| f.step(dice.noise(), 5200.0 - 3600.0 * t, 0.8).band * swell(t, 0.8, 0.03, 0.6))
}
pub fn rumble(take: u32) -> Wave {
    let (mut dice, mut f, mut g) = (Chance::new(250 + take), Filter::new(RATE), Filter::new(RATE));
    let low = make(1.8, |t| {
        let n = f.step(dice.noise(), 70.0 + 50.0 * sine(0.7, t), 1.6).low;
        g.step(n * (1.0 + 0.5 * sine(9.0, t)), 160.0, 0.7).low * swell(t, 1.8, 0.35, 0.8) * 5.0
    });
    let air =
        make(1.8, |t| (0.6 * sine(73.4, t) + 0.8 * sine(146.6 + 2.0 * sine(4.0, t), t) + 0.6 * sine(220.4, t)) * 0.3 * swell(t, 1.8, 0.7, 0.8));
    let glow = make(1.8, |t| sine(293.7 + 3.0 * sine(2.0, t), t) * 0.2 * swell(t, 1.8, 0.9, 0.7));
    let stones = grit(260 + take, 1.2, 26.0, 300.0, 1400.0);
    room(&all(&[(0.0, 0.6, warm(low, 2.4)), (0.0, 0.9, air), (0.0, 1.0, glow), (0.2, 1.4, stones)]), RATE, 0.4, 0.4)
}

// ---- blows ----
pub fn swing(take: u32) -> Wave {
    let (mut dice, mut f) = (Chance::new(300 + take), Filter::new(RATE));
    let top = 1500.0 + 300.0 * take as f32;
    make(0.2, |t| f.step(dice.noise(), 420.0 + top * (std::f32::consts::PI * t / 0.2).sin(), 2.4).band * swell(t, 0.2, 0.1, 0.09))
}
pub fn heave(take: u32) -> Wave {
    let (mut dice, mut f) = (Chance::new(310 + take), Filter::new(RATE));
    make(0.36, |t| f.step(dice.noise(), 190.0 + 620.0 * (std::f32::consts::PI * t / 0.36).sin(), 1.8).band * swell(t, 0.36, 0.2, 0.14))
}
pub fn thud(take: u32) -> Wave {
    let k = 1.0 + 0.1 * take as f32;
    all(&[
        (0.0, 0.9, warm(thump(0.18, 260.0 * k, 84.0 * k, 22.0), 1.6)),
        (0.0, 0.9, puff(320 + take, 0.09, 1300.0 * k, 450.0, 0.9, 38.0)),
        (0.012, 0.25, body(0.08, &[(520.0 * k, 1.0, 55.0)])),
    ])
}
pub fn clang(take: u32) -> Wave {
    let k = [1.0, 1.13, 0.89][take as usize % 3];
    all(&[
        (
            0.0,
            0.6,
            body(
                0.6,
                &[
                    (823.0 * k, 0.8, 10.0),
                    (1391.0 * k, 0.8, 12.0),
                    (2237.0 * k, 0.7, 15.0),
                    (3571.0 * k, 0.5, 20.0),
                    (5410.0 * k, 0.3, 28.0),
                ],
            ),
        ),
        (0.0, 0.45, thud(take)),
        (0.0, 0.4, puff(330 + take, 0.04, 5200.0, 3000.0, 0.8, 80.0)),
    ])
}
pub fn fire(take: u32) -> Wave {
    let (mut dice, mut f, mut g) = (Chance::new(340 + take), Filter::new(RATE), Filter::new(RATE));
    let roar = make(0.6, |t| {
        let n = dice.noise();
        let crack = if dice.unit() > 0.9985 { 3.0 } else { 0.0 };
        (f.step(n, 240.0 + 900.0 * fade(t, 6.0), 0.8).band * 1.6 + g.step(crack, 2400.0, 2.0).band * 2.0) * swell(t, 0.6, 0.03, 0.45)
    });
    all(&[(0.0, 1.0, roar), (0.0, 0.5, thump(0.25, 130.0, 60.0, 14.0))])
}
pub fn frost(take: u32) -> Wave {
    let mut dice = Chance::new(350 + take);
    let mut out = puff(355 + take, 0.3, 6500.0, 3500.0, 1.2, 12.0).iter().map(|s| s * 0.5).collect();
    for i in 0..9 {
        let hz = dice.between(2300.0, 6400.0);
        lay(
            &mut out,
            &body(0.3, &[(hz, 1.0, 20.0), (hz * 1.41, 0.5, 28.0)]),
            i as f32 * dice.between(0.012, 0.035),
            dice.between(0.15, 0.5),
        );
    }
    out
}
pub fn splat(take: u32) -> Wave {
    let mut out = puff(360 + take, 0.22, 700.0, 260.0, 1.8, 15.0);
    let mut dice = Chance::new(365 + take);
    for _ in 0..5 {
        let (hz, mut turn) = (dice.between(240.0, 700.0), 0.0f32);
        let drop = make(0.09, |t| {
            turn += hz * (1.0 + 9.0 * t) / RATE as f32;
            sine(1.0, turn) * fade(t, 34.0) * (t * 400.0).min(1.0)
        });
        lay(&mut out, &drop, dice.between(0.0, 0.2), dice.between(0.3, 0.8));
    }
    out
}
pub fn zap(take: u32) -> Wave {
    let (mut turn, mut dice) = (0.0f32, Chance::new(370 + take));
    let k = 1.0 + 0.12 * take as f32;
    let beam = make(0.36, |t| {
        turn += (330.0 + 1250.0 * fade(t, 12.0) + 420.0 * dice.noise()) * k / RATE as f32;
        (sine(1.0, turn + 0.11 * sine(2.0, turn)) + 0.25 * sine(1.51, turn)) * fade(t, 9.0) * (t * 300.0).min(1.0)
    });
    // Crackling at the end, like a spark that jumps once more.
    let crack = puff(377 + take, 0.03, 3600.0, 2600.0, 1.0, 90.0);
    all(&[
        (0.0, 0.8, beam),
        (0.0, 0.4, puff(375 + take, 0.2, 4200.0, 1500.0, 1.4, 18.0)),
        (0.13 + 0.03 * take as f32, 0.6, crack.clone()),
        (0.21, 0.4, crack),
    ])
}
pub fn dusk(take: u32) -> Wave {
    let (mut turn, k) = (0.0f32, 1.0 - 0.08 * take as f32);
    let out = make(0.6, |t| {
        turn += (300.0 * k - 170.0 * t) / RATE as f32;
        (sine(1.0, turn) + 0.7 * sine(1.498, turn) + 0.5 * sine(2.02, turn)) * swell(t, 0.6, 0.12, 0.4) * (0.7 + 0.3 * sine(17.0, t))
    });
    room(&all(&[(0.0, 0.8, out), (0.0, 0.5, puff(380 + take, 0.5, 500.0, 1500.0, 1.5, 5.0))]), RATE, 0.4, 0.3)
}
pub fn holy(take: u32) -> Wave {
    let k = [1.0, 1.122][take as usize % 2];
    let out = make(0.8, |t| {
        [523.3, 659.3, 784.0, 1046.5].iter().map(|hz| sine(hz * k * (1.0 + 0.004 * sine(5.5, t)), t)).sum::<f32>()
            * swell(t, 0.8, 0.03, 0.7)
    });
    room(&all(&[(0.0, 0.6, out), (0.0, 0.4, body(0.7, &bell_tones(1568.0 * k)))]), RATE, 0.35, 0.3)
}
pub fn blast(take: u32) -> Wave {
    let out = all(&[
        (0.0, 0.8, warm(thump(0.8, 170.0, 44.0, 5.5), 2.6)),
        (0.0, 1.1, puff(390 + take, 0.8, 2000.0, 160.0, 0.7, 6.0)),
        (0.08, 1.4, grit(395 + take, 0.9, 40.0, 300.0, 1700.0)),
    ]);
    room(&out, RATE, 0.3, 0.4)
}
pub fn bow(take: u32) -> Wave {
    let k = 1.0 + 0.08 * take as f32;
    all(&[
        (0.0, 0.7, body(0.16, &[(196.0 * k, 1.0, 26.0), (392.0 * k, 0.6, 32.0), (590.0 * k, 0.4, 40.0)])),
        (0.02, 0.7, swing(take)),
        (0.0, 0.4, puff(400 + take, 0.03, 3000.0, 2000.0, 1.0, 90.0)),
    ])
}

// ---- magic and good news ----
pub fn cast(take: u32) -> Wave {
    let mut turn = 0.0f32;
    let k = 1.0 + 0.1 * take as f32;
    let up = make(0.7, |t| {
        turn += (170.0 + 620.0 * (t / 0.7).powi(2)) * k / RATE as f32;
        (sine(1.0, turn) + 0.6 * sine(1.5, turn) + 0.4 * sine(3.0, turn)) * swell(t, 0.7, 0.25, 0.2) * (0.75 + 0.25 * sine(13.0, t))
    });
    room(
        &all(&[(0.0, 0.7, up), (0.0, 0.4, puff(410 + take, 0.7, 900.0, 5200.0, 2.0, 1.0)), (0.6, 0.5, body(0.6, &bell_tones(1174.7 * k)))]),
        RATE,
        0.35,
        0.4,
    )
}
fn tune(notes: &[(f32, f32)], strong: f32) -> Wave {
    let mut out = Wave::new();
    for (at, hz) in notes {
        lay(&mut out, &body(1.0, &bell_tones(*hz)), *at, strong);
        lay(&mut out, &make(0.35, |t| (sine(*hz, t) + 0.3 * sine(hz * 3.0, t)) * swell(t, 0.35, 0.01, 0.3)), *at, strong * 0.6);
    }
    room(&out, RATE, 0.3, 0.4)
}
pub fn heal(_: u32) -> Wave {
    tune(&[(0.0, 784.0), (0.08, 987.8), (0.16, 1174.7), (0.24, 1568.0)], 0.4)
}
pub fn level_up(_: u32) -> Wave {
    tune(&[(0.0, 587.3), (0.1, 740.0), (0.2, 880.0), (0.3, 1174.7), (0.3, 880.0)], 0.5)
}
pub fn learned(_: u32) -> Wave {
    tune(&[(0.0, 440.0), (0.14, 659.3), (0.28, 587.3), (0.42, 880.0)], 0.5)
}
pub fn turned(_: u32) -> Wave {
    tune(&[(0.0, 523.3), (0.12, 659.3), (0.24, 523.3), (0.36, 784.0), (0.48, 1046.5)], 0.45)
}
pub fn escaped(_: u32) -> Wave {
    all(&[(0.0, 1.0, tune(&[(0.0, 880.0), (0.16, 830.6), (0.32, 698.5), (0.52, 554.4)], 0.5)), (0.0, 0.4, page(3)), (0.2, 0.4, page(4))])
}
pub fn built(_: u32) -> Wave {
    all(&[(0.0, 0.8, hammer(0)), (0.13, 0.9, hammer(2)), (0.26, 1.0, hammer(1)), (0.3, 0.35, chime(0))])
}

/// Brass: many overtones that open with the breath.
fn brass(hz: f32, long: f32, rough: f32) -> Wave {
    let (mut turn, mut f) = (0.0f32, Filter::new(RATE));
    make(long, |t| {
        let breath = swell(t, long, 0.09, 0.2);
        turn = (turn + hz * (1.0 - 0.03 * fade(t, 25.0) + 0.004 * sine(5.0, t)) / RATE as f32).fract();
        let reed = (turn * 2.0 - 1.0) * (1.0 + rough * sine(27.0, t));
        f.step(reed, hz * (1.5 + 6.0 * breath), 0.9).low * breath
    })
}
pub fn horn(_: u32) -> Wave {
    let mut out = Wave::new();
    for (at, hz, long) in [(0.0, 146.8, 0.5), (0.45, 146.8, 0.25), (0.65, 220.0, 1.3)] {
        lay(&mut out, &brass(hz, long, 0.1), at, 0.8);
        lay(&mut out, &brass(hz * 1.005, long, 0.0), at + 0.015, 0.6);
        lay(&mut out, &brass(hz * 0.5, long, 0.2), at, 0.5);
    }
    room(&out, RATE, 0.5, 0.8)
}
pub fn alarm(_: u32) -> Wave {
    let mut out = Wave::new();
    for i in 0..4 {
        let hz = if i % 2 == 0 { 523.3 } else { 415.3 };
        lay(&mut out, &body(0.5, &bell_tones(hz)), i as f32 * 0.2, 0.7);
        lay(&mut out, &brass(hz * 0.5, 0.18, 0.4), i as f32 * 0.2, 0.6);
    }
    room(&out, RATE, 0.3, 0.3)
}
pub fn heart(_: u32) -> Wave {
    let beat =
        |strong: f32, k: f32| all(&[(0.0, strong * 0.8, warm(thump(0.34, 150.0 * k, 64.0 * k, 11.0), 3.0)), (0.0, strong * 0.5, puff(430, 0.12, 420.0, 180.0, 1.0, 26.0))]);
    let glow = make(0.9, |t| (sine(110.0, t) + 0.6 * sine(164.8, t)) * swell(t, 0.9, 0.2, 0.6) * 0.16);
    // Embers that settle after the second beat.
    let settle = grit(431, 0.3, 26.0, 900.0, 2600.0);
    room(&all(&[(0.0, 1.0, beat(1.0, 1.0)), (0.27, 0.75, beat(1.0, 1.22)), (0.0, 1.0, glow), (0.34, 0.5, settle)]), RATE, 0.25, 0.2)
}
pub fn won(_: u32) -> Wave {
    let mut out = tune(&[(0.0, 587.3), (0.18, 740.0), (0.36, 880.0), (0.54, 1174.7), (0.9, 1174.7), (0.9, 740.0)], 0.4);
    for (at, hz, long) in [(0.0, 146.8, 0.5), (0.54, 220.0, 0.4), (0.9, 293.7, 1.4), (0.9, 185.0, 1.4), (0.9, 220.0, 1.4)] {
        lay(&mut out, &brass(hz, long, 0.0), at, 0.45);
    }
    room(&out, RATE, 0.3, 0.6)
}
pub fn lost(_: u32) -> Wave {
    let mut out = Wave::new();
    for (at, hz, long) in [(0.0, 220.0, 0.6), (0.55, 207.7, 0.6), (1.1, 174.6, 0.6), (1.65, 146.8, 1.8), (1.65, 87.3, 1.8)] {
        lay(&mut out, &brass(hz, long, 0.15), at, 0.6);
    }
    lay(&mut out, &gong(0), 1.65, 0.5);
    room(&out, RATE, 0.5, 0.6)
}

// ---- bones, water, buttons ----
pub fn bones(take: u32) -> Wave {
    let mut dice = Chance::new(500 + take);
    let mut out = Wave::new();
    let mut at = 0.0;
    for _ in 0..9 + 2 * take {
        let hz = dice.between(620.0, 1900.0);
        lay(&mut out, &body(0.07, &[(hz, 1.0, 60.0), (hz * 2.4, 0.5, 80.0)]), at, dice.between(0.3, 1.0));
        lay(&mut out, &puff(510 + take, 0.02, hz * 2.0, hz, 1.0, 120.0), at, 0.3);
        at += dice.between(0.02, 0.09);
    }
    room(&out, RATE, 0.15, 0.15)
}
pub fn drip(take: u32) -> Wave {
    let (hz, mut turn) = (900.0 + 260.0 * take as f32, 0.0f32);
    let drop = make(0.12, |t| {
        turn += hz * (1.0 + 5.0 * t) / RATE as f32;
        sine(1.0, turn) * fade(t, 30.0) * (t * 500.0).min(1.0)
    });
    room(&drop, RATE, 0.8, 1.0)
}
pub fn click(_: u32) -> Wave {
    all(&[(0.0, 0.8, body(0.07, &[(720.0, 1.0, 60.0), (1430.0, 0.5, 80.0)])), (0.0, 0.4, puff(520, 0.02, 3500.0, 2500.0, 1.0, 120.0))])
}
pub fn hover(_: u32) -> Wave {
    body(0.04, &[(1050.0, 1.0, 90.0), (1580.0, 0.3, 110.0)])
}
pub fn open(_: u32) -> Wave {
    all(&[(0.0, 0.7, page(1)), (0.1, 0.8, click(0))])
}
pub fn close(_: u32) -> Wave {
    all(&[(0.0, 0.8, click(0)), (0.03, 0.6, page(2))])
}
pub fn refused(_: u32) -> Wave {
    all(&[(0.0, 0.8, brass(130.8, 0.13, 0.5)), (0.14, 0.9, brass(103.8, 0.2, 0.5))])
}
pub fn lift(_: u32) -> Wave {
    let mut turn = 0.0f32;
    make(0.22, |t| {
        turn += (260.0 + 1700.0 * t) / RATE as f32;
        sine(1.0, turn) * swell(t, 0.22, 0.03, 0.1)
    })
}
pub fn drop(take: u32) -> Wave {
    all(&[(0.0, 0.8, thud(take)), (0.02, 0.3, puff(530 + take, 0.16, 800.0, 400.0, 0.8, 18.0))])
}
