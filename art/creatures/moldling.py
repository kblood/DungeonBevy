"""Moldling: the worker. A small mole-like digger with huge claws and a candle stub on its head."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

FUR, BELLY, SKIN, CLAW, WAX = '#5a4152', '#a98a86', '#e39a8d', '#efe3c4', '#f2e6c0'
m = Model('moldling', 'Moldling', height=1.0, side='dungeon', about='Digs, carries gold and claims floor.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .02, .24), (0, .02, .40), 'root')
m.bone('chest', (0, .0, .42), (0, -.02, .62), 'hips')
m.bone('head', (0, -.05, .62), (0, -.10, .84), 'chest')
m.bone('nose', (0, -.24, .68), (0, -.36, .67), 'head')
m.bone('flame', (0, -.04, .94), (0, -.04, 1.06), 'head')
m.bone('tail', (0, .20, .24), (0, .36, .18), 'hips')
m.bones_lr('arm', (.19, -.03, .56), (.32, -.05, .42), 'chest')
m.bones_lr('fore', (.32, -.05, .42), (.36, -.14, .27), 'arm')
m.bones_lr('hand', (.36, -.14, .27), (.37, -.24, .15), 'fore')
m.bones_lr('leg', (.11, .02, .25), (.13, -.03, .14), 'hips')
m.bones_lr('shin', (.13, -.03, .14), (.13, .02, .03), 'leg')
m.bones_lr('foot', (.13, .02, .03), (.13, -.12, .03), 'shin')
m.bone('pebble', (.37, -.28, .16), (.37, -.28, .24), 'hand_l', hidden=True)
m.bone('dirt', (0, 0, .02), (0, 0, .2), 'root', hidden=True)

# ---- body
m.tube([(0, .05, .14), (0, .05, .26), (0, .02, .42), (0, -.02, .56), (0, -.04, .68)], [.15, .235, .24, .20, .13], FUR, ['hips', 'chest'], seg=12)
m.ball('hips', (0, -.09, .31), (.17, .13, .17), BELLY)
m.ball('head', (0, -.08, .74), (.19, .21, .17), FUR, seg=12)
m.tube([(0, -.20, .72), (0, -.30, .69), (0, -.35, .68)], [.12, .075, .04], BELLY, ['head', 'nose'])
m.ball('nose', (0, -.37, .685), .045, SKIN, seg=8, rings=5)
for x in (-1, 1):
    m.spike('nose', (x * .02, -.31, .65), (x * .022, -.335, .59), .018, CLAW, seg=4)       # teeth
m.ball('head', (.095, -.235, .785), (.036, .03, .042), '#fff2b0', seg=8, rings=5, glow=2.2, mirror=True)
m.ball('head', (.098, -.262, .785), (.014, .01, .022), '#1a0f14', seg=6, rings=4, mirror=True)
m.ball('head', (.17, .0, .83), (.05, .025, .06), SKIN, seg=8, rings=5, mirror=True)       # ears
m.spike('head', (0, .1, .84), (0, .2, .93), .05, FUR)
# ---- candle
m.lathe('head', (0, -.04, .86), [(.085, 0), (.075, .03), (.05, .045), (.047, .10), (.03, .105)], WAX, seg=8)
m.tube([(0, -.04, .95), (0, -.04, .99), (0, -.04, 1.06)], [.018, .032, .003], '#ffb347', 'flame', seg=6, glow=5)
# ---- limbs
m.tube([(.17, -.02, .57), (.26, -.04, .49), (.32, -.05, .42), (.35, -.10, .34), (.36, -.15, .25)], [.075, .07, .068, .075, .07], FUR, ['arm_l', 'fore_l'], mirror=True)
m.ball('hand_l', (.365, -.19, .21), (.085, .075, .06), SKIN, seg=8, rings=5, mirror=True)
for i in range(4):
    x = .305 + i * .04
    m.spike('hand_l', (x, -.23, .20), (x + (i - 1.5) * .012, -.36, .10), .024, CLAW, seg=5, mirror=True)
m.tube([(.10, .02, .27), (.13, -.02, .15), (.13, .02, .05)], [.09, .07, .055], FUR, ['leg_l', 'shin_l'], mirror=True)
m.ball('foot_l', (.13, -.05, .035), (.065, .11, .035), SKIN, seg=8, rings=5, mirror=True)
m.tube([(0, .20, .25), (0, .30, .20), (0, .38, .17)], [.05, .03, .008], SKIN, 'tail', seg=6)
m.tube([(-.2, .06, .33), (0, -.14, .335), (.2, .06, .33)], [.02, .02, .02], '#3a2418', 'hips', seg=5)      # strap
m.box('hips', (.17, .10, .30), (.10, .10, .13), '#7a5330')                                            # pouch
# ---- effect props
m.ball('pebble', (.37, -.28, .16), .06, '#7d7a80', seg=6, rings=4, jitter=.01)
for i in range(9):
    a = i * 2 * pi / 9; m.ball('dirt', (.28 * cos(a), .28 * sin(a), .05), .08 + .03 * (i % 3), '#4a3527', seg=6, rings=4, jitter=.02)

LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
def flick(t, n=3): return {'flame': size(1, 1, 1 + .18 * wave(t, 0, n)) * ry(7 * wave(t, .3, n))}
def stand(p, t=0): return m.plant(merge(p, flick(t)), LEGS)

def idle(t):
    b = wave(t)
    return stand({'hips': move(0, 0, -.008 + .008 * b), 'chest': rx(2 * b), 'head': rx(-3 * b) * rz(9 * wave(t, .1)), 'nose': rx(9 * wave(t, 0, 4)),
                  'arm_l': rx(3 * b), 'arm_r': rx(-3 * b), 'tail': rz(12 * wave(t))}, t)
def gait(t, amp, stride, lift, duty, lean):
    p = {'hips': move(0, 0, -.02 + amp * .02 * wave(t, .1, 2)) * rx(-lean) * ry(4 * amp * wave(t)) * rz(6 * wave(t, .25)), 'chest': rz(-9 * wave(t, .25)),
         'head': rx(lean * .8), 'arm_l': rx(-26 * amp * wave(t, .25)), 'arm_r': rx(26 * amp * wave(t, .25)), 'fore_l': rx(14), 'fore_r': rx(14), 'tail': rz(18 * wave(t))}
    return m.step(merge(p, flick(t, 2)), t, LEGS, stride, lift, duty)
def scratch(t):
    r, l = track(t, (0, 0), (.22, 1), (.38, -1), (.6, 0), (1, 0)), track(t, (0, 0), (.4, .6), (.55, 1), (.7, -1), (1, 0))
    return stand({'chest': rz(-26 * r + 26 * l) * rx(-8 * bump(t, .1, .5, .95)), 'arm_r': rx(35 + 65 * r if r else 0), 'arm_l': rx(35 + 65 * l if l else 0),
                  'fore_r': rx(25 * abs(r)), 'fore_l': rx(25 * abs(l)), 'head': rx(10 * bump(t, .1, .5, .95))}, t)
def toss(t):
    a = track(t, (0, 0), (.4, -70), (.56, 130), (.75, 60), (1, 0))
    p = {'chest': rz(track(t, (0, 0), (.4, 30), (.58, -28), (1, 0))), 'arm_l': rx(a), 'fore_l': rx(20 * bump(t, 0, .4, .7)), 'head': rx(4)}
    if .08 < t < .55: p['pebble'] = size(ramp(t, .08, .2))
    return stand(p, t)
def burrow(t):
    z = track(t, (0, 0), (.15, .10), (.4, -1.25), (.62, -1.25), (.8, .12), (1, 0)); d = bump(t, .15, .4, .62) + bump(t, .5, .75, 1)
    s = 80 * wave(t, 0, 8) * bump(t, .05, .3, .98)
    return merge({'hips': move(0, 0, z) * rx(-25 * bump(t, .1, .3, .7)), 'arm_l': rx(70 * bump(t, .02, .3, 1) + s * .4), 'arm_r': rx(70 * bump(t, .02, .3, 1) - s * .4),
                  'dirt': size(max(d, .001) * 1.3)}, flick(t))
def hit(t):
    k = bump(t, 0, .25, 1); return stand({'hips': move(0, .05 * k, -.03 * k), 'chest': rx(24 * k), 'head': rx(20 * k) * rz(18 * k), 'arm_l': ry(40 * k), 'arm_r': ry(-40 * k)}, t)
def death(t):
    f = track(t, (0, 0), (.2, -12), (.55, 88), (.65, 80), (.75, 88), (1, 88)); k = ramp(t, .1, .55)
    return {'root': rx(f) * move(0, .1 * k, .20 * k), 'arm_l': ry(55 * k), 'arm_r': ry(-55 * k), 'leg_l': rx(30 * k), 'leg_r': rx(12 * k), 'head': rz(25 * k), 'flame': size(1 - ramp(t, .5, .8))}
def sleep(t):
    b = wave(t); return {'root': rx(-62) * move(0, .10, .13), 'hips': size(1 + .025 * b), 'chest': rx(-34), 'head': rx(-28 + 2 * b), 'arm_l': rx(60), 'arm_r': rx(60), 'fore_l': rx(50), 'fore_r': rx(50),
                         'leg_l': rx(80), 'leg_r': rx(80), 'shin_l': rx(-70), 'shin_r': rx(-70), 'flame': size(.35 + .05 * b)}
def eat(t):
    k = .5 + .5 * wave(t, .75); c = wave(t, 0, 4)
    return stand({'chest': rx(-10), 'head': rx(-6 * k + 3 * c), 'nose': rx(8 * c), 'arm_l': rx(40 + 38 * k), 'arm_r': rx(40 + 38 * k), 'fore_l': rx(45 * k) * rz(-20), 'fore_r': rx(45 * k) * rz(20)}, t)
def work(t):
    a = .5 + .5 * wave(t); b = 1 - a
    return stand({'hips': rx(-14) * move(0, 0, -.03), 'chest': rz(20 * wave(t)) * rx(-8), 'arm_l': rx(20 + 95 * a), 'arm_r': rx(20 + 95 * b), 'fore_l': rx(30 * b), 'fore_r': rx(30 * a), 'head': rx(16), 'tail': rz(25 * wave(t))}, t)
def carried(t):
    s = wave(t); k = wave(t, 0, 2); return merge({'root': move(0, 0, .25) * ry(7 * s), 'head': rx(14), 'arm_l': rx(110 + 25 * k) * ry(20), 'arm_r': rx(110 - 25 * k) * ry(-20), 'leg_l': rx(30 * k), 'leg_r': rx(-30 * k), 'shin_l': rx(-30), 'shin_r': rx(-30)}, flick(t, 2))
def cheer(t):
    j = abs(wave(t)); p = {'hips': move(0, 0, .16 * j), 'arm_l': rx(150) * ry(18 * wave(t, 0, 2)), 'arm_r': rx(150) * ry(-18 * wave(t, 0, 2)), 'head': rx(14)}
    return merge(p, {'leg_l': rx(14 * j), 'leg_r': rx(-14 * j)}, flick(t))
def spawn(t):
    z = track(t, (0, -1.2), (.45, .15), (.6, 0), (1, 0)); k = bump(t, .2, .5, .95)
    return merge({'root': move(0, 0, z), 'arm_l': rx(130 * k), 'arm_r': rx(130 * k), 'head': rx(12 * k) * rz(20 * wave(t, 0, 2) * ramp(t, .6, .7) * (1 - ramp(t, .85, 1))), 'dirt': move(0, 0, -z) * size(max(bump(t, 0, .4, .8), .001))}, flick(t))

m.clip('idle', 2.4, idle)
m.clip('walk', .7, lambda t: gait(t, 1, .30, .07, .6, 6), speed=.30 / (.6 * .7))
m.clip('run', .42, lambda t: gait(t, 1.5, .38, .10, .45, 16), speed=.38 / (.45 * .42))
m.clip('attack_a', .9, scratch); m.clip('attack_b', 1.0, toss); m.clip('special', 1.8, burrow)
m.clip('hit', .45, hit); m.clip('death', 1.3, death); m.clip('sleep', 3.0, sleep); m.clip('eat', 1.4, eat)
m.clip('work', .8, work); m.clip('carried', 1.2, carried); m.clip('cheer', .9, cheer); m.clip('spawn', 1.3, spawn)
m.attack('attack_a', 'Claw scratch', 'melee', [.30, .55], .9, '#efe3c4')
m.attack('attack_b', 'Pebble toss', 'projectile', .54, 6, '#7d7a80', bone='hand_l', at=(.37, -.28, .16))
m.attack('special', 'Panic burrow', 'self', .7, 0, '#4a3527', effect='shield', about='Dives into the floor for a moment; nothing can hit it.')
m.done()
