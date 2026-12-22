"""Lanternjaw: the controller. A deep-sea angler fish on two thick legs. Its lure has grown into an old ship's lantern,
a broken harpoon still sticks in its back and somebody's boot is caught between its teeth."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

SKINC, TOP, BELLY, FIN, RIB = '#54406f', '#2f3560', '#b592a4', '#c2602f', '#e8a052'
GUM, THROAT, TOOTH, BRASS, RUST = '#a82f55', '#4a1030', '#f4ead0', '#d9a441', '#8a5136'
LURE, EYE, HORN = '#5ff5dc', '#ffc93c', '#2a2140'
m = Model('lanternjaw', 'Lanternjaw', height=1.8, side='dungeon', about='Holds one hero spellbound with its lantern, then bites.')

# ---- bones
HINGE = (0, .22, .92)
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .16, .66), (0, .16, 1.0), 'root')
m.bone('head', HINGE, (0, -.1, 1.45), 'hips')
m.bone('jaw', HINGE, (0, -.55, .7), 'hips')
m.bone('tongue', (0, -.18, .80), (0, -.62, .86), 'jaw')
m.bone('lure1', (0, -.20, 1.42), (0, -.22, 1.68), 'head')
m.bone('lure2', (0, -.22, 1.68), (0, -.50, 1.88), 'lure1')
m.bone('lure3', (0, -.50, 1.88), (0, -.98, 1.80), 'lure2')
m.bone('lantern', (0, -.98, 1.80), (0, -.98, 1.50), 'lure3')
m.bone('bulb', (0, -.98, 1.53), (0, -.98, 1.63), 'lantern')
m.bone('dorsal', (0, .5, 1.3), (0, .6, 1.6), 'hips')
m.bone('tail1', (0, .70, .92), (0, .98, .92), 'hips')
m.bone('tail2', (0, .98, .92), (0, 1.22, .98), 'tail1')
m.bone('tail3', (0, 1.22, .98), (0, 1.55, 1.05), 'tail2')
m.bones_lr('lid', (.32, -.43, 1.31), (.32, -.43, 1.42), 'head')
m.bones_lr('fin', (.46, .18, .86), (.68, .24, .84), 'hips')
m.bones_lr('fintip', (.68, .24, .84), (.95, .32, .82), 'fin')
m.bones_lr('leg', (.33, .18, .64), (.42, -.06, .38), 'hips')
m.bones_lr('shin', (.42, -.06, .38), (.40, .12, .11), 'leg')
m.bones_lr('foot', (.40, .12, .11), (.40, -.14, .05), 'shin')
m.bone('ring1', (0, -.98, 1.53), (0, -1.1, 1.53), 'lantern', hidden=True)
m.bone('ring2', (0, -.98, 1.53), (0, -1.1, 1.53), 'lantern', hidden=True)
m.bone('trail', (0, 0, .95), (0, 0, 1.2), 'root', hidden=True)
m.bone('spit', (0, -.75, 1.0), (0, -.95, 1.0), 'head', hidden=True)
m.bone('snack', (0, 0, 0), (0, 0, .2), 'root', hidden=True)
m.bone('puddle', (0, 0, .02), (0, 0, .2), 'root', hidden=True)

# ---- helpers for the mesh
def frown(x, y): return .13 * clamp((-y - .1) / .6) ** 1.5 - .05        # the lip line drops at the corners of the mouth
def bowl(bone, at, r, sign, color, lining=None, depth=.5, seg=14, rows=4, rot=None, lip=False, color2=None, mirror=False):
    """Half an ellipsoid (sign 1 = upper half, -1 = lower), hollow when it has a lining."""
    at, q = Vector(at), rot.q if rot else Quaternion()
    def pt(k, h, j, off):
        a = 2 * pi * j / seg; x, y = k * r[0] * cos(a), k * r[1] * sin(a)
        return at + q @ Vector((x, y, sign * h * r[2] + (off * frown(r[0] * cos(a), at.y + r[1] * sin(a)) if lip else 0)))
    v = [pt(cos(pi / 2 * i / rows), sin(pi / 2 * i / rows), j, 1 - i / rows) for i in range(rows) for j in range(seg)] + [at + q @ Vector((0, 0, sign * r[2]))]
    f = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(rows - 1) for j in range(seg)]
    f += [[(rows - 1) * seg + j, (rows - 1) * seg + (j + 1) % seg, rows * seg] for j in range(seg)]
    m.raw(v, f if sign > 0 else [g[::-1] for g in f], bone, color, color2=color2, mirror=mirror)
    v = [pt(k, h, j, 1) for k, h in ((1, 0), (.86, .04), (.72, depth)) for j in range(seg)] + [at + q @ Vector((0, 0, sign * depth * r[2]))]
    f = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(2) for j in range(seg)]
    f += [[2 * seg + j, 2 * seg + (j + 1) % seg, 3 * seg] for j in range(seg)]
    m.raw(v, [g[::-1] for g in f] if sign > 0 else f, bone, lining or color, mirror=mirror)
def torus(bone, at, R, r, color, seg=14, **kw):
    v = [(at[0] + (R + r * cos(b)) * cos(a), at[1] + r * .6 * sin(b), at[2] + (R + r * cos(b)) * sin(a)) for a in (2 * pi * i / seg for i in range(seg)) for b in (0, pi / 2, pi, 3 * pi / 2)]
    m.raw(v, [[i * 4 + j, i * 4 + (j + 1) % 4, (i + 1) % seg * 4 + (j + 1) % 4, (i + 1) % seg * 4 + j] for i in range(seg) for j in range(4)], bone, color, **kw)

# ---- head: skull above, enormous jaw below (modelled shut)
UP, LO = ((0, -.08, .97), (.55, .62, .50)), ((0, -.10, .95), (.60, .70, .46))
bowl('head', *UP, 1, SKINC, GUM, .45, lip=True, color2=TOP)
bowl('jaw', *LO, -1, BELLY, GUM, .5, lip=True, color2=SKINC)
m.ball('hips', (0, .02, .92), (.40, .36, .26), THROAT, seg=8, rings=5)
m.tube([(0, -.10, .78), (0, -.32, .84), (0, -.50, .88), (0, -.60, .87)], [(.13, .05), (.16, .055), (.13, .05), (.05, .03)], '#d9527a', ['jaw', 'tongue'], seg=8)
def rim(who, deg, k=.93):
    (at, r) = who; a = math.radians(deg); x, y = r[0] * sin(a), at[1] - r[1] * cos(a)
    return Vector((x * k, at[1] + (y - at[1]) * k, at[2] + frown(x, y)))
LOWER = [(-82, .10), (-64, .20), (-46, .13), (-28, .30), (-11, .15), (9, .19), (27, .32), (44, .12), (76, .16)]
UPPER = [(-73, .12), (-55, .15), (-37, .25), (-19, .13), (-1, .17), (18, .14), (36, .27), (55, .13), (72, .15)]
for d, h in LOWER:
    p = rim(LO, d, .95); m.spike('jaw', p - Vector((0, 0, .03)), p + Vector((p.x * .10, (p.y + .1) * .10, h)), .044 if h > .18 else .036, TOOTH, seg=5 if h > .18 else 4)
for d, h in UPPER:
    p = rim(UP, d, .93); m.spike('head', p + Vector((0, 0, .03)), p + Vector((-p.x * .03, .02, -h)), .042 if h > .18 else .034, TOOTH, seg=5 if h > .18 else 4)
# eyes under angry lids
m.ball('head', (.31, -.36, 1.27), (.15, .15, .13), SKINC, seg=8, rings=6, mirror=True, color2=TOP)
m.ball('head', (.32, -.43, 1.33), .130, EYE, seg=9, rings=6, glow=2.0, mirror=True)
m.ball('head', (.325, -.54, 1.365), (.028, .030, .070), '#1c0a18', seg=6, rings=4, rot=rx(22), mirror=True)
bowl('lid_l', (.32, -.425, 1.33), (.152, .152, .15), 1, HORN, depth=.8, seg=8, rows=3, rot=ry(-30) * rx(22), mirror=True)
for x in (-1, 1): m.ball('head', (x * .10, -.66, 1.19), (.025, .03, .02), HORN, seg=6, rings=4)     # nostrils
# knobs and barnacles
for x, y, z, s in ((-.40, -.12, 1.33, .06), (-.31, -.02, 1.41, .075), (-.44, .06, 1.27, .055), (-.22, -.16, 1.45, .045)):
    d = Vector((x, y + .08, z - .95)).normalized()
    q = Pose(Vector((0, 0, 1)).rotation_difference(d)); m.lathe('head', (x, y, z), [(s, -.03), (s * .6, .06), (s * .35, .03)], '#cfc6b4', seg=6, rot=q)
# a hero's boot caught in the teeth, left side
p = rim(LO, 58, 1.0)
m.tube([p + Vector((-.06, .04, .02)), p + Vector((.06, -.03, .06)), p + Vector((.15, -.08, .07))], [.055, .062, .058], '#3f7bb8', 'jaw', seg=7)
m.ball('jaw', p + Vector((.19, -.08, .14)), (.05, .055, .12), '#2f5f95', seg=7, rings=5, rot=ry(12)); m.box('jaw', p + Vector((.235, -.085, .13)), (.03, .09, .24), '#3a2418', rot=ry(12))
# ---- the lure
m.tube([(0, -.17, 1.38), (0, -.21, 1.55), (0, -.22, 1.68), (0, -.33, 1.81), (0, -.50, 1.88), (0, -.78, 1.88), (0, -.98, 1.80)], [.075, .05, .042, .036, .032, .026, .022], SKINC, ['lure1', 'lure2', 'lure3'], seg=6, color2=TOP)
for y, z, b in ((-.21, 1.60, 'lure1'), (-.50, 1.885, 'lure2')): m.ball(b, (0, y, z), .055, FIN, seg=6, rings=4)
L = (0, -.98)
torus('lantern', (*L, 1.765), .035, .011, BRASS, seg=8, metal=True)
m.lathe('lantern', (*L, 0), [(.115, 1.655), (.105, 1.685), (.045, 1.73)], BRASS, seg=8, metal=True)
m.lathe('lantern', (*L, 0), [(.08, 1.335), (.15, 1.36), (.15, 1.39)], BRASS, seg=8, metal=True)
for i in range(4):
    a = pi / 4 + i * pi / 2; c, s = cos(a), sin(a); m.tube([(.14 * c, L[1] + .14 * s, 1.37), (.178 * c, L[1] + .178 * s, 1.52), (.10 * c, L[1] + .10 * s, 1.67)], .015, BRASS, 'lantern', seg=4, metal=True)
m.ball('bulb', (*L, 1.53), (.142, .142, .145), LURE, seg=8, rings=6, glow=5)
# ---- body
m.ball('hips', (0, .30, .90), (.50, .56, .47), SKINC, seg=12, rings=8, color2=TOP)
m.ball('hips', (0, .22, .72), (.42, .46, .32), BELLY, seg=10, rings=5)
m.tube([(0, .62, .92), (0, .84, .92), (0, 1.05, .93), (0, 1.27, .99)], [(.34, .36), (.22, .25), (.12, .16), (.06, .09)], SKINC, ['hips', 'tail1', 'tail2'], seg=10, color2=TOP)
SIDE = rz(90)                                                                     # a plate along the body's length
m.plate('tail3', [(0, -.07), (.10, -.28), (.36, -.44), (.27, -.21), (.42, -.08), (.31, .05), (.48, .24), (.29, .24), (.33, .52), (.10, .32), (0, .08)], .07, FIN, at=(0, 1.22, .98), rot=SIDE, color2=RIB)
m.plate('dorsal', [(.24, 1.36), (.50, 1.32), (.72, 1.18), (.92, 1.02), (1.06, 1.20), (.88, 1.26), (.90, 1.50), (.70, 1.42), (.64, 1.73), (.48, 1.54), (.32, 1.72)], .06, FIN, rot=SIDE, color2=RIB)
for a, b in (((.36, 1.36), (.31, 1.76)), ((.56, 1.28), (.65, 1.78)), ((.74, 1.14), (.92, 1.54))): m.spike('dorsal', (0, *a), (0, *b), .03, RIB, seg=5)
def soft(x, z): k = smooth(x / .42); return {'fin_l': 1 - k, 'fintip_l': k}
FANR = rz(16) * rx(14)
m.plate('fin_l', [(0, -.08), (.20, -.32), (.27, -.18), (.43, -.21), (.40, -.04), (.55, .03), (.42, .11), (.46, .27), (.29, .20), (.22, .31), (0, .09)], .05, FIN, at=(.44, .18, .86), rot=FANR, bones=soft, mirror=True, color2=RIB)
for x, z in ((.22, -.27), (.53, .03), (.44, .25)):
    q = FANR.q; o = Vector((.44, .18, .86)); m.tube([o, o + q @ Vector((x * .5, -.012, z * .5)), o + q @ Vector((x, 0, z))], [.03, .02, .006], RIB, ['fin_l', 'fintip_l'], seg=4, mirror=True)
torus('fintip_r', (-.78, .22, .70), .055, .014, BRASS, seg=8, metal=True)                                  # ring through the right fin
for i, (y, z) in enumerate(((.02, 1.13), (.22, 1.20), (.44, 1.18), (.64, 1.08))):                                       # lights along the flank
    x = .50 * math.sqrt(max(0, 1 - ((y - .3) / .56) ** 2 - ((z - .9) / .47) ** 2)); m.ball('hips', (x + .005, y, z), (.045, .05, .045), LURE, seg=5, rings=3, glow=3, mirror=True)
# broken harpoon with its rope, right side of the back
m.tube([(-.16, .42, 1.22), (-.30, .60, 1.50), (-.43, .77, 1.76)], [.03, .028, .026], RUST, 'hips', seg=6)
m.lathe('hips', (-.215, .49, 1.33), [(.05, -.03), (.055, .0), (.04, .04)], '#8d8f9b', seg=6, rot=ry(-30) * rx(33), metal=True)
m.spike('hips', (-.43, .77, 1.755), (-.50, .82, 1.84), .026, '#e0b98a', seg=4)
m.tube([(-.33, .64, 1.56), (-.45, .60, 1.45), (-.50, .52, 1.20), (-.54, .46, .98), (-.51, .42, .76)], [.022, .02, .02, .022, .03], '#d8c08a', 'hips', seg=5)
# ---- legs
m.tube([(.27, .22, .72), (.36, .08, .52), (.42, -.05, .38), (.42, .04, .25), (.40, .12, .10)], [.19, .20, .17, .135, .115], SKINC, ['leg_l', 'shin_l'], seg=9, mirror=True, color2=TOP)
m.ball('shin_l', (.42, -.17, .39), (.09, .06, .10), HORN, seg=6, rings=4, mirror=True)                                    # knee plate
m.ball('foot_l', (.40, .10, .08), (.13, .15, .08), SKINC, seg=7, rings=4, mirror=True)
m.plate('foot_l', [(-.08, -.10), (.08, -.10), (.13, .10), (.23, .27), (.09, .22), (0, .36), (-.09, .22), (-.23, .27), (-.13, .10)], .12, FIN, at=(.40, .10, .045), rot=rx(-90), mirror=True)
for x, y in ((.21, -.16), (0, -.25), (-.21, -.16)): m.spike('foot_l', (.40 + x, y + .04, .045), (.40 + x * 1.18, y - .08, .015), .032, TOOTH, seg=4, mirror=True)
# ---- effect props
torus('ring1', (*L, 1.53), .30, .022, LURE, glow=4); torus('ring2', (*L, 1.53), .30, .022, '#c9a2ff', glow=4)
arc = [math.radians(92 + 13 * i) for i in range(10)]
m.tube([(1.42 * cos(a), 1.42 * sin(a), .98) for a in arc], [(.03 + .15 * sin(pi * min(1, (i + 3) / 11)) * (1 - i / 9.5), .03 * (1 - i / 9.5) + .004) for i in range(10)], '#9fe8ff', 'trail', seg=6, up=(0, 0, 1), glow=2)
for i in range(8):
    a = math.radians(-70 + 20 * i); m.ball('spit', (.62 * sin(a), -.35 - .62 * cos(a), 1.02 + .10 * (i % 3)), .03 + .014 * (i % 2), '#c4fff4', seg=5, rings=3, glow=1.5)
m.ball('snack', (0, 0, .07), (.20, .06, .09), '#9ccbd6', seg=8, rings=5); m.plate('snack', [(.16, 0), (.32, -.10), (.28, 0), (.32, .10)], .03, '#e8a052', at=(0, 0, .07)); m.ball('snack', (-.12, -.05, .09), .02, '#101018', seg=5, rings=3)
m.lathe('puddle', (0, .1, 0), [(.98, .005), (.92, .03), (.80, .02)], '#1d5a6e', seg=16)
for i in range(9):
    a = 2 * pi * i / 9; h = .10 + .13 * (i % 3); m.ball('puddle', (.95 * cos(a), .1 + .95 * sin(a), h), (.07 + .02 * (i % 2),) * 2 + (.10,), '#7fdbe6', seg=5, rings=3)

# ---- animation helpers
def put(p, bone, q=None, at=None):
    """Turns (and moves) a bone to an angle and place given in model space."""
    par = m.deltas(p, m.bones[bone][2])[m.bones[bone][2]]; h = m.bones[bone][0]
    old = p.get(bone, Pose()); p[bone] = Pose(par.to_quaternion().inverted() @ q.q if q else old.q, (par.inverted() @ Vector(at) - h) if at else old.loc, old.s); return p
def feet(p, l=(0, 0, 0), r=(0, 0, 0), out=0):
    """Feet at their rest places plus (x outwards, y, z, tilt), in the root's frame; the body moves freely above."""
    D = m.deltas(p, 'root')['root']; rq = D.to_quaternion()
    for s, k, o in (('_l', 1, l), ('_r', -1, r)):
        t = m.bones['shin' + s][1] + Vector((o[0] * k, o[1], o[2]))
        m.reach(p, 'leg' + s, 'shin' + s, D @ t, rq @ Vector((k * (.25 + out), -1, .1)), last='foot' + s, last_pose=Pose(rq @ rx(o[3] if len(o) > 3 else 0).q))
    return p
