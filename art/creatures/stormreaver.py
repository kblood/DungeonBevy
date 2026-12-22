"""Stormreaver: a broad bare-armed northern woman, white fur, two copper braids as thick as ropes, two axes. Breaks doors for fun."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

SKIN, SKIN2, HAIR, HAIR2, FUR, FUR2 = '#e0a27c', '#c9825f', '#e0641f', '#a83f12', '#f1ece0', '#b9b2a6'
BLUE, BLUE2, LEATHER, LEATHER2, PANTS = '#1f6fd0', '#123f80', '#8a5a34', '#4f3220', '#5b5560'
STEEL, EDGE, IRON, GOLD, WOOD, SPARK = '#8d9aac', '#e3ebf2', '#59616d', '#e9b23c', '#7a5230', '#6fd8ff'
m = Model('stormreaver', 'Stormreaver', height=2.0, side='hero', about='Goes first through every door, mostly without opening it.')
Z = Vector((0, 0, 1)); OFF = .11

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .25))
m.bone('hips', (0, .02, .84), (0, .02, 1.0), 'root')
m.bone('spine', (0, .02, 1.0), (0, .0, 1.2), 'hips')
m.bone('chest', (0, .0, 1.2), (0, .0, 1.46), 'spine')
m.bone('head', (0, -.04, 1.52), (0, -.07, 1.95), 'chest')
m.bone('jaw', (0, -.12, 1.65), (0, -.29, 1.57), 'head')
m.bone('brow', (0, -.24, 1.83), (0, -.32, 1.83), 'head')
m.bone('lids', (0, -.20, 1.77), (0, -.3, 1.77), 'head', hidden=True)
for s, k in (('_l', 1), ('_r', -1)):
    m.bone('braid1' + s, (.20 * k, -.10, 1.66), (.25 * k, -.25, 1.42), 'head')
    m.bone('braid2' + s, (.25 * k, -.25, 1.42), (.26 * k, -.30, 1.18), 'braid1' + s)
    m.bone('braid3' + s, (.26 * k, -.30, 1.18), (.25 * k, -.30, .92), 'braid2' + s)
m.bone('plait', (0, .17, 1.90), (0, .36, 1.62), 'head')
m.bones_lr('arm', (.38, .01, 1.42), (.61, .07, 1.14), 'chest')
m.bones_lr('fore', (.61, .07, 1.14), (.66, -.12, .92), 'arm')
m.bones_lr('hand', (.66, -.12, .92), (.66, -.23, .92), 'fore')
m.bones_lr('leg', (.16, .02, .84), (.21, -.06, .48), 'hips')
m.bones_lr('shin', (.21, -.06, .48), (.23, .04, .12), 'leg')
m.bones_lr('foot', (.23, .04, .12), (.24, -.18, .04), 'shin')
m.bone('flap_f', (0, -.24, .88), (0, -.27, .50), 'hips')
m.bone('flap_b', (0, .26, .88), (0, .28, .50), 'hips')
m.bone('cape', (0, .22, 1.46), (0, .31, 1.05), 'chest')
m.bone('cape2', (0, .31, 1.05), (0, .36, .62), 'cape')
m.bone('axe_r', (-.66, -.23, .92), (-.66, -.23, 1.2), 'hand_r')
m.bone('axe_l', (.66, -.23, .92), (.66, -.23, 1.2), 'hand_l')
m.bone('meat', (.66, -.23, .92), (.66, -.23, 1.2), 'hand_l', hidden=True)
m.bone('trail_r', (0, -.12, 1.30), (0, -.12, 1.5), 'root', hidden=True)
m.bone('trail_l', (0, -.12, 1.30), (0, -.12, 1.5), 'root', hidden=True)
m.bone('gust', (0, 0, .1), (0, 0, .4), 'root', hidden=True)
m.bone('ring', (0, -.75, 0), (0, -.75, .3), 'root', hidden=True)
m.bone('chips', (0, -1.0, 1.0), (0, -1.0, 1.2), 'root', hidden=True)

# ---- extra shapes
def block(bone, at, size3, color, rot=None, bevel=.18, taper=1.0, **kw):
    """Like m.box, with half the triangles: four-sided, edges cut above and below."""
    q = rot.q if rot else Quaternion(); hx, hy, hz = (s / 2 for s in size3); b = min(hx, hy, hz) * bevel; v = [Vector((0, 0, -hz))]
    for z, k, i in ((-hz, 1, b), (-hz + b, 1, 0), (hz - b, taper, 0), (hz, taper, b)): v += [Vector((x * (hx * k - i), y * (hy * k - i), z)) for x, y in ((1, -1), (1, 1), (-1, 1), (-1, -1))]
    v.append(Vector((0, 0, hz))); f = [[1, 4, 3, 2], [13, 14, 15, 16]] + [[1 + i * 4 + j, 1 + i * 4 + (j + 1) % 4, 5 + i * 4 + (j + 1) % 4, 5 + i * 4 + j] for i in range(3) for j in range(4)]
    m.raw([Vector(at) + q @ p for p in v], f, bone, color, **kw)
def panel(rows, cols, weights, color, thick=.03, hem=None, **kw):
    """Curved cloth slab. rows from the top: (z, half width, y in the middle, y at the sides)."""
    v, n = [], cols + 1
    for off in (-thick / 2, thick / 2):
        for i, (z, hw, yc, ys) in enumerate(rows):
            for j in range(n):
                u = 2 * j / cols - 1
                v.append((hw * u, yc + (ys - yc) * u * u + off, z + (hem[j] if hem and i == len(rows) - 1 else 0)))
    R, f = len(rows), []; b = R * n
    for i in range(R - 1):
        for j in range(cols):
            q = [(i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1, i * n + j]; f += [q, [b + x for x in reversed(q)]]
        l, r = i * n, i * n + cols; f += [[l, b + l, b + l + n, l + n], [r + n, b + r + n, b + r, r]]
    for j in range(cols):
        k = (R - 1) * n + j; f += [[j, j + 1, b + j + 1, b + j], [k + 1, k, b + k, b + k + 1]]
    m.raw(v, f, [weights(*p) for p in v], color, **kw)
def crescent(bone, c, r0, r1, a0, a1, color, glow, th=.05, n=9, rot=None):
    """Swing trail: a sickle from angle a0 (thin) to a1 (thick); angle 0 is straight ahead, + is to the left."""
    q = rot.q if rot else Quaternion(); v = []
    for i in range(n + 1):
        k = i / n; w = min(1, k * 1.25) ** 1.4 * (1 - max(0, (k - .9) / .1) * .8) + .01; a = math.radians(lerp(a0, a1, k)); d = Vector((sin(a), -cos(a), 0))
        ri = r1 - (r1 - r0) * w; v += [d * r1, d * ri + Z * th * w, d * ri - Z * th * w]
    f = [[0, 2, 1], [3 * n, 3 * n + 1, 3 * n + 2]]
    for i in range(n):
        for j in range(3): f.append([3 * i + j, 3 * i + (j + 1) % 3, 3 * i + 3 + (j + 1) % 3, 3 * i + 3 + j])
    m.raw([Vector(c) + q @ p for p in v], f, bone, color, glow=glow)
def hoop(bone, c, r, w, h, color, seg=18, **kw):
    v, f = [], []
    for j in range(seg):
        a = 2 * pi * j / seg
        for rr, z in ((r - w, 0), (r + w, 0), (r, h)): v.append((c[0] + rr * cos(a), c[1] + rr * sin(a), c[2] + z))
    for j in range(seg):
        k = (j + 1) % seg
        for x in range(3): f.append([3 * j + x, 3 * j + (x + 1) % 3, 3 * k + (x + 1) % 3, 3 * k + x][::-1])
    m.raw(v, f, bone, color, **kw)
# ---- body
m.tube([(0, .03, .80), (0, .02, .98), (0, .0, 1.18), (0, -.01, 1.36), (0, .0, 1.49), (0, -.02, 1.56)], [(.24, .20), (.265, .21), (.32, .235), (.405, .255), (.27, .18), (.12, .11)], BLUE, ['hips', 'spine', 'chest'], seg=10, color2='#2f86e6')
m.tube([(0, .0, 1.16), (0, -.01, 1.24), (0, -.01, 1.36), (0, -.0, 1.43)], [(.325, .24), (.37, .265), (.42, .275), (.385, .25)], LEATHER, 'chest', seg=10)          # leather breastplate
for x in (-.13, .13): m.ball('chest', (x, -.268, 1.29), .035, GOLD, seg=5, rings=2, metal=True)
m.lathe('hips', (0, .02, .90), [(.26, 0), (.285, .02), (.285, .11), (.26, .13)], LEATHER2, seg=9, squash=.84)
m.lathe('hips', (0, -.24, .965), [(.085, 0), (.095, .015), (.05, .045)], GOLD, seg=7, rot=rx(90) , metal=True)                                          # belt disc
m.ball('hips', (0, -.29, .965), (.035, .02, .035), SPARK, seg=6, rings=4, glow=2)
block('hips', (-.27, .06, .84), (.12, .14, .15), LEATHER, taper=.8)
# kilt: its lower edge follows the thighs
R1, R2 = [(.27, .225, .94), (.33, .285, .70), (.37, .315, .57)], 10
v, w = [], []
for i, (a, b, z) in enumerate(R1):
    for j in range(R2):
        an = 2 * pi * j / R2; x, y = a * cos(an), .02 + b * sin(an); v.append((x, y, z - (.05 * (j % 2) if i == 2 else 0)))
        k = (0, .45, .62)[i] * min(1, abs(x) / .16); w.append({'hips': 1 - k, 'leg_l' if x > 0 else 'leg_r': k} if k > .01 else {'hips': 1})
f = [[i * R2 + j, i * R2 + (j + 1) % R2, (i + 1) * R2 + (j + 1) % R2, (i + 1) * R2 + j][::-1] for i in range(2) for j in range(R2)]
m.raw(v, f + [q[::-1] for q in f], w, BLUE2, color2=BLUE)
panel([(.93, .10, -.275, -.255), (.74, .13, -.33, -.30), (.50, .15, -.355, -.32)], 3, lambda x, y, z: {'flap_f': 1}, FUR, hem=(.09, .0, .02, .10), thick=.04)
panel([(.93, .13, .275, .25), (.72, .16, .33, .29), (.52, .17, .36, .32)], 3, lambda x, y, z: {'flap_b': 1}, LEATHER, hem=(.10, .03, .05, .11))
# ---- fur mantle and short fur cape
for i in range(12):
    a = 2 * pi * i / 12; c, s = cos(a), sin(a); n = i % 2
    m.spike('chest', (.20 * c, .02 + .12 * s, 1.50), ((.60 - .04 * n) * c, .02 + .36 * s, 1.36 - .06 * n), .135, FUR2 if n else FUR, seg=4)
m.ball('chest', (0, .03, 1.50), (.27, .19, .085), FUR, seg=8, rings=3, jitter=.015)
panel([(1.47, .25, .20, .14), (1.24, .34, .30, .20), (1.0, .37, .345, .24), (.80, .36, .37, .27), (.58, .32, .39, .31)], 6, lambda x, y, z: {'cape': 1} if z > 1.1 else ({'cape': .5, 'cape2': .5} if z > .9 else {'cape2': 1}), FUR2, thick=.05, hem=(.10, -.05, .03, -.09, .04, -.04, .08), color2=FUR)
# ---- head
m.tube([(0, -.02, 1.46), (0, -.05, 1.62)], [.125, .115], SKIN, 'head', seg=6)
m.ball('head', (0, -.08, 1.77), (.205, .205, .215), SKIN, seg=9, rings=6)
m.ball('jaw', (0, -.145, 1.645), (.140, .135, .085), SKIN, seg=8, rings=4)
m.ball('jaw', (0, -.225, 1.615), (.068, .06, .05), SKIN, seg=6, rings=4)
m.ball('head', (0, -.255, 1.675), (.085, .035, .026), '#5a1c1c', seg=8, rings=4); block('head', (.012, -.283, 1.683), (.10, .015, .024), '#fff6e2')           # crooked grin
block('head', (.045, -.292, 1.682), (.018, .012, .024), '#5a1c1c')                                                                          # a missing tooth
m.ball('head', (0, -.095, 1.79), (.213, .206, .062), BLUE, seg=10, rings=4)                                                                # war paint over the eyes
for x in (-.115, .115): block('head', (x, -.262, 1.70), (.03, .014, .085), BLUE, rot=ry(8 if x > 0 else -8) * rz(-28 if x < 0 else 28))
m.ball('head', (.078, -.262, 1.785), (.043, .032, .036), '#ffffff', seg=6, rings=4, mirror=True)
m.ball('head', (.074, -.290, 1.785), (.021, .012, .024), '#154f8f', seg=5, rings=3, mirror=True)
m.ball('lids', (.078, -.262, 1.785), (.050, .040, .043), SKIN2, seg=6, rings=4, mirror=True)
block('brow', (.080, -.272, 1.838), (.105, .05, .024), HAIR2, rot=ry(-14), mirror=True)
m.ball('head', (0, -.295, 1.735), (.040, .050, .035), SKIN2, seg=6, rings=3); m.tube([(0, -.26, 1.80), (0, -.30, 1.745)], [.022, .032], SKIN, 'head', seg=5)
m.ball('head', (.205, -.06, 1.745), (.025, .04, .05), SKIN2, seg=6, rings=3, mirror=True); m.ball('head', (.225, -.07, 1.685), .022, GOLD, seg=6, rings=3, metal=True, mirror=True)
# hair: cap, a stormy crest, two thick braids
m.ball('head', (0, -.01, 1.825), (.226, .215, .218), HAIR, seg=9, rings=5)
for i in range(6):
    k = i / 5; a = math.radians(-52 + 150 * k); c = Vector((0, -.02, 1.82)); d = Vector((0, sin(a), cos(a)))
    m.spike('head', c + d * .17, c + d * (.35 + .07 * sin(pi * k)) + Vector((.02 * (-1) ** i, .10, .02)), .09, HAIR if i % 2 else HAIR2, seg=4, color2='#ff9a3e')
m.tube([(0, .14, 1.90), (0, .25, 1.84), (0, .33, 1.72), (0, .36, 1.60), (0, .37, 1.50)], [.05, .085, .06, .075, .01], HAIR, 'plait', seg=6)
P = [(.175, -.12, 1.80), (.23, -.10, 1.67), (.265, -.19, 1.55), (.275, -.26, 1.43), (.28, -.29, 1.31), (.28, -.30, 1.19), (.275, -.30, 1.075), (.265, -.30, .985)]
for i, q in enumerate(P):
    b = ('head', 'braid1_l', 'braid1_l', 'braid1_l', 'braid2_l', 'braid2_l', 'braid3_l', 'braid3_l')[i]
    if i == 7: m.ball(b, q, (.062, .062, .042), GOLD, seg=6, rings=3, metal=True, mirror=True)
    else: m.ball(b, (q[0] + .012 * (-1) ** i, q[1], q[2]), (.102 - .003 * i, .098 - .003 * i, .098), HAIR if i % 2 else HAIR2, seg=6, rings=3, mirror=True, color2=HAIR)
m.spike('braid3_l', (.265, -.30, .985), (.26, -.31, .80), .075, HAIR, seg=5, mirror=True)
# ---- arms: bare, strong, painted
m.ball('arm_l', (.415, .01, 1.405), (.150, .145, .155), SKIN, seg=7, rings=4, mirror=True)
m.tube([(.38, .01, 1.42), (.50, .04, 1.28), (.61, .07, 1.14), (.63, .0, 1.05), (.66, -.12, .92)], [.125, .13, .095, .115, .075], SKIN, ['arm_l', 'fore_l'], seg=8, mirror=True)
m.tube([(.515, .043, 1.262), (.55, .053, 1.215)], [.128, .118], BLUE, 'arm_l', seg=8)      # painted bands, left
m.tube([(-.50, .04, 1.28), (-.535, .05, 1.235)], [.142, .134], GOLD, 'arm_r', seg=8, metal=True)                                                         # arm ring, right
m.tube([(.618, .04, 1.10), (.635, -.03, 1.02), (.655, -.10, .94)], [.125, .13, .095], LEATHER, 'fore_l', seg=7, mirror=True)
for i in range(3):
    a = 2 * pi * i / 3 + .4; o = Vector((cos(a), sin(a) * .8, sin(a) * .6)); c = Vector((.615, .055, 1.115)); m.spike('fore_l', c + o * .07, c + o * .18 + Vector((.02, -.05, -.06)), .055, FUR, seg=4, mirror=True)
# bear skull on the right shoulder
m.ball('arm_r', (-.45, -.01, 1.50), (.155, .16, .095), '#e8dcc0', seg=7, rings=4, rot=ry(-22)); m.tube([(-.47, -.10, 1.50), (-.50, -.22, 1.45), (-.51, -.28, 1.42)], [.09, .062, .04], '#e8dcc0', 'arm_r', seg=6)
for x in (-.425, -.525): m.ball('arm_r', (x, -.155, 1.515 - (.03 if x < -.5 else 0)), .028, '#2a1c1a', seg=5, rings=3)
for k, s in ((1, 'l'), (-1, 'r')):
    h = 'hand_' + s; x = .66 * k; block(h, (x, -.205, .92), (.135, .135, .17), SKIN2, bevel=.4)
    for i in range(3): m.ball(h, (x - .01 * k, -.285, .864 + i * .056), (.072, .040, .034), SKIN, seg=5, rings=3)
    m.ball(h, (x - .07 * k, -.235, 1.005), (.032, .065, .03), SKIN, seg=5, rings=3)
# ---- legs
m.tube([(.15, .02, .88), (.185, -.02, .68), (.21, -.06, .48), (.22, .01, .30), (.23, .04, .12)], [.155, .15, .11, .11, .085], PANTS, ['leg_l', 'shin_l'], seg=7, mirror=True)
m.tube([(.215, -.02, .36), (.22, .02, .25), (.23, .04, .11)], [.135, .125, .11], LEATHER2, 'shin_l', seg=7, mirror=True)
for i in range(5):
    a = 2 * pi * i / 5; m.spike('shin_l', (.215 + .08 * cos(a), -.02 + .08 * sin(a), .42), (.215 + .175 * cos(a), -.01 + .175 * sin(a), .27), .095, FUR if i % 2 else FUR2, seg=4, mirror=True)
m.ball('foot_l', (.235, -.05, .065), (.105, .19, .085), LEATHER2, seg=7, rings=4, mirror=True); m.ball('foot_l', (.24, -.17, .06), (.09, .075, .07), IRON, seg=6, rings=3, metal=True, mirror=True)
# ---- axes: a bearded steel axe with a storm rune, and an older one with a notch and a hook
def axe(b, x, k, face, wrap):
    y, g = -.23, .92; q = rz(-90); at = (x, y, g)
    m.tube([(x, y, g - .22), (x, y, g + .3), (x, y, g + .80 * k)], [.028, .026, .032], WOOD, b, seg=5); m.ball(b, (x, y, g - .22), .05, GOLD, seg=5, rings=3, metal=True); m.tube([(x, y, g - .12), (x, y, g + .16)], .035, wrap, b, seg=5)
    o = [(-.05, .52), (.10, .50), (.20, .34), (.33, .27), (.42, .46), (.42, .66), (.33, .84), (.19, .74), (.08, .70), (-.05, .70)]
    m.plate(b, [(u * k, z * k) for u, z in o], .085, face, at=at, rot=q, metal=True)
    e = [(.33, .27), (.42, .46), (.42, .66), (.33, .84)]; m.tube([(x, y - u * k, g + z * k) for u, z in e], [.006, .020, .020, .006], EDGE, b, seg=4, metal=True)
    m.spike(b, (x, y + .04, g + .61 * k), (x, y + .22, g + .57 * k), .05, IRON, seg=5, metal=True)
axe('axe_r', -.66, 1.0, STEEL, BLUE); axe('axe_l', .66, .90, IRON, LEATHER)
for s in (-1, 1): m.tube([(-.66 + .040 * s, -.42, 1.28), (-.66 + .042 * s, -.50, 1.46), (-.66 + .046 * s, -.40, 1.46), (-.66 + .040 * s, -.50, 1.68)], [.006, .022, .022, .006], SPARK, 'axe_r', seg=4, glow=4)
# ---- effect props
m.tube([(.66, -.23, .82), (.66, -.23, 1.06)], .028, '#fff2d8', 'meat', seg=5); m.ball('meat', (.66, -.23, .81), .05, '#fff2d8', seg=5, rings=3); m.ball('meat', (.66, -.25, 1.17), (.13, .13, .17), '#8f2f1c', seg=6, rings=4, jitter=.012)
for b, t in (('trail_r', -6), ('trail_l', 6)): crescent(b, (0, -.12, 1.30), 1.02, 1.36, -95, 40, '#bfeaff', 2.4, n=7, rot=ry(90 + t))
for i, (z, r) in enumerate(((.45, 1.25), (.95, 1.55), (1.45, 1.35))):
    crescent('gust', (0, 0, z), r - .22, r, -230 + 130 * i, 20 + 130 * i, '#8fe0ff' if i % 2 else '#e6f8ff', 2.0, n=7, th=.035)
hoop('ring', (0, -.75, 0), 1.25, .11, .12, '#a5e6ff', seg=11, glow=2.6)
for i in range(5):
    a = 2 * pi * i / 5; r = .95 + .1 * (i % 2); m.spike('ring', (r * cos(a), -.75 + r * sin(a), -.05), ((r + .2) * cos(a), -.75 + (r + .2) * sin(a), .26 + .12 * (i % 3)), .10, '#6b6470', seg=4)
for i in range(5):
    a = i * 2.4; r = .12 + .05 * i; p = Vector((r * cos(a), -1.0 + .5 * r * sin(a), 1.0 + .28 * sin(i * 4.1))); d = (ry(i * 50) * rx(i * 37)).q @ Vector((0, 0, .10)); m.spike('chips', p - d, p + d, .045, '#c08a4a', seg=4)

# ---------- motion tools ----------
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
def flow(t, *keys):
    """Like track, but runs smoothly THROUGH the keys (monotone cubic): no stop at each key, no overshoot."""
    one = not isinstance(keys[0][1], (tuple, list)); K = [(k, (v,) if one else tuple(v)) for k, v in keys]; n = len(K)
    if t <= K[0][0]: out = K[0][1]
    elif t >= K[-1][0]: out = K[-1][1]
    else:
        i = max(j for j in range(n - 1) if K[j][0] <= t); h = K[i + 1][0] - K[i][0]; u = (t - K[i][0]) / h; out = []
        def sl(j, c):
            if j in (0, n - 1): return 0
            a, b = (K[j][1][c] - K[j - 1][1][c]) / (K[j][0] - K[j - 1][0]), (K[j + 1][1][c] - K[j][1][c]) / (K[j + 1][0] - K[j][0])
            return 2 * a * b / (a + b) if a * b > 0 else 0
        for c in range(len(K[0][1])):
            a, b = K[i][1][c], K[i + 1][1][c]
            out.append((2 * u ** 3 - 3 * u * u + 1) * a + (u ** 3 - 2 * u * u + u) * h * sl(i, c) + (3 * u * u - 2 * u ** 3) * b + (u ** 3 - u * u) * h * sl(i + 1, c))
    return out[0] if one else tuple(out)
def aim(yaw, pitch, roll=0): return rz(yaw) * rx(-pitch) * rz(roll)     # a haft that stands up: tipped forward by pitch, then turned left by yaw
def lerp3(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))
MISS = {}
def hold(p, s, pos, q, tool=None, frame='chest', bend=None):
    """Fist s closes round a haft at pos with direction q; the wrist finds its own turn; the tool keeps q exactly."""
    D = m.deltas(p, 'chest')['chest']; F = D if frame else Matrix(); k = 1 if s == 'l' else -1
    g = F @ Vector(pos); Q = F.to_quaternion() @ q.q; ax = Q @ Z; sh = D @ m.bones['arm_' + s][0]
    d = g - sh; d -= ax * ax.dot(d); f = D.to_3x3() @ Vector((-.2 * k, -1, -.2)); f -= ax * ax.dot(f); d = (d + f * .12).normalized()
    qh = Matrix((-d.cross(ax), -d, ax)).transposed().to_quaternion()
    m.reach(p, 'arm_' + s, 'fore_' + s, g - d * OFF, D.to_3x3() @ Vector(bend or (.7 * k, .55, -.5)), last='hand_' + s, last_pose=Pose(qh))
    MISS[s] = (m.point(p, 'hand_' + s, m.bones['hand_' + s][1]) - g).length
    if tool: p[tool] = Pose(qh.inverted() @ Q)
def pin(p, bone, to, q, k=1.0, rest=None):
    """Sets a bone in MODEL space (k 0..1 from where it hangs now): its rest point goes to `to`, turned by q."""
    h = m.bones[bone][0]; r = Vector(rest) if rest else h; par = m.bones[bone][2]
    M = Matrix.Translation(Vector(to)) @ q.q.to_matrix().to_4x4() @ Matrix.Translation(-r)
    now = m.deltas(p, bone)[bone]
    if k < 1: M = Matrix.Translation((now @ r).lerp(Vector(to), k)) @ now.to_quaternion().slerp(q.q, k).to_matrix().to_4x4() @ Matrix.Translation(-r)
    L = m.deltas(p, par)[par].inverted() @ M; p[bone] = Pose(L.to_quaternion(), L @ h - h)
def feet(p, l=(0, 0, 0, 0), r=(0, 0, 0, 0), bend=(0, -1, 0)):
    """Ankles at their rest place plus (x, y, z), toes tipped up by the 4th number."""
    for s, o in (('l', l), ('r', r)): m.reach(p, 'leg_' + s, 'shin_' + s, m.bones['shin_' + s][1] + Vector(o[:3]), bend, last='foot_' + s, last_pose=rx(o[3]))
    return p
R0, L0 = (-.64, -.36, 1.02, -34, 48, 0), (.50, -.31, 1.17, -24, -52, 0)
def arms(p, R=R0, L=L0): hold(p, 'r', R[:3], aim(*R[3:]), 'axe_r'); hold(p, 'l', L[:3], aim(*L[3:]), 'axe_l'); return p
def hair(x1, x2=None, y=0.0, z=0.0):
    """Both braids: x swings forward (+) or back, y > 0 flings them outwards."""
    x2 = x1 if x2 is None else x2
    out = {}
    for s, k in (('_l', -1), ('_r', 1)): out['braid1' + s] = rx(x1) * ry(k * y) * ry(z); out['braid2' + s] = rx(x2) * ry(k * y * .35) * ry(z); out['braid3' + s] = rx(x2 * 1.2) * ry(k * y * .3) * ry(z)
    out['plait'] = rx(-x1 * .6 - y * .4) * ry(z); return out
def drag(t, yaw, d=.06):
    y = clamp(yaw(max(t - d, 0)) - yaw(t), -60, 60); return merge(hair(abs(y) * .2, None, abs(y) * .25, -y * .5), {'cape': ry(-y * .5) * rx(-abs(y) * .3), 'cape2': ry(-y * .5) * rx(-abs(y) * .3), 'flap_f': ry(-y * .5), 'flap_b': ry(-y * .5)})

# ---------- clips ----------
def idle(t):
    b, s = wave(t), wave(t, .25); g = flow(t, (0, 0), (.22, .9), (.45, 1), (.62, -.8), (.8, -1), (1, 0))
    p = merge({'hips': move(.045 * s, 0, -.045 + .010 * b) * ry(4 * s) * rz(4), 'spine': rx(-1 + 1.5 * b) * ry(-3 * s), 'chest': rx(2 + 2.5 * b) * ry(-3 * s), 'head': rx(4 - 2 * b) * rz(16 * g) * ry(5 * g), 'jaw': rx(-3 - 2 * b), 'brow': move(0, 0, .010 * g) * ry(3 * g), 'cape': rx(-4 + 3 * wave(t, .8)), 'cape2': rx(-3 + 5 * wave(t, .65)), 'flap_f': rx(4 + 2 * b), 'flap_b': rx(-3)},
              hair(3 * wave(t, .85), 5 * wave(t, .7), 0, 3 * wave(t, .1)))
    if .50 < t < .56 or .90 < t < .95: p['lids'] = size(1)
    feet(p, (.05, .05, 0, 0), (-.05, -.06, 0, 0)); return arms(p, (R0[0], R0[1], R0[2] + .025 * b, R0[3], R0[4] + 6 * wave(t, .9), 0), (L0[0], L0[1], L0[2] + .02 * b, L0[3], L0[4] + 4 * max(0, wave(t, .1, 2)), 0))
def gait(t, run):
    c, s, d = cos(2 * pi * t), wave(t), -cos(4 * pi * (t - .07)); a = 1.4 if run else 1; l = -cos(4 * pi * (t - .20))
    p = merge({'hips': move(.03 * s, 0, (-.135 if run else -.085) + .028 * a * d) * rx(-14 if run else -3) * ry(4 * s) * rz(-9 * a * c), 'spine': rx(-8 if run else -1) * rz(7 * a * c), 'chest': rz(11 * a * c) * ry(-3 * s) * rx(2 * d), 'head': rx((18 if run else 4) - 3 * d) * rz(-9 * a * c), 'jaw': rx(-22 if run else -4), 'brow': move(0, 0, -.012 if run else 0),
               'cape': rx((-34 if run else -9) + 6 * l) * rz(5 * s), 'cape2': rx((-10 if run else -5) + 11 * -cos(4 * pi * (t - .27))), 'flap_f': rx((16 if run else 9) + 9 * d), 'flap_b': rx((-26 if run else -10) + 6 * l)},
              hair((-30 if run else 0) + 9 * a * l, (-14 if run else 0) + 13 * a * -cos(4 * pi * (t - .27)), 10 if run else 0, 6 * s))
    m.step(p, t, LEGS, *((.86, .20, .42) if run else (.62, .11, .6)), sway=-.25)
    if run: return arms(p, (-.62, -.30 - .24 * c, 1.10 + .10 * c, -20, 40 + 24 * c, 0), (.62, -.30 + .24 * c, 1.10 - .10 * c, 20, 40 - 24 * c, 0))
    return arms(p, (-.64, -.33 - .16 * c, 1.02 + .04 * c, -30, 52 + 10 * c, 0), (.50, -.31 + .03 * c, 1.17 + .02 * d, -24, -52 + 4 * d, 0))
def chop(t):
    """Right axe down, left axe down, one step into it."""
    yaw = lambda t: flow(t, (0, 0), (.20, -34), (.34, 30), (.46, 38), (.60, -32), (.72, -36), (1, 0))
    y = yaw(t); go = ramp(t, .20, .32) * (1 - ramp(t, .78, .94)); a, b = bump(t, .22, .36, .54), bump(t, .48, .62, .92); w = bump(t, 0, .20, .33) + bump(t, .38, .48, .58)
    p = merge({'hips': move(0, .05 * bump(t, 0, .2, .32) - .20 * go, -.06 - .09 * go) * rz(y * .3), 'spine': rz(y * .35) * rx(6 * w - 12 * (a + b)), 'chest': rz(y * .5) * rx(7 * w - 14 * (a + b)), 'head': rz(-y * .8) * rx(10 * (a + b)), 'jaw': rx(-30 * bump(t, .18, .34, .8)), 'brow': move(0, 0, -.014 * (a + b + w))}, drag(t, yaw))
    feet(p, (.04, .06 + .02 * go, 0, 0), (-.03, -.40 * go, .12 * bump(t, .20, .27, .33) + .10 * bump(t, .78, .86, .94), 0))
    r = flow(t, (0, R0), (.19, (-.40, .06, 1.80, 0, -58, 0)), (.28, (-.34, -.38, 1.72, 4, 40, 0)), (.35, (-.16, -.66, 1.16, 12, 112, 0)), (.44, (-.10, -.48, 1.02, 24, 128, 0)), (.62, (-.40, -.20, 1.05, -30, 70, 0)), (.80, R0), (1, R0))
    l = flow(t, (0, L0), (.20, (.56, -.34, 1.18, -20, -30, 0)), (.44, (.40, .06, 1.80, 0, -58, 0)), (.52, (.34, -.38, 1.72, -4, 40, 0)), (.60, (.16, -.66, 1.16, -12, 112, 0)), (.69, (.10, -.48, 1.02, -24, 128, 0)), (.84, (.46, -.44, 1.18, -10, 40, 0)), (1, L0))
    arms(p, r, l)
    for n, k in (('trail_r', .26), ('trail_l', .51)):
        if k < t < k + .17: p[n] = move(0, -.22, -.1) * rz(24 if n == 'trail_r' else -24) * rx(-flow(t, (k, -75), (k + .10, 0), (k + .17, 12))) * size(ramp(t, k, k + .05) * (1 - ramp(t, k + .11, k + .17)))
    return p
def leap(t):
    cr = bump(t, 0, .17, .30); air = bump(t, .20, .42, .60); sm = ramp(t, .52, .60) * (1 - ramp(t, .72, .94)); ov = ramp(t, .16, .34) * (1 - ramp(t, .48, .58))
    z = flow(t, (0, 0), (.20, 0), (.30, .55), (.42, .82), (.50, .60), (.59, 0), (1, 0))
    p = merge({'hips': move(0, .04 * cr - .10 * sm, -.05 - .22 * cr + z - .30 * sm) * rx(-14 * cr + 14 * ov - 22 * sm), 'spine': rx(-12 * cr + 12 * ov - 18 * sm), 'chest': rx(-10 * cr + 16 * ov - 20 * sm), 'head': rx(20 * cr - 18 * ov + 34 * sm), 'jaw': rx(-34 * ramp(t, .22, .34) * (1 - ramp(t, .70, .85))), 'brow': move(0, 0, -.02 * (ov + sm)),
               'cape': rx(-52 * ramp(t, .42, .54) * (1 - ramp(t, .60, .70)) - 24 * air + 10 * sm), 'cape2': rx(-30 * air + 6 * sm), 'flap_f': rx(40 * air + 34 * sm), 'flap_b': rx(-30 * air)}, hair(20 * cr - 46 * ov - 60 * bump(t, .46, .54, .62) + 52 * sm, -30 * ov + 14 * sm, 22 * air))
    tuck = bump(t, .22, .40, .57)
    feet(p, (.06 * sm + .02, .16 * tuck + .12 * sm, z + .26 * tuck, -48 * tuck), (-.06 * sm - .02, -.10 * tuck - .16 * sm, z + .16 * tuck, -30 * tuck))
    r = flow(t, (0, R0), (.17, (-.66, .16, 1.02, -30, 10, 0)), (.34, (-.32, .08, 1.86, 10, -62, 0)), (.46, (-.28, .02, 1.88, 8, -70, 0)), (.53, (-.24, -.52, 1.66, 4, 20, 0)), (.585, (-.20, -.64, 1.36, 4, 34, 0)), (.72, (-.20, -.64, 1.36, 4, 34, 0)), (1, R0))
    l = flow(t, (0, L0), (.17, (.66, .16, 1.02, 30, 10, 0)), (.34, (.32, .08, 1.86, -10, -62, 0)), (.46, (.28, .02, 1.88, -8, -70, 0)), (.53, (.24, -.52, 1.66, -4, 20, 0)), (.585, (.20, -.64, 1.36, -4, 34, 0)), (.72, (.20, -.64, 1.36, -4, 34, 0)), (.88, (.50, -.45, 1.15, 0, 20, 0)), (1, L0))
    arms(p, r, l)
    for n in ('trail_r', 'trail_l'):
        if .47 < t < .64: p[n] = move((-.10 if n == 'trail_r' else .10), -.25, z - .25) * rx(-flow(t, (.47, -70), (.58, 0), (.64, 10))) * size(ramp(t, .47, .51) * (1 - ramp(t, .59, .64)))
    if .57 < t < .82: p['ring'] = size(flow(t, (.57, .15), (.68, .9), (.82, 1.1))) * move(0, 0, flow(t, (.57, 0), (.70, 0), (.82, -.5)))
    return p
def whirl(t):
    turn = flow(t, (0, 0), (.13, -42), (.24, 90), (.72, 1010), (.82, 1092), (.90, 1080), (1, 1080)); o = ramp(t, .11, .24) * (1 - ramp(t, .76, .92)); w = bump(t, 0, .13, .22); sp = ramp(t, .16, .26) * (1 - ramp(t, .72, .82)); e = 2 * pi * turn / 360
    p = merge({'root': rz(turn) * move(.05 * sp * cos(e), .05 * sp * sin(e), 0), 'hips': move(0, 0, -.05 - .09 * o - .05 * w) * ry(6 * sp) * rx(-5 * sp), 'spine': rx(-4 * sp) * rz(-14 * w), 'chest': rz(-18 * w + 12 * sp), 'head': rz(20 * w + 14 * sp) * rx(8 * sp), 'jaw': rx(-36 * sp), 'brow': move(0, 0, .02 * sp),
               'cape': rx(-50 * sp), 'cape2': rx(-16 * sp + 9 * sp * wave(t, 0, 7)), 'flap_f': rx(44 * sp), 'flap_b': rx(-44 * sp)}, hair(6 * sp * wave(t, 0, 6), None, 74 * sp, 0))
    k = max(0, sin(e)) * sp; j = max(0, -sin(e)) * sp
    feet(p, (.10 * o + .05 * (1 - o) * 0, .03, .07 * k, -18 * k), (-.10 * o, -.03, .07 * j, -18 * j))
    r = flow(t, (0, R0), (.13, (-.62, .10, 1.30, -110, 70, 90)), (.24, (-.96, -.02, 1.30, -92, 92, 90)), (.74, (-.96, -.02, 1.24, -92, 88, 90)), (.86, (-.60, -.50, 1.12, -20, 70, 40)), (1, R0))
    l = flow(t, (0, L0), (.13, (.24, -.52, 1.25, -40, 80, 90)), (.24, (.96, -.02, 1.24, 92, 88, 90)), (.74, (.96, -.02, 1.30, 92, 92, 90)), (.86, (.66, -.20, 1.12, 60, 40, 40)), (1, L0))
    arms(p, r, l)
    if sp > 0: p['gust'] = rz(turn * .6) * size(sp * (1 + .06 * wave(t, 0, 5)))
    return p
def hit(t):
    k = flow(t, (0, 0), (.22, 1), (.5, .3), (1, 0)); j = flow(t, (0, 0), (.34, 1), (.68, .15), (1, 0))
    p = merge({'hips': move(0, .09 * k, -.045 - .05 * k) * rx(6 * k), 'spine': rx(8 * k) * rz(8 * k), 'chest': rx(10 * k) * rz(16 * k), 'head': rx(14 * j) * rz(-24 * j) * ry(12 * j), 'jaw': rx(-22 * k), 'cape': rx(16 * k), 'cape2': rx(18 * j), 'flap_f': rx(18 * j)}, hair(34 * j, 24 * j, 12 * j))
    if .1 < t < .5: p['lids'] = size(1)
    feet(p, (.05 * k, .12 * k, .05 * bump(t, 0, .12, .25), 0), (0, 0, 0, 0)); return arms(p, lerp3(R0, (-.74, -.30, 1.32, -70, 30, 0), k), lerp3(L0, (.74, -.34, 1.30, 40, 20, 0), k))
def death(t):
    s = bump(t, 0, .12, .30); kn = flow(t, (0, 0), (.12, 0), (.34, 1), (1, 1)); sw = wave(t, 0, 3) * bump(t, .22, .36, .50)
    a = merge({'hips': move(.03 * sw, .10 * s + .02 * kn, -.05 - .42 * kn) * rx(9 * s) * ry(6 * sw), 'spine': rx(12 * s - 4 * kn), 'chest': rx(12 * s - 8 * kn) * ry(6 * sw), 'head': rx(20 * s + 6 * kn) * ry(12 * sw) * rz(20 * s), 'jaw': rx(-26 * s - 10 * kn), 'cape': rx(-10 * kn), 'flap_f': rx(40 * kn), 'flap_b': rx(-46 * kn)}, hair(30 * s, 20 * s, 0, 8 * sw))
    feet(a, (0, .36 * kn, .02 * kn, -72 * kn), (0, .36 * kn, .02 * kn, -72 * kn))
    arms(a, lerp3(R0, (-.62, -.30, .80, -60, 100, 0), kn), lerp3(L0, (.62, -.28, .82, 60, 100, 0), kn))
    b = merge({'root': rx(-86) * move(0, .72, .32), 'spine': rz(6), 'chest': rx(5) * ry(4), 'head': rx(26) * rz(26), 'jaw': rx(-14), 'leg_l': ry(-14) * rx(4), 'leg_r': ry(10) * rx(-4), 'shin_l': rx(-6), 'shin_r': rx(-10), 'foot_l': rx(-60), 'foot_r': rx(-60), 'cape': rx(8) * ry(6), 'cape2': rx(12), 'flap_b': rx(6), 'flap_f': rx(-2)}, hair(-32, 0, 34))
    hold(b, 'l', (.62, -.16, 1.86), aim(30, 10)); hold(b, 'r', (-.80, -.14, 1.20), aim(-10, 170))
    k = ramp(t, .42, .62) ** 1.7; p = blend(a, b, k); u = bump(t, .60, .66, .74); p['root'] = p['root'] * move(0, 0, .035 * u) * rx(3 * u)
    d = ramp(t, .16, .36) ** 1.5
    if d > 0: pin(p, 'axe_r', (-.98, -.30, .05), aim(-40, 90, 90), d); pin(p, 'axe_l', (.95, -.62, .05), aim(64, 90, 90), ramp(t, .24, .42) ** 1.5)
    if t > .30: p['lids'] = size(1)
    return p
def sleep(t):
    """Flat on her back, mouth open, one axe hugged like a doll."""
    b = wave(t); i = .5 + .5 * b
    p = merge({'root': rx(86) * move(0, -.92, .33), 'spine': rx(1 + 2 * b), 'chest': rx(-3 + 3 * b), 'head': rx(-20 + 3 * wave(t, -.06)) * rz(14), 'jaw': rx(-10 - 22 * i), 'lids': size(1), 'brow': move(0, 0, .01), 'cape': rx(10) * ry(-8), 'cape2': rx(12) * ry(-14), 'flap_f': rx(-4), 'plait': rx(35)}, hair(-24, -8, 62))
    feet(p, (.10, -.75 - .04, .03, 74), (-.06, -.36, -.02, 6), bend=(-.15, -.3, 1)); hold(p, 'l', (.10, -.40, 1.10), aim(0, 0, 90) * ry(24), 'axe_l'); hold(p, 'r', (-.90, .06, 1.52), aim(-90, 60)); pin(p, 'axe_r', (-.98, .55, .05), aim(150, 90, 90))
    return p
def eat(t):
    """Left axe parked in the floor, a whole joint of meat in the fist: bite, tear, chew."""
    r = flow(t, (0, 0), (.12, .2), (.28, 1), (.40, 1), (.62, 0), (1, 0)); bt = bump(t, .22, .30, .38); tr = bump(t, .36, .44, .58); c = bump(t, .44, .60, .98) * wave(t, 0, 7)
    p = merge({'hips': move(0, 0, -.045) * rz(4), 'spine': rx(-2 * r), 'chest': rz(6 * r) * rx(5 * tr), 'head': rx(4 - 12 * bt + 14 * tr + 3 * c) * rz(-6 * r - 26 * tr), 'jaw': rx(-34 * bt - 8 * abs(c) - 2), 'brow': move(0, 0, -.012 * tr + .008 * c), 'cape': rx(-4), 'flap_f': rx(4)}, hair(10 * tr + 3 * c, 14 * bump(t, .40, .50, .7), 0, 10 * tr))
    feet(p, (.05, .05, 0, 0), (-.05, -.06, 0, 0)); hold(p, 'r', R0[:3], aim(*R0[3:]), 'axe_r'); C = m.deltas(p, 'chest')['chest']
    mouth = m.point(p, 'head', (.24, -.43, 1.55)); hold(p, 'l', C.inverted() @ (C @ Vector((.44, -.60, 1.24 + .02 * wave(t, 0, 2)))).lerp(mouth, r), blend({0: aim(-20, 25)}, {0: aim(0, 28) * ry(-48)}, r)[0]); pin(p, 'axe_l', (.72, -.42, .86), aim(24, 176)); p['meat'] = size(1); return p
def work(t):
    """Cuts a door to firewood: left, right, left, right."""
    yaw = lambda t: 34 * wave(t, .02); y = yaw(t)
    def one(u):      # one arm: hits at u = .5
        k = flow(u, (0, .55), (.28, 1), (.50, 0), (.60, .04), (1, .55)); return k
    kr, kl = one(t), one((t + .5) % 1); h = bump(t, .44, .50, .62); g = bump((t + .5) % 1, .44, .50, .62)
    p = merge({'hips': move(0, -.06, -.12 - .02 * (h + g)) * rz(y * .3) * rx(-5), 'spine': rz(y * .4) * rx(-7), 'chest': rz(y * .6) * rx(-6 - 5 * (h + g)), 'head': rz(-y * 1.1) * rx(8), 'jaw': rx(-10 - 12 * (h + g)), 'brow': move(0, 0, -.012), 'cape': rx(-10) * ry(8 * wave(t, .3)), 'cape2': ry(12 * wave(t, .2)), 'flap_f': rx(12)}, hair(12 * wave(t, .1, 2), 12 * wave(t, 0, 2), 0, 14 * wave(t, .3)))
    feet(p, (.06, .14, 0, 0), (-.05, -.24, 0, 0))
    low, top = (-.10, -.60, 1.24, 10, 82, 30), (-.52, -.02, 1.76, -30, -42, 0); r = lerp3(low, top, kr); l = lerp3(low, top, kl); arms(p, r, (-l[0], l[1], l[2], -l[3], l[4], -l[5]))
    if h > 0: p['chips'] = size(1.3 * h) * move(0, -.25, .02 - .2 * ramp(t, .5, .62))
    if g > 0: p['chips'] = size(1.3 * g) * move(0, -.25, .10 - .2 * ramp((t + .5) % 1, .5, .62)) * ry(60)
    return p
def carried(t):
    s, k = wave(t), wave(t, 0, 2); q = ry(12 * s) * rx(6 * wave(t, .25)); P = Vector((0, .1, 1.6))
    p = merge({'root': Pose(q.q, P - q.q @ P) * move(0, 0, .42), 'hips': rz(14 * s) * rx(8), 'spine': rx(-8), 'head': rx(10 + 5 * k) * rz(-20 * s), 'jaw': rx(-20 - 14 * k), 'brow': move(0, 0, -.015), 'leg_l': rx(8 + 38 * k), 'leg_r': rx(8 - 38 * k), 'shin_l': rx(-34 + 30 * wave(t, .15, 2)), 'shin_r': rx(-34 - 30 * wave(t, .15, 2)), 'foot_l': rx(-30), 'foot_r': rx(-30),
               'cape': rx(-6 + 8 * k), 'cape2': rx(10 * wave(t, .85, 2)), 'flap_f': rx(16 + 14 * k), 'flap_b': rx(-14)}, hair(8 * wave(t, .8, 2), 16 * wave(t, .7, 2), 6, -12 * wave(t, -.1)))
    return arms(p, (-.62, -.34, 1.50 + .20 * k, -30, 40 + 40 * k, 0), (.62, -.34, 1.50 - .20 * k, 30, 40 - 40 * k, 0))
def cheer(t):
    """Kicks up her heels and bangs the axes together over her head."""
    s = wave(t); j = abs(s); a, b = max(0, s), max(0, -s); cl = 1 - abs(wave(t, .25)) ** .8; tw = -cos(2 * pi * t)
    p = merge({'hips': move(.05 * s * -1, 0, -.06 + .10 * j) * ry(-7 * s) * rz(10 * s), 'spine': ry(6 * s) * rx(3), 'chest': ry(6 * s) * rx(6), 'head': rx(12 - 4 * j) * ry(-14 * s), 'jaw': rx(-26 - 8 * j), 'brow': move(0, 0, .02), 'cape': rx(-14 * j) * ry(10 * tw), 'cape2': ry(16 * tw), 'flap_f': rx(10 + 26 * j) * ry(10 * tw), 'flap_b': rx(-20 * j)}, hair(4, 18 * wave(t, .4, 2), 24 * j, 16 * tw))
    feet(p, (.12 * a, -.34 * a, .06 * j + .34 * a, 35 * a), (-.12 * b, -.34 * b, .06 * j + .34 * b, 35 * b)); x = .20 + .34 * (1 - cl)
    hold(p, 'r', (-x, -.20, 1.90 + .04 * j), ry(26 - 34 * (1 - cl)) * rx(-8) * rz(20), 'axe_r'); hold(p, 'l', (x, -.20, 1.90 + .04 * j), ry(-26 + 34 * (1 - cl)) * rx(-8) * rz(-20), 'axe_l'); return p
def spawn(t):
    """Kicks through a door: boot first, splinters, then a roar with both axes wide."""
    y = flow(t, (0, 1.5), (.22, .55), (.34, .10), (.46, 0), (1, 0)); z = flow(t, (0, .05), (.10, .32), (.22, .30), (.33, 0), (1, 0)); kick = bump(t, .02, .16, .36); r = bump(t, .46, .62, .92); c = bump(t, .30, .40, .56)
    p = merge({'hips': move(0, 0, -.05 - .16 * c) * rx(20 * kick - 8 * c + 4 * r), 'root': move(0, y, z), 'spine': rx(8 * kick - 8 * c + 8 * r), 'chest': rx(8 * kick - 8 * c + 10 * r) * ry(4 * wave(t, 0, 10) * r), 'head': rx(-22 * kick + 8 * c + 12 * r) * rz(6 * wave(t, 0, 11) * r), 'jaw': rx(-26 * kick - 36 * r), 'brow': move(0, 0, -.02 * (kick + r)),
               'cape': rx(-50 * kick - 20 * c + 6 * r), 'cape2': rx(-24 * kick), 'flap_f': rx(50 * kick + 10 * c), 'flap_b': rx(-26 * kick)}, hair(-44 * kick + 26 * c - 14 * r, -20 * kick + 20 * c, 14 * (kick + r)))
    air = 1 - ramp(t, .26, .33); st = 1 - ramp(t, .74, .90)
    feet(p, (.06 * r, y + .22 * kick * air + .10 * c, z + .10 * kick, -40 * kick), (-.06 * r, y - .78 * kick - .14 * st * (1 - kick) * ramp(t, .2, .36), z + .62 * kick + .05 * bump(t, .74, .82, .90), 82 * kick))
    arms(p, flow(t, (0, (-.60, .05, 1.35, -60, 20, 0)), (.18, (-.74, .10, 1.42, -80, 40, 0)), (.38, (-.52, -.50, 1.10, -10, 75, 0)), (.60, (-.84, -.12, 1.70, -80, 18, 0)), (.80, (-.80, -.16, 1.60, -80, 22, 0)), (1, R0)), flow(t, (0, (.60, .05, 1.35, 60, 20, 0)), (.18, (.74, .10, 1.42, 80, 40, 0)), (.38, (.52, -.50, 1.10, 10, 75, 0)), (.60, (.84, -.12, 1.70, 80, 18, 0)), (.80, (.80, -.16, 1.60, 80, 22, 0)), (1, L0)))
    if .12 < t < .50: p['chips'] = move(0, .55, flow(t, (.12, .15), (.24, .25), (.50, -1.1))) * size(3.2 * ramp(t, .12, .24) * (1 - ramp(t, .42, .50)))
    return p

m.clip('idle', 3.2, idle)
m.clip('walk', .86, lambda t: gait(t, 0), speed=.62 / (.6 * .86)); m.clip('run', .52, lambda t: gait(t, 1), speed=.86 / (.42 * .52))
m.clip('attack_a', 1.2, chop); m.clip('attack_b', 1.4, leap); m.clip('special', 2.2, whirl)
m.clip('hit', .5, hit); m.clip('death', 1.8, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 2.0, eat); m.clip('work', 1.0, work)
m.clip('carried', 1.1, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.8, spawn)
m.attack('attack_a', 'Double chop', 'melee', [.42, .72], 1.7, '#bfeaff', about='Right axe, then left axe, one step forward.')
m.attack('attack_b', 'Thunder leap', 'leap', .82, 5, '#a5e6ff', radius=1.2, effect='stun', bone='ring', at=(0, -.75, 0), about='Jumps on her target with both axes. Also the fast way through a door.')
m.attack('special', 'Whirlwind', 'area', [.60, .90, 1.20, 1.50], 1.9, '#8fe0ff', radius=1.9, bone='gust', at=(0, 0, .9), about='Three full turns with both axes out; hits everything around her.')
def check():
    """--check: hands that miss their grip, and the lowest body point of each clip."""
    vis = [(v, w) for v, w in zip(m.v, m.w) if not set(w) & m.hidden]
    for c in m.clips:
        worst, low = {'l': (0, 0), 'r': (0, 0)}, (9, 0, '')
        for i in range(25):
            MISS.clear(); d = m.deltas(m.clips[c][1](i / 24))
            for s, x in MISS.items(): worst[s] = max(worst[s], (round(x, 2), i / 24))
            for v, w in vis[::2]:
                b = max(w, key=w.get); z = (d[b] @ v).z
                if z < low[0]: low = (z, i / 24, b)
        print(f'FORGE check {c}: hands miss l {worst["l"][0]} at {worst["l"][1]:.2f}, r {worst["r"][0]} at {worst["r"][1]:.2f}; lowest {low[0]:.2f} {low[2]} at {low[1]:.2f}')
if '--check' in sys.argv:
    check(); n = {}
    for w in [m.w[f[0]] for f in m.f for _ in f[2:]]: b = max(w, key=w.get); n[b] = n.get(b, 0) + 1
    print('FORGE check triangles', sorted(n.items(), key=lambda x: -x[1]))
m.done()
