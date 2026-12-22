"""Greenwarden: the archer. A forest ranger with a copper braid, a peaked leaf hood, a cloak sewn from leaves and a bow as tall as she is."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

G1, G2, G3, AUT, HOOD = '#2f8a3c', '#4fae3f', '#8fd052', '#f0952c', '#3c9a3f'
CREAM, LEATHER, BOOT, PANTS, SKIN, HAIR, GOLD, WOOD, GLOW = '#f1e2ba', '#94572e', '#6d4128', '#8c7450', '#b9774e', '#e0602a', '#f6c544', '#e0b266', '#b6ff5c'
m = Model('greenwarden', 'Greenwarden', height=1.75, side='hero', about='Keeps her distance and never misses twice.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .86), (0, 0, .99), 'root')
m.bone('spine', (0, 0, 1.0), (0, 0, 1.15), 'hips')
m.bone('chest', (0, 0, 1.15), (0, 0, 1.36), 'spine')
m.bone('neck', (0, 0, 1.38), (0, -.01, 1.46), 'chest')
m.bone('head', (0, -.01, 1.46), (0, -.02, 1.75), 'neck')
m.bone('hoodtip', (0, .17, 1.68), (0, .40, 1.62), 'head')
m.bone('lids', (0, -.17, 1.575), (0, -.17, 1.65), 'head', hidden=True)
m.bone('braid1', (.16, -.11, 1.44), (.19, -.20, 1.24), 'chest')
m.bone('braid2', (.19, -.20, 1.24), (.19, -.21, 1.02), 'braid1')
m.bones_lr('arm', (.20, 0, 1.335), (.31, .03, 1.10), 'chest')
m.bones_lr('fore', (.31, .03, 1.10), (.34, -.10, .88), 'arm')
m.bones_lr('hand', (.34, -.10, .88), (.345, -.17, .80), 'fore')
m.bones_lr('leg', (.10, 0, .84), (.12, -.03, .46), 'hips')
m.bones_lr('shin', (.12, -.03, .46), (.125, .02, .09), 'leg')
m.bones_lr('foot', (.125, .02, .09), (.13, -.16, .04), 'shin')
for n, x in (('c', 0), ('l', .22), ('r', -.22)):
    y = .19 if n == 'c' else .10
    m.bone(f'cloak_{n}1', (x, y, 1.30), (x * 1.2, y + .05, .86), 'chest')
    m.bone(f'cloak_{n}2', (x * 1.2, y + .05, .86), (x * 1.5, y + .12, .36), f'cloak_{n}1')
m.bone('bow', (.41, -.15, .86), (.41, -.15, 1.05), 'hand_l')
m.bone('bow_t', (.41, -.17, 1.08), (.41, -.02, 1.62), 'bow')
m.bone('bow_b', (.41, -.17, .64), (.41, -.02, .10), 'bow')
m.bone('nock', (.41, 0, .86), (.41, .1, .86), 'bow')
m.bone('arrow', (-.31, -.17, .85), (-.31, -.87, .85), 'hand_r', hidden=True)
m.bone('charge', (-.31, -.90, .85), (-.31, -1.0, .85), 'hand_r', hidden=True)
m.bone('knife', (-.34, -.16, .83), (-.34, -.5, .83), 'hand_r', hidden=True)
m.bone('apple', (-.34, -.18, .83), (-.34, -.18, .95), 'hand_r', hidden=True)
m.bone('trail', (0, -.5, 1.1), (0, -1.0, 1.1), 'root', hidden=True)
m.bone('sigil', (0, 0, .03), (0, -.4, .03), 'root', hidden=True)
m.bone('leaves', (0, 0, .8), (0, 0, 1.1), 'root', hidden=True)


# ---- shapes of our own: leaves and cloth shells
def leaf(base, tip, width, out, color, w, top=None, fat=.03, at=.45, **kw):
    a, b, o = Vector(base), Vector(tip), Vector(out).normalized(); d = b - a; s = d.cross(o).normalized() * width / 2; o = s.cross(d).normalized() * fat
    if o.dot(Vector(out)) < 0: o = -o
    c = a + d * at; v = [a - s * .3, a + s * .3, c + s, c - s, c + o, b]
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
def shell(prof, a0, a1, na, zs, w, color, lining, top=None, thick=.025, jag=0.0):
    a0, a1 = math.radians(a0), math.radians(a1); out, inn, ww = [], [], []
    for i, z in enumerate(zs):
        for j in range(na + 1):
            a = lerp(a0, a1, j / na); p = surf(prof, a, z); edge = i == 0 or j in (0, na); q = p if edge else surf(prof, a, z, thick)
            if i == 0 and j % 2: p = p + Vector((0, 0, jag)); q = p
            out.append(p); inn.append(q); ww.append(w(p) if callable(w) else {w: 1})
    n = na + 1; f = [[i * n + j + 1, i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1] for i in range(len(zs) - 1) for j in range(na)]
    m.raw(out, f, ww, color, color2=top); m.raw(inn, [q[::-1] for q in f], ww, lining)
def cloak_w(p):
    k1, k2 = ramp(-p.z, -1.34, -1.18), ramp(-p.z, -.98, -.72); u = clamp(p.x / .30, -1, 1); s = 'l' if u > 0 else 'r'; u = abs(u); w = {}
    for b, x in (('chest', 1 - k1), ('cloak_c1', k1 * (1 - k2) * (1 - u)), (f'cloak_{s}1', k1 * (1 - k2) * u), ('cloak_c2', k1 * k2 * (1 - u)), (f'cloak_{s}2', k1 * k2 * u)):
        if x > .001: w[b] = x
    return w
def cape_w(p):
    k = .6 * ramp(abs(p.x), .13, .30) * ramp(-p.z, -1.44, -1.24); return {'chest': 1 - k, 'arm_l' if p.x > 0 else 'arm_r': k} if k > .01 else {'chest': 1}
def skirt_w(p):
    k = .75 * ramp(-p.z, -.90, -.60); s = clamp(.5 + p.x / .16); return {'hips': 1 - k, 'leg_l': k * s, 'leg_r': k * (1 - s)}

def cone(bone, a, b, r, color, seg=4, **kw): m.tube([a, b], [r, r * .05], color, bone, seg=seg, **kw)       # a cheap spike

# ---- legs, boots
m.tube([(.095, 0, .90), (.11, -.015, .68), (.12, -.03, .46), (.125, .0, .30)], [.105, .09, .066, .05], PANTS, ['leg_l', 'shin_l'], seg=8, mirror=True)
m.tube([(.122, -.02, .40), (.125, .005, .26), (.125, .02, .07)], [.088, .078, .062], BOOT, 'shin_l', seg=8, mirror=True)
m.tube([(.122, -.022, .44), (.122, -.02, .38)], [.10, .094], '#c98a4c', 'shin_l', seg=8, mirror=True)
m.ball('foot_l', (.13, -.05, .055), (.066, .135, .055), BOOT, seg=8, rings=4, mirror=True)
leaf((.122, -.095, .56), (.122, -.12, .38), .12, (0, -1, .1), G3, 'shin_l', top=G2); m.tube([(.02, 0, .62), (.11, -.10, .63), (.21, 0, .62), (.11, .085, .62), (.02, 0, .62)], .014, LEATHER, 'leg_l', seg=4)   # one knee guard and strap
# ---- tunic
m.tube([(0, 0, .84), (0, 0, .95), (0, 0, 1.05), (0, 0, 1.20), (0, 0, 1.32), (0, 0, 1.40)], [(.165, .13), (.155, .12), (.14, .11), (.18, .135), (.185, .12), (.08, .075)], CREAM, ['hips', 'spine', 'chest'], seg=10)
SK = [(.55, .27, .24, 0), (.8, .20, .165, 0), (.98, .155, .125, 0)]
shell(SK, -180, 180, 16, [.58, .78, .98], skirt_w, CREAM, '#a58a5c', jag=.07)
shell([(z, a + .03, b + .03, c) for z, a, b, c in SK], 45, 157.5, 5, [.60, .78, .98], skirt_w, G2, G1, jag=-.07); shell([(z, a + .03, b + .03, c) for z, a, b, c in SK], -157.5, -45, 5, [.60, .78, .98], skirt_w, G2, G1, jag=-.07)
shell([(1.0, .165, .130, 0), (1.16, .188, .148, 0), (1.34, .195, .135, 0)], -180, 180, 9, [1.0, 1.16, 1.33], 'chest', LEATHER, LEATHER, top='#b06c38')                       # jerkin
m.tube([(0, .125, .985), (.155, .02, .98), (.10, -.12, .97), (-.10, -.12, .965), (-.155, .02, .975), (0, .125, .985)], [(.03, .04)] * 6, '#6b3b20', 'hips', seg=5)
m.box('hips', (0, -.145, .972), (.085, .03, .075), GOLD, metal=True); m.box('hips', (.15, -.08, .92), (.10, .075, .11), LEATHER, rot=rz(28))
m.tube([(-.19, .01, .73), (-.185, -.06, .95)], [.022, .036], '#6b3b20', 'hips', seg=6); m.tube([(-.185, -.06, .95), (-.185, -.085, 1.04)], .022, WOOD, 'hips', seg=6); cone('hips', (-.185, -.085, 1.04), (-.185, -.10, 1.075), .034, GOLD, seg=5, metal=True)
m.tube([(-.17, .0, 1.36), (-.06, -.142, 1.26), (.10, -.142, 1.08), (.16, -.02, 1.0)], [(.028, .016)] * 4, '#5a3019', 'chest', seg=4)                                  # quiver strap
# ---- cloak of leaves
CL = [(.34, .40, .36, .06), (.8, .32, .28, .05), (1.1, .26, .20, .02), (1.38, .19, .14, .0)]
shell(CL, -88, 88, 12, [.40, .68, 1.0, 1.36], cloak_w, G1, '#c9812f', jag=.06)
for r, (z, n, ln, wd) in enumerate(((.55, 10, .24, .19), (.73, 9, .26, .19), (.91, 8, .26, .19), (1.09, 7, .26, .18), (1.25, 6, .24, .17))):
    for i in range(n):
        a = math.radians(-84 + 168 * (i + .5 * (r % 2)) / (n - .5)); j = m.rng.uniform(-.04, .04); b = surf(CL, a, z, -.012); e = surf(CL, a + j, z - ln, -.05)
        c = AUT if (i * 3 + r * 5) % 11 == 0 else (G2, G3, G1)[(i + r) % 3]; leaf(b, e, wd, (sin(a), cos(a), .2), c, cloak_w, top=G1 if c != AUT else '#c4602a')
CA = [(1.17, .30, .215, .0), (1.32, .245, .18, .0), (1.45, .115, .11, .0)]
shell(CA, -150, 150, 14, [1.19, 1.32, 1.45], cape_w, HOOD, G1, jag=.04)
for r, (z, n, ln, wd) in enumerate(((1.29, 13, .19, .155), (1.41, 11, .17, .135))):
    for i in range(n):
        a = math.radians(-152 + 304 * i / (n - 1)); b = surf(CA, a, z, -.01); e = b + Vector((sin(a) * .09, cos(a) * .09, -ln)); leaf(b, e, wd, (sin(a), cos(a), .6), AUT if (i, r) in ((3, 0), (8, 1)) else (G3, G2)[(i + r) % 2], cape_w, top=G2)
leaf((.0, -.150, 1.44), (-.03, -.195, 1.30), .10, (0, -1, .2), GOLD, 'chest', metal=True); leaf((.02, -.150, 1.42), (.09, -.185, 1.33), .07, (0, -1, .2), GOLD, 'chest', metal=True)  # brooch
# ---- quiver
QA, QB = Vector((.02, .30, .92)), Vector((-.17, .27, 1.40)); QD = (QB - QA).normalized()
m.tube([QA, QA.lerp(QB, .5), QB], [.062, .075, .085], '#7a4526', 'chest', seg=6, color2=LEATHER); m.tube([QB - QD * .05, QB + QD * .015], [.096, .098], GOLD, 'chest', seg=8, metal=True); m.tube([QA + QD * .10, QA + QD * .14], [.076, .078], G3, 'chest', seg=8)
for i, (x, y, h) in enumerate(((0, 0, .27), (.045, .02, .22), (-.045, .015, .24), (.015, -.045, .21), (-.02, .05, .25))):
    a = QB + Vector((x, y, -.04)); b = a + QD * h + Vector((x * .5, y * .5, 0)); m.tube([a, b], .009, WOOD, 'chest', seg=4); c = ('#ff6a3a', '#ffffff', '#ff6a3a', '#ffd23f', '#ffffff')[i]
    for v in ((1, 0, 0), (0, 1, 0)): m.raw([b - QD * .13 - Vector(v) * .008, b - QD * .10 - Vector(v) * .035, b + QD * .02 - Vector(v) * .032, b + QD * .02 + Vector(v) * .032, b - QD * .10 + Vector(v) * .035, b - QD * .13 + Vector(v) * .008], [[0, 1, 2, 3, 4, 5], [5, 4, 3, 2, 1, 0]], 'chest', c)
# ---- head
m.tube([(0, 0, 1.36), (0, -.01, 1.50)], [.062, .06], SKIN, ['chest', 'neck'], seg=8)
m.ball('head', (0, -.035, 1.585), (.142, .155, .155), SKIN, seg=11, rings=7)
m.ball('head', (0, -.10, 1.485), (.075, .07, .05), SKIN, seg=8, rings=5)                                                # chin
m.spike('head', (0, -.165, 1.60), (0, -.232, 1.553), .030, '#b87850', seg=5)
for k in (1, -1):
    m.ball('head', (k * .058, -.165, 1.590), (.036, .024, .034), '#fdf8ea', seg=7, rings=4); m.ball('head', (k * .055, -.184, 1.590), (.019, .012, .024), '#1f7a3a', seg=6, rings=4); m.ball('head', (k * .055, -.193, 1.592), (.009, .007, .013), '#141a14', seg=5, rings=3)
    m.ball('lids', (k * .058, -.165, 1.590), (.044, .034, .042), '#94593a', seg=7, rings=4)
    m.tube([(k * .022, -.190, 1.632 + (.012 if k > 0 else 0)), (k * .062, -.186, 1.652 + (.016 if k > 0 else 0)), (k * .108, -.150, 1.640)], [.010, .014, .006], '#a8401a', 'head', seg=4)
    leaf((k * .066, -.168, 1.543), (k * .122, -.122, 1.552), .022, (k * .6, -1, 0), G3, 'head', fat=.008); leaf((k * .066, -.163, 1.518), (k * .112, -.120, 1.518), .020, (k * .6, -1, 0), G3, 'head', fat=.008)                    # war paint
m.tube([(-.042, -.166, 1.497), (0, -.180, 1.488), (.05, -.160, 1.508)], [.006, .010, .006], '#7c2f28', 'head', seg=4)               # half a smile
for x, tx, z, w in ((-.02, -.12, 1.60, .10), (.02, -.05, 1.675, .10), (.07, .045, 1.690, .09), (.10, .13, 1.55, .10)): leaf((x * .7 + .02, -.135, 1.735), (tx, -.185 + abs(tx) * .35, z), w, (0, -1, .3), HAIR, 'head', top='#c44c1e', fat=.03)
# hood: a ball behind the face, a thick rim round it, a leaf peak in front and a long tip behind
HB = lambda a, r: Vector((sin(a) * .165 * r, -.075 - .025 * cos(a), 1.590 + cos(a) * .185 * r))
m.ball('head', (0, .045, 1.605), (.195, .195, .20), G1, seg=11, rings=7, color2=HOOD)
m.tube([HB(math.radians(a), 1) + Vector((0, .035 if abs(a) > 100 else 0, 0)) for a in range(-160, 161, 32)], [(.032, .05)] * 11, G2, 'head', seg=6)
m.tube([(0, .10, 1.68), (0, .24, 1.70), (0, .36, 1.64), (.01, .44, 1.53)], [.15, .095, .05, .006], HOOD, ['head', 'hoodtip'], seg=8)
leaf((0, .10, 1.80), (0, -.28, 1.745), .20, (0, -.2, 1), G3, 'head', top=G2, fat=.03, at=.5); leaf((.06, .10, 1.79), (.20, -.13, 1.70), .13, (.7, 0, 1), G2, 'head', at=.5); leaf((-.06, .10, 1.79), (-.20, -.13, 1.70), .13, (-.7, 0, 1), G2, 'head', at=.5)
leaf((0, .06, 1.80), (.02, .33, 1.72), .15, (0, .4, 1), G3, 'head', top=G2); leaf((.05, .03, 1.79), (.16, .02, 1.98), .07, (0, -1, .2), AUT, 'head', top='#ffc24a')                           # a feather of autumn
# ---- braid
m.tube([(.135, -.07, 1.52), (.165, -.13, 1.42), (.185, -.185, 1.30), (.19, -.205, 1.20), (.19, -.21, 1.08), (.19, -.20, 1.03)], [.03, .046, .04, .046, .038, .024], HAIR, ['head', 'braid1', 'braid1', 'braid2'], seg=6)
for z in (1.36, 1.25, 1.14): m.ball('braid1' if z > 1.2 else 'braid2', (.187, -.203, z), (.052, .044, .034), '#f07a3a', seg=6, rings=3)
m.tube([(.19, -.205, 1.065), (.19, -.205, 1.035)], .034, GOLD, 'braid2', seg=6, metal=True); cone('braid2', (.19, -.202, 1.04), (.195, -.195, .94), .036, HAIR)
# ---- arms
m.tube([(.165, 0, 1.345), (.25, .015, 1.23), (.31, .03, 1.10), (.325, -.035, .99), (.34, -.09, .895)], [.072, .066, .054, .056, .045], CREAM, ['arm_l', 'fore_l'], seg=8, mirror=True)
m.tube([(.316, .0, 1.05), (.328, -.04, .98), (.338, -.09, .90)], [.066, .068, .058], LEATHER, 'fore_l', seg=7, mirror=True); m.tube([(.333, -.066, .938), (.336, -.08, .915)], [.066, .065], GOLD, 'fore_l', seg=8, metal=True, mirror=True)
leaf((.36, .02, 1.10), (.39, -.08, .92), .09, (1, .1, .2), G2, 'fore_l', mirror=True)
m.ball('hand_l', (.355, -.13, .86), (.055, .055, .05), LEATHER, seg=7, rings=5)
for i in range(4): z = .905 - i * .028; m.tube([(.37, -.16, z), (.405, -.195, z), (.44, -.165, z)], [.017, .018, .014], SKIN if i % 3 else LEATHER, 'hand_l', seg=4)
m.ball('hand_r', (-.34, -.13, .855), (.045, .055, .05), SKIN, seg=8, rings=5)
for i in range(3): x = -.315 - i * .025; m.tube([(x, -.165, .865), (x, -.20, .842), (x + .003, -.18, .812)], [.016, .016, .012], SKIN, 'hand_r', seg=5)
m.tube([(-.305, -.125, .86), (-.285, -.165, .85), (-.30, -.185, .835)], [.018, .016, .011], SKIN, 'hand_r', seg=5)
# ---- bow, string, arrow
B = lambda y, z: (.41, -.15 + y, .86 + z)
m.tube([B(0, -.10), B(-.012, 0), B(0, .10)], [.030, .036, .030], LEATHER, 'bow', seg=7)
for s, b in ((1, 'bow_t'), (-1, 'bow_b')):
    m.tube([B(0, .09 * s), B(-.02, .22 * s), B(.02, .42 * s), B(.11, .60 * s), B(.165, .72 * s), B(.155, .80 * s), B(.105, .87 * s)], [(.026, .032), (.032, .042), (.030, .038), (.024, .030), (.020, .025), (.020, .024), (.008, .008)], WOOD, ['bow', b, b, b], seg=5, color2='#f2cd86' if s > 0 else WOOD)
    m.tube([B(-.008, .165 * s), B(-.019, .215 * s)], .046, GOLD, b, seg=6, metal=True); m.tube([B(.155, .70 * s), B(.168, .755 * s)], .032, GOLD, b, seg=5, metal=True)
    leaf(B(-.02, .30 * s), B(-.11, .43 * s), .08, (1, 0, .1), G3, b, top=G2); leaf(B(.03, .47 * s), B(-.03, .60 * s), .06, (-1, 0, .1), G2, b); m.ball(b, B(-.045, .26 * s), (.02, .014, .03), GLOW, seg=5, rings=4, glow=2)
    m.tube([B(.165, .73 * s), B(.15, 0)], .0065, '#fffbe8', [b, 'nock'], seg=4)
A = lambda x, y, z: (-.31 + x, -.17 - y, .85 + z)
m.tube([A(0, -.02, 0), A(0, .68, 0)], .012, WOOD, 'arrow', seg=5); m.spike('arrow', A(0, .66, 0), A(0, .80, 0), .032, '#e8eef5', seg=4, metal=True)
for v in (Vector((1, 0, 0)), Vector((0, 0, 1))): m.raw([Vector(A(0, .0, 0)) - v * .035, Vector(A(0, .11, 0)) - v * .035, Vector(A(0, .16, 0)), Vector(A(0, .11, 0)) + v * .035, Vector(A(0, .0, 0)) + v * .035], [[0, 1, 2, 3, 4], [4, 3, 2, 1, 0]], 'arrow', '#ff6a3a')
m.ball('charge', A(0, .78, 0), (.05, .13, .05), GLOW, seg=6, rings=5, glow=5)
for i in range(5): a = 2 * pi * i / 5; cone('charge', A(.05 * cos(a), .70, .05 * sin(a)), A(.17 * cos(a), .52, .17 * sin(a)), .028, GLOW, seg=3, glow=3)
m.tube([(-.34, -.10, .845), (-.34, -.20, .845)], .022, '#6b3b20', 'knife', seg=6); m.tube([(-.34, -.215, .785), (-.34, -.215, .905)], .02, GOLD, 'knife', seg=4, metal=True)
m.tube([(-.34, -.22, .845), (-.34, -.42, .85), (-.34, -.56, .875)], [(.010, .038), (.012, .042), (.002, .004)], '#e8eef5', 'knife', seg=4, metal=True)
m.ball('apple', (-.34, -.21, .845), .055, '#e23a2e', seg=7, rings=5); m.tube([(-.34, -.21, .89), (-.335, -.21, .93)], .007, '#5a3019', 'apple', seg=4); leaf((-.335, -.21, .915), (-.28, -.21, .94), .035, (0, 0, 1), G3, 'apple', fat=.008)
m.tube([(-.05, -.50, 1.10), (-.05, -.8, 1.12), (-.05, -1.1, 1.12), (-.05, -1.42, 1.12)], [(.005, .01), (.02, .10), (.02, .06), (.003, .004)], '#eaffd0', 'trail', seg=6, glow=3)
for i in range(10):
    a = 2 * pi * i / 10; d = Vector((sin(a), cos(a), 0)); leaf(d * .42 + Vector((0, 0, .03)), d * .72 + Vector((0, 0, .05)), .16, (0, 0, 1), GLOW if i % 2 else G3, 'sigil', glow=2.5)
for i in range(14):
    a = i * 2.4; r = .42 + .1 * (i % 3); p = Vector((r * cos(a), r * sin(a), .15 + i * .10)); leaf(p, p + Vector((-.17 * sin(a), .17 * cos(a), .09)), .11, (cos(a), sin(a), .6), (G3, G2, AUT, G3)[i % 4], 'leaves')

# ---------- motion ----------
L0, R0, BOW, NOCK = Vector((.34, -.10, .88)), Vector((-.34, -.10, .88)), Vector((.41, -.15, .86)), Vector((-.31, -.17, .85))
RESTL, RESTR = (.075, .0, .04), (.10, .075, .085)                 # bow at her side, the other fist on her hip
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
def turn(e): return rx(e[0]) * ry(e[1]) * rz(e[2])
def add(*v): return tuple(sum(c) for c in zip(*v))
def fin(p, L=RESTL, LR=(-14, 15, 6), R=RESTR, RR=(0, 0, 50), fl=(0, 0, 0), fr=(0, 0, 0), tl=0, tr=0, feet=True, el=(.8, 1, -.2), er=(-1, .7, 0)):
    """Feet and hands after the body: offsets from their rest places, hands turned in model space."""
    if feet:
        for g, o, a in zip(LEGS, (fl, fr), (tl, tr)): m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + Vector(o), (.1 if g['u'][-1] == 'l' else -.1, -1, 0), last=g['f'], last_pose=rx(a))
    m.reach(p, 'arm_l', 'fore_l', L0 + Vector(L), el, last='hand_l', last_pose=turn(LR)); m.reach(p, 'arm_r', 'fore_r', R0 + Vector(R), er, last='hand_r', last_pose=turn(RR)); return p
def aim(p, on, draw, pitch, S, arm, idle_L=RESTL, idle_LR=(-14, 15, 6), pre=None, preR=(0, 0, 0), grab=1.0, side=-.0):
    """Bow arm straight along the shot, the draw hand on the string. on 0..1 goes from idle to aim; grab 0..1 from `pre` to the string."""
    A_ = rx(pitch) * rz(side); u = A_.q @ Vector((0, -1, 0)); S = Vector(S); Gp = S + u * arm; N = Gp - u * (.15 + .42 * draw)
    l = Vector(L0 + Vector(idle_L)).lerp(Gp - A_.q @ (BOW - L0), on); r = Vector(R0 + Vector(pre if pre else RESTR)).lerp(N - A_.q @ (NOCK - R0), grab)
    b = 9 * draw; p.update({'nock': move(0, .42 * draw, 0), 'bow_t': rx(b), 'bow_b': rx(-b)})
    m.reach(p, 'arm_l', 'fore_l', l, (.6, .3, -1), last='hand_l', last_pose=Pose(turn(idle_LR).q.slerp(A_.q, on))); m.reach(p, 'arm_r', 'fore_r', r, (-1, .5, .25), last='hand_r', last_pose=Pose(turn(preR).q.slerp(A_.q, grab)))
    return p
def cl(back=0, spread=0, flap=0, t=0, n=1, low=None):
    o = {}
    for s, k in (('c', 0), ('l', -1), ('r', 1)):
        o[f'cloak_{s}1'] = rx(-back - .4 * flap * wave(t, .05, n)) * ry(k * spread); o[f'cloak_{s}2'] = rx(-(.7 * back if low is None else low) - flap * wave(t, -.12 - .06 * k, n)) * ry(k * spread * .6)
    return o
def lids(k): return {'lids': size(1, 1, k)} if k > .05 else {}
def hair(a, t=0, n=1, side=0): return {'braid1': rx(a * .6 + 3 * wave(t, .1, n)) * ry(side), 'braid2': rx(a + 5 * wave(t, 0, n)) * ry(side * 1.4), 'hoodtip': rx(-a * .6 + 6 * wave(t, .05, n)) * rz(side)}

def idle(t):
    b, s = wave(t), wave(t, .0); y = track(t, (0, 0), (.12, 0), (.24, 26), (.46, 26), (.60, -22), (.84, -22), (.97, 0), (1, 0))
    p = {'hips': move(.012 * s, 0, -.012 + .006 * b) * ry(2 * s), 'spine': rx(1.2 * b), 'chest': rx(1.5 * b) * ry(-2.5 * s) * rz(y * .15), 'neck': rz(y * .25), 'head': rz(y * .6) * rx(2 * b) * ry(3 * s)}
    return fin(merge(p, cl(1, 2 + b, 2.5, t), hair(0, t), lids(bump(t, .22, .25, .28) + bump(t, .57, .60, .63))), L=add(RESTL, (.012 * s, 0, .01 * b)), R=add(RESTR, (.012 * s, 0, .008 * b)))
def walk(t):
    p = {'hips': move(0, 0, -.045 + .02 * wave(t, .1, 2)) * rx(-3) * ry(4 * wave(t)) * rz(7 * wave(t, .25)), 'spine': rx(-3), 'chest': rz(-13 * wave(t, .25)) * ry(-3 * wave(t)), 'neck': rz(3 * wave(t, .25)), 'head': rx(5 + 2 * wave(t, 0, 2)) * rz(3 * wave(t, .25))}
    p = fin(merge(p, cl(7, 2, 6, t, 2), hair(-4, t, 2)), L=(.03, -.02 + .13 * wave(t, .25), .06), LR=(-26 - 5 * wave(t, .2), 14, 6), R=(.02, .02 - .20 * wave(t, .25), .07 + .03 * abs(wave(t, .25))), RR=(10 - 22 * wave(t, .25), 0, 8), feet=False)
    return m.step(p, t, LEGS, .56, .13, .6)
def run(t):
    p = {'hips': move(0, 0, -.075 + .035 * wave(t, .05, 2)) * rx(-12) * ry(3 * wave(t)) * rz(10 * wave(t, .25)), 'spine': rx(-7), 'chest': rz(-20 * wave(t, .25)), 'neck': rx(6) * rz(5 * wave(t, .25)), 'head': rx(10 + 3 * wave(t, .1, 2)) * rz(5 * wave(t, .25))}
    p = fin(merge(p, cl(17, 6, 10, t, 2), hair(-26, t, 2)), L=(.05, .02 + .10 * wave(t, .25), .17), LR=(-62, 0, 14), R=(.05, -.06 - .30 * wave(t, .25), .20 - .10 * wave(t, .25)), RR=(50 - 45 * wave(t, .25), 0, 10), er=(-.5, 1, -.5), feet=False)
    return m.step(p, t, LEGS, .82, .22, .38)
def shot(t):
    """Arrow out of the quiver, side-on stance, long draw, a held breath, loose."""
    on = ramp(t, .12, .38) * (1 - ramp(t, .80, 1)); tn = ramp(t, .06, .36) * (1 - ramp(t, .80, 1)); q = bump(t, .02, .17, .36); k = 1 - ramp(t, .655, .67); d = ramp(t, .40, .58) * k; g = ramp(t, .22, .38); rl = bump(t, .655, .70, .92)
    p = {'hips': move(0, .05 * tn - .02 * rl, -.05 * tn) * rz(-24 * tn), 'spine': rz(-22 * tn) * rx(4 * d), 'chest': rz(-28 * tn) * rx(3 * d - 3 * rl), 'neck': rz(32 * tn), 'head': rz(40 * tn - 12 * q) * ry(-7 * d) * rx(3 * d + 5 * rl)}
    p = merge(p, cl(2 + 14 * rl, 5 * tn, 3, t, 2), hair(-12 * rl + 5 * d, t, 1, 7 * rl), lids(.55 * bump(t, .45, .55, .68)))
    if .15 < t < .662: p['arrow'] = size(1)
    pre = Vector(RESTR).lerp(Vector((.10, .22, .70)), ramp(t, .0, .16)); feet = dict(fl=(.0, -.17 * tn, .07 * bump(t, .1, .22, .34) + .06 * bump(t, .8, .9, 1)), fr=(-.03 * tn, .20 * tn, .05 * bump(t, .2, .3, .4)))
    fin(p, **feet)
    if t < .665: g_, pr, prr = g, tuple(pre), lerp3((0, 0, 50), (118, 0, 12), ramp(t, 0, .16))
    else:                                           # the hand flies back past the ear
        g_, pr, prr = 0, track(t, (.665, (.24, .07, .50)), (.72, (.10, .34, .60)), (.82, (.08, .30, .52)), (1, RESTR)), track(t, (.665, (0, 0, 0)), (.72, (40, 0, 0)), (.82, (30, 0, 10)), (1, (0, 0, 50)))
    aim(p, on, d, 0, (-.06, -.13, 1.33), .56, pre=pr, preR=prr, grab=g_)
    return merge(p, {'bow_t': rx(-7 * wave(t, 0, 24) * rl), 'bow_b': rx(7 * wave(t, 0, 24) * rl), 'nock': move(0, .03 * wave(t, 0, 24) * rl, 0)})
def lerp3(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))
def stab(t):
    """Knife from the belt, one long step, all the weight behind the point."""
    w = bump(t, .05, .30, .44); s = ramp(t, .34, .47) * (1 - ramp(t, .66, .96)); g = bump(t, .34, .47, .75)
    p = {'hips': move(0, .07 * w - .34 * s, -.05 * w - .19 * s) * rz(-14 * w + 26 * s), 'spine': rx(4 * w - 12 * s) * rz(-12 * w + 14 * s), 'chest': rz(-24 * w + 28 * s) * rx(-6 * s), 'neck': rz(18 * w - 26 * s), 'head': rz(28 * w - 34 * s) * rx(12 * s)}
    if .13 < t < .88: p['knife'] = size(ramp(t, .13, .18) * (1 - ramp(t, .82, .88)) + .001)
    if .36 < t < .60: p['trail'] = size(bump(t, .36, .48, .60) + .001) * move(0, -.18, -.06)
    r = track(t, (0, RESTR), (.13, (.16, -.02, .16)), (.30, (.02, .24, .28)), (.46, (.26, -.80, .26)), (.62, (.26, -.76, .26)), (1, RESTR)); a = track(t, (0, (0, 0, 50)), (.13, (-40, 0, 10)), (.30, (6, 0, 10)), (.46, (2, 0, 0)), (.62, (2, 0, 0)), (1, (0, 0, 50)))
    return fin(merge(p, cl(18 * g, 5 * g, 5 * g, t, 2), hair(-16 * g, t)), L=add(RESTL, (.12 * s, .24 * s, .20 * s + .04 * w)), LR=(-14 - 32 * s, 15 - 15 * s, 6 + 24 * s), R=r, RR=a, er=(-1, .6, -.3), fr=(0, -.56 * s, .12 * bump(t, .32, .40, .47) + .08 * bump(t, .68, .80, .94)), fl=(.02 * s, .10 * s, 0), tl=0)
def rain(t):
    """Down on one knee, the bow almost straight up, a burning green arrow for the clouds."""
    kn = ramp(t, .04, .26) * (1 - ramp(t, .80, 1)); on = ramp(t, .12, .34) * (1 - ramp(t, .78, .98)); q = bump(t, .02, .15, .32); d = ramp(t, .36, .54) * (1 - ramp(t, .655, .668)); g = ramp(t, .19, .34); rl = bump(t, .655, .71, .95)
    p = {'hips': move(0, .05 * kn, -.38 * kn - .03 * d + .05 * rl) * rz(-16 * kn), 'spine': rz(-14 * kn) * rx(6 * kn), 'chest': rz(-24 * kn) * rx(12 * kn + 3 * d), 'neck': rz(20 * kn) * rx(9 * on), 'head': rz(28 * kn) * rx(20 * on)}
    p = merge(p, cl(27 * kn + 8 * rl, 14 * kn, 3, t, 2, low=30 * kn + 6 * rl), hair(6 * kn - 16 * rl, t))
    if .15 < t < .662: p['arrow'] = size(1); p['charge'] = size(max(ramp(t, .36, .54), .001) * (1 + .14 * wave(t, 0, 11)))
    if .30 < t < .92: p['sigil'] = size(1.15 * ramp(t, .30, .55) * (1 - ramp(t, .80, .92)) * (1 + .35 * bump(t, .655, .70, .85)) + .001) * rz(200 * t)
    if .64 < t < .95: p['leaves'] = size(.8 + .7 * ramp(t, .64, .95)) * rz(400 * t) * move(0, 0, 1.0 * ramp(t, .64, .95) - .3) * size(bump(t, .64, .73, .95) + .001)
    pre = Vector(RESTR).lerp(Vector((.10, .22, .70 - .15 * kn)), ramp(t, 0, .15)); fin(p, fl=(.02 * kn, -.27 * kn, .06 * bump(t, .04, .14, .24) + .06 * bump(t, .82, .9, 1)), fr=(-.03 * kn, .30 * kn, -.0 * kn + .05 * bump(t, .84, .92, 1)), tr=-48 * kn)
    if t < .665: g_, pr, prr = g, tuple(pre), lerp3((0, 0, 50), (118, 0, 12), ramp(t, 0, .15))
    else: g_, pr, prr = 0, track(t, (.665, (.24, .20, -.02)), (.73, (-.10, .26, .05)), (.80, (-.08, .22, .10)), (1, RESTR)), track(t, (.665, (60, 0, 0)), (.73, (40, 0, 0)), (1, (0, 0, 50)))
    return aim(p, on, d, 64, (-.05, -.14, 1.02), .50, pre=pr, preR=prr, grab=g_)
def hit(t):
    k = bump(t, 0, .22, 1); p = {'hips': move(-.02 * k, .09 * k, -.06 * k) * rx(5 * k), 'spine': rx(10 * k), 'chest': rx(12 * k) * rz(22 * k), 'neck': rx(6 * k), 'head': rx(12 * k) * rz(-12 * k) * ry(14 * k)}
    return fin(merge(p, cl(-9 * k, 10 * k), hair(24 * k, t, 1, 14 * k), lids(1.2 * bump(t, 0, .18, .6))), L=add(RESTL, (.12 * k, -.10 * k, .16 * k)), LR=(-14 + 34 * k, 15, 6), R=add(RESTR, (.12 * k, -.22 * k, .28 * k)), RR=(40 * k, 0, 50), fr=(0, .14 * k, .03 * bump(t, 0, .12, .3)))
def death(t):
    """Staggers, folds at the knees and goes down on her face under the leaves."""
    g = bump(t, 0, .13, .36); kn = bump(t, .16, .40, .66); f = track(t, (0, 0), (.14, 5), (.36, -14), (.60, -89), (.67, -84), (.74, -89), (1, -89)); k = ramp(t, .38, .60); c = ramp(t, .56, .78)
    p = {'hips': move(0, .04 * g, -.05 * g - .36 * kn), 'spine': rx(9 * g - 12 * kn), 'chest': rx(9 * g - 6 * kn + 3 * k) * rz(10 * g), 'neck': rx(6 * k) * rz(18 * k), 'head': rx(14 * g + 8 * k) * rz(50 * k)}
    p = merge(p, cl(5 * kn + 1 * k, 14 * k + 6 * c, 0, low=2 * k), hair(20 * g, 0, 1, 26 * k), {'hoodtip': rx(-20 * k)}, lids(ramp(t, .60, .70)))
    l = Vector(RESTL).lerp(Vector((.24, -.06, .46)), k) + Vector((.05 * g, -.10 * g, .10 * g)); r = Vector(RESTR).lerp(Vector((-.16, -.07, .28)), k) + Vector((.1 * g, -.12 * g, .22 * g))
    fin(p, L=l, LR=(-14 + 14 * k, 15 + 11 * k, 6 - 96 * k), R=r, RR=(-20 * k, 0, 50 - 50 * k), fl=(.04 * k, .34 * kn + .05 * k, .0 + .05 * k), fr=(-.07 * k, .26 * kn + .05 * k, .16 * k), tl=-50 * kn - 72 * k, tr=-44 * kn - 80 * k, el=(1, .4, 0), er=(-1, .4, 0))
    p['root'] = rx(f) * move(0, .72 * k, .25 * k); return p
def sleep(t):
    b = wave(t); p = {'hips': move(0, .16, -.68) * rx(16), 'spine': rx(-7 + 1.5 * b), 'chest': rx(-9 + 1.5 * b), 'neck': rx(-14) * rz(8), 'head': rx(-20 + 3 * b) * ry(11)}
    p = merge(p, cl(16, 16, 0, low=58), hair(8, t), lids(1.25), {'hoodtip': rx(62 + 5 * b)})
    return fin(p, L=(-.12, -.22, -.42 + .008 * b), LR=(-84, 0, 58), R=(.22, -.18, -.36 + .012 * b), RR=(10, 0, 50), fl=(.05, -.62, .0), fr=(.01, -.34, 0), tl=52, tr=0, el=(1, .3, -.2))
def eat(t):
    a = track(t, (0, 1), (.30, 1), (.42, 0), (.72, 0), (.84, 1), (1, 1)); c = wave(t, 0, 6) * (1 - a); bite = bump(t, .10, .20, .30)
    p = {'hips': move(0, 0, -.02) * ry(-3), 'chest': ry(3), 'neck': rx(-6 * a), 'head': rx(4 - 9 * a - 8 * bite + 4 * c) * rz(-10 * a + 14 * (1 - a)) * ry(3 * c), 'apple': size(1)}
    return fin(merge(p, cl(1, 2, 2, t), hair(3 * c, t), lids(.6 * bite)), R=lerp3((.04, -.20, .28), (.31, -.13, .69), a), RR=(20 + 40 * a, 0, 20), er=(-1, .1, -.6))
def work(t):
    """On watch: the bow stands on the floor, a hand shades the eyes, she looks far left and far right."""
    y = track(t, (0, -34), (.36, -34), (.52, 36), (.86, 36), (1, -34)); b = wave(t, 0, 2)
    p = {'hips': move(.02 * y / 35, 0, -.02 + .006 * b) * rz(y * .12) * ry(3 * y / 35), 'spine': rx(-4 + b) * rz(y * .12), 'chest': rz(y * .22) * rx(-3), 'neck': rz(y * .3), 'head': rz(y * .45) * rx(5)}
    yy = math.radians(y * .85); h = Vector((-.14, -.24, 1.62)); h = Vector((h.x * cos(yy) - h.y * sin(yy), h.x * sin(yy) + h.y * cos(yy), h.z))
    return fin(merge(p, cl(2, 3, 3, t, 2), hair(0, t, 2)), L=(.03, -.10, .15), LR=(0, 0, 0), R=tuple(h - R0), RR=(96, 0, 70 + y * .85), er=(-1, 0, -.2))
def carried(t):
    k, s = wave(t, 0, 2), wave(t); p = {'hips': rx(-6), 'chest': rz(12 * k), 'neck': rx(8), 'head': rx(12) * rz(22 * s), 'hoodtip': rx(55), 'leg_l': rx(18 + 42 * k), 'leg_r': rx(18 - 42 * k), 'shin_l': rx(-42 + 26 * wave(t, .2, 2)), 'shin_r': rx(-42 - 26 * wave(t, .2, 2)), 'foot_l': rx(-24), 'foot_r': rx(-24)}
    p = fin(merge(p, cl(8, 9 + 4 * k, 8, t, 2), {'braid1': rx(8 * k), 'braid2': rx(14 * k)}), L=(.16, -.10 + .10 * k, .22), LR=(20 * k, 24 + 10 * s, 0), R=(-.12, -.10 - .16 * k, .52 + .12 * k), RR=(120, 0, 0), er=(-1, .2, -.5), feet=False)
    p['root'] = move(0, 0, .42) * ry(7 * s); return p
def cheer(t):
    """Twirls the bow over her head like a parade baton while she kicks her heels."""
    j = abs(wave(t)); s = wave(t); p = {'hips': move(.05 * s, 0, -.07 + .17 * j) * ry(-7 * s) * rz(12 * s), 'spine': ry(5 * s), 'chest': ry(6 * s) * rx(5), 'neck': ry(-4 * s), 'head': rx(12) * ry(-10 * s)}
    return fin(merge(p, cl(6 + 14 * j, 8, 5, t, 2), hair(-14 * j + 8, t, 2, 10 * s)), L=(-.02, .03, .92 + .10 * j), LR=(0, 720 * t, 0), el=(1, .2, 0), R=(-.04, -.12, .52 + .24 * j), RR=(150, 0, 0), er=(-1, 0, -.4), fl=(.05 * max(s, 0) + .04, .22 * max(s, 0), .24 * j * (s > 0) + .03 * j), fr=(-.05 * max(-s, 0) - .04, .22 * max(-s, 0), .24 * j * (s < 0) + .03 * j), tl=-40 * max(s, 0), tr=-40 * max(-s, 0))
def spawn(t):
    """Drops out of a tree that is not there."""
    z = 2.3 * (1 - (t / .28) ** 2) if t < .28 else 0; air = 1 - ramp(t, .24, .32); cr = bump(t, .24, .36, .66); o = bump(t, .54, .70, .96)
    p = {'hips': move(0, 0, -.40 * cr) * rx(-10 * cr), 'spine': rx(-13 * cr + 5 * o), 'chest': rx(-10 * cr + 6 * o) * rz(18 * cr), 'neck': rx(8 * cr), 'head': rx(12 * cr + 4 * o) * rz(track(t, (0, 0), (.45, 0), (.56, 20), (.68, 20), (.80, 0), (1, 0))), 'hoodtip': rx(50 * air - 24 * cr)}
    p = merge(p, cl(26 * air + 8 * cr + 10 * o, 26 * air + 14 * cr, 6 * air, t, 6, low=30 * air + 16 * cr + 6 * o), {'braid1': rx(50 * air), 'braid2': rx(60 * air)})
    fin(p, L=add(RESTL, (.16 * air + .16 * cr + .08 * o, .10 * cr, .40 * air + .06 * cr + .20 * o)), LR=(-14 - 40 * cr, 15 + 6 * air, 6 + 20 * cr), R=track(t, (0, (-.16, -.05, .55)), (.26, (-.16, -.05, .55)), (.37, (.20, -.32, -.76)), (.48, (.20, -.32, -.74)), (.70, (.06, -.10, .20)), (1, RESTR)), RR=(20 * cr, 0, 50),
        fl=(.05 * cr + .03 * air, -.16 * cr - .1 * air, .16 * air), fr=(-.05 * cr, .18 * cr + .08 * air, .03 * air), tr=-34 * cr - 20 * air, tl=-20 * air)
    if t > .26: p['leaves'] = size(max(bump(t, .26, .40, .95), .001) * (.8 + .8 * t)) * rz(300 * t) * move(0, 0, -.35 + .2 * t)
    p['root'] = move(0, 0, z); return p

m.clip('idle', 3.6, idle)
m.clip('walk', .86, walk, speed=.56 / (.6 * .86)); m.clip('run', .54, run, speed=.82 / (.38 * .54))
m.clip('attack_a', 1.6, shot); m.clip('attack_b', .95, stab); m.clip('special', 2.1, rain)
m.clip('hit', .5, hit); m.clip('death', 1.7, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 2.2, eat)
m.clip('work', 4.4, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.5, spawn)
m.attack('attack_a', 'Bow shot', 'projectile', 1.06, 11, '#fff2c0', bone='bow', at=(.41, -.20, .86))
m.attack('attack_b', 'Knife stab', 'melee', .45, 1.4, '#eaffd0', damage='physical')
m.attack('special', 'Arrow rain', 'area', 1.75, 9, GLOW, radius=2.2, effect='slow', bone='bow', at=(.41, -.20, .86), about='One burning green arrow goes up, a hundred come down.')
m.done()