def hang(p, side=0, fwd=0): return put(p, 'lantern', rx(fwd) * ry(side))                    # the lantern hangs straight down but for this swing
def mouth(o): return {'head': rx(.42 * o), 'jaw': rx(-.58 * o)}
def blink(k): return {'lid_l': rx(-50 * k) * size(1 + .05 * k), 'lid_r': rx(-50 * k) * size(1 + .05 * k)}
def swim(t, a=1, n=1): return {'tail1': rz(9 * a * wave(t, 0, n)), 'tail2': rz(13 * a * wave(t, -.13, n)), 'tail3': rz(18 * a * wave(t, -.26, n)), 'dorsal': ry(3 * a * wave(t, -.1, n))}
def paddle(t, a=1, n=1, up=0):
    f = lambda q: up + 10 * a * wave(t, q, n)
    return {'fin_l': ry(-f(0)) * rz(8 * a * wave(t, .25, n)), 'fin_r': ry(f(0)) * rz(-8 * a * wave(t, .25, n)), 'fintip_l': ry(-1.4 * (f(-.2) - up)), 'fintip_r': ry(1.4 * (f(-.2) - up))}
import numpy as np
_g = {}
def low(p):
    """Height of the lowest visible point of the skinned body."""
    if not _g:
        hid = [bool(set(w) & m.hidden) for w in m.w]; ix = {b: i for i, b in enumerate(m.order)}; W = np.zeros((len(m.v), len(ix)))
        for i, w in enumerate(m.w):
            for b, x in w.items(): W[i, ix[b]] = x / sum(w.values())
        keep = ~np.array(hid); _g.update(W=W[keep], V=np.hstack([np.array(m.v), np.ones((len(m.v), 1))])[keep])
    D = m.deltas(p); Z = np.array([list(D[b][2]) for b in m.order]); return float(((_g['W'] @ Z) * _g['V']).sum(1).min())
