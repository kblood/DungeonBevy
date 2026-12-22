"""Dawnpriest: a round, rosy priest in the colours of the sunrise. A sun disc shines behind his head, he hits with a sun
on a stick, and the censer at its chain never hangs still."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
from forge import _skin

WHITE, DAWN, CORAL, SAFF, GOLD, SUN = '#fff6e2', '#ff8f63', '#f2563f', '#ffb428', '#f3b32f', '#ffe06a'
SKIN, ROSE, HAIR, WOOD, DARK = '#f3b896', '#ec7f6b', '#a3501f', '#8a5128', '#4a1a1c'
HEAD, KNEE = 1.08, .35
m = Model('dawnpriest', 'Dawnpriest', height=1.6, side='hero', about='Friendly, round and never out of breath for a hymn. Keeps the other heroes on their feet, so catch him first.')

# ---- bones
G = (.55, -.235)                              # axis of the grips
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, 0, .46), (0, 0, .66), 'root')
m.bone('belly', (0, -.02, .66), (0, -.34, .62), 'hips')
m.bone('chest', (0, 0, .78), (0, 0, 1.0), 'hips')
m.bone('head', (0, -.02, 1.09), (0, -.04, 1.35), 'chest')
m.bone('halo', (0, .15, 1.20), (0, .20, 1.45), 'head')
m.bone('eyes', (0, -.24, 1.325), (0, -.24, 1.38), 'head')
m.bone('lids', (0, -.24, 1.325), (0, -.24, 1.38), 'head', hidden=True)
m.bone('brow', (0, -.24, 1.39), (0, -.24, 1.44), 'head')
m.bone('mouth', (0, -.25, 1.215), (0, -.25, 1.17), 'head')
m.bones_lr('arm', (.31, 0, .98), (.52, .05, .80), 'chest')
m.bones_lr('fore', (.52, .05, .80), (.55, -.17, .68), 'arm')
m.bones_lr('hand', (.55, -.17, .68), (.55, -.28, .68), 'fore')
m.bone('mace', (-G[0], G[1], .68), (-G[0], G[1], 1.0), 'hand_r')
m.bone('glow', (-G[0], G[1], 1.20), (-G[0], G[1], 1.35), 'mace', hidden=True)
m.bone('cens1', (*G, .64), (*G, .47), 'hand_l')
m.bone('cens2', (*G, .47), (*G, .30), 'cens1')
m.bone('puff1', (*G, .36), (*G, .5), 'cens2', hidden=True)
m.bone('puff2', (*G, .36), (*G, .5), 'cens2', hidden=True)
m.bones_lr('leg', (.16, 0, .42), (.17, -.04, .24), 'hips')
m.bones_lr('shin', (.17, -.04, .24), (.17, .01, .07), 'leg')
m.bones_lr('foot', (.17, .01, .07), (.17, -.14, .04), 'shin')
m.bone('hem_b', (0, .10, .52), (0, .30, .16), 'hips')
m.bone('cake', (-G[0], G[1], .76), (-G[0], G[1], .9), 'hand_r', hidden=True)
m.bone('circle', (0, 0, .01), (0, 0, .2), 'root', hidden=True)
m.bone('rays', (0, 0, .01), (0, 0, .3), 'root', hidden=True)

# ---- helpers for shapes
def cube(bone, at, s, color, rot=None, taper=1.0, **kw):
    """Plain box, 12 triangles."""
    q = rot.q if rot else Quaternion(); x, y, z = (k / 2 for k in s)
    v = [(a * x * k, b * y * k, c * z) for c, k in ((-1, 1), (1, taper)) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw([Vector(at) + q @ Vector(p) for p in v], [[3, 2, 1, 0], [4, 5, 6, 7]] + [[i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i] for i in range(4)], bone, color, **kw)
def cloth(rings, wf, color, seg=14, rag=None, arc=None, off=0.0, **kw):
    """Rings from low to high: (z, y, half width, half depth). arc: only from one angle to another, front is -90.
    rag(angle) moves the lowest ring up or down."""
    v = []; full = arc and abs(arc[1] - arc[0]) >= 360; n = seg if not arc else seg + 1
    for i, (z, cy, a, b) in enumerate(rings):
        for j in range(n):
            an = 2 * pi * j / seg if not arc else math.radians(lerp(arc[0], arc[1], j / seg))
            v.append((cos(an) * (a + off), cy + sin(an) * (b + off), z + (rag(math.degrees(an) % 360, i) if rag else 0)))
    if arc: f = [[i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j] for i in range(len(rings) - 1) for j in range(seg)]
    else:
        lo, hi = rings[0], rings[-1]; v = [(0, lo[1], lo[0] + min(.18, (hi[0] - lo[0]) * .6))] + v + [(0, hi[1], hi[0])]; f = _skin(len(rings), seg)
    n0 = len(m.v); m.raw(v, f, [wf(*p) for p in v] if callable(wf) else wf, color, **kw)
    if not arc: m.c[n0] = tuple(c * .15 for c in m.c[n0])                    # dark inside
def star(bone, at, r, color, rot=None, inner=.46, th=.022, n=5, spin=0, **kw):
    """Star of n points in the XZ plane, 20 triangles for five points."""
    o = [((r if i % 2 == 0 else r * inner) * cos(pi / 2 + spin + i * pi / n), (r if i % 2 == 0 else r * inner) * sin(pi / 2 + spin + i * pi / n)) for i in range(2 * n)]
    q = rot.q if rot else Quaternion(); k = len(o) + 1; o = [(0, 0)] + o
    v = [(x, sg * th * (.5 if i == 0 else .15), z) for sg in (-1, 1) for i, (x, z) in enumerate(o)]
    fc = [[0, i, i % (k - 1) + 1] for i in range(1, k)]; fc += [[k + a, k + c, k + b] for a, b, c in fc]
    m.raw([Vector(at) + q @ Vector(p) for p in v], fc, bone, color, **kw)
def thorn(bone, a, b, r, color, seg=4, **kw): m.tube([a, b], [r, r * .05], color, bone, seg=seg, **kw)
def bands(path, radii, colors, bones, n, seg=8, **kw):
    """A tube cut in n rings of changing colour."""
    P = [Vector(p) for p in path]; ln = [0]
    for a, b in zip(P, P[1:]): ln.append(ln[-1] + (b - a).length)
    def at(d):
        for i in range(len(P) - 1):
            if d <= ln[i + 1] or i == len(P) - 2: k = clamp((d - ln[i]) / (ln[i + 1] - ln[i])); return P[i].lerp(P[i + 1], k), lerp(radii[i], radii[i + 1], k)
    for i in range(n):
        d0, d1 = ln[-1] * i / n, ln[-1] * (i + 1) / n; (a, ra), (b, rb) = at(d0), at(d1); k = (i + .5) / n; e = 1.0 if i % 2 else 1.05
        m.tube([a, b], [ra * e, rb * e], colors[i % len(colors)], bones[min(int(k * len(bones)), len(bones) - 1)], seg=seg, cap=i in (0, n - 1), **kw)
def flat_ring(bone, r0, r1, n, color, z=.015, at=(0, 0), **kw):
    v = [(at[0] + r * cos(2 * pi * j / n), at[1] + r * sin(2 * pi * j / n), z) for r in (r0, r1) for j in range(n)]
    m.raw(v, [[j, n + j, n + (j + 1) % n, (j + 1) % n] for j in range(n)], bone, color, **kw)
def fist(s, at, r, color, thumb):
    """Closed hand around an upright grip; s is _l or _r."""
    x = 1 if s == '_l' else -1; a = Vector(at)
    m.box('hand' + s, a + Vector((x * r * .25, r * .15, 0)), (r * 1.7, r * 1.7, r * 2.1), color, bevel=.3)
    for i in range(4):
        z = (i - 1.5) * r * .5
        m.tube([a + Vector((x * r * 1.05, r * .1, z)), a + Vector((x * r * .85, -r * .95, z)), a + Vector((-x * r * .5, -r * 1.0, z))], [r * .32, r * .34, r * .26], thumb, 'hand' + s, seg=4)
    m.tube([a + Vector((-x * r * .7, r * .5, r * .7)), a + Vector((-x * r * .95, -r * .5, r * .95)), a + Vector((-x * r * .1, -r * 1.1, r * .9))], [r * .36, r * .36, r * .24], thumb, 'hand' + s, seg=4)
def disc(bone, at, r, color, n=12, th=.02, rot=None, **kw):
    q = rot.q if rot else Quaternion(); v = [Vector(at) + q @ Vector((r * cos(2 * pi * j / n), y, r * sin(2 * pi * j / n))) for y in (-th / 2, th / 2) for j in range(n)]
    m.raw(v, [list(range(n)), list(reversed(range(n, 2 * n)))] + [[j, n + j, n + (j + 1) % n, (j + 1) % n] for j in range(n)], bone, color, **kw)

# ---- robe: white, with the dawn at its hem
def robew(x, y, z):
    leg = smooth((.50 - z) / .34) * .74; s = smooth(.5 + x / .36); b = clamp(y / .30) * .85; up = smooth((z - .66) / .26); be = clamp((-y - .06) / .3) * bump(z, .30, .62, .96) * .9
    r = 1 - leg; return {'leg_l': leg * s * (1 - b), 'leg_r': leg * (1 - s) * (1 - b), 'hem_b': leg * b, 'chest': r * up * (1 - be), 'belly': r * be, 'hips': r * (1 - up) * (1 - be) + 1e-4}
ROBE = [(.115, .02, .37, .34), (.24, .01, .405, .375), (.45, -.01, .43, .41), (.66, -.03, .43, .43), (.84, -.02, .385, .375), (.98, 0, .29, .25), (1.08, -.01, .15, .14)]
cloth(ROBE, robew, '#f7ead2', color2=WHITE, seg=14, shade=.06)
for i in range(15): m.c[i] = rgb('#5a2f2a')                                # dark under the hem
cloth([ROBE[0], (.18, .015, .388, .357), ROBE[1]], robew, CORAL, color2=DAWN, seg=14, arc=(0, 360), off=.010)
cloth([ROBE[1], (.275, .008, .409, .381)], robew, GOLD, seg=14, arc=(0, 360), off=.016)
for a in ((-107, -97), (-83, -73)): cloth([(.275, .008, .409, .381), ROBE[2], ROBE[3]], robew, CORAL, seg=1, arc=a, off=.014)        # stole
# ---- chasuble, a wide oval of saffron
def chasw(x, y, z):
    a = clamp((abs(x) - .22) / .26) * .62; be = clamp((-y - .10) / .3) * clamp((.98 - z) / .3) * .85; lo = clamp((.74 - z) / .3) * .5
    w = {'belly': be * (1 - a), 'hips': (1 - be) * (1 - a) * lo, 'chest': (1 - be) * (1 - a) * (1 - lo) + 1e-4}
    if a: w['arm_l' if x > 0 else 'arm_r'] = a
    return w
def drop(k):
    def f(an, i): c = cos(math.radians(an)) ** 2; return k[i] * (.15 * c - .15 * (1 - c))
    return f
CH = [(.62, -.02, .505, .47), (.80, -.02, .475, .445), (.98, 0, .355, .315), (1.095, -.01, .16, .15)]
cloth(CH, chasw, SAFF, seg=14, arc=(0, 360), rag=drop((1, .45, .1, 0)), color2='#ffc84a')
cloth([CH[0], (.675, -.02, .497, .464)], chasw, CORAL, seg=14, arc=(0, 360), rag=drop((1, 1)), off=.012)
m.lathe('chest', (0, -.01, 1.065), [(.165, 0), (.185, .02), (.18, .05), (.15, .065)], CORAL, seg=12)               # collar
for bn, y, z, q, sg in (('belly', -.480, .735, rx(-7), 1), ('chest', .452, .775, rx(9), -1)):                                  # sun on belly and back
    star(bn, (0, y, z), .165, WHITE, rot=q, n=12, inner=.64, th=.035); disc(bn, (0, y - sg * .012, z), .085, CORAL, n=10, th=.028, rot=q)
    disc(bn, (0, y - sg * .026, z), .050, SUN, n=8, th=.02, rot=q, glow=1.2)

# ---- arms with wide sleeves
m.tube([(.28, 0, .99), (.41, .03, .90), (.52, .05, .80), (.535, -.04, .752), (.546, -.115, .712)], [.095, .10, .105, .125, .150], WHITE, ['arm_l', 'arm_l', 'fore_l'], seg=9, mirror=True)
m.tube([(.543, -.100, .720), (.549, -.132, .702)], [.156, .160], CORAL, 'fore_l', seg=9, mirror=True)
m.tube([(.54, -.06, .74), (.55, -.17, .68)], [.052, .048], SKIN, 'fore_l', seg=6, mirror=True)
for s, k in (('_l', 1), ('_r', -1)): fist(s, (k * G[0], G[1], .68), .058, SKIN, '#e8a482')
# ---- legs and sandals
m.tube([(.16, 0, .42), (.17, -.04, .24), (.17, .01, .07)], [.085, .07, .055], SKIN, ['leg_l', 'shin_l'], seg=6, mirror=True)
m.ball('foot_l', (.17, -.055, .058), (.070, .125, .048), SKIN, seg=7, rings=4, mirror=True); cube('foot_l', (.17, -.055, .014), (.155, .28, .028), WOOD, mirror=True)
m.tube([(.10, -.08, .03), (.17, -.10, .112), (.24, -.08, .03)], .016, CORAL, 'foot_l', seg=4, mirror=True)

# ---- head
m.ball('head', (0, -.05, 1.30), (.205, .20, .195), SKIN, seg=10, rings=7)
m.ball('head', (0, -.085, 1.205), (.195, .175, .115), SKIN, seg=10, rings=5)
m.ball('head', (0, -.075, 1.130), (.150, .145, .070), '#e8a482', seg=8, rings=4)                                       # second chin
m.ball('head', (.125, -.205, 1.250), (.062, .045, .052), ROSE, seg=7, rings=4, mirror=True)
m.ball('head', (0, -.262, 1.280), (.048, .050, .044), ROSE, seg=7, rings=5)
m.ball('head', (.205, -.03, 1.285), (.032, .048, .060), SKIN, seg=6, rings=4, mirror=True)
m.ball('eyes', (.080, -.228, 1.332), (.040, .028, .046), '#ffffff', seg=7, rings=5, mirror=True)
m.ball('eyes', (.076, -.254, 1.330), (.021, .012, .028), '#2b160f', seg=6, rings=4, mirror=True)
m.tube([(.036, -.250, 1.318), (.080, -.262, 1.348), (.124, -.236, 1.318)], .011, DARK, 'lids', seg=4, mirror=True)           # eyes shut, happy
m.tube([(.030, -.250, 1.398), (.080, -.248, 1.420), (.140, -.205, 1.398)], [.012, .021, .008], HAIR, 'brow', seg=5, mirror=True)
m.plate('mouth', [(-.092, .022), (-.062, -.026), (0, -.050), (.062, -.026), (.092, .022), (0, .006)], .03, DARK, at=(0, -.258, 1.200))
m.plate('mouth', [(-.076, .015), (-.044, -.008), (0, -.018), (.044, -.008), (.076, .015), (0, .002)], .03, '#ffffff', at=(0, -.266, 1.203))
for i in range(9):                                                                                                     # wreath of curls
    a = math.radians(-14 + i * 208 / 8); m.ball('head', (.195 * cos(a), -.03 + .185 * sin(a), 1.355 - .05 * sin(a) + .02 * (i % 2)), .060 + .010 * (i % 2), HAIR, seg=6, rings=3)
m.lathe('head', (0, -.03, 1.445), [(.150, -.02), (.158, .01), (.135, .055), (.075, .085), (.02, .095)], CORAL, seg=10); m.lathe('head', (0, -.03, 1.432), [(.150, 0), (.166, .012), (.160, .034), (.148, .036)], GOLD, seg=10)
m.ball('head', (0, -.03, 1.550), .030, SUN, seg=6, rings=4)
# ---- sun disc behind the head
q = rx(12); hc = Vector((0, .205, 1.38)); RAD = lambda a, r, y=0: hc + q.q @ Vector((r * cos(a), y, r * sin(a)))
disc('halo', hc, .285, '#ffd45e', n=16, th=.014, rot=q); disc('halo', hc, .235, '#fff0b8', n=14, th=.022, rot=q); disc('halo', hc - Vector((0, -.004, 0)), .150, SAFF, n=10, th=.036, rot=q)
m.tube([RAD(2 * pi * i / 16, .290) for i in range(17)], [(.030, .022)] * 17, GOLD, 'halo', seg=4, metal=True)
for i in range(14):
    a = 2 * pi * (i + .5) / 14; L = .165 if i % 2 else .105
    thorn('halo', RAD(a, .300), RAD(a, .300 + L), .050 if i % 2 else .040, GOLD if i % 2 else CORAL, metal=bool(i % 2))
m.tube([(0, .10, 1.24), (0, .19, 1.30)], .03, GOLD, 'halo', seg=4, metal=True)

# ---- mace: a sun on a stick
X, Y = -G[0], G[1]; SC = Vector((X, Y, 1.20))
m.tube([(X, Y, .47), (X, Y, 1.12)], [.026, .024], WOOD, 'mace', seg=7); m.ball('mace', (X, Y, .455), .042, GOLD, seg=6, rings=4, metal=True)
for z in (.52, .80, .90): m.lathe('mace', (X, Y, z), [(.030, 0), (.036, .015), (.030, .03)], GOLD, seg=6, metal=True)
m.tube([(X, Y, .56), (X, Y, .78)], [.032, .032], CORAL, 'mace', seg=6)
m.lathe('mace', (X, Y, 1.07), [(.028, 0), (.058, .03), (.060, .05), (.04, .07)], GOLD, seg=8, metal=True)
m.ball('mace', SC, .092, SUN, seg=9, rings=7, glow=1.6)
for i in range(10):
    a = 2 * pi * i / 10 + pi / 2; o = Vector((cos(a), 0, sin(a)))
    if i != 5: thorn('mace', SC + o * .075, SC + o * (.215 if i % 2 == 0 else .165), .038, GOLD, metal=True)
for o in (Vector((0, -1, 0)), Vector((0, 1, 0))): thorn('mace', SC + o * .075, SC + o * .17, .038, GOLD, metal=True)
# ---- censer
cx, cy = G
m.tube([(cx, cy, z) for z in (.66, .61, .585, .55, .52, .49, .46, .43)], [.008, .020, .008, .020, .008, .020, .008, .022], GOLD, ['cens1', 'cens1', 'cens2'], seg=4, metal=True)
for i in range(3):
    a = 2 * pi * i / 3 + .5; m.tube([(cx, cy, .43), (cx + .075 * cos(a), cy + .075 * sin(a), .335)], .007, GOLD, 'cens2', seg=3, metal=True)
m.lathe('cens2', (cx, cy, .215), [(.045, 0), (.050, .012), (.024, .028), (.075, .055), (.098, .095), (.092, .125)], GOLD, seg=9, metal=True)
m.lathe('cens2', (cx, cy, .335), [(.072, 0), (.072, .014)], CORAL, seg=9, glow=2.5)
m.lathe('cens2', (cx, cy, .347), [(.095, 0), (.080, .030), (.045, .058), (.012, .075)], GOLD, seg=9, metal=True)
for b, r, dx in (('puff1', .10, .0), ('puff2', .075, .06)):
    for x, y, z, k in ((0, 0, 0, 1), (.09, .02, .06, .75), (-.07, .04, .07, .7), ): m.ball(b, (cx + x + dx, cy + y, .40 + z), r * k, '#fff0dc', seg=5, rings=4, shade=.05)
# ---- effect props
for r, qq in ((.30, rz(0)), (.24, rz(90)), (.26, rx(90))): star('glow', SC, r, SUN, rot=qq, n=8, inner=.45, th=.05, glow=4)
m.ball('glow', SC, .13, '#fff7d0', seg=7, rings=5, glow=5)
flat_ring('circle', .93, 1.0, 28, GOLD, glow=2.5); flat_ring('circle', .56, .60, 20, SUN, glow=2.5); flat_ring('circle', .0, .20, 12, SUN, glow=2.5)
for i in range(12):                                                                                                     # rays on the floor
    a = 2 * pi * i / 12; u, w = Vector((cos(a), sin(a), 0)), Vector((-sin(a), cos(a), 0)); L, r0 = (.90, .24) if i % 2 == 0 else (.54, .24)
    m.raw([u * r0 - w * .05 + Vector((0, 0, .018)), u * r0 + w * .05 + Vector((0, 0, .018)), u * L + Vector((0, 0, .018))], [[1, 0, 2]], 'circle', SUN if i % 2 == 0 else CORAL, glow=2.5)
for i in range(10):
    a = 2 * pi * i / 10; r = .95 if i % 2 else .66; thorn('rays', (r * cos(a), r * sin(a), 0), (r * cos(a) * 1.04, r * sin(a) * 1.04, .55 if i % 2 else .38), .035, SUN, seg=3, glow=3)
cq = rx(12)
m.lathe('cake', (X, Y - .01, .735), [(.12, 0), (.165, .03), (.155, .075), (.10, .10)], '#e8a24a', seg=10); m.lathe('cake', (X, Y - .01, .812), [(.150, 0), (.130, .028), (.05, .040)], '#fff3e4', seg=9); m.ball('cake', (X, Y - .01, .870), .034, CORAL, seg=6, rings=4)

# ---------- animation: a clip gives values for channels; build() makes the pose with reach, planted feet and overlap
MISS = [0]
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l'), dict(u='leg_r', l='shin_r', f='foot_r')]
Z3, Z4, Z6 = (0, 0, 0), (0, 0, 0, 0), (0, 0, 0, 0, 0, 0)
def R(v): return rz(v[2]) * ry(v[1]) * rx(v[0])
def P(v): return move(*v[:3]) * R(v[3:])
def add(a, *b): return tuple(a[i] + b[i] for i in range(len(b))) + tuple(a[len(b):])
def mix(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b)) if isinstance(a, tuple) else lerp(a, b, k)
def keyed(**ch):
    """Channel = [(time, value) ...]; it starts and ends at BASE when no key is given for 0 and 1."""
    ks = {c: ([] if k[0][0] == 0 else [(0, BASE[c])]) + list(k) + ([] if k[-1][0] == 1 else [(1, BASE[c])]) for c, k in ch.items()}
    return lambda t: {c: track(t, *k) for c, k in ks.items()}
def feet(t, stride, lift, duty, x=0.0):
    out = []
    for ph, s in ((0, 1), (.5, -1)):
        p = (t + ph) % 1.0
        if p < duty: out.append((s * x, lerp(-stride / 2, stride / 2, p / duty), 0, 0))
        else: k = (p - duty) / (1 - duty); a = sin(pi * k); out.append((s * x, lerp(stride / 2, -stride / 2, smooth(k)), lift * a, -36 * a * (1 - k) + 14 * a * k))
    return dict(FL=out[0], FR=out[1])
def quat(M): return M.decompose()[1]
def hand(p, s, v, k, el, held=None, kh=0.0):
    """v: place and turn of the hand; k: 0 in the chest's frame, 1 in the root's. held(p): another place, taken by kh."""
    D = m.deltas(p); C, O = D['chest'], D['root']; a = Vector(v[:3]); q = R(v[3:]).q; cq, oq = quat(C), quat(O)
    at = (C @ a).lerp(O @ a, k); q = (cq @ q).slerp(oq @ q, k)
    if held and kh > 0: a2, q2 = held(p, D); at = at.lerp(a2, kh); q = q.slerp(q2, kh)
    m.reach(p, 'arm' + s, 'fore' + s, at, cq @ Vector(el), last='hand' + s, last_pose=Pose(q))
def place(p, bone, at, q, k=1.0):
    """Lets go of a part: moves it to a place of its own in model space. q: a Pose."""
    par = m.bones[bone][2]; h = m.bones[bone][0]; D = m.deltas(p, bone); d, cur = D[par], D[bone]
    w = quat(cur).slerp(q.q, k); at = (cur @ h).lerp(Vector(at), k)
    p[bone] = Pose(quat(d).inverted() @ w, d.inverted() @ at - h, p[bone].s if bone in p else None)
def sag(p, bone, k=1.0, wind=(0, 0, 0), keep=None, turn=None):
    """Turns a loose part by k from its rest towards real down, blown by wind (model space). keep: direction in the
    parent's frame that it may not swing against (cloth does not go into the body)."""
    h, tl, par = m.bones[bone]; d = quat(m.deltas(p, par)[par]); g = d.inverted() @ (Vector((0, 0, -1)) + Vector(wind))
    if keep:
        n = Vector(keep).normalized(); x = g.dot(n)
        if x < 0: g -= n * x
    if g.length < .05: g = Vector((0, 0, -1))
    q = Quaternion().slerp((tl - h).normalized().rotation_difference(g.normalized()), k); p[bone] = Pose(q) * turn if turn else Pose(q)
