"""Starscribe: the old star mage. A vast bent hat full of stars, a white beard to the belly, half-moon glasses, and a
staff with a caught star in it that small rings turn around."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
from forge import _skin

BLUE, BLUE_D, NIGHT, GOLD, ORANGE = '#2f63dd', '#1f45ad', '#1b2766', '#f0b93a', '#f08327'
SKIN, BEARD, BEARD_D, CREAM, WOOD, STAR, ICE = '#a9683f', '#fbfaf4', '#d4d9e4', '#f3e8cf', '#7b4a28', '#ffe27a', '#6fd2ff'
m = Model('starscribe', 'Starscribe', height=2.0, side='hero', about='Has mapped every star and now throws them. Keeps far from the fight, and blinks away when it comes to him.')

# ---- bones
S = (-.42, -.255)                          # the staff's axis
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .82), (0, .02, 1.0), 'root')
m.bone('chest', (0, .02, 1.02), (0, 0, 1.30), 'hips')
m.bone('head', (0, -.04, 1.36), (0, -.08, 1.60), 'chest')
m.bone('eyes', (0, -.24, 1.50), (0, -.24, 1.56), 'head')
m.bone('brow', (0, -.25, 1.555), (0, -.25, 1.62), 'head')
m.bone('beard1', (0, -.20, 1.39), (0, -.31, 1.18), 'head')
m.bone('beard2', (0, -.31, 1.18), (0, -.36, .97), 'beard1')
m.bone('beard3', (0, -.36, .97), (.03, -.37, .72), 'beard2')
m.bone('hat', (0, -.06, 1.60), (0, -.05, 1.80), 'head')
m.bone('hat2', (.005, -.03, 1.82), (.04, .06, 2.0), 'hat')
m.bone('hat3', (.05, .09, 2.01), (.11, .33, 1.98), 'hat2')
m.bone('charm', (.12, .40, 1.88), (.12, .40, 1.76), 'hat3')
m.bones_lr('arm', (.22, 0, 1.25), (.40, .06, .99), 'chest')
m.bones_lr('fore', (.40, .06, .99), (.42, -.18, .84), 'arm')
m.bones_lr('hand', (.42, -.18, .84), (.42, -.32, .83), 'fore')
m.bone('staff', (*S, .84), (*S, 1.2), 'hand_r')
m.bone('orb', (*S, 1.73), (*S, 1.85), 'staff')
m.bone('rings', (*S, 1.73), (S[0], S[1] + .1, 1.80), 'staff')
m.bones_lr('leg', (.12, .02, .79), (.14, -.03, .44), 'hips')
m.bones_lr('shin', (.14, -.03, .44), (.14, .03, .09), 'leg')
m.bones_lr('foot', (.14, .03, .09), (.14, -.18, .05), 'shin')
m.bone('hem_b', (0, .10, .88), (0, .30, .20), 'hips')
m.bone('cape1', (0, .20, 1.26), (0, .33, .85), 'chest')
m.bone('cape2', (0, .33, .85), (0, .40, .40), 'cape1')
m.bone('scope', (.27, -.08, .95), (.31, -.08, .62), 'hips')
m.bone('bolt', (*S, 1.73), (*S, 1.95), 'staff', hidden=True)
m.bone('snack', (.42, -.31, .88), (.42, -.31, .98), 'hand_l', hidden=True)
m.bone('frost', (0, 0, .01), (0, 0, .3), 'root', hidden=True)
m.bone('wave1', (0, 0, .01), (0, 0, .2), 'root', hidden=True)
m.bone('flash', (0, 0, 1.05), (0, 0, 1.3), 'root', hidden=True)
m.bone('const', (.57, -.35, 1.45), (.57, -.35, 1.6), 'root', hidden=True)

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
        lo, hi = rings[0], rings[-1]; v = [(0, lo[1], lo[0] + min(.22, (hi[0] - lo[0]) * .8))] + v + [(0, hi[1], hi[0])]; f = _skin(len(rings), seg)
    n0 = len(m.v); m.raw(v, f, [wf(*p) for p in v] if callable(wf) else wf, color, **kw)
    if not arc: m.c[n0] = tuple(c * .15 for c in m.c[n0])               # dark below the robe
def star(bone, at, r, color=STAR, rot=None, inner=.46, th=.022, n=5, **kw):
    o = [((r if i % 2 == 0 else r * inner) * cos(pi / 2 + i * pi / n), (r if i % 2 == 0 else r * inner) * sin(pi / 2 + i * pi / n)) for i in range(2 * n)]
    q = rot.q if rot else Quaternion(); bw = kw.pop('bones', None); k = len(o) + 1; o = [(0, 0)] + o                  # two flat fans: 20 triangles
    v = [(x, sg * th * (.5 if i == 0 else .15), z) for sg in (-1, 1) for i, (x, z) in enumerate(o)]
    fc = [[0, i, i % (k - 1) + 1] for i in range(1, k)]; fc += [[k + a, k + c, k + b] for a, b, c in fc]
    m.raw([Vector(at) + q @ Vector(p) for p in v], fc, [bw(x, z) for x, z in o] * 2 if bw else bone, color, **kw)
def crystal(bone, a, b, r, color, **kw):
    a, b = Vector(a), Vector(b); m.raw([a + Vector((r, 0, 0)), a + Vector((0, r, 0)), a - Vector((r, 0, 0)), a - Vector((0, r, 0)), b], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]], bone, color, shade=.25, **kw)
def skirt(x, y, z):
    k = smooth((.92 - z) / .55) * .86; s = smooth(.5 + x / .32); b = clamp(y / .24) * .8
    return {'hips': 1 - k, 'leg_l': k * s * (1 - b), 'leg_r': k * (1 - s) * (1 - b), 'hem_b': k * b}

# ---- robe
RINGS = [(.12, .04, .375, .315), (.19, .037, .36, .308), (.36, .03, .32, .295), (.58, .0, .288, .285), (.80, -.03, .27, .275), (.98, -.03, .25, .25)]
cloth(RINGS, skirt, BLUE_D, color2=BLUE)
cloth(RINGS[:2], skirt, GOLD, off=.014, seg=14, arc=(0, 360))
cloth(RINGS[1:], skirt, CREAM, seg=3, arc=(-109, -71), off=.014)
for a in ((-114, -109), (-71, -66)): cloth(RINGS[1:], skirt, GOLD, seg=1, arc=a, off=.018)
for z, r, y in ((.32, .055, -.290), (.50, .045, -.305), (.67, .035, -.316)): star('hips', (0, y, z), r, ORANGE, bones=lambda x, zz, z=z: skirt(x, -.3, z + zz))
m.tube([(0, -.02, .90), (0, -.045, 1.02), (0, -.01, 1.18), (0, .0, 1.32), (0, -.03, 1.42)], [.262, .268, .235, .17, .09], BLUE, ['hips', 'chest'], seg=12)
m.lathe('hips', (0, -.035, .925), [(.268, 0), (.290, .035), (.280, .085)], ORANGE, seg=14)
star('hips', (.0, -.335, .965), .075, GOLD, metal=True, th=.04)
m.tube([(-.09, -.31, .95), (-.13, -.335, .80), (-.12, -.345, .64)], [(.035, .012), (.045, .012), (.055, .012)], ORANGE, 'scope', seg=4)      # end of the sash
cube('hips', (-.27, .02, .90), (.10, .14, .14), '#8a5a30'); cube('hips', (-.315, .02, .93), (.03, .15, .07), '#6b4322')
m.tube([(.285, -.10, .95), (.292, -.10, .84), (.294, -.10, .83), (.305, -.10, .70), (.307, -.10, .69), (.315, -.10, .60)], [.030, .030, .040, .040, .052, .052], GOLD, 'scope', seg=7, metal=True)   # telescope
# ---- mantle and cape
def mant(x, y, z):
    a = clamp((abs(x) - .12) / .2) * .55; w = {'chest': 1 - a}
    if a: w['arm_l' if x > 0 else 'arm_r'] = a
    return w
cloth([(1.10, .0, .395, .315), (1.25, .0, .365, .280), (1.375, -.01, .235, .195), (1.43, -.03, .12, .12)], mant, NIGHT, seg=14, rag=lambda j: .045 if j % 2 else -.03)
def capew(x, y, z):
    k = clamp((1.24 - z) / .84); return {'chest': clamp(1 - 4 * k), 'cape1': clamp(4 * k) * (1 - smooth((k - .30) / .45)), 'cape2': smooth((k - .30) / .45) + 1e-4}
CAPE = [(.27, .08, .405, .37), (.45, .07, .375, .35), (.70, .05, .325, .32), (.98, .02, .305, .285), (1.20, .0, .28, .25)]
cloth(CAPE, capew, NIGHT, seg=8, arc=(12, 168)); cloth([CAPE[0], (.325, .077, .396, .364)], capew, GOLD, seg=8, arc=(12, 168), off=.010)
for x, z, r, b in ((-.05, .93, .085, 'cape1'), (.13, .72, .05, 'cape1'), (-.15, .62, .055, 'cape2'), (.03, .48, .075, 'cape2'), (.17, .42, .04, 'cape2')):
    star(b, (x, .345 + (.95 - z) * .16 - abs(x) * .22 + .02, z), r, STAR, rot=rx(-8), glow=2.5)

# ---- arms, hands
m.tube([(.18, 0, 1.28), (.29, .04, 1.14), (.40, .06, 1.0), (.412, -.02, .945), (.424, -.09, .895)], [.095, .10, .105, .135, .170], BLUE, ['arm_l', 'arm_l', 'fore_l'], seg=9, mirror=True)
m.tube([(.421, -.075, .905), (.427, -.110, .880)], [.176, .182], ORANGE, 'fore_l', seg=9, mirror=True)
m.tube([(.41, -.02, .94), (.42, -.19, .84)], [.045, .040], SKIN, 'fore_l', seg=6, mirror=True)
m.ball('hand_l', (.42, -.235, .835), (.058, .065, .040), SKIN, seg=8, rings=5)
for i in range(4):
    x = .378 + i * .029; k = (i - 1.5) * .010
    m.tube([(x, -.28, .838), (x + k, -.335, .842), (x + k * 1.5, -.385, .828)], [.021, .020, .012], SKIN, 'hand_l', seg=4)
m.tube([(.375, -.22, .845), (.335, -.255, .86), (.33, -.30, .865)], [.022, .021, .013], SKIN, 'hand_l', seg=4)
m.ball('hand_r', (-.425, -.215, .835), (.052, .046, .066), SKIN, seg=8, rings=5)
for i in range(4):
    z = .782 + i * .033
    m.tube([(-.462, -.205, z), (-.474, -.275, z), (-.428, -.305, z), (-.385, -.285, z)], [.021, .021, .020, .012], SKIN, 'hand_r', seg=4)
m.tube([(-.385, -.20, .87), (-.37, -.25, .895), (-.40, -.295, .900)], [.022, .021, .013], SKIN, 'hand_r', seg=4)
# ---- legs and slippers with curled toes
m.tube([(.12, .02, .79), (.14, -.03, .44), (.14, .03, .09)], [.085, .06, .05], NIGHT, ['leg_l', 'shin_l'], seg=6, mirror=True)
m.ball('foot_l', (.14, -.03, .055), (.068, .115, .055), ORANGE, seg=7, rings=4, mirror=True)
m.tube([(.14, -.09, .05), (.143, -.18, .05), (.146, -.235, .085), (.146, -.215, .135)], [.055, .036, .024, .010], ORANGE, 'foot_l', seg=6, mirror=True)
m.ball('foot_l', (.146, -.205, .14), .020, GOLD, seg=6, rings=4, mirror=True)

# ---- head
m.ball('head', (0, -.09, 1.50), (.175, .18, .175), SKIN, seg=12, rings=8)
m.ball('head', (.178, -.07, 1.49), (.028, .045, .055), SKIN, seg=6, rings=4, mirror=True)
m.ball('head', (.088, -.232, 1.455), (.050, .035, .036), '#c47a52', seg=6, rings=3, mirror=True)      # cheeks
m.ball('head', (0, -.285, 1.462), (.044, .062, .046), '#bd7048', seg=7, rings=4)                       # nose
m.ball('eyes', (.066, -.245, 1.515), (.036, .024, .036), '#ffffff', seg=7, rings=4, mirror=True)
m.ball('eyes', (.062, -.268, 1.512), (.016, .010, .018), '#1b2a5a', seg=5, rings=3, mirror=True)
m.tube([(.066 + .046 * cos(a * pi / 5), -.290, 1.485 + .040 * sin(a * pi / 5)) for a in range(5, 11)], .007, GOLD, 'head', seg=4, metal=True, mirror=True)   # half-moon glasses
m.tube([(.020, -.290, 1.485), (.112, -.290, 1.485), (.175, -.12, 1.51)], .006, GOLD, 'head', seg=3, metal=True, mirror=True)
m.tube([(.018, -.262, 1.555), (.075, -.272, 1.580), (.135, -.235, 1.570), (.180, -.19, 1.535)], [.018, .030, .024, .005], BEARD, 'brow', seg=5, mirror=True)
m.tube([(.145, .0, 1.58), (.165, .06, 1.48), (.13, .10, 1.38), (.10, .12, 1.30)], [.05, .065, .05, .012], BEARD_D, 'head', seg=6, mirror=True)       # hair
m.ball('head', (0, .045, 1.46), (.155, .10, .13), BEARD_D, seg=8, rings=4)
m.tube([(0, -.292, 1.418), (.065, -.300, 1.405), (.135, -.262, 1.370), (.190, -.235, 1.290), (.215, -.245, 1.24)], [.022, .034, .030, .018, .005], BEARD, 'beard1', seg=6, mirror=True)   # moustache
m.ball('beard1', (0, -.272, 1.378), (.034, .02, .016), '#5e2a22', seg=6, rings=4)
m.tube([(0, -.16, 1.42), (0, -.235, 1.34), (0, -.295, 1.20), (.0, -.335, 1.05), (.01, -.355, .91), (.03, -.365, .78), (.04, -.36, .68)],
       [(.155, .085), (.165, .095), (.140, .080), (.100, .060), (.065, .045), (.035, .028), .006], BEARD, ['beard1', 'beard1', 'beard2', 'beard3'], seg=8, color2=BEARD)
for x, z, l in ((.115, 1.28, .22), (-.12, 1.26, .26), (.06, 1.10, .24)): m.spike('beard2' if z < 1.2 else 'beard1', (x, -.29 - (1.28 - z) * .3, z), (x * .75, -.335 - (1.28 - z) * .3, z - l), .042, BEARD_D, seg=5)
m.lathe('beard3', (.018, -.360, .855), [(.052, 0), (.062, .018), (.054, .036)], GOLD, seg=7, metal=True)
# ---- hat
v, n = [], 16
for r, h, g in ((.16, -.005, 0), (.40, -.030, 1), (.42, -.028, 1), (.18, .045, 0)):
    for j in range(n):
        a = 2 * pi * j / n; ft = max(-sin(a), 0) ** 2 * g; q = r * (1.04 - .30 * ft)
        v.append((q * cos(a) * 1.05, -.05 + q * sin(a), 1.625 + h + g * (.030 * sin(2 * a + .6) + .012 * cos(a)) + .085 * ft))
m.raw([(0, -.05, 1.62)] + v + [(0, -.05, 1.67)], _skin(4, n), 'hat', BLUE, shade=.06)
rim = v[2 * n:3 * n]; m.tube([(x, y, z - .006) for x, y, z in rim + rim[:1]], .014, GOLD, 'hat', seg=3)
m.tube([(0, -.06, 1.615), (0, -.055, 1.74), (.01, -.02, 1.87), (.04, .06, 1.99), (.08, .19, 2.05), (.11, .33, 1.99), (.12, .40, 1.88)], [.195, .160, .122, .088, .058, .030, .010], BLUE, ['hat', 'hat', 'hat2', 'hat3'], seg=10, color2='#4f86ff')
m.lathe('hat', (0, -.059, 1.635), [(.196, 0), (.202, .012), (.190, .062), (.18, .07)], ORANGE, seg=10)
star('hat', (0, -.262, 1.672), .058, GOLD, rot=rx(14), metal=True, th=.03)
for b, at, r, q in (('hat', (.10, -.185, 1.775), .040, rz(32) * rx(14)), ('hat2', (-.045, -.115, 1.86), .038, rz(-28) * rx(20)), ('hat2', (.115, -.02, 1.93), .032, rz(70) * rx(20)), ('hat', (-.125, .06, 1.77), .04, rz(-130) * rx(14)),
                    ('hat', (.30, -.10, 1.640), .046, rx(84)), ('hat', (-.31, -.06, 1.655), .040, rx(84)), ('hat', (-.13, .24, 1.640), .046, rx(84)), ('hat', (.22, .20, 1.650), .036, rx(84)), ('hat3', (.075, .20, 2.105), .036, rx(80))):
    star(b, at, r, STAR, rot=q, glow=2.5)
m.tube([(.12, .40, 1.885), (.12, .40, 1.80)], .005, GOLD, 'charm', seg=3); star('charm', (.12, .40, 1.745), .062, STAR, glow=2.5, th=.05)
# ---- staff
m.tube([(*S, .03), (S[0] + .012, S[1], .35), (S[0] - .005, S[1], .7), (*S, .95), (S[0] - .012, S[1], 1.25), (*S, 1.56)], [.026, .024, .027, .025, .028, .042], WOOD, 'staff', seg=7)
m.lathe('staff', (*S, .015), [(.020, 0), (.036, .02), (.034, .10), (.028, .11)], GOLD, seg=7, metal=True)
m.lathe('staff', (*S, 1.50), [(.040, 0), (.052, .02), (.050, .06), (.035, .08)], GOLD, seg=7, metal=True)
m.tube([(S[0], S[1], 1.55), (S[0] + .10, S[1], 1.60), (S[0] + .155, S[1], 1.72), (S[0] + .13, S[1], 1.84), (S[0] + .06, S[1], 1.93)], [.032, .032, .028, .020, .004], GOLD, 'staff', seg=6, metal=True)     # crescent
m.tube([(S[0], S[1], 1.55), (S[0] - .10, S[1], 1.60), (S[0] - .145, S[1], 1.70), (S[0] - .135, S[1], 1.78)], [.032, .030, .022, .004], GOLD, 'staff', seg=6, metal=True)
m.ball('orb', (*S, 1.73), .080, '#fff3b0', seg=8, rings=6, glow=4)
for q in (rx(24) * ry(18), rx(80) * ry(-30)):
    m.tube([Vector((*S, 1.73)) + q.q @ Vector((.125 * cos(a * pi / 5), .125 * sin(a * pi / 5), 0)) for a in range(11)], .0075, ICE, 'rings', seg=3, glow=1.5)
# ---- effect props
def nova(bone, at, r, color, **kw):
    for q in (rz(0), rz(90), rx(90)): star(bone, at, r, color, rot=q, inner=.34, n=4, th=r * .16, **kw)
nova('bolt', (*S, 1.73), .30, STAR, glow=2.5); m.ball('bolt', (*S, 1.73), .12, '#fff3b0', seg=7, rings=5, glow=4)
nova('flash', (0, 0, 1.05), .55, STAR, glow=2.5); star('flash', (0, 0, 1.05), .42, '#fff3b0', rot=ry(45), inner=.3, n=4, th=.1, glow=4)
rn = random.Random(9)
for i in range(14):
    a = 2 * pi * i / 14; r = 1 + .06 * (i % 2); h = rn.uniform(.24, .40)
    crystal('frost', (r * cos(a), r * sin(a), -.03), ((r + .14) * cos(a + .05), (r + .14) * sin(a + .05), h), .085, '#8fdcff')
    crystal('frost', ((r - .08) * cos(a + .16), (r - .08) * sin(a + .16), -.03), ((r - .04) * cos(a + .2), (r - .04) * sin(a + .2), h * .55), .055, '#d8f6ff')
    if i % 2: crystal('frost', (.62 * cos(a), .62 * sin(a), -.03), (.74 * cos(a), .74 * sin(a), h * .7), .06, ICE, glow=1.5)
def flat_ring(bone, r0, r1, n, color, z=.015, cog=0, **kw):
    v = [((r + (cog if j % 2 else 0)) * cos(2 * pi * j / n), (r + (cog if j % 2 else 0)) * sin(2 * pi * j / n), z) for r in (r0, r1) for j in range(n)]
    m.raw(v, [[j, n + j, n + (j + 1) % n, (j + 1) % n] for j in range(n)], bone, color, **kw)
flat_ring('wave1', .86, 1.0, 28, ICE, glow=1.5); flat_ring('wave1', .5, .56, 12, ICE, cog=.14, glow=1.5)
CS = [(.04, 1.24), (.12, 1.56), (.34, 1.44), (.50, 1.74), (.70, 1.52), (.50, 1.20)]
def sky(x, z, y=-.64): return rz(40).q @ Vector((x - .12, y, z))         # the star picture hangs to his left
for i, (x, z) in enumerate(CS): star('const', sky(x, z), .095 if i % 2 else .070, STAR, rot=rz(40), glow=2.5)
for (x, z), (x1, z1) in zip(CS, CS[1:] + CS[2:3]): m.tube([sky(x, z), sky(x1, z1)], .009, ICE, 'const', seg=3, glow=1.5)
star('snack', (.42, -.34, .915), .150, '#d9973f', rot=rx(64), inner=.6, th=.05); star('snack', (.42, -.350, .940), .105, '#fff1f1', rot=rx(64), inner=.6, th=.035)

# ---------- animation: a clip gives values for channels, build() makes the pose with reach, planted feet and overlap
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
Z3, Z6 = (0, 0, 0), (0, 0, 0, 0, 0, 0)
BASE = dict(root=Z6, hips=(0, 0, -.03, 0, 0, 0), S=1.0, chest=(-4, 0, 0), head=(2, 0, 0), eyes=1.0, brow=(0, 0), hat=(0, .015, .022, 9, 0, 0), hatf=(0, 0), beard=0.0,
            RH=(-.47, -.25, .832, 0, 0, 0), LH=(.25, -.40, 1.0, 10, 0, -52), wR=1.0, wL=0.0, grip=0.0, staff=Z3, orb=1.0, turn=0.0,
            FL=(0, 0, 0, 0), FR=(0, 0, 0, 0), free=0.0, TL=Z3, TR=Z3, KL=0.0, KR=0.0, back=0.0, cape=0.0,
            bolt=0.0, snack=0.0, frost=0.0, sink=0.0, wave1=0.0, flash=0.0, const=0.0)
def R(v): return rz(v[2]) * ry(v[1]) * rx(v[0])
def P(v): return move(*v[:3]) * R(v[3:])
def keyed(**ch):
    ks = {c: ([] if k[0][0] == 0 else [(0, BASE[c])]) + list(k) + ([] if k[-1][0] == 1 else [(1, BASE[c])]) for c, k in ch.items()}
    return lambda t: {c: track(t, *k) for c, k in ks.items()}
def body(v): return {'root': P(v['root']), 'hips': P(v['hips']) * size(v['S']), 'chest': R(v['chest'])}
def hand(p, s, v, k, grip=0.0):
    D = m.deltas(p, 'chest'); C, O = D['chest'], D['root']; a = Vector(v[:3]); q = R(v[3:]).q; x = 1 if s == '_l' else -1
    cq, oq = C.decompose()[1], O.decompose()[1]; at = (C @ a).lerp(O @ a, k); q = (cq @ q).slerp(oq @ q, k)
    if grip:                                     # the left hand on the staff, above the right one
        H = m.deltas(p, 'hand_r')['hand_r']; at = at.lerp(H @ Vector((S[0], S[1] + .062, 1.06)), grip); q = q.slerp(H.decompose()[1], grip)
    m.reach(p, 'arm' + s, 'fore' + s, at, cq @ Vector((.6 * x, .6, -.55)), last='hand' + s, last_pose=Pose(q))
def place(p, bone, at, q, k=1.0):
    """Lets go of a part: moves it to a place of its own in model space."""
    par = m.bones[bone][2]; h = m.bones[bone][0]; D = m.deltas(p, bone); d, cur = D[par], D[bone]
    q = cur.decompose()[1].slerp(q, k); at = (cur @ h).lerp(Vector(at), k)
    p[bone] = Pose(d.decompose()[1].inverted() @ q, d.inverted() @ at - h, p[bone].s if bone in p else None)
def build(f, t, secs, loop):
    v = dict(BASE, **f(t)); d = .1 / secs; w = dict(BASE, **f((t - d) % 1.0 if loop else max(t - d, 0)))
    p = body(v); D0 = m.deltas(body(w), 'chest')['chest']; D1 = m.deltas(p, 'chest')['chest']; c = Vector((0, .1, 1.15)); vel = (D1 @ c - D0 @ c) / .1
    p['head'] = R(v['head']) * size(1.12); up = m.deltas(p, 'head')['head'].decompose()[1] @ Vector((0, 0, 1)); fr = v['free']
    lean = clamp(math.degrees(math.atan2(up.y, up.z)) * (1 - fr), -60, 60)
    dx, dy, dz = clamp(vel.y * 16 + v.get('wind', 0), -45, 45), clamp(vel.x * 16, -35, 35), clamp(-vel.z * 7, -14, 16)
    # legs
    if 'gait' in v: m.step(p, t, LEGS, *v['gait'])
    else:
        O = m.deltas(p, 'root')['root']; oq = O.decompose()[1]
        if fr < 1:
            for g, o in zip(LEGS, (v['FL'], v['FR'])):
                m.reach(p, g['u'], g['l'], O @ (m.bones[g['l']][1] + Vector(o[:3])), oq @ Vector((0, -1, 0)), last=g['f'], last_pose=Pose(oq @ rx(o[3]).q))
        if fr > 0:
            fk = {'leg_l': R(v['TL']), 'leg_r': R(v['TR']), 'shin_l': rx(v['KL']), 'shin_r': rx(v['KR'])}
            ik = {b: p.get(b, Pose()) for b in ('leg_l', 'leg_r', 'shin_l', 'shin_r', 'foot_l', 'foot_r')}; p.update(blend(ik, fk, fr))
    sw = []
    for s in ('_l', '_r'): a = p['leg' + s].q @ Vector((0, 0, -1)); sw.append(math.degrees(math.atan2(-a.y, max(-a.z, .2))))
    back = min(sw + [0]) * .8
    p['hem_b'] = rx(clamp(back, -40, 0) * (1 - fr * .5) + clamp(dx * .6 - dz * .4, -40, 12) + v['back']) * ry(dy * .8)
    p['cape1'] = rx(clamp(dx * .8 - dz + back * .35, -60, 5) + v['cape']) * ry(dy); p['cape2'] = rx(clamp(dx * .8 - dz * .8 + back * .3, -50, 5) + 2 * wave(t, .3)) * ry(dy)
    p['scope'] = rx(clamp(dx * 1.4, -40, 40)) * ry(clamp(dy * 1.2 + 3 * wave(t), -4, 30))
    # head: hat and beard come late
    p.update({'eyes': size(v['eyes']), 'brow': move(0, 0, v['brow'][0]) * ry(v['brow'][1]), 'hat': P(v['hat']) * rx(clamp(-dx * .15, -6, 6)),
              'hat2': rx(clamp(-dx * .5, -20, 20) + v['hatf'][0]) * ry(clamp(-dy * .6, -20, 20)), 'hat3': rx(clamp(-dx * .8 + dz * 1.2, -35, 35) + v['hatf'][1] + 3 * wave(t)) * ry(clamp(-dy, -30, 30)), 'charm': rx(dx * 1.4) * ry(dy * 1.5 + 8 * wave(t, .1)),
              'beard1': rx(clamp(-lean * .8 + dx * .4 + dz * .5, -5, 55) + v['beard'] * .3) * ry(dy * .4), 'beard2': rx(clamp(dx * .7 + dz * .7 - lean * .1, -4, 40) + v['beard'] * .6) * ry(dy * .7),
              'beard3': rx(clamp(dx + dz, -5, 50) + v['beard'] + 2 * wave(t, .2)) * ry(dy)})
    hand(p, '_r', v['RH'], v['wR']); p['staff'] = R(v['staff']); hand(p, '_l', v['LH'], v['wL'], v['grip'])
    p['orb'] = size(v['orb'] * (1 + .05 * wave(t, 0, 2))); p['rings'] = rz(360 * t + v['turn']) * size(max(v['orb'], .3))
    for b in ('bolt', 'snack', 'wave1', 'flash', 'const'):
        if v[b] > .01: p[b] = size(v[b])
    if 'bolt' in p: p['bolt'] = p['bolt'] * ry(220 * t)
    if 'flash' in p: p['flash'] = p['flash'] * rz(200 * t)
    if 'wave1' in p: p['wave1'] = p['wave1'] * rz(40 * t)
    if v['frost'] > .01: p['frost'] = size(v['frost']) * move(0, 0, -v['sink'])
    if 'post' in v: v['post'](p)
    return p
def add(a, *b): return tuple(a[i] + b[i] for i in range(len(b))) + tuple(a[len(b):])
def mix(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))

def idle(t):
    b = wave(t); k = .5 - .5 * cos(2 * pi * t * 2); look = bump(t, .55, .70, .95)                 # strokes his beard, then looks up to the stars
    return dict(hips=(-.012 + .010 * wave(t, .2), 0, -.03 + .007 * b, 0, 0, 0), chest=(-4 + 1.5 * b + 4 * look, 0, 3 * wave(t, .1)), head=(1 + 14 * look, 0, -12 + 30 * look), brow=(.014 * look, 0),
                LH=(.17 - .02 * k, -.455 + .01 * k, 1.12 - .17 * k, 20, 0, -62), eyes=1 - .9 * bump(t, .48, .50, .52))
def gait(t, stride, lift, duty, lean, amp, ph):
    c = wave(t, .25); b = wave(t, ph, 2)
    return dict(gait=(stride, lift, duty), wind=-5 - 10 * amp, hips=(.022 * wave(t, -.05), 0, -.055 + .016 * amp * b, -lean, 2.5 * wave(t, -.05), -6 * c), chest=(-4 - lean * .4, 0, 9 * c), head=(3 + lean * 1.2 + 2 * b, 0, -3 * c))
def walk(t):
    p = t % 1.0; y0 = -.36; by, bz = (lerp(-.27, .27, p / .6), 0) if p < .6 else (lerp(.27, -.27, smooth((p - .6) / .4)), .11 * sin(pi * (p - .6) / .4))
    wy = -.29 - .11 * wave(t, .25); a = math.asin(clamp((wy - .075 - y0 - by) / .82, -.8, .8)); c = wave(t, .25)                                    # the staff walks along as a third leg
    return dict(gait(t, .54, .10, .6, 4, 1, -.35), RH=(-.47, wy, .012 + bz + .82 * cos(a) - .075 * sin(a), math.degrees(a), 0, 0), LH=(.36, -.26 + .13 * c, .93, 6 - 14 * c, 0, -20))
def run(t):
    c = wave(t, .25)
    return dict(gait(t, .68, .15, .45, 13, 1.5, .30), wR=0.0, RH=(-.45, -.22 - .10 * c, .98, -42 - 8 * c, 0, 8), LH=(.36, -.16, 1.66 + .01 * wave(t, 0, 2), 60, 0, 6), hat=(0, 0, .012 * wave(t, .2, 2), 5, 0, 0), brow=(.018, 0))
bolt_k = keyed(hips=[(.32, (0, .12, -.08, 7, 0, -26)), (.47, (0, -.16, -.10, -8, 0, 18)), (.66, (0, -.17, -.10, -9, 0, 20))], chest=[(.32, (7, 0, -18)), (.47, (-14, 0, 14)), (.66, (-15, 0, 16))], head=[(.32, (-4, 0, 36)), (.47, (14, 0, -28)), (.66, (16, 0, -32))],
               RH=[(.12, (-.46, -.20, 1.02, 10, 0, 0)), (.32, (-.42, .10, 1.30, 34, -6, 0)), (.38, (-.42, .10, 1.32, 40, -6, 0)), (.48, (-.26, -.48, 1.24, -52, 0, -34)), (.64, (-.26, -.47, 1.22, -58, 0, -36)), (.84, (-.46, -.30, .96, -8, 0, 0))], wR=[(.12, .4), (.30, 0), (.70, 0), (.9, .8)],
               LH=[(.32, (.24, -.52, 1.24, 30, 0, 0)), (.47, (.48, .10, 1.10, -30, 0, 30)), (.66, (.48, .10, 1.08, -30, 0, 30))], brow=[(.3, (-.016, 0)), (.66, (-.016, 0))],
               FL=[(.30, (0, 0, 0, 0)), (.38, (0, -.14, .10, 12)), (.47, (0, -.30, 0, 0)), (.72, (0, -.30, 0, 0)), (.82, (0, -.14, .07, -12)), (.92, (0, 0, 0, 0))], FR=[(.32, (0, 0, 0, 0)), (.47, (0, .06, 0, -16)), (.7, (0, .06, 0, -16)), (.84, (0, 0, 0, 0))],
               bolt=[(.10, 0), (.32, .75), (.44, 1.1), (.50, 1.35), (.53, 0)], orb=[(.44, 1.2), (.54, .45), (.8, .7)], turn=[(.1, 0), (.5, 720), (1, 720)])
frost_k = keyed(hips=[(.16, (0, .02, -.10, -4, 0, 0)), (.38, (0, .04, .035, 7, 0, 0)), (.46, (0, .05, .045, 9, 0, 0)), (.54, (0, -.03, -.17, -13, 0, 0)), (.72, (0, -.03, -.15, -11, 0, 0))], chest=[(.16, (-10, 0, 0)), (.38, (9, 0, 0)), (.46, (12, 0, 0)), (.54, (-18, 0, 0)), (.72, (-15, 0, 0))],
                head=[(.16, (4, 0, 0)), (.42, (12, 0, 0)), (.54, (16, 0, 0)), (.72, (18, 0, 0))], RH=[(.16, (-.10, -.46, .90, 0, 0, 0)), (.38, (-.08, -.40, 1.40, 0, 0, 0)), (.46, (-.08, -.38, 1.44, 4, 0, 0)), (.54, (-.08, -.52, .825, 0, 0, 0)), (.76, (-.08, -.52, .825, 0, 0, 0))],
                grip=[(.16, 1), (.76, 1), (.9, 0)], brow=[(.4, (.016, 0)), (.54, (-.016, 0)), (.75, (-.016, 0))], FL=[(.30, (0, 0, 0, 0)), (.44, (0, .03, .05, -34)), (.54, (.05, -.04, 0, 0)), (.80, (.05, -.04, 0, 0)), (.87, (.03, -.02, .04, 0)), (.94, (0, 0, 0, 0))],
                FR=[(.30, (0, 0, 0, 0)), (.44, (0, .03, .05, -34)), (.54, (-.05, .04, 0, 0)), (.84, (-.05, .04, 0, 0)), (.91, (-.03, .02, .04, 0)), (.98, (0, 0, 0, 0))],
                bolt=[(.22, 0), (.44, .7), (.53, .8), (.58, 0)], frost=[(.53, 0), (.55, .5), (.68, 2.15), (.80, 2.2), (.93, 2.2), (.94, 0)], sink=[(.78, 0), (.93, 1.1), (1, 1.1)], wave1=[(.53, 0), (.55, .3), (.72, 2.5), (.80, 2.6), (.84, 0)], turn=[(.1, 0), (.6, 720), (1, 720)], orb=[(.5, 1.4), (.6, .5), (.8, .7)],
                hat=[(.46, Z6), (.52, (0, 0, .05, 0, 0, 0)), (.60, (0, 0, -.015, -4, 0, 0))])
def blink(t):
    """Spins into a star and out of it again."""
    s = track(t, (0, 1), (.16, 1.04), (.36, .01), (.56, .01), (.70, 1.10), (.80, .97), (.88, 1), (1, 1)); a = bump(t, .02, .24, .42); b = bump(t, .54, .70, .98); air = max(ramp(t, .16, .30) * (1 - ramp(t, .62, .76)), 0)
    c = bump(t, .02, .16, .34)
    return dict(S=s, hips=(0, 0, -.03 - .12 * bump(t, 0, .13, .24) + .20 * air, -6 * a, 0, -70 * bump(t, 0, .12, .16) * 0 + 720 * smooth(clamp((t - .06) / .34)) + 720 * smooth(clamp((t - .52) / .30))), chest=(-4 - 14 * c + 8 * b, 0, 0), head=(2 - 6 * c + 6 * b, 0, 0),
                wR=1 - ramp(t, .04, .16) * (1 - ramp(t, .78, .94)), RH=mix(mix(BASE['RH'], (-.26, -.42, 1.06, 0, 0, 0), a), (-.56, -.26, 1.12, 0, -24, 0), b), LH=mix(mix(BASE['LH'], (.28, -.26, 1.60, 60, 0, -20), a), (.54, -.24, 1.30, 40, 0, 20), b),
                free=.8 * air, TL=(26, -8, 0), TR=(-8, 8, 0), KL=-50, KR=-40, hat=(0, 0, -.03 * a + .14 * bump(t, .60, .72, .88), 0, 0, 0), flash=1.5 * bump(t, .24, .36, .48) + 1.7 * bump(t, .46, .58, .74), brow=(.018 * b, 0), wave1=.9 * bump(t, .54, .68, .86), orb=1 + .3 * b)
hit_k = keyed(hips=[(.22, (0, .11, -.07, 11, 0, 9)), (.5, (0, .07, -.05, 5, 0, 4))], chest=[(.22, (14, 5, 10)), (.5, (0, 0, 3))], head=[(.2, (16, 6, 22)), (.45, (-6, -4, -8))], hat=[(.24, (0, .02, .07, 10, 6, 0)), (.5, (0, -.02, -.03, -12, 0, 0)), (.75, (0, 0, .0, -4, 0, 0))],
              brow=[(.2, (.024, 0)), (.6, (.01, 0))], RH=[(.25, (-.54, -.20, .95, 6, -16, 0)), (.6, (-.50, -.24, .84, 2, -5, 0))], LH=[(.22, (.46, -.44, 1.34, 60, 0, 0))], FL=[(.12, (0, .05, .05, 0)), (.25, (0, .14, 0, 0)), (.6, (0, .14, 0, 0)), (.8, (0, .05, .04, 0))], eyes=[(.15, .15), (.4, .15), (.55, 1)])
LIE = .30
death_k = keyed(root=[(.20, (0, .04, 0, 3, 0, 0)), (.32, (0, .10, 0, 14, 0, 0)), (.56, (.0, .18, LIE, 90, 0, 0)), (.64, (.0, .18, LIE + .05, 80, 0, 0)), (.72, (0, .18, LIE, 89, 0, 0)), (1, (0, .18, LIE, 89, 0, 0))],
                hips=[(.14, (0, .03, -.08, 4, 0, 10)), (.26, (0, .02, -.10, 0, 0, -8)), (.6, (0, 0, 0, 0, 0, 0)), (1, Z6)], chest=[(.14, (10, 0, 8)), (.26, (-8, 0, -8)), (.44, (-16, 0, 0)), (.60, (6, 0, 0)), (1, (4, 0, 0))], head=[(.14, (14, 0, 12)), (.28, (-6, 0, -16)), (.46, (-22, 0, 0)), (.60, (10, 0, 0)), (.70, (-3, 0, 14)), (1, (0, 0, 24))],
                RH=[(.16, (-.56, -.26, 1.20, 0, -22, 0)), (.34, (-.62, -.24, 1.40, 40, -30, 0)), (.60, (-.62, -.02, 1.36, 80, 0, -20)), (.68, (-.60, -.12, 1.34, 80, 0, -20)), (.76, (-.62, .06, 1.34, 86, 0, -20)), (1, (-.62, .06, 1.34, 86, 0, -20))], wR=[(.14, .2), (.3, 0), (1, 0)],
                LH=[(.14, (.10, -.36, 1.22, 20, 0, -70)), (.34, (.50, -.36, 1.40, 60, 0, 0)), (.60, (.60, -.04, 1.02, 0, 0, 40)), (.74, (.22, -.38, 1.04, 10, 0, -70)), (1, (.22, -.38, 1.04, 10, 0, -70))],
                FL=[(.12, (0, 0, 0, 0)), (.18, (0, .10, .06, 0)), (.24, (0, .22, 0, 0)), (1, (0, .22, 0, 0))], FR=[(.22, (0, 0, 0, 0)), (.28, (0, .14, .06, 0)), (.34, (0, .24, 0, 0)), (1, (0, .24, 0, 0))],
                free=[(.32, 0), (.50, 1), (1, 1)], TL=[(.3, Z3), (.50, (52, -10, 0)), (.64, (6, -10, 0)), (1, (6, -10, 0))], TR=[(.3, Z3), (.52, (70, 10, 0)), (.70, (34, 9, 0)), (1, (34, 9, 0))], KL=[(.3, 0), (.5, -10), (.66, -8), (1, -8)], KR=[(.3, 0), (.5, -20), (.70, -66), (1, -66)],
                back=[(.34, 0), (.6, 24), (1, 24)], cape=[(.34, 0), (.6, 19), (1, 19)], eyes=[(.14, 1), (.2, .15), (.3, 1), (.56, 1), (.66, .1), (1, .1)], brow=[(.2, (.024, 0)), (.6, (.01, 0)), (1, (.0, 0))], orb=[(.4, 1), (.7, .8), (.85, .45), (1, .45)],
                beard=[(.36, 0), (.50, 40), (.62, -4), (1, -4)], hatf=[(.4, (0, 0)), (.70, (-14, -20)), (1, (-14, -20))])
def death(t):
    def post(p):
        k = ramp(t, .22, .34)                                                       # the staff falls to one side, the hat sails off
        if k: place(p, 'staff', (lerp(-.60, -.86, ramp(t, .22, .56)), -.05, lerp(.86, .115, ramp(t, .24, .56) ** 2) + .05 * bump(t, .56, .62, .68)), (rz(14 * ramp(t, .3, .7)) * ry(-86.5 * ramp(t, .24, .56) ** 1.6 + 5 * bump(t, .56, .62, .68))).q, k)
        k = ramp(t, .34, .42)
        if k:
            a = ramp(t, .36, .80); place(p, 'hat', (lerp(0, .74, a), lerp(.75, 1.45, a), lerp(1.45, .075, a ** 1.5) + .42 * bump(t, .36, .52, .80)), (rz(150 * a) * ry(24 * bump(t, .38, .56, .86) + 5) * rx(-14 * bump(t, .5, .7, .92))).q, k)
    return dict(death_k(t), post=post)
def sleep(t):
    b = wave(t); s = wave(t, .3)
    def post(p): place(p, 'staff', (-.74, .55, .115), (rz(-8) * rx(86.5)).q)
    return dict(root=(0, -.95, LIE, 89, 0, 0), hips=Z6, chest=(3 + 2 * b, 0, 0), head=(-6, 0, 0), free=1.0, TL=(4, -6, 0), TR=(52, 4, 0), KL=-4, KR=-88, back=24, cape=19, eyes=.1, beard=8 * b, orb=.6 + .08 * b,
                hat=(0, -.215 - .012 * b, -.115, -84 + 2 * b, 0, 0), hatf=(6 * s, 10 * s), RH=(-.20, -.385 - .014 * b, 1.06, 30, 0, 66), LH=(.18, -.40 - .014 * b, 1.00, 30, 0, -66), wR=0.0, post=post)
def eat(t):
    k = ramp(t, .08, .26) * (1 - ramp(t, .80, .97)); c = k * (.5 + .5 * wave(t, 0, 5)); s = track(t, (0, 0), (.08, 1), (.36, 1), (.44, .8), (.56, .6), (.66, .38), (.78, .0), (1, 0)); joy = bump(t, .62, .78, .97)
    return dict(hips=(0, 0, -.03 - .008 * c, 0, 0, 0), chest=(-4 - 2 * k, 0, 4 * k), head=(2 - 4 * k + 5 * c + 8 * joy, 0, 8 * k), beard=9 * c, snack=s, brow=(.018 * c, 0), eyes=1 - .85 * joy, LH=mix(BASE['LH'], (.205, -.41, 1.27 - .02 * c, 22, 0, -60), k))
def work(t):
    """Draws a star picture in the air with one finger."""
    pts = [(BASE['LH'][0], 1.0)] + CS + [CS[2], CS[2]]; u = clamp(t / .80) * 7.0; i = min(int(u), 6); q = smooth((u - i) * 1.35); x, z = (lerp(pts[i][j], pts[i + 1][j], q) for j in (0, 1)); out = ramp(t, .0, .10) * (1 - ramp(t, .84, .98)); nod = bump(t, .78, .88, .99)
    return dict(hips=(.02 * wave(t), 0, -.03, 0, 0, 0), chest=(-5 + 5 * nod, 0, 24 * out), head=(6 + 34 * (z - 1.40) * out + 8 * nod, 0, (14 + 24 * x) * out), brow=(.016 * nod, 0),
                LH=mix(BASE['LH'], (*sky(x * .92, z - .02, -.42), 8, 0, 44), out), wL=out, const=ramp(t, .04, .40) * (1 - ramp(t, .88, .98)), orb=1 + .3 * out)
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    return dict(root=(0, 0, .40, 0, 6 * s, 0), free=1.0, TL=(22 + 30 * k, -6, 0), TR=(22 - 30 * k, 6, 0), KL=-46 + 26 * k, KR=-46 - 26 * k, chest=(3, 5 * s, 0), head=(-4, -7 * s, 20 * s), brow=(.022, 0), beard=12 * k, back=-6,
                RH=(-.58, -.26, 1.22 + .10 * k, 14 * k, -24, 0), LH=(.35, -.15, 1.68, 60, 0, 6), wR=0.0, hat=(0, 0, .015 * k, 4 * k, 0, 0), hatf=(8 * k, 14 * k))
def cheer(t):
    j = abs(wave(t)); s = wave(t); h = sin(pi * t); kick = max(s, 0), max(-s, 0)
    return dict(root=(0, 0, .11 * j, 0, 0, 0), hips=(.03 * s, 0, -.05 - .04 * (1 - j), 0, 5 * s, 0), chest=(2 + 6 * h, -5 * s, 0), head=(2 + 14 * h, 0, 0), brow=(.018, 0), beard=22 * j, free=0, hat=(0, 0, .95 * h ** .8 if 0 < t < 1 else 0, 0, 0, 360 * t), hatf=(0, 24 * wave(t, .5)),
                RH=(-.50, -.20, 1.30 + .16 * j, 0, -8 + 14 * s, 0), wR=0.0, LH=(.48, -.18, 1.52 + .10 * h, 100, 0, 20 * s), FL=(.10 * kick[0], -.20 * kick[0], .22 * kick[0], 24 * kick[0]), FR=(-.10 * kick[1], -.20 * kick[1], .22 * kick[1], 24 * kick[1]), orb=1 + .4 * j)
def spawn(t):
    """Floats down under his hat, lands, and the hat slides over his eyes."""
    z = lerp(2.6, 0, clamp(t / .56) ** .85); air = 1 - ramp(t, .50, .60); land = bump(t, .54, .62, .76); f = wave(t, 0, 3.5) * air; low = ramp(t, .60, .66) * (1 - ramp(t, .80, .88)); push = bump(t, .68, .84, .97)
    return dict(root=(.10 * wave(t, 0, 1.8) * air, 0, z, 0, 7 * wave(t, .1, 1.8) * air, 0), hips=(0, 0, -.03 - .20 * land, -8 * land, 0, 0), chest=(-4 - 10 * land + 4 * air, 0, 0), head=(2 - 8 * land - 6 * low + 8 * push, 0, 14 * low * wave(t, 0, 5)), free=air, TL=(20 + 22 * f, -5, 0), TR=(16 - 22 * f, 5, 0), KL=-32 + 14 * f, KR=-32 - 14 * f,
                hat=(0, 0, .13 * air + .10 * bump(t, .52, .58, .66) - .115 * low, 0, 0, 0), hatf=(-8 * air, -22 * air), brow=(.02 * air + .015 * push, 0), beard=26 * air, back=-10 * air, cape=-22 * air, flash=.9 * (1 - ramp(t, .0, .18)) + .01,
                RH=mix(BASE['RH'], (-.52, -.24, 1.02, 0, -14, 0), air), wR=1 - air, LH=mix(mix(BASE['LH'], (.37, -.15, 1.78, 60, 0, 6), air), (.33, -.32, 1.62, 60, 0, -20), max(push, low) * (1 - air)), wave1=1.0 * bump(t, .55, .68, .82))

def clip(name, secs, f, speed=None): m.clip(name, secs, lambda t: build(f, t, secs, name in LOOPS), speed=speed)
clip('idle', 4.0, idle)
clip('walk', 1.05, walk, speed=.54 / (.6 * 1.05))
clip('run', .58, run, speed=.68 / (.45 * .58))
clip('attack_a', 1.2, bolt_k); clip('attack_b', 1.6, frost_k); clip('special', 1.5, blink)
clip('hit', .5, hit_k); clip('death', 2.0, death); clip('sleep', 3.8, sleep); clip('eat', 2.0, eat)
clip('work', 4.0, work); clip('carried', 1.2, carried); clip('cheer', 1.1, cheer); clip('spawn', 2.2, spawn)
m.attack('attack_a', 'Star bolt', 'projectile', .60, 9, STAR, damage='magic', radius=.4, bone='orb', at=(*S, 1.73), about='Throws the star out of his staff; it comes back later.')
m.attack('attack_b', 'Frost ring', 'area', .87, 0, ICE, damage='frost', radius=2.4, effect='slow', bone='root', at=(0, 0, .1), about='Ice grows out of the floor around the staff and slows all it touches.')
m.attack('special', 'Blink', 'self', .62, 5, STAR, damage='magic', effect='shield', bone='root', at=(0, 0, 1.05), about='Folds into a star and steps out somewhere else. Nothing hits him between .5 and .85 s; move him at .7 s.')
m.done()