def ground(p):
    """Shifts the whole body so that it touches the floor."""
    q = p.get('root', Pose()); p['root'] = Pose(q.q, q.loc - Vector((0, 0, low(p))), q.s); return p

def idle(t):
    b = wave(t); s = wave(t, 0, 1)
    p = merge({'hips': move(.015 * s, 0, .012 * b - .012) * ry(1.5 * s), 'lure1': rz(7 * wave(t, .05)), 'lure2': rx(4 * b), 'lure3': rx(5 * wave(t, -.15)) * rz(6 * wave(t, -.1)), 'tongue': rx(5 * b)},
              mouth(20 + 4 * wave(t, .1)), swim(t), paddle(t, 1), blink(bump(t, .62, .67, .74)), {'bulb': size(1 + .07 * wave(t, 0, 2))})
    return hang(feet(p), 9 * wave(t, -.2), 3 * b)
def gait(t, secs, amp, stride, lift, duty, lean, drop):
    p = merge({'hips': move(.05 * wave(t, .32), 0, -drop + .03 * amp * wave(t, -.05, 2)) * rx(-lean) * ry(-6 * amp * wave(t, .32)) * rz(5 * wave(t, .25)), 'lure1': rx(5 * amp * wave(t, .3, 2) - 4 * amp + 4) * rz(-8 * wave(t, .2)),
               'lure2': rx(5 * amp * wave(t, .2, 2)), 'lure3': rx(6 * amp * wave(t, .1, 2)), 'tongue': rx(8 * wave(t, .1, 2))},
              mouth(16 + 6 * amp * (1 + wave(t, .1, 2))), {'head': rx(lean * .6)}, swim(t, 1.7 * amp), paddle(t, 1.2 * amp, 2, 10 * amp))
    legs = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.25, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.25, -1, 0))]
    return hang(m.step(p, t, legs, stride, lift, duty, sway=-.12), 16 * amp * wave(t, .1), 9 * amp * wave(t, 0, 2))