def core(v):
    p = {'root': P(v['root']) * size(v['RS']), 'hips': P(v['hips']) * size(v['S']), 'chest': R(v['chest']) * size(v['CS'])}
    p['head'] = R(v['head']) * size(HEAD / v['CS']); fr = v['free']; O = m.deltas(p, 'root')['root']; oq = quat(O)
    if fr < 1:
        for g, o, s in zip(LEGS, (v['FL'], v['FR']), (1, -1)):
            m.reach(p, g['u'], g['l'], O @ (m.bones[g['l']][1] + Vector(o[:3])), oq @ Vector((KNEE * s, -1, 0)), last=g['f'], last_pose=Pose(oq @ rx(o[3]).q))
            if '--low' in sys.argv: MISS[0] = max(MISS[0], (m.point(p, g['l'], m.bones[g['l']][1]) - O @ (m.bones[g['l']][1] + Vector(o[:3]))).length * (1 - fr))
    if fr > 0:
        fk = {'leg_l': R(v['TL']), 'leg_r': R(v['TR']), 'shin_l': rx(v['KL']), 'shin_r': rx(v['KR']), 'foot_l': rx(v['AL']), 'foot_r': rx(v['AR'])}
        p.update(blend({b: p.get(b, Pose()) for b in fk}, fk, fr))
    for s in v['order']:
        c = s[1].upper(); hand(p, s, v[c + 'H'], v['w' + c], v['E' + c], HELD.get(s), v['g' + c])
    return p
