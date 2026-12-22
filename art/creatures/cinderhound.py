"""Cinderhound: the fast hunter. One hound, three heads that never agree: Snarl (middle, angry, horned, broken chain),
Doze (its right, old and sleepy, long ears, a bell nobody hears) and Wag (its left, silly, bandana, tongue out)."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
import forge

HIDE, HIDE2, PAW, BONE, HORN = '#35293a', '#66506c', '#4a3540', '#f0e2c0', '#d9bd8c'
RUST, ASH, TAN, NOSE, PINK = '#74202c', '#a597a8', '#c08447', '#1b1219', '#e8798a'
IRON, LEATHER, MOSS, BRASS = '#6d6a78', '#6b4128', '#6f8a3c', '#d9a13c'
F1, F2, F3 = '#ff3d0c', '#ff8418', '#ffd257'
m = Model('cinderhound', 'Cinderhound', height=1.5, side='dungeon', seed=4,
          about='Fast hunter. Its three heads agree on one thing only: heroes are for chasing.')

# ---- bones
BASE = {'a': 0, 'b': -24, 'c': 24}                                            # which way each head faces
HEAD = {'a': Vector((0, -.68, 1.25)), 'b': Vector((-.53, -.59, 1.02)), 'c': Vector((.53, -.59, 1.06))}
SIZE = {'a': 1.27, 'b': 1.18, 'c': 1.18}
NB = {'a': (0, -.34, .92), 'b': (-.12, -.36, .86), 'c': (.12, -.36, .86)}
NM = {'a': (0, -.46, 1.10), 'b': (-.34, -.46, .95), 'c': (.34, -.46, .97)}
def P(k, x, y, z): return HEAD[k] + rz(BASE[k]).q @ (Vector((x, y, z)) * SIZE[k])
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .42, .82), (0, .20, .82), 'root')
m.bone('spine', (0, .20, .82), (0, -.08, .82), 'hips')
m.bone('chest', (0, -.08, .82), (0, -.42, .86), 'spine')
for k in 'abc':
    m.bone('neck_' + k + '1', NB[k], NM[k], 'chest')
    m.bone('neck_' + k + '2', NM[k], HEAD[k], 'neck_' + k + '1')
    m.bone('head_' + k, HEAD[k], P(k, 0, -.3, 0), 'neck_' + k + '2')
    m.bone('jaw_' + k, P(k, 0, -.05, -.07), P(k, 0, -.3, -.1), 'head_' + k)
    m.bone('lid_' + k, P(k, 0, -.12, .06), P(k, 0, -.12, .14), 'head_' + k)
    m.bone('mane_' + k, NM[k], Vector(NM[k]) + Vector((0, 0, .15)), 'neck_' + k + '2')
    m.bone('fire_' + k, P(k, 0, -.28, -.07), P(k, 0, -.5, -.07), 'head_' + k, hidden=True)
m.bone('ears_b', P('b', 0, .02, .09), P('b', 0, .02, .2), 'head_b')
m.bone('ear_c', P('c', .11, .02, .11), P('c', .2, .02, .2), 'head_c')
m.bone('tongue', P('c', .04, -.27, -.085), P('c', .07, -.36, -.2), 'jaw_c')
m.bone('ridge', (0, .02, .98), (0, .02, 1.12), 'chest')
m.bone('tail1', (0, .60, .88), (0, .80, .97), 'hips')
m.bone('tail2', (0, .80, .97), (0, .94, 1.14), 'tail1')
m.bone('tail3', (0, .94, 1.14), (0, .94, 1.40), 'tail2')
m.bones_lr('arm', (.19, -.30, .74), (.21, -.16, .45), 'chest')
m.bones_lr('fore', (.21, -.16, .45), (.21, -.28, .15), 'arm')
m.bones_lr('paw', (.21, -.28, .15), (.21, -.38, .04), 'fore')
m.bones_lr('thigh', (.17, .42, .76), (.20, .26, .50), 'hips')
m.bones_lr('shin', (.20, .26, .50), (.20, .56, .28), 'thigh')
m.bones_lr('hock', (.20, .56, .28), (.20, .38, .04), 'shin')
m.bone('ring', (0, -.1, 0), (0, -.1, .2), 'root', hidden=True)

# ---- body
def cone(bone, base, tip, r, color, seg=4, mid=0, bones=None, bend=(0, 0, 0), **kw):
    """Cheap spike or flame with an open, buried foot: claws, teeth, flames. mid: how fat it is half way."""
    a, b = Vector(base), Vector(tip); d = (b - a); u = d.normalized(); x = Vector((1, 0, 0)) if abs(u.x) < .9 else Vector((0, 1, 0))
    e = (x - u * x.dot(u)).normalized(); f = u.cross(e); o = Vector(bend); v, w = [], []
    rows = [(0, r, 0)] + ([(.28, r * mid, 1), (.64, r * mid * .56, .8)] if mid else [])
    along = lambda k: forge._along(bones, k, 1.0) if bones else {bone: 1.0}
    for k, rr, ob in rows:
        for j in range(seg):
            g = 2 * pi * j / seg; v.append(a + d * k + o * ob + e * cos(g) * rr + f * sin(g) * rr); w.append(along(k))
    v.append(b); w.append(along(1)); n = len(rows)
    fc = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(n - 1) for j in range(seg)]
    m.raw(v, fc + [[(n - 1) * seg + j, (n - 1) * seg + (j + 1) % seg, n * seg] for j in range(seg)], w, color, **kw)
BODY = [(.67, .83, .05, .05), (.60, .83, .15, .14), (.43, .80, .205, .20), (.18, .80, .165, .165), (-.05, .78, .22, .23), (-.28, .80, .275, .28), (-.44, .85, .24, .23), (-.55, .91, .12, .12)]
YS = [b[0] for b in BODY]
def body_weight(y):
    k = clamp((.67 - y) / 1.22); return forge._along(['hips', 'spine', 'chest'], k, 1.0)
def tube_on_body(*a, **k):
    """A tube that follows the body skin exactly: its weights come from where it lies along the back."""
    n = len(m.v); m.tube(*a, 'chest', **k)
    for i in range(n, len(m.v)): m.w[i] = body_weight(m.v[i].y)
def skin(y, a, out=1.0):
    """Point on the body: y along, a in degrees from the top, + to its left."""
    i = next((i for i in range(len(BODY) - 1) if YS[i] >= y >= YS[i + 1]), 0); p, q = BODY[i], BODY[i + 1]; u = (p[0] - y) / (p[0] - q[0])
    _, z, r, h = (lerp(p[j], q[j], u) for j in range(4)); a = math.radians(a)
    return Vector((sin(a) * r * out, y, z + cos(a) * h * out))
tube_on_body([(0, b[0], b[1]) for b in BODY], [(b[2], b[3]) for b in BODY], HIDE, seg=10, color2=HIDE2)
def crack(pts, w=.017):
    n = len(pts); tube_on_body([skin(y, a, .985) for y, a in pts], [w * (.35 if i in (0, n - 1) else 1 + .3 * (i % 2)) for i in range(n)], F2, seg=3, cap=False, glow=3.5)
for s in (1, -1):
    d = 0 if s > 0 else .035
    crack([(-.40 + d, s * 38), (-.30, s * 58), (-.20 + d, s * 50), (-.10, s * 78), (-.02 + d, s * 66)], .02)
    crack([(-.20 + d, s * 50), (-.14, s * 30), (-.04, s * 24)])
    crack([(-.10, s * 78), (-.12 + d, s * 102), (-.02, s * 120)])
    crack([(.02 + d, s * 40), (.12, s * 62), (.22, s * 48), (.30 + d, s * 66)])
    crack([(.36 + d, s * 28), (.44, s * 50), (.54 - d, s * 42)], .02)

# ---- fire
def flame(base, tip, r, col, bones, curl=.0, seg=4):
    a, b = Vector(base), Vector(tip); d = b - a; o = Vector((curl, d.length * .10, -d.length * .10)) if abs(d.z) < .9 * d.length else Vector((curl, d.length * .12, 0))
    cone(None, a, b, r * .6, col, seg=seg, mid=1.7, bones=[bones] if isinstance(bones, str) else bones, bend=o, glow={F1: 2.2, F2: 3, F3: 4}[col])
for k in 'abc':
    b, c, h = Vector(NB[k]), Vector(NM[k]), HEAD[k]; s = {'a': 0, 'b': -1, 'c': 1}[k]; n1, n2, mn = 'neck_' + k + '1', 'neck_' + k + '2', 'mane_' + k
    up = Vector((s * .1, .28, .96)).normalized(); R = .125
    for i, (u, side, ln, r, col) in enumerate([(.15, 0, .27, .075, F1), (.5, -.75, .25, .065, F1), (.5, .75, .25, .065, F1), (.62, 0, .33, .08, F1), (.85, -.5, .24, .06, F2), (.85, .5, .24, .06, F2),
                                              (1.05, 0, .26, .06, F2), (1.05, .8, .17, .045, F3), (1.05, -.8, .17, .045, F3)]):
        q = b.lerp(c, u / .55) if u < .55 else c.lerp(h, (u - .55) / .45)
        at = q + (up + Vector((side, 0, -.12 * abs(side)))).normalized() * R * .75
        tip = at + Vector((side * .55 * ln + s * .05, ln * (.75 - .12 * (i % 3)), ln * (.80 + .14 * (i % 2))))
        flame(at, tip, r, col, [n1 if u < .5 else n2, mn], curl=.02 * (-1) ** i)
for i, (y, ln, r, col) in enumerate([(-.24, .24, .075, F1), (-.12, .29, .08, F1), (.02, .25, .07, F2), (.14, .22, .065, F1), (.27, .19, .055, F2)]):
    p = skin(y, 0, .93); flame(p, p + Vector((.03 * (-1) ** i, ln * .7, ln)), r, col, ['chest' if y < .05 else 'spine', 'ridge'], curl=.015 * (-1) ** i)
m.tube([(0, .55, .85), (0, .68, .90), (0, .80, .97), (0, .90, 1.08)], [.085, .065, .055, .05], HIDE, ['hips', 'tail1', 'tail2'], seg=6, color2=HIDE2)
for i, (y, z, tx, ty, tz, r, col) in enumerate([(.88, 1.04, 0, 1.00, 1.56, .11, F1), (.86, 1.02, .13, .98, 1.38, .08, F1), (.86, 1.02, -.13, .96, 1.34, .08, F1), (.90, 1.04, .03, 1.20, 1.36, .085, F2),
                                              (.84, 1.02, .04, .84, 1.32, .065, F2), (.80, .97, -.05, .98, 1.19, .06, F3), (.80, .98, .09, .80, 1.18, .05, F3), (.72, .93, 0, .74, 1.10, .045, F2)]):
    flame((0, y, z), (tx, ty, tz), r, col, ['tail2', 'tail3'] if i < 6 else ['tail1', 'tail2'], curl=.02 * (-1) ** i)

# ---- legs
m.ball('arm_l', (.20, -.29, .72), (.10, .145, .19), HIDE, seg=7, rings=5, color2=HIDE2, rot=rx(-14), mirror=True)
m.tube([(.20, -.27, .66), (.215, -.18, .50), (.21, -.17, .43), (.21, -.24, .27), (.21, -.29, .12)], [.11, .095, .088, .072, .07], HIDE, ['arm_l', 'fore_l'], seg=6, mirror=True, color2=HIDE2)
m.ball('paw_l', (.21, -.335, .062), (.108, .14, .072), PAW, seg=8, rings=4, mirror=True)
m.ball('thigh_l', (.175, .38, .70), (.115, .165, .20), HIDE, seg=7, rings=5, color2=HIDE2, rot=rx(18), mirror=True)
m.tube([(.18, .38, .66), (.20, .28, .52), (.20, .32, .45), (.20, .46, .345), (.20, .57, .28)], [.125, .10, .088, .066, .058], HIDE, ['thigh_l', 'shin_l'], seg=6, mirror=True, color2=HIDE2)
m.tube([(.20, .575, .30), (.20, .53, .19), (.20, .47, .08)], [.060, .058, .064], HIDE, 'hock_l', seg=6, mirror=True)
m.ball('hock_l', (.20, .415, .058), (.102, .138, .068), PAW, seg=8, rings=4, mirror=True)
for i in (-1, 0, 1):
    cone('paw_l', (.21 + i * .052, -.425 + abs(i) * .015, .058), (.21 + i * .066, -.53 + abs(i) * .015, .012), .030, BONE, seg=4, mirror=True)
    cone('hock_l', (.20 + i * .05, .325 + abs(i) * .015, .055), (.20 + i * .064, .225 + abs(i) * .015, .012), .028, BONE, seg=4, mirror=True)
for bone, x, y, z in (('paw', .22, -.225, .15), ('hock', .21, .59, .27)):                    # burning heels
    flame((x, y, z), (x + .02, y + .13, z + .14), .042, F2, bone + '_l')
    flame((-x, y, z), (-x - .02, y + .13, z + .14), .042, F2, bone + '_r')

# ---- heads
def tup(p): return tuple(p)
for k in 'abc':
    H, J, L, S, yaw = 'head_' + k, 'jaw_' + k, 'lid_' + k, SIZE[k], rz(BASE[k]); q = lambda x, y, z, k=k: P(k, x, y, z)
    muz = {'a': RUST, 'b': ASH, 'c': TAN}[k]
    R3 = lambda x, y, z: (x * S, y * S, z * S)
    m.tube([Vector(NB[k]) + Vector((0, .08, -.06)), NB[k], NM[k], HEAD[k] + Vector((0, .03, -.02))], [.17, .165, .125, .115], HIDE, ['neck_%s1' % k, 'neck_%s2' % k, H], seg=7, color2=HIDE2, blendness=.9)
    m.ball(H, q(0, 0, .01), R3(.165, .175, .15), HIDE, seg=9, rings=6, rot=yaw, color2=HIDE2)
    w = {'a': 1.0, 'b': 1.12, 'c': .95}[k]; ln = {'a': 1.0, 'b': .92, 'c': 1.1}[k]
    m.tube([q(0, -.07, .015), q(0, -.17, .0), q(0, -.17 - .13 * ln, -.012), q(0, -.17 - .20 * ln, -.018)], [(.125 * w * S, .088 * S), (.10 * w * S, .068 * S), (.082 * w * S, .056 * S), (.06 * w * S, .042 * S)], muz, H, seg=7, up=rz(BASE[k]).q @ Vector((1, 0, 0)))
    m.ball(H, q(0, -.18 - .20 * ln, .018), R3(.042, .034, .032), NOSE if k != 'c' else '#5a2f35', seg=5, rings=3, rot=yaw)
    m.ball(H, q(0, -.16, -.055), R3(.085 * w, .15, .03), F2, seg=5, rings=4, rot=yaw, glow=3)                       # the furnace inside
    m.tube([q(0, -.05, -.095), q(0, -.17, -.108), q(0, -.17 - .15 * ln, -.105)], [(.105 * w * S, .045 * S), (.085 * w * S, .034 * S), (.05 * w * S, .024 * S)], muz if k != 'a' else HIDE, J, seg=6, up=rz(BASE[k]).q @ Vector((1, 0, 0)))
    fang = {'a': .115, 'b': .05, 'c': .07}[k]; e = .17 + .15 * ln
    for s in (1, -1):
        if not (k == 'c' and s < 0): cone(H, q(s * .062 * w, -e, -.035), q(s * .072 * w, -e - .015, -.045 - fang), .024 * S, BONE, seg=4)
        if k != 'b': cone(H, q(s * .086, -.20, -.04), q(s * .092, -.20, -.05 - fang * .6), .018 * S, BONE, seg=4)
        if k != 'c' or s < 0: cone(J, q(s * .040, -e + .03, -.088), q(s * .058, -e + .02, -.03 + (.035 if k == 'b' else 0)), .018 * S, BONE, seg=4)     # Doze has an underbite
        r = {'a': .043, 'b': .060, 'c': .066 if s > 0 else .043}[k]; ex = .082 if k != 'c' else .085
        eye = (s * ex, -.135 if k != 'b' else -.142, {'a': .068, 'b': .112, 'c': .082}[k])
        m.ball(H, q(*eye), r * S, {'a': '#ffe04a', 'b': '#ffd9a0', 'c': '#fff6d0'}[k], seg=7, rings=4, glow=2.2)
        px = {'a': -s * .010, 'b': 0, 'c': -.012 if s > 0 else -.016}[k]; pz = {'a': 0, 'b': -.014, 'c': .016 if s > 0 else -.010}[k]
        m.ball(H, q(eye[0] + px, eye[1] - r * .93, eye[2] + pz), R3(.012 if k == 'a' else .020, .010, .028 if k == 'a' else .022), NOSE, seg=5, rings=3, rot=yaw)
        half = k == 'b'
        m.ball(L, q(eye[0], eye[1] + (0 if half else .040), eye[2] + (r * 1.22 if half else r * .55)), r * 1.28 * S, '#8a6f8c' if half else HIDE2, seg=7 if half else 6, rings=5 if half else 4)
    if k == 'a':
        for s in (1, -1):
            m.tube([q(s * .155, -.10, .165), q(s * .085, -.175, .118), q(s * .018, -.20, .066)], [.020, .042, .026], BONE, H, seg=4)            # brows in a V
            m.tube([q(s * .10, .03, .12), q(s * .18, .06, .20), q(s * .21, .02, .30), q(s * .16, -.05, .37)], [.055, .045, .030, .004], HORN, H, seg=5, color2=BONE)
            cone(H, q(s * .135, .05, .06), q(s * .29, .18, .16), .062, HIDE2, mid=.85)
        m.tube([q(.10, -.17, .03), q(.075, -.235, .045), q(.05, -.28, .05)], [.004, .010, .004], F3, H, seg=4, glow=3)                               # a glowing scar
    if k == 'b':
        for s in (1, -1):
            m.tube([q(s * .12, .03, .11), q(s * .20, .02, .09), q(s * .235, -.01, -.05), q(s * .215, -.04, -.20), q(s * .20, -.05, -.25)], [(.05, .03), (.075, .03), (.09, .028), (.075, .025), (.02, .01)], ASH if s < 0 else HIDE2, 'ears_b', seg=6)
            m.ball(H, q(s * .085, -.155, .012), R3(.05, .035, .022), '#6d5a72', seg=6, rings=4, rot=yaw)                                         # bags under the eyes
    if k == 'c':
        m.ball(H, q(.075, -.06, .085), R3(.105, .11, .10), TAN, seg=7, rings=4, rot=yaw)                                                            # patch
        m.tube([q(-.10, .02, .10), q(-.15, .03, .22), q(-.17, .02, .33)], [(.055, .03), (.05, .025), (.006, .004)], HIDE2, H, seg=5)
        m.tube([q(.10, .02, .11), q(.16, .02, .22), q(.25, .0, .245), q(.31, -.03, .15)], [(.05, .03), (.058, .026), (.055, .024), (.008, .006)], TAN, 'ear_c', seg=5)
        m.tube([q(.03, -.20, -.078), q(.045, -.31, -.078), q(.075, -.37, -.13), q(.085, -.375, -.24), q(.085, -.37, -.28)], [(.045, .012), (.048, .013), (.050, .013), (.046, .013), (.02, .008)], PINK, ['jaw_c', 'tongue'], seg=6)
    # mouth fire: a burst that grows out of the jaws
    for i, (x, z, l, r, c) in enumerate([(0, .03, .72, .115, F1), (.18, .05, .54, .085, F2), (-.18, .03, .56, .085, F2), (.02, .17, .50, .08, F3)]):
        a, t = q(x * .15, -.27, -.065 + z * .1), q(x, -.27 - l, -.07 + z); d = t - a
        cone('fire_' + k, a, t, r * .5, c, seg=5, mid=2.1, glow={F1: 2.2, F2: 3, F3: 4}[c])

# ---- gear: every head has its own collar
def collar(k, u, r, h, col, **kw):
    a, b = Vector(NM[k]), HEAD[k]; d = (b - a).normalized(); at = a.lerp(b, u)
    m.lathe('neck_%s2' % k, at, [(r * .93, -h), (r, 0), (r * .93, h)], col, seg=8, rot=Pose(Vector((0, 0, 1)).rotation_difference(d)), **kw)
    return at, d
at, d = collar('a', .18, .165, .036, IRON, metal=True)
for i in range(5):
    a = math.radians(-90 + (i - 2) * 48); o = Vector((cos(a), 0, 0)) + (d.cross(Vector((1, 0, 0)))).normalized() * -sin(a) * -1
    o = o if o.y < .3 else -o; cone('neck_a2', at + o * .14, at + o * .26, .032, IRON, seg=4, metal=True)
for i, (x, y, z) in enumerate([(.0, -.60, .98), (.012, -.61, .91), (.0, -.605, .84)]):          # what is left of the chain
    m.ball('neck_a1', (x, y, z), (.042, .018, .048) if i % 2 else (.018, .042, .048), IRON, seg=5, rings=3, metal=True)
at, d = collar('b', .25, .142, .032, LEATHER)
m.lathe('neck_b2', at + Vector((-.05, -.10, -.19)), [(.055, 0), (.045, .02), (.036, .06), (.012, .08)], BRASS, seg=6, metal=True)
m.ball('neck_b2', at + Vector((-.05, -.10, -.195)), .018, NOSE, seg=5, rings=3)
at, d = collar('c', .25, .148, .036, MOSS)
f = rz(24).q
m.tube([at + f @ Vector((-.11, -.09, -.04)), at + f @ Vector((0, -.15, -.09)), at + f @ Vector((.11, -.09, -.04))], [(.02, .05), (.022, .10), (.02, .05)], MOSS, 'neck_c2', seg=5)
cone('neck_c2', at + f @ Vector((0, -.145, -.10)), at + f @ Vector((.02, -.15, -.27)), .075, MOSS)
cone('neck_c2', at + Vector((.02, .10, .12)), at + Vector((.10, .20, .10)), .03, MOSS)
for i in range(12):                                                                                                # landing ring of fire
    a = i * 2 * pi / 12; o = Vector((cos(a), sin(a), 0)); b = Vector((0, -.1, -.05)) + o * .74
    cone('ring', b, b + o * .10 + Vector((-.10 * sin(a), .10 * cos(a), .46 if i % 2 else .30)), .10, (F1, F2, F3)[i % 3], mid=1.15, glow=(2.2, 3, 4)[i % 3])

# ---- posing tools
LEG = {'fl': ('arm_l', 'fore_l', 'paw_l', -.38, (0, 1, 0)), 'fr': ('arm_r', 'fore_r', 'paw_r', -.38, (0, 1, 0)),
       'hl': ('thigh_l', 'shin_l', 'hock_l', .36, (0, -1, 0)), 'hr': ('thigh_r', 'shin_r', 'hock_r', .36, (0, -1, 0))}
def feet(p, air=0.0, **o):
    """Each foot: (dx, dy, dz, tilt[, bend]) from where it stands; the paw turns over its toes. air 1: it hangs from the body instead."""
    for n, (u, l, f, toe, bend) in LEG.items():
        g = o.get(n, (0, 0, 0, 0)); A = m.bones[l][1]; T = Vector((A.x, toe, 0)); par = m.bones[u][2]
        s = 1 if n[1] == 'l' else -1; off = Vector((g[0] * s, g[1], g[2])); arm = rx(g[3]).q @ (A - T)
        tgt = T + off + arm
        if air: tgt = tgt.lerp(m.deltas(p, par)[par] @ (T + off + arm), air)
        b = g[4] if len(g) > 4 else bend; m.reach(p, u, l, tgt, (b[0] * s, b[1], b[2]), last=f, last_pose=rx(g[3]))
    return p
SHUT = {'a': (0, -.044, -.024), 'b': (0, -.006, -.067), 'c': (0, -.044, -.030)}
def look(p, k, off=(0, 0, 0), yaw=0, pitch=0, roll=0, jaw=0, at=None, on=1.0, shut=0, fire=0):
    """Puts one head somewhere, with the neck following (and stretching a little): off from its place on the chest, or towards `at`."""
    d = m.deltas(p, 'chest')['chest']; tgt = d @ HEAD[k] + Vector(off)
    if at: tgt = tgt.lerp(Vector(at) + Vector((0, 0, .03)), on)
    s = {'a': 0, 'b': -1, 'c': 1}[k]; b0 = rz(BASE[k]); bi = rz(-BASE[k])
    q = rz(BASE[k] + yaw) * rx(pitch) * ry(roll) * bi
    n1, n2, h = 'neck_%s1' % k, 'neck_%s2' % k, 'head_' + k
    m.reach(p, n1, n2, tgt, (s * .3, .5, .8), last=h, last_pose=q)
    D = m.deltas(p, n2)[n2]; miss = tgt - D @ HEAD[k]
    if miss.length > .22: miss = miss * (.22 / miss.length)
    p[h] = Pose(p[h].q, D.to_3x3().inverted() @ miss)
    mn = 'mane_' + k                                                                                # fire rises, whichever way the neck points
    if mn in p: p[mn] = Pose(Quaternion().slerp(D.to_quaternion().inverted(), .7) @ p[mn].q, p[mn].loc, p[mn].s)
    p['jaw_' + k] = b0 * rx(-jaw) * bi
    p['lid_' + k] = Pose(loc=(b0.q @ Vector(SHUT[k])) * SIZE[k] * shut)
    if fire > .01: p['fire_' + k] = size(fire)
    return p
def fire(t, sec, heat=1.0, tail=0, lift=0, n=1, ph=0):
    """Flicker of mane, ridge and tail; the tail sways `tail` degrees n times, its end later than its root."""
    f = max(2, round(sec * 3.4)); p = {}
    for i, b in enumerate(('mane_a', 'mane_b', 'mane_c', 'ridge')):
        c = i * .27; p[b] = rx(-9 + 13 * wave(t, c, f)) * ry(12 * wave(t, c + .3, f + i % 2)) * size(min(1, .35 + .65 * heat), min(1, .35 + .65 * heat), heat * (1 + .30 * wave(t, c + .6, f + 1 - i % 2)))
    p['tail1'] = rz(tail * wave(t, ph, n)) * rx(-lift); p['tail2'] = rz(tail * .9 * wave(t, ph - .12, n)) * rx(-lift * .5)
    p['tail3'] = rz(tail * .5 * wave(t, ph - .22, n)) * ry(9 * wave(t, .1, f)) * rx(8 * wave(t, .4, f + 1)) * size(min(1, .35 + .65 * heat), min(1, .35 + .65 * heat), heat * (1 + .22 * wave(t, .7, f)))
    return p
def flap(p, ears=0, c=0, tongue=0, side=0):
    p['ears_b'] = rx(ears); p['ear_c'] = ry(c) * rx(c * .4); p['tongue'] = rx(tongue) * ry(side); return p

# ---- clips
def idle(t):
    b = wave(t, 0, 2); w = wave(t, .15)
    p = merge({'hips': move(.018 * w, 0, -.018 + .010 * b) * ry(1.5 * w), 'chest': rx(1.6 * b) * rz(2 * w)}, fire(t, 4.8, tail=20, n=3))
    feet(p)
    y = track(t, (0, -20), (.12, -20), (.16, 24), (.40, 24), (.44, 2), (.60, -2), (.63, 14), (.80, 14), (.84, -20), (1, -20))
    look(p, 'a', (0, 0, .015 * wave(t, .3, 3)), yaw=y, pitch=-4 + 4 * bump(t, .60, .64, .8), jaw=7 + 4 * wave(t, 0, 20) * bump(t, .38, .5, .7) + 16 * bump(t, .60, .64, .72))
    s = track(t, (0, .15), (.44, 1), (.52, 1.05), (.555, -.5), (.62, -.15), (.75, 0), (1, .15))
    look(p, 'b', (0, -.03 * s, -.22 * s), pitch=-34 * s, roll=10 * s, yaw=14 * bump(t, .56, .62, .9), shut=track(t, (0, .2), (.30, .9), (.52, 1), (.55, -.35), (.68, -.1), (1, .2)), jaw=9 * s if s > 0 else 0)
    look(p, 'c', (0, -.01, .03 * wave(t, .4, 2)), yaw=track(t, (0, 0), (.2, 10), (.30, -34), (.52, -34), (.62, 16), (.86, 16), (1, 0)), roll=track(t, (0, -12), (.24, -12), (.32, 26), (.5, 26), (.6, -16), (.9, -20), (1, -12)),
         pitch=5 * wave(t, .2, 2), jaw=20 + 8 * wave(t, 0, 13), shut=bump(t, .70, .73, .76) + bump(t, .77, .80, .83))
    return flap(p, 30 * s + 22 * bump(t, .54, .60, .72), 10 * wave(t, .1, 13) + 14 * bump(t, .25, .34, .5), 9 * wave(t, .2, 13), 8 * wave(t, 0, 3))

def tread(u, phase, duty, stride, lift, mid=0.0, over=.05, roll=-34):
    """One foot through a stride: even speed on the ground, over the toes at the end, thrown forward in the air."""
    q = (u + phase) % 1.0
    if q < duty: k = q / duty; return (0, mid + lerp(-stride / 2, stride / 2, k), 0, roll * .55 * ramp(k, .6, 1))
    k = (q - duty) / (1 - duty)
    return (0, mid + lerp(stride / 2, -stride / 2, smooth(k)) + over * sin(2 * pi * k), lift * sin(pi * k) ** .8, track(k, (0, roll * .55), (.3, roll * 1.7), (.8, roll * .2), (1, 0)))
WALK, RUN = .62, .46
def walk(t):
    u = (t * 2) % 1; c = 2 * pi * u; w = sin(c)
    p = merge({'hips': move(0, 0, -.035 + .026 * cos(2 * c + .4)) * ry(3 * w) * rz(4 * cos(c)) * rx(2 * sin(2 * c)), 'spine': rz(-4 * cos(c)), 'chest': rz(-3 * cos(c)) * ry(-5 * w) * rx(-3 * sin(2 * c + .5))},
              fire(t, 1.24, tail=16, lift=6, n=2))
    feet(p, **{n: tread(u, ph, .52, .44, .13 if n[0] == 'f' else .10, 0 if n[0] == 'f' else -.02) for n, ph in (('fl', 0), ('hr', 0), ('fr', .5), ('hl', .5))})
    look(p, 'a', (0, -.05, -.05 + .018 * wave(t, .1, 4)), yaw=7 * wave(t, .1), pitch=-5 + 3 * wave(t, .3, 4), jaw=8 + 5 * wave(t, .1, 2))
    look(p, 'b', (0, -.02, -.10 + .05 * wave(t, .55, 2)), yaw=5 * wave(t, .7), pitch=-18 + 12 * wave(t, .42, 2), roll=9 * wave(t, .3), shut=.45 + .4 * wave(t, .2), jaw=5 + 5 * wave(t, .4, 2))
    look(p, 'c', (0, 0, .04 + .045 * wave(t, .80, 2)), yaw=16 * wave(t, .35), pitch=6 + 9 * wave(t, .65, 2), roll=17 * wave(t, .05), jaw=24 + 8 * wave(t, .3, 4))
    return flap(p, 20 * wave(t, .25, 2), 26 * wave(t, .5, 2), 24 * wave(t, .4, 2), 14 * wave(t, .2))
def run(t):
    u = (t * 2) % 1; g = cos(2 * pi * (u - .92)); rock = sin(2 * pi * (u - .12)); z = .068 * cos(4 * pi * (u - .90))
    p = merge({'hips': move(0, .03 * g, -.035 + z) * rx(15 * g + 5 * rock), 'spine': rx(-17 * g), 'chest': rx(-11 * g) * rz(3 * rock)}, fire(t, .92, heat=1.15, tail=9, lift=-16 + 14 * g, n=2))
    p['ridge'] = p['ridge'] * rx(20)
    for k in 'abc': p['mane_' + k] = p['mane_' + k] * rx(24)                                      # the wind lays the fire back
    f = lambda ph, front: tread(u, ph, .26, .46, .20 if front else .17, -.04 if front else -.07, .15, -46)
    feet(p, hl=f(0, 0), hr=f(.91, 0), fr=f(.56, 1), fl=f(.47, 1))
    look(p, 'a', (0, -.12, -.16 - .02 * g), pitch=-3 + 4 * g, jaw=16 + 10 * wave(t, .1, 4), yaw=4 * wave(t))
    look(p, 'b', (0, -.02, -.06 + .06 * wave(t, .62, 2)), pitch=2 + 16 * wave(t, .45, 2), roll=-14 * wave(t, .3), jaw=12 + 12 * wave(t, .3, 2), shut=-.2 - .2 * wave(t))
    look(p, 'c', (.02, -.04, -.02 + .05 * wave(t, .15, 2)), yaw=14 * wave(t, .4), pitch=8 + 10 * wave(t, .95, 2), roll=16 * wave(t, .1), jaw=32 + 9 * wave(t, .6, 2))
    p = flap(p, -30 + 26 * wave(t, .2, 2), -10 + 26 * wave(t, .7, 2), -52 + 22 * wave(t, .5, 2), 25 + 14 * wave(t))
    return p

BITE = {'a': .30, 'c': .48, 'b': .69}
def triple(t):
    st = {k: (bump(t, h - .19, h - .075, h - .005), bump(t, h - .055, h, h + .17)) for k, h in BITE.items()}
    lunge = track(t, (0, 0), (.16, .10), (.30, -.15), (.39, -.07), (.48, -.17), (.58, -.06), (.69, -.16), (.80, -.05), (1, 0)); low = track(t, (0, 0), (.16, -.09), (.30, -.05), (.70, -.06), (1, 0))
    turn = track(t, (0, 0), (.20, 0), (.30, 0), (.39, -9), (.48, 13), (.58, 13), (.69, -15), (.8, -8), (1, 0))
    p = merge({'hips': move(0, lunge, low) * rx(track(t, (0, 0), (.16, 4), (.30, -5), (.8, -4), (1, 0))), 'spine': rz(turn * .4), 'chest': rz(turn) * rx(track(t, (0, 0), (.16, 5), (.30, -5), (1, 0)))}, fire(t, 1.45, heat=1.15, tail=26, lift=10, n=3))
    feet(p, fl=(0, -.12 * ramp(t, .20, .29) * (1 - ramp(t, .84, .95)), .10 * bump(t, .18, .25, .30) + .06 * bump(t, .83, .9, .96), 0))
    for k, (w, o) in st.items():
        a = math.radians(BASE[k] * .55); f = Vector((sin(a), -cos(a), 0)); v = f * (.32 * o - .13 * w); on = o > .85 or t > BITE[k]
        jaw = 46 * bump(t, BITE[k] - .16, BITE[k] - .04, BITE[k] + .015) + (6 if k != 'b' else 0)
        rest = {'a': dict(yaw=0, roll=0), 'b': dict(yaw=22 * bump(t, .3, .44, .62), roll=0), 'c': dict(yaw=-10 * bump(t, .0, .2, .4), roll=14 * bump(t, .5, .7, .95))}[k]
        shake = 16 * wave(t, 0, 9) * bump(t, BITE[k] + .01, BITE[k] + .06, BITE[k] + .16)
        look(p, k, (v.x, v.y, .10 * w - .15 * o), pitch=24 * w - 10 * o, yaw=rest['yaw'] - BASE[k] * .5 * o + shake, roll=rest['roll'] + (20 if k == 'c' else 0) * o, jaw=jaw + (14 * (1 - o) if k == 'c' else 0),
             shut=1.0 * (1 - ramp(t, .44, .50)) * ramp(t, 0, .08) - .35 * bump(t, .46, .55, .9) if k == 'b' else 0, fire=.55 * bump(t, BITE[k] - .012, BITE[k] + .02, BITE[k] + .11))
    return flap(p, 30 * st['b'][0] - 40 * st['b'][1], 24 * wave(t, 0, 4) * bump(t, .1, .5, .95), -40 * st['c'][1] + 30 * st['c'][0], 20 * st['c'][1])

def pounce(t):
    z = track(t, (0, 0), (.20, -.17), (.33, -.20), (.47, .47), (.52, .49), (.63, -.06), (.70, -.18), (.82, -.05), (1, 0)); y = track(t, (0, 0), (.20, .10), (.33, .11), (.47, -.16), (.63, -.05), (1, 0))
    pit = track(t, (0, 0), (.20, -9), (.31, -9), (.41, 26), (.50, 4), (.60, -17), (.70, -3), (.84, 2), (1, 0)); air = ramp(t, .35, .42) * (1 - ramp(t, .55, .625)); wig = wave(t, 0, 14) * bump(t, .10, .22, .33)
    p = merge({'hips': move(.035 * wig, y, z) * rx(pit) * rz(7 * wig), 'spine': rx(track(t, (0, 0), (.25, -8), (.42, 12), (.52, -10), (.66, -4), (1, 0))), 'chest': rx(track(t, (0, 0), (.25, 5), (.42, 8), (.56, -8), (.66, 6), (1, 0))) * rz(-6 * wig)},
              fire(t, 1.4, heat=1 + .3 * air, tail=10, lift=track(t, (0, 0), (.25, 22), (.45, -34), (.58, 24), (.7, 6), (1, 0)), n=2))
    r = bump(t, .34, .46, .60); back = bump(t, .34, .42, .54); tuck = bump(t, .44, .53, .63)
    feet(p, air, fl=(.02 * r, -.30 * r, .20 * r, 16 * r), fr=(.02 * r, -.24 * r, .26 * r, 10 * r), hl=(.03 * r, .20 * back - .20 * tuck, .02 * back + .14 * tuck, -58 * back - 20 * tuck), hr=(.03 * r, .15 * back - .15 * tuck, .05 * back + .17 * tuck, -50 * back - 20 * tuck))
    sq = bump(t, .62, .70, .86)
    look(p, 'a', (0, -.08 * r + .05 * sq, -.13 * bump(t, .05, .25, .40) - .12 * sq), pitch=track(t, (0, 0), (.25, 8), (.45, -8), (.62, 4), (.72, -16), (.84, 6), (1, 0)), jaw=6 + 44 * bump(t, .36, .50, .66))
    look(p, 'b', (-.02 * r, .02, -.10 * bump(t, 0, .25, .38) + .10 * back - .22 * bump(t, .63, .74, .95)), pitch=track(t, (0, 0), (.3, -26), (.42, 24), (.60, 12), (.74, -36), (.9, -6), (1, 0)), shut=track(t, (0, .1), (.3, .9), (.37, -.45), (.62, -.45), (.8, .8), (1, .1)), jaw=30 * bump(t, .36, .48, .68), roll=12 * r)
    look(p, 'c', (.03 * r, 0, -.12 * bump(t, .02, .22, .36) + .05 * r - .17 * bump(t, .62, .69, .84)), yaw=-8 * wig + 12 * r, pitch=track(t, (0, 0), (.25, 10), (.45, 18), (.68, -20), (.78, 12), (1, 0)), roll=-14 * bump(t, 0, .2, .36) + 22 * bump(t, .7, .82, 1), jaw=18 + 26 * r)
    if .60 < t < .985: p['ring'] = size(track(t, (.60, .25), (.72, 1.2), (.98, 1.55))) * rz(40 * t) * move(0, 0, -.62 * ramp(t, .78, .98))
    return flap(p, track(t, (0, 0), (.3, 26), (.45, -45), (.60, 45), (.72, -20), (1, 0)), 30 * r - 30 * sq, -45 * r + 30 * sq, 10)

def breath(t):
    inh = bump(t, .02, .30, .375); out = ramp(t, .345, .40) * (1 - ramp(t, .78, .90)); sh = wave(t, 0, 17) * out
    p = merge({'hips': move(.006 * sh, .11 * inh - .07 * out, .01 * inh - .07 * out) * rx(5 * inh - 3 * out), 'chest': rx(10 * inh - 5 * out + 1.2 * sh) * size(1 + .06 * inh)}, fire(t, 2.5, heat=1 + .45 * inh + .35 * out, tail=9, lift=14 * out - 8 * inh, n=3))
    feet(p)
    def f(a, b): return ramp(t, a, a + .05) * (1 - ramp(t, b - .06, b)) * (1.25 + .20 * wave(t, a, 17))
    fa, fb, fc = f(.375, .80), f(.555, .73), f(.43, .84)
    look(p, 'a', (0, .13 * inh - .13 * out, .06 * inh - .13 * out), pitch=30 * inh - 9 * out, yaw=13 * wave(t, .1, 3) * out, jaw=4 + 9 * inh + 44 * min(1, fa), fire=fa)
    sn = bump(t, .36, .52, .56)                                                                    # Doze wakes in the smoke, and sneezes
    look(p, 'b', (0, .06 * inh + .13 * sn - .11 * min(1, fb), .03 * inh + .12 * sn - .20 * min(1, fb)), pitch=8 * inh + 34 * sn - 14 * min(1, fb), yaw=8 * min(1, fb), jaw=16 * sn + 46 * min(1, fb) + 20 * bump(t, .05, .2, .34), shut=track(t, (0, .1), (.2, .6), (.34, .5), (.42, -.4), (.5, .9), (.72, 1), (.78, -.4), (.9, 0), (1, .1)), fire=fb * 1.15, roll=10 * bump(t, .74, .82, 1))
    look(p, 'c', (0, .08 * inh - .08 * min(1, fc), .10 * inh - .05 * min(1, fc) + .05 * wave(t, .3, 5) * min(1, fc)), pitch=26 * inh + 2 * min(1, fc) + 8 * wave(t, .1, 5) * min(1, fc), yaw=20 * wave(t, .4, 4) * min(1, fc), roll=-16 * inh + 14 * wave(t, 0, 4) * min(1, fc), jaw=12 * (1 - inh) + 42 * min(1, fc), fire=fc)
    return flap(p, -30 * min(1, fb) + 26 * sn, 18 * wave(t, 0, 12) * out, -46 * min(1, fc), 16 * wave(t, 0, 8) * out)

def hit(t):
    k, k2, k3 = bump(t, 0, .20, .9), bump(t, .06, .32, 1), bump(t, .12, .45, 1)
    p = merge({'hips': move(.03 * k, .10 * k, -.07 * k) * rx(6 * k) * rz(-5 * k), 'chest': rx(9 * k) * rz(-10 * k) * ry(5 * k)}, fire(t, .5, heat=1 - .45 * k, tail=24, lift=-26 * k, n=1)); feet(p, fr=(0, .08 * k, .07 * k, -20 * k))
    look(p, 'a', (0, .09 * k, .02 * k), pitch=28 * k, yaw=-16 * k, jaw=6 + 34 * k)
    look(p, 'b', (.02, .06 * k2, .08 * k2), pitch=20 * k2, yaw=24 * k2, roll=-24 * k2, shut=-.45 * k2, jaw=24 * k2)
    look(p, 'c', (0, .05 * k3, -.10 * k3), pitch=-14 * k3, yaw=-26 * k3, roll=34 * k3, shut=min(1, 1.3 * k3), jaw=16 + 22 * k3)
    return flap(p, -34 * k2, 44 * k3, 34 * k3, -30 * k3)

SPLAY = (.6, .5, .6)
def death(t):
    f = track(t, (0, 0), (.12, .10), (.28, .8), (.34, .72), (.42, .80), (1, .80)); r = ramp(t, .30, .52); jolt = bump(t, .50, .54, .62)
    z = -.10 * ramp(t, .08, .28) - .455 * r + .035 * jolt; pit = track(t, (0, 0), (.12, 6), (.29, -21), (.36, -21), (.53, 5), (1, 5))
    out = ramp(t, .32, .54); ember = track(t, (0, 1), (.15, 1.2), (.60, .55), (.85, .30), (1, .22))
    p = merge({'hips': move(0, .05 * f, z) * rx(pit), 'chest': rx(track(t, (0, 0), (.3, 5), (.54, -3), (1, -3)))}, fire(t, 2.3, heat=ember, tail=14 * (1 - ramp(t, .4, .7)), lift=track(t, (0, 0), (.3, 20), (.62, -52), (.68, -44), (.74, -52), (1, -52)), n=2))
    k = ramp(t, .16, .34)
    feet(p, fl=(.10 * k + .10 * out, -.05 * k - .20 * out, 0, 0, SPLAY), fr=(.10 * k + .06 * out, .04 * k - .12 * out, 0, 0, SPLAY), hl=(.13 * out, .60 * out, .06 * out + .05 * bump(t, .32, .42, .54), -115 * out, (.5, -1, .2) if out else (0, -1, 0)), hr=(.09 * out, .50 * out, .06 * out + .05 * bump(t, .34, .45, .54), -115 * out, (.5, -1, .2) if out else (0, -1, 0)))
    c, b = track(t, (.28, 0), (.50, 1), (.55, .90), (.60, 1), (1, 1)), track(t, (.36, 0), (.60, 1), (.64, .94), (.69, 1), (1, 1)); a = track(t, (.70, 0), (.84, 1), (.875, .92), (.915, 1), (1, 1))
    up = bump(t, .50, .64, .82)                                                                    # Snarl gives up last
    look(p, 'a', (.02 * wave(t, 0, 7) * up, 0, .07 * up - .10 * bump(t, .25, .45, .62)), at=(.03, -.80, .20), on=a, pitch=track(t, (0, 0), (.1, 22), (.32, -10), (.62, 34), (.74, 24), (.86, -6), (1, -4)), yaw=10 * wave(t, 0, 3) * up, roll=9 * a, jaw=8 + 34 * up + 5 * a, shut=ramp(t, .88, .97))
    look(p, 'b', at=(-.52, -.64, .20), on=b, pitch=track(t, (0, 0), (.15, 14), (.5, -20), (.62, -5), (1, -5)), roll=16 * b, yaw=-12 * b, shut=ramp(t, .30, .5), jaw=6 * b)
    look(p, 'c', at=(.54, -.62, .215), on=c, pitch=track(t, (0, 0), (.15, 20), (.4, -10), (.55, 0), (1, 0)), roll=62 * c, yaw=12 * c, shut=ramp(t, .5, .56), jaw=18 + 8 * c)
    return flap(p, 14 * bump(t, .2, .4, .6) - 60 * b, -30 * c, 20 * c, 46 * c)

def sleep(t):
    b = wave(t, 0, 2); tw = wave(t, 0, 16) * bump(t, .52, .6, .7); C = Vector((0, .1, 0))
    def cu(x, y, z, a=24): return tuple(C + rz(a).q @ (Vector((x, y, z)) - C))                    # the whole hound lies in a bow
    p = merge({'hips': move(.06, -.04, -.545 + .008 * b) * rx(4.5) * rz(-22), 'spine': size(1 + .012 * b) * rz(24), 'chest': rz(22)}, fire(t, 6, heat=.25, tail=4, n=1))
    p['tail1'] = p['tail1'] * rx(40) * rz(62); p['tail2'] = p['tail2'] * rz(58) * rx(16)
    feet(p, fl=(.16, -.10 + .02 * tw, .012 * max(0, tw), 0, (.6, .8, .5)), fr=(-.12, -.16, 0, 0, (.6, .8, .5)), hl=(.14, -.10, .012, 50, (.5, -1, .7)), hr=(-.06, .02, .012, 50, (.5, -1, .7)))
    g = bump(t, .30, .36, .48)
    look(p, 'a', at=cu(0, -.76, .235 + .010 * wave(t, .1, 2)), pitch=-4 + 3 * g, yaw=26 + 5 * wave(t, 0, 24) * g, roll=-7, jaw=2 + 9 * g, shut=1 - .35 * g)
    e = bump(t, .12, .3, .46) + bump(t, .62, .8, .96)
    look(p, 'b', at=cu(-.52, -.66, .20 + .022 * wave(t, .75, 2)), pitch=-5 + 4 * wave(t, .75, 2), roll=10, yaw=26, jaw=3 + 11 * e, shut=1, fire=.30 * e)
    look(p, 'c', at=cu(.52, -.64, .22), pitch=2, roll=66 + 3 * wave(t, .4), yaw=26, jaw=17 + 5 * tw + 3 * wave(t, .4), shut=1)
    return flap(p, -62 + 5 * wave(t, .7, 2), -22 + 16 * tw, 10 + 7 * tw, 48)

def eat(t):
    u = wave(t, 0, 1); tug = bump(t, .30, .42, .52) + bump(t, .52, .62, .72)
    p = merge({'hips': move(0, .05 + .03 * tug, -.05) * rx(-12 + 2 * tug), 'chest': rx(-6) * rz(2 * u)}, fire(t, 2.4, heat=.65, tail=26, lift=12, n=4)); feet(p, fl=(.03, -.05, 0, 0), fr=(.03, -.02, 0, 0))
    look(p, 'a', at=(0, -.76 + .07 * tug, .47 + .09 * tug), pitch=-38 + 14 * tug, yaw=15 * wave(t, 0, 7) * min(1, tug), jaw=12 + 11 * wave(t, 0, 6) * (1 - min(1, tug)))
    s = bump(t, .55, .75, .95)
    look(p, 'b', at=(-.42, -.72, .44 + .10 * s), pitch=-36 + 16 * s, yaw=10, roll=9 * wave(t, .3), jaw=9 + 9 * wave(t, .2, 3), shut=.35 + .55 * s)
    g = bump(t, .06, .22, .40)
    look(p, 'c', at=(.42, -.72, .52 + .36 * g + .03 * wave(t, 0, 9) * (1 - g)), pitch=-38 + 74 * g, yaw=-10, roll=12 * g, jaw=20 + 16 * wave(t, 0, 9), shut=min(1, 1.4 * g))
    return flap(p, 16 + 10 * wave(t, 0, 3), 22 * wave(t, .2, 9), 24 + 24 * wave(t, .3, 9), 16 * wave(t, 0, 4))

def work(t):
    """Bellows of the forge: the heads blow in turn, Doze mostly smoke."""
    def puff(c): x = (t - c) % 1; return bump(x, .0, .17, .25), bump(x, .20, .27, .47)
    q = {'a': puff(0), 'b': puff(.333), 'c': puff(.667)}; o = sum(v[1] for v in q.values()); i = sum(v[0] for v in q.values())
    p = merge({'hips': move(0, .05 * i - .05 * o, -.05 - .02 * o) * rx(-3), 'chest': rx(3 * i - 4 * o) * rz(8 * (q['c'][1] - q['b'][1]))}, fire(t, 2.7, heat=1 + .2 * i, tail=14, n=3)); feet(p, fl=(0, -.06, 0, 0), fr=(0, .05, 0, 0))
    for k, (w, e) in q.items():
        g = e * (1 if k != 'b' else .5)
        look(p, k, (0, .08 * w - .11 * e, .07 * w - .20 * e), pitch=24 * w - 22 * e - 6, yaw=-BASE[k] * .7 * e + (8 * wave(t, .2, 4) if k == 'a' else 0) * (1 - e), roll=14 * wave(t, .3, 2) * (1 - w - e) if k == 'c' else 0,
             jaw=5 + 8 * w + 34 * e + (12 if k == 'c' else 0) * (1 - w), shut=.55 - .5 * w + .3 * e if k == 'b' else 0, fire=.95 * g)
    return flap(p, 18 * q['b'][0] - 26 * q['b'][1], 12 * wave(t, 0, 6), -40 * q['c'][1] + 8 * wave(t, 0, 6), 8)

def carried(t):
    s = wave(t); p = merge({'root': move(-.04 * s, 0, 0) * ry(5 * s), 'hips': move(0, 0, .40 + .02 * wave(t, 0, 2)) * rx(20 + 4 * wave(t, .2, 2)) * rz(6 * wave(t, .3)), 'spine': rx(-8), 'chest': rx(-4) * rz(-7 * wave(t, .3))}, fire(t, 1.8, tail=30, lift=-24, n=3))
    kick = lambda ph, a: (0, .20 * wave(t, ph, 3) * a, .02 + .10 * wave(t, ph + .25, 3) * a, -42 + 26 * wave(t, ph + .3, 3))
    feet(p, 1.0, fl=kick(0, 1), fr=kick(.45, 1.1), hl=kick(.3, 1.1), hr=kick(.8, 1))
    look(p, 'a', (0, .05, .05), pitch=38 + 12 * wave(t, 0, 3), yaw=24 * wave(t, .1, 2), jaw=22 + 20 * wave(t, .3, 5))
    look(p, 'b', (.02, .02, -.27 + .02 * wave(t, .4, 2)), pitch=-48, yaw=10 * wave(t, .6), roll=8 * wave(t, .9), shut=.85, jaw=7)
    look(p, 'c', (0, 0, .03 * wave(t, .2, 3)), pitch=8 * wave(t, .7, 3), yaw=22 * wave(t, .45, 2), roll=26 * wave(t, .1, 1), jaw=30 + 9 * wave(t, 0, 6))
    return flap(p, 40 + 14 * wave(t, .1), 30 * wave(t, 0, 3), 26 * wave(t, .5, 3), 20 * wave(t))

def cheer(t):
    """Snarl howls, Wag licks Snarl's cheek, Doze falls asleep and starts up again: the hind end dances by itself."""
    h = abs(wave(t, 0, 2)); wg = wave(t, 0, 4); up = lambda ph: max(0, wave(t, ph, 2))
    p = merge({'hips': move(.05 * wg, .02, -.05 + .02 * h) * rz(9 * wg) * rx(3 + 5 * h), 'spine': rz(-8 * wg), 'chest': rx(3 + 5 * h) * rz(-4 * wg)}, fire(t, 2.2, heat=1.25, tail=44, lift=16, n=4, ph=.2))
    feet(p, fl=(.02, -.10 * up(0), .22 * up(0), -30 * up(0)), fr=(.02, -.10 * up(.5), .22 * up(.5), -30 * up(.5)))
    hw = ramp(t, .04, .14) * (1 - ramp(t, .86, .98)); lk = .5 + .5 * wave(t, .1, 5); on = bump(t, .10, .5, .95) ** .4 if .10 < t < .95 else 0
    look(p, 'a', (-.04 * on, .07 * hw, .05 * hw), pitch=50 * hw + 3 * wave(t, 0, 12), yaw=-6 * on, roll=-9 * on * lk, jaw=8 + 24 * hw + 5 * wave(t, 0, 12) * hw)
    look(p, 'c', (-.10 * on, .0, .05 * on + .09 * on * lk), pitch=14 * on + 20 * lk * on, yaw=-64 * on, roll=16, jaw=24 + 12 * lk)
    s = track(t, (0, 0), (.55, 1), (.62, 1), (.68, -.6), (.80, -.3), (1, 0))
    look(p, 'b', (0, -.02 * s, -.24 * s), pitch=-40 * s, roll=12 * s, yaw=16 * bump(t, .65, .75, 1), shut=track(t, (0, .1), (.4, 1), (.62, 1), (.67, -.45), (.85, -.4), (1, .1)), jaw=22 * bump(t, .64, .70, .9))
    return flap(p, 26 * s, 24 * wg, 20 - 74 * lk * on, 8)