def bite(t):
    o = track(t, (0, 20), (.30, 92), (.40, 98), (.48, -4), (.60, 9), (.70, 0), (1, 20))
    y = track(t, (0, 0), (.32, .17), (.48, -.50), (.66, -.44), (1, 0)); z = track(t, (0, 0), (.30, -.10), (.40, -.04), (.50, -.055), (.68, -.05), (1, 0))
    shake = wave(t, 0, 7) * bump(t, .50, .60, .80); fl = track(t, (.32, 0), (.47, -.55), (.76, -.55), (.94, 0)); fz = .13 * (bump(t, .32, .40, .48) + bump(t, .76, .85, .94))
    p = merge({'hips': move(0, y, z) * rx(track(t, (0, 0), (.30, 13), (.48, -12), (.70, -7), (1, 0))) * rz(9 * shake), 'lure1': rx(track(t, (0, 0), (.32, 42), (.50, 38), (.62, -8), (1, 0))), 'lure2': rx(track(t, (0, 0), (.36, 26), (.52, 30), (.68, -10), (1, 0))),
               'tongue': rx(24 * bump(t, .1, .38, .50))}, mouth(o), {'tail1': rx(track(t, (0, 0), (.32, -14), (.52, 20), (1, 0))), 'tail2': rx(track(t, (0, 0), (.36, -16), (.58, 26), (1, 0)))}, paddle(t, .4, 2, track(t, (0, 0), (.32, 48), (.52, -30), (1, 0))))
    if .46 < t < .72: p['spit'] = move(0, -.35 * ramp(t, .46, .7), -.1 * ramp(t, .55, .72)) * size(1.15 * bump(t, .45, .55, .72))
    return hang(feet(p, (0, fl, fz), (0, -.14 * bump(t, .38, .52, .92), .18 * bump(t, .38, .52, .92), -32 * bump(t, .36, .52, .92))), 12 * shake, track(t, (0, 0), (.34, -25), (.52, 35), (.7, -14), (1, 0)))