def build(f, t, secs, loop):
    v = dict(BASE, **f(t)); d = .1 / secs; w = dict(BASE, **f((t - d) % 1.0 if loop else max(t - d, 0)))
    p = core(v); D1, D0 = m.deltas(p), m.deltas(core(w))
    def vel(bone, at=None): a = Vector(at or m.bones[bone][0]); return (D1[bone] @ a - D0[bone] @ a) / .1
    dress(p, v, t, vel)
    if 'post' in v: v['post'](p)
    return p
STD = dict(root=Z6, RS=1.0, S=1.0, CS=1.0, free=0.0, TL=Z3, TR=Z3, KL=0.0, KR=0.0, AL=0.0, AR=0.0, FL=Z4, FR=Z4, wL=0.0, wR=0.0, gL=0.0, gR=0.0,
           EL=(.7, .5, -.5), ER=(-.7, .5, -.5), order=('_r', '_l'), eyes=1.0, brow=(0, 0))
def clip(name, secs, f, speed=None): m.clip(name, secs, lambda t: build(f, t, secs, name in LOOPS), speed=speed)
def check():
    """--low: the lowest point of each clip and how far a foot misses its place."""
    if '--low' not in sys.argv: return
    for c, (sec, fn) in m.clips.items():
        lo = (9, 0, ''); MISS[0] = 0
        for i in range(25):
            d = m.deltas(fn(i / 24))
            for a, w in zip(m.v, m.w):
                if not set(w) & m.hidden:
                    z = sum(x * (d[b] @ a).z for b, x in w.items()) / sum(w.values())
                    if z < lo[0]: lo = (z, i, max(w, key=w.get))
        print(f'FORGE: low {c} {lo[0]:.3f} at {lo[1]}/24 {lo[2]}, a foot misses by {MISS[0]:.3f}')