def spawn(t):
    z = track(t, (0, -2.6), (.10, -2.1), (.36, .36), (.42, .40), (.54, -.04), (.61, -.17), (.72, -.02), (1, 0)); pit = track(t, (0, 42), (.2, 42), (.40, 10), (.52, -12), (.61, -2), (1, 0)); air = 1 - ramp(t, .46, .54)
    sh = wave(t, 0, 11) * bump(t, .66, .76, .92); r = bump(t, .02, .22, .54)
    p = merge({'hips': move(0, .30 * (1 - ramp(t, .1, .45)), z) * rx(pit) * ry(5 * sh), 'chest': ry(-8 * sh) * rx(-4 * bump(t, .5, .6, .75))}, fire(t, 1.9, heat=1 + .5 * r + .3 * bump(t, .66, .76, .9), tail=14, lift=track(t, (0, -40), (.4, -30), (.55, 24), (.7, 0), (1, 0)), n=3))
    feet(p, air, fl=(0, -.20 * r, .16 * r, 0), fr=(0, -.10 * r, .22 * r, -20 * r), hl=(0, .16 * r, -.02 * r, -46 * r), hr=(0, .08 * r, .06 * r, -46 * r))
    sq = bump(t, .54, .62, .74); roar = bump(t, .70, .80, .96)
    look(p, 'a', (0, .04 * roar, -.12 * sq + .04 * roar), pitch=-10 * sq + 22 * roar, yaw=5 * sh, jaw=6 + 40 * roar + 24 * r, fire=.8 * roar)
    look(p, 'b', (0, 0, -.20 * bump(t, .53, .65, .86)), pitch=-30 * bump(t, .53, .65, .86) + 14 * r, shut=track(t, (0, -.3), (.55, -.3), (.7, .9), (.82, .9), (.9, 0), (1, .1)), roll=24 * wave(t, .3, 11) * bump(t, .66, .76, .92))
    look(p, 'c', (0, 0, -.16 * bump(t, .55, .635, .76)), pitch=16 * r - 16 * sq, roll=30 * wave(t, .6, 11) * bump(t, .64, .74, .9) , yaw=14 * r, jaw=18 + 18 * r)
    k = ramp(t, 0, .14); p['ring'] = size(max(.001, 1.25 * k)) * rz(-60 * t) * move(0, 0, -.62 * ramp(t, .46, .72)) if t < .74 else size(.001)
    return flap(p, 40 * wave(t, .1, 11) * bump(t, .66, .76, .92) + 30 * sq, 40 * sh, 40 * sh - 40 * r, 30 * sh)