def slap(t):
    yaw = track(t, (0, 0), (.30, 42), (.64, -330), (.78, -368), (1, -360)); air = bump(t, .30, .46, .66)
    z = track(t, (0, 0), (.28, -.13), (.46, .17), (.66, -.12), (.84, .01), (1, 0)) + 0
    lift = max(0, .24 * air); curl = track(t, (0, 0), (.30, -30), (.46, 34), (.66, 30), (.84, -10), (1, 0))
    p = merge({'root': rz(yaw), 'hips': move(0, 0, z) * rx(track(t, (0, 0), (.28, 8), (.48, -20), (.68, -6), (1, 0))) * ry(track(t, (0, 0), (.3, -9), (.48, 13), (.7, 0), (1, 0))), 'tail1': rz(curl), 'tail2': rz(curl * 1.1), 'tail3': rz(curl * .9),
               'lure1': rz(-curl * .8), 'lure2': rz(-curl * .5)}, mouth(track(t, (0, 20), (.3, 5), (.5, 48), (.7, 30), (1, 20))), paddle(t, .3, 1, 40 * bump(t, .2, .48, .85)))
    k = bump(t, .34, .48, .66)
    if k > .02: p['trail'] = size(.55 + .45 * k)
    return hang(feet(p, (0, 0, lift, -18 * air), (0, 0, lift, -18 * air)), -36 * bump(t, .32, .5, .8), 0)