HELD = {}
BASE = dict(STD, hips=(0, 0, -.03, 0, 0, 0), chest=(3, 0, 0), head=(3, 0, 0), RH=(-.50, -.31, .80, -12, -12, 0), LH=(.50, -.31, .84, 0, 0, 0), EL=(.9, .35, -.3), ER=(-.9, .35, -.3),
            sw=(0, 0, 0), belly=1.0, mouth=1.0, back=0.0, halo=0.0, glow=0.0, circle=0.0, rays=0.0, cake=0.0, puff=(0, 0), spin=0.0, wind=0.0)
def dress(p, v, t, vel):
    c = vel('chest', (0, 0, 1.0)); h = vel('hand_l'); b = v['belly']
    p['belly'] = rx(clamp(-c.z * 14, -14, 16)) * rz(clamp(c.x * 14, -12, 12)) * move(0, 0, clamp(-c.z * .05, -.04, .04)) * size(b)
    p['halo'] = rx(clamp(c.y * 9 + c.z * 5, -12, 12) + v['halo']) * ry(clamp(-c.x * 9, -10, 10))
    sw = []
    for s in ('_l', '_r'): a = p['leg' + s].q @ Vector((0, 0, -1)); sw.append(math.degrees(math.atan2(-a.y, max(-a.z, .2))))
    p['hem_b'] = rx(clamp(min(sw + [0]) * .7 + c.y * 10 - v['wind'], -45, 4) + v['back']) * ry(clamp(c.x * 14, -20, 20))
    w = Vector((-h.x * .55, -h.y * .55, 0)) + Vector(v['sw'])
    if v.get('chain', 1): sag(p, 'cens1', 1, w); sag(p, 'cens2', 1, w * 1.25)
    shut = v['eyes'] < .35; p['eyes'] = size(.001) if shut else size(1, 1, v['eyes'])
    if shut: p['lids'] = size(1)
    p['brow'] = move(0, 0, v['brow'][0]) * ry(v['brow'][1]); p['mouth'] = size(v['mouth'])
    for b in ('glow', 'circle', 'rays', 'cake'):
        if v[b] > .01: p[b] = size(v[b])
    if 'glow' in p: p['glow'] = p['glow'] * ry(360 * t)
    if 'circle' in p: p['circle'] = p['circle'] * rz(v['spin'])
    if 'rays' in p: p['rays'] = p['rays'] * rz(-v['spin'])
    a, z = v['puff']
    for b, o in (('puff1', 0), ('puff2', .5)):
        if a > .02: k = (z + o) % 1.0; p[b] = move(.05 * wave(k), .10 * k, .10 + .42 * k) * size(a * (.3 + 1.3 * k) * (1 - ramp(k, .75, 1)) + .001)

