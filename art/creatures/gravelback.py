"""Gravelback: the tank. A grumpy old hill that woke up: moss on its hunch, a bird's nest on its shoulder, crystal in its chest."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import forge
from forge import *

STONE, DARK, LIGHT, MOSS, MOSS2, CRYS, CRYS2 = '#7d7488', '#534a5e', '#a69cab', '#86ad3a', '#5d8432', '#3ff0d8', '#1f8f96'
RUST, BRASS, BONE = '#a5552c', '#c08a3a', '#e6dcc2'
m = Model('gravelback', 'Gravelback', height=2.4, side='dungeon', about='A slow wall of stone. Takes the blows, holds the corridor.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .16, .80), (0, .12, 1.05), 'root')
m.bone('chest', (0, .10, 1.12), (0, .05, 1.6), 'hips')
m.bone('head', (0, -.42, 1.50), (0, -.80, 1.50), 'chest')
m.bone('brow', (0, -.86, 1.66), (0, -1.0, 1.66), 'head')
m.bone('jaw', (0, -.62, 1.38), (0, -.95, 1.30), 'head')
m.bone('beard', (0, -.92, 1.24), (0, -.94, 1.0), 'jaw')
m.bone('gem', (0, -.32, 1.04), (0, -.62, 1.0), 'chest')
m.bone('sprout', (.02, .42, 2.14), (.02, .44, 2.4), 'chest')
m.bone('bird', (.36, .06, 2.20), (.36, .06, 2.34), 'chest')
m.bones_lr('arm', (.72, -.02, 1.56), (1.02, .08, .99), 'chest')
m.bones_lr('fore', (1.02, .08, .99), (.98, -.36, .50), 'arm')
m.bones_lr('hand', (.98, -.36, .50), (.98, -.50, .20), 'fore')
m.bones_lr('leg', (.34, .16, .86), (.38, -.08, .50), 'hips')
m.bones_lr('shin', (.38, -.08, .50), (.38, .16, .14), 'leg')
m.bones_lr('foot', (.38, .16, .14), (.38, -.12, .10), 'shin')
m.bone('chain', (-1.27, -.25, .62), (-1.30, -.25, .36), 'fore_r')
m.bone('lids', (0, -.86, 1.56), (0, -1.0, 1.56), 'head', hidden=True)
BO = Vector((0, -1.08, .32)); m.bone('boulder', BO, BO + Vector((0, 0, .3)), 'root', hidden=True)
SM = Vector((-.40, -1.22, 0)); m.bone('smack', SM, SM + Vector((0, 0, .3)), 'root', hidden=True)
m.bone('quake1', (0, -.3, 0), (0, -.3, .3), 'root', hidden=True)
m.bone('quake2', (0, -.3, 0), (0, -.3, .3), 'root', hidden=True)
m.bone('cracks', (0, -.3, 0), (0, -.3, .3), 'root', hidden=True)
m.bone('snack', (-.98, -.72, .28), (-.98, -.72, .45), 'hand_r', hidden=True)
m.bone('block', (0, -1.2, 0), (0, -1.2, .4), 'root', hidden=True)
m.bone('chips', (0, -1.2, .62), (0, -1.2, .8), 'root', hidden=True)

# ---- shapes of stone: a ball with flat cuts, and moss that lies on its upper side
def rock(bone, at, r, color, seed, seg=8, rings=5, n=9, deep=(.70, .88), moss=None, mirror=False, **kw):
    rg = random.Random(seed); at = Vector(at); r = Vector(r if isinstance(r, (tuple, list)) else (r, r, r))
    cut = [(Vector((rg.gauss(0, 1), rg.gauss(0, 1), rg.gauss(0, 1))).normalized(), rg.uniform(*deep)) for _ in range(n)]
    unit = [Vector((0, 0, -1))]
    for i in range(1, rings):
        a = pi * i / rings; o = .4 * (i % 2)
        unit += [Vector((sin(a) * cos(2 * pi * (j + o) / seg), sin(a) * sin(2 * pi * (j + o) / seg), -cos(a))) for j in range(seg)]
    unit.append(Vector((0, 0, 1))); shp = []
    for p in unit:
        for a, d in cut:
            k = p.dot(a) - d
            if k > 0: p = p - a * k
        shp.append(p)
    f = forge._skin(rings - 1, seg); mul = lambda p, k=1: at + Vector((p.x * r.x, p.y * r.y, p.z * r.z)) * k
    m.raw([mul(p) for p in shp], f, bone, color, mirror=mirror, **kw)
    if moss:
        h, col, up = moss; up = Vector(up).normalized()
        on = [u.dot(up) + .14 * sin(9 * u.x + 7 * u.y + seed) > h for u in unit]
        m.raw([mul(p, 1.075 if k else .86) for k, p in zip(on, shp)], [q for q in f if any(on[i] for i in q)], bone, col, mirror=mirror, shade=.18)
    return at, r, cut
def surf(rk, d, out=0.0):
    at, r, cut = rk; d = Vector(d).normalized()
    k = min([1.0] + [q / a.dot(d) for a, q in cut if a.dot(d) > .05]) * .97
    return at + Vector((d.x * r.x, d.y * r.y, d.z * r.z)) * k + d * out
def block(bone, at, size3, color, rot=None, bevel=.3, taper=1.0, **kw):
    """Like box(), with a quarter of its triangles: eight-sided, the cut only at the lower end."""
    q = rot.q if rot else Quaternion(); hx, hy, hz = (x / 2 for x in size3); b = min(hx, hy) * bevel * 1.6; v = []
    for z, k in ((-hz, .80), (-hz + b, 1), (hz, taper)): v += [Vector((x * hx * k, y * hy * k, z)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw([Vector(at) + q @ p for p in [Vector((0, 0, -hz))] + v + [Vector((0, 0, hz))]], forge._skin(3, 4), bone, color, **kw)
def cone(bone, base, tip, r, color, seg=5, **kw):
    a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .8 else Vector((0, 1, 0))).cross(d).normalized(); q = d.cross(s)
    m.raw([a + (s * cos(2 * pi * j / seg) + q * sin(2 * pi * j / seg)) * r for j in range(seg)] + [b], [[j, (j + 1) % seg, seg] for j in range(seg)], bone, color, **kw)
def crystal(bone, base, tip, r, color, seg=5, **kw):
    a, b = Vector(base), Vector(tip); m.tube([a, a.lerp(b, .70), b], [r * .8, r, r * .05], color, bone, seg=seg, **kw)
def crack(bone, rk, dirs, w=.017):
    m.tube([surf(rk, d, .012) for d in dirs], [w * .3] + [w] * (len(dirs) - 2) + [w * .3], CRYS, bone, seg=3, glow=2.5)

# ---- trunk
rock('hips', (0, .16, .80), (.45, .36, .31), DARK, 3)
belly = rock('chest', (0, .02, 1.12), (.55, .45, .37), DARK, 5)
chest = rock('chest', (0, .02, 1.50), (.78, .52, .42), STONE, 8, seg=10, rings=6)
hunch = rock('chest', (0, .26, 1.80), (.68, .54, .44), STONE, 11, seg=10, rings=6, moss=(.42, MOSS, (.35, .15, 1)))
rock('chest', (.05, .58, 1.36), (.46, .30, .40), LIGHT, 14, moss=(.62, MOSS2, (0, .7, 1)))
rock('chest', (-.40, .46, 1.62), (.30, .26, .30), DARK, 15)
crack('chest', hunch, [(-.5, .8, .3), (-.25, .85, .45), (-.3, .6, .7), (.0, .5, .75)])
crack('chest', chest, [(-.45, -.8, .3), (-.55, -.8, -.05), (-.38, -.8, -.4)]); crack('chest', chest, [(.5, -.8, .15), (.38, -.8, -.15), (.45, -.8, -.5)])
# ---- the crystal in its chest, in a ring of broken stone
m.ball('chest', (0, -.36, 1.03), (.25, .10, .22), '#241a30', seg=8, rings=5)
for i in range(6):
    a = 2 * pi * i / 6 + .2; rock('chest', (.27 * cos(a), -.38, 1.03 + .23 * sin(a)), (.10, .11, .09), LIGHT if i % 3 else STONE, 30 + i, seg=6, rings=4)
crystal('gem', (0, -.34, 1.04), (0, -.72, 1.00), .115, CRYS, seg=6, glow=2.2)
for x, z, l, r in ((-.11, 1.10, .24, .06), (.12, 1.09, .27, .065), (.09, .93, .22, .055), (-.10, .92, .25, .06)):
    crystal('gem', (x * .7, -.34, z), (x * 1.9, -.36 - l, z + (z - 1.02) * 1.0), r, CRYS2, color2=CRYS)
# ---- crystals that broke through its back
C = surf(hunch, (-.62, -.12, .78), -.06)
for dx, dy, l, r, g in ((-.30, .0, .52, .10, 1), (-.02, -.10, .40, .075, 0), (-.62, .08, .38, .07, 0), (-.34, .42, .34, .065, 1), (-.40, -.45, .27, .055, 0)):
    b = C + Vector((dx * .25, dy * .30, 0)); tip = b + Vector((dx, dy, 1)).normalized() * l
    crystal('chest', b, tip, r, CRYS if g else CRYS2, seg=6 if g else 5, **(dict(glow=1.8) if g else dict(color2=CRYS)))
# ---- a sword somebody left behind
S = surf(hunch, (-.25, .72, .55), -.05); D = Vector((-.32, .50, .80)).normalized()
m.tube([S, S + D * .34], [(.05, .014), (.055, .016)], '#b9c0c9', 'chest', seg=4, metal=True)
m.tube([S + D * .34 + Vector((-.13, 0, -.05)), S + D * .34 + Vector((.13, 0, .05))], .026, BRASS, 'chest', seg=5, metal=True)
m.tube([S + D * .34, S + D * .50], .024, '#8c2f35', 'chest', seg=5); m.ball('chest', S + D * .52, .038, BRASS, seg=5, rings=4, metal=True)
# ---- nest and bird on the left shoulder, a young fern on top
N = Vector((.36, .06, 2.13))
m.lathe('chest', N, [(.10, -.10), (.19, -.03), (.21, .05), (.15, .065), (.10, .01)], '#7a5530', seg=7)
for i in range(7):
    a = i * 2.4; cone('chest', N + Vector((.17 * cos(a), .17 * sin(a), .02)), N + Vector((.30 * cos(a + .7), .30 * sin(a + .7), .06 + .02 * (i % 3))), .016, '#a5793f', seg=3)
for x, y in ((.07, .09), (-.06, .10)): m.ball('chest', N + Vector((x, y, .06)), (.036, .036, .048), '#a9d8dc', seg=5, rings=4)
B = N + Vector((0, -.02, .12)); BIRD = '#e8603c'
m.ball('bird', B, (.075, .10, .075), BIRD, seg=6, rings=4); m.ball('bird', B + Vector((0, -.075, .085)), .058, BIRD, seg=6, rings=4)
m.ball('bird', B + Vector((0, -.055, -.012)), (.058, .06, .055), '#f3e2c0', seg=5, rings=4)
cone('bird', B + Vector((0, -.12, .085)), B + Vector((0, -.19, .075)), .022, '#f4c04a', seg=4); cone('bird', B + Vector((0, .07, .02)), B + Vector((0, .21, .07)), .04, '#8c2f35', seg=4)
for x in (-1, 1):
    m.ball('bird', B + Vector((x * .032, -.118, .10)), .012, '#160d16', seg=5, rings=4); m.ball('bird', B + Vector((x * .07, .01, .0)), (.018, .07, .045), '#b23c30', seg=5, rings=4)
for i in range(6):
    a = i * 2 * pi / 6 + .4; u = Vector((cos(a), sin(a), 0)); o = Vector((.02, .42, 2.12)); l = .26 + .07 * (i % 2)
    m.tube([o, o + u * l * .6 + Vector((0, 0, l * .85)), o + u * l * 1.3 + Vector((0, 0, l * .42))], [(.022, .01), (.062, .012), (.004, .003)], MOSS if i % 2 else '#a9cf4e', 'sprout', seg=4)
for x, y, s in ((.42, .52, 1), (.55, .40, .7)):       # small toadstools behind the nest
    p = surf(hunch, (x, y, .55), -.02); m.tube([p, p + Vector((.03, .03, .10 * s))], .022 * s, BONE, 'chest', seg=5)
    m.lathe('chest', p + Vector((.03, .03, .09 * s)), [(.075 * s, 0), (.06 * s, .035 * s), (.02 * s, .06 * s)], '#d0713a', seg=6)

# ---- head: low between the shoulders, heavy brow, underbite, mossy whiskers
rock('chest', (0, -.36, 1.46), (.30, .26, .24), DARK, 20, seg=8, rings=5)
rock('head', (0, -.66, 1.53), (.31, .29, .24), LIGHT, 23, moss=(.66, MOSS, (0, .55, 1)))
block('head', (0, -.83, 1.54), (.48, .16, .17), '#2b2036', bevel=.3)
m.ball('head', (.135, -.915, 1.545), (.075, .035, .058), CRYS, seg=8, rings=5, glow=3.2, mirror=True)
for x in (-1, 1): m.box('brow', (x * .145, -.90, 1.655), (.31, .19, .10), STONE, rot=ry(-x * 15) * rx(-10), bevel=.3)
m.tube([(.02, -.99, 1.655), (.15, -.99, 1.70), (.31, -.95, 1.745)], [.028, .045, .012], MOSS2, 'brow', seg=5, mirror=True)
block('head', (0, -.97, 1.47), (.15, .16, .17), STONE, bevel=.35, taper=.7)
m.box('jaw', (0, -.80, 1.31), (.52, .40, .17), STONE, bevel=.3); block('jaw', (0, -.97, 1.33), (.40, .14, .13), LIGHT, bevel=.3)
for x, h, r in ((-.16, .13, .042), (-.05, .06, .035), (.06, .07, .035), (.17, .10, .045)): cone('jaw', (x, -1.0, 1.375), (x * 1.05, -1.02, 1.375 + h), r, BONE)
for x, l, r in ((-.17, .17, .055), (-.06, .25, .07), (.07, .22, .065), (.18, .15, .05)):
    m.tube([(x, -.93, 1.27), (x * 1.05, -.97, 1.25 - l * .5), (x * .8, -.95, 1.25 - l)], [r * .8, r, .006], MOSS if x < 0 else MOSS2, 'beard', seg=4)
m.tube([(.25, -.80, 1.42), (.34, -.80, 1.34), (.36, -.78, 1.20)], [.05, .065, .006], MOSS2, 'jaw', seg=4, mirror=True)
block('lids', (.135, -.925, 1.545), (.18, .07, .14), STONE, bevel=.3, mirror=True)

# ---- arms: huge below the elbow
rock('arm_l', (.74, -.02, 1.60), (.37, .35, .32), STONE, 41, moss=(.45, MOSS, (.4, 0, 1)))
rock('arm_r', (-.76, -.02, 1.60), (.40, .37, .34), LIGHT, 44); rock('arm_r', (-.90, -.02, 1.74), (.26, .28, .20), STONE, 45, seg=8, rings=5)
rock('arm_l', (.90, .04, 1.23), (.21, .21, .29), DARK, 47, seg=8, mirror=True)
fl = rock('fore_l', (1.02, -.13, .77), (.30, .32, .34), STONE, 51, moss=(.72, MOSS2, (1, .5, .8)))
fr = rock('fore_r', (-1.03, -.13, .78), (.33, .34, .36), STONE, 53)
rock('fore_l', (1.05, .10, 1.00), (.18, .17, .19), LIGHT, 55, seg=7, rings=5, mirror=True)
crack('fore_r', fr, [(-.7, -.5, .6), (-.9, -.4, .3), (-.75, -.7, .1), (-.95, -.2, -.1)]); crack('fore_r', fr, [(-.95, -.35, .3), (-.95, .1, .35)])
crack('fore_l', fl, [(.6, -.8, .4), (.5, -.9, .0), (.8, -.6, -.2)])
FD = Vector((.04, -.44, -.49)).normalized()
m.lathe('fore_r', Vector((-.99, -.27, .60)), [(.27, -.07), (.335, -.055), (.335, .055), (.27, .07)], RUST, seg=10, rot=Pose(Vector((0, 0, 1)).rotation_difference(FD)), metal=True)
for i in range(3): block('chain', (-1.31 - .01 * i, -.25, .58 - .085 * i), (.05, .085, .11) if i % 2 else (.085, .05, .11), '#6a5a55' if i < 2 else RUST, bevel=.35, metal=True)
for s, b in ((1, 'hand_l'), (-1, 'hand_r')):
    k = 1.0 if s > 0 else 1.10; X = s * .98
    block(b, (X, -.44, .28), (.48 * k, .44 * k, .46), DARK, bevel=.2, taper=.86)
    for i in range(4):
        x = X + (i - 1.5) * .122 * k; block(b, (x, -.67, .245 + .012 * (i % 2)), (.118 * k, .17, .37 - .03 * abs(i - 1.5)), LIGHT if (i + (s > 0)) % 3 else STONE, bevel=.3)
    block(b, (X - s * .25, -.52, .33), (.13, .30, .17), LIGHT, bevel=.3, rot=rx(-18))
# ---- legs
rock('leg_l', (.36, .06, .68), (.24, .26, .28), STONE, 61, seg=8, mirror=True)
rock('shin_l', (.38, .05, .34), (.21, .22, .24), DARK, 63, seg=8, mirror=True)
m.box('foot_l', (.38, .02, .085), (.42, .50, .17), STONE, bevel=.3, taper=.85, mirror=True)
for i in range(3): block('foot_l', (.38 + (i - 1) * .14, -.24, .065), (.125, .15, .13), LIGHT if i != 1 else STONE, bevel=.3, mirror=True)
m.tube([(.18, .06, .20), (.38, -.17, .22), (.60, .06, .20)], [.02, .05, .02], MOSS2, 'shin_l', seg=5)

# ---- effect props
rock('boulder', BO, (.44, .40, .38), '#6b5a58', 71, moss=(.55, MOSS2, (.3, 0, 1)))
def burst(bone, at, n, r, l, col, tilt=.7, w=.11, seed=1, glow=0):
    rg = random.Random(seed)
    for i in range(n):
        a = 2 * pi * (i + rg.uniform(-.25, .25)) / n; u = Vector((cos(a), sin(a), 0)); b = Vector(at) + u * r * rg.uniform(.9, 1.1); h = l * rg.uniform(.65, 1.2)
        cone(bone, b - Vector((0, 0, .08)), b + u * h * tilt + Vector((0, 0, h)), w * rg.uniform(.8, 1.2), col[i % len(col)], glow=glow)
burst('smack', SM, 10, .34, .34, (LIGHT, DARK, STONE), seed=2); burst('smack', SM, 5, .30, .42, (CRYS,), tilt=.9, w=.035, seed=3, glow=2)
burst('quake1', (0, -.3, 0), 13, 1.35, .62, (STONE, DARK, LIGHT), tilt=.45, w=.22, seed=4)
burst('quake2', (0, -.3, 0), 18, 2.15, .85, (DARK, STONE, LIGHT), tilt=.5, w=.26, seed=5)
for i in range(7):
    a = 2 * pi * i / 7 + .1; pts = [Vector((r * cos(a + w), -.3 + r * sin(a + w), .025)) for r, w in ((.45, 0), (1.1, .14), (2.2, -.04))]
    m.tube(pts, [(.05, .014), (.05, .014), (.004, .004)], CRYS, 'cracks', seg=3, glow=2.5)
crystal('snack', (-.98, -.66, .24), (-.98, -.96, .34), .09, CRYS, seg=6, glow=1.8); rock('snack', (-.98, -.70, .27), (.13, .10, .11), DARK, 81, seg=6, rings=4)
block('block', (0, -1.2, .30), (.66, .56, .62), '#8d7a6a', bevel=.15); block('block', (.28, -1.0, .09), (.34, .3, .2), '#6d5c50', bevel=.25, rot=rz(25))
burst('chips', (0, -1.2, .62), 8, .22, .30, ('#8d7a6a', LIGHT), tilt=1.1, w=.05, seed=6)

LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
ARM_L, ARM_R = dict(u='arm_l', l='fore_l', f='hand_l', phase=.60, bend=(.6, .8, 0)), dict(u='arm_r', l='fore_r', f='hand_r', phase=.10, bend=(-.6, .8, 0))
W = m.bones['fore_l'][1]                                                                             # the wrist at rest
def flick(t, n=1):
    return {'sprout': ry(6 * wave(t, .1, n)) * rx(4 * wave(t, .35, n)), 'beard': rx(5 * wave(t, .3, n)), 'chain': ry(9 * wave(t, .2, n)) * rx(6 * wave(t, .45, n))}
def grab(p, s, at, rot=None):
    """Wrist of side s (1 left, -1 right) to a point; x is measured outwards."""
    g = ARM_L if s > 0 else ARM_R; m.reach(p, g['u'], g['l'], (s * at[0], at[1], at[2]), g['bend'], last=g['f'], last_pose=rot)
def stand(p, t=0, arms='lr'):
    p = m.plant(merge(p, flick(t)), LEGS)
    return m.plant(p, [g for g, k in ((ARM_L, 'l'), (ARM_R, 'r')) if k in arms])
def place(p, bone, at, rot=None):
    """Puts the head of a bone at a point of the model's space, with a turn of the model's space: for stones that come apart."""
    par = m.bones[bone][2]; d = m.deltas(p, par)[par]
    p[bone] = Pose(d.to_quaternion().inverted() @ (rot.q if rot else Quaternion()), d.inverted() @ Vector(at) - m.bones[bone][0]); return p

def floor(p, bones=('hand_l', 'hand_r', 'foot_l', 'foot_r', 'head')):
    """Stones that would sink into the floor lie on it instead."""
    z = p['root'].loc.z if 'root' in p else 0
    for b in bones:
        d = m.deltas(p); lo = min((d[q] @ v).z for q in ((b, 'jaw') if b == 'head' else (b,)) for v, w in zip(m.v, m.w) if q in w) - z
        if lo < 0: p[b] = move(*(d[m.bones[b][2]].to_3x3().inverted() @ Vector((0, 0, -lo)))) * p.get(b, Pose())
    return p
def idle(t):
    b = wave(t)
    return stand({'hips': move(.02 * wave(t, .2), 0, -.03 + .012 * b), 'chest': rx(2.2 * b) * rz(1.5 * wave(t, .3)), 'head': rx(9 - 2 * b) * rz(track(t, (0, 0), (.2, 0), (.35, 16), (.55, 16), (.7, -10), (.9, 0), (1, 0))),
                  'jaw': rx(-3 - 3 * wave(t, .4)), 'brow': move(0, 0, .012 * b), 'gem': size(1 + .05 * wave(t, 0, 2)),
                  'bird': move(0, 0, .07 * (bump(t, .3, .35, .4) + bump(t, .42, .47, .52))) * rz(track(t, (0, 0), (.3, 0), (.36, 70), (.62, 70), (.68, 0), (1, 0))) * rx(-22 * bump(t, .70, .75, .80) - 22 * bump(t, .80, .85, .90))}, t)
def walk(t):
    p = {'hips': move(.07 * wave(t, -.05), -.03, -.07 + .025 * wave(t, .12, 2)) * rx(-4) * ry(5 * wave(t, -.05)) * rz(6 * wave(t, .25)), 'chest': rz(-9 * wave(t, .22)) * ry(-7 * wave(t, -.12)) * rx(2 * wave(t, .1, 2)),
         'head': rx(10 + 3 * wave(t, .3, 2)) * rz(5 * wave(t, .25)), 'jaw': rx(-4 - 3 * wave(t, .3, 2)), 'bird': move(0, 0, .015 + .015 * wave(t, .4, 2)) * ry(6 * wave(t, .1))}
    return m.step(merge(p, flick(t, 2)), t, LEGS + [ARM_L, ARM_R], .62, .17, .62)
RUN = [dict(LEGS[0], phase=0), dict(LEGS[1], phase=.10), dict(ARM_L, phase=.62), dict(ARM_R, phase=.52)]
def run(t):
    p = {'hips': move(0, -.08, -.05 + .07 * wave(t, .30)) * rx(-10 + 9 * wave(t, .50)), 'chest': rx(-4 + 9 * wave(t, .58)) * rz(4 * wave(t)), 'head': rx(16 - 9 * wave(t, .55)), 'jaw': rx(-14 + 6 * wave(t, .5)), 'brow': move(0, 0, -.02),
         'bird': move(0, 0, -.05 + .02 * wave(t, .2)) * rx(10)}
    p = merge(p, flick(t)); p['sprout'] = rx(24 + 16 * wave(t, .25)); p['beard'] = rx(-20 + 14 * wave(t, .3)); p['chain'] = rx(-20 + 25 * wave(t, .3))
    return m.step(p, t, RUN, .82, .26, .45)
def slam(t):
    p = {'hips': move(track(t, (0, 0), (.36, -.10), (.50, .04), (.66, .04), (1, 0)), track(t, (0, 0), (.36, .10), (.50, -.20), (.66, -.18), (1, 0)), track(t, (0, -.03), (.16, -.10), (.38, .05), (.50, -.20), (.66, -.17), (1, -.03))),
         'chest': rx(track(t, (0, 0), (.36, 18), (.50, -26), (.55, -22), (.66, -25), (1, 0))) * rz(track(t, (0, 0), (.36, -26), (.50, 22), (.66, 20), (1, 0))),
         'head': rz(track(t, (0, 0), (.36, 20), (.50, -10), (1, 0))) * rx(track(t, (0, 0), (.36, -6), (.50, 16), (.7, 12), (1, 0))), 'jaw': rx(track(t, (0, -3), (.34, -8), (.48, -24), (.66, -8), (1, -3))), 'brow': move(0, 0, -.025 * bump(t, .1, .4, .9)),
         'bird': move(0, 0, track(t, (0, 0), (.2, -.03), (.5, -.03), (.56, .16), (.66, 0), (1, 0))), 'gem': size(1 + .25 * bump(t, .2, .5, .8))}
    if .49 < t < .80: p['smack'] = move(0, 0, -.35 * ramp(t, .62, .8)) * size(.45 + .85 * ramp(t, .47, .56))
    p = stand(p, 0, 'l'); p['sprout'] = rx(track(t, (0, 0), (.36, -14), (.52, 30), (.62, -16), (.75, 7), (1, 0))); p['chain'] = rx(track(t, (0, 0), (.36, -50), (.52, 50), (.65, -20), (1, 0)))
    w = track(t, (0, tuple(W)), (.18, (1.12, .02, .95)), (.36, (.92, .22, 2.42)), (.42, (.78, -.55, 2.40)), (.50, (.40, -1.02, .50)), (.56, (.40, -1.02, .56)), (.62, (.40, -1.02, .50)), (.70, (.44, -1.0, .52)), (.84, (.82, -.70, .74)), (1, tuple(W)))
    grab(p, -1, w, rx(track(t, (0, 0), (.36, 165), (.43, 120), (.50, 4), (.70, 0), (1, 0)))); return p
def throw(t):
    p = {'hips': move(0, track(t, (0, 0), (.22, -.02), (.55, .08), (.68, -.16), (1, 0)), track(t, (0, -.03), (.22, -.27), (.30, -.27), (.50, .05), (.60, -.03), (.68, -.10), (1, -.03))),
         'chest': rx(track(t, (0, 0), (.22, -40), (.30, -38), (.50, 6), (.60, 14), (.68, -26), (.78, -28), (1, 0))), 'head': rx(track(t, (0, 0), (.22, 24), (.52, -4), (.68, 20), (1, 0))),
         'jaw': rx(track(t, (0, -3), (.25, 0), (.60, -4), (.67, -26), (.8, -8), (1, -3))), 'bird': move(0, 0, track(t, (0, 0), (.1, 0), (.16, .10), (.24, -.05), (.75, -.05), (.85, 0), (1, 0)))}
    c = Vector(track(t, (0, tuple(BO)), (.29, tuple(BO)), (.40, (0, -1.02, 1.30)), (.52, (0, -.42, 2.62)), (.60, (0, -.30, 2.66)), (.68, (0, -1.32, 2.12)), (.78, (0, -1.15, 1.05)), (1, tuple(BO))))
    if .12 < t < .69: p['boulder'] = move(*(c - BO + Vector((.02 * wave(t, 0, 14) * bump(t, .2, .27, .34), 0, 0)))) * rx(30 * ramp(t, .3, .6)) * size(ramp(t, .10, .24))
    if .24 < t < .5: p['smack'] = move(.40, .14, -.35 * ramp(t, .36, .5)) * size(.4 + .7 * ramp(t, .24, .34))
    p = stand(p, 0, ''); p['sprout'] = rx(track(t, (0, 0), (.22, -15), (.35, 18), (.6, -12), (.72, 32), (.84, -10), (1, 0)))
    g = ramp(t, 0, .2) * (1 - ramp(t, .74, 1)); w = W.lerp(Vector((.56, c.y + .20, max(c.z - .10, .44))), g); rot = track(t, (0, 0), (.24, 15), (.52, 150), (.60, 158), (.68, 95), (.80, 50), (1, 0))
    for s in (1, -1): grab(p, s, w, rx(rot) * ry(s * 25 * g))
    return p
def quake(t):
    air = track(t, (0, 0), (.24, 0), (.40, .50), (.45, .48), (.52, 0), (1, 0))
    p = {'hips': move(0, track(t, (0, 0), (.4, .05), (.52, -.10), (1, 0)), track(t, (0, -.03), (.22, -.26), (.40, .58), (.45, .54), (.52, -.28), (.60, -.20), (.68, -.25), (.8, -.2), (1, -.03))),
         'chest': rx(track(t, (0, 0), (.2, -16), (.40, 20), (.45, 18), (.52, -32), (.70, -28), (1, 0))), 'head': rx(track(t, (0, 0), (.2, 10), (.42, 6), (.52, 24), (.7, 22), (1, 0))),
         'jaw': rx(track(t, (0, -3), (.3, -10), (.45, -30), (.7, -24), (.85, -3), (1, -3))), 'brow': move(0, 0, -.03 * bump(t, .1, .5, .95)), 'gem': size(1 + .45 * bump(t, .15, .52, .95)),
         'bird': move(0, 0, track(t, (0, 0), (.4, -.02), (.50, .40), (.60, .42), (.72, 0), (1, 0))) * rz(track(t, (0, 0), (.48, 0), (.7, 360), (1, 360)))}
    if .51 < t < .95: p['cracks'] = size(.25 + .75 * ramp(t, .5, .60)) * move(0, 0, -.06 * ramp(t, .84, .94))
    if .51 < t < .90: p['quake1'] = move(0, 0, track(t, (.50, -.75), (.56, .10), (.62, 0), (.76, 0), (.90, -1.0)))
    if .55 < t < .97: p['quake2'] = move(0, 0, track(t, (.55, -1.1), (.62, .12), (.68, 0), (.82, 0), (.97, -1.3)))
    p = merge(p, flick(0)); p['sprout'] = rx(track(t, (0, 0), (.3, 20), (.44, -20), (.54, 34), (.66, -16), (.8, 8), (1, 0))); p['chain'] = rx(track(t, (0, 0), (.4, -40), (.54, 50), (.7, -15), (1, 0)))
    for g in LEGS:
        h = m.bones[g['l']][1]; m.reach(p, g['u'], g['l'], h + Vector((.06 * (1 if h.x > 0 else -1) * bump(t, .4, .52, 1), 0, air)), last=g['f'], last_pose=rx(-30 * air * 2))
    w = track(t, (0, tuple(W)), (.18, (1.15, -.10, .62)), (.38, (.72, .05, 2.95)), (.45, (.62, -.45, 2.95)), (.52, (.62, -.92, .50)), (.70, (.62, -.92, .50)), (.85, (.85, -.70, .68)), (1, tuple(W)))
    for s in (1, -1): grab(p, s, w, rx(track(t, (0, 0), (.38, 165), (.45, 130), (.52, 0), (1, 0))))
    return p
def hit(t):
    k = track(t, (0, 0), (.22, 1), (.45, .7), (1, 0))
    return stand({'hips': move(-.03 * k, .10 * k, -.03 - .05 * k), 'chest': rx(15 * k) * rz(12 * k), 'head': rx(12 * k) * rz(-26 * k) * ry(10 * k), 'jaw': rx(-3 - 14 * k), 'brow': move(0, 0, .03 * k), 'gem': size(1 - .2 * k), 'bird': move(0, 0, .16 * bump(t, .05, .3, .6)),
                  'sprout': rx(track(t, (0, 0), (.2, -28), (.5, 18), (.75, -8), (1, 0)))}, 0, 'l' if k > .3 else 'lr') if k <= .3 else _reel(t, k)
def _reel(t, k):
    p = stand({'hips': move(-.03 * k, .10 * k, -.03 - .05 * k), 'chest': rx(15 * k) * rz(12 * k), 'head': rx(12 * k) * rz(-26 * k) * ry(10 * k), 'jaw': rx(-3 - 14 * k), 'brow': move(0, 0, .03 * k), 'gem': size(1 - .2 * k), 'bird': move(0, 0, .16 * bump(t, .05, .3, .6)),
               'sprout': rx(track(t, (0, 0), (.2, -28), (.5, 18), (.75, -8), (1, 0)))}, 0, 'l'); q = (k - .3) / .7
    grab(p, -1, W.lerp(Vector((1.15, -.75, 1.05)), q), rx(45 * q)); return p
def heap():
    """All stones on one pile: the end of death and the start of spawn."""
    p = place({}, 'hips', (.05, .42, .27), rx(20) * rz(15)); place(p, 'chest', (0, .05, .44), rx(-14) * ry(7)); place(p, 'head', (-.22, -1.02, .30), rz(28) * ry(-38) * rx(-8))
    place(p, 'arm_l', (.84, -.05, .42), ry(-62)); place(p, 'fore_l', (1.30, -.30, .34), rz(-35) * rx(42)); place(p, 'hand_l', (1.12, -.92, .27), rz(-30) * rx(80))
    place(p, 'arm_r', (-.92, .10, .40), ry(55) * rx(-20)); place(p, 'fore_r', (-1.32, -.12, .36), rz(38) * rx(45)); place(p, 'hand_r', (-.98, -.98, .27), rz(60) * rx(85))
    place(p, 'leg_l', (.62, .62, .30), rz(40) * ry(-70)); place(p, 'shin_l', (.98, .70, .22), ry(-85)); place(p, 'foot_l', (1.18, .52, .13), rz(50))
    place(p, 'leg_r', (-.50, .72, .28), rz(-30) * ry(75)); place(p, 'shin_r', (-.92, .66, .22), ry(80)); place(p, 'foot_r', (-1.20, .60, .24), rz(-50) * ry(78))
    p.update({'gem': size(.45), 'lids': size(1), 'jaw': rx(-10), 'sprout': rx(-22), 'beard': rx(30), 'chain': rx(70)}); return p
HEAP = heap()
def mix(a, b, k): return {n: blend({n: a.get(n, Pose(s=(.001,) * 3) if n in m.hidden else Pose())}, {n: b.get(n, Pose(s=(.001,) * 3) if n in m.hidden else Pose())}, k(n))[n] for n in set(a) | set(b)}
FALL = {'gem': .10, 'head': .52, 'jaw': .5, 'arm_l': .44, 'fore_l': .44, 'hand_l': .46, 'arm_r': .36, 'fore_r': .36, 'hand_r': .38, 'chest': .40, 'hips': .36, 'lids': .30}
def death(t):
    k = track(t, (0, 0), (.12, 1), (.24, .5), (.36, 1.0), (1, 1))
    p = {'hips': move(.05 * wave(t, 0, 4) * (1 - ramp(t, .3, .4)), .06 * k, -.03 - .12 * ramp(t, .1, .36)), 'chest': rx(12 * k) * ry(7 * wave(t, 0, 4) * (1 - ramp(t, .3, .4))), 'head': rx(16 * k), 'jaw': rx(-18 * k), 'lids': size(ramp(t, .28, .38))}
    p = stand(p, 0); q = mix(p, HEAP, lambda n: clamp((t - FALL.get(n, .36)) / .20) ** 2)
    j = bump(t, .60, .66, .74)                                                            # the pile jumps once when it lands
    q['chest'] = q['chest'] * move(0, 0, .06 * j); q['head'] = q['head'] * move(0, -.05 * j, .10 * j)
    q['bird'] = move(0, 0, track(t, (0, 0), (.34, 0), (.48, .75), (.66, .70), (.82, 0), (1, 0))) * ry(14 * wave(t, 0, 9) * bump(t, .34, .55, .82)) * rz(track(t, (0, 0), (.85, 0), (.92, 60), (1, 60)))
    if .56 < t < .84: q['smack'] = move(.40, .9, -.4 * ramp(t, .66, .84)) * size(.8 + 1.5 * ramp(t, .55, .68))
    return floor(q) if t > .3 else q
def spawn(t):
    z = track(t, (0, -.75), (.22, -.10), (.30, 0), (1, 0)); base = stand({'hips': move(0, 0, -.03), 'chest': ry(9 * wave(t, 0, 5) * bump(t, .70, .82, .96)), 'head': rz(18 * wave(t, .5, 5) * bump(t, .70, .82, .96)), 'jaw': rx(-3 - 20 * bump(t, .72, .82, .98))}, 0)
    d = lambda n: {'gem': .22, 'hips': .32, 'chest': .34, 'lids': .56, 'head': .46}.get(n, .36 if n[:3] in ('leg', 'shi', 'foo') else .42)
    p = mix(HEAP, base, lambda n: smooth(clamp((t - d(n)) / .28)))
    p['root'] = move(.02 * wave(t, 0, 12) * bump(t, 0, .2, .42), 0, z); p['gem'] = size(track(t, (0, .4), (.22, .4), (.45, 1.5), (.75, 1), (1, 1))); p['bird'] = move(0, 0, .5 * (1 - ramp(t, .7, .9))) * size(.001 + ramp(t, .62, .74)) * ry(16 * wave(t, 0, 9) * (1 - ramp(t, .85, .95)))
    if .06 < t < .62: p['smack'] = move(.40, .9, -z - .5 * ramp(t, .4, .62)) * size(.6 + 2.0 * ramp(t, .05, .30))
    return floor(p) if t < .8 else p
def sleep(t):
    b = wave(t); p = merge({'hips': move(0, .16, -.45) * rx(6), 'chest': rx(-33 + 1.8 * b) * size(1 + .012 * b), 'head': rx(-6 + 1.5 * b) * ry(7), 'jaw': rx(-6 - 5 * b), 'lids': size(1), 'gem': size(.72 + .08 * b), 'brow': move(0, 0, -.02),
                            'bird': move(0, 0, -.045 + .006 * wave(t, .1)) * rz(150)}, flick(t))
    for s, g in zip((1, -1), LEGS): m.reach(p, g['u'], g['l'], (s * .66, -.30, .15), (s * .6, -.6, .7), last=g['f'], last_pose=rz(s * 32))
    for s in (1, -1): grab(p, s, (.72, -.80, .27 + .01 * b), rz(-s * 50) * rx(78))
    return p
def eat(t):
    k = track(t, (0, 0), (.20, 1), (.62, 1), (.85, 0), (1, 0)); c = wave(t, 0, 7) * bump(t, .18, .4, .84)
    p = stand({'hips': move(0, 0, -.06), 'chest': rx(-5) * rz(5 * k), 'head': rx(-5 + 3 * c) * rz(-8 * k), 'jaw': rx(-12 + 12 * c - 12 * bump(t, .08, .18, .26)), 'brow': move(0, 0, .015 * c), 'gem': size(1 + .22 * bump(t, .55, .75, .98)),
               'bird': move(0, 0, .02 * abs(c)) * rz(-60 * k)}, t, 'l')
    p['beard'] = rx(10 * c); w = Vector((.86, -.62, .62)).lerp(Vector((.47, -1.00, 1.22)), k); grab(p, -1, w, ry(-72 * k) * rx(25))
    p['snack'] = size(track(t, (0, .001), (.03, 1), (.24, 1), (.36, .75), (.48, .5), (.60, .2), (.66, .001), (1, .001))); return p
def work(t):
    a = track(t, (0, 0), (.22, 1), (.30, 1), (.42, 0), (1, 0)); b = track(t, (0, 0), (.5, 0), (.72, 1), (.80, 1), (.92, 0), (1, 0)); k = a - b
    p = {'hips': move(0, -.10, -.10 + .05 * (a + b)), 'chest': rx(-17 + 10 * (a + b)) * rz(16 * k) * ry(-5 * k), 'head': rx(4 + 5 * (a + b)) * rz(-10 * k), 'jaw': rx(-4 - 8 * (a + b)), 'block': size(1), 'bird': move(0, 0, .05 * (bump(t, .42, .47, .55) + bump(t, .0, .04, .10)))}
    q = bump(t, .40, .47, .62) + bump(t, .90, .96, 1.0) + (1 - ramp(t, 0, .10)) * .0
    if q > .02: p['chips'] = size(.3 + q) * move(0, 0, .12 * q)
    p = stand(p, t, '')
    for s, h in ((1, b), (-1, a)): grab(p, s, Vector((.24, -1.0, .92)).lerp(Vector((.62, -.62, 1.95)), h), rx(20 + 85 * h))
    return p
def carried(t):
    s, k = wave(t), wave(t, 0, 2); p = merge({'root': move(0, 0, .62) * ry(6 * s), 'hips': rx(16 + 4 * k), 'chest': rx(-6), 'head': rx(12) * rz(18 * s), 'jaw': rx(-16 + 6 * k), 'brow': move(0, 0, .04), 'bird': move(0, 0, .06 + .06 * wave(t, 0, 3)) * ry(10 * wave(t, 0, 3))}, flick(t, 2))
    p.update({'arm_l': rx(28 + 30 * k) * ry(-18), 'arm_r': rx(28 - 30 * k) * ry(18), 'fore_l': rx(35), 'fore_r': rx(35), 'hand_l': rx(-25), 'hand_r': rx(-25), 'leg_l': rx(22 + 30 * k), 'leg_r': rx(22 - 30 * k), 'shin_l': rx(-30 - 22 * k), 'shin_r': rx(-30 + 22 * k), 'foot_l': rx(-18), 'foot_r': rx(-18)})
    p['chain'] = rx(25 * k); return p
def cheer(t):
    """Dances: one fist up, the other on its chest, a hop from foot to foot; the bird dances with it."""
    s, d = wave(t), wave(t, 0, 4); j = abs(s); q = clamp(s * 1.15, -1, 1)
    p = {'hips': move(.17 * s, 0, -.12 + .10 * j) * ry(12 * s) * rz(12 * s), 'chest': ry(-9 * s) * rx(5 + 3 * d) * rz(-6 * s), 'head': rx(14) * ry(12 * s) * rz(-8 * s), 'jaw': rx(-20 + 7 * d), 'brow': move(0, 0, .035), 'gem': size(1.12 + .18 * d),
         'bird': move(0, 0, .13 * abs(wave(t, .05, 2))) * rz(35 * wave(t, 0, 2)) * ry(12 * d)}
    p = merge(p, flick(t, 2)); p['sprout'] = ry(-24 * wave(t, -.08))
    for x, g in zip((1, -1), LEGS):
        h = m.bones[g['l']][1]; u = max(-x * s, 0); m.reach(p, g['u'], g['l'], h + Vector((x * .10 * u, -.10 * u, .30 * u)), last=g['f'], last_pose=rx(14 * u) * ry(-x * 14 * u))
    for x in (1, -1):
        k = .5 - .5 * x * q; at = Vector((.52, -.72, 1.16)).lerp(Vector((.98, -.22, 2.36 + .10 * d)), k) + Vector((.30, -.12, 0)) * sin(pi * k)
        grab(p, x, at, Pose(ry(x * 75).q.slerp((rx(168) * ry(x * 12)).q, k)))
    return p

m.clip('idle', 3.6, idle)
m.clip('walk', 1.15, walk, speed=.62 / (.62 * 1.15)); m.clip('run', .70, run, speed=.82 / (.45 * .70))
m.clip('attack_a', 1.3, slam); m.clip('attack_b', 1.8, throw); m.clip('special', 2.3, quake)
m.clip('hit', .5, hit); m.clip('death', 2.1, death); m.clip('sleep', 4.0, sleep); m.clip('eat', 2.6, eat)
m.clip('work', 1.6, work); m.clip('carried', 1.5, carried); m.clip('cheer', 1.4, cheer); m.clip('spawn', 2.2, spawn)
m.attack('attack_a', 'Fist slam', 'melee', .65, 1.7, '#a69cab', radius=.7, effect='push', about='One fist comes down like a falling wall.')
m.attack('attack_b', 'Boulder throw', 'projectile', 1.224, 8, '#6b5a58', radius=.9, effect='stun', bone='boulder', at=tuple(BO), about='Tears a boulder out of the floor and hurls it.')
m.attack('special', 'Ground quake', 'area', 1.2, 0, '#3ff0d8', radius=2.6, effect='slow', about='Jumps and lands on both fists; rings of stone break out of the floor.')
m.done()
