"""Rotcap: the support. A grumpy old walking mushroom: broad crooked cap with a bite out of it, glowing gills and warts,
mycelium beard, moss shawl, one clog, a snail lodger and a hero's arrow which it never noticed."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
import forge
import numpy as np

STALK, STALK2, BARK, BEARD, MOSS, VOLVA = '#b8976c', '#ecd9b2', '#a3764a', '#f3ecd9', '#6f8a35', '#5a3b2c'
RIM, TOP, WART, GLOW, GILL = '#d9803a', '#7c2b4f', '#f3dfb4', '#b9f24a', '#e7a27c'
m = Model('rotcap', 'Rotcap', height=1.3, side='dungeon', about='Slows and poisons whole groups with spores; cooks for the others.')

# ---- cap surface: angle a (0 = its left, -90 = front), radius r and height h in the tilted frame of the cap
C, TILT, R = Vector((0, .135, .905)), rx(20).q, .56
PROF = [(.50, -.055), (.56, -.01), (.545, .08), (.47, .18), (.35, .265), (.18, .33), (.0, .35)]
def warp(a, r):
    u = r / R; front = max(0, -sin(a)) ** 2
    d = (a - math.radians(-28) + pi) % (2 * pi) - pi
    bite = .27 * max(0, 1 - (d / .46) ** 2) * clamp((u - .45) / .5)
    return r * (1 + u * u * (.045 * sin(3 * a + .6) + .03 * sin(5 * a)) - .24 * front * u - bite), .035 * sin(2 * a + 1) * u * u
def P(a, r, h):
    q, dz = warp(a, r); return C + TILT @ Vector((q * cos(a), q * sin(a), h + dz))
def dome(r):
    pr = PROF[1:]
    for (r0, h0), (r1, h1) in zip(pr, pr[1:]):
        if r1 <= r <= r0: return lerp(h1, h0, (r - r1) / (r0 - r1))
    return pr[0][1]
def CW(a, r):
    k = .95 * clamp((r / R - .30) / .70) ** 1.3; w = {'cap': 1 - k}
    if k > 0:
        for b, c in (('rim_f', -pi / 2), ('rim_l', 0), ('rim_b', pi / 2), ('rim_r', pi)):
            x = max(0, cos(a - c)) ** 2
            if x > 1e-4: w[b] = k * x
    return w
def on_cap(deg, r):
    """Point on the cap, the way out of it, and its bone weights."""
    a = math.radians(deg); p = P(a, r, dome(r)); e = .02
    n = (P(a + e, r, dome(r)) - P(a - e, r, dome(r))).cross(P(a, r - e, dome(r - e)) - P(a, r + e, dome(min(r + e, R)))).normalized()
    return p, n if n.z > 0 else -n, CW(a, r)
def turn_to(n): return Pose(Vector((0, 0, 1)).rotation_difference(n))

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .02, .26), (0, .02, .42), 'root')
m.bone('belly', (0, .01, .42), (0, 0, .60), 'hips')
m.bone('face', (0, 0, .60), (0, 0, .86), 'belly')
m.bone('cap', (0, .04, .88), (0, .08, 1.20), 'face')
for n, d in (('rim_f', (0, -1)), ('rim_b', (0, 1)), ('rim_l', (1, 0)), ('rim_r', (-1, 0))):
    m.bone(n, C + TILT @ Vector((d[0] * .2, d[1] * .2, .02)), C + TILT @ Vector((d[0] * .5, d[1] * .5, .0)), 'cap')
m.bone('nose', (0, -.19, .70), (0, -.32, .68), 'face')
m.bone('mouth', (0, -.19, .625), (0, -.24, .625), 'face')
m.bone('jaw', (0, -.17, .60), (0, -.24, .59), 'face')
m.bone('beard', (0, -.21, .58), (0, -.26, .40), 'jaw')
m.bones_lr('lid', (.102, -.180, .775), (.102, -.180, .85), 'face')
m.bones_lr('brow', (.10, -.24, .875), (.18, -.20, .88), 'face')
m.bones_lr('arm', (.235, -.01, .54), (.38, .01, .40), 'belly')
m.bones_lr('fore', (.38, .01, .40), (.44, -.09, .24), 'arm')
m.bones_lr('hand', (.44, -.09, .24), (.45, -.14, .13), 'fore')
m.bones_lr('leg', (.13, 0, .31), (.15, -.05, .18), 'hips')
m.bones_lr('shin', (.15, -.05, .18), (.155, .01, .05), 'leg')
m.bones_lr('foot', (.155, .01, .05), (.16, -.14, .04), 'shin')
sp, sn, sw = on_cap(205, .30); m.bone('snail', sp, sp + sn * .1, 'cap')
qp, qn, qw = on_cap(75, .20); m.bone('sprout', qp, qp + qn * .12, 'cap')
m.bone('ladle', (-.45, -.13, .16), (-.45, -.13, .30), 'hand_r', hidden=True)
m.bone('cheese', (-.45, -.15, .13), (-.45, -.15, .20), 'hand_r', hidden=True)
m.bone('pot', (-.05, -.50, 0), (-.05, -.50, .2), 'root', hidden=True)
m.bone('bonk', (0, .06, 1.24), (0, .10, 1.40), 'cap', hidden=True)
m.bone('cloud_a', (0, -.34, .64), (0, -.34, .8), 'root', hidden=True)
m.bone('cloud_b', (0, -.34, .64), (0, -.34, .8), 'root', hidden=True)
m.bone('ring_a', (0, 0, 0), (0, 0, .2), 'root', hidden=True)
m.bone('ring_b', (0, 0, 0), (0, 0, .2), 'root', hidden=True)
m.bone('shock', (0, 0, .03), (0, 0, .2), 'root', hidden=True)

def cone(b, base, tip, r, color, seg=4, **kw):
    """Cheap open cone whose foot is buried in something: teeth, claws, thorns."""
    base, tip = Vector(base), Vector(tip); d = (tip - base).normalized(); s = d.cross(Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))).normalized(); n = d.cross(s)
    m.raw([base + (s * cos(2 * pi * i / seg) + n * sin(2 * pi * i / seg)) * r for i in range(seg)] + [tip], [[i, (i + 1) % seg, seg] for i in range(seg)], b, color, **kw)

# ---- stalk, cup trousers, belt, shawl
m.tube([(0, .02, .15), (0, .02, .25), (0, .01, .42), (0, 0, .58), (0, -.01, .74), (0, 0, .87), (0, 0, .95)], [.16, .255, .265, .215, .205, .165, .07],
       STALK, ['hips', 'belly', 'face'], seg=12, color2=STALK2)
m.lathe('hips', (0, .02, 0), [(.15, .135), (.27, .20), (.292, .30), (.285, .36)], VOLVA, seg=12, color2='#80563a')
for i in range(9):
    a = i * 2 * pi / 9 + .25; k = 1 + .35 * (i % 3 == 1)
    cone('hips', (.262 * cos(a), .02 + .262 * sin(a), .33), (.325 * cos(a + .1), .02 + .325 * sin(a + .1), .33 + .11 * k), .075, '#80563a')
m.tube([(.302 * cos(i * pi / 6), .02 + .302 * sin(i * pi / 6), .315 + .008 * (i % 2)) for i in range(13)], .017, '#d2ad62', 'hips', seg=3)
m.lathe('hips', (-.25, -.20, 0), [(.035, .20), (.06, .22), (.06, .29), (.03, .32)], GLOW, seg=7, glow=1.6)                 # jar of spores
m.lathe('hips', (-.25, -.20, 0), [(.034, .315), (.036, .36)], '#8a5a34', seg=6)
N = 14; rows = []; wts = []                                                                            # moss shawl, ragged hem
for r, z, wb in ((.335, .455, .0), (.30, .53, .25), (.225, .615, .75), (.19, .645, 1)):
    for j in range(N):
        a = 2 * pi * j / N; rag = (.05 * (j % 2) + .03 * sin(j * 2.3)) if z < .5 else 0
        rows.append((r * cos(a), .005 + r * sin(a) * .98, z - rag)); wts.append({'belly': 1 - wb, 'face': wb})
m.raw([(0, 0, .52)] + rows + [(0, 0, .645)], forge._skin(4, N), [{'belly': 1}] + wts + [{'face': 1}], '#4c6428', color2='#8aa544')
for a, z, r in ((20, .50, .045), (150, .53, .05), (200, .49, .04), (95, .52, .05), (310, .50, .035)):
    a = math.radians(a); m.ball('belly', (.30 * cos(a), .30 * sin(a), z), (r, r, r * .7), '#9dbb4c', seg=6, rings=3)
for x, z, s in ((.255, .42, 1), (.262, .365, .7)):                                                      # shelf fungus on one side
    m.lathe('belly' if z > .4 else 'hips', (x, .10, z), [(.05 * s, -.02), (.105 * s, 0), (.085 * s, .022), (.03, .03)], '#f0a030', seg=8, color2='#ffd27a')

# ---- face
m.ball('nose', (0, -.255, .695), (.068, .09, .072), '#d9805c', seg=9, rings=6, color2='#eda77e')
m.ball('nose', (.035, -.315, .725), .017, GLOW, seg=5, rings=4, glow=1.5)                                 # wart on the nose
m.ball('mouth', (0, -.193, .620), (.085, .032, .030), '#2d101f', seg=9, rings=4)
m.ball('jaw', (0, -.205, .588), (.098, .045, .026), '#b98a63', seg=9, rings=4)
cone('jaw', (.045, -.225, .598), (.05, -.236, .642), .017, '#fff3cf'); cone('jaw', (-.028, -.228, .598), (-.03, -.238, .630), .016, '#fff3cf')
for x, l, r in ((0, .25, .052), (.055, .20, .046), (-.055, .215, .046), (.10, .13, .038), (-.10, .14, .038)):
    m.tube([(x, -.205, .592), (x * 1.15, -.262, .592 - l * .45), (x * .9 + .012, -.268, .592 - l)], [r, r * .8, .004], BEARD, ['jaw', 'beard'], seg=5)
m.ball('face', (.102, -.180, .775), (.080, .074, .080), '#fff0a0', seg=9, rings=6, glow=1.5, mirror=True)
m.ball('face', (.092, -.248, .768), (.027, .016, .036), '#24101c', seg=6, rings=4, mirror=True)
m.lathe('lid_l', (.102, -.180, .775), [(.087, 0), (.076, .043), (.044, .075), (.006, .087)], '#a77f58', seg=9, rot=rx(36) * ry(-14), mirror=True)
m.tube([(.022, -.262, .838), (.095, -.262, .880), (.18, -.205, .885), (.245, -.165, .850)], [.020, .034, .027, .004], BEARD, 'brow_l', seg=5, mirror=True)
for x, y in ((.03, .0), (-.03, .03), (0, -.05)): cone('face', (x, y, .93), (x * 2.4, y * 1.8, 1.04), .016, BEARD)   # three hairs under the cap

# ---- cap
N = 20; v, w = [C.copy()], [{'cap': 1}]
for r, h in PROF[:-1]:
    for j in range(N): a = 2 * pi * j / N; v.append(P(a, r, h)); w.append(CW(a, r))
v.append(P(0, 0, .35)); w.append({'cap': 1})
F = forge._skin(len(PROF) - 1, N); low = [f for f in F if max(f) <= 3 * N]; ix = sorted({i for f in F if max(f) > 3 * N for i in f}); at = {i: k for k, i in enumerate(ix)}
m.raw(v[:1 + 3 * N], low, w[:1 + 3 * N], RIM, color2='#c4603f', shade=.05)
m.raw([v[i] for i in ix], [[at[i] for i in f] for f in F if max(f) > 3 * N], [w[i] for i in ix], '#a03a52', color2=TOP, shade=.05)
v, w = [C + TILT @ Vector((0, 0, -.07))], [{'cap': 1}]                                                   # glowing underside with gill blades
for r, h in ((.17, -.07), (.47, -.062)):
    for j in range(N): a = 2 * pi * j / N; v.append(P(a, r, h)); w.append(CW(a, r))
m.raw(v, [[1 + (j + 1) % N, 1 + j, 0] for j in range(N)] + [[1 + j, 1 + (j + 1) % N, 1 + N + (j + 1) % N, 1 + N + j] for j in range(N)], w, GLOW, glow=1.1)
for j in range(N):
    a = 2 * pi * (j + .5) / N; rr = (.16, .19, .36, .485)
    m.raw([P(a, x, h) for x, h in zip(rr, (-.05, -.125, -.115, -.05))], [[0, 1, 2, 3], [3, 2, 1, 0]], [CW(a, x) for x in rr], GILL)
for d, r, s in ((-95, .30, .075), (-140, .40, .062), (-50, .20, .05), (15, .36, .078), (45, .47, .05), (110, .38, .07), (150, .25, .055), (178, .46, .062), (-115, .47, .04), (240, .15, .045)):
    p, n, ww = on_cap(d, r); m.ball([ww] * 16, p, (s, s, s * .42), WART, seg=7, rings=3, rot=turn_to(n))
for d, r, s in ((-72, .43, .035), (-165, .33, .042), (0, .22, .036), (80, .46, .04), (128, .47, .034), (-20, .30, .026), (215, .47, .036)):
    p, n, ww = on_cap(d, r); m.ball([ww] * 12, p, (s, s, s * .7), GLOW, seg=5, rings=3, rot=turn_to(n), glow=2.4)
# ---- on the cap: snail, sprouts, arrow
tq = turn_to(sn) * rz(215)
def S(x, y, z): return sp + tq.q @ Vector((x, y, z))
m.tube([S(0, .13, .012), S(0, .02, .03), S(0, -.09, .03), S(0, -.13, .075)], [.012, .036, .034, .024], '#c9b86a', 'snail', seg=6)
m.ball('snail', S(0, .02, .085), (.050, .078, .075), '#4f9a8e', seg=7, rings=5, rot=tq, color2='#8fe0c0')
for x in (.02, -.02): m.tube([S(x * .6, -.13, .085), S(x * 1.6, -.155, .145)], [.007, .005], '#c9b86a', 'snail', seg=3); m.ball('snail', S(x * 1.6, -.155, .15), .014, '#24101c', seg=4, rings=3)
for (x, y), l, s in (((0, 0), .13, 1.0), ((.07, .03), .08, .7)):
    b = qp + Vector((x, y, -.03)); e = b + Vector((x * .5 + .02, .02, l + .03))
    m.tube([b, e], [.018 * s, .014 * s], STALK2, 'sprout', seg=5); m.lathe('sprout', e, [(.03 * s, -.02), (.058 * s, -.008), (.045 * s, .028), (.012, .045 * s)], '#e8593a', seg=7, rot=ry(12), color2='#ff9a50')
ap, an, aw = on_cap(20, .19); ad = Vector((.55, .35, .75)).normalized()
m.tube([ap - ad * .05, ap + ad * .30], [.011, .011], '#c99a5b', 'cap', seg=5)
for k in range(3):
    s = Quaternion(ad, k * 2 * pi / 3) @ ad.cross(Vector((0, 0, 1))).normalized()
    m.raw([ap + ad * .19, ap + ad * .23 + s * .05, ap + ad * .32 + s * .05, ap + ad * .29], [[0, 1, 2, 3], [3, 2, 1, 0]], 'cap', '#3f7fd6')

# ---- limbs
m.tube([(.20, -.005, .555), (.31, .015, .475), (.38, .01, .40), (.42, -.04, .32), (.445, -.095, .235)], [.055, .050, .052, .045, .042], BARK, ['arm_l', 'fore_l'], seg=7, mirror=True, color2='#c79a68')
cone('fore_l', (.39, .02, .39), (.44, .09, .43), .03, BARK, mirror=True)                       # root knot on the elbow
m.ball('hand_l', (.448, -.12, .19), (.064, .060, .068), '#c79a68', seg=7, rings=4, mirror=True)
for x, y, tx, ty, tz in ((.41, -.14, .385, -.185, .075), (.45, -.15, .455, -.205, .065), (.49, -.13, .52, -.175, .08), (.40, -.10, .355, -.13, .15)):
    m.tube([(x, y, .175), ((x + tx) / 2, (y + ty) / 2 - .012, (.175 + tz) / 2), (tx, ty, tz)], [.027, .025, .008], BARK, 'hand_l', seg=4, mirror=True)
m.tube([(.12, 0, .30), (.145, -.04, .18), (.155, .01, .05)], [.10, .078, .066], STALK, ['leg_l', 'shin_l'], mirror=True)
m.ball('foot_l', (.16, -.055, .055), (.085, .135, .055), '#c4702f', seg=8, rings=4)                       # one clog
m.spike('foot_l', (.16, -.15, .065), (.16, -.235, .115), .045, '#c4702f', seg=6)
m.ball('foot_r', (-.16, -.05, .042), (.08, .115, .042), BARK, seg=8, rings=4)
for x in (-.215, -.16, -.108): cone('foot_r', (x, -.11, .034), (x * 1.06, -.215, .010), .034, BARK, seg=5)

# ---- props and effects
m.tube([(-.45, -.13, .42), (-.45, -.13, .03)], [.016, .018], '#8a5a34', 'ladle', seg=5); m.lathe('ladle', (-.45, -.15, -.03), [(.03, 0), (.055, .03), (.058, .06)], '#a87242', seg=7)
m.plate('cheese', [(-.09, -.04), (.09, -.05), (.07, .06)], .09, '#f4c53a', at=(-.44, -.17, .10), rot=rz(20)); m.ball('cheese', (-.40, -.20, .12), .026, MOSS, seg=5, rings=3)
m.lathe('pot', (-.05, -.50, 0), [(.10, .0), (.20, .05), (.225, .14), (.185, .215), (.205, .245)], '#3c3a48', seg=10, metal=True)
m.lathe('pot', (-.05, -.50, 0), [(.175, .25), (.15, .268)], GLOW, seg=10, glow=1.8)
for x, y, r in ((.05, .05, .035), (-.07, -.04, .028), (.07, -.07, .024)): m.ball('pot', (-.05 + x, -.50 + y, .272), r, '#dcff8a', seg=6, rings=4, glow=1.6)
for i in range(6):
    a = i * pi / 3; e = Vector((cos(a), sin(a) * .9, .12 + .25 * (i % 2)))
    m.spike('bonk', Vector((0, .10, 1.24)) + e * .13, Vector((0, .10, 1.24)) + e * (.34 if i % 2 else .26), .04, '#ffe9a0', seg=4, glow=2.5)
for b, cl, g in (('cloud_a', '#a9cc48', 0), ('cloud_b', '#c987ae', 0)):
    for i in range(4):
        a = i * 2.4 + (b == 'cloud_b') * 1.1; q = .04 + .022 * i
        m.ball(b, (q * 1.3 * cos(a), -.34 - .05 * (i % 3), .64 + q * sin(a)), .092 + .018 * (i % 3), cl, seg=6, rings=4, glow=g, jitter=.012)
for i in range(9):
    a = i * 2 * pi / 9; s = 1 + .35 * (i % 3 == 0) - .2 * (i % 3 == 1); r = .92 + .05 * (i % 2); x, y = r * cos(a), r * sin(a); b = 'ring_a' if i % 2 else 'ring_b'
    m.tube([(x, y, 0), (x * 1.03, y * 1.03, .15 * s)], [.035 * s, .026 * s], STALK2, b, seg=4)
    m.lathe(b, (x * 1.03, y * 1.03, .15 * s), [(.05 * s, -.03), (.105 * s, -.01), (.07 * s, .055)], RIM if i % 2 else TOP, seg=7, color2=TOP if i % 2 else '#c05a80')
    cone(b, (x * 1.03, y * 1.03, .15 * s + .05), (x * 1.03, y * 1.03, .15 * s + .085), .035, GLOW, seg=5, glow=2.4)
m.tube([(.9 * cos(i * pi / 12), .9 * sin(i * pi / 12), .035) for i in range(25)], [(.05, .02)] * 25, GLOW, 'shock', seg=3, glow=2.4, up=(0, 0, 1))

# ---------- posing help ----------
SIDES = (('l', 1), ('r', -1))
def feet(p, l=(0, 0, 0, 0), r=(0, 0, 0, 0)):
    """Both feet, given as shifts from where they stand (x is outwards) and a tilt of the toes."""
    for (s, k), (x, y, z, a) in zip(SIDES, (l, r)):
        m.reach(p, 'leg_' + s, 'shin_' + s, m.bones['shin_' + s][1] + Vector((x * k, y, z + (.21 * sin(math.radians(-a)) if a < 0 else .07 * sin(math.radians(a))))), (k * .35, -1, 0), last='foot_' + s, last_pose=rx(a))
    return p
def hand(p, s, at, k=1.0, frame='belly', turn=None):
    """Wrist to `at` (x outwards; carried by `frame`, or model space with None), mixed by k with the hanging arm."""
    q = 1 if s == 'l' else -1; at = Vector((at[0] * q, at[1], at[2]))
    a, b = m.point(p, 'belly', m.bones['fore_' + s][1]), m.point(p, frame, at) if frame else at
    kw = dict(last='hand_' + s, last_pose=turn) if turn else {}
    return m.reach(p, 'arm_' + s, 'fore_' + s, a.lerp(b, k), (q * .8, .65, -.15), **kw)
_np = {}
def ground(p, k=1.0):
    """Lifts the whole model so that nothing is under the floor, and lets it down on the floor by k."""
    if not _np:
        ix = {b: i for i, b in enumerate(m.order)}; keep = [i for i, w in enumerate(m.w) if not set(w) & m.hidden]
        W = np.zeros((len(keep), len(ix)))
        for n, i in enumerate(keep):
            for b, x in m.w[i].items(): W[n, ix[b]] = x / sum(m.w[i].values())
        _np.update(W=W, V=np.array([[*m.v[i], 1] for i in keep]))
    d = m.deltas(p); low = float((_np['W'] * (_np['V'] @ np.array([list(d[b][2]) for b in m.order]).T)).sum(1).min())
    return merge(p, {'root': move(0, 0, -low if low < 0 else -low * k)})
def flare(k, f=0, b=0, l=0, r=0): return {'rim_f': rx(k + f), 'rim_b': rx(-k - b), 'rim_l': ry(-k - l), 'rim_r': ry(k + r)}
def ring(t, t0, f, d): return sin(2 * pi * f * (t - t0)) * math.exp(-d * (t - t0)) if t > t0 else 0.0
def eyes(shut, brow=0):
    """brow > 0: angry, low in the middle; < 0: lifted in surprise."""
    z = -.0012 * brow; return {'lid_l': rx(-94 * shut), 'lid_r': rx(-94 * shut), 'brow_l': ry(-brow) * move(0, 0, z), 'brow_r': ry(brow) * move(0, 0, z)}
def little(t, n=1): return {'snail': rz(14 * wave(t, .2, n)), 'sprout': ry(7 * wave(t, .1, 2 * n)) * rx(5 * wave(t, .3, 2 * n)), 'beard': rx(5 * wave(t, .15, n)) * ry(3 * wave(t, 0, n))}

# ---------- clips ----------
def idle(t):
    b = wave(t); q = bump(t, .70, .73, .77) + bump(t, .78, .81, .85)
    p = merge({'hips': move(.012 * wave(t, .1), 0, -.022 + .010 * b) * ry(1.5 * wave(t, .1)), 'belly': rx(1.5 * b), 'face': rx(-2 * b) * rz(8 * wave(t, .05)), 'cap': rx(2.5 * wave(t, -.12)) * ry(3 * wave(t, -.05)),
               'nose': rx(4 * wave(t, .3, 2)) * size(1 + .03 * b), 'jaw': rz(5 * wave(t, 0, 2))}, flare(3 * wave(t, -.2)), eyes(.12 + .88 * q), little(t))
    return feet(hand(hand(p, 'l', (.43, -.12, .26 + .02 * b)), 'r', (.42, -.13, .27 - .02 * b)))
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.35, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.35, -1, 0))]
def walk(t):
    p = merge({'hips': move(.03 * wave(t, .0), 0, -.035 + .014 * wave(t, .1, 2)) * rx(-5) * ry(7 * wave(t)) * rz(8 * wave(t, .25)), 'belly': rz(-10 * wave(t, .25)) * ry(-3 * wave(t)), 'face': rz(-4 * wave(t, .25)) * rx(4),
               'cap': ry(-6 * wave(t, -.12)) * rx(4 * wave(t, .0, 2)), 'nose': rx(8 * wave(t, .3, 2))}, flare(5 * wave(t, -.1, 2), l=6 * wave(t, -.1), r=-6 * wave(t, -.1)), eyes(.15), little(t))
    s = wave(t, .25); hand(p, 'l', (.40, -.05 + .15 * s, .29 + .03 * abs(s))); hand(p, 'r', (.40, -.05 - .15 * s, .29 + .03 * abs(s)))
    return m.step(p, t, LEGS, .29, .075, .6)
def run(t):
    u = wave(t, .1, 2)
    p = merge({'hips': move(0, 0, -.03 + .03 * u) * rx(-13) * ry(6 * wave(t)) * rz(9 * wave(t, .25)), 'belly': rx(-6) * rz(-12 * wave(t, .25)), 'face': rx(13), 'mouth': size(1.45), 'jaw': move(0, 0, -.018),
               'cap': rx(9 + 7 * wave(t, -.05, 2)) * ry(-5 * wave(t, -.1)), 'beard': rx(-24 + 10 * u), 'nose': rx(12 * u), 'snail': rx(8 * u), 'sprout': rx(16 + 10 * u)},
              flare(0, f=16 + 8 * wave(t, -.1, 2), b=-12 * wave(t, -.15, 2), l=8 * u, r=4 * u), eyes(.0, -16))
    s = wave(t, .25); hand(p, 'l', (.42, -.08 + .24 * s, .36 + .06 * abs(s))); hand(p, 'r', (.45, -.10, .83), frame='face', turn=ry(-140) * rx(-20))      # holds its cap on
    return m.step(p, t, LEGS, .36, .12, .44)
def headbutt(t):
    a = track(t, (0, 0), (.30, 24), (.37, 26), (.47, -58), (.56, -50), (.78, -8), (1, 0)); w = ring(t, .47, 7, 9)
    y = track(t, (0, 0), (.30, .07), (.37, .08), (.47, -.30), (.58, -.27), (.85, 0), (1, 0)); z = track(t, (0, -.02), (.30, -.08), (.40, -.02), (.47, -.07), (.6, -.06), (.85, -.02), (1, -.02))
    k = bump(t, .0, .34, .95); hitk = bump(t, .42, .47, .75)
    p = merge({'hips': move(0, y, z) * rx(a * .30), 'belly': rx(a * .34), 'face': rx(a * .22), 'cap': rx(a * .32) * rz(16 * w) * ry(10 * w), 'nose': rx(30 * w), 'jaw': rz(18 * w), 'beard': rx(-a * .5 + 25 * w),
               'snail': ry(28 * w) * rx(-14 * hitk), 'sprout': rx(-a * .5 + 40 * w)}, flare(14 * track(t, (0, 0), (.30, -1), (.44, .8), (.48, -1.4), (.6, .5), (.8, 0)) + 12 * w), eyes(track(t, (0, .12), (.2, .35), (.42, 1), (.60, 1), (.8, .12)), 22 * k))
    if .43 < t < .66: p['bonk'] = size(track(t, (.43, .2), (.49, 1.15), (.58, 1.0), (.66, .001)))
    hand(p, 'l', (.40, .22, .42), bump(t, .02, .32, .95)); hand(p, 'r', (.40, .22, .42), bump(t, .05, .36, .98))
    l = track(t, (0, 0), (.37, 0), (.46, -.34), (.68, -.34), (.88, 0), (1, 0)); lz = .09 * bump(t, .35, .41, .47) + .06 * bump(t, .68, .78, .88)
    r = track(t, (0, 0), (.42, 0), (.52, -.12), (.76, -.12), (.94, 0)); rl = .05 * bump(t, .76, .85, .94)
    return feet(p, (0, l, lz, -18 * bump(t, .35, .39, .46)), (0, r, rl, -22 * bump(t, .40, .47, .7)))
def puff(t):
    i = track(t, (0, 0), (.40, 1), (.47, 1.08), (.56, -.7), (.74, -.45), (1, 0)); up = max(i, 0); dn = max(-i, 0); sh = wave(t, 0, 14) * bump(t, .28, .45, .50)
    s = 1 + .17 * up - .10 * dn
    p = merge({'hips': move(.008 * sh, .05 * up - .06 * dn, -.03 - .04 * up - .03 * dn) * rx(8 * up - 16 * dn), 'belly': rx(7 * up - 20 * dn) * size(s), 'face': size(1 / s) * rx(10 * up + 12 * dn),
               'cap': move(0, 0, .10 * up - .03 * dn) * rx(6 * up - 6 * dn) * rz(4 * sh), 'mouth': size(1 - .35 * up + 2.2 * dn), 'jaw': move(0, -.01 * dn, -.055 * dn), 'nose': size(1 + .22 * up), 'beard': rx(-40 * dn + 10 * up), 'sprout': rx(10 * sh - 20 * dn), 'snail': rx(-10 * dn)},
              flare(20 * up - 26 * dn), eyes(track(t, (0, .12), (.3, -.18), (.47, -.18), (.55, 1), (.75, .7), (1, .12)), -16 * up + 20 * dn))
    g = track(t, (0, 0), (.30, 1), (.72, 1), (1, 0))
    for sd in 'lr': hand(p, sd, (lerp(.34, .25, dn), lerp(-.20, -.24, dn), .42), g)
    c = clamp((t - .50) / .42)
    if 0 < c < 1:
        p['cloud_a'] = move(0, -1.0 * smooth(c * .9 + .08), .02) * rz(70 * c) * size(track(c, (0, .25), (.35, 1.7), (.6, 2.0), (1, .02)))
        p['cloud_b'] = move(.05, -.62 * smooth(c), .08 * c) * rz(-60 * c) * size(track(c, (0, .15), (.45, 1.5), (.65, 1.6), (1, .02)))
    return feet(p, (.03 * g, 0, 0, 0), (.03 * g, 0, 0, 0))
def grow(t):
    z = track(t, (0, -.02), (.17, -.11), (.22, -.10), (.38, .50), (.44, .48), (.55, -.12), (.62, -.07), (.78, -.09), (1, -.02)); air = max(0, z + .02)
    f = track(t, (0, 0), (.17, -14), (.30, -22), (.42, 34), (.52, 40), (.58, -26), (.68, 10), (.8, 0)); u = bump(t, .10, .36, .57); d = bump(t, .50, .57, .92); w = ring(t, .56, 6, 7); c = bump(t, .02, .17, .3)
    p = merge({'hips': move(0, 0, z) * rx(-10 * c - 8 * d), 'belly': rx(-8 * c + 10 * u - 12 * d), 'face': rx(8 * u - 4 * d), 'cap': move(0, 0, .07 * bump(t, .3, .47, .56) - .04 * d) * rz(6 * w) * ry(6 * w),
               'mouth': size(1 + 1.1 * u + .5 * d), 'jaw': move(0, 0, -.03 * u), 'beard': rx(40 * bump(t, .4, .5, .57) - 20 * d), 'nose': rx(20 * w), 'sprout': rx(20 * w), 'snail': move(0, 0, .05 * bump(t, .42, .5, .57)) * rx(14 * w)},
              flare(f), eyes(.12 + .7 * d, -14 * u + 20 * d))
    for s in 'lr': hand(p, s, (.46, -.10, lerp(.36, .80, clamp(u - d * .5))), max(u, .9 * d, c))
    k = clamp((t - .55) / .40)
    if 0 < k < 1:
        for b, o in (('ring_a', 0), ('ring_b', .10)):
            p[b] = size(1, 1, track(k, (o, 0), (o + .16, 1.35), (o + .26, .92), (o + .34, 1), (.76, 1), (.98, 0)))
        if k < .45: p['shock'] = size(track(k, (0, .15), (.35, 1.12), (.45, 1.2)))
    q = min(1, air * 8); fz = air - .08 * u * q
    return feet(p, (.08 * u * q, -.03 * u, fz, -20 * u * q), (.08 * u * q, .05 * u, fz, -34 * u * q))
def hit(t):
    k = track(t, (0, 0), (.22, 1), (.5, .5), (1, 0)); w = ring(t, .08, 3, 3.5) * (1 - ramp(t, .7, 1))
    p = merge({'hips': move(0, .07 * k, -.02 - .03 * k) * rx(8 * k) * rz(-10 * k), 'belly': rx(13 * k), 'face': rx(8 * k) * rz(16 * k), 'cap': rx(16 * w) * ry(10 * w), 'nose': rz(35 * w), 'mouth': size(1 + 1.1 * k), 'jaw': move(0, 0, -.035 * k), 'beard': rx(30 * w),
               'snail': rx(20 * w), 'sprout': rx(35 * w)}, flare(20 * w), eyes(.12 + .75 * k, -20 * k))
    hand(p, 'l', (.50, -.24, .55), k); hand(p, 'r', (.48, -.18, .62), k)
    return feet(p, (0, 0, 0, 0), (.02 * k, .10 * k, .03 * bump(t, 0, .1, .25), 0))
def death(t):
    s = bump(t, 0, .14, .30); f = track(t, (0, 0), (.14, -7), (.24, 5), (.30, 6), (.56, 68), (.64, 60), (.72, 66), (1, 66)); k = ramp(t, .32, .58); w = ring(t, .56, 5, 7) * (1 - ramp(t, .85, 1)); lay = ramp(t, .55, .85)
    p = merge({'root': ry(f) * rz(10 * k), 'hips': move(0, 0, -.02 - .05 * s) * ry(9 * wave(t, 0, 4) * bump(t, 0, .15, .34)), 'belly': rx(5 * k) * ry(3 * k), 'face': rx(-6 * k) * ry(4 * k + 10 * w) * rz(-10 * lay), 'cap': rx(-6 * k) * ry(18 * w - 7 * lay) * rz(10 * w),
               'mouth': size(1 + 1.0 * bump(t, 0, .2, .5) + .5 * lay), 'jaw': move(0, 0, -.03 * lay), 'nose': rx(20 * w - 12 * lay), 'beard': rx(-25 * k + 30 * w), 'snail': rx(16 * w), 'sprout': rx(26 * lay + 20 * w)},
              flare(12 * w, b=-8 * lay, f=-10 * lay, l=16 * lay, r=-20 * lay), eyes(track(t, (0, .12), (.2, -.2), (.5, .3), (.8, 1)), -14 * (1 - lay)))
    hand(p, 'l', (.40, -.28, .56 + .08 * lay), ramp(t, .1, .55)); hand(p, 'r', (lerp(.52, .24, lay), -.16 - .16 * lay, lerp(.74, .42, lay)), ramp(t, .1, .5)); feet(p)
    if k > 0:
        a = {n: p[n] for n in p if n[:3] in ('leg', 'shi', 'foo')}; u = track(t, (.32, 0), (.52, 1), (.64, .9), (.86, .0), (1, 0)); tw = 8 * wave(t, 0, 9) * bump(t, .6, .72, .9)
        p.update(blend(a, {'leg_l': rx(14 + 20 * u) * ry(-14 - 16 * u), 'shin_l': rx(-16 - 20 * u + tw), 'foot_l': rx(-14), 'leg_r': rx(-10 + 30 * u + tw) * ry(-16 + 50 * u), 'shin_r': rx(-22 - 20 * u), 'foot_r': rx(-20)}, k))
    if .56 < t < .86: p['cloud_b'] = move(.95, .30, -.35 + .25 * ramp(t, .56, .86)) * size(1.3 * bump(t, .56, .66, .86))
    return ground(p, k)
def sit(k, b=0.0, t=0.0):
    """k = 1: folded up on the floor with the cap over its eyes, like any harmless mushroom."""
    p = merge({'hips': move(0, 0, -.02 - .125 * k), 'belly': size(1 + .025 * b * k) * rx(-2 * k), 'face': rx(-3 * k), 'cap': move(0, -.075 * k, (-.18 + .022 * b) * k) * rx((-21 + 1.5 * b) * k), 'nose': size(1 + .05 * b * k), 'beard': rx(-5 * k)}, flare((-7 + 5 * b) * k), eyes(.12 + .88 * k), little(t))
    for s in 'lr': hand(p, s, (.20, -.31, .36), k)
    return feet(p, (.06 * k, -.17 * k, .02 * k, 24 * k), (.05 * k, -.15 * k, .02 * k, 20 * k))
def sleep(t): return sit(1, wave(t), t)
def eat(t):
    u = track(t, (0, 0), (.10, 0), (.30, 1), (.62, 1), (.80, 0), (1, 0)); c = wave(t, 0, 7) * bump(t, .28, .45, .98); bite = bump(t, .24, .30, .38) + bump(t, .44, .50, .57)
    p = merge({'hips': move(0, 0, -.03) * rx(-3), 'belly': rx(-5 - 3 * u), 'face': rx(-2 + 7 * bite) * rz(-6 * u), 'cap': rx(3 * c + 5 * bite), 'mouth': size(1 + 1.0 * bite + .25 * c), 'jaw': move(0, 0, -.03 * bite - .012 * abs(c)) * rz(8 * c), 'beard': rx(10 * c), 'nose': rx(8 * c)}, flare(3 * c), eyes(.15 + .6 * bump(t, .5, .75, 1)), little(t))
    hand(p, 'r', [lerp(a, b, u) for a, b in zip((.38, -.20, .34), (.13, -.33, .60))]); hand(p, 'l', (.24, -.24, .43 + .02 * c))
    p['cheese'] = size(1 - .28 * ramp(t, .28, .34) - .30 * ramp(t, .48, .54) + .58 * ramp(t, .82, .95))
    return feet(p)
def work(t):
    a = 2 * pi * t; x, y = .085 * cos(a), .07 * sin(a); q = wave(t, 0, 3)
    p = merge({'hips': move(-.02 + .02 * cos(a), -.05, -.05) * rx(-9) * rz(5 * cos(a)), 'belly': rx(-13 + 3 * sin(a)) * rz(7 * cos(a)), 'face': rx(10) * ry(5 * wave(t, .2)), 'cap': rx(5 * wave(t, .1)) * ry(5 * wave(t, .35)), 'nose': size(1 + .06 * q), 'mouth': size(1.15 + .1 * q)},
              flare(4 * wave(t, .2)), eyes(.12), little(t))
    hand(p, 'r', (.09 - x, -.44 + y, .47), frame=None, turn=rx(6 * sin(a)) * ry(6 * cos(a))); hand(p, 'l', (.13, -.40, .60 + .025 * q), frame=None)
    p['ladle'] = size(1); p['pot'] = size(1 + .012 * q)
    return feet(p, (.02, .04, 0, 0), (.02, -.02, 0, 0))
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    p = merge({'root': move(0, 0, .34) * ry(9 * s), 'hips': rx(8 * k) * ry(-8 * wave(t, -.1)), 'belly': rx(4 * k) * ry(-5 * wave(t, -.1)), 'cap': move(0, 0, .035) * rx(5), 'face': rx(6), 'mouth': size(1.9), 'jaw': move(0, 0, -.035) * rz(8 * k), 'beard': rx(14 * k), 'nose': rx(12 * k)},
              flare(-16 + 4 * k), eyes(-.18, -20), little(t))
    hand(p, 'l', (.44, -.05, .82 + .02 * k), frame='face', turn=ry(140 + 9 * s) * rx(-20)); hand(p, 'r', (.52, -.22 + .10 * k, .62 + .12 * wave(t, .25, 2)))
    return merge(p, {'leg_l': rx(8 + 38 * k), 'leg_r': rx(8 - 38 * k), 'shin_l': rx(-26 + 22 * wave(t, .12, 2)), 'shin_r': rx(-26 - 22 * wave(t, .12, 2)), 'foot_l': rx(-22), 'foot_r': rx(-22)})
def cheer(t):
    # tosses its spinning cap and shows its bald head with the three hairs
    h = .46 * max(0, sin(pi * clamp((t - .16) / .60))); z = .13 * max(0, sin(pi * clamp((t - .14) / .30))) + .10 * max(0, sin(pi * clamp((t - .50) / .26))); land = bump(t, .72, .79, .95); c = bump(t, .0, .10, .2)
    sw = wave(t, 0, 2)
    p = merge({'hips': move(0, 0, -.025 + z - .06 * c - .06 * land) * rz(9 * sw) * ry(7 * sw), 'belly': rz(-8 * sw) * rx(4), 'face': rx(16 * bump(t, .2, .45, .75)), 'cap': move(0, 0, h - .03 * land - .02 * c) * rz(720 * ramp(t, .16, .76)), 'mouth': size(1.7), 'jaw': move(0, 0, -.03), 'beard': rx(-16 * wave(t, .1, 2)), 'nose': rx(10 * sw)},
              flare(12 * bump(t, .2, .6, .76) - 18 * land), eyes(.0 + .9 * land, -12), little(t, 2))
    u = bump(t, 0, .22, 1.0); q = .06 * wave(t, 0, 4)
    for s in 'lr': hand(p, s, (.38 + q, -.10, .86), u * .75 + .25)
    f = -20 * min(1, z * 12); return feet(p, (.02, 0, z, f), (.02, 0, z, f))
def spawn(t):
    # a small harmless mushroom swells up from the floor, then stands up
    g = track(t, (0, .10), (.16, .42), (.22, .36), (.36, .75), (.42, .68), (.56, 1.06), (.62, 1.0), (1, 1)); k = 1 - ramp(t, .56, .68); z = .20 * bump(t, .58, .69, .80); land = bump(t, .78, .83, .95); w = ring(t, .80, 7, 12) * (1 - ramp(t, .9, 1)); up = bump(t, .6, .7, .8)
    p = merge(sit(k), {'root': size(g) * ry(8 * wave(t, 0, 5) * bump(t, 0, .3, .58)), 'hips': move(0, 0, z - .05 * land), 'cap': rz(14 * wave(t, 0, 6) * bump(t, .80, .88, 1)) * rx(8 * w)}, flare(24 * bump(t, .6, .74, .80) + 14 * w))
    if k < 1:
        q = bump(t, .58, .72, .95)
        for s in 'lr': hand(p, s, [lerp(a, b, q) for a, b in zip((.20, -.31, .36), (.44, -.10, .74))], max(k, q))
    x = Pose(p['root'].q, p['root'].loc, None); keep = p['root']; p['root'] = x
    feet(p, (.06 * k, -.17 * k, .02 * k + z, 24 * k - 20 * up), (.05 * k, -.15 * k, .02 * k + z, 20 * k - 20 * up)); p['root'] = keep
    if .58 < t < .95: p['cloud_a'] = move(0, .30, -.50) * size(1.9 * bump(t, .58, .70, .95)); p['cloud_b'] = move(0, .34, -.46) * rz(180) * size(1.9 * bump(t, .60, .74, .95))
    return p

m.clip('idle', 3.0, idle)
m.clip('walk', .84, walk, speed=.29 / (.6 * .84)); m.clip('run', .50, run, speed=.36 / (.44 * .50))
m.clip('attack_a', 1.0, headbutt); m.clip('attack_b', 1.4, puff); m.clip('special', 1.9, grow)
m.clip('hit', .5, hit); m.clip('death', 1.8, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 2.4, eat)
m.clip('work', 1.6, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.3, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Headbutt', 'melee', .47, 1.1, '#ffe9a0', bone='cap', at=(0, .08, 1.24), about='Throws its whole weight behind the cap.')
m.attack('attack_b', 'Spore puff', 'cone', .77, 2.6, '#a7c94a', damage='poison', effect='poison', bone='mouth', at=(0, -.24, .62), about='Fills up, squeezes its belly and coughs a cloud of spores.')
m.attack('special', 'Mushroom ring', 'area', 1.05, 0, '#b9f24a', damage='poison', radius=2.6, effect='slow', about='Jumps, sails down on its cap and stamps up a ring of mushrooms: heroes inside wade slowly.')
CHK = [('walk', LEGS, .29, .6), ('run', LEGS, .36, .44)]
if '--check' in sys.argv:
    for c, (sec, fn) in m.clips.items():
        lows = []
        for i in range(25):
            p = fn(i / 24); q = ground(p, 1); z = q.get('root', Pose()).loc.z - p.get('root', Pose()).loc.z; lows.append(-z)
        print('FORGE: low', c, ' '.join(f'{x:+.2f}' for x in lows))
    for c, G, st, du in CHK:
        for g in G:
            e = 0
            for i in range(24):
                t = i / 24; q = (t + g['phase']) % 1
                if q < du:
                    h = m.bones[g['l']][1]; a = m.point(m.clips[c][1](t), g['l'], h); e = max(e, (a - h - Vector((0, lerp(-st / 2, st / 2, q / du), 0))).length)
            print('FORGE: slip', c, g['l'], f'{e:.3f}')
m.done()