def idle(t):
    b = wave(t); c = wave(t, 0, 2); hum = bump(t, .50, .60, .92)
    return dict(hips=(.022 * b, 0, -.035 + .010 * c, 0, 2.5 * b, 0), chest=(3 + 1.5 * c, 1.5 * b, 0), head=(4 + 7 * hum, 9 * hum * wave(t, 0, 4) - 2 * b, 14 * wave(t, .1)), eyes=1 - .95 * max(bump(t, .22, .24, .27), ramp(t, .52, .55) * (1 - ramp(t, .86, .90))), brow=(.010 * hum, 0),
                belly=1 + .014 * c, sw=(.22 * wave(t, .15), .10 * wave(t, .4), 0), LH=add(BASE['LH'], 0, 0, .012 * wave(t, .3)), RH=add(BASE['RH'], 0, 0, .010 * c, 0, 3 * b), mouth=1 + .22 * hum)
def gait(t, stride, lift, duty, lean, roll, bob):
    s = wave(t, .25); c = wave(t, .06, 2)                                            # s = +1: left foot in front
    return dict(feet(t, stride, lift, duty, -.03), hips=(.030 * wave(t, .02), 0, -.070 + bob * c, -lean, roll * wave(t, .02), -7 * s), chest=(3 - lean * .5, -roll * .6 * wave(t, .02), 10 * s), head=(3 + lean * 1.4 + 2 * c, -roll * .5 * wave(t), -5 * s), wind=10 + lean)
def walk(t):
    s = wave(t, .25); c = wave(t, .2, 2)
    return dict(gait(t, .30, .075, .6, 3, 7, .016), RH=(-.52, -.28 - .09 * s, .82 + .02 * c, -16 - 8 * s, -12, 0), LH=(.52, -.30 + .08 * s, .88 + .02 * c, 0, 0, 0), sw=(.10 * wave(t), .26 * wave(t, .85), 0), belly=1 + .01 * c)
def run(t):
    s = wave(t, .25); c = wave(t, .2, 2)
    return dict(gait(t, .36, .13, .42, 12, 9, .034), RH=(-.50, -.20, 1.18 + .03 * c, 26 + 8 * s, -16, 0), LH=(.56, -.20 + .06 * s, 1.02 + .03 * c, 0, 0, 0), sw=(.35 + .1 * s, .95 + .2 * c, .1), eyes=1, brow=(.02, -4), mouth=1.15 + .1 * c)
