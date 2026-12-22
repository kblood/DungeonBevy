"""Mirebelly: the bruiser. An enormous grumpy toad, king of the pool: crown of reeds, a swallowed knight's helmet for a jewel."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

SKIN, SKIN2, BELLY, LIP, MOUTH, WART = '#5d7a35', '#86a344', '#e2c67c', '#7a3f5c', '#7c1f3a', '#8b4f7a'
GLOW, EYE, TONGUE, REED, CAT, PAD, STEEL, GOLD, ROPE = '#c6ff5e', '#ffb52e', '#e8607e', '#e0c860', '#6b3a22', '#3f9a68', '#aab4c0', '#e0ad3e', '#a88a58'
m = Model('mirebelly', 'Mirebelly', height=1.7, side='dungeon', about='A huge toad. Pulls heroes in with its tongue, flattens them and swallows them.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .10, .30), (0, .10, .56), 'root')
m.bone('belly', (0, -.12, .45), (0, -.45, .45), 'hips')
m.bone('chest', (0, .04, .62), (0, 0, .88), 'hips')
m.bone('head', (0, .06, .95), (0, 0, 1.25), 'chest')
m.bone('jaw', (0, .16, .93), (0, -.55, .90), 'head')
m.bone('sac', (0, -.42, .80), (0, -.62, .76), 'jaw')
m.bones_lr('eye', (.31, -.24, 1.25), (.31, -.24, 1.45), 'head')
m.bones_lr('lid', (.33, -.31, 1.29), (.33, -.31, 1.45), 'eye', hidden=True)
m.bone('crown', (0, .12, 1.24), (.02, .14, 1.42), 'head')
m.bone('reeds', (.02, .14, 1.42), (.04, .18, 1.70), 'crown')
for i in range(5): m.bone(f'tongue{i + 1}', (0, -.13 - .10 * i, .955), (0, -.23 - .10 * i, .955), f'tongue{i}' if i else 'jaw')
m.bone('charm', (.10, -.56, .72), (.10, -.62, .50), 'chest')
m.bone('snail', (.26, .47, .90), (.30, .52, 1.05), 'chest')
m.bones_lr('arm', (.48, -.18, .74), (.82, -.20, .50), 'chest')
m.bones_lr('fore', (.82, -.20, .50), (.70, -.50, .10), 'arm')
m.bones_lr('hand', (.70, -.50, .10), (.74, -.72, .05), 'fore')
m.bones_lr('leg', (.42, .24, .42), (.86, .00, .50), 'hips')
m.bones_lr('shin', (.86, .00, .50), (.70, .36, .09), 'leg')
m.bones_lr('foot', (.70, .36, .09), (.84, .05, .04), 'shin')
m.bone('ring', (0, -.35, .03), (0, -.35, .2), 'root', hidden=True)
m.bone('burp', (0, -.75, .95), (0, -.95, 1.0), 'head', hidden=True)
m.bone('puddle', (0, 0, .02), (0, 0, .2), 'root', hidden=True)
m.bone('snack', (.72, -.72, .10), (.72, -.72, .25), 'hand_l', hidden=True)

def brick(bone, at, s, color, rot=None, **kw):
    q = rot.q if rot else Quaternion(); at = Vector(at); x, y, z = (k / 2 for k in s)
    m.raw([at + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z))],
          [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

# ---- body: stations of (z, y, half width, half depth)
T = [(.05, .12, .46, .42), (.20, .10, .68, .58), (.46, .07, .73, .61), (.72, .04, .65, .54), (.95, -.02, .52, .42), (1.06, -.04, .36, .30)]
def prof(z):
    for a, b in zip(T, T[1:]):
        if z <= b[0]: k = clamp((z - a[0]) / (b[0] - a[0])); return [lerp(p, q, k) for p, q in zip(a, b)]
    return T[-1]
def surf(z, deg, out=0.0):
    _, y, rs, rd = prof(z); a = math.radians(deg); return Vector(((rs + out) * cos(a), y + (rd + out) * sin(a), z))
def body_w(v):
    c = ramp(v.z, .42, .85); return {'hips': 1 - c, 'chest': c} if 0 < c < 1 else {'chest' if c else 'hips': 1}
def rew(n, fn):
    for i in range(n, len(m.v)): m.w[i] = fn(m.v[i])
n = len(m.v); m.tube([(0, s[1], s[0]) for s in T], [(s[2], s[3]) for s in T], SKIN, 'hips', seg=14, color2=SKIN2); rew(n, body_w)
m.ball('belly', (0, -.22, .42), (.57, .47, .37), BELLY, seg=12, rings=6, shade=.2)
for z, w in ((.50, .48), (.30, .44)):        # folds of the belly
    pts = []
    for i in range(5):
        x = w * (i - 2) / 2; e = 1 - (x / .57) ** 2 - ((z - .42) / .37) ** 2; pts.append((x, -.22 - .47 * math.sqrt(max(e, .02)) - .002, z - .03 * (1 - (x / w) ** 2)))
    m.tube(pts, [.004, .018, .02, .018, .004], '#b8934e', 'belly', seg=3)
def wart(bone, p, r, glow=True, out=None):
    p = Vector(p); d = (out or Vector((p.x, p.y, .35 * r / .08 * .3))).normalized(); m.ball(bone, p, r * 1.08, WART, seg=6, rings=3, color2='#a86a90')
    if glow: m.ball(bone, p + (d + Vector((0, 0, .55))).normalized() * r * .62, r * .55, GLOW, seg=5, rings=3, glow=2.5)
for z, a, r, g in ((.86, 62, .075, 1), (.90, 128, .085, 1), (.74, 92, .10, 1), (.66, 146, .09, 1), (.54, 60, .095, 1), (.48, 104, .09, 1)):
    n = len(m.v); wart('hips', surf(z, a), r, g); rew(n, body_w)

# ---- head: a dome on a bowl, the mouth line pulled down at the corners
def frown(n):
    for i in range(n, len(m.v)):
        v = m.v[i]; v.z -= .15 * (v.x / .62) ** 2 * (1 - clamp((v.z - .95) / .30)) - .02
n = len(m.v)
AT = (0, -.17, .95); SQ = .86
m.lathe('head', AT, [(.60, 0), (.635, .04), (.61, .14), (.52, .235), (.34, .305), (.12, .33)], SKIN, seg=16, squash=SQ, color2=SKIN2)
m.lathe('head', AT, [(.575, -.006)], MOUTH, seg=16, squash=SQ)
m.lathe('jaw', AT, [(.40, -.215), (.58, -.10), (.615, -.025)], BELLY, seg=16, squash=SQ, shade=.2)
m.lathe('jaw', AT, [(.60, -.045), (.65, -.012), (.60, .012)], LIP, seg=16, squash=SQ)
m.lathe('jaw', AT, [(.56, .017)], MOUTH, seg=16, squash=SQ)
for sx, h in ((1, .13), (-1, .085)): m.spike('jaw', (sx * .36, -.61, .955), (sx * .385, -.655, .955 + h), .036, '#f3ead0', seg=5)
frown(n)
m.ball('sac', (0, -.42, .76), (.32, .22, .15), '#e9b98a', seg=9, rings=5, shade=.18)
m.ball('head', (.10, -.675, 1.075), (.028, .015, .018), '#2a3018', seg=5, rings=3, mirror=True)          # nostrils
# eyes
m.ball('eye_l', (.31, -.22, 1.26), (.195, .20, .18), SKIN, seg=8, rings=4, color2=SKIN2, mirror=True)
m.ball('eye_l', (.33, -.31, 1.30), (.145, .145, .135), EYE, seg=8, rings=5, glow=1.7, mirror=True)
m.ball('eye_l', (.335, -.435, 1.315), (.085, .034, .032), '#1a1010', seg=6, rings=3, mirror=True)
m.ball('lid_l', (.33, -.31, 1.30), (.156, .158, .147), '#6c8a3c', seg=8, rings=5, mirror=True)
m.tube([(.15, -.42, 1.335), (.28, -.445, 1.405), (.44, -.37, 1.455), (.50, -.26, 1.43)], [.03, .045, .045, .02], '#4c6630', 'eye_l', seg=4, mirror=True)       # brows
for p, r, g in (((.02, -.40, 1.235), .05, 1), ((.52, -.05, 1.12), .065, 1), ((-.53, .02, 1.10), .075, 1)): wart('head', p, r, g)
# crown of reeds, a little crooked
C = Vector((.02, .13, 1.25)); Q = rx(9) * ry(7)
def cp(a, r, z): return C + Q.q @ Vector((r * cos(a), r * sin(a), z))
for k in (0, 1): m.tube([cp(2 * pi * i / 8, .23 + .02 * (-1) ** (i + k), .03 * k + .022 * (-1) ** (i + k)) for i in range(9)], .034, (ROPE, '#8a9a3e')[k], 'crown', seg=4)
for i in range(10):
    a = 2 * pi * i / 10 + .2; h = (.36, .24, .31, .20, .38, .26, .33, .22, .30, .25)[i]
    m.tube([cp(a, .22, -.02), cp(a, .26, h * .5), cp(a + .1, .33 + .03 * (i % 3), h)], [(.035, .012), (.045, .012), .003], REED if i % 2 else '#b7c451', ['crown', 'reeds'], seg=3)
for a, h, bent in ((-1.9, .36, 0), (.3, .42, 0), (2.4, .34, 1)):
    top = cp(a, .27, h) + (Vector((-.10, .06, -.05)) if bent else Vector())
    m.tube([cp(a, .21, 0), cp(a, .24, h * .5), top], .016, REED, ['crown', 'reeds'], seg=3)
    d = (Vector((-.8, .3, -.25)) if bent else Q.q @ Vector((.1, 0, 1))).normalized()
    m.tube([top - d * .01, top + d * .13, top + d * .16], [.048, .048, .012], CAT, 'reeds', seg=5)
# tongue, folded behind the lip; the bones slide out one after the other
n = len(m.v); m.tube([(0, -.13 - .05 * i, .955) for i in range(9)], [(.085, .03)] * 9, TONGUE, 'tongue1', seg=6)
def tw(v): x = clamp((-.13 - v.y) / .10, 0, 4); i = min(int(x), 3); return {f'tongue{i + 1}': 1 - (x - i) + 1e-6, f'tongue{i + 2}': x - i + 1e-6}
rew(n, tw); m.ball('tongue5', (0, -.53, .955), (.13, .11, .045), TONGUE, seg=8, rings=5, color2='#f58aa0')
# ---- finery: rope and helmet, lily pad with a flower, a snail passenger, somebody's sword
rope = [(.66 * cos(a), .0 + .60 * sin(a), .80 + .10 * sin(a)) for a in [2 * pi * i / 12 for i in range(13)]]
m.tube(rope, .028, ROPE, 'chest', seg=4)
H = Vector((.10, -.71, .55)); HR = ry(-8)
m.lathe('charm', H, [(.115, -.12), (.125, -.01), (.105, .075), (.035, .14)], STEEL, seg=8, rot=HR, metal=True)
brick('charm', H + Vector((0, -.112, .005)), (.17, .04, .032), '#15161c', rot=HR); brick('charm', H + Vector((0, -.118, -.03)), (.03, .04, .19), GOLD, rot=HR, metal=True)
m.tube([H + Vector((0, -.02, .13)), H + Vector((-.03, .02, .20)), H + Vector((-.10, .03, .19))], [.02, .045, .01], '#c9343a', 'charm', seg=5)
PR = rx(46) * ry(-26); PC = Vector((-.27, .44, .88))
m.lathe('chest', PC, [(.27, 0), (.285, .012), (.14, .035), (.02, .03)], PAD, seg=10, rot=PR, color2='#6cc07e')
for r, k, c in ((.17, 7, '#f0a0c4'), (.09, 4, '#ffd6e6')):
    for i in range(k): a = 2 * pi * i / k; m.tube([PC + PR.q @ Vector((.05 * cos(a), .05 * sin(a), .05)), PC + PR.q @ Vector((r * cos(a), r * sin(a), .19 - r * .5))], [.055, .006], c, 'chest', seg=3)
m.ball('chest', PC + PR.q @ Vector((0, 0, .07)), .04, GOLD, seg=5, rings=3)
m.tube([(.38, .44, .84), (.27, .52, .86), (.17, .54, .90), (.11, .53, .99)], [.012, .045, .042, .03], '#c9b48a', 'snail', seg=6)
m.ball('snail', (.28, .56, .97), (.085, .12, .12), '#c8683c', seg=7, rings=4, color2='#eeb066'); m.ball('snail', (.21, .565, .975), (.04, .075, .075), '#8a3f2a', seg=6, rings=4)
for d in (-.03, .03): m.tube([(.11, .53 + d, 1.0), (.08, .53 + d * 1.6, 1.07)], .009, '#c9b48a', 'snail', seg=3); m.ball('snail', (.08, .53 + d * 1.6, 1.08), .016, '#1a1010', seg=5, rings=3)
SB = surf(.62, 158, -.06); sd = Vector((-.62, .38, .62)).normalized(); SR = Pose(Vector((0, 0, 1)).rotation_difference(sd))
brick('hips', SB + sd * .10, (.055, .016, .20), STEEL, rot=SR, metal=True); brick('hips', SB + sd * .21, (.19, .045, .035), GOLD, rot=SR, metal=True)
brick('hips', SB + sd * .29, (.035, .035, .13), '#8a2f2f', rot=SR); m.ball('hips', SB + sd * .37, .034, GOLD, seg=5, rings=3, metal=True)
# ---- limbs
m.tube([(.42, -.14, .80), (.64, -.19, .66), (.83, -.20, .50), (.80, -.36, .30), (.71, -.49, .12)], [.18, .18, .145, .15, .105], SKIN, ['arm_l', 'fore_l'], seg=7, color2=SKIN2, mirror=True)
m.tube([(.36, .20, .40), (.62, .10, .49), (.86, .00, .49), (.82, .17, .30), (.71, .35, .12)], [.24, .25, .17, .125, .10], SKIN, ['leg_l', 'shin_l'], seg=7, color2=SKIN2, mirror=True)
def paw(bone, at, angs, ln, r, pad):
    at = Vector(at); tips = [at + Vector((sin(math.radians(a)) * ln * q, -cos(math.radians(a)) * ln * q, 0)) for a, q in angs]
    web = [at + Vector((0, .03, .035))] + [Vector((p.x, p.y, .022)) for p in [q for i, t in enumerate(tips) for q in ([t.lerp(at, .12)] + ([(t + tips[i + 1]) / 2 * .72 + at * .28] if i + 1 < len(tips) else []))]]
    k = len(web); m.raw(web + [w - Vector((0, 0, .014)) for w in web], [[0, i + 1, i] for i in range(1, k - 1)] + [[k, k + i, k + i + 1] for i in range(1, k - 1)], bone, '#8a9a3e', mirror=True)
    for p in tips: m.tube([at + Vector((0, 0, .03)), at.lerp(p, .55) + Vector((0, 0, .045)), Vector((p.x, p.y, .04))], [r * 1.25, r * 1.1, r * .8], SKIN, bone, seg=3, mirror=True); m.tube([(p.x, p.y, .0), (p.x, p.y, .065)], [r * 1.5, r * 1.0], pad, bone, seg=5, mirror=True)
m.ball('hand_l', (.71, -.54, .08), (.13, .12, .075), SKIN, seg=6, rings=4, mirror=True); paw('hand_l', (.715, -.54, .05), ((-38, .9), (-10, 1.05), (18, 1.05), (48, .9)), .27, .042, '#d9b75a')
m.ball('foot_l', (.72, .30, .07), (.12, .17, .07), SKIN, seg=6, rings=4, mirror=True); paw('foot_l', (.73, .30, .05), ((-8, .85), (14, 1.05), (38, 1.1), (64, .85)), .42, .045, '#d9b75a')
for p, r, g in (((.72, .10, .735), .065, 1),):
    m.ball('leg_l', p, r, WART, seg=6, rings=3, color2='#a86a90', mirror=True)
    if g: m.ball('leg_l', (p[0], p[1], p[2] + r * .7), r * .55, GLOW, seg=5, rings=3, glow=2.5, mirror=True)
m.lathe('fore_r', (-.755, -.42, .21), [(.135, -.03), (.145, 0), (.135, .03)], GOLD, seg=9, rot=rx(28) * ry(-12), metal=True)
for k in (0,): m.lathe('fore_l', Vector((.755, -.425, .21)) + Vector((.01, .025, .055)) * k, [(.13, -.018), (.145, 0), (.13, .018)], ROPE, seg=7, rot=rx(28) * ry(12))
# ---- effect props
m.tube([(1.0 * cos(a), -.35 + 1.0 * sin(a), .05) for a in [2 * pi * i / 14 for i in range(15)]], .055, '#d8f08a', 'ring', seg=4, glow=1.6)
for i in range(8): a = 2 * pi * (i + .5) / 8; m.tube([(.84 * cos(a), -.35 + .84 * sin(a), .0), (1.14 * cos(a), -.35 + 1.14 * sin(a), .26 + .16 * (i % 2))], [.11, .01], '#5a4a2c', 'ring', seg=4, color2='#8a7a44')
for d, r in (((0, 0, .02), .15), ((.13, -.10, .05), .12), ((-.12, -.14, .06), .13)): m.ball('burp', Vector((0, -.78, .95)) + Vector(d), r, '#a6d84a', seg=6, rings=3, jitter=.015, glow=1.2)
m.lathe('puddle', (0, 0, .005), [(.98, 0), (.97, .02)], '#3d4a26', seg=12)
for i in range(6): a = 2 * pi * i / 6; m.ball('puddle', (.8 * cos(a), .8 * sin(a), .03), .06 + .03 * (i % 3), '#b6e05a', seg=5, rings=3, glow=1.4)
m.tube([(.72, -.80, .12), (.72, -.70, .13), (.72, -.60, .13), (.72, -.52, .12)], [(.02, .05), (.03, .06), (.02, .035), (.005, .06)], '#7fb6c8', 'snack', seg=6); m.ball('snack', (.735, -.77, .145), .014, '#1a1010', seg=5, rings=3)

# ---- motion
LEGS = []
for k, u, l, f, ph in (('al', 'arm_l', 'fore_l', 'hand_l', 0), ('ar', 'arm_r', 'fore_r', 'hand_r', .5), ('ll', 'leg_l', 'shin_l', 'foot_l', .5), ('lr', 'leg_r', 'shin_r', 'foot_r', 0)):
    h, kn, e = m.bones[u][0], m.bones[l][0], m.bones[l][1]; ax = (e - h).normalized()
    LEGS.append(dict(k=k, u=u, l=l, f=f, phase=ph, bend=(kn - h) - ax * (kn - h).dot(ax)))
def feet(p, off={}, tilt={}, bend={}):
    """off: limb (al ar ll lr) or pair (a, l) -> (outwards, y, up) from its home place."""
    for g in LEGS:
        k = g['k']; o = off.get(k) or off.get(k[0]) or (0, 0, 0); home = m.bones[g['l']][1]; s = 1 if home.x > 0 else -1; b = bend.get(k[0])
        m.reach(p, g['u'], g['l'], home + Vector((o[0] * s, o[1], o[2])), Vector((b[0] * s, b[1], b[2])) if b else g['bend'], last=g['f'], last_pose=tilt.get(k) or tilt.get(k[0]))
    return p
def life(t, a=1.0, n=1): return {'reeds': rx(4 * a * wave(t, -.1, n)) * ry(5 * a * wave(t, .1, n)), 'snail': rz(8 * wave(t, .3)) * ry(4 * wave(t, 0, 2)), 'charm': ry(4 * a * wave(t, -.1, n)) * rx(2 * a * wave(t, .1, n))}
def lids(a, b=None): return {'lid_l': size(max(a, .001)), 'lid_r': size(max(a if b is None else b, .001))}
def look(yaw, pitch=0): return {'eye_l': rz(yaw) * rx(pitch), 'eye_r': rz(yaw) * rx(pitch)}
def lick(e, jaw=0.0, sag=0.0, side=0.0):
    """Tongue out: e = 0..1 of 2.3 m. jaw: how far the jaw is turned, so that the tongue stays level."""
    q = {'tongue1': rx(jaw * .92) * move(0, -.12 * min(e * 4, 1), 0)}
    for i in range(2, 6): q[f'tongue{i}'] = move(0, -.52 * e, 0) * rx(-sag * (i - 3)) * rz(side * (i - 3))
    return q

def idle(t):
    b = wave(t); c = bump(t, .56, .66, .74) + bump(t, .72, .80, .92)
    return feet(merge({'hips': move(0, 0, -.012 + .012 * b), 'belly': size(1.01 + .02 * wave(t, -.08)), 'chest': rx(1.5 * b), 'head': rx(-1.5 * b + 5 * c) * ry(2 * wave(t, .2)), 'sac': size(1.02 + .42 * c) * move(0, -.05 * c, -.02 * c)},
                      look(track(t, (0, 0), (.10, 16), (.28, 16), (.38, -16), (.52, -16), (.60, 0), (1, 0))), lids(1 if .31 < t < .36 else 0), life(t)))
def walk(t):
    w = wave(t); p = {'hips': move(.05 * w, 0, .025 + .025 * wave(t, .1, 2)) * ry(6 * w) * rz(6 * wave(t, .25)), 'chest': rz(-9 * wave(t, .25)) * ry(-2 * w), 'belly': move(-.03 * wave(t, -.12), 0, .012 * wave(t, -.1, 2)) * ry(-5 * wave(t, -.12)),
                      'head': ry(-6 * w) * rz(4 * wave(t, .25)) * rx(2 * wave(t, .2, 2)), 'sac': size(1.03 + .05 * wave(t, 0, 2)) * move(-.02 * wave(t, -.15))}
    return m.step(merge(p, life(t, 2)), t, LEGS, .40, .13, .6)
def run(t):
    air = sin(pi * clamp((t - .36) / .60)); cr = bump(t, .08, .22, .40) if t > .05 else 0; land = max(bump(t, .86, .98, 1.12), bump(t + 1, .86, .98, 1.12))
    p = {'hips': move(0, 0, .42 * air - .07 * cr - .04 * land) * rx(track(t, (0, -4), (.20, 2), (.42, 20), (.70, 0), (.90, -13), (1, -4))), 'belly': size(1 + .06 * cr + .05 * land) * move(0, 0, -.05 * bump(t, .3, .45, .7) + .05 * bump(t, .6, .82, 1)), 'chest': rx(6 * air - 5 * cr),
         'head': rx(-8 * bump(t, .3, .45, .7) + 8 * bump(t, .7, .9, 1)), 'jaw': rx(-7 * bump(t, .4, .7, .95)), 'sac': size(1 + .15 * cr) * move(0, 0, .04 * bump(t, .6, .82, 1)), 'crown': move(0, 0, .05 * bump(t, .55, .8, .98)), 'reeds': rx(14 * bump(t, .3, .45, .7) - 12 * bump(t, .7, .9, 1)), 'charm': rx(26 * bump(t, .55, .8, 1) - 5 * cr)}
    for g in LEGS:
        ar = g['k'][0] == 'a'; q = (t + (.10 if ar else 0)) % 1; du = .40; home = m.bones[g['l']][1]
        if q < du: y, z, ti = lerp(-.36, .36, q / du), 0, 0
        else: k = (q - du) / (1 - du); y = lerp(.36, -.36, smooth(k)) + (0 if ar else .16 * sin(pi * k)); z = (.36 if ar else .30) * sin(pi * k); ti = -55 * sin(pi * k) * (1 - k) + 25 * sin(pi * k) * k
        m.reach(p, g['u'], g['l'], home + Vector((0, y, z)), g['bend'], last=g['f'], last_pose=rx(ti))
    return p
def lash(t):
    w = track(t, (0, 0), (.26, 1), (.31, 1), (.38, 0), (1, 0)); f = track(t, (.30, 0), (.40, 1), (.52, 1), (.60, 0), (1, 0)); e = track(t, (.31, 0), (.42, 1), (.51, .97), (.66, 0)); pull = bump(t, .50, .60, .74); g = bump(t, .68, .77, .92)
    j = -30 * f - 20 * bump(t, .50, .60, .69); p = {'hips': move(0, .10 * w - .14 * f + .10 * pull, -.05 * w) * rx(6 * w - 6 * f + 7 * pull), 'belly': size(1 + .03 * w + .06 * g), 'chest': rx(8 * w - 8 * f + 6 * pull), 'head': rx(4 * w + 6 * f + 8 * pull - 8 * g), 'jaw': rx(j),
        'sac': size(1 + .35 * w + .30 * g), 'reeds': rx(-10 * w + 18 * f - 14 * pull), 'crown': move(0, 0, .03 * f), 'charm': rx(10 * f - 12 * pull)}
    p['eye_l'] = size(1 - .05 * w + .10 * f); p['eye_r'] = size(1 - .05 * w + .10 * f)
    return feet(merge(p, lick(e, -j + 5, 5 * wave(t, 0, 3) * pull, 5 * wave(t, 0, 4) * pull), lids(1 if .67 < t < .80 else 0)), {'a': (.05 * f, 0, 0)})
def flop(t):
    c = track(t, (0, 0), (.20, 1), (.26, 1), (.32, 0), (1, 0)); a = track(t, (.26, 0), (.42, 1), (.50, 1), (.575, 0)); d = track(t, (.30, 0), (.52, 1), (.74, 1), (.88, 0)); hitk = bump(t, .56, .60, .72); j = wave(t, 0, 7) * bump(t, .57, .62, .80)
    h = .95 * a + .10 * bump(t, .62, .67, .73); y = track(t, (0, 0), (.2, .08), (.28, .05), (.56, -.42), (.80, -.42), (.95, 0), (1, 0)); back = .12 * bump(t, .80, .88, .96); up = h + back
    p = {'hips': move(0, 0, -.07 * c + .37 * d + .07 * hitk + up) * rx(8 * c - 54 * d) * size(1 + .05 * c + .06 * hitk, 1 + .05 * c + .06 * hitk, 1 - .10 * c), 'belly': size(1 + .10 * a + .12 * hitk + .04 * j), 'chest': rx(-6 * c + 12 * d), 'head': rx(-6 * c + 30 * d - 6 * hitk), 'jaw': rx(-4 * c - 24 * a - 14 * hitk), 'sac': size(1 + .2 * a + .4 * hitk),
         'crown': move(0, 0, .10 * bump(t, .50, .60, .70)), 'reeds': rx(14 * a - 22 * hitk), 'charm': rx(60 * d) * move(0, .05 * d, .10 * d), 'eye_l': size(1 + .12 * hitk), 'eye_r': size(1 + .12 * hitk)}
    p = feet(merge(p, lids(1 if .57 < t < .70 else 0)), {'a': (.32 * d, -.50 * d, up + .25 * a), 'l': (.18 * d, .42 * d, up + .10 * a)}, {'a': rx(30 * a), 'l': rx(-50 * a)})
    p['root'] = move(0, y, 0)
    if .56 < t < .90: p['ring'] = size(track(t, (.56, .25), (.70, 1.25), (.90, 1.6)) * (1 - ramp(t, .74, .90)))
    return p
def swallow(t):
    o = track(t, (.04, 0), (.24, 1), (.35, 1), (.405, 0)); w = track(t, (0, 0), (.22, 1), (.27, 1), (.37, 0)); f = track(t, (.25, 0), (.38, 1), (.46, .9), (.60, 0)); g = track(t, (.40, 0), (.52, 1), (.62, .7), (.72, 1), (.80, 0)); fat = track(t, (.44, 0), (.56, 1), (.66, .75), (.74, 1.05), (.80, 1), (.86, .25), (1, 0)); bu = track(t, (.76, 0), (.81, 1), (.88, 1), (.94, 0))
    p = {'hips': move(0, .12 * w - .36 * f, -.02 * w + .07 * f) * rx(8 * w - 14 * f + 7 * g), 'chest': rx(6 * w - 12 * f + 5 * g), 'head': rx(34 * o - 6 * f + 15 * g + 4 * bu), 'jaw': rx(-38 * o - 22 * bu + 3 * wave(t, 0, 10) * bu), 'sac': size(1 + .55 * bump(t, .40, .50, .62) - .1 * o + .25 * bump(t, .62, .70, .78)), 'belly': size(1 + .27 * fat) * move(0, -.03 * fat, 0),
         'charm': rx(22 * fat), 'reeds': rx(-16 * w + 24 * f - 8 * g), 'crown': move(0, 0, .06 * bump(t, .36, .42, .50)), 'burp': move(0, -.40 * bu, .15 * bu) * size(max(1.4 * bu * (1 - ramp(t, .88, .94)), .001))}
    grab = bump(t, .22, .37, .50); pat = track(t, (.52, 0), (.60, 1), (.76, 1), (.84, 0)); s = wave(t, 0, 8)
    return feet(merge(p, lids(1 if .39 < t < .56 or .79 < t < .90 else 0)), {'al': (.20 * w - .30 * grab - .34 * pat, -.40 * grab - .32 * pat - .04 * s * pat, .25 * w + .45 * grab + .42 * pat), 'ar': (.20 * w - .30 * grab, -.40 * grab, .25 * w + .45 * grab)}, {'al': rz(-50 * grab) * rx(30 * w) if t < .5 else ry(35 * pat) * rx(-75 * pat), 'ar': rz(50 * grab) * rx(30 * w)})
def hit(t):
    k = bump(t, 0, .22, 1); j = wave(t, 0, 3) * (1 - t)
    return feet(merge({'hips': move(0, .11 * k, -.04 * k) * rx(8 * k), 'belly': size(1 - .06 * k + .05 * j) * move(.03 * j), 'chest': rx(7 * k) * rz(10 * k), 'head': rx(8 * k) * rz(12 * k), 'jaw': rx(-18 * k), 'sac': size(1 + .3 * k), 'crown': move(0, 0, .07 * k) * rx(12 * k), 'reeds': rx(-16 * k), 'charm': rx(18 * k), 'eye_l': size(1 + .14 * k), 'eye_r': size(1 + .14 * k)}, lids(0, 1 if .1 < t < .6 else 0)))
def death(t):
    sw = bump(t, .02, .26, .40); z = track(t, (.30, 0), (.62, 1), (.70, .92), (.78, 1), (1, 1)); wob = wave(t, 0, 5) * bump(t, .28, .42, .64); l = ramp(t, .55, .85)
    # lets its air out like a balloon and ends as a pancake with its tongue out
    j = -14 * sw - 20 * z
    p = {'hips': size(1 + .04 * sw + .14 * z, 1 + .04 * sw + .14 * z, 1 + .05 * sw - .52 * z) * move(.05 * wob, 0, .03 * sw - .13 * z) * rz(12 * wob), 'belly': size(1 + .30 * sw - .06 * z), 'chest': rx(4 * sw - 8 * z) * rz(9 * wob), 'head': rx(14 * sw - 4 * z) * rz(12 * wob), 'jaw': rx(j), 'sac': size(1 + .5 * sw - .1 * z),
         'eye_l': size(1 + .18 * sw), 'eye_r': size(1 + .18 * sw), 'crown': move(-.34 * l, -.30 * l, .10 * bump(t, .5, .62, .75) - .02 * l) * ry(-34 * l) * rx(-16 * l), 'reeds': rx(12 * sw), 'charm': rx(20 * z) * move(0, -.05 * z, 0), 'snail': move(0, 0, .05 * bump(t, .6, .68, .78))}
    q = lick(.20 * z, -j * .6); q['tongue3'] = q['tongue3'] * rx(-14 * z); q['tongue4'] = q['tongue4'] * rz(26 * z) * rx(-4 * z)
    return feet(merge(p, q, lids(ramp(t, .60, .74))), {'a': (.20 * z, -.22 * z, -.02 * z), 'l': (.16 * z, .14 * z, -.02 * z)}, {'a': rz(0), 'l': rz(0)})
def sleep(t):
    b = wave(t); s = .5 + .5 * b
    return feet(merge({'hips': move(0, 0, -.05 + .01 * b) * size(1.05, 1.05, .88 + .02 * b), 'belly': size(1.0 + .035 * b), 'chest': rx(-7 + 2 * b), 'head': rx(-6 + 2 * b) * ry(5), 'jaw': rx(-4 * s), 'sac': size(1.05 + .50 * s) * move(0, -.05 * s, 0), 'crown': move(0, -.05, -.01) * rx(-10) * ry(6), 'reeds': rx(3 * wave(t, -.15)), 'snail': rz(10 * b)}, lids(1)),
                {'a': (.02, -.10, 0), 'l': (.06, .02, 0)})
def eat(t):
    r = track(t, (0, 0), (.22, 1), (.36, 1), (.46, 0), (1, 0)); o = bump(t, .10, .24, .38); c = wave(t, 0, 5) * bump(t, .40, .60, .82); g = bump(t, .74, .84, .97); j = -26 * o - 4 * abs(c)
    p = {'hips': rx(5 * r + 3 * g), 'chest': rx(4 * r) * rz(-7 * r), 'head': rx(12 * o + 8 * g + 2 * c) * rz(-6 * r) * ry(3 * c), 'jaw': rx(j) * rz(5 * c), 'sac': size(1 + .05 * c + .4 * g), 'belly': size(1 + .05 * g), 'snack': size(track(t, (0, 0), (.08, 1), (.25, 1), (.34, 0)))}
    return feet(merge(p, life(t), look(10 * r, -8 * r), lids(1 if .42 < t < .58 or .76 < t < .9 else 0)), {'al': (-.58 * r, -.16 * r, .78 * r)}, {'al': rx(75 * r)})
def work(t):
    # tamps the floor flat with both fists, the belly follows
    u = track(t, (0, 0), (.38, 1), (.46, 1), (.58, 0), (1, 0)); s = bump(t, .54, .62, .84)
    p = {'hips': move(0, .04 * u - .05 * s, .05 * u + .02 * s) * rx(12 * u - 8 * s), 'chest': rx(9 * u - 7 * s), 'head': rx(-6 * u + 5 * s), 'jaw': rx(-6 * u - 3 * s), 'belly': size(1 + .06 * s) * move(0, 0, .03 * u - .03 * s), 'sac': size(1 + .25 * u), 'reeds': rx(-8 * u + 14 * s), 'crown': move(0, 0, .03 * s), 'charm': rx(-4 * u + 12 * s)}
    return feet(merge(p, lids(1 if .55 < t < .68 else 0)), {'a': (-.38 * max(u, s), -.16 * max(u, s), .85 * u)}, {'a': rx(35 * u)})
def carried(t):
    k = wave(t, 0, 2); q = wave(t, .25, 2)
    p = merge({'hips': size(.95, .95, 1.07) * ry(4 * k), 'belly': move(.02 * k, 0, -.06) * size(1 + .02 * q), 'chest': rx(4) * rz(6 * k), 'head': rx(-4) * rz(10 * wave(t)), 'jaw': rx(-9 + 6 * k), 'sac': size(1.2 + .2 * q), 'eye_l': size(1.08), 'eye_r': size(1.08)}, look(18 * wave(t), -10), life(t, 2))
    p = feet(p, {'al': (.10, .10 + .14 * k, .22 + .14 * q), 'ar': (.10, .10 - .14 * k, .22 - .14 * q), 'll': (-.14, .02 - .18 * k, -.18 - .10 * q), 'lr': (-.14, .02 + .18 * k, -.18 + .10 * q)}, {'a': rx(-20), 'l': rx(-45)})
    p['root'] = move(0, 0, .82) * ry(7 * wave(t)); return p
def cheer(t):
    a, b = .5 + .5 * wave(t, 0, 2), .5 - .5 * wave(t, 0, 2); w = wave(t); c = .5 + .5 * wave(t, .1, 2)
    p = merge({'hips': move(.05 * w, .10, .17) * rx(19) * ry(7 * w), 'chest': rx(5) * ry(-4 * w), 'head': rx(-8 + 6 * c) * ry(9 * w), 'jaw': rx(-22 * c), 'belly': size(1.05 + .04 * wave(t, .1, 4)) * move(.02 * wave(t, 0, 4)), 'sac': size(1.5 - .45 * c), 'crown': move(0, 0, .04 * c), 'reeds': ry(12 * wave(t, -.1)), 'charm': rx(-14) * ry(14 * wave(t, -.1)), 'snail': ry(-14 * w)}, lids(1 if c > .45 else 0))
    # drums on its own belly
    return feet(p, {'al': (-.40 + .28 * a, -.09 - .16 * a, .48 + .22 * a), 'ar': (-.40 + .28 * b, -.09 - .16 * b, .48 + .22 * b)}, {'al': ry(40) * rx(-70 + 25 * a), 'ar': ry(-40) * rx(-70 + 25 * b)})
def spawn(t):
    z = track(t, (0, -1.55), (.10, -1.55), (.22, -1.12), (.48, -1.12), (.64, .22), (.72, 0), (1, 0)); s = bump(t, .69, .76, .90); u = bump(t, .50, .62, .72); sh = wave(t, 0, 8) * bump(t, .78, .87, .98); pud = track(t, (0, .1), (.12, 1), (.80, 1.05), (.96, 0))
    p = merge({'hips': move(0, 0, -.07 * s) * size(1 + .05 * s - .04 * u, 1 + .05 * s - .04 * u, 1 - .09 * s + .06 * u), 'belly': size(1 + .10 * s) * move(.03 * sh), 'chest': rz(6 * sh), 'head': rz(12 * sh) * rx(5 * u), 'jaw': rx(-16 * s), 'sac': size(1 + .5 * s), 'reeds': rx(12 * s) * ry(16 * sh), 'crown': move(0, 0, .06 * s), 'charm': ry(18 * sh)},
              look(track(t, (.24, 0), (.29, 32), (.35, 32), (.41, -32), (.46, -32), (.52, 0))), lids(1 if t < .19 or .32 < t < .34 or .78 < t < .9 else 0))
    p = feet(p, {'a': (.05 * u, 0, .20 * u), 'l': (0, .05 * u, -.12 * u)}, {'a': rx(20 * u), 'l': rx(-40 * u)}); p['root'] = move(0, 0, z); p['puddle'] = move(0, 0, -z) * size(max(pud, .001)); return p

m.clip('idle', 3.2, idle); m.clip('walk', 1.1, walk, speed=.40 / (.6 * 1.1)); m.clip('run', .78, run, speed=.72 / (.40 * .78))
m.clip('attack_a', 1.3, lash); m.clip('attack_b', 1.8, flop); m.clip('special', 2.6, swallow)
m.clip('hit', .5, hit); m.clip('death', 1.9, death); m.clip('sleep', 3.6, sleep); m.clip('eat', 2.0, eat)
m.clip('work', 1.3, work); m.clip('carried', 1.3, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 2.2, spawn)
m.attack('attack_a', 'Tongue lash', 'melee', .55, 3.0, '#e8607e', effect='pull', bone='tongue5', at=(0, -.60, .955), about='The tongue shoots out, sticks and drags the hero close.')
m.attack('attack_b', 'Belly flop', 'area', 1.04, 1.0, '#d8f08a', radius=2.2, effect='stun', bone='ring', at=(0, -.35, .03), about='Jumps and lands flat on its belly.')
m.attack('special', 'Swallow', 'melee', .99, 1.6, '#a6d84a', damage='poison', effect='drain', bone='jaw', at=(0, -.65, .95), about='Takes one hero whole, digests, and burps.')
m.done()