def lull(t):
    k = ramp(t, .04, .22) * (1 - ramp(t, .84, 1)); s = wave(t, 0, 3) * k; f = bump(t, .60, .68, .82)
    p = merge({'hips': move(0, .05 * k, -.13 * k) * rx(-5 * k) * rz(4 * s), 'lure1': rx(-20 * k) * rz(14 * s), 'lure2': rx(-12 * k) * rz(12 * s), 'lure3': rx(6 * k + 14 * f), 'bulb': size(1 + .35 * k + .55 * f), 'tongue': rx(10 * s)},
              mouth(lerp(20, 7, k) + 34 * f), {'lid_l': rx(50 * k), 'lid_r': rx(50 * k)}, swim(t, 1.8 * k), paddle(t, 1.6 * k, 3, 26 * k))
    if .12 < t < .86:
        for i, b in enumerate(('ring1', 'ring2')):
            c = (t * 3.3 + i * .5) % 1; fade = min(1, (1 - c) * 4) * min(1, (t - .12) * 12, (.86 - t) * 12)
            p[b] = move(0, -.55 * c, 0) * size(max(.001, (.35 + 1.5 * c) * fade))
    return hang(feet(p, (.05 * k, 0, 0), (.05 * k, 0, 0)), 26 * s, 0)
def hit(t):
    k = bump(t, 0, .22, 1); j = bump(t, .05, .35, 1)
    p = merge({'hips': move(0, .16 * k, -.06 * k) * rx(17 * k) * rz(-10 * k), 'lure1': rx(-30 * k), 'lure2': rx(-34 * j), 'tail1': rx(-16 * j), 'tail2': rx(-20 * j)}, mouth(20 + 30 * k), blink(.9 * k), paddle(t, 0, 1, 50 * k))
    return hang(feet(p, (0, 0, 0), (0, .10 * k, 0, 0)), 20 * j, -30 * j)