smash = keyed(hips=[(.20, (0, .05, -.10, 3, 0, -20)), (.35, (0, .09, -.03, 9, -4, -32)), (.46, (0, -.17, -.10, -13, 3, 22)), (.60, (0, -.17, -.10, -12, 3, 20))], chest=[(.35, (12, 0, -20)), (.46, (-20, 0, 22)), (.60, (-17, 0, 18))], head=[(.35, (-4, 0, 42)), (.46, (16, 0, -30)), (.62, (14, 0, -28))],
              RH=[(.18, (-.52, -.26, 1.02, 10, -20, 0)), (.35, (-.44, .02, 1.40, 58, -14, 0)), (.40, (-.38, -.20, 1.44, 10, 0, 0)), (.465, (-.10, -.52, 1.0, -88, 0, 14)), (.52, (-.10, -.50, .98, -101, 0, 14)), (.62, (-.12, -.50, .99, -94, 0, 14)), (.82, (-.46, -.38, .86, -30, -8, 0))],
              LH=[(.35, (.42, -.42, 1.02, 0, 0, 0)), (.47, (.56, -.02, .96, 0, 0, 0)), (.65, (.55, -.06, .94, 0, 0, 0))], FL=[(.28, Z4), (.37, (0, -.09, .07, 14)), (.46, (0, -.18, 0, 0)), (.72, (0, -.18, 0, 0)), (.80, (0, -.08, .05, -10)), (.88, Z4)],
              FR=[(.38, Z4), (.47, (0, .04, .015, -16)), (.70, (0, .04, .015, -16)), (.84, Z4)], glow=[(.41, 0), (.465, .95), (.56, 0), (1, 0)], brow=[(.35, (.012, 0)), (.46, (-.014, 10)), (.65, (-.010, 8))], mouth=[(.35, .8), (.46, 1.35), (.65, 1.1)], belly=[(.35, .97), (.48, 1.05), (.58, .98), (.7, 1.02)])
ray_k = keyed(hips=[(.14, (0, .02, -.10, -3, 0, 0)), (.32, (0, .05, .0, 7, 0, -8)), (.42, (0, -.06, -.09, -7, 0, -10)), (.47, (0, .02, -.08, 2, 0, -12)), (.74, (0, .02, -.08, 1, 0, -12))], chest=[(.32, (10, 0, 0)), (.42, (-10, 0, -8)), (.74, (-6, 0, -8))], head=[(.32, (16, 0, 8)), (.42, (8, 0, 18)), (.74, (6, 0, 18))],
              RH=[(.14, (-.30, -.48, .92, -4, 0, 0)), (.32, (-.30, -.16, 1.50, 6, 0, 0)), (.42, (-.20, -.50, 1.14, -94, 0, -4)), (.47, (-.24, -.42, 1.16, -88, 0, -4)), (.74, (-.24, -.43, 1.15, -90, 0, -4)), (.86, (-.46, -.36, .90, -30, -8, 0))],
              LH=[(.32, (.52, -.20, 1.18, 0, 0, 0)), (.45, (.60, .10, 1.06, 0, 0, 0)), (.74, (.60, .08, 1.06, 0, 0, 0))], FR=[(.34, Z4), (.38, (0, -.05, .06, 10)), (.43, (0, -.10, 0, 0)), (.78, (0, -.10, 0, 0)), (.84, (0, -.05, .05, -10)), (.90, Z4)], FL=[(.44, Z4), (.48, (0, .03, .04, 0)), (.52, (0, .07, 0, 0)), (.84, (0, .07, 0, 0)), (.90, (0, .03, .04, 0)), (.96, Z4)],
              glow=[(.12, 0), (.32, .95), (.40, .8), (.44, 1.6), (.70, 1.35), (.78, 0), (1, 0)], brow=[(.32, (.020, 0)), (.44, (-.010, 8)), (.74, (-.010, 8))], mouth=[(.32, .8), (.44, 1.45), (.74, 1.35)], halo=[(.32, 6), (.44, -10), (.74, -4)], eyes=[(.2, 1), (.24, .2), (.32, .2), (.36, 1)])
def ray(t):
    v = ray_k(t); k = ramp(t, .43, .47) * (1 - ramp(t, .70, .76)); s = wave(t, 0, 17) * k
    v['RH'] = add(v['RH'], .006 * s, 0, .010 * wave(t, .3, 13) * k, 1.5 * s); v['belly'] = 1 + .02 * s; v['glow'] *= 1 + .12 * s; v['sw'] = (.1, .5 * k, .0); return v
heal_k = keyed(hips=[(.12, (0, 0, -.11, -5, 0, 0)), (.26, (0, 0, .0, 5, 0, 0)), (.50, (0, 0, .02, 6, 0, 0)), (.58, (0, -.02, -.10, -6, 0, 0)), (.76, (0, 0, -.04, 4, 0, 0))], chest=[(.12, (-8, 0, 0)), (.30, (9, 0, 0)), (.50, (11, 0, 0)), (.58, (-8, 0, 0)), (.76, (10, 0, 0))],
               head=[(.12, (-6, 0, 0)), (.30, (18, 0, 0)), (.50, (20, 0, 0)), (.58, (4, 0, 0)), (.76, (16, 0, 0))], LH=[(.12, (.36, -.44, .86, 0, 0, 0)), (.26, (.34, -.10, 1.50, 0, 0, 0)), (.50, (.34, -.10, 1.50, 0, 0, 0)), (.60, (.58, -.22, 1.12, 0, 0, 0)), (.78, (.60, -.18, 1.22, 0, 0, 0))],
               RH=[(.12, (-.34, -.46, .82, -6, 6, 0)), (.30, (-.52, -.20, 1.34, 0, -24, 0)), (.50, (-.44, -.16, 1.48, 4, -8, 0)), (.58, (-.50, -.40, .78, -8, -20, 0)), (.78, (-.60, -.18, 1.22, 0, -34, 0))], FL=[(.40, Z4), (.52, (.02, 0, .03, -20)), (.58, (.03, 0, 0, 0)), (.86, (.03, 0, 0, 0)), (.90, (.01, 0, .03, 0)), (.94, Z4)],
               circle=[(.54, 0), (.57, .5), (.68, 2.4), (.84, 2.5), (.92, 0), (1, 0)], rays=[(.56, 0), (.60, .7), (.70, 1.9), (.84, 2.1), (.91, 0), (1, 0)], spin=[(.5, 0), (.92, 70), (1, 70)], glow=[(.30, 0), (.50, .8), (.58, 1.1), (.66, .5), (.84, .5), (.9, 0), (1, 0)], mouth=[(.3, 1.3), (.5, 1.5), (.6, 1.0), (.76, 1.5)], brow=[(.3, (.02, 0)), (.76, (.02, 0))],
               belly=[(.12, .97), (.30, 1.03), (.50, 1.05), (.60, .97), (.76, 1.04)])
