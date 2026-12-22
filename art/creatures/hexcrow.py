"""Hexcrow: the caster. A tall crow-headed sorcerer who steals shiny things: ragged feather cloak, wine-red robe, crooked staff
with a caged green light, a stolen monocle and a chain of keys that are not his."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

DARK, FEATH, TIP, MANTLE, PALE = '#352c55', '#4a3d78', '#7462ad', '#5b4b94', '#a596cf'
ROBE, TRIM, BEAK, LEG, WOOD, GOLD, HEX = '#8a2f42', '#d58b3c', '#e6ad42', '#d1913c', '#7d5636', '#f0c04a', '#8dff4e'
m = Model('hexcrow', 'Hexcrow', height=2.1, side='dungeon', about='Curses from a distance and hoards everything that glitters.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .06, .95), (0, .05, 1.1), 'root')
m.bone('spine', (0, .05, 1.12), (0, .02, 1.34), 'hips')
m.bone('chest', (0, .02, 1.34), (0, -.06, 1.58), 'spine')
m.bone('neck', (0, -.06, 1.58), (0, -.14, 1.76), 'chest')
m.bone('head', (0, -.14, 1.76), (0, -.20, 2.0), 'neck')
m.bone('jaw', (0, -.29, 1.79), (0, -.54, 1.72), 'head')
m.bone('crest', (0, -.08, 1.98), (0, .14, 2.12), 'head')
m.bone('lids', (0, -.29, 1.92), (0, -.29, 1.99), 'head', hidden=True)
m.bones_lr('arm', (.24, .0, 1.50), (.40, .02, 1.22), 'chest')
m.bones_lr('fore', (.40, .02, 1.22), (.42, -.22, 1.08), 'arm')
m.bones_lr('hand', (.42, -.22, 1.08), (.43, -.34, 1.05), 'fore')
m.bones_lr('leg', (.13, .04, .92), (.15, .16, .47), 'hips')
m.bones_lr('shin', (.15, .16, .47), (.16, .0, .07), 'leg')
m.bones_lr('foot', (.16, .0, .07), (.16, -.2, .03), 'shin')
for n, x in (('c', 0), ('l', .24), ('r', -.24)):
    y = .24 if n == 'c' else .10
    m.bone(f'cloak_{n}1', (x, y, 1.48), (x * 1.3, y + .08, .95), 'chest')
    m.bone(f'cloak_{n}2', (x * 1.3, y + .08, .95), (x * 1.6, y + .16, .40), f'cloak_{n}1')
m.bone('staff', (-.44, -.30, 1.06), (-.44, -.30, 1.5), 'hand_r')
m.bone('charm', (-.44, -.66, 2.10), (-.44, -.66, 1.85), 'staff')
m.bone('orb', (.43, -.40, 1.10), (.43, -.40, 1.25), 'hand_l', hidden=True)
m.bone('snack', (.43, -.36, 1.10), (.43, -.36, 1.2), 'hand_l', hidden=True)
m.bone('trail', (-.26, -.5, 1.25), (-.26, -.9, 1.25), 'root', hidden=True)
m.bone('fan', (0, -.35, 1.05), (0, -.9, 1.05), 'root', hidden=True)
m.bone('swirl', (0, 0, .9), (0, 0, 1.2), 'root', hidden=True)


# ---- shapes of our own: feathers and cloth shells
def feather(base, tip, width, out, color, w, top=None, fat=.03, **kw):
    a, b, o = Vector(base), Vector(tip), Vector(out).normalized(); d = b - a; s = d.cross(o).normalized() * width / 2; o = s.cross(d).normalized() * fat
    if o.dot(Vector(out)) < 0: o = -o
    c = a + d * .58; v = [a - s * .35, a + s * .35, c + s, c - s, c + o, b]
    f = [[0, 1, 4], [1, 2, 4], [2, 5, 4], [5, 3, 4], [3, 0, 4], [1, 0, 3, 5, 2]]; mid = a + d * .5
    f = [q if (v[q[1]] - v[q[0]]).cross(v[q[2]] - v[q[0]]).dot((v[q[0]] + v[q[1]] + v[q[2]]) / 3 - mid) > 0 else q[::-1] for q in f]
    m.raw(v, f, [w(p) for p in v] if callable(w) else w, color, color2=top, shade=.05, **kw)
def surf(prof, a, z, inset=0):
    """prof: (z, half width, half depth, centre y) from low to high; angle 0 is the back, + is the left side."""
    lo, hi = prof[0], prof[-1]
    for p, q in zip(prof, prof[1:]):
        if p[0] <= z <= q[0]: lo, hi = p, q; break
    k = clamp((z - lo[0]) / max(hi[0] - lo[0], 1e-6)); _, rx_, ry_, cy = (lerp(i, j, k) for i, j in zip(lo, hi))
    return Vector(((rx_ - inset) * sin(a), cy + (ry_ - inset) * cos(a), z))
def shell(prof, a0, a1, na, zs, w, color, lining, top=None, thick=.03, jag=0.0):
    a0, a1 = math.radians(a0), math.radians(a1); out, inn, ww = [], [], []
    for i, z in enumerate(zs):
        for j in range(na + 1):
            a = lerp(a0, a1, j / na); p = surf(prof, a, z); edge = i == 0 or j in (0, na); q = p if edge else surf(prof, a, z, thick)
            if i == 0 and j % 2: p = p + Vector((0, 0, jag)); q = p
            out.append(p); inn.append(q); ww.append(w(p))
    n = na + 1; f = [[i * n + j + 1, i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1] for i in range(len(zs) - 1) for j in range(na)]
    m.raw(out, f, ww, color, color2=top); m.raw(inn, [q[::-1] for q in f], ww, lining)
def cloak_w(p):
    k1, k2 = ramp(-p.z, -1.52, -1.34), ramp(-p.z, -1.08, -.80); u = clamp(p.x / .34, -1, 1); s = 'l' if u > 0 else 'r'; u = abs(u); w = {}
    for b, x in (('chest', 1 - k1), ('cloak_c1', k1 * (1 - k2) * (1 - u)), (f'cloak_{s}1', k1 * (1 - k2) * u), ('cloak_c2', k1 * k2 * (1 - u)), (f'cloak_{s}2', k1 * k2 * u)):
        if x > .001: w[b] = x
    return w
def mantle_w(p):
    k = .55 * ramp(abs(p.x), .16, .36) * ramp(-p.z, -1.62, -1.40); return {'chest': 1 - k, 'arm_l' if p.x > 0 else 'arm_r': k} if k > .01 else {'chest': 1}
def skirt_w(p):
    k = .62 * ramp(-p.z, -1.0, -.55); s = clamp(.5 + p.x / .24); return {'hips': 1 - k, 'leg_l': k * s, 'leg_r': k * (1 - s)}
def cone(bone, a, b, r, color, seg=4, **kw): m.tube([a, b], [r, r * .05], color, bone, seg=seg, **kw)       # a cheap spike
def ring(bone, c, r, th, color, seg=8, rot=None, **kw):
    q = rot.q if rot else Quaternion(); m.tube([Vector(c) + q @ Vector((r * cos(2 * pi * i / seg), 0, r * sin(2 * pi * i / seg))) for i in range(seg + 1)], th, color, bone, seg=3, cap=False, **kw)

# ---- robe
m.tube([(0, .06, .92), (0, .06, 1.06), (0, .05, 1.16), (0, .02, 1.36), (0, -.03, 1.52), (0, -.08, 1.62)], [.20, .185, .175, .215, .19, .12], ROBE, ['hips', 'spine', 'chest'], seg=10)
SK = [(.42, .31, .29, .04), (.7, .27, .25, .05), (1.08, .19, .18, .06)]
shell(SK, -180, 180, 16, [.44, .72, 1.08], skirt_w, '#6e2438', '#43182a', top=ROBE, jag=.10)
shell([(z, a + .035, b + .035, c) for z, a, b, c in SK], 157.5, 202.5, 2, [.52, .72, 1.08], skirt_w, TRIM, TRIM, jag=-.12)            # front cloth
m.ball('hips', (0, -.238, .86), (.05, .02, .07), HEX, seg=6, rings=5, glow=1.6)                                                      # the eye on it
m.ball('hips', (0, -.256, .86), (.014, .012, .055), '#1c1326', seg=4, rings=4)
m.tube([(0, .24, 1.09), (.17, .13, 1.08), (.2, -.03, 1.07), (.1, -.15, 1.06), (-.1, -.15, 1.06), (-.2, -.03, 1.07), (-.17, .13, 1.08), (0, .24, 1.09)], [(.035, .045)] * 8, '#d9b45c', 'hips', seg=5)
m.box('hips', (.215, -.05, .98), (.12, .13, .15), '#8a5a34', rot=rz(20)); m.ball('hips', (.22, -.06, 1.06), (.05, .05, .03), GOLD, seg=7, rings=4, metal=True)   # loot pouch
m.tube([(-.17, -.16, 1.14), (-.19, -.18, .93)], .013, '#dfe4ee', 'hips', seg=5, metal=True); m.ball('hips', (-.165, -.16, 1.19), (.035, .015, .055), '#dfe4ee', seg=7, rings=5, metal=True)   # a spoon
# ---- cloak
CL = [(.36, .50, .43, .12), (.8, .42, .35, .09), (1.2, .35, .27, .05), (1.52, .25, .19, .02)]
shell(CL, -98, 98, 12, [.42, .74, 1.12, 1.5], cloak_w, FEATH, '#6b2740', top=DARK, jag=.08)
for r, (z, n, ln, wd) in enumerate(((.60, 12, .30, .19), (.82, 11, .30, .18), (1.04, 10, .29, .17), (1.26, 9, .28, .16))):
    for i in range(n):
        a = math.radians(-94 + 188 * (i + .5 * (r % 2)) / (n - .5)); j = m.rng.uniform(-.05, .05)
        b = surf(CL, a, z, -.015); e = surf(CL, a + j * .8, max(z - ln - j, .36), -.05); e.z = z - ln - j
        c = (TIP, MANTLE, FEATH, PALE)[(i * 5 + r * 3) % 7 % 4] if (i + r) % 6 else PALE
        feather(b, e, wd, (sin(a), cos(a), .15), c, cloak_w, top=FEATH)
# ---- mantle: two rows of ruffled feathers about the shoulders
MA = [(1.32, .37, .27, .03), (1.5, .30, .225, .01), (1.68, .14, .13, -.07)]
shell(MA, -142, 142, 14, [1.36, 1.5, 1.68], mantle_w, MANTLE, DARK, jag=.05)
for r, (z, n, ln, wd, fl) in enumerate(((1.47, 15, .27, .17, .13), (1.61, 12, .22, .15, .10))):
    for i in range(n):
        a = math.radians(-146 + 292 * i / (n - 1)); j = m.rng.uniform(-.03, .04); b = surf(MA, a, z, -.01); e = b + Vector((sin(a) * fl, cos(a) * fl, -ln + j))
        feather(b, e, wd, (sin(a), cos(a), .5), (TIP, PALE, MANTLE)[(i * 2 + r) % 3], mantle_w, top=MANTLE, fat=.04)
m.tube([(.17, -.15, 1.56), (.08, -.235, 1.42), (0, -.25, 1.37), (-.08, -.235, 1.42), (-.17, -.15, 1.56)], .013, GOLD, 'chest', seg=5, metal=True)     # chain of keys
for x, ln in ((-.075, .13), (0, .17), (.08, .11)):
    z = 1.36 + abs(x) * .6; ring('chest', (x, -.262, z - .035), .03, .011, GOLD, seg=7, metal=True)
    m.tube([(x, -.262, z - .06), (x, -.265, z - .06 - ln)], .012, GOLD, 'chest', seg=4, metal=True); m.tube([(x, -.265, z - .045 - ln), (x + .05, -.265, z - .045 - ln)], .017, GOLD, 'chest', seg=4, metal=True)
# ---- head
m.tube([(0, -.02, 1.56), (0, -.09, 1.68), (0, -.15, 1.80)], [.125, .105, .12], DARK, ['chest', 'neck', 'head'], seg=9)
m.ball('head', (0, -.19, 1.88), (.175, .215, .17), FEATH, seg=12, rings=7, color2=MANTLE)
m.tube([(0, -.32, 1.875), (0, -.44, 1.87), (0, -.58, 1.81), (0, -.68, 1.71), (0, -.70, 1.63)], [(.105, .085), (.085, .075), (.055, .055), (.028, .032), (.004, .004)], '#c37f2c', 'head', seg=8, color2=BEAK)
m.tube([(0, -.29, 1.795), (0, -.44, 1.775), (0, -.57, 1.715)], [(.08, .035), (.058, .03), (.008, .008)], '#b8732a', 'jaw', seg=7)
m.ball('jaw', (0, -.36, 1.80), (.045, .10, .012), '#c44a55', seg=6, rings=4)
m.ball('head', (.05, -.44, 1.905), (.012, .025, .010), '#4a2a18', seg=5, rings=3, mirror=True)                       # nostrils
m.ball('head', (.125, -.29, 1.92), (.066, .062, .068), '#241b3a', seg=8, rings=5, mirror=True)
m.ball('head', (.142, -.318, 1.922), (.052, .05, .055), HEX, seg=8, rings=5, glow=2.4, mirror=True)
m.ball('head', (.168, -.358, 1.925), (.017, .017, .030), '#16101f', seg=6, rings=4, mirror=True)
m.ball('lids', (.144, -.322, 1.922), (.066, .062, .066), MANTLE, seg=7, rings=4, mirror=True)
for k in (1, -1):                                                                                              # brows, one higher: it judges you
    z = .025 if k > 0 else 0
    feather((k * .05, -.385, 1.955 + z), (k * .25, -.20, 2.075 + z * 2), .085, (k * .4, -.6, .8), PALE, 'head', fat=.035)
    feather((k * .13, -.22, 1.82), (k * .25, -.03, 1.72), .11, (k, 0, .1), TIP, 'head', top=MANTLE); feather((k * .10, -.26, 1.79), (k * .17, -.13, 1.62), .10, (k, -.3, 0), MANTLE, 'head')
ring('head', (.158, -.345, 1.922), .072, .012, GOLD, seg=10, rot=rz(28), metal=True)                                # the stolen monocle
m.tube([(.21, -.31, 1.88), (.25, -.24, 1.74), (.20, -.17, 1.58)], .008, GOLD, ['head', 'chest'], seg=4, metal=True)
for i, (x, y, z, c) in enumerate(((0, .20, 2.27, PALE), (.08, .24, 2.18, TIP), (-.08, .23, 2.20, MANTLE), (.13, .22, 2.05, MANTLE), (-.14, .24, 2.06, TIP), (0, .30, 2.10, FEATH), (.02, .02, 2.24, MANTLE))):
    feather((x * .5, -.12 + .02 * i, 2.0), (x * 1.25, y, z), .10, (x * 2, -.5, .8), DARK, 'crest', top=c)
# ---- arms: sleeves that are nearly wings
m.tube([(.20, .0, 1.53), (.30, .01, 1.40), (.40, .02, 1.22), (.41, -.08, 1.15), (.42, -.19, 1.095)], [.085, .08, .07, .075, .085], ROBE, ['arm_l', 'fore_l'], seg=7, mirror=True)
m.tube([(.42, -.17, 1.105), (.42, -.215, 1.08)], [.095, .092], TRIM, 'fore_l', seg=8, mirror=True)
for i in range(4):
    k = i / 3; b = Vector((.24, .02, 1.48)).lerp(Vector((.40, .04, 1.24)), k)
    feather(b, b + Vector((.08, .24 + .07 * k, -.22 - .06 * k)), .15, (1, .2, .3), (TIP, MANTLE)[i % 2], 'arm_l', top=FEATH, mirror=True)
for i in range(5):
    k = i / 4; b = Vector((.41, .01, 1.20)).lerp(Vector((.425, -.17, 1.09)), k)
    feather(b, b + Vector((.06, .17 - .07 * k, -.42 + .10 * k)), .13, (1, 0, .1), (PALE, TIP, MANTLE)[i % 3], 'fore_l', top=FEATH, mirror=True)
m.ball('hand_l', (.425, -.27, 1.07), (.058, .07, .05), LEG, seg=7, rings=5, mirror=True)
for i, x in enumerate((.385, .43, .475)):
    m.tube([(x, -.30, 1.085), (x + (i - 1) * .012, -.39, 1.10), (x + (i - 1) * .02, -.44, 1.05)], [.021, .017, .013], LEG, 'hand_l', seg=4)
    cone('hand_l', (x + (i - 1) * .02, -.435, 1.06), (x + (i - 1) * .022, -.485, .985), .016, '#33263c')
    z = 1.105 - i * .045; m.tube([(-.38, -.30, z), (-.40, -.37, z), (-.47, -.365, z), (-.50, -.31, z)], [.021, .02, .018, .012], LEG, 'hand_r', seg=4)
m.tube([(.375, -.25, 1.07), (.33, -.32, 1.10), (.34, -.38, 1.07)], [.02, .017, .008], LEG, 'hand_l', seg=5)
# ---- legs and claws
m.tube([(.12, .04, .92), (.145, .11, .68), (.15, .16, .47), (.155, .08, .27), (.16, .01, .09)], [.095, .075, .042, .034, .04], '#b87a34', ['leg_l', 'shin_l'], seg=7, color2=LEG, mirror=True)
m.ball('leg_l', (.14, .09, .76), (.10, .11, .15), DARK, seg=7, rings=5, mirror=True)                                 # feather breeches
for x, y in ((.07, -.22), (.17, -.28), (.27, -.20)):
    m.tube([(.16, .0, .062), (x, y, .028)], [.038, .024], LEG, 'foot_l', seg=5, mirror=True); cone('foot_l', (x, y + .01, .035), (x + (x - .17) * .25, y - .08, .008), .021, '#33263c', mirror=True)
m.tube([(.16, .02, .06), (.16, .15, .022)], [.03, .012], LEG, 'foot_l', seg=5, mirror=True)
ring('foot_l', (.17, -.17, .05), .035, .011, GOLD, seg=7, metal=True)                                            # a toe ring
# ---- staff
S = lambda *p: [(-.44 + x, -.30 + y, z) for x, y, z in p]
m.tube(S((0, 0, 0), (.03, .015, .36), (-.025, .0, .74), (0, 0, 1.06), (.025, .02, 1.42), (-.03, .03, 1.76), (.01, .02, 2.02), (0, -.06, 2.20), (0, -.20, 2.30), (0, -.33, 2.27), (0, -.41, 2.16), (0, -.43, 2.02)),
       [.022, .027, .031, .027, .031, .036, .042, .042, .04, .036, .026, .004], '#5e3f2b', 'staff', seg=6, color2='#96693f')
m.spike('staff', S((0, .03, 1.99))[0], S((.03, .15, 2.13))[0], .026, WOOD, seg=5); m.spike('staff', S((-.02, .0, 1.70))[0], S((-.12, -.02, 1.80))[0], .02, WOOD, seg=5)
m.tube(S((.0, -.02, 1.88), (-.0, .0, 1.80)), [.054, .05], '#b8433a', 'staff', seg=6)
feather(S((-.02, .03, 1.85))[0], S((-.10, .08, 1.52))[0], .08, (-1, 0, 0), '#e0584a', 'staff', top='#8a2f42'); feather(S((.02, .03, 1.84))[0], S((.09, .10, 1.60))[0], .07, (1, 0, 0), PALE, 'staff')
C = (-.44, -.60, 0); m.tube([(C[0], C[1], 2.24), (C[0], C[1], 2.02)], .008, GOLD, 'charm', seg=4, metal=True)                 # caged light
m.ball('charm', (C[0], C[1], 1.90), (.062, .062, .085), HEX, seg=7, rings=6, glow=3.5)
for i in range(4):
    a = 2 * pi * i / 4 + .4; q = lambda r, z: (C[0] + r * cos(a), C[1] + r * sin(a), z); m.tube([q(.02, 2.03), q(.088, 1.97), q(.088, 1.84), q(.02, 1.78)], .011, '#3a3046', 'charm', seg=3, metal=True)
m.spike('charm', (C[0], C[1], 1.79), (C[0], C[1], 1.70), .026, '#3a3046', metal=True); m.lathe('charm', (C[0], C[1], 2.0), [(.07, 0), (.05, .03), (.012, .06)], '#3a3046', seg=7, metal=True)
# ---- effect props
m.ball('orb', (.43, -.40, 1.10), .10, HEX, seg=8, rings=6, glow=5)
for i in range(6):
    a = 2 * pi * i / 6; cone('orb', (.43 + .09 * cos(a), -.40, 1.10 + .09 * sin(a)), (.43 + .21 * cos(a + .5), -.40, 1.10 + .21 * sin(a + .5)), .028, '#c86bff', seg=4, glow=3)
m.ball('snack', (.43, -.38, 1.14), (.04, .06, .035), '#d9482f', seg=7, rings=5)
for y in (-.41, -.38, -.35): m.tube([(.36, y, 1.10), (.43, y, 1.15), (.50, y, 1.10)], .007, '#2a1a20', 'snack', seg=4)
m.tube([(-.26, -.5 - 1.15 * cos(a), 1.25 + 1.15 * sin(a)) for a in (1.7, 1.4, 1.05, .7, .35, .0)], [(.012, .01), (.02, .06), (.025, .10), (.025, .12), (.02, .10), (.012, .02)], HEX, 'trail', seg=5, glow=3)
for i in range(11):
    a = math.radians(-52 + 104 * i / 10); d = Vector((sin(a), -cos(a), 0)); up = .10 * (i % 2); z = Vector((0, 0, 1.02 + up))
    feather(d * .55 + z, d * (1.30 + .12 * (i % 2)) + z, .15, (0, 0, 1), '#c86bff' if i % 2 else HEX, 'fan', glow=2.5)
for i in range(12):
    a = i * 2.4; r = .5 + .08 * (i % 3); z = .3 + i * .13; p = Vector((r * cos(a), r * sin(a), z)); feather(p, p + Vector((-.24 * sin(a), .24 * cos(a), .08)), .10, (cos(a), sin(a), .4), (TIP, PALE, MANTLE)[i % 3], 'swirl', top=FEATH)

# ---------- motion ----------
L0, R0, FOOT = Vector((.42, -.22, 1.08)), Vector((-.42, -.22, 1.08)), Vector((-.44, -.30, 0))
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(0, 1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(0, 1, 0))]
def turn(e): return rx(e[0]) * ry(e[1]) * rz(e[2])
def fin(p, L=(0, 0, 0), LR=(0, 0, 0), R=None, RR=(0, 0, 0), base=(0, 0, 0), yaw=0, feet=True, fl=(0, 0, 0), fr=(0, 0, 0), eb=None):
    """Hands and feet after the body: offsets from their rest places. R None: the staff stands with its foot at `base`."""
    Y = rz(yaw); q = Y.q
    if feet:
        for g, o in zip(LEGS, (fl, fr)): m.reach(p, g['u'], g['l'], q @ (m.bones[g['l']][1] + Vector(o)), q @ Vector(g['bend']), last=g['f'], last_pose=Y * rx(-90 * o[2] if o[2] > .02 else 0))
    m.reach(p, 'arm_l', 'fore_l', q @ (L0 + Vector(L)), q @ Vector(eb or (.7, 1, -.4)), last='hand_l', last_pose=Y * turn(LR))
    t = turn(RR); r = FOOT + Vector(base) - t.q @ (FOOT - R0) if R is None else R0 + Vector(R)
    m.reach(p, 'arm_r', 'fore_r', q @ r, q @ Vector((-.7, 1, -.4)), last='hand_r', last_pose=Y * t)
    return p
def cl(back=0, spread=0, flap=0, t=0, n=1, z=1):
    o = {}
    for s, k in (('c', 0), ('l', -1), ('r', 1)):
        o[f'cloak_{s}1'] = rx(-back - .4 * flap * wave(t, .05, n)) * ry(k * spread) * size(1, 1, z); o[f'cloak_{s}2'] = rx(-.7 * back - flap * wave(t, -.12 - .06 * k, n)) * ry(k * spread * .6)
    return o
def J(*k): return lambda t: track(t, *k)
def lids(k): return {'lids': size(1, 1, k)} if k > .05 else {}

def idle(t):
    b = wave(t); y, r = track(t, (0, (0, 0)), (.16, (0, 0)), (.19, (24, 13)), (.42, (24, 13)), (.45, (-20, -10)), (.68, (-20, -10)), (.71, (4, 17)), (.88, (4, 17)), (.92, (0, 0)), (1, (0, 0)))
    p = {'hips': move(0, 0, -.015 + .012 * b), 'spine': rx(1.5 * b), 'chest': rx(1.5 * wave(t, -.1)), 'neck': rz(y * .3), 'head': rz(y * .7) * ry(r) * rx(-3 * b), 'crest': rx(5 * wave(t, .3)), 'charm': rx(6 * wave(t, .1)) * ry(5 * wave(t, .3))}
    return fin(merge(p, cl(1, 2 + 1.5 * b, 2.5, t), lids(bump(t, .415, .44, .47) + bump(t, .68, .705, .73))), L=(.03 * wave(t, .2), .03 * b, .06 + .025 * b), LR=(12 + 8 * wave(t, .1, 2), 0, 0))
def walk(t):
    p = {'hips': move(0, 0, -.07 + .022 * wave(t, .1, 2)) * rx(-5) * ry(3 * wave(t)) * rz(6 * wave(t, .25)), 'spine': rx(-4), 'chest': rz(-9 * wave(t, .25)),
         'neck': rx(-9 + 13 * wave(t, .15, 2)) * move(0, -.02 + .035 * wave(t, .4, 2), 0), 'head': rx(16 - 13 * wave(t, .15, 2)), 'crest': rx(9 * wave(t, 0, 2)), 'charm': rx(18 * wave(t, .1)), 'jaw': rx(-3)}
    y = lerp(-.29, .29, t / .6) if t < .6 else lerp(.29, -.29, smooth((t - .6) / .4)); lift = .13 * sin(pi * (t - .6) / .4) if t > .6 else 0
    p = merge(p, cl(9, 3, 7, t, 2)); fin(p, L=(.06, .02 + .16 * wave(t, .25), .06), LR=(10, 0, 0), RR=(-math.degrees(math.atan(.62 * y / 1.06)), 0, 0), base=(-.02, y - .05, lift), feet=False)
    return m.step(p, t, LEGS, .62, .17, .6)
def run(t):
    p = {'hips': move(0, 0, -.12 + .035 * wave(t, .05, 2)) * rx(-15) * ry(4 * wave(t)) * rz(8 * wave(t, .25)), 'spine': rx(-10), 'chest': rz(-12 * wave(t, .25)), 'neck': rx(6 + 7 * wave(t, .1, 2)), 'head': rx(14 - 7 * wave(t, .1, 2)),
         'jaw': rx(-12), 'crest': rx(18 + 8 * wave(t, 0, 2)), 'charm': rx(-30 + 14 * wave(t, .2, 2))}
    p = fin(merge(p, cl(13, 6, 11, t, 2)), L=(.24, .20 + .07 * wave(t, .25), .16 + .10 * wave(t, 0, 2)), LR=(-30, 0, 20), R=(-.05, -.04 - .10 * wave(t, .25), .12), RR=(-66 + 5 * wave(t, .1, 2), 0, 6), feet=False)
    return m.step(p, t, LEGS, .78, .24, .4)
def peck(t):
    """Two hard pecks from above with the crook of the staff."""
    k = track(t, (0, 0), (.28, -1), (.40, 1), (.49, .35), (.58, 1.12), (.72, .95), (1, 0)); w, s = max(-k, 0), max(k, 0); on = ramp(t, 0, .2) * (1 - ramp(t, .76, 1))
    p = {'hips': move(0, .09 * w - .22 * s, -.03 * w - .11 * s), 'spine': rx(12 * w - 16 * s), 'chest': rx(8 * w - 9 * s) * rz(-22 * w + 20 * s), 'neck': rx(6 * w - 8 * s), 'head': rx(10 * w + 14 * s) * rz(16 * w - 14 * s),
         'jaw': rx(-24 * s), 'crest': rx(-14 * w + 26 * s), 'charm': rx(-30 * w + 50 * s)}
    fx = bump(t, .33, .42, .50) + bump(t, .51, .60, .70)
    if fx > .02: p['trail'] = size(.6 + .4 * fx) * rx(-22 * ramp(t, .45, .52))
    r = track(t, (0, (0, 0, 0)), (.28, (.08, .06, .60)), (.40, (.16, -.40, .30)), (.49, (.15, -.24, .46)), (.58, (.16, -.46, .20)), (.72, (.16, -.42, .20)), (1, (0, 0, 0)))
    a = track(t, (0, 0), (.28, 34), (.40, -76), (.49, -44), (.58, -92), (.72, -86), (1, 0))
    return fin(merge(p, cl(6 * w - 5 * s, 8 * on, 4, t, 2)), L=(.20 * on, .22 * s, .06 + .24 * on), LR=(12 - 20 * on, 0, 25 * on), R=r, RR=(a, 0, 0))
def bolt(t):
    """Gathers a curse in the free claw, coils up and throws it with the open hand."""
    k = track(t, (0, 0), (.44, -1), (.57, 1), (.72, .85), (1, 0)); w, s = max(-k, 0), max(k, 0); sp = 360 * t * 3
    p = {'hips': move(-.03 * w, .07 * w - .15 * s, -.07 * w - .06 * s) * rz(8 * w - 10 * s), 'spine': rx(8 * w - 9 * s) * rz(9 * w - 10 * s), 'chest': rz(20 * w - 24 * s) * rx(-3 * s), 'neck': rz(-14 * w + 14 * s), 'head': rz(-20 * w + 20 * s) * rx(-10 * w + 8 * s) * ry(12 * w),
         'jaw': rx(-9 * w * (1 + wave(t, 0, 5)) - 26 * bump(t, .5, .6, .9)), 'crest': rx(16 * s - 12 * w), 'charm': size(1 + .5 * w) * ry(14 * wave(t, 0, 3) * w)}
    if .1 < t < .585: p['orb'] = size((.25 + 1.0 * ramp(t, .1, .44)) * (1 + .12 * wave(t, 0, 7))) * ry(sp)
    l = track(t, (0, (0, 0, .06)), (.22, (-.10, -.20, .22)), (.44, (.10, .16, .46)), (.57, (-.16, -.46, .38)), (.72, (-.14, -.42, .36)), (1, (0, 0, .06)))
    return fin(merge(p, cl(4 * w + 26 * bump(t, .5, .68, 1), 12 * w, 4, t, 2)), L=l, LR=(track(t, (0, 12), (.44, 75), (.57, 40), (.72, 48), (1, 12)), 0, 0))
def fan(t):
    """Wraps up in the cloak, spins off the floor and throws the feathers out of both wings."""
    w, y = bump(t, .02, .22, .46), 360 * smooth((t - .22) / .30); o = track(t, (0, 0), (.36, 0), (.52, 1), (.74, .92), (1, 0)); h = .26 * bump(t, .24, .38, .53)
    p = {'hips': move(0, 0, -.22 * w + h - .13 * bump(t, .48, .58, .95)) * rz(y), 'spine': rx(-14 * w + 10 * o), 'chest': rx(-10 * w + 10 * o), 'neck': rx(-8 * w), 'head': rx(-10 * w + 2 * o), 'jaw': rx(-30 * o), 'crest': rx(26 * o - 10 * w), 'charm': ry(-40 * bump(t, .25, .45, .8))}
    if .46 < t < .80: p['fan'] = size(lerp(.35, 1.25, ramp(t, .46, .62)) * (1 - ramp(t, .70, .80)) + .001) * move(0, -.9 * ramp(t, .5, .8), 0)
    l = lerp(Vector((0, 0, .06)), Vector((-.40, -.08, .20)), w).lerp(Vector((.32, -.06, .56)), o); r = lerp(Vector((0, 0, 0)), Vector((.14, -.06, .16)), w).lerp(Vector((-.28, -.06, .42)), o)
    return fin(merge(p, cl(-4 * w + 12 * o, -4 * w + 34 * bump(t, .25, .5, 1), 6 * o, t, 3)), L=l, LR=(12, -35 * o, 40 * o), R=r, RR=(0, -34 * o, 0), yaw=y, fl=(.05 * o, 0, h), fr=(-.05 * o, 0, h))
def hit(t):
    k = bump(t, 0, .22, 1); p = {'hips': move(.03 * k, .10 * k, -.06 * k), 'spine': rx(12 * k) * rz(14 * k), 'chest': rx(12 * k), 'neck': rx(12 * k), 'head': rx(14 * k) * ry(18 * k), 'jaw': rx(-32 * k), 'crest': rx(-40 * k), 'charm': rx(30 * k)}
    if k > .1: p['swirl'] = size(.4 + .55 * t) * rz(60 * t) * move(0, 0, .45) if t < .8 else size(.05)
    return fin(merge(p, cl(-10 * k, 16 * k), lids(bump(t, 0, .2, .6))), L=(.16 * k, -.10 * k, .06 + .34 * k), LR=(12 + 30 * k, 0, 0), RR=(10 * k, 0, 0))
def death(t):
    f = track(t, (0, 0), (.16, -7), (.30, 6), (.52, 87), (.60, 80), (.68, 87), (1, 87)); k = ramp(t, .26, .52); g = bump(t, 0, .22, .6); c = ramp(t, .55, .80); tw = 12 * wave(t, 0, 9) * bump(t, .58, .72, .9)
    p = {'hips': move(0, 0, -.12 * g), 'spine': rx(6 * g + 3 * k), 'chest': rx(6 * g), 'neck': rx(-6 * k) * rz(16 * c), 'head': rz(34 * c) * rx(20 * g - 4 * k), 'jaw': rx(-30 * g - 16 * k), 'crest': rx(30 * k), 'charm': rx(-60 * k)}
    p = merge(p, cl(-11 * k, 14 * k)); fin(p, L=(.26 * g + .22 * k, .08 * k - .1 * g, .06 + .45 * g + .22 * k), LR=(12 + 60 * k, 0, 0), R=(-.06 * g - .16 * k, .48 * k, .1 * g), RR=(10 * g, -4 * k, 0), feet=t < .30)
    if t >= .30:
        stand = fin({'hips': p['hips']}); lie = {'leg_l': rx(72 + tw), 'shin_l': rx(-55), 'foot_l': rx(-60), 'leg_r': rx(52 - tw - 22 * ramp(t, .86, .94)), 'shin_r': rx(-30), 'foot_r': rx(-60)}
        p.update(blend({b: stand[b] for b in lie}, lie, ramp(t, .30, .56)))
    p['root'] = rx(f) * move(0, -.95 * k, .35 * k)
    if .5 < t < .97: p['swirl'] = size(1.0 * ramp(t, .5, .6)) * rx(-f) * rz(200 * t) * move(0, .7, 0) * size(1 - ramp(t, .86, .97) + .001)
    return merge(p, lids(ramp(t, .84, .92)))
def sleep(t):
    b = wave(t); p = {'hips': move(0, .04, -.41 + .01 * b) * rx(4), 'spine': rx(-9 + 1.5 * b), 'chest': rx(-6 + b), 'neck': rz(46) * rx(-8), 'head': rz(62) * rx(-26 + 2 * b), 'crest': rx(-10), 'charm': rx(3 * b)}
    return fin(merge(p, cl(2, 6 + b, 0, t, 1, .80), lids(1)), L=(-.24, .02, -.30), LR=(0, 0, -40), RR=(4, 0, 0), base=(.02, -.03, 0))
def eat(t):
    a = track(t, (0, 0), (.22, 1), (.30, .7), (.40, 1.05), (.50, .8), (.60, 0), (1, 0)); g = bump(t, .52, .68, .95); up = ramp(t, 0, .18) * (1 - ramp(t, .78, 1))
    p = {'hips': move(0, 0, -.03), 'spine': rx(-5 * a), 'neck': rx(-14 * a + 14 * g), 'head': rx(-16 * a + 34 * g), 'jaw': rx(-20 * abs(wave(t, 0, 5)) * (g + .5 * a)), 'crest': rx(-12 * g)}
    if .05 < t < .5: p['snack'] = size(ramp(t, .05, .12))
    return fin(merge(p, cl(1, 3, 2, t)), L=(-.30 * up, -.33 * up, .06 + .20 * up), LR=(12 + 15 * up, 0, 0))
def work(t):
    """A ritual: bows and draws a curse in the air while chanting."""
    b = .5 - .5 * cos(2 * pi * t); c, s = cos(4 * pi * t), sin(4 * pi * t)
    p = {'hips': move(0, 0, -.05 - .06 * b), 'spine': rx(-20 * b + 7), 'chest': rx(-10 * b + 3) * rz(9 * s), 'neck': rx(6 * b), 'head': rx(8 * b) * ry(8 * s), 'jaw': rx(-9 - 9 * wave(t, 0, 6)), 'crest': rx(14 * b), 'charm': size(1.15 + .25 * wave(t, 0, 2)) * ry(12 * wave(t, 0, 2)),
         'orb': size(.55 + .14 * wave(t, 0, 4)) * ry(360 * t)}
    return fin(merge(p, cl(3, 5, 3, t)), L=(-.12 + .20 * c, -.24, .40 + .22 * s), LR=(45, 0, 0), RR=(-6 * b, 0, 0))
def carried(t):
    k, s = wave(t, 0, 2), wave(t); p = {'hips': rx(-8), 'spine': rx(6), 'neck': rx(10), 'head': rx(10) * rz(26 * s), 'jaw': rx(-20 - 12 * wave(t, 0, 4)), 'crest': rx(-22), 'charm': rx(30 * k),
         'leg_l': rx(26 + 44 * k), 'shin_l': rx(-22 + 22 * wave(t, -.2, 2)), 'leg_r': rx(26 - 44 * k), 'shin_r': rx(-22 - 22 * wave(t, -.2, 2)), 'foot_l': rx(-25), 'foot_r': rx(-25)}
    p = fin(merge(p, cl(6, 9 + 5 * k, 8, t, 2)), L=(.28, -.04, .36 + .32 * k), LR=(10, -30, 30), R=(-.12, -.10, .22 - .06 * k), RR=(14 * s, -16 + 8 * k, 0), feet=False)
    p['root'] = move(0, 0, .42) * ry(6 * s); return p
def cheer(t):
    """The chicken dance."""
    s, b = wave(t), abs(wave(t)); f = wave(t, 0, 2); fl, fr = .27 * max(s, 0), .27 * max(-s, 0)
    p = {'hips': move(-.07 * s, 0, -.12 + .10 * b) * ry(-7 * s), 'spine': rx(-7) * rz(9 * s), 'chest': ry(8 * s), 'neck': rx(-10 * f) * move(0, -.045 * f, 0), 'head': rx(10 + 9 * f) * ry(-9 * s), 'jaw': rx(-16 - 16 * f), 'crest': rx(-20 * f), 'charm': ry(26 * s)}
    return fin(merge(p, cl(5, 14 + 8 * f, 6, t, 2)), L=(-.02 + .16 * f, .14, .26 + .22 * f), LR=(-20, 0, 60), eb=(1, .3, .2), R=(-.05, -.06, .34 + .20 * f), RR=(0, -9 * s, 0), fl=(.02, 0, fl), fr=(-.02, 0, fr))
def spawn(t):
    """A whirl of loose feathers that has a sorcerer in it."""
    g = track(t, (0, .04), (.12, .15), (.42, 1.06), (.52, 1), (1, 1)); w = 1 - ramp(t, .44, .60); o = bump(t, .46, .62, .92); y = -540 * (1 - ramp(t, 0, .5))
    p = {'hips': move(0, 0, -.26 * w), 'spine': rx(-16 * w + 9 * o), 'chest': rx(-9 * w + 9 * o), 'neck': rx(-10 * w), 'head': rx(-12 * w + 4 * o) * rz(track(t, (0, 0), (.72, 0), (.75, 22), (.84, 22), (.87, -14), (.94, -14), (.98, 0), (1, 0))), 'jaw': rx(-28 * o), 'crest': rx(24 * o)}
    l = Vector((0, 0, .06)).lerp(Vector((-.38, -.06, .16)), w).lerp(Vector((.30, -.02, .60)), o)
    p = fin(merge(p, cl(10 * o, 26 * o - 3 * w, 5 * o, t, 3)), L=l, LR=(12, -30 * o, 35 * o), R=(.10 * w, -.02, .36 * w + .02 * o))
    p['root'] = size(g) * rz(y); e = ramp(t, 0, .1) * (1 - ramp(t, .55, .85)); p['swirl'] = size(max(e, .001) * lerp(.7, 1.6, t) / g) * rz(900 * t) * move(0, 0, 0); return p

m.clip('idle', 3.6, idle)
m.clip('walk', 1.0, walk, speed=.62 / (.6 * 1.0)); m.clip('run', .56, run, speed=.78 / (.4 * .56))
m.clip('attack_a', 1.15, peck); m.clip('attack_b', 1.3, bolt); m.clip('special', 1.6, fan)
m.clip('hit', .5, hit); m.clip('death', 1.9, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 1.8, eat)
m.clip('work', 2.4, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Staff peck', 'melee', [.46, .67], 1.7, HEX)
m.attack('attack_b', 'Hex bolt', 'projectile', .75, 9, HEX, damage='magic', effect='slow', bone='hand_l', at=(.43, -.40, 1.10), about='A curse that makes the legs heavy.')
m.attack('special', 'Feather fan', 'cone', .85, 4, '#c86bff', damage='magic', radius=1.6, effect='push', bone='chest', at=(0, -.35, 1.05), about='Razor feathers in a wide fan throw everyone back.')
m.done()