def death(t):
    f = track(t, (0, 0), (.22, -12), (.36, 9), (.62, 100), (.70, 90), (.79, 98), (1, 97)); k = ramp(t, .36, .62); q = wave(t, 0, 9) * bump(t, .62, .74, .92)
    p = merge({'root': ry(f), 'hips': move(0, 0, -.08 * bump(t, 0, .3, .6)) * rz(8 * k), 'lure1': rz(-24 * k) * rx(-18 * k), 'lure2': rz(-26 * k) * rx(-10 * k), 'lure3': rz(-22 * k), 'bulb': size(lerp(1 + .25 * wave(t, 0, 9) * (t < .7), .32, ramp(t, .5, .95))),
               'tongue': rx(-10 * k) * rz(-30 * k), 'tail1': rz(-14 * k) * ry(0), 'tail2': rz(-14 * k)}, mouth(lerp(20, 62, bump(t, 0, .25, .5)) + 28 * k), blink(.62 * ramp(t, .6, .9)),
              {'fin_l': ry(26 * k + 18 * q), 'fin_r': ry(62 * k), 'fintip_l': ry(20 * k)})
    a = 1 - k; p = feet(p) if k < 1 else p; g = {'leg_l': rx(20 + 14 * q), 'shin_l': rx(-26), 'foot_l': rx(-24), 'leg_r': rx(-6 - 10 * q), 'shin_r': rx(-14), 'foot_r': rx(-30)}
    for b, v in g.items(): p[b] = Pose(p.get(b, Pose()).q.slerp(v.q, k))
    return ground(put(p, 'lantern', ry(lerp(0, 84, k)) * rx(10 * k)))
def sleep(t):
    b = wave(t); p = merge({'hips': move(0, 0, -.40 + .012 * b) * rx(-3), 'lure1': rx(-56), 'lure2': rx(-12), 'lure3': rx(14) * rz(10), 'bulb': size(.62 + .10 * b), 'tail1': rz(24) * rx(-9), 'tail2': rz(28) * rx(-7), 'tail3': rz(26 + 3 * b), 'tongue': rx(-4) * rz(18)},
              mouth(13 + 6 * b), blink(1.15), {'fin_l': ry(26 - 3 * b), 'fin_r': ry(-26 + 3 * b), 'fintip_l': ry(10), 'fintip_r': ry(-10), 'dorsal': ry(9)})
    return hang(feet(p, (.20, -.06, 0), (.20, -.06, 0), out=2.2), 8, 0)
def eat(t):
    d = bump(t, .02, .22, .42); u = bump(t, .30, .48, .66); c = wave(t, 0, 7) * bump(t, .56, .72, .98)
    o = track(t, (0, 14), (.20, 55), (.29, 4), (.42, 10), (.50, 66), (.58, 0), (1, 14)) + 9 * abs(c)
    p = merge({'hips': move(0, -.10 * d, -.05 * d + .02 * u) * rx(-25 * d + 15 * u), 'lure1': rx(26 * d - 14 * u), 'lure2': rx(26 * d), 'tongue': rx(14 * u)}, mouth(o), swim(t, 1.6, 2), paddle(t, 1, 2, 24 * u), blink(.7 * bump(t, .58, .75, .95)))
    pos = track(t, (0, (0, -1.02, .0)), (.27, (0, -1.02, .02)), (.40, (0, -1.0, 1.15)), (.47, (0, -.95, 1.75)), (.57, (0, -.35, 1.02)), (.6, (0, -.2, .95)))
    if .01 < t < .6: p['snack'] = move(*pos) * ry(track(t, (.27, 0), (.57, 380))) * size(1.05 * ramp(t, .0, .05) * (1 - ramp(t, .555, .60)))
    return hang(feet(p), 14 * wave(t, .1), 20 * u - 8 * d)
def work(t):
    s = wave(t); g = abs(wave(t, .25)); p = merge({'hips': move(0, .02, -.12) * rx(-17) * rz(17 * s), 'head': rx(9), 'lure1': rx(-22) * rz(17 * wave(t, -.08)), 'lure2': rx(-26) * rz(12 * wave(t, -.12)), 'lure3': rx(-8), 'bulb': size(1.12 + .1 * wave(t, 0, 4)), 'tongue': rx(6 * wave(t, 0, 4))},
                                    mouth(16 + 5 * wave(t, 0, 4)), swim(t, 2.0), paddle(t, 1.1, 2, 6), {'lid_l': rx(18 * s), 'lid_r': rx(-18 * s)})
    return hang(feet(p, (0, 0, .07 * bump(t, .02, .12, .22)), (0, 0, .07 * bump(t, .52, .62, .72))), 22 * wave(t, -.2), 0)