def heal(t):
    v = heal_k(t); k = ramp(t, .16, .28) * (1 - ramp(t, .54, .64)); a = 2 * pi * 4.0 * smooth((t - .14) / .48) if t > .14 else 0
    v['sw'] = (1.9 * k * cos(a), 1.9 * k * sin(a), .75 * k); v['puff'] = (bump(t, .18, .5, .95), t * 3); v['eyes'] = 1 - .95 * ramp(t, .24, .28) * (1 - ramp(t, .84, .9)); return v
hit_k = keyed(hips=[(.22, (0, .10, -.06, 10, 0, 10)), (.5, (0, .05, -.06, 2, 0, 3))], chest=[(.22, (12, 5, 12)), (.5, (-4, 0, 2))], head=[(.18, (14, 8, 18)), (.45, (-8, -4, -6))], RH=[(.25, (-.60, -.18, 1.06, 10, -40, 0))], LH=[(.22, (.62, -.26, 1.16, 0, 0, 0))], belly=[(.12, .90), (.30, 1.07), (.48, .96), (.66, 1.03), (.82, 1)],
              FL=[(.10, Z4), (.17, (0, .05, .05, 0)), (.25, (0, .09, 0, 0)), (.65, (0, .09, 0, 0)), (.75, (0, .04, .04, 0)), (.84, Z4)], eyes=[(.12, .2), (.45, .2), (.55, 1)], mouth=[(.2, .7), (.6, .8)], halo=[(.2, 14), (.5, -10), (.7, 4)], brow=[(.2, (.02, -14)), (.6, (.01, -8))])
LIE = .475
death_k = keyed(root=[(.30, Z6), (.52, (0, -.10, LIE + .04, -84, 0, 0)), (.58, (0, -.10, LIE - .03, -92, 0, 0)), (.66, (0, -.10, LIE + .03, -86, 6, 0)), (.76, (0, -.10, LIE - .01, -90, -5, 0)), (.86, (0, -.10, LIE, -88, 3, 0)), (.94, (0, -.10, LIE - .01, -89, 0, 0)), (1, (0, -.10, LIE - .01, -89, 0, 0))],
                hips=[(.12, (0, .05, -.06, 8, 0, 0)), (.24, (.02, .02, -.08, -2, 8, 20)), (.36, (0, -.06, -.08, -8, -6, -10)), (.52, Z6), (1, Z6)], chest=[(.12, (12, 0, 0)), (.26, (4, 8, 10)), (.52, (8, 0, 0)), (.60, (-6, 0, 0)), (1, (2, 0, 0))], head=[(.12, (16, 0, 0)), (.26, (8, 18, 10)), (.52, (30, 0, 0)), (.60, (-18, 0, 0)), (.72, (-8, 0, 0)), (1, (-14, 0, 10))],
                RH=[(.12, (-.60, -.16, 1.16, 10, -40, 0)), (.30, (-.62, -.20, 1.28, 0, -30, 0)), (.55, (-.66, -.20, 1.16, 0, -30, 0)), (.62, (-.68, -.25, 1.12, 0, -20, 0)), (1, (-.68, -.29, 1.10, 0, -20, 0))], LH=[(.12, (.60, -.18, 1.16, 0, 0, 0)), (.30, (.62, -.24, 1.20, 0, 0, 0)), (.55, (.68, -.20, 1.10, 0, 0, 0)), (.62, (.68, -.25, 1.06, 0, 0, 0)), (1, (.68, -.29, 1.04, 0, 0, 0))],
                FL=[(.16, Z4), (.21, (0, .04, .05, 0)), (.27, (.05, .08, 0, 0)), (1, (.05, .08, 0, 0))], FR=[(.22, Z4), (.28, (0, -.04, .05, 0)), (.33, (-.04, -.09, 0, 0)), (1, (-.04, -.09, 0, 0))], free=[(.32, 0), (.46, 1), (1, 1)], TL=[(.3, Z3), (.54, (-38, 0, 0)), (.62, (6, -14, 0)), (.72, (-10, -14, 0)), (1, (3, -14, 0))], TR=[(.3, Z3), (.56, (-44, 0, 0)), (.65, (8, 14, 0)), (.75, (-8, 14, 0)), (1, (3, 14, 0))],
                KL=[(.3, 0), (.54, -60), (.64, -14), (1, -22)], KR=[(.3, 0), (.56, -50), (.67, -10), (1, -12)], AL=[(.3, 0), (1, -40)], AR=[(.3, 0), (1, -48)], back=[(.4, 0), (.6, -4), (1, -4)], belly=[(.52, 1.02), (.58, .93), (.68, 1.03), (.78, .97), (1, .97)], eyes=[(.10, .2), (.2, 1), (.44, 1), (.52, .2), (1, .2)], mouth=[(.12, .7), (.3, 1.3), (.6, .7), (1, .7)],
                halo=[(.5, 0), (.60, -20), (.72, 10), (1, 3)], brow=[(.12, (.02, -14)), (1, (.01, -10))])
def death(t):
    def post(p):
        k = ramp(t, .34, .46)                                                       # mace and censer lie where they fall
        if k: b = bump(t, .56, .62, .68); place(p, 'mace', (lerp(-.62, -.88, ramp(t, .34, .56)), -.62, lerp(1.1, .095, ramp(t, .36, .56) ** 2) + .05 * b), rz(30) * ry(-77 + 8 * b), k)
        k = ramp(t, .48, .60)
        if k:
            place(p, 'cens1', (.74, -1.02, .07), rz(20) * ry(92), k); place(p, 'cens2', (.90, -1.08, .10), rz(20) * ry(100), k)
    return dict(death_k(t), post=post)
def sleep(t):
    b = wave(t); s = wave(t, .92)
    def post(p):
        place(p, 'mace', (-.80, .20, .085), rz(-10) * rx(80)); place(p, 'cens1', (.74, .52, .07), rz(-60) * ry(92)); place(p, 'cens2', (.80, .66, .10), rz(-60) * ry(100))
    return dict(root=(0, -.62, .465, 89, 0, 0), hips=Z6, chest=(2, 0, 0), head=(-14 - 3 * b, 0, 8), free=1.0, TL=(52, -10, 0), TR=(4, 14, 0), KL=-74, KR=-6, AL=20, AR=10, back=20, belly=1.04 + .055 * b, eyes=.1, mouth=.85 + .4 * max(s, 0), brow=(.006 * b, 0), halo=4,
                RH=(-.20, -.50 - .035 * b, .80, 20, 0, 50), LH=(.22, -.50 - .035 * b, .74, 20, 0, -50), order=('_l', '_r'), post=post)
