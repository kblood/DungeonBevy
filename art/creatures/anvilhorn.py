"""Anvilhorn: the smith and siege hand. A hunched ram giant who carries his own anvil on his back and embers on his hip."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

HIDE, DARK, FACE, RUST, RUST2 = '#75506f', '#43303f', '#a98387', '#b5491f', '#8a3218'
HORN, HORN2, LEATHER, LEATHER2 = '#ead9ac', '#b89a68', '#a8692f', '#5f3a1e'
IRON, IRON2, BRASS, WOOD, HOT = '#5d6472', '#8b93a0', '#d9a441', '#6b4526', '#ff7a1c'
m = Model('anvilhorn', 'Anvilhorn', height=2.5, side='dungeon', about='Smith of the forge. Hits like a falling gate, and drops his own anvil on what is left.')
Z = Vector((0, 0, 1)); OFF = .14

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hips', (0, .08, 1.0), (0, .06, 1.2), 'root')
m.bone('spine', (0, .06, 1.2), (0, .02, 1.5), 'hips')
m.bone('chest', (0, .02, 1.5), (0, -.08, 1.85), 'spine')
m.bone('head', (0, -.25, 1.88), (0, -.55, 1.95), 'chest')
m.bone('jaw', (0, -.44, 1.74), (0, -.78, 1.62), 'head')
m.bone('beard', (0, -.66, 1.58), (0, -.70, 1.34), 'jaw')
m.bone('beard2', (0, -.70, 1.34), (0, -.70, 1.08), 'beard')
m.bone('brow', (0, -.52, 2.06), (0, -.62, 2.06), 'head')
m.bone('lids', (0, -.50, 1.99), (0, -.6, 1.99), 'head', hidden=True)
m.bones_lr('ear', (.22, -.36, 1.84), (.46, -.34, 1.74), 'head')
m.bones_lr('arm', (.52, .0, 1.68), (.80, .14, 1.22), 'chest')
m.bones_lr('fore', (.80, .14, 1.22), (.86, -.18, .90), 'arm')
m.bones_lr('hand', (.86, -.18, .90), (.86, -.32, .90), 'fore')
m.bones_lr('leg', (.25, .08, .98), (.33, -.14, .60), 'hips')
m.bones_lr('shin', (.33, -.14, .60), (.33, .20, .30), 'leg')
m.bones_lr('foot', (.33, .20, .30), (.33, -.06, .02), 'shin')
m.bone('apron', (0, -.42, 1.02), (0, -.45, .72), 'hips')
m.bone('apron2', (0, -.45, .72), (0, -.45, .40), 'apron')
m.bone('tail', (0, .40, 1.08), (0, .62, .96), 'hips')
m.bone('bucket', (.53, .02, 1.0), (.53, .02, .75), 'hips')
m.bone('anvil', (0, .62, 1.25), (0, .62, 1.75), 'chest')
m.bone('hammer', (-.86, -.32, .90), (-.86, -.32, 1.4), 'hand_r')
m.bone('iron', (.86, -.32, .90), (.86, -.32, 1.3), 'hand_l', hidden=True)
m.bone('coal', (.86, -.36, .98), (.86, -.36, 1.1), 'hand_l', hidden=True)
m.bone('sparks', (0, -1.0, .56), (0, -1.0, .8), 'root', hidden=True)
m.bone('ring', (0, -1.0, 0), (0, -1.0, .3), 'root', hidden=True)
m.bone('trail', (0, 0, 1.15), (0, 0, 1.4), 'root', hidden=True)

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
m.tube([(0, .10, .84), (0, .06, 1.05), (0, .02, 1.3), (0, -.0, 1.55), (0, -.02, 1.78), (0, -.12, 1.95)], [(.30, .27), (.42, .36), (.48, .42), (.58, .42), (.50, .36), (.24, .22)], HIDE, ['hips', 'spine', 'chest'], seg=10)
m.lathe('hips', (0, .05, .98), [(.44, 0), (.485, .03), (.485, .11), (.44, .14)], LEATHER2, seg=12, squash=.93)
for i in range(9):                                                                                       # mane, two layers
    a = 2 * pi * i / 9; c, s = cos(a), sin(a); r = .14 + .03 * (i % 2)
    m.spike('chest', (.34 * c, -.02 + .26 * s, 1.86), (.64 * c, .0 + .50 * s, 1.62 - .05 * (i % 3)), r, RUST2, seg=4)
    a += .35; c, s = cos(a), sin(a)
    m.spike('chest', (.22 * c, -.04 + .18 * s, 1.98), (.50 * c, -.02 + .42 * s, 1.84 + .04 * (i % 2)), r, RUST, seg=4)
m.ball('chest', (0, .04, 1.92), (.30, .26, .15), RUST, seg=8, rings=4, jitter=.02)
# ---- head
m.tube([(0, -.18, 1.98), (0, -.38, 1.99), (0, -.56, 1.90), (0, -.72, 1.79), (0, -.84, 1.71), (0, -.90, 1.68)], [.20, (.24, .24), (.20, .20), (.15, .14), (.14, .11), (.08, .06)], HIDE, 'head', seg=8)
m.ball('head', (0, -.83, 1.72), (.155, .12, .115), FACE, seg=8, rings=5)
m.ball('head', (.065, -.935, 1.745), (.03, .02, .025), '#1c1016', seg=6, rings=4, mirror=True)
m.tube([(.055 * cos(a), -.945 - .02 * (1 - sin(a)), 1.665 + .06 * sin(a)) for a in [2 * pi * i / 9 for i in range(10)]], .014, BRASS, 'head', seg=4, metal=True)
block('head', (0, -.44, 2.20), (.24, .26, .08), IRON, rot=rx(-22), metal=True, bevel=.4)                    # iron brow plate, worn by hammering
block('head', (0, -.55, 2.135), (.13, .10, .10), IRON2, rot=rx(-30), metal=True, bevel=.4)
m.ball('head', (.165, -.545, 1.985), (.076, .068, .076), '#ffc23a', seg=7, rings=5, glow=3, mirror=True)
m.ball('head', (.185, -.608, 1.985), (.026, .016, .046), '#24090a', seg=6, rings=4, mirror=True)
block('brow', (.165, -.575, 2.075), (.21, .14, .07), DARK, rot=ry(-22), mirror=True)
m.ball('lids', (.167, -.55, 1.985), (.086, .082, .084), HIDE, seg=7, rings=4, mirror=True)
m.tube([(0, -.44, 1.76), (0, -.60, 1.66), (0, -.74, 1.62), (0, -.82, 1.62)], [.12, (.125, .07), (.12, .06), (.07, .035)], DARK, 'jaw', seg=6)
m.spike('jaw', (.095, -.74, 1.63), (.135, -.82, 1.80), .032, HORN, seg=5, mirror=True)
m.tube([(0, -.62, 1.62), (0, -.70, 1.47), (0, -.72, 1.32), (0, -.71, 1.18), (0, -.69, 1.02)], [.09, .125, .085, .095, .01], RUST, ['beard', 'beard2'], seg=7, jitter=.012)
m.lathe('beard2', (0, -.72, 1.26), [(.085, 0), (.095, .02), (.095, .05), (.085, .07)], BRASS, seg=8, metal=True)
m.tube([(.20, -.36, 1.86), (.34, -.36, 1.82), (.50, -.34, 1.70)], [(.05, .03), (.085, .035), (.012, .01)], HIDE, 'ear_l', seg=6, mirror=True)
# horns: a wide curl on each side, the tip still hot from being used as a poker
def curl(k):
    a = math.radians(50 + 415 * k); r = .37 - .17 * k; return (.165 + .64 * k ** .8, -.34 - r * cos(a), 2.05 + r * sin(a))
N = 14; pts = [curl(i / N) for i in range(N + 1)]; rad = [(.155 * (1 - .78 * i / N)) * (1 if i % 2 else .87) for i in range(N + 1)]
m.tube(pts[:N - 2], rad[:N - 2], HORN2, 'head', seg=6, color2=HORN, mirror=True)
m.tube(pts[N - 3:], [r * f for r, f in zip(rad[N - 3:], (1.03, 1.05, .9, .1))], HOT, 'head', seg=6, glow=2.6, mirror=True)
# ---- arms and hands
m.tube([(.44, .0, 1.72), (.58, .03, 1.58), (.70, .09, 1.40), (.80, .14, 1.22), (.835, .0, 1.08), (.86, -.16, .92)], [.20, .215, .185, .155, .185, .125], HIDE, ['arm_l', 'fore_l'], seg=7, mirror=True)
for k, s, c, c2 in ((1, 'l', LEATHER, LEATHER2), (-1, 'r', HIDE, FACE)):
    h = 'hand_' + s; x = .86 * k
    block(h, (x, -.29, .90), (.21, .20, .25), c, bevel=.35)
    for i in range(4): m.ball(h, (x - .015 * k, -.405, .81 + i * .062), (.105, .055, .036), c, seg=5, rings=3)
    m.ball(h, (x - .10 * k, -.33, 1.02), (.05, .10, .045), c2 if k > 0 else c, seg=6, rings=4)
m.tube([(.815, .06, 1.14), (.83, -.02, 1.06), (.855, -.17, .91)], [.225, .195, .15], LEATHER, 'fore_l', seg=8)      # left: long glove
m.tube([(.808, .08, 1.16), (.82, .04, 1.12)], [.24, .23], LEATHER2, 'fore_l', seg=8)
m.tube([(-.822, .05, 1.13), (-.835, -.02, 1.06), (-.855, -.14, .94)], [.205, .215, .165], IRON, 'fore_r', seg=8, metal=True)  # right: iron cuff
m.tube([(-.826, .03, 1.11), (-.832, .0, 1.08)], [.225, .225], BRASS, 'fore_r', seg=8, metal=True)
m.ball('arm_r', (-.60, .02, 1.70), (.27, .25, .17), IRON, seg=8, rings=4, rot=ry(-28), metal=True)                  # shoulder iron on one side
m.ball('arm_r', (-.70, .02, 1.60), (.25, .23, .15), IRON2, seg=8, rings=4, rot=ry(-40), metal=True)
m.spike('arm_r', (-.70, .0, 1.80), (-.86, .0, 2.04), .075, HORN2, seg=6)
# ---- legs
m.tube([(.24, .09, 1.02), (.30, -.02, .82), (.33, -.14, .60), (.33, .04, .44), (.33, .20, .29)], [.235, .245, .175, .13, .085], DARK, ['leg_l', 'shin_l'], seg=7, mirror=True, jitter=.012)
m.tube([(.33, .20, .33), (.33, .12, .20), (.33, .03, .12)], [.095, .085, .11], DARK, 'foot_l', seg=7, mirror=True)
for i in range(4):
    a = 2 * pi * i / 4 + .78; m.spike('foot_l', (.33 + .06 * cos(a), .06 + .06 * sin(a), .22), (.33 + .17 * cos(a), .03 + .17 * sin(a), .07), .06, RUST, seg=4, mirror=True)
for dx in (-.068, .068): block('foot_l', (.33 + dx, -.05, .065), (.125, .30, .13), '#2b2229', taper=.72, mirror=True)
m.tube([(0, .38, 1.10), (0, .52, 1.08), (0, .66, .98)], [.09, .10, .01], RUST, 'tail', seg=6)
# ---- apron, straps, ember bucket, tongs
def aw(x, y, z):
    if z > 1.5: return {'chest': 1}
    if z > 1.32: return {'chest': .4, 'spine': .6}
    if z > 1.1: return {'spine': .6, 'hips': .4}
    if z > .95: return {'hips': 1}
    return {'apron': 1} if z > .66 else {'apron2': 1}
panel([(1.66, .21, -.50, -.42), (1.45, .29, -.49, -.39), (1.22, .42, -.475, -.25), (1.03, .46, -.47, -.18), (.82, .43, -.48, -.24), (.64, .39, -.48, -.29), (.50, .34, -.475, -.33)], 6, aw, LEATHER, hem=(.05, -.03, .02, -.05, .0, -.02, .07))
block('apron', (.14, -.505, .80), (.20, .04, .18), LEATHER2, rot=ry(8)); block('hips', (0, -.51, 1.04), (.20, .06, .16), BRASS, metal=True, bevel=.4)
for x, z, r in ((-.16, .66, .034), (-.07, .60, .024), (.20, .60, .028), (-.24, .76, .02)): m.ball('apron2' if z < .66 else 'apron', (x, -.485, z), (r, .02, r), HOT, seg=6, rings=4, glow=2.2)
m.tube([(.19, -.50, 1.63), (.27, -.36, 1.82), (.28, .0, 1.96), (.26, .38, 1.72), (.2, .46, 1.45)], (.035), LEATHER2, 'chest', seg=4, mirror=True)
m.lathe('bucket', (.57, .02, .72), [(.095, 0), (.135, .20), (.15, .20), (.15, .225), (.12, .225)], IRON, seg=7, metal=True)
m.ball('bucket', (.57, .02, .94), (.12, .12, .06), HOT, seg=7, rings=4, glow=3.2, jitter=.012)
m.tube([(.57, -.13, .93), (.55, -.08, 1.03), (.53, .02, 1.07), (.55, .12, 1.03), (.57, .17, .93)], .014, IRON2, 'bucket', seg=4, metal=True)
m.tube([(-.47, .14, 1.10), (-.56, .17, .80), (-.55, .10, .56)], .02, IRON2, 'hips', seg=5, metal=True); m.tube([(-.49, .06, 1.10), (-.56, .06, .80), (-.55, .16, .56)], .02, IRON2, 'hips', seg=4, metal=True)
# ---- the anvil
block('anvil', (0, .62, 1.31), (.58, .36, .12), IRON, metal=True, taper=.86); block('anvil', (0, .62, 1.44), (.30, .25, .20), IRON, metal=True, bevel=.1)
block('anvil', (-.06, .62, 1.62), (.66, .34, .20), IRON, metal=True, color2=IRON2); m.tube([(.24, .62, 1.62), (.40, .62, 1.64), (.60, .62, 1.69)], [(.10, .155), (.085, .12), (.012, .012)], IRON2, 'anvil', seg=8, metal=True)
block('anvil', (-.06, .62, 1.725), (.60, .29, .02), '#b9c0c9', metal=True)
block('anvil', (-.02, .435, 1.62), (.10, .03, .10), BRASS, metal=True, rot=ry(45))
# ---- the hammer
X, Y = -.86, -.32
m.tube([(X, Y, .40), (X, Y, 1.2), (X, Y, 2.0)], [.042, .038, .045], WOOD, 'hammer', seg=6)
m.tube([(X, Y, .74), (X, Y, 1.06)], .052, LEATHER2, 'hammer', seg=6); m.ball('hammer', (X, Y, .40), .07, BRASS, seg=6, rings=4, metal=True)
block('hammer', (X, Y - .10, 1.87), (.33, .36, .35), IRON, metal=True, bevel=.25); block('hammer', (X, Y - .31, 1.87), (.39, .13, .41), IRON2, metal=True, bevel=.3)
block('hammer', (X, Y - .385, 1.87), (.29, .04, .31), HOT, glow=2.8)
m.tube([(X, Y + .06, 1.87), (X, Y + .22, 1.88), (X, Y + .42, 1.93)], [.15, .10, .012], IRON, 'hammer', seg=6, metal=True); m.lathe('hammer', (X, Y, 2.03), [(.07, 0), (.08, .02), (.03, .06)], BRASS, seg=6, metal=True)
# ---- effect props
m.tube([(.86, -.32, .84), (.86, -.32, 1.00), (.86, -.32, 1.48)], [.04, .065, .075], HOT, 'iron', seg=5, glow=4); block('iron', (.86, -.32, 1.46), (.26, .19, .23), '#ffb24a', glow=5)
m.ball('coal', (.86, -.38, 1.0), .085, HOT, seg=6, rings=4, glow=4, jitter=.015)
for i in range(4):
    a = i * 2.4; r = .22 + .035 * i; h = .10 + .07 * (i * 5 % 7); p = Vector((r * cos(a), -1.0 + r * sin(a), .54 + h)); d = Vector((cos(a), sin(a), .9)) * .10
    m.spike('sparks', p - d * .5, p + d, .022, '#ffd060', seg=4, glow=5)
hoop('ring', (0, -1.0, 0), 1.75, .16, .16, '#ff8a2a', glow=3, seg=14)
for i in range(6):
    a = 2 * pi * i / 6; r = 1.42 + .12 * (i % 2); m.spike('ring', (r * cos(a), -1.0 + r * sin(a), -.05), ((r + .22) * cos(a), -1.0 + (r + .22) * sin(a), .34 + .16 * (i % 3)), .13, '#4d3f48', seg=4)
crescent('trail', (0, 0, 1.15), 1.62, 2.02, -120, 0, '#ff9a3c', 2.6)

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

R0, L0 = (-.80, -.44, 1.02, -38, 38, 0), (.84, -.36, .96, 10, 25, 0)
LOW = (-.86, -.32, .56)
def arms(p, R=R0, L=L0, two=0.0):
    hold(p, 'r', R[:3], aim(*R[3:]), 'hammer')
    if two > 0:
        D = m.deltas(p, 'hammer'); g = D['hammer'] @ Vector(LOW); q = D['hammer'].to_quaternion(); C = D['chest']
        hold(p, 'l', (C @ Vector(L[:3])).lerp(g, two), Pose((C.to_quaternion() @ aim(*L[3:]).q).slerp(q, two)), frame=None)
    else: hold(p, 'l', L[:3], aim(*L[3:]))
    return p
def soft(t, a=1.0, n=1):
    """Loose parts, for loops."""
    return {'ear_l': ry(9 * a * wave(t, .1, n)), 'ear_r': ry(-9 * a * wave(t, .2, n)), 'beard': rx(5 * a * wave(t, .85, n)), 'beard2': rx(8 * a * wave(t, .7, n)), 'tail': rz(16 * a * wave(t, 0, 2 * n)),
            'bucket': rx(6 * a * wave(t, .8, n)) * ry(-4 * a), 'apron': rx(3 * a * wave(t, .9, n)), 'apron2': rx(5 * a * wave(t, .75, n))}
def drag(t, yaw, d=.07):
    """Loose parts trail behind the turning body (yaw: function of time), for attacks."""
    y = clamp(yaw(max(t - d, 0)) - yaw(t), -60, 60)
    return {'beard': rz(y * .5) * ry(-y * .5), 'beard2': ry(-y * .7), 'ear_l': rz(y * .6), 'ear_r': rz(y * .6), 'bucket': ry(-abs(y) * .5) * rx(-y * .4), 'apron': rx(abs(y) * .15) * ry(-y * .25), 'apron2': ry(-y * .3), 'tail': rz(y)}

# ---------- clips ----------
def idle(t):
    b, s = wave(t), wave(t, .2)
    p = merge({'hips': move(.055 * s, 0, -.04 + .02 * b) * ry(2.5 * s), 'spine': rx(-3 + 2 * b), 'chest': rx(3 * b) * rz(4 * s) * ry(-3 * s), 'head': rx(5 - 3 * b) * rz(14 * flow(t, (0, 0), (.25, 1), (.5, 0), (.75, -.7), (1, 0))),
               'jaw': rx(-4 - 4 * b), 'brow': move(0, 0, -.008 * (1 + b))}, soft(t))
    if .55 < t < .62: p['lids'] = size(1)
    feet(p); r = list(R0); r[2] += .04 * b; r[4] += 7 * wave(t, .9); return arms(p, r, (L0[0], L0[1], L0[2] + .02 * b) + L0[3:])
def gait(t, run):
    c, s, d = cos(2 * pi * t), wave(t), -cos(4 * pi * (t - .07)); a = 1.35 if run else 1
    p = merge({'hips': move(.05 * s, 0, (-.13 if run else -.08) + .045 * a * d) * rx(-13 if run else -4) * ry(4 * s) * rz(-8 * a * c), 'spine': rx(-7 if run else -2) * rz(6 * a * c), 'chest': rz(10 * a * c) * ry(-3 * s) * rx(3 * d),
               'head': rx((15 if run else 5) - 4 * d) * rz(-7 * a * c), 'jaw': rx(-16 if run else -5), 'beard': rx((-16 if run else 0) + 9 * -cos(4 * pi * (t - .2))), 'beard2': rx(12 * -cos(4 * pi * (t - .28))),
               'ear_l': ry(14 * a * d), 'ear_r': ry(-14 * a * d), 'tail': rz(22 * s), 'bucket': rx(12 * a * c) * ry(-7 * a), 'anvil': move(0, 0, -.018 * a * cos(4 * pi * (t - .17))) * ry(3 * s),
               'apron': rx((10 if run else 7) + (22 if run else 13) * abs(c)) * rz(4 * s), 'apron2': rx(-8 - 10 * wave(t, .1, 2))})
    m.step(p, t, LEGS, *((.95, .24, .45) if run else (.72, .15, .62)), sway=-.12)
    return arms(p, (-.74, -.50 - .10 * c, 1.14 + .03 * d, -30, 46 + 8 * c, 0) if run else (-.80, -.44 - .13 * c, 1.04 + .03 * d, -36, 42 + 6 * c, 0), (.80, -.36 + .26 * a * c, .98 + (.12 if run else .03) * (1 - c), 5, 20 - 30 * c, 0))
def swing(t):
    yaw = lambda t: flow(t, (0, 0), (.30, -46), (.35, -48), (.47, 30), (.60, 46), (1, 0))
    y = yaw(t); w = bump(t, 0, .33, .46); f = bump(t, .36, .52, .95); go = ramp(t, .30, .42) * (1 - ramp(t, .74, .92))
    p = merge({'hips': move(-.10 * w + .05 * f, .05 * w - .16 * f, -.05 - .06 * w - .12 * f) * rz(y * .32), 'spine': rz(y * .34) * rx(5 * w - 10 * f), 'chest': rz(y * .42) * rx(5 * w - 10 * f) * ry(8 * w), 'head': rz(-y * .75) * rx(8 * f),
               'jaw': rx(-28 * bump(t, .3, .46, .75)), 'brow': move(0, 0, -.03 * (w + f))}, drag(t, yaw))
    lift = .14 * bump(t, .28, .36, .44) + .12 * bump(t, .74, .83, .93)
    feet(p, (0, -.42 * go, lift, 0), (0, .02 * go, 0, 0))
    r = flow(t, (0, R0), (.28, (-.62, -.10, 1.42, -118, 62, 60)), (.35, (-.62, -.08, 1.40, -126, 66, 90)), (.44, (-.20, -.74, 1.24, -10, 96, 90)), (.52, (.18, -.70, 1.14, 62, 94, 90)), (.63, (.24, -.58, 1.16, 92, 78, 80)), (.80, (-.40, -.62, 1.10, 20, 45, 30)), (1, R0))
    arms(p, r, L0, ramp(t, .06, .26) * (1 - ramp(t, .64, .82)))
    if .36 < t < .60: p['trail'] = rz(y + r[3]) * ry(5) * size(ramp(t, .35, .42) * (1 - ramp(t, .52, .60)))
    return p
def throw(t):
    yaw = lambda t: flow(t, (0, 0), (.18, 14), (.42, 42), (.56, -34), (.68, -44), (1, 0))
    y = yaw(t); w = bump(t, .16, .42, .55); f = bump(t, .46, .62, .95); go = ramp(t, .42, .54) * (1 - ramp(t, .76, .92))
    p = merge({'hips': move(.12 * w - .05 * f, .10 * w - .14 * f, -.05 - .04 * w - .08 * f) * rz(y * .3), 'spine': rz(y * .3) * rx(9 * w - 10 * f), 'chest': rz(y * .45) * rx(10 * w - 13 * f), 'head': rz(-y * .8 + 30 * bump(t, 0, .17, .3)) * rx(-14 * bump(t, 0, .17, .3) + 8 * f),
               'jaw': rx(-24 * bump(t, .42, .56, .8)), 'brow': move(0, 0, -.025 * (w + f))}, drag(t, yaw))
    feet(p, (0, .04 * w, 0, 0), (0, -.42 * go, .16 * bump(t, .38, .48, .56) + .12 * bump(t, .76, .84, .93), 0))
    l = flow(t, (0, L0), (.17, (.66, -.10, 1.10, 0, 5, 0)), (.24, (.80, -.10, 1.25, 0, 0, 0)), (.42, (.80, .38, 1.98, 0, -50, 0)), (.55, (.46, -.80, 1.86, 0, 45, 0)), (.68, (.10, -.74, 1.10, 25, 130, 0)), (.84, (.62, -.5, 1.0, 15, 60, 0)), (1, L0))
    r = flow(t, (0, R0), (.40, (-.62, -.72, 1.24, -20, 50, 0)), (.60, (-.92, .02, 1.12, -70, 45, 0)), (1, R0))
    arms(p, r, l)
    if .16 < t < .56: p['iron'] = size(ramp(t, .16, .22))
    return p
def anvildrop(t):
    crouch = bump(t, .20, .31, .38); air = bump(t, .34, .43, .50); slam = ramp(t, .43, .50) * (1 - ramp(t, .66, .80)); up = bump(t, .70, .82, .92); lean = bump(t, 0, .13, .24); back = bump(t, .86, .94, 1)
    e = bump(t, .50, .53, .66)
    p = merge({'hips': move(-.06 * lean - .05 * back, .10 * crouch - .10 * slam, -.05 - .20 * crouch + .42 * air - .34 * slam - .05 * e - .06 * up) * rx(-10 * crouch - 26 * slam + 6 * air), 'spine': rx(-7 * lean - 8 * crouch - 18 * slam + 10 * air + 6 * up),
               'chest': rx(-8 * crouch - 20 * slam + 10 * air + 6 * up) * rz(-14 * lean - 14 * back),
               'head': rx(24 * crouch + 34 * slam + 6 * air - 6 * lean), 'jaw': rx(-34 * bump(t, .38, .49, .72)), 'brow': move(0, 0, -.03 * (crouch + slam)), 'beard': rx(98 * slam - 30 * air), 'beard2': rx(10 * slam - 30 * air), 'ear_l': ry(-45 * air + 20 * e), 'ear_r': ry(45 * air - 20 * e),
               'apron': rx(62 * slam + 18 * crouch + 22 * air), 'apron2': rx(-14 * slam), 'bucket': rx(26 * slam) * ry(-12 * air), 'tail': rx(-40 * air + 20 * slam)})
    z = .30 * air; w = ramp(t, .24, .32) * (1 - ramp(t, .88, .98))
    feet(p, (.10 * w, -.04 * w, z + .06 * bump(t, .20, .25, .30), -25 * air), (-.10 * w, -.04 * w, z + .07 * bump(t, .88, .93, .99), -25 * air))
    # the anvil: from the back, over the horns, to the floor and home again
    if .28 < t < .90:
        A = flow(t, (.28, (.62, 1.25, 0)), (.36, (.42, 1.95, 10)), (.42, (-.05, 2.72, 0)), (.46, (-.86, 1.95, -20)), (.50, (-1.0, 0, 0)), (.53, (-1.0, .05, 3)), (.56, (-1.0, 0, 0)), (.66, (-1.0, 0, 0)), (.74, (-.92, 1.30, -10)), (.80, (-.12, 2.50, 0)), (.85, (.46, 1.95, 10)), (.90, (.62, 1.25, 0)))
        pin(p, 'anvil', (0, A[0], A[1]), rx(A[2]), ramp(t, .28, .33) * (1 - ramp(t, .85, .90)))
    AD = m.deltas(p, 'anvil')['anvil']; C = m.deltas(p, 'chest')['chest']
    PARK, PQ = (-1.10, -.36, 1.17), aim(-6, 180)
    onr = ramp(t, .17, .28) * (1 - ramp(t, .84, .90)); onl = ramp(t, .12, .28) * (1 - ramp(t, .85, .93))
    gl, gr = AD @ Vector((.36, .62, 1.52)), AD @ Vector((-.36, .62, 1.52)); aq = AD.to_quaternion() @ aim(0, 90).q
    hold(p, 'l', (C @ Vector(L0[:3])).lerp(gl, onl), Pose((C.to_quaternion() @ aim(*L0[3:]).q).slerp(aq, onl)), frame=None, bend=(.9, .2, -.2))
    park = ramp(t, 0, .13) * (1 - ramp(t, .91, 1)); f = flow(t, (0, 38), (.13, 180), (.91, 180), (1, 38)); fy = flow(t, (0, -38), (.13, -6), (.91, -6), (1, -38))
    pos = (C @ Vector(R0[:3])).lerp(Vector(PARK), park); qq = Pose((C.to_quaternion().slerp(Quaternion(), park)) @ aim(fy, f).q)
    if onr > 0:
        hold(p, 'r', Vector(PARK).lerp(gr, onr), Pose(PQ.q.slerp(aq, onr)), frame=None, bend=(-.9, .2, -.2)); pin(p, 'hammer', PARK, PQ)
    else: hold(p, 'r', pos, qq, 'hammer', frame=None)
    if .49 < t < .80: p['ring'] = size(flow(t, (.49, .15), (.60, .95), (.74, 1.2), (.80, 1.2))) * move(0, 0, flow(t, (.49, 0), (.64, 0), (.80, -.62)))
    if .49 < t < .62: p['sparks'] = size(1.7 * bump(t, .485, .53, .62)) * move(0, 0, -.35)
    return p
def hit(t):
    k = flow(t, (0, 0), (.22, 1), (.5, .35), (1, 0)); j = flow(t, (0, 0), (.32, 1), (.65, .2), (1, 0))
    p = {'hips': move(0, .12 * k, -.05 - .06 * k) * rx(6 * k), 'spine': rx(9 * k), 'chest': rx(10 * k) * rz(14 * k), 'head': rx(16 * j) * rz(-20 * j) * ry(10 * j), 'jaw': rx(-24 * k), 'beard': rx(-30 * j), 'beard2': rx(-25 * j), 'ear_l': ry(-40 * j), 'ear_r': ry(40 * j), 'anvil': move(0, 0, .06 * j) * ry(6 * j),
         'apron': rx(20 * k), 'bucket': rx(25 * j), 'brow': move(0, 0, .02 * k)}
    if .1 < t < .5: p['lids'] = size(1)
    feet(p); return arms(p, lerp3(R0, (-.86, -.40, 1.24, -60, 12, 0), k), lerp3(L0, (.86, -.40, 1.36, 20, 0, 0), k))
def death(t):
    kn = flow(t, (0, 0), (.12, -.05), (.34, 1), (1, 1)); s = bump(t, 0, .12, .30)
    a = merge({'hips': move(0, .10 * s - .06 * kn, -.05 - .44 * kn) * rx(8 * s - 4 * kn), 'spine': rx(10 * s - 12 * kn), 'chest': rx(10 * s - 12 * kn), 'head': rx(18 * s - 18 * kn) * rz(14 * s), 'jaw': rx(-20 * s - 8 * kn), 'apron': rx(48 * kn), 'apron2': rx(20 * kn)})
    feet(a, (.04 * kn, .10 * kn, 0, 0), (-.04 * kn, .16 * kn, 0, 0))
    q = lerp3(R0, (-.88, -.50, .95, -60, 75, 40), kn); arms(a, q, lerp3(L0, (.74, -.50, .98, 0, 60, 0), kn))
    b = {'root': rx(-88) * move(0, .98, .52), 'head': rx(64) * rz(16), 'jaw': rx(6), 'beard': rx(98), 'beard2': rx(12), 'leg_l': rx(-4) * ry(-10), 'leg_r': rx(6) * ry(12), 'shin_l': rx(10), 'foot_l': rx(-50), 'foot_r': rx(-50), 'ear_l': ry(-30), 'ear_r': ry(20), 'apron': rx(-6), 'tail': rx(-40), 'bucket': rx(30) * ry(-30)}
    hold(b, 'l', (.92, -.32, 2.02), aim(20, 0)); hold(b, 'r', (-1.12, -.34, 1.75), aim(-30, 0), 'hammer')
    k = ramp(t, .36, .60) ** 1.7; p = blend(a, b, k); p['root'] = p['root'] * move(0, 0, .05 * bump(t, .58, .64, .72)) * rx(3 * bump(t, .58, .64, .72))
    p['anvil'] = move(0, .16 * bump(t, .52, .64, .73), 0) * ry(9 * ramp(t, .55, .74))
    d = ramp(t, .22, .42)
    if d > 0: pin(p, 'hammer', (-1.45, -.95, .19), aim(-62, 90, 90), d ** 1.5)
    if t > .30: p['lids'] = size(1)
    return p
def sleep(t):
    b = wave(t)
    p = {'hips': move(0, -.02, -.60) * rx(12), 'spine': rx(5 + 2 * b), 'chest': rx(-9 + 3 * b), 'head': rx(-30 + 4 * wave(t, -.08)) * rz(12) * ry(8), 'jaw': rx(-8 - 6 * b), 'beard': rx(22), 'beard2': rx(16), 'ear_l': ry(6 * b), 'ear_r': ry(14), 'lids': size(1), 'brow': move(0, 0, -.01),
         'apron': rx(66), 'apron2': rx(-4), 'bucket': rx(-10) * move(.10, .10, -.02), 'tail': rx(30)}
    feet(p, (.16, -.95, -.13, 62), (-.12, -.88, -.13, 58), bend=(0, -.3, 1)); pin(p, 'anvil', (0, .80, 0), rz(4)); hold(p, 'l', (.50, -.48, .52 + .01 * b), aim(20, 70), frame=None); hold(p, 'r', (-.62, -.42, .50 + .01 * b), aim(-20, 80), frame=None)
    pin(p, 'hammer', (-1.10, -.10, .19), aim(-14, 90, 90)); return p
def eat(t):
    """Snacks on embers from the bucket."""
    r = flow(t, (0, 0), (.16, 0), (.38, 1), (.52, 1), (.72, 0), (1, 0)); c = bump(t, .44, .60, .98) * wave(t, 0, 7); g = bump(t, .30, .40, .50)
    p = merge({'hips': move(0, 0, -.05), 'spine': rx(-2 + 3 * r), 'chest': rz(10 * (1 - r)) * rx(3 * r), 'head': rz(22 * (1 - r) * (.5 + .5 * cos(2 * pi * (t - .05))) + 6 * r) * rx(-6 + 14 * g + 3 * c), 'jaw': rx(-34 * g - 9 * abs(c) - 2), 'brow': move(0, 0, .02 * g + .01 * c)}, soft(t, .8, 2))
    feet(p); arms(p, R0, L0); C = m.deltas(p, 'chest')['chest']
    mouth = m.point(p, 'head', (.05, -1.0, 1.62)); dip = Vector((.66, -.16, 1.04 + .05 * wave(t, .2)))
    hold(p, 'l', C.inverted() @ (C @ dip).lerp(mouth, r), aim(0, 20 * (1 - r)), bend=(.9, .2, -.4))
    if .06 < t < .46: p['coal'] = size(ramp(t, .04, .12))
    return p
def work(t):
    u = flow(t, (0, .75), (.22, 1), (.42, 0), (.50, .14), (.56, 0), (.62, 0), (1, .75)); k = 1 - u; e = bump(t, .40, .46, .60)
    p = {'hips': move(0, .14, -.20 - .04 * k) * rx(-9 - 3 * k), 'spine': rx(-13 - 6 * k), 'chest': rx(-12 - 8 * k) * rz(-14 * u + 6), 'head': rx(16 + 8 * k - 5 * e) * rz(8 * u), 'jaw': rx(-6 - 8 * e), 'brow': move(0, 0, -.02 - .012 * e), 'beard': rx(20 + 12 * e), 'beard2': rx(12 * wave(t, .3)), 'ear_l': ry(-14 * e), 'ear_r': ry(14 * e),
         'apron': rx(26), 'apron2': rx(-8), 'bucket': rx(16 + 6 * wave(t)), 'tail': rz(20 * wave(t, 0, 2))}
    feet(p, (.05, -.06, 0, 0), (-.06, .10, 0, 0)); pin(p, 'anvil', (0, -1.02, .01 * e), rx(0))
    r = lerp3((-.58, -.26, .93, 34, 91, 0), (-.72, -.42, 1.72, 16, 6, 0), u)
    hold(p, 'r', r[:3], aim(*r[3:]), 'hammer', frame=None); hold(p, 'l', (.56, -1.0, .60 + .02 * e), aim(-90, 88), frame=None); p['iron'] = size(1)
    if .40 < t < .66: p['sparks'] = size(1.25 * bump(t, .40, .48, .66))
    return p
def carried(t):
    s, k = wave(t), wave(t, 0, 2); q = ry(9 * s) * rx(5 * wave(t, .25)); P = Vector((0, .1, 2.2))
    p = merge({'root': Pose(q.q, P - q.q @ P) * move(0, 0, .55), 'hips': rx(8) * rz(10 * s), 'spine': rx(-8), 'head': rx(12 + 5 * k) * rz(-16 * s), 'jaw': rx(-18 - 12 * k), 'leg_l': rx(-8 + 32 * k), 'leg_r': rx(-8 - 32 * k), 'shin_l': rx(-18 + 26 * wave(t, .15, 2)), 'shin_r': rx(-18 - 26 * wave(t, .15, 2)), 'foot_l': rx(-22), 'foot_r': rx(-22), 'brow': move(0, 0, -.02)}, soft(t, 2.4, 2))
    return arms(p, (-.95, -.42, 1.40 + .12 * k, -50, 30 + 24 * k, 0), (.86, -.38, 1.72 - .22 * k, 0, -10 + 22 * k, 0))
def cheer(t):
    """Rings his own iron brow like a bell, then wobbles, very pleased."""
    u = flow(t, (0, .8), (.16, 1), (.30, 0), (.36, .25), (.55, .6), (1, .8)); b = bump(t, .28, .34, .50); w = wave(t, 0, 5) * bump(t, .30, .42, .80); j = bump(t, .55, .72, .90)
    p = merge({'hips': move(0, 0, -.05 - .10 * b + .14 * j) * ry(6 * w), 'spine': ry(-5 * w) * rx(4 * u), 'chest': rx(4 * u - 5 * b), 'head': rx(4 - 12 * b) * ry(16 * w), 'jaw': rx(-26 * ramp(t, .32, .45) * (1 - ramp(t, .85, 1)) - 4), 'brow': move(0, 0, .035 * bump(t, .30, .45, .9)), 'beard': rx(24 * j) * ry(-20 * w), 'beard2': ry(-24 * w), 'ear_l': ry(-30 * j - 24 * w), 'ear_r': ry(30 * j - 24 * w),
               'apron': rx(12 * j), 'bucket': ry(-14 * j), 'tail': rz(30 * wave(t, 0, 4)), 'anvil': move(0, 0, .05 * b)})
    feet(p, (0, 0, .12 * j, -20 * j), (0, 0, .12 * j, -20 * j)); H = m.deltas(p, 'head')['head']
    r = lerp3((-.90, -.78, 2.22, 72, 72, 0), (-.95, -.50, 2.05, 40, 5, 0), u); g = H @ Vector(r[:3])
    hold(p, 'r', g.lerp(Vector(r[:3]), clamp((u - .3) / .7)), aim(*r[3:]), 'hammer', frame=None); hold(p, 'l', (.86, -.30, 1.86 + .22 * j - .1 * b), aim(0, -8 + 14 * w))
    if .28 < t < .50: p['sparks'] = move(0, .42, 1.62) * size(1.1 * bump(t, .27, .34, .50))
    return p
def spawn(t):
    """Falls in from above, lands on hooves and hammer, straightens and bellows."""
    z = flow(t, (0, 3.4), (.10, 2.6), (.26, 0), (1, 0)); air = 1 - ramp(t, .20, .27); c = bump(t, .24, .33, .66); r = bump(t, .58, .72, .95)
    p = merge({'hips': move(0, -.06 * c, -.05 - .40 * c + .02 * r) * rx(-16 * c), 'root': move(0, 0, z), 'spine': rx(-16 * c + 7 * r), 'chest': rx(-18 * c + 9 * r), 'head': rx(16 * c + 16 * r) * rz(7 * wave(t, 0, 12) * r), 'jaw': rx(-36 * r - 10 * air), 'brow': move(0, 0, -.03 * r), 'beard': rx(-40 * air + 24 * c), 'beard2': rx(-40 * air), 'ear_l': ry(-60 * air), 'ear_r': ry(60 * air),
               'apron': rx(46 * air + 30 * c), 'apron2': rx(20 * air), 'bucket': ry(-30 * air), 'anvil': move(0, 0, .16 * bump(t, .2, .30, .42)), 'tail': rx(-50 * air)})
    feet(p, (.05 * air, -.05 * air, .12 * air + z, -25 * air), (-.05 * air, .10 * air, .22 * air + z, -25 * air))
    arms(p, flow(t, (0, (-.70, -.40, 2.05, -20, -10, 0)), (.18, (-.66, -.50, 1.95, -10, 10, 0)), (.28, (-.55, -.66, 1.22, -8, 90, 0)), (.48, (-.55, -.66, 1.22, -8, 90, 0)), (.72, (-.98, -.30, 1.42, -70, 25, 0)), (1, R0)),
         flow(t, (0, (.95, -.10, 2.0, 0, 0, 0)), (.27, (.80, -.35, 1.1, 0, 40, 0)), (.48, (.76, -.45, 1.02, 0, 50, 0)), (.72, (.98, -.30, 1.42, 60, 20, 0)), (1, L0)))
    k = ramp(t, .21, .27) * (1 - ramp(t, .48, .62))
    if k > 0:
        H = m.deltas(p, 'hammer')['hammer']
        hold(p, 'r', (H @ m.bones['hammer'][0]).lerp(Vector((-.62, -.72, .43)), k), Pose(H.to_quaternion().slerp(aim(-12, 91).q, k)), 'hammer', frame=None)
    if .25 < t < .58: p['ring'] = size(flow(t, (.25, .12), (.40, .8), (.58, 1.0))) * move(0, .9, flow(t, (.25, 0), (.42, 0), (.58, -.6)))
    return p

m.clip('idle', 3.0, idle)
m.clip('walk', 1.1, lambda t: gait(t, 0), speed=.72 / (.62 * 1.1)); m.clip('run', .74, lambda t: gait(t, 1), speed=.95 / (.45 * .74))
m.clip('attack_a', 1.3, swing); m.clip('attack_b', 1.4, throw); m.clip('special', 2.8, anvildrop)
m.clip('hit', .55, hit); m.clip('death', 1.9, death); m.clip('sleep', 3.6, sleep); m.clip('eat', 2.2, eat); m.clip('work', 1.1, work)
m.clip('carried', 1.2, carried); m.clip('cheer', 1.7, cheer); m.clip('spawn', 2.0, spawn)
m.attack('attack_a', 'Hammer swing', 'melee', .59, 2.5, '#ff9a3c', radius=1.6, effect='push', about='A wide two-handed sweep that knocks everything aside.')
m.attack('attack_b', 'Hot-iron throw', 'projectile', .77, 9, '#ff7a1c', damage='fire', radius=.4, effect='burn', bone='hand_l', at=(.86, -.32, 1.3))
m.attack('special', 'Anvil drop', 'area', 1.40, 3.4, '#ff8a2a', radius=3.0, effect='stun', bone='ring', at=(0, -1.0, 0), about='Takes the anvil off his back and slams it down: a ring of broken floor and embers.')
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