def carried(t):
    s = wave(t); k = wave(t, 0, 2)
    p = merge({'root': move(0, 0, .42) * ry(9 * s) * rx(9), 'hips': rz(6 * s), 'lure1': rx(34) * rz(12 * k), 'lure2': rx(20 + 8 * k), 'tongue': rx(18 * k) * rz(14 * s)}, mouth(46 + 26 * k), swim(t, 3.2, 2), paddle(t, 3.0, 3, 24),
              {'leg_l': rx(16 + 36 * k), 'leg_r': rx(16 - 36 * k), 'shin_l': rx(-12 + 26 * wave(t, .15, 2)), 'shin_r': rx(-12 - 26 * wave(t, .15, 2)), 'foot_l': rx(-34), 'foot_r': rx(-34), 'lid_l': rx(30), 'lid_r': rx(30)})
    return hang(p, 30 * wave(t, -.12), 14 * k)
def cheer(t):
    s = wave(t); hop = abs(s) ** .8; a = 2 * pi * t
    p = merge({'hips': move(.13 * s, 0, .10 * hop - .08) * ry(15 * s) * rz(14 * s), 'lure1': rx(14 + 18 * cos(2 * a)) * ry(20 * sin(2 * a)), 'lure2': rx(14 + 16 * cos(2 * a - .7)) * ry(18 * sin(2 * a - .7)), 'bulb': size(1.2 + .15 * wave(t, 0, 4)), 'tongue': rz(30 * wave(t, .1, 2)) * rx(16)},
              mouth(48 + 22 * wave(t, .1, 2)), swim(t, 2.6, 2), paddle(t, 2.6, 4, 40))
    return hang(feet(p, (0, -.04, .26 * max(0, -s), 0), (0, -.04, .26 * max(0, s), 0)), 40 * sin(2 * a - 1), 24 * cos(2 * a - 1))
def spawn(t):
    z = track(t, (0, -2.1), (.14, -1.42), (.34, -1.40), (.44, -1.55), (.60, .28), (.72, 0), (1, 0)); look = wave(t, 0, 5) * bump(t, .12, .24, .38); c = bump(t, .68, .74, .86)
    up = bump(t, .46, .58, .72)
    p = merge({'root': move(0, 0, z), 'hips': move(0, 0, -.16 * c) * rx(12 * up - 6 * c), 'lure1': rz(40 * look) * rx(-16 * c), 'lure2': rz(20 * look) * rx(20 * up - 18 * c)}, mouth(track(t, (0, 8), (.48, 8), (.60, 90), (.70, 60), (.75, 0), (.88, 24), (1, 20))),
              paddle(t, .5, 2, 55 * up), swim(t, 1.5 * (1 - ramp(t, .8, 1)), 2), {'puddle': move(0, 0, -z) * size(max(.001, .75 * ramp(t, 0, .1) * (1 - ramp(t, .72, .92)) + .35 * up))})
    if z > -.3 and t > .55: p = feet(p, (0, 0, 0, -30 * up), (0, 0, 0, -30 * up))
    return hang(p, 34 * look, 22 * up)

m.clip('idle', 2.8, idle)
m.clip('walk', 1.0, lambda t: gait(t, 1.0, 1, .52, .13, .6, 4, .05), speed=.52 / (.6 * 1.0))
m.clip('run', .56, lambda t: gait(t, .56, 1.5, .70, .20, .46, 13, .09), speed=.70 / (.46 * .56))
m.clip('attack_a', 1.1, bite); m.clip('attack_b', 1.15, slap); m.clip('special', 2.2, lull)
m.clip('hit', .5, hit); m.clip('death', 1.7, death); m.clip('sleep', 3.6, sleep); m.clip('eat', 2.0, eat)
m.clip('work', 2.4, work); m.clip('carried', 1.2, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Huge bite', 'melee', .53, 1.6, '#f4ead0', about='Lunges and shuts the great jaw on one enemy.')
m.attack('attack_b', 'Tail slap', 'melee', .53, 1.9, '#9fe8ff', radius=1.9, effect='push', about='Spins round and swats with the tail fin.')
m.attack('special', 'Lure hypnosis', 'beam', 1.45, 6, LURE, damage='magic', effect='stun', bone='lantern', at=(0, -.98, 1.53), about='The swinging lantern holds one hero spellbound.')
if '--check' in sys.argv:
    for c, (s, fn) in m.clips.items():
        zs = [low(fn(i / 24)) for i in range(25)]; print(f'FORGE: check {c}: lowest {min(zs):.3f} at {zs.index(min(zs)) / 24:.2f}, highest low {max(zs):.3f}')
m.done()