def eat(t):
    """A honey cake, in both senses of the word: gone soon."""
    k = .5 - .5 * cos(2 * pi * 2 * t); ch = wave(t, 0, 6); q = ramp(k, .3, .9)
    def post(p): place(p, 'mace', (-.66, .10, .085), rz(-10) * rx(80))
    return dict(hips=(.012 * wave(t), 0, -.04 - .006 * ch, 0, 2 * wave(t), 0), chest=(1 + 3 * q, 0, 6 * q), head=(-2 - 6 * q + 3 * ch * (1 - q), 0, 8 - 8 * q), RH=mix((-.34, -.48, .92, 0, 0, 0), (-.05, -.50, 1.09, 26, 0, 0), q), LH=(.34, -.42, .78 + .008 * ch, 0, 0, 0), cake=1.0, belly=1.02 + .012 * ch,
                eyes=.2 if q > .2 else 1, mouth=.85 + .55 * q + .12 * ch * (1 - q), brow=(.014 * q, 0), sw=(.12 * wave(t), 0, 0), post=post)
def work(t):
    """A blessing: swings the censer in wide arcs, bows, and hums along."""
    s = wave(t, 0, 2); c = wave(t, .25, 2); bow = bump(t, .56, .74, .95)
    return dict(hips=(.035 * s, 0, -.05 - .02 * bow, -5 * bow, 3 * s, -6 * s), chest=(3 - 13 * bow, 0, -8 * s), head=(5 - 6 * bow, 5 * s, 6 * s), LH=(.30 + .22 * s, -.50 + .06 * abs(s), .99 + .05 * abs(s), 0, 0, 0), sw=(.85 * c, -.12, 0), RH=(-.34, -.42, .94, -4, 8, 0), eyes=.2, mouth=1 + .35 * abs(c), belly=1 + .02 * s,
                puff=(.75, t * 2), brow=(.012, 0), glow=.40 + .06 * wave(t, 0, 4))
def carried(t):
    s, k = wave(t), wave(t, 0, 2); q = wave(t, .25, 2)
    return dict(root=(0, 0, .42, 0, 6 * s, 0), hips=(0, 0, 0, 5, 0, 0), free=1.0, TL=(12 + 34 * k, -6, 0), TR=(12 - 34 * k, 6, 0), KL=-34 + 24 * k, KR=-34 - 24 * k, AL=-20, AR=-20, chest=(6, 4 * s, 0), head=(8, -6 * s, 16 * s), RH=(-.66, -.14, 1.14 + .14 * k, 0, -44 - 16 * k, 0), LH=(.66, -.14, 1.14 - .14 * k, 0, 0, 0),
                belly=1.02 + .035 * q, brow=(.026, -12), mouth=1.25 + .15 * q, sw=(.4 * s, .3 * k, 0), halo=5 * k, back=-4)
def cheer(t):
    """Belly dance with the censer whirling over his head."""
    s = wave(t); j = abs(wave(t)); a = 2 * pi * 2 * t
    return dict(hips=(.075 * s, 0, -.06 + .02 * j, 0, -11 * s, 14 * wave(t, .25)), chest=(6, 13 * s, -10 * wave(t, .25)), head=(12, -8 * s, 0), LH=(.26, -.06, 1.52, 0, 0, 0), sw=(1.8 * cos(a), 1.8 * sin(a), .8), RH=(-.62, -.24, 1.14 + .16 * wave(t, .25), 0, -40 + 24 * s, 0), belly=1.03 + .035 * wave(t, .2, 2),
                eyes=.2, mouth=1.45, brow=(.02, 0), FL=(0, 0, .055 * max(-s, 0), -10 * max(-s, 0)), FR=(0, 0, .055 * max(s, 0), -10 * max(s, 0)), puff=(.6, t * 2))
def spawn(t):
    """Sunrise: a ring of light on the floor, and up he comes, halo first, with a hop at the end."""
    z = track(t, (0, -1.85), (.10, -1.85), (.52, .10), (.62, 0), (1, 0)); up = 1 - ramp(t, .44, .60); land = bump(t, .56, .64, .76); arms = bump(t, .20, .50, .90)
    return dict(root=(0, 0, z, 0, 0, 300 * (1 - ramp(t, .10, .56))), hips=(0, 0, -.03 - .09 * land, -4 * land, 0, 0), chest=(3 + 6 * arms - 8 * land, 0, 0), head=(3 + 12 * arms, 0, 0), RH=mix(BASE['RH'], (-.56, -.14, 1.34, 4, -30, 0), arms), LH=mix(BASE['LH'], (.56, -.14, 1.34, 0, 0, 0), arms), free=.8 * up, TL=(8, 0, 0), TR=(-6, 0, 0), KL=-16, KR=-10,
                circle=1.15 * ramp(t, .0, .12) * (1 - ramp(t, .74, .90)) + .001, rays=1.1 * bump(t, .06, .42, .80) + .001, spin=200 * t, glow=.9 * arms, eyes=.2 if t < .60 else 1, mouth=1 + .45 * arms, belly=1 - .05 * bump(t, .54, .60, .68) + .06 * bump(t, .60, .68, .80), halo=-8 * land, sw=(0, .3 * arms, 0))

clip('idle', 3.6, idle)
clip('walk', .80, walk, speed=.30 / (.6 * .80))
clip('run', .46, run, speed=.36 / (.42 * .46))
clip('attack_a', 1.15, smash); clip('attack_b', 1.7, ray); clip('special', 2.4, heal)
clip('hit', .5, hit_k); clip('death', 2.0, death); clip('sleep', 3.6, sleep); clip('eat', 2.2, eat)
clip('work', 3.2, work); clip('carried', 1.1, carried); clip('cheer', 1.2, cheer); clip('spawn', 2.2, spawn)
m.attack('attack_a', 'Sun mace', 'melee', .53, 1.2, SUN, damage='holy', effect='push', radius=.5, bone='glow', at=tuple(SC), about='A heavy overhead blow with his whole weight behind it.')
m.attack('attack_b', 'Sun ray', 'beam', [.78, .96, 1.14], 7, SUN, damage='holy', effect='burn', radius=.25, bone='mace', at=(SC.x, SC.y, 1.42), about='The mace shines a ray for as long as his breath lasts, .74 to 1.2 s.')
m.attack('special', 'Healing circle', 'area', 1.40, 0, '#ffd75a', damage='holy', effect='heal', radius=2.4, bone='root', at=(0, 0, .05), about='Whirls the censer and draws a sun on the floor that heals all heroes in it.')
check()
m.done()
