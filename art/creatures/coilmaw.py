"""Coilmaw: the ambusher. A burrowing worm in rusty plates with a mouth like a flower; it wears the helmet of its last guest on its tail."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import forge
from forge import *

FLESH, FLESH2, PLATE, PLATE2, BELLY, PETAL, TOOTH, ACID, DIRT = '#8c4180', '#a9558f', '#b4582a', '#5a3563', '#dcb392', '#ef5d6e', '#f3e8cc', '#b6f22e', '#54402e'
m = Model('coilmaw', 'Coilmaw', height=2.0, side='dungeon', about='Waits below the floor and comes up under the feet of a hero.')

# ---- the body's line: angles of each segment. pitch 0 looks forward, 90 up; yaw turns left; the tail runs backwards from the base
F = ['f0', 'f1', 'f2', 'f3', 'f4', 'f5', 'head']; T = ['t0', 't1', 't2', 't3', 't4', 't5']
FL, TL = [.28] * 6 + [.30], .34
FP = (8, 50, 92, 108, 88, 50, 0)
FR = [.335, .345, .325, .295, .265, .245, .245]; TR = [.335, .33, .30, .26, .21, .15, .10]
TZ = [.34, .335, .305, .27, .235, .205, .19]
TP = [math.degrees(math.asin((a - b) / TL)) for a, b in zip(TZ, TZ[1:])]
def axes(p, y=0, roll=0, lean=0):
    p, y = math.radians(p), math.radians(y); d = Vector((sin(y) * cos(p), -cos(y) * cos(p), sin(p))); u = Vector((-sin(y) * sin(p), cos(y) * sin(p), cos(p)))
    if roll: u = Quaternion(d, math.radians(roll)) @ u
    if lean: q = ry(lean).q; d, u = q @ d, q @ u
    return d.cross(u), d, u
def frame(*a): return Matrix(axes(*a)).transposed().to_quaternion()
J = [Vector((0, 0, TZ[0]))]
for p, l in zip(FP, FL): J.append(J[-1] + axes(p)[1] * l)
K = [J[0]]
for p in TP: K.append(K[-1] - axes(p)[1] * TL)
REST = {b: frame(p) for b, p in zip(F + T, list(FP) + TP)}

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
for i, b in enumerate(F): m.bone(b, J[i], J[i + 1], F[i - 1] if i else 'root')
for i, b in enumerate(T): m.bone(b, K[i], K[i + 1], T[i - 1] if i else 'root')
H = J[6]; A = Vector((0, -1, 0)); MOUTH = H + A * .33
PET = []
for k in range(5):
    a = math.radians(90 + 72 * k); r = Vector((cos(a), 0, sin(a))); ax = A.cross(r); rows, al, c = [], 40.0, MOUTH + r * .20
    for i in range(6):
        ta = A * cos(math.radians(al)) + r * sin(math.radians(al)); no = r * cos(math.radians(al)) - A * sin(math.radians(al)); rows.append((c.copy(), ta, no)); c += ta * (.112 if k else .125); al -= 11
    PET.append((r, ax, rows)); m.bone(f'pet{k}', rows[0][0], rows[3][0], 'head'); m.bone(f'tip{k}', rows[3][0], rows[5][0], f'pet{k}')
m.bone('throat', H + A * .24, H + A * .40, 'head')
m.bones_lr('eye', (.12, H.y - .06, H.z + .22), (.19, H.y - .10, H.z + .46), 'head')
m.bones_lr('shut', (.19, H.y - .10, H.z + .46), (.19, H.y - .20, H.z + .46), 'eye', hidden=True)
m.bone('plume', K[6] + Vector((0, .16, .13)), K[6] + Vector((0, .30, .34)), 't5')
GL = H + A * .74; m.bone('glob', GL, GL + Vector((0, 0, .15)), 'head', hidden=True)
m.bone('snack', H + A * .66, H + A * .66 + Vector((0, 0, .15)), 'head', hidden=True)
m.bone('lump', (0, 0, .5), (0, 0, .7), 'root', hidden=True)
m.bone('mound', (0, 0, 0), (0, 0, .2), 'root', hidden=True); m.bone('clods', (0, 0, 0), (0, 0, .2), 'root', hidden=True)

# ---- helpers for the mesh
def solid(v, f, bone, color, **kw):
    vol = sum(Vector(v[q[0]]).dot(Vector(v[q[j]]).cross(Vector(v[q[j + 1]]))) for q in f for j in range(1, len(q) - 1))
    m.raw(v, f if vol > 0 else [list(reversed(q)) for q in f], bone, color, **kw)
def cone(bone, base, tip, r, color, seg=4, **kw):
    a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .8 else Vector((0, 1, 0))).cross(d).normalized(); q = d.cross(s)
    m.raw([a + (s * cos(2 * pi * j / seg) + q * sin(2 * pi * j / seg)) * r for j in range(seg)] + [b], [[j, (j + 1) % seg, seg] for j in range(seg)], bone, color, **kw)
def shell(bone, rows, ax, half, cols, th, color, turn=0, **kw):
    """Bent plate over the back: rows of (centre, radius)."""
    s, d, u = ax; n = 2 * (cols + 1); v = []
    for c, r in rows:
        ring = [math.radians(turn - half + 2 * half * j / cols) for j in range(cols + 1)]
        v += [c + (u * cos(a) + s * sin(a)) * r for a in ring] + [c + (u * cos(a) + s * sin(a)) * (r - th) for a in reversed(ring)]
    f = [[i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j] for i in range(len(rows) - 1) for j in range(n)]
    for e, b in ((0, 1), ((len(rows) - 1) * n, 0)):
        for j in range(cols): q = [e + j, e + j + 1, e + n - 2 - j, e + n - 1 - j]; f.append(q[::-1] if b else q)
    solid(v, f, bone, color, **kw)

# ---- flesh: one soft tube from the tail to the head
segs = [(T[i], K[i + 1], K[i], TR[i + 1], TR[i], TP[i]) for i in range(5, -1, -1)] + [(F[i], J[i], J[i + 1], FR[i], FR[i + 1], FP[i]) for i in range(6)]
v, w, SG = [segs[0][1]], [{segs[0][0]: 1}], 10
for n, (b, a, c, ra, rc, p) in enumerate(segs):
    s, d, u = axes(p)
    for q in (0, .5) + ((1,) if n == len(segs) - 1 else ()):
        r = lerp(ra, rc, q) * (.84 if q in (0, 1) else .95); o = a.lerp(c, q); uu = u
        if q == 0 and n: uu = (u + axes(segs[n - 1][5])[2]).normalized()
        v += [o + s * cos(2 * pi * j / SG) * r - uu * sin(2 * pi * j / SG) * r for j in range(SG)]
        w += [{b: .5, segs[n - 1][0]: .5} if q == 0 and n else {b: 1}] * SG
v.append(segs[-1][2]); w.append({'f5': 1}); m.raw(v, forge._skin((len(v) - 2) // SG, SG), w, FLESH, color2=FLESH2)
# ---- plates, belly bands, thorns, bristles and lights on each segment
for n, (b, a, c, ra, rc, p) in enumerate(segs):
    ax = s, d, u = axes(p); back = a - d * .05; r = (ra + rc) / 2; big = n >= 4; col = PLATE if n % 2 else PLATE2
    shell(b, [(back, ra * 1.24), (a.lerp(c, .45), r * 1.15), (a.lerp(c, .98), rc * .98)], ax, 88, 5, .035, col, shade=.2)
    shell(b, [(a.lerp(c, .04), ra * 1.0), (a.lerp(c, .92), rc * 1.0)], ax, 52, 3, .05, BELLY, turn=180)
    l = .10 + .10 * (big and n < 12) + .02 * (n % 2)
    cone(b, back + u * ra * 1.18 + d * .05, back + u * (ra * 1.2 + l) - d * l * .8, .05 + .02 * big, TOOTH, seg=4)
    for x in (-1, 1):
        o = a.lerp(c, .5) + s * x * r * .93 - u * r * .22; cone(b, o, o + s * x * (.10 + r * .35) - u * .10 - d * .07, .035 + .02 * big, TOOTH, seg=4)
        if n % 2 == 0 and n > 0: g = math.radians(48 * x); m.ball(b, a.lerp(c, .40) + (u * cos(g) + s * sin(g)) * r * 1.15, .034 + .014 * big, ACID, seg=6, rings=4, glow=2.2)
# ---- an old arrow in its side
s, d, u = axes(TP[1]); P = K[1].lerp(K[2], .5) + (u * .7 - s * .7) * .30; Q = (u * .8 - s * .5 - d * .5).normalized()
m.tube([P, P + Q * .36], .014, '#c9a36a', 't1', seg=4)
for x in (-1, 1): m.tube([P + Q * .27, P + Q * .40], [(.045, .006), (.05, .006)], '#3f78c9', 't1', seg=4, up=(1, x, 0))
# ---- head: a bulb with a brow plate, a lip, a light far down the throat
m.ball('head', H + A * .12, (.275, .28, .27), FLESH2, seg=11, rings=7)
shell('head', [(H + A * -.05, .325), (H + A * .13, .315), (H + A * .30, .265)], axes(0), 84, 6, .035, PLATE, shade=.2)
shell('head', [(H + A * .02, .30), (H + A * .30, .255)], axes(0), 50, 3, .05, BELLY, turn=180)
m.tube([MOUTH + A * -.05, MOUTH, MOUTH + A * .05, MOUTH + A * .02], [.25, .275, .235, .17], FLESH, 'head', seg=10, cap=False)
m.ball('head', MOUTH + A * -.03, (.21, .05, .21), '#2b0f26', seg=10, rings=4)
m.ball('throat', MOUTH + A * .015, (.115, .05, .115), ACID, seg=8, rings=5, glow=3)
for i in range(8): a = 2 * pi * i / 8 + .3; o = Vector((cos(a), 0, sin(a))); cone('head', MOUTH + A * .03 + o * .19, MOUTH + A * .09 + o * .10, .03, TOOTH)
# ---- petals
WID = [.125, .175, .20, .175, .115, .012]
for k, (r, ax, rows) in enumerate(PET):
    k0, k1 = f'pet{k}', f'tip{k}'; mixw = [{k0: 1}, {k0: 1}, {k0: .85, k1: .15}, {k0: .5, k1: .5}, {k1: 1}, {k1: 1}]; big = 1.12 if k == 0 else 1.0
    for inner in (0, 1):
        v, w = [], []
        for i, (c, ta, no) in enumerate(rows):
            for x in (-1, -.5, 0, .5, 1):
                h = -(x * x) * WID[i] * .38 + (.0 if inner else .035 * (1 - abs(x)) * (i < 5)) - (.018 if inner else 0) * (abs(x) < 1 and i < 5)
                v.append(c + ax * x * WID[i] * big + no * h); w.append(mixw[i])
        f = []
        for i in range(5):
            for j in range(4):
                q = [i * 5 + j, i * 5 + j + 1, i * 5 + j + 6, i * 5 + j + 5]; nn = (v[q[1]] - v[q[0]]).cross(v[q[2]] - v[q[0]]); f.append(q if (nn.dot(rows[i][2]) > 0) != bool(inner) else q[::-1])
        m.raw(v, f, w, PETAL if inner else (PLATE if k == 0 else FLESH), shade=.16, **({} if inner or k == 0 else dict(color2=FLESH2)))
    m.tube([rows[i][0] - rows[i][2] * .026 for i in (0, 1, 2, 3, 4)], [.012, .024, .024, .018, .003], ACID, [k0, k1], seg=4, glow=2)
    for i, b in ((2, k0), (3, k1), (4, k1)):
        c, ta, no = rows[i]
        for x in (-1, 1): e = c + ax * x * WID[i] * big * .96 - no * WID[i] * .36; cone(b, e, e - no * .095 + ta * .035 - ax * x * .02, .024, TOOTH)
    c, ta, no = rows[5]; cone(k1, c - ta * .05, c + ta * .07 - no * .09, .036, TOOTH, seg=5)
# ---- eyes on stalks, with heavy lids
for x, b in ((1, 'eye_l'), (-1, 'eye_r')):
    e0, e1 = m.bones[b][0], m.bones[b][1]
    m.tube([e0 - Vector((0, 0, .04)), e0.lerp(e1, .5) + Vector((0, .03, 0)), e1], [.062, .042, .046], FLESH2, b, seg=6)
    R = .118 if x > 0 else .100; m.ball(b, e1, R, '#ffe9a0', seg=8, rings=5, glow=1.6); m.ball(b, e1 + Vector((-x * .014, -R * .80, R * .22)), (.028, .034, .062), '#1a0a18', seg=5, rings=4)
    m.lathe(b, e1 + Vector((0, 0, R * .18)), [(R * 1.16, 0), (R * 1.12, R * .4), (R * .75, R * .95), (R * .1, R * 1.18)], PLATE, seg=8, rot=rx(30) * ry(x * -20))
    s = 'shut' + b[3:]; m.ball(s, e1 + Vector((0, -.004, 0)), R * 1.13, PLATE, seg=6, rings=4)
# ---- the last guest's helmet
s, d, u = axes(TP[5]); O = K[6] + d * .12; RQ = Pose(Vector((0, 0, 1)).rotation_difference(-d))
m.lathe('t5', O, [(.165, 0), (.175, .03), (.16, .20), (.12, .28), (.02, .31)], '#b4bcc8', seg=9, rot=RQ, metal=True)
m.box('t5', O - d * .155 + s * .152, (.035, .24, .035), '#181420'); m.box('t5', O - d * .15 + u * .155, (.05, .27, .03), '#d9a441', rot=rx(4), metal=True); m.box('t5', O - d * .15 + s * .158, (.03, .05, .22), '#d9a441', metal=True)
q = m.bones['plume'][0]; m.tube([q - Vector((0, .02, .04)), q + Vector((0, .05, .13)), q + Vector((0, .16, .21)), q + Vector((0, .30, .17)), q + Vector((0, .36, .06))], [(.025, .02), (.035, .055), (.045, .075), (.04, .06), (.006, .006)], '#d4283c', 'plume', seg=5)
# ---- effect props
m.ball('glob', GL, .15, ACID, seg=8, rings=5, glow=3); m.ball('glob', GL + Vector((.12, .06, -.10)), .055, ACID, seg=6, rings=4, glow=3); m.ball('glob', GL + Vector((-.08, .05, .13)), .04, ACID, seg=6, rings=4, glow=3)
c = H + A * .66; m.ball('snack', c, (.10, .10, .14), '#b0563c', seg=8, rings=5); m.tube([c - Vector((0, 0, .1)), c - Vector((0, 0, .25))], .028, TOOTH, 'snack', seg=5); m.ball('snack', c - Vector((0, 0, .26)), .045, TOOTH, seg=6, rings=4)
m.ball('lump', (0, 0, .5), .345, FLESH2, seg=9, rings=5)
rg = random.Random(4)
for i in range(11):
    a = 2 * pi * i / 11; m.ball('mound', (.46 * cos(a), .46 * sin(a), .02), .17 + .07 * (i % 3), DIRT if i % 2 else '#6b5139', seg=6, rings=3, jitter=.03)
for i in range(16):
    a = i * 2.4; q = Vector((cos(a), sin(a), 0)) * rg.uniform(.35, 1.0) + Vector((0, 0, rg.uniform(.15, 1.1)))
    if i % 2: m.ball('clods', q, rg.uniform(.05, .11), DIRT, seg=5, rings=3, jitter=.02)
    else: cone('clods', q, q + Vector((q.x * .4, q.y * .4, .28)), .07, '#7a5c3e', seg=4)

# ---- poses
def worm(f=FP, fy=(0,) * 7, t=(0,) * 6, ty=(0,) * 6, roll=(0,) * 7, lean=(0,) * 7, base=(0, 0, 0), tabs=False):
    """Pose from the angles of all segments. t: added to the resting pitch of the tail (tabs: taken as it is)."""
    out = {'root': move(*base)}; prev = Quaternion()
    for i, b in enumerate(F): q = frame(f[i], fy[i], roll[i], lean[i]) @ REST[b].inverted(); out[b] = Pose(prev.inverted() @ q); prev = q
    prev = Quaternion()
    for i, b in enumerate(T): q = frame(t[i] + (0 if tabs else TP[i]), ty[i]) @ REST[b].inverted(); out[b] = Pose(prev.inverted() @ q); prev = q
    return out
def bloom(p, a, tip=None, each=None):
    """Mouth: a -36 closed bud, 0 half open, +55 wide open."""
    for k, (r, ax, rows) in enumerate(PET):
        o = a + (each(k) if each else 0); q = (o * .6 if tip is None else tip); p[f'pet{k}'] = Pose(Quaternion(ax, math.radians(o))); p[f'tip{k}'] = Pose(Quaternion(ax, math.radians(q)))
    return p
def eyes(p, back=0, side=0, look=0):
    p['eye_l'], p['eye_r'] = rx(back) * ry(side) * rz(look), rx(back) * ry(-side) * rz(look); return p
def tadd(a, b, k=1): return tuple(x + k * y for x, y in zip(a, b))
IF = (8, 50, 92, 110, 94, 60, 8); CURL = (-6, -20, -40, -64, -90, -114)
def tail(t, amp=5, n=1): return tuple(c + amp * (i / 3) * wave(t, -.09 * i, n) for i, c in enumerate(CURL))
def turn(a): return tuple(a * k for k in (0, 0, .1, .25, .5, .8, 1))
def idle(t):
    look = track(t, (0, 0), (.15, 0), (.3, 26), (.5, 26), (.68, -24), (.85, -20), (1, 0))
    p = worm(tadd(IF, [3.5 * wave(t, -.07 * i) for i in range(7)]), turn(look), ty=tail(t), lean=[3.5 * wave(t, .25 - .05 * i) * min(i / 2, 1) for i in range(7)])
    bloom(p, 12 + 8 * wave(t, .1, 2), each=lambda k: 5 * wave(t, .2 * k, 2)); eyes(p, 5 * wave(t, .2), 4 * wave(t, .4), look * .5)
    p['throat'] = size(1 + .15 * wave(t, 0, 2)); p['plume'] = rx(9 * wave(t, .3)); return p
def slither(t, A_, lam, f, wide, bob, eyb):
    """The body runs along a line that stands still on the floor: no sliding. speed = lam / seconds."""
    sl = lambda y: -math.degrees(math.atan(A_ * 2 * pi / lam * cos(2 * pi * (y / lam - t)))); y, ty = 0, []
    for i in range(6): a = sl(y + TL * .45); ty.append(a); y += TL * cos(math.radians(a))
    x = A_ * sin(2 * pi * (-t)); fy = [sl(-.13) * .9, sl(-.3) * .5, 0, 0, 0, 0, 0]
    p = worm(tadd(f, [bob * wave(t, -.08 * i, 2) for i in range(7)]), fy, ty=ty, base=(x, 0, 0), lean=[-A_ * 60 * wave(-t, .03 * i) * k for i, k in enumerate((0, .4, 1, 1, .7, .4, .15))])
    bloom(p, wide + 5 * wave(t, 0, 2), each=lambda k: 4 * wave(t, .2 * k)); eyes(p, eyb + 6 * wave(t, .1, 2), 3 * wave(t)); p['plume'] = ry(14 * wave(t, .2)) * rx(6 * wave(t, 0, 2)); return p
COIL, STRIKE, SNAP = (16, 84, 128, 142, 112, 56, 0), (12, 40, 40, 24, 4, -10, -12), (10, 36, 46, 34, 14, -6, -22)
def lunge(t):
    f = track(t, (0, IF), (.34, COIL), (.40, COIL), (.50, STRIKE), (.60, SNAP), (.72, SNAP), (1, IF)); y = track(t, (0, 0), (.38, .22), (.50, -.38), (.70, -.32), (1, 0))
    sh = 15 * wave(t, 0, 9) * bump(t, .52, .60, .74)
    p = worm(f, turn(sh), ty=tadd(CURL, (3, 10, 18, 24, 26, 20), track(t, (0, 0), (.36, -.4), (.52, 1.3), (.75, .8), (1, 0))), base=(0, y, 0), roll=[sh * 1.2 * k for k in (0, 0, .1, .3, .6, 1, 1.3)])
    bloom(p, track(t, (0, 12), (.32, 50), (.47, 62), (.525, -36), (.72, -32), (.84, -4), (1, 12))); eyes(p, track(t, (0, 0), (.34, -12), (.50, 48), (.62, 14), (1, 0)), 0)
    p['throat'] = size(track(t, (0, 1), (.35, 1.4), (.52, 1), (1, 1))); p['plume'] = rx(track(t, (0, 0), (.38, -20), (.52, 40), (.7, -10), (1, 0))); return p
def spit(t):
    f = track(t, (0, IF), (.40, (12, 62, 104, 128, 122, 96, 44)), (.48, (12, 64, 108, 132, 126, 100, 48)), (.57, (8, 42, 70, 70, 44, 12, -8)), (.68, (8, 48, 84, 94, 74, 40, 6)), (1, IF))
    p = worm(f, ty=tail(0), base=(0, track(t, (0, 0), (.45, .10), (.57, -.12), (.7, 0), (1, 0)), 0), lean=[2 * wave(t, 0, 10) * bump(t, .2, .42, .5) * k for k in (0, 0, 1, 1, 1, 1, 1)])
    bloom(p, track(t, (0, 12), (.38, -34), (.47, -30), (.56, 40), (.66, 30), (1, 12)), track(t, (0, 7), (.38, -24), (.47, -10), (.56, 50), (.66, 34), (1, 7))); eyes(p, track(t, (0, 0), (.4, 22), (.57, -26), (.7, 14), (1, 0)), 14 * bump(t, .1, .42, .56))
    p['throat'] = size(track(t, (0, 1), (.44, 2.1), (.58, .7), (1, 1))) * move(0, -.05 * bump(t, .1, .44, .56), 0)
    if .47 < t < .575: p['glob'] = size(track(t, (.47, .3), (.56, 1.1))) * move(0, track(t, (.47, .28), (.57, -.10)), 0)
    if .10 < t < .48:                                                                   # a swallow of acid climbs the neck
        i = track(t, (.1, 0), (.46, 5.4)); n = int(i); q = m.point(p, F[n], J[n].lerp(J[n + 1], i - n)); r = p['root'].loc; p['lump'] = move(*(q - r - Vector((0, 0, .5)))) * size(.80 * bump(t, .08, .3, .60) + .30)
    p['plume'] = rx(track(t, (0, 0), (.45, -14), (.6, 28), (.75, -8), (1, 0))); return p
# the dive: the angle of the path for each metre of it; the whole body follows that path
def pathp(u): return track(u, (-.15, 0), (.55, 74), (1.35, -84), (1.6, -90))
def pathxy(u, _c={}):
    k = round(u, 2)
    if k not in _c:
        y, z, n = 0.0, TZ[0], max(int(abs(k) / .02), 1); h = k / n
        for i in range(n): a = math.radians(pathp((i + .5) * h)); y -= cos(a) * h; z += sin(a) * h
        _c[k] = (y, z)
    return _c[k]
HOLE = next(pathxy(u / 50)[0] for u in range(40, 300) if pathxy(u / 50)[1] < 0)
def dive(U): y, z = pathxy(U); return worm([pathp(U + .28 * (i + .5)) for i in range(7)], t=[pathp(U - TL * (i + .5)) for i in range(6)], base=(0, y, z - TZ[0]), tabs=True)
def bore(z, y=-.3, k=0): return worm([90 - 6 * k * i for i in range(7)], t=[90] * 6, base=(0, y, z), tabs=True)
UP = blend(bore(0), worm(IF, ty=CURL), 0)
def rise(t):
    """t 0 below the floor, .35 out at full height, 1 idle."""
    z = track(t, (0, -3.6), (.10, -3.1), (.34, .45), (.46, .30), (.66, 0), (1, 0)); k = ramp(t, .42, .80)
    f = track(t, (0, (90,) * 7), (.30, (90,) * 7), (.44, (84, 88, 98, 112, 104, 74, 30)), (.60, (30, 66, 100, 112, 92, 46, -14)), (.80, IF), (1, IF))
    kt = [ramp(t, .40 + .035 * (5 - i) * 0 + .03 * i, .66 + .04 * i) for i in range(6)]
    p = worm(f, t=[lerp(90, TP[i], kt[i]) for i in range(6)], ty=[CURL[i] * ramp(t, .5, .95) for i in range(6)], base=(0, -.3 * (1 - k), z), tabs=True, roll=[70 * (1 - ramp(t, .1, .42)) * i / 6 for i in range(7)])
    bloom(p, track(t, (0, -36), (.18, -36), (.32, 58), (.50, 52), (.62, -34), (.80, 4), (1, 12))); eyes(p, track(t, (0, 50), (.3, 45), (.44, -25), (.62, 12), (1, 0)))
    p['plume'] = rx(track(t, (0, 0), (.6, 40), (.78, -20), (1, 0))); return p
def effects(p, mound=None, clod=None):
    """Mound: (y, size). Clods: (y, 0..1 through their flight). Kept on the floor whatever the root does."""
    r = p['root'].loc
    if mound and mound[1] > .02: p['mound'] = move(-r.x, mound[0] - r.y, -r.z) * size(mound[1])
    if clod and 0 < clod[1] < 1: u = clod[1]; p['clods'] = move(-r.x, clod[0] - r.y, -r.z - .3 + 2.6 * u * (1 - u) * 1.2 - .7 * u * u) * size((.45 + 1.05 * u) * min(1, (1 - u) * 5))
    return p
def burrow(t):
    if t < .44:
        U = track(t, (0, -.55), (.14, -.55), (.44, 4.6)); a = worm(IF, ty=CURL); bloom(a, 12); p = blend(a, dive(U), ramp(t, 0, .17)); bloom(p, track(t, (0, 12), (.12, 20), (.20, -34), (.44, -36))); eyes(p, track(t, (0, 0), (.12, -10), (.22, 55), (.44, 55)))
        return effects(p, (HOLE, ramp(t, .16, .22) * (1 - ramp(t, .38, .46))), (HOLE, (t - .18) / .22))
    if t < .50: return effects(blend(dive(4.6), rise(0), (t - .44) / .06), (-.3, .5 * ramp(t, .46, .5)))
    q = (t - .50) / .50; p = rise(q); return effects(p, (-.3, (.55 + .10 * wave(t, 0, 30) + .55 * ramp(q, .16, .28)) * (1 - ramp(q, .66, .92))), (-.3, (q - .20) / .42))
def spawn(t): return effects(rise(t), (-.3, (ramp(t, 0, .1) * .6 + .1 * wave(t, 0, 16) * (t < .2) + .5 * ramp(t, .16, .28)) * (1 - ramp(t, .66, .92))), (-.3, (t - .20) / .42))
def hit(t):
    k = track(t, (0, 0), (.22, 1), (.5, -.25), (1, 0)); p = worm(tadd(IF, (2, 10, 18, 22, 24, 30, 34), k), turn(-22 * k), ty=tadd(CURL, (4, 8, 12, 16, 22, 30), k), lean=[12 * k * i / 6 for i in range(7)], base=(0, .08 * k, 0))
    bloom(p, 12 + 40 * bump(t, .05, .25, .7), each=lambda i: 14 * k * (-1) ** i); eyes(p, -35 * k, 24 * k); p['plume'] = rx(-30 * k); return p
def death(t):
    up, a, b = (10, 66, 104, 118, 108, 92, 60), (6, 40, 60, 40, 10, -20, -34), (3, 3, 0, -4, -2, 4, 7)
    f = track(t, (0, IF), (.16, up), (.26, tadd(up, (0, -8, -14, -14, -10, -20, -40))), (.36, up), (.52, a), (.62, b), (.67, tadd(b, (0, 3, 6, 6, 3, -4, -8))), (.74, b), (1, b)); k = ramp(t, .34, .62)
    p = worm(f, [k * y for y in (6, 22, 44, 62, 58, 34, 8)], ty=tuple(c + 14 * i / 5 * wave(t, -.1 * i, 3) * (1 - ramp(t, .5, .85)) for i, c in enumerate(CURL)), roll=[k * x for x in (0, 6, 14, 24, 36, 48, 58)],
             lean=[10 * wave(t, -.04 * i, 4) * bump(t, 0, .2, .42) * min(i / 2, 1) for i in range(7)], base=(0, .20 * k, 0))
    lie = ramp(t, .5, .7); up_ = lambda i: (18 if i in (0, 4) else 4 if i == 1 else -12)
    bloom(p, track(t, (0, 12), (.16, 50), (.30, 10), (.40, 46), (.60, 4), (.66, 12), (.8, 0), (1, 0)), each=lambda i: lie * up_(i)); eyes(p, track(t, (0, 0), (.2, -20), (.55, 20), (.66, 70), (.75, 60), (1, 62)), 22 * lie)
    p['throat'] = size(1 - .9 * ramp(t, .5, .85)); p['shut_l'] = size(max(ramp(t, .74, .84), .001)); p['shut_r'] = size(max(ramp(t, .78, .90), .001)); p['plume'] = rx(-34 * lie); return p
def sleep(t):
    b = wave(t); s = 27.5; p = worm((0, 0, 4, 12, 24 + b, 24 + 2 * b, -14 + 2 * b), [s * (i + .5) for i in range(6)] + [212], ty=[-s * (i + .5) for i in range(6)], base=(-.66, 0, 0)); p['root'] = p['root'] * size(1 + .008 * b)
    bloom(p, -34 + 4 * b); eyes(p, 66 + 3 * b, 12); p['shut_l'] = p['shut_r'] = size(1); p['throat'] = size(.7); p['plume'] = rx(4 * b); return p
def eat(t):
    dn, up = (12, 60, 62, 26, -12, -38, -52), (12, 66, 102, 122, 116, 92, 52)
    f = track(t, (0, IF), (.20, dn), (.27, dn), (.44, up), (.62, up), (.72, tadd(IF, (0, 2, 6, 8, 8, 6, 8))), (1, IF)); g = 7 * wave(t, 0, 12) * bump(t, .40, .50, .62)
    p = worm(tadd(f, (0, 0, 0, .2, .4, .8, 1.4), g), ty=tail(t)); bloom(p, track(t, (0, 12), (.18, 48), (.27, -18), (.40, -20), (.46, 30), (.54, -30), (.86, -30), (.93, 6), (1, 12)))
    eyes(p, track(t, (0, 0), (.22, 30), (.46, -10), (.7, 16), (1, 0)), 10 * bump(t, .42, .55, .8)); p['plume'] = rx(8 * wave(t, .3))
    if .15 < t < .56: p['snack'] = size(ramp(t, .15, .2) * (1 - ramp(t, .50, .56))) * move(0, .34 * ramp(t, .44, .54), 0)
    if .54 < t < .94:
        i = track(t, (.54, 5.6), (.94, 0)); n = min(int(i), 5); p['lump'] = move(*(m.point(p, F[n], J[n].lerp(J[n + 1], i - n)) - Vector((0, 0, .5)))) * size(max(.98 * bump(t, .52, .70, .96), .3))
    return p
def work(t):
    """Drills with its head and throws the earth out behind."""
    b = wave(t, 0, 2); r = 55 * wave(t); f = (14, 60, 62, 10, -42, -72 + 5 * b, -84 + 5 * b)
    p = worm(tadd(f, (0, 2, 4, 5, 3, 0, 0), b), ty=tail(t, 8), roll=[r * k for k in (0, 0, .1, .25, .45, .75, 1)], lean=[4 * wave(t, .2) * k for k in (0, 0, 1, 1, 1, 1, 1)])
    bloom(p, 4 + 24 * wave(t, .1, 2), each=lambda k: 12 * wave(t, .2 * k, 2)); eyes(p, 30 + 8 * b, 8); p['plume'] = rx(12 * wave(t, .3, 2)); y = m.point(p, 'head', J[7]).y
    return effects(p, (y - .05, .72 + .05 * b), (y, .12 + .86 * ((2 * t + .3) % 1)))
def carried(t):
    s, k = wave(t), wave(t, 0, 2); p = worm((-30, -58, -80, -84, -66 + 12 * k, -26 + 14 * k, 18 + 10 * k), [10 * s * i / 3 for i in range(7)], t=(34, 60, 80, 88, 92, 94), ty=(0,) * 6, base=(0, .10, 2.12), tabs=True,
                                            lean=[16 * wave(t, -.08 * i, 2) * i / 6 for i in range(7)])
    prev = None
    for i, b in enumerate(T): p[b] = p[b] * ry(9 * wave(t, -.13 * i, 2) * (i > 0)) * rx(7 * wave(t, -.11 * i) * (i > 0))
    bloom(p, 12 + 24 * wave(t, .2, 2), each=lambda i: 12 * wave(t, .2 * i, 2)); eyes(p, 8 * k, 16 + 6 * s, 14 * s); p['plume'] = rx(20 * wave(t, .3, 2)); return p
def cheer(t):
    """A snake dance: the neck sways, the petals clap, the helmet on the tail keeps time."""
    s = wave(t); c = wave(t, 0, 4); f = tadd((8, 62, 92, 96, 92, 66, 10), (0, 3, 4, 4, 4, 6, 8), wave(t, .1, 2))
    p = worm(f, turn(20 * wave(t, .12)), t=(0, -4, -22, -46, -66, -80), ty=[-14, -34, -60, -84 + 10 * c, -96 + 26 * c, -100 + 38 * c], lean=[38 * wave(t, -.06 * i) * k for i, k in enumerate((0, .4, .9, 1, .6, -.1, -.6))])
    bloom(p, 8 + 40 * c); eyes(p, 14 * wave(t, .1, 2), 14 * wave(t, 0, 2)); p['throat'] = size(1.2 + .3 * c); p['plume'] = ry(34 * wave(t, -.05, 4)); return p

m.clip('idle', 3.4, idle)
m.clip('walk', 1.25, lambda t: slither(t, .14, 1.35, (10, 52, 88, 100, 82, 48, 4), 8, 4, 6), speed=1.35 / 1.25)
m.clip('run', .55, lambda t: slither(t, .15, 1.55, (10, 34, 48, 46, 26, 2, -8), 4, 5, 34), speed=1.55 / .55)
m.clip('attack_a', 1.15, lunge); m.clip('attack_b', 1.3, spit); m.clip('special', 3.0, burrow)
m.clip('hit', .5, hit); m.clip('death', 1.9, death); m.clip('sleep', 4.0, sleep); m.clip('eat', 2.8, eat)
m.clip('work', 1.5, work); m.clip('carried', 1.4, carried); m.clip('cheer', 1.6, cheer); m.clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Lunge bite', 'melee', .60, 2.3, '#f3e8cc', radius=.5, about='Coils back and snaps the flower shut on its prey.')
m.attack('attack_b', 'Acid spit', 'projectile', .74, 8, '#b6f22e', damage='poison', radius=.5, effect='poison', bone='glob', at=tuple(GL), about='A gulp of acid climbs the neck and flies.')
m.attack('special', 'Burrow and erupt', 'area', 1.98, 5, '#7a5c3e', radius=1.6, effect='push', about='Dives into the floor and bursts out below its prey.')
m.done()