m.clip('idle', 4.8, idle)
m.clip('walk', 2 * WALK, walk, speed=.44 / (.52 * WALK)); m.clip('run', 2 * RUN, run, speed=.46 / (.26 * RUN))
m.clip('attack_a', 1.45, triple); m.clip('attack_b', 1.4, pounce); m.clip('special', 2.5, breath)
m.clip('hit', .5, hit); m.clip('death', 2.3, death); m.clip('sleep', 6.0, sleep); m.clip('eat', 2.4, eat)
m.clip('work', 2.7, work); m.clip('carried', 1.8, carried); m.clip('cheer', 2.2, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Triple bite', 'melee', [round(BITE[k] * 1.45, 2) for k in 'acb'], 1.5, F3, radius=.6, bone='head_a', at=tup(P('a', 0, -.36, -.06)), about='Snarl bites first, Wag second, and Doze when it has woken up.')
m.attack('attack_b', 'Pounce', 'leap', .87, 5.0, F1, damage='fire', radius=1.3, effect='stun', bone='ring', at=(0, -.4, .04), about='Wiggles its rump, leaps on the prey and lands in a ring of fire.')
m.attack('special', 'Three-way fire breath', 'cone', [1.05, 1.45, 1.85], 4.0, F2, damage='fire', radius=2.2, effect='burn', bone='head_a', at=tup(P('a', 0, -.40, -.07)), about='Snarl aims, Wag sprays everywhere, Doze sneezes.')
m.done()
