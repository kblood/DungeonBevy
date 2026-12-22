"""Boneclerk: the researcher. A stooped skeleton scribe with an inkwell for a hat, a paper ruff, a quill as long as a
spear, and a big book that floats beside him like a pet."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
from forge import _skin

ROBE, ROBE_D, DARK, RUST, BONE = '#6a3d86', '#43265c', '#1a1022', '#c2592b', '#f1e8d0'
PAPER, PAGE, BRASS, GLASS, INK, COVER = '#c99f5c', '#f6ebcd', '#d09a45', '#262f5c', '#35f2bd', '#a13a28'
m = Model('boneclerk', 'Boneclerk', height=1.9, side='dungeon', about='Reads, researches and throws ink. His book does as it likes.')

# ---- bones
B = (.52, -.42, 1.22)                      # the book's spine
Q = (-.44, -.275)                          # the quill's axis
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .04, .88), (0, .06, 1.05), 'root')
m.bone('chest', (0, .06, 1.05), (0, 0, 1.34), 'hips')
m.bone('neck', (0, -.02, 1.36), (0, -.10, 1.47), 'chest')
m.bone('head', (0, -.11, 1.48), (0, -.14, 1.76), 'neck')
m.bone('jaw', (0, -.13, 1.51), (0, -.32, 1.46), 'head')
m.bone('eyes', (0, -.31, 1.63), (0, -.31, 1.70), 'head')
m.bone('ink', (.02, -.13, 1.76), (.03, -.12, 1.95), 'head')
m.bones_lr('arm', (.21, 0, 1.30), (.42, .06, 1.00), 'chest')
m.bones_lr('fore', (.42, .06, 1.00), (.44, -.20, .82), 'arm')
m.bones_lr('hand', (.44, -.20, .82), (.45, -.34, .80), 'fore')
m.bone('quill', (*Q, .81), (*Q, 1.2), 'hand_r')
m.bones_lr('leg', (.10, .04, .86), (.12, -.01, .47), 'hips')
m.bones_lr('shin', (.12, -.01, .47), (.12, .04, .08), 'leg')
m.bones_lr('foot', (.12, .04, .08), (.12, -.15, .04), 'shin')
m.bone('hem_b', (0, .10, .90), (0, .28, .30), 'hips')
m.bone('keys', (.17, -.06, .95), (.19, -.08, .72), 'hips')
m.bone('tail1', (-.07, .27, 1.12), (-.09, .33, .80), 'chest')
m.bone('tail2', (-.09, .33, .80), (-.10, .40, .45), 'tail1')
m.bone('book', B, (B[0], B[1], B[2] + .12), 'root')
m.bone('cover_l', B, (B[0] + .27, B[1], B[2]), 'book')
m.bone('cover_r', B, (B[0] - .27, B[1], B[2]), 'book')
m.bone('page', B, (B[0] + .24, B[1], B[2] + .02), 'book')
m.bone('blob', (*Q, .36), (*Q, .46), 'quill', hidden=True)
m.bone('streak', (*Q, .50), (*Q, .10), 'quill', hidden=True)
m.bone('snack', (.44, -.36, .86), (.44, -.36, .96), 'hand_l', hidden=True)
m.bone('storm1', (0, 0, .02), (0, 0, .3), 'root', hidden=True)
m.bone('storm2', (0, 0, .02), (0, 0, .4), 'root', hidden=True)
m.bone('ring', (0, 0, .02), (0, 0, .1), 'root', hidden=True)
m.bone('puddle', (0, 0, .01), (0, 0, .1), 'root', hidden=True)

# ---- helpers for shapes
def cube(bone, at, s, color, rot=None, **kw):
    q = rot.q if rot else Quaternion(); x, y, z = (k / 2 for k in s)
    v = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    m.raw([Vector(at) + q @ Vector(p) for p in v], [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
def cloth(rings, wf, color, seg=14, rag=None, arc=None, off=0.0, **kw):
    """Rings from low to high: (z, y, half width, half depth). arc: only from one angle to another, front is -90."""
    v = []; n = seg if not arc else seg + 1
    for i, (z, cy, a, b) in enumerate(rings):
        for j in range(n):
            an = 2 * pi * j / seg if not arc else math.radians(lerp(arc[0], arc[1], j / seg))
            v.append((cos(an) * (a + off), cy + sin(an) * (b + off), z + (rag(j) if rag and i == 0 else 0)))
    if arc: f = [[i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j] for i in range(len(rings) - 1) for j in range(seg)]
    else:
        lo, hi = rings[0], rings[-1]; v = [(0, lo[1], lo[0] + .22)] + v + [(0, hi[1], hi[0])]; f = _skin(len(rings), seg)
    m.raw(v, f, [wf(*p) for p in v] if callable(wf) else wf, color, **kw)
def skirt(x, y, z):
    k = smooth((.98 - z) / .5) * .9; s = smooth(.5 + x / .26); b = clamp(y / .22) * .75
    return {'hips': 1 - k, 'leg_l': k * s * (1 - b), 'leg_r': k * (1 - s) * (1 - b), 'hem_b': k * b}

# ---- robe
RINGS = [(.27, .06, .34, .33), (.46, .05, .28, .27), (.68, .04, .215, .205), (.88, .04, .165, .155), (1.0, .05, .15, .135)]
rag = lambda j: (0, .09, -.02, .06, .01, .11, -.01)[j % 7]
cloth(RINGS, skirt, ROBE_D, color2=ROBE, rag=rag)
cloth(RINGS[1:], skirt, RUST, seg=2, arc=(-112, -99), off=.012); cloth(RINGS[1:], skirt, RUST, seg=2, arc=(-81, -68), off=.012)     # front borders
cloth(RINGS[1:], skirt, DARK, seg=2, arc=(-99, -81), off=.006)
m.tube([(0, .05, .96), (0, .07, 1.10), (0, .05, 1.24), (0, .0, 1.36), (0, -.04, 1.42)], [.145, .155, .20, .175, .07], ROBE, ['hips', 'chest'], seg=12, flat=.8)
m.lathe('hips', (0, .05, .93), [(.165, 0), (.185, .035), (.165, .08)], RUST, seg=12, squash=.92)
cube('hips', (-.05, -.12, .96), (.09, .05, .09), BRASS, rot=ry(45), metal=True)
m.ball('chest', (0, -.08, 1.18), (.115, .075, .17), DARK, seg=8, rings=6)
for i, (z, w) in enumerate(((1.28, .115), (1.215, .12), (1.15, .11), (1.09, .085))):
    m.tube([(-w, -.085, z + .02), (-w * .55, -.152, z - .004), (0, -.17, z - .012), (w * .55, -.152, z - .004), (w, -.085, z + .02)], .0165, BONE, 'chest', seg=4)
cube('chest', (0, -.17, 1.19), (.035, .03, .22), BONE)
m.ball('arm_l', (.205, .0, 1.31), (.115, .115, .095), ROBE_D, seg=8, rings=5, mirror=True)
m.ball('arm_l', (.215, .0, 1.345), (.085, .085, .075), RUST, seg=8, rings=4, mirror=True)
# paper ruff: a zigzag ring, seen from above as a big star around the skull
N, c, v = 22, Vector((0, -.07, 1.405)), []
for r0, h0, h1 in ((.07, -.05, -.05), (.245, -.055, .02), (.285, -.02, .055), (.09, .05, .05)):
    v += [c + rx(-10).q @ Vector(((r0 + (.02 if j % 2 and r0 > .2 else 0)) * cos(2 * pi * j / N), r0 * sin(2 * pi * j / N), h1 if j % 2 else h0)) for j in range(N)]
m.raw([c + Vector((0, 0, -.05))] + v + [c + Vector((0, 0, .05))], _skin(4, N), 'neck', PAPER, shade=.3)

# ---- skull
m.tube([(0, -.02, 1.36), (0, -.11, 1.52)], .04, BONE, 'neck', seg=6)
m.ball('head', (0, -.14, 1.645), (.185, .205, .165), BONE, seg=12, rings=8)
m.box('head', (0, -.275, 1.555), (.19, .14, .085), BONE)
m.ball('head', (.125, -.255, 1.575), (.05, .07, .035), BONE, seg=6, rings=4, mirror=True)
m.ball('head', (.080, -.312, 1.635), (.062, .042, .062), DARK, seg=8, rings=5, mirror=True)
m.spike('head', (0, -.345, 1.56), (0, -.348, 1.615), .024, DARK, seg=4)
m.ball('eyes', (.080, -.345, 1.63), (.037, .022, .040), INK, seg=6, rings=4, glow=3)
m.ball('eyes', (-.080, -.345, 1.625), (.026, .020, .026), INK, seg=6, rings=4, glow=3)
m.box('head', (.085, -.345, 1.725), (.135, .05, .034), BONE, rot=ry(-20))          # one brow high, one low: he doubts you
m.box('head', (-.080, -.352, 1.680), (.135, .05, .034), BONE, rot=ry(14))
m.tube([(.080 + .066 * cos(a * pi / 4), -.362, 1.633 + .066 * sin(a * pi / 4)) for a in range(9)], .0095, BRASS, 'head', seg=4, metal=True)      # monocle
m.tube([(.146, -.36, 1.62), (.185, -.29, 1.52), (.20, -.20, 1.45)], .006, BRASS, 'head', seg=3, metal=True)
for i in range(5): cube('head', (-.064 + i * .032, -.342, 1.505), (.024, .025, .04 if i != 3 else .022), '#fff6dc')
m.box('jaw', (0, -.245, 1.452), (.165, .19, .045), BONE)
m.spike('jaw', (0, -.32, 1.455), (0, -.36, 1.385), .035, BONE, seg=5)
for i in range(4): cube('jaw', (-.05 + i * .033, -.328, 1.482), (.022, .022, .03), '#fff6dc')
# ---- the inkwell he wears
T = ry(9)
m.lathe('ink', (.02, -.13, 1.775), [(.12, 0), (.165, .025), (.17, .085), (.115, .125), (.075, .135), (.075, .16)], GLASS, seg=8, rot=T, metal=True)
m.lathe('ink', (.045, -.13, 1.93), [(.078, 0), (.10, .008), (.10, .032), (.08, .036)], BRASS, seg=8, rot=T, metal=True)
m.lathe('ink', (.05, -.13, 1.966), [(.076, 0), (.045, .010)], INK, seg=8, rot=T, glow=3)
m.tube([(-.03, -.20, 1.96), (-.05, -.235, 1.90), (-.075, -.295, 1.85), (-.08, -.312, 1.80)], [.018, .022, .02, .026], INK, 'ink', seg=5, glow=3)
m.tube([(.15, -.13, 1.95), (.165, -.12, 1.89), (.205, -.115, 1.83), (.205, -.11, 1.74)], [.016, .02, .02, .028], INK, 'ink', seg=5, glow=3)
cube('ink', (.035, -.298, 1.835), (.11, .015, .06), PAGE, rot=rz(4))

# ---- arms, hands
m.tube([(.17, 0, 1.31), (.30, .03, 1.17), (.42, .06, 1.01), (.435, -.03, .95), (.445, -.11, .885)], [.08, .085, .09, .115, .145], ROBE, ['arm_l', 'arm_l', 'fore_l'], seg=9, mirror=True)
m.tube([(.443, -.095, .897), (.447, -.128, .872)], [.152, .156], RUST, 'fore_l', seg=9, mirror=True)
m.tube([(.42, .02, .98), (.44, -.20, .82)], [.024, .030], BONE, 'fore_l', seg=5, mirror=True)
m.ball('hand_l', (.442, -.245, .81), (.055, .065, .032), BONE, seg=7, rings=4)
for i in range(4):
    x = .398 + i * .030; k = (i - 1.5) * .022
    m.tube([(x, -.29, .815), (x + k, -.365, .815), (x + k * 1.7, -.425, .86)], [.017, .016, .006], BONE, 'hand_l', seg=4)
m.tube([(.40, -.23, .815), (.355, -.27, .84), (.345, -.31, .88)], [.018, .016, .006], BONE, 'hand_l', seg=4)
m.ball('hand_r', (-.445, -.230, .81), (.045, .045, .065), BONE, seg=7, rings=4)
for i in range(4):
    z = .762 + i * .030
    m.tube([(-.480, -.225, z), (-.490, -.295, z), (-.445, -.322, z), (-.402, -.298, z)], [.017, .017, .016, .008], BONE, 'hand_r', seg=4)
m.tube([(-.41, -.215, .85), (-.395, -.27, .875), (-.42, -.315, .885)], [.018, .016, .007], BONE, 'hand_r', seg=4)
# ---- the quill
m.tube([(*Q, .50), (*Q, .9), (Q[0], Q[1], 1.3), (Q[0], Q[1] + .02, 1.62)], [.022, .024, .018, .008], '#fff3d6', 'quill', seg=6)
m.spike('quill', (*Q, .55), (*Q, .345), .032, BRASS, seg=5, metal=True)
m.spike('quill', (*Q, .42), (*Q, .335), .018, INK, seg=5, glow=3)
VANE = [(0, .93), (.07, .95), (.15, 1.06), (.11, 1.09), (.175, 1.24), (.13, 1.26), (.175, 1.42), (.12, 1.44), (.125, 1.60), (.06, 1.76), (0, 1.86)]
m.plate('quill', VANE, .03, '#1f9c86', at=(*Q, 0), rot=rz(24), color2='#d9fff0')
m.plate('quill', [(-x * .85, z) for x, z in reversed(VANE)], .03, '#1a8473', at=(*Q, 0), rot=rz(-24), color2='#b9f5df')
# ---- legs
m.tube([(.10, .04, .86), (.12, -.01, .47)], [.045, .032], BONE, 'leg_l', seg=5, mirror=True)
m.ball('shin_l', (.12, -.015, .47), (.048, .05, .045), BONE, seg=6, rings=4, mirror=True)
m.tube([(.12, -.01, .47), (.12, .02, .28), (.12, .04, .08)], [.034, .026, .032], BONE, 'shin_l', seg=5, mirror=True)
m.ball('foot_l', (.12, .0, .045), (.05, .09, .042), BONE, seg=6, rings=4, mirror=True)
for i in range(3): m.tube([(.088 + i * .032, -.05, .04), (.08 + i * .040, -.13, .045), (.075 + i * .045, -.20, .014)], [.02, .017, .006], BONE, 'foot_l', seg=4, mirror=True)
# ---- scrolls on the back, the list that never ends, keys
for x, z0, z1, l, col in ((-.10, 1.02, 1.50, -.06, PAPER), (.0, .98, 1.42, .0, PAGE), (.10, 1.04, 1.56, .07, PAPER)):
    m.tube([(x, .235, z0), (x + l, .215, z1)], .052, col, 'chest', seg=7)
    m.tube([(x + l * .97, .216, z1 - .02), (x + l * 1.02, .214, z1 + .025)], [.062, .03], RUST, 'chest', seg=6)
m.tube([(-.17, .20, 1.17), (0, .285, 1.17), (.17, .20, 1.17)], [.02] * 3, RUST, 'chest', seg=4)
m.ball('chest', (0, .295, 1.17), (.035, .015, .035), INK, seg=6, rings=4, glow=3)
m.tube([(-.07, .27, 1.13), (-.08, .31, .95), (-.09, .34, .78), (-.10, .37, .60), (-.10, .42, .44)], [(.075, .008)] * 5, PAGE, ['tail1', 'tail2'], seg=6)
for i in range(6): cube('tail1' if i < 3 else 'tail2', (-.078 - i * .004, (.312, .327, .342, .358, .372, .390)[i], 1.01 - i * .085), (.10 - .025 * (i % 2), .012, .016), DARK)
m.tube([(.17 + .045 * cos(a * pi / 3), -.10, .87 + .045 * sin(a * pi / 3)) for a in range(7)], .010, BRASS, 'keys', seg=4, metal=True)
for x, l in ((.150, .14), (.195, .19)):
    m.tube([(x, -.105, .84), (x, -.115, .84 - l)], .012, BRASS, 'keys', seg=4, metal=True); cube('keys', (x + .02, -.115, .86 - l), (.045, .014, .035), BRASS, metal=True)
# ---- the book
bx, by, bz = B
for s, k in (('cover_l', 1), ('cover_r', -1)):
    m.box(s, (bx + k * .145, by, bz), (.275, .42, .028), COVER)
    m.box(s, (bx + k * .130, by, bz + .032), (.245, .375, .042), PAGE)
    for y in (-.185, .185): cube(s, (bx + k * .255, by + y, bz), (.065, .065, .040), BRASS, metal=True)
    m.plate(s, [(-.07, 0), (0, -.09), (.07, 0), (0, .09)], .02, BRASS, at=(bx + k * .145, by, bz - .018), rot=rx(90), metal=True)
    for i in range(5): cube(s, (bx + k * (.125 + .012 * (i % 2)), by + .13 - i * .065, bz + .055), (.17 - .04 * (i % 2), .020, .006), INK if (i + k) % 3 else DARK, **(dict(glow=3) if (i + k) % 3 else {}))
m.tube([(bx, by - .20, bz - .01), (bx, by + .20, bz - .01)], .028, COVER, 'book', seg=6)
m.tube([(bx, by - .19, bz + .02), (bx + .01, by - .27, bz - .03), (bx, by - .31, bz - .12)], [(.018, .004)] * 3, RUST, 'book', seg=4)
cube('page', (bx + .125, by, bz + .062), (.235, .365, .004), '#fff8e2')
# ---- effect props
m.ball('blob', (*Q, .33), .085, INK, seg=8, rings=5, glow=3)
for a in range(4): m.ball('blob', (Q[0] + .11 * cos(a * 1.6), Q[1] + .11 * sin(a * 1.6), .38 + .04 * (a % 2)), .026, INK, seg=5, rings=4, glow=3)
m.spike('streak', (*Q, .62), (*Q, -.25), .060, INK, seg=4, glow=3)
m.tube([(Q[0], Q[1], 1.1), (Q[0], Q[1], .3)], [.13, .012], INK, 'streak', seg=5, glow=2, cap=False)
cube('snack', (.43, -.39, .87), (.15, .16, .010), PAGE, rot=rx(25)); cube('snack', (.43, -.39, .88), (.09, .02, .010), INK, rot=rx(25), glow=3)
rn = random.Random(4)
def sheet(bone, at, w, h, d, q, color, **kw):
    v = [(-w, -d, -h), (w, -d, -h), (w, -d, h), (-w, -d, h), (w, d, -h), (-w, d, -h), (-w, d, h), (w, d, h)]
    m.raw([Vector(at) + q.q @ Vector(p) for p in v], [[0, 1, 2, 3], [4, 5, 6, 7]], bone, color, **kw)
for b, n, r, h in (('storm1', 11, .62, (.35, 1.9)), ('storm2', 14, 1.02, (.15, 1.5))):
    for i in range(n):
        a = 2 * pi * i / n; q = rz(math.degrees(a) + 90) * rx(rn.uniform(-55, 55)) * ry(rn.uniform(-35, 35)); z = lerp(*h, rn.random())
        sheet(b, (r * cos(a), r * sin(a), z), .10, .13, .004, q, PAGE if i % 3 else PAPER)
        if i % 2: sheet(b, (r * cos(a), r * sin(a), z), .06, .025, .008, q, INK, glow=3)
def flat_ring(bone, r0, r1, n, color, z=.012, cog=0, **kw):
    v = [((r + (cog if j % 2 else 0)) * cos(2 * pi * j / n), (r + (cog if j % 2 else 0)) * sin(2 * pi * j / n), z) for r in (r0, r1) for j in range(n)]
    m.raw(v, [[j, n + j, n + (j + 1) % n, (j + 1) % n] for j in range(n)], bone, color, **kw)
flat_ring('ring', .92, 1.0, 28, INK, glow=3); flat_ring('ring', .62, .66, 16, INK, cog=.10, glow=3)
v = [(0, 0, .02)] + [((.42 + .09 * sin(j * 2.3) + .05 * cos(j * 4.1)) * cos(2 * pi * j / 18), (.42 + .09 * sin(j * 2.3) + .05 * cos(j * 4.1)) * sin(2 * pi * j / 18), .012) for j in range(18)]
m.raw(v, [[0, 1 + j, 1 + (j + 1) % 18] for j in range(18)], 'puddle', '#128a72', glow=1.2)

# ---------- animation: a clip gives values for channels, build() makes the pose with reach, planted feet and overlap
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
Z3, Z6 = (0, 0, 0), (0, 0, 0, 0, 0, 0)
BASE = dict(root=Z6, hips=(0, 0, -.035, 0, 0, 0), S=1.0, chest=(-7, 0, 0), neck=Z3, head=(5, 0, 0), jaw=0.0, eyes=1.0, ink=Z6,
            RH=(-.44, -.25, .96, 6, -7, 0), LH=(.42, -.29, .97, 0, 0, 0), wR=0.0, wL=0.0, quill=Z3,
            FL=(0, 0, 0, 0), FR=(0, 0, 0, 0), free=0.0, TL=Z3, TR=Z3, KL=0.0, KR=0.0, back=0.0, tail=(0, 0),
            book=(0, 0, 0, 20, -20, 0), open=16.0, flip=0.0, blob=0.0, streak=0.0, snack=0.0, storm=0.0, spin=0.0, ring=0.0, puddle=0.0)
def R(v): return rz(v[2]) * ry(v[1]) * rx(v[0])
def P(v): return move(*v[:3]) * R(v[3:])
def keyed(**ch):
    ks = {c: ([] if k[0][0] == 0 else [(0, BASE[c])]) + list(k) + ([] if k[-1][0] == 1 else [(1, BASE[c])]) for c, k in ch.items()}
    return lambda t: {c: track(t, *k) for c, k in ks.items()}
def body(v): return {'root': P(v['root']), 'hips': P(v['hips']) * size(v['S']), 'chest': R(v['chest'])}
def hand(p, s, v, k):
    D = m.deltas(p, 'chest'); C, O = D['chest'], D['root']; a = Vector(v[:3]); q = R(v[3:]).q; x = 1 if s == '_l' else -1
    cq, oq = C.decompose()[1], O.decompose()[1]
    m.reach(p, 'arm' + s, 'fore' + s, (C @ a).lerp(O @ a, k), cq @ Vector((.55 * x, .65, -.55)), last='hand' + s, last_pose=Pose((cq @ q).slerp(oq @ q, k)))
def place(p, bone, at, q, k=1.0):
    """Lets go of a part: moves it to a place of its own in model space."""
    par = m.bones[bone][2]; h = m.bones[bone][0]; D = m.deltas(p, bone); d, cur = D[par], D[bone]
    q = cur.decompose()[1].slerp(q, k); at = (cur @ h).lerp(Vector(at), k)
    p[bone] = Pose(d.decompose()[1].inverted() @ q, d.inverted() @ at - h, p[bone].s if bone in p else None)
def build(f, t, secs, loop):
    v = dict(BASE, **f(t)); d = .1 / secs; w = dict(BASE, **f((t - d) % 1.0 if loop else max(t - d, 0)))
    p = body(v); D0 = m.deltas(body(w), 'chest')['chest']; D1 = m.deltas(p, 'chest')['chest']; c = Vector((0, .1, 1.1)); vel = (D1 @ c - D0 @ c) / .1
    up = D1.decompose()[1] @ Vector((0, 0, 1)); lean = math.degrees(math.atan2(up.y, up.z)) * (1 - v['free'])
    dx, dy = clamp(vel.y * 16 + v.get('wind', 0), -45, 45), clamp(vel.x * 16, -35, 35)
    # legs
    if 'gait' in v: m.step(p, t, LEGS, *v['gait'])
    else:
        O = m.deltas(p, 'root')['root']; oq = O.decompose()[1]
        if v['free'] < 1:
            for g, o in zip(LEGS, (v['FL'], v['FR'])):
                m.reach(p, g['u'], g['l'], O @ (m.bones[g['l']][1] + Vector(o[:3])), oq @ Vector((0, -1, 0)), last=g['f'], last_pose=Pose(oq @ rx(o[3]).q))
        if v['free'] > 0:
            fk = {'leg_l': R(v['TL']), 'leg_r': R(v['TR']), 'shin_l': rx(v['KL']), 'shin_r': rx(v['KR'])}
            ik = {b: p.get(b, Pose()) for b in ('leg_l', 'leg_r', 'shin_l', 'shin_r', 'foot_l', 'foot_r')}; p.update(blend(ik, fk, v['free']))
    swing = []
    for s in ('_l', '_r'): a = p['leg' + s].q @ Vector((0, 0, -1)); swing.append(math.degrees(math.atan2(-a.y, max(-a.z, .2))))
    p['hem_b'] = rx(clamp(min(swing + [0]) * .8, -40, 0) * (1 - v['free']) + dx * .7 + v['back']) * ry(dy)
    p['tail1'] = rx(clamp(dx * 1.2 - lean, -60, 30) + v['tail'][0]) * ry(dy * 1.3); p['tail2'] = rx(clamp(dx * 1.4, -50, 25) + 4 * wave(t) + v['tail'][1]) * ry(dy)
    p['keys'] = rx(dx * 1.5 - lean * .8 + v['back'] * -.9) * ry(dy * 1.6 + 5 * wave(t))
    # head
    p.update({'neck': R(v['neck']), 'head': R(v['head']) * size(1.15), 'jaw': rx(-v['jaw']), 'eyes': size(v['eyes']),
              'ink': P(v['ink']) * rx(clamp(-dx * .25, -9, 9)) * ry(clamp(-dy * .3, -9, 9))})
    hand(p, '_r', v['RH'], v['wR']); hand(p, '_l', v['LH'], v['wL']); p['quill'] = R(v['quill'])
    a = v['open']; p.update({'book': P(v['book']), 'cover_l': ry(-a), 'cover_r': ry(a), 'page': ry(-(a + (180 - 2 * a) * (v['flip'] % 1.0)))})
    for b in ('blob', 'streak', 'snack', 'ring', 'puddle'):
        if v[b] > .01: p[b] = size(v[b])
    if 'ring' in p: p['ring'] = p['ring'] * rz(-60 * t)
    if v['storm'] > .01: p['storm1'] = size(v['storm']) * rz(v['spin']); p['storm2'] = size(v['storm']) * rz(v['spin'] * .6)
    if 'post' in v: v['post'](p)
    return p

def add(a, *b): return tuple(a[i] + b[i] for i in range(len(b))) + tuple(a[len(b):])

def idle(t):
    b = wave(t); up = bump(t, .62, .75, .96); f = ramp(t, .40, .58)
    return dict(hips=(.008 * wave(t, .2), 0, -.035 + .008 * b, 0, 0, 0), chest=(-7 + 1.5 * b, 0, 5 - 9 * up), head=(-4 + 11 * up - b, 6 * (1 - up), 26 - 40 * up),
                jaw=5 * abs(wave(t, 0, 4)) * (1 - up), RH=add(BASE['RH'], 0, 0, .012 * b, 4 * wave(t, .2)), LH=add(BASE['LH'], 0, 0, .015 * wave(t, .1), 0, 0, -10 * f * (1 - ramp(t, .6, .8))),
                book=add(BASE['book'], 0, 0, .035 * wave(t, -.1), 3 * wave(t, .3), 3 * b), flip=f if f < 1 else 0, eyes=1 - .9 * bump(t, .88, .905, .93))
def gait(t, stride, lift, duty, lean, amp, ph):
    c = wave(t, .25); b = wave(t, ph, 2)
    return dict(gait=(stride, lift, duty), wind=-6 - 9 * amp, hips=(.018 * wave(t, -.05), 0, -.06 + .017 * amp * b, -lean, 2.5 * wave(t, -.05), -7 * c), chest=(-7 - lean * .5, 0, 11 * c),
                head=(6 + lean * 1.3 + 3 * b, 0, -4 * c), jaw=4 * amp * abs(c), RH=(-.44, -.27 - .11 * amp * c, .98 + .02 * b, 14 + 8 * lean / 6 + 9 * amp * c, -8, 0),
                LH=(.42, -.32 + .05 * amp * c, 1.0, 0, 0, 0), book=(.02, -.02 + .05 * wave(t, .1), .03 + .04 * wave(t, .3, 2), 20 + 6 * amp * wave(t, .1, 2), -20, 0),
                open=16 + 9 * amp * (1 + wave(t, .3, 2)), ink=(0, 0, .012 * amp * max(wave(t, ph - .15, 2), 0), 0, 0, 0))
stab = keyed(hips=[(.10, (0, .02, -.05, 2, 0, -8)), (.30, (0, .13, -.10, 10, 0, -34)), (.41, (0, -.30, -.14, -12, 0, 26)), (.56, (0, -.32, -.15, -13, 0, 28)), (.78, (0, -.10, -.05, -3, 0, 8))],
             chest=[(.30, (2, 0, -22)), (.41, (-14, 0, 20)), (.56, (-16, 0, 22)), (.8, (-6, 0, 4))], head=[(.30, (-4, 0, 48)), (.41, (20, 0, -40)), (.56, (22, 0, -42))],
             jaw=[(.28, 3), (.40, 26), (.6, 14)], RH=[(.12, (-.46, -.18, 1.02, 40, 0, 0)), (.30, (-.44, .20, 1.24, 98, 0, 20)), (.40, (-.26, -.62, 1.30, 116, 0, -46)), (.56, (-.26, -.60, 1.28, 114, 0, -48)), (.78, (-.42, -.34, 1.06, 40, 0, -10))],
             LH=[(.30, (.34, -.46, 1.12, 20, 0, 0)), (.41, (.55, .16, 1.15, -40, 0, 30)), (.58, (.53, .16, 1.12, -40, 0, 30))],
             FR=[(.27, (0, 0, 0, 0)), (.34, (0, -.18, .10, 12)), (.41, (0, -.40, 0, 0)), (.68, (0, -.40, 0, 0)), (.78, (0, -.18, .07, -14)), (.88, (0, 0, 0, 0))],
             FL=[(.30, (0, 0, 0, 0)), (.41, (0, .12, 0, -22)), (.66, (0, .12, 0, -22)), (.8, (0, 0, 0, 0))],
             book=[(.30, (.06, .10, .04, 20, -20, 0)), (.44, (.16, .34, .10, 5, -30, 20)), (.6, (.14, .30, .10, 10, -30, 15))], open=[(.35, 60), (.55, 50)], streak=[(.33, 0), (.41, 1), (.56, .02), (.6, 0)])
bolt = keyed(hips=[(.24, (.03, .02, -.03, 3, 0, -10)), (.42, (0, .14, -.08, 12, 0, -24)), (.55, (0, -.14, -.10, -10, 0, 20)), (.70, (0, -.15, -.11, -11, 0, 22))],
             chest=[(.24, (4, -6, -6)), (.42, (12, 0, -16)), (.55, (-18, 0, 16)), (.70, (-20, 0, 20))], head=[(.24, (-8, -22, -14)), (.42, (-14, 0, 34)), (.55, (20, 0, -26)), (.72, (22, 0, -30))],
             jaw=[(.24, 8), (.42, 4), (.54, 24), (.75, 6)],
             RH=[(.20, (-.40, -.10, 1.86, 0, -74, 0)), (.25, (-.38, -.10, 1.80, 0, -80, 0)), (.30, (-.40, -.08, 1.88, 0, -80, 0)), (.43, (-.40, .12, 1.74, 215, -10, 0)), (.55, (-.30, -.56, 1.34, 104, 0, -24)), (.66, (-.22, -.50, 1.02, 64, 0, -40)), (.80, (-.36, -.34, .98, 30, 0, -10))],
             LH=[(.24, (.42, -.28, 1.12, 10, 0, 0)), (.42, (.28, -.52, 1.26, 10, 0, 0)), (.56, (.50, .08, 1.06, -20, 0, 20)), (.72, (.50, .08, 1.06, -20, 0, 20))],
             FL=[(.34, (0, 0, 0, 0)), (.40, (0, -.10, .09, 8)), (.50, (0, -.24, 0, 0)), (.78, (0, -.24, 0, 0)), (.87, (0, -.1, .05, -8)), (.95, (0, 0, 0, 0))],
             book=[(.24, (0, 0, .05, 24, -24, 0)), (.42, (.05, .1, .1, 30, -20, 0)), (.55, (.14, .22, .04, 0, -20, 14)), (.72, (.12, .2, .06, 8, -20, 10))],
             ink=[(.22, Z6), (.25, (0, 0, -.012, 0, -7, 0)), (.30, (0, 0, .02, 0, 6, 0)), (.36, Z6)], blob=[(.24, 0), (.32, .45), (.45, 1.1), (.54, 1.25), (.56, 0)])
storm_k = keyed(hips=[(.12, (0, 0, -.12, -8, 0, 0)), (.32, (0, .02, .16, 10, 0, 0)), (.44, (0, .03, .20, 13, 0, 0)), (.50, (0, -.03, -.17, -14, 0, 0)), (.72, (0, -.02, -.13, -10, 0, 0))],
                chest=[(.12, (-16, 0, 0)), (.32, (10, 0, 0)), (.44, (14, 0, 0)), (.50, (-22, 0, 0)), (.72, (-18, 0, 0))], head=[(.12, (-10, 0, 0)), (.32, (16, 0, 0)), (.44, (20, 0, 0)), (.50, (18, 0, 0)), (.72, (24, 0, 0))],
                jaw=[(.12, 0), (.34, 24), (.44, 16), (.50, 30), (.70, 26)],
                RH=[(.12, (-.30, -.40, 1.02, 30, 0, 20)), (.32, (-.50, -.12, 1.80, 150, -20, 0)), (.44, (-.46, .02, 1.88, 178, -10, 0)), (.50, (-.66, -.36, 1.12, 88, 0, 42)), (.72, (-.68, -.34, 1.16, 86, 0, 48))],
                LH=[(.12, (.30, -.44, 1.0, 0, 0, 0)), (.32, (.50, -.12, 1.80, 90, 0, 0)), (.44, (.44, .02, 1.88, 100, 0, 0)), (.50, (.68, -.32, 1.12, 10, 0, 40)), (.72, (.70, -.30, 1.16, 24, 0, 46))],
                FL=[(.24, (0, 0, .03, -20)), (.44, (.02, .04, .13, -48)), (.50, (.08, -.06, 0, 0)), (.76, (.08, -.06, 0, 0)), (.84, (.04, -.03, .05, 0)), (.92, (0, 0, 0, 0))],
                FR=[(.24, (0, 0, .03, -20)), (.44, (-.02, .08, .16, -52)), (.50, (-.08, .06, 0, 0)), (.80, (-.08, .06, 0, 0)), (.88, (-.04, .03, .05, 0)), (.96, (0, 0, 0, 0))],
                book=[(.14, (-.40, -.10, .02, 10, 0, 0)), (.34, (-.52, .22, 1.02, -18, 0, 0)), (.46, (-.52, .26, 1.14, -30, 0, 0)), (.50, (-.52, .10, .86, -6, 0, 0)), (.70, (-.52, .14, .94, -14, 0, 0)), (.9, (-.1, .02, .16, 14, -14, 0))],
                open=[(.14, 80), (.30, 10), (.46, 30), (.50, -12), (.72, -4)], storm=[(.18, 0), (.34, .5), (.46, .62), (.56, 1.7), (.72, 1.95), (.86, 0)], ring=[(.40, 0), (.56, 2.3), (.74, 2.55), (.84, 0)])
def special(t): return dict(storm_k(t), spin=1000 * t * (1 + .3 * t), flip=(t * 14) % 1.0 if .28 < t < .8 else 0)
hit_k = keyed(hips=[(.22, (0, .10, -.07, 12, 0, 10)), (.5, (0, .06, -.05, 5, 0, 4))], chest=[(.22, (14, 6, 12)), (.5, (0, 0, 4))], head=[(.16, (24, 10, 30)), (.34, (10, -14, -26)), (.52, (14, 8, 14)), (.70, (4, -4, -6))],
              jaw=[(.2, 34), (.4, 6), (.55, 18)], ink=[(.25, (0, .02, .07, 14, 8, 0)), (.5, (0, 0, 0, -6, 0, 0))], RH=[(.25, (-.56, -.30, 1.12, 20, -34, 0))], LH=[(.25, (.52, -.34, 1.24, 60, 0, 0))],
              FL=[(.12, (0, .05, .05, 0)), (.25, (0, .14, 0, 0)), (.6, (0, .14, 0, 0)), (.8, (0, .05, .04, 0))], book=[(.25, (.10, -.04, .16, 40, 20, 24)), (.6, (.03, 0, -.05, 10, -26, -6))], open=[(.25, 50), (.55, 4)])
def lost(t):
    """Death: the skull jumps off, rolls away and spills the ink."""
    def post(p):
        k = ramp(t, .22, .62); z = .75 * bump(t, .18, .36, .62) + .10 * bump(t, .60, .67, .75); r = ramp(t, .24, .80)
        if k > 0:
            x, y = lerp(0, .52, k) + .10 * ramp(t, .6, .85), lerp(-.11, -.62, k) - .10 * ramp(t, .6, .85); s = m.deltas(p, 'neck')['neck'] @ Vector((0, -.11, 1.48))
            c = Vector((x, y, lerp(s.z, .245, k) + z)); q = (rz(28) * rx(16 * ramp(t, .5, .8)) * ry(track(t, (.2, 0), (.8, 382), (.9, 366), (1, 370)))).q       # c: the middle of the skull
            place(p, 'head', c - q @ Vector((0, -.03, .165)) * 1.15, q, ramp(t, .20, .32))
            a = ramp(t, .5, .72); w = Vector((lerp(x, .98, a), lerp(y, -.50, a), .17 + .28 * bump(t, .48, .58, .72)))
            if a > 0: place(p, 'ink', w, (rz(20) * ry(98 + 14 * bump(t, .72, .8, .9))).q, ramp(t, .48, .54))
    return post
death_k = keyed(hips=[(.14, (0, .07, -.05, 10, 0, 0)), (.34, (0, .02, -.28, 0, 0, 0)), (.58, (0, .05, -.71, 0, 0, 0)), (.66, (0, .05, -.66, 0, 0, 0)), (.74, (0, .05, -.70, 0, 0, 0)), (1, (0, .05, -.70, 0, 0, 0))],
                chest=[(.14, (12, 0, 0)), (.34, (-10, 0, 6)), (.62, (-76, 6, 10)), (.70, (-70, 6, 10)), (.78, (-78, 6, 10)), (1, (-78, 6, 10))], neck=[(.6, (-6, 0, 0)), (1, (-6, 0, 0))], jaw=[(.2, 30), (.5, 8), (.64, 30), (.8, 3), (1, 3)],
                eyes=[(.6, 1), (.72, .3), (.78, .7), (.92, .02), (1, .02)],
                RH=[(.16, (-.52, -.28, 1.20, 30, -30, 0)), (.40, (-.62, -.15, .70, 60, -40, 20)), (.64, (-.62, -.50, .07, 90, 0, 26)), (1, (-.62, -.50, .07, 90, 0, 26))], wR=[(.3, 0), (.6, 1), (1, 1)],
                LH=[(.16, (.50, -.30, 1.30, 60, 0, 0)), (.40, (.60, -.20, .70, 0, 0, 0)), (.64, (.36, -.62, .06, -4, 0, 30)), (1, (.36, -.62, .06, -4, 0, 30))], wL=[(.3, 0), (.6, 1), (1, 1)],
                free=[(.14, 0), (.44, 1), (1, 1)], TL=[(.14, Z3), (.58, (30, -66, 0)), (1, (30, -66, 0))], TR=[(.14, Z3), (.58, (52, 62, 0)), (1, (52, 62, 0))], KL=[(.14, 0), (.4, -70), (.58, -84), (1, -84)], KR=[(.14, 0), (.4, -70), (.58, -62), (1, -62)],
                back=[(.3, 0), (.6, -58), (1, -58)], tail=[(.3, (0, 0)), (.62, (24, -10)), (.70, (8, -14)), (.78, (14, 6)), (1, (14, 6))], book=[(.2, (.05, 0, .10, 20, -20, 0)), (.52, (.22, .42, -1.14, 0, 0, 30)), (.6, (.24, .44, -1.06, 0, 0, 34)), (.68, (.25, .45, -1.19, 0, 0, 36)), (1, (.25, .45, -1.19, 0, 0, 36))],
                open=[(.3, 60), (.52, 20), (.62, 40), (.7, 3), (1, 3)], puddle=[(.60, 0), (.86, .6), (1, .7)])
def death(t):
    v = death_k(t); post = lost(t)
    def both(p):
        post(p)
        if 'puddle' in p: p['puddle'] = p['puddle'] * move(.98, -.62, .0)
    return dict(v, post=both)
def sleep(t):
    b = wave(t); nod = bump(t, .72, .80, .97)
    return dict(hips=(0, .16, -.735, 0, 0, 0), free=1.0, TL=(86, 0, 13), TR=(84, 0, -15), KL=-5, KR=-3, back=-66, tail=(-24, -4), chest=(-24 + 2.5 * b + 5 * nod, 0, 3), neck=(-14, 0, 0), head=(-20 + 2 * b + 10 * nod, 10, 6), jaw=9 + 6 * b, eyes=.12,
                book=(-.50, .02, -.93, -4, 0, 4), open=4 + 1.5 * b, RH=(-.50, -.14, .075, 92, 0, 10), wR=1.0, LH=(.24, -.42, .37, -8, 0, -34), wL=1.0, ink=(0, 0, 0, -6, 8, 0))
def eat(t):
    k = ramp(t, .10, .30) * (1 - ramp(t, .78, .96)); c = k * (.5 + .5 * wave(t, 0, 5)); s = track(t, (.0, 0), (.1, 1), (.32, 1), (.42, .8), (.52, .62), (.62, .42), (.74, .02), (.8, 0))
    return dict(hips=(0, 0, -.035 - .01 * c, 0, 0, 0), chest=(-7 - 3 * k, 0, 6 * k), head=(5 - 6 * k + 5 * c, 5 * k, 10 * k), jaw=4 + 24 * c, snack=1.35 * s, RH=add(BASE['RH'], 0, 0, .01 * c),
                LH=tuple(lerp(a, b, k) for a, b in zip(BASE['LH'], (.21, -.50, 1.42 - .02 * c, 14, 0, -72))), book=add(BASE['book'], .30 * k, .26 * k + .010 * wave(t, 0, 10), .10 * k, 0, -8 * k + 3 * wave(t, 0, 10)), open=16 + 26 * k)
NIB = Vector((0, Q[1] + .20, .335 - .82))
def work(t):
    w = 1 - ramp(t, .70, .78) * (1 - ramp(t, .92, 1)); x = track(t, (0, 0), (.22, 1), (.27, 0), (.46, 1), (.51, 0), (.69, 1), (1, 0)); y = track(t, (0, 0), (.22, 0), (.27, 1), (.46, 1), (.51, 2), (.70, 2), (1, 0))
    q = rz(-6) * ry(-26 + 5 * wave(t, 0, 14) * w) * rx(34); n = Vector((-.24 + .19 * x, -.46 - .055 * y, 1.215 + .018 * w * abs(wave(t, 0, 14)) + .16 * (1 - w))) - q.q @ NIB
    return dict(hips=(0, .02, -.05, 0, 0, 0), chest=(-13 + 5 * (1 - w), 0, -4), neck=(-8 * w, 0, 0), head=(-14 * w + 6 + 1.5 * wave(t, 0, 7) * w, 0, 8 - 14 * x * w), jaw=8 * abs(wave(t, 0, 3)) * w,
                RH=(*n, 34, -26 + 5 * wave(t, 0, 14) * w, -6), wR=1.0, LH=(.24, -.32, 1.02, 0, 0, -10), wL=1.0, book=(-.52, -.10, -.08 + .01 * wave(t), 26, 0, 0), open=8.0, flip=ramp(t, .76, .92) if t < .92 else 0)
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    return dict(root=(0, 0, .42, 0, 6 * s, 0), free=1.0, TL=(24 + 34 * k, -8, 0), TR=(24 - 34 * k, 8, 0), KL=-42 + 26 * k, KR=-42 - 26 * k, chest=(4, 5 * s, 0), head=(-6, -8 * s, 24 * s), jaw=16 + 12 * k,
                RH=(-.60, -.24, 1.42 + .12 * k, 20 + 20 * k, -36, 0), LH=(.58, -.22, 1.46 - .14 * k, 60, 0, 10), ink=(0, 0, .02 * abs(k), 5 * k, 0, 0),
                book=(.24, -.10, .22 + .10 * wave(t, .1, 2), 10, -10 * s, 20), open=6 + 34 * wave(t, .25, 4))
def cheer(t):
    j = abs(wave(t)); s = wave(t)
    return dict(root=(0, 0, .20 * j, 0, 0, 0), hips=(0, 0, -.05 - .06 * (1 - j), 0, 0, 0), chest=(2, 5 * s, 0), head=(4, 0, 360 * smooth(t)), jaw=24 * j, ink=(0, 0, .16 * abs(wave(t, -.06)), 0, 0, -300 * smooth(t)),
                RH=(-.44, -.10, 1.72 + .08 * j, 0, -14 + 20 * s, 0), LH=(.46, -.10, 1.74 + .08 * j, 90, 0, 20 * s), free=.55 * j, TL=(44, -20, 0), TR=(44, 20, 0), KL=-60, KR=-60,
                book=(.16, .02, .25 + .16 * abs(wave(t, .1)), 0, -20, 0), open=10 + 32 * wave(t, .1, 2))
def spawn(t):
    s = track(t, (0, .02), (.26, .02), (.46, 1.12), (.56, .96), (.64, 1), (1, 1)); k = 1 - ramp(t, .44, .60); b = ramp(t, .60, .86); a = bump(t, .28, .50, .72)
    l = lambda n, g: tuple(lerp(x, y, a) for x, y in zip(BASE[n], g))
    return dict(S=s, hips=(0, 0, lerp(BASE['hips'][2], 0, k) + .86 * (min(s, 1) - 1) + .22 * bump(t, .3, .48, .62) - .10 * bump(t, .56, .66, .8), 0, 0, -540 * (1 - ramp(t, .24, .60))), free=k, TL=(14, -6, 0), TR=(-6, 6, 0), KL=-24, KR=-30, chest=(-7 + 16 * a, 0, 0), head=(5 + 10 * a, 0, 30 * bump(t, .68, .80, .95)), jaw=24 * a,
                RH=l('RH', (-.50, -.16, 1.66, 0, -30, 0)), LH=l('LH', (.52, -.16, 1.64, 80, 0, 0)), ink=(0, 0, .22 * bump(t, .46, .58, .70), 0, 0, 0),
                book=tuple(lerp(x, y, b) for x, y in zip((-.52, .40, -1.185 + .12 * bump(t, .02, .10, .18), 0, 0, 0), BASE['book'])), open=track(t, (0, 88), (.12, 88), (.24, 2), (.6, 2), (.8, 40), (1, BASE['open'])),
                storm=.62 * bump(t, .20, .46, .76), spin=900 * t, puddle=1.3 * bump(t, .14, .34, .80))

def clip(name, secs, f, speed=None): m.clip(name, secs, lambda t: build(f, t, secs, name in LOOPS), speed=speed)
clip('idle', 3.2, idle)
clip('walk', .95, lambda t: gait(t, .52, .09, .6, 5, 1, -.35), speed=.52 / (.6 * .95))
clip('run', .56, lambda t: gait(t, .66, .15, .45, 14, 1.6, .30), speed=.66 / (.45 * .56))
clip('attack_a', 1.0, stab); clip('attack_b', 1.25, bolt); clip('special', 2.4, special)
clip('hit', .5, hit_k); clip('death', 1.9, death); clip('sleep', 3.6, sleep); clip('eat', 1.8, eat)
clip('work', 3.0, work); clip('carried', 1.2, carried); clip('cheer', 1.0, cheer); clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Quill stab', 'melee', .41, 1.8, INK, about='A long lunge with a quill as sharp as his notes.')
m.attack('attack_b', 'Ink bolt', 'projectile', .69, 8, INK, damage='magic', radius=.5, effect='slow', bone='quill', at=(*Q, .33), about='Dips the quill in his own hat and flicks a clinging blob.')
m.attack('special', 'Page storm', 'area', [1.25, 1.55, 1.8], 0, INK, damage='magic', radius=2.5, bone='root', at=(0, 0, .8), about='The book throws all its pages around him; sharp paper cuts three times.')
m.done()
