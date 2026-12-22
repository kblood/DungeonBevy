"""Horncaller: the band, the flag and the fanfare in one man. A great curved horn in the crook of his arm, a banner on
a pole behind his head, a lance with a pennon, a moustache that he looks after, and cheeks made for blowing."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
from forge import _skin

TEAL, TEAL2, WHITE, ORANGE, ORANGE2 = '#12ada0', '#0a7a78', '#faf5e8', '#ff7d22', '#d9560f'
STEEL, STEEL2, GOLD, HORN, HORN2, WOOD = '#cbd6e6', '#8d9ab2', '#ffc23a', '#fbeec6', '#d79a52', '#7c4c2a'
SKIN, SKIN2, RED, HAIR, LEATH = '#d99c6a', '#c98555', '#e0694e', '#1d1822', '#6d4026'
HEAD, KNEE = 1.20, .30
m = Model('horncaller', 'Horncaller', height=1.85, side='hero', about='Where he stands, the others stand too. Silence him, and the rest remember that they are afraid.')

# ---- bones
GR, GL = Vector((-.47, -.255, .90)), Vector((.47, -.255, .90))
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .02, .84), (0, .02, 1.0), 'root')
m.bone('chest', (0, .01, 1.02), (0, 0, 1.32), 'hips')
m.bone('head', (0, -.02, 1.40), (0, -.04, 1.66), 'chest')
m.bone('eyes', (0, -.23, 1.60), (0, -.23, 1.65), 'head')
m.bone('brow', (0, -.24, 1.645), (0, -.24, 1.69), 'head')
m.bones_lr('mous', (.02, -.24, 1.505), (.22, -.25, 1.53), 'head')
m.bones_lr('cheek', (.095, -.175, 1.505), (.13, -.25, 1.505), 'head')
m.bone('plume', (0, -.03, 1.76), (0, -.02, 2.0), 'head')
m.bones_lr('arm', (.27, 0, 1.32), (.46, .05, 1.06), 'chest')
m.bones_lr('fore', (.46, .05, 1.06), (.47, -.20, .90), 'arm')
m.bones_lr('hand', (.47, -.20, .90), (.47, -.31, .90), 'fore')
m.bone('lance', (GR.x, GR.y, .90), (GR.x, GR.y, 1.3), 'hand_r')
m.bone('pen1', (GR.x, GR.y, 1.46), (GR.x, GR.y + .24, 1.46), 'lance')
m.bone('pen2', (GR.x, GR.y + .24, 1.46), (GR.x, GR.y + .50, 1.46), 'pen1')
m.bone('jab', (GR.x, GR.y, 1.80), (GR.x, GR.y, 1.95), 'lance', hidden=True)
m.bone('horn', tuple(GL), (GL.x, GL.y - .3, .90), 'hand_l')
m.bone('blast1', (GL.x, GL.y - .74, 1.59), (GL.x, GL.y - .74, 1.75), 'horn', hidden=True)
m.bone('blast2', (GL.x, GL.y - .74, 1.59), (GL.x, GL.y - .74, 1.75), 'horn', hidden=True)
m.bones_lr('leg', (.13, .02, .82), (.16, -.05, .46), 'hips')
m.bones_lr('shin', (.16, -.05, .46), (.16, .04, .09), 'leg')
m.bones_lr('foot', (.16, .04, .09), (.16, -.15, .04), 'shin')
m.bone('tab_f', (0, -.16, .90), (0, -.20, .56), 'hips')
m.bone('tab_b', (0, .17, .90), (0, .22, .56), 'hips')
m.bone('pole', (.0, .235, 1.06), (.0, .235, 1.5), 'chest')
m.bone('flag1', (.0, .26, 2.46), (.0, .26, 2.12), 'pole')
m.bone('flag2', (.0, .26, 2.12), (.0, .26, 1.78), 'flag1')
m.bone('ring', (0, 0, .01), (0, 0, .2), 'root', hidden=True)
m.bone('chev', (0, 0, .01), (0, 0, .4), 'root', hidden=True)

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
def panel(rows, nx, wf, color, y, fold=.0, cut=0.0, back=.006, **kw):
    """Hanging cloth, one layer: rows (z, x left, x right) from high to low; cut: a notch in the lowest edge."""
    v = []
    for i, (z, x0, x1) in enumerate(rows):
        for j in range(nx + 1):
            u = j / nx; v.append((lerp(x0, x1, u), y + fold * sin(u * pi * 3 + i * .7) * i / len(rows), z + (cut * (1 - abs(2 * u - 1)) if i == len(rows) - 1 else 0)))
    n = nx + 1; f = [[(i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1, i * n + j] for i in range(len(rows) - 1) for j in range(nx)]; w = [wf(*p) for p in v]
    m.raw(v, f, w, color, **kw); m.raw([(a, b + back, c) for a, b, c in v], [q[::-1] for q in f], w, color, **kw)            # front and back
def crescent(wf, c, r, w, y, color, a0, a1, n=8, back=False, **kw):
    """A horn drawn on cloth: thin at a0, wide at a1."""
    v = []
    for i in range(n + 1):
        a = math.radians(lerp(a0, a1, i / n)); k = w * (.12 + .88 * (i / n) ** 1.3)
        for s in (-.5, .5): v.append((c[0] + (r + s * k) * cos(a), y, c[1] + (r + s * k) * sin(a)))
    m.raw(v, [[2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2][::-1 if back else 1] for i in range(n)], [wf(*p) for p in v], color, **kw)

# ---- body: gambeson, breastplate, tabard, mail skirt
def skirt(x, y, z):
    k = smooth((.90 - z) / .30) * .75; s = smooth(.5 + x / .26); return {'hips': 1 - k + 1e-4, 'leg_l': k * s, 'leg_r': k * (1 - s)}
m.tube([(0, .02, .76), (0, .02, .90), (0, .01, 1.02), (0, 0, 1.18), (0, 0, 1.32), (0, -.01, 1.41)], [(.16, .13), (.195, .155), (.185, .145), (.245, .165), (.225, .14), (.10, .09)], TEAL2, ['hips', 'chest', 'chest'], seg=8)
cloth([(.62, .02, .265, .225), (.76, .02, .235, .195), (.92, .02, .195, .155)], skirt, STEEL2, seg=12, arc=(0, 360), color2=STEEL, rag=lambda an, i: 0 if i else (.025 if round(an / 30) % 2 else -.025), metal=True)
m.ball('chest', (0, -.035, 1.19), (.245, .175, .185), STEEL, seg=8, rings=6, metal=True)
m.lathe('hips', (0, .018, .925), [(.196, 0), (.212, .012), (.210, .055), (.19, .07)], LEATH, seg=10, squash=.80); cube('hips', (.0, -.165, .957), (.09, .03, .08), GOLD, metal=True)
def tabw(x, y, z):
    c = smooth((z - .92) / .12); k = clamp((.92 - z) / .1); return {'chest': c, ('tab_f' if y < 0 else 'tab_b'): k * (1 - c), 'hips': (1 - k) * (1 - c) + 1e-4}
TAB = [(.50, -.02, .30, .245), (.72, -.01, .27, .215), (.93, 0, .235, .185), (1.08, 0, .25, .195), (1.22, 0, .268, .222), (1.36, 0, .20, .155)]
for a0, a1 in ((-134, -46), (52, 128)):
    cloth(TAB, tabw, TEAL, seg=4, arc=(a0, a1), rag=lambda an, i: -.07 * abs(sin(math.radians(an))) ** 24 if i == 0 else 0, color2=TEAL)
    for b0, b1 in ((a0 - 1, a0 + 11), (a1 - 11, a1 + 1)): cloth(TAB, tabw, ORANGE, seg=1, arc=(b0, b1), off=.006)
crescent(lambda x, y, z: {'chest': 1.0}, (-.01, 1.235), .075, .075, -.236, ORANGE, 200, 400); star('chest', (.055, -.238, 1.165), .038, WHITE)
m.tube([(-.20, -.06, 1.36), (-.10, -.205, 1.25), (.04, -.245, 1.10), (.17, -.175, .98), (.20, .02, .95), (.13, .175, 1.08), (-.06, .18, 1.25), (-.19, .06, 1.37)], [(.040, .012)] * 8, ORANGE, 'chest', seg=4)        # sash
m.lathe('chest', (0, -.01, 1.355), [(.16, 0), (.175, .02), (.150, .06), (.125, .07)], STEEL, seg=10, metal=True)
# ---- pauldrons, arms
for x, k in ((1, 1.0), (-1, 1.22)):
    s = '_l' if x > 0 else '_r'
    m.ball('arm' + s, (x * .295, .0, 1.345), (.135 * k, .135 * k, .115 * k), STEEL, seg=8, rings=5, metal=True); m.lathe('arm' + s, (x * (.315 + .02 * k), .005, 1.275), [(.120 * k, -.05), (.142 * k, -.045), (.135 * k, .02), (.10 * k, .05)], TEAL, seg=8, rot=ry(x * -24))
    m.lathe('arm' + s, (x * (.318 + .02 * k), .005, 1.268), [(.142 * k, -.052), (.152 * k, -.045), (.145 * k, -.025)], GOLD, seg=8, rot=ry(x * -24), metal=True)
star('arm_r', (-.42, -.075, 1.385), .055, GOLD, rot=rz(-50), metal=True, th=.03)
m.tube([(.28, 0, 1.30), (.37, .025, 1.18), (.46, .05, 1.06), (.465, -.05, .995)], [.090, .095, .080, .070], TEAL, ['arm_l', 'arm_l', 'fore_l'], seg=7, mirror=True)
m.tube([(.463, -.01, 1.02), (.465, -.09, .97), (.47, -.20, .90)], [.092, .080, .062], STEEL, 'fore_l', seg=7, mirror=True, metal=True); m.ball('fore_l', (.46, .055, 1.055), (.082, .07, .082), STEEL2, seg=7, rings=4, metal=True, mirror=True)
fist('_l', GL, .054, LEATH, '#8a5632'); fist('_r', GR, .054, LEATH, '#8a5632')
# ---- legs
m.tube([(.12, .02, .84), (.145, -.02, .64), (.16, -.05, .46)], [.120, .118, .084], ORANGE2, 'leg_l', seg=7, mirror=True)
m.tube([(.16, -.05, .47), (.16, -.02, .33), (.16, .03, .12)], [.080, .088, .062], STEEL, 'shin_l', seg=7, mirror=True, metal=True); m.ball('shin_l', (.16, -.065, .47), (.078, .070, .080), GOLD, seg=7, rings=4, mirror=True, metal=True)
m.ball('foot_l', (.16, -.045, .055), (.078, .145, .056), STEEL2, seg=8, rings=4, mirror=True, metal=True); m.tube([(.16, .05, .06), (.16, .035, .17)], [.075, .080], LEATH, 'foot_l', seg=7, mirror=True); cube('foot_l', (.16, -.045, .012), (.15, .29, .024), LEATH, mirror=True)

# ---- head
m.tube([(0, 0, 1.36), (0, -.02, 1.48)], [.085, .085], SKIN2, ['chest', 'head'], seg=7)
m.ball('head', (0, -.055, 1.575), (.165, .172, .175), SKIN, seg=10, rings=7); m.ball('head', (0, -.095, 1.475), (.135, .130, .095), SKIN, seg=9, rings=5)
m.ball('head', (.166, -.03, 1.56), (.028, .042, .052), SKIN2, seg=6, rings=4, mirror=True); m.ball('head', (0, -.250, 1.550), (.042, .048, .040), RED, seg=7, rings=4)
m.ball('cheek_l', (.095, -.190, 1.505), (.056, .048, .050), RED, seg=7, rings=5, mirror=True)
m.ball('eyes', (.070, -.212, 1.605), (.038, .024, .040), '#ffffff', seg=7, rings=5, mirror=True); m.ball('eyes', (.066, -.234, 1.603), (.019, .011, .025), '#1c2a30', seg=6, rings=4, mirror=True)
m.tube([(.022, -.232, 1.650), (.075, -.240, 1.672), (.150, -.195, 1.655)], [.014, .026, .008], HAIR, 'brow', seg=5, mirror=True)
m.tube([(.0, -.245, 1.512), (.075, -.262, 1.500), (.160, -.240, 1.492), (.235, -.205, 1.520), (.270, -.20, 1.580), (.245, -.215, 1.625), (.215, -.225, 1.605)], [.024, .042, .036, .025, .018, .013, .004], HAIR, 'mous_l', seg=5, mirror=True)
m.ball('head', (0, -.222, 1.455), (.036, .02, .016), '#5a1c1c', seg=6, rings=4); m.tube([(0, -.205, 1.425), (0, -.235, 1.375), (0, -.225, 1.32)], [.046, .034, .004], HAIR, 'head', seg=5)
# helmet with a crest across
m.lathe('head', (0, -.035, 1.615), [(.186, .0), (.200, .012), (.196, .055), (.170, .120), (.105, .175), (.035, .195)], STEEL, seg=10, metal=True); m.lathe('head', (0, -.035, 1.622), [(.200, 0), (.212, .012), (.208, .042), (.195, .046)], GOLD, seg=10, metal=True)
m.tube([(.175, -.04, 1.62), (.182, -.05, 1.54), (.160, -.07, 1.465)], [(.058, .016), (.052, .016), (.028, .014)], STEEL, 'head', seg=5, up=(0, 1, 0), mirror=True, metal=True)
star('head', (0, -.258, 1.665), .058, ORANGE, rot=rx(8), th=.035)
N = 8                                                                                                                  # a stiff brush across the helmet
def brush(r0, r1, th, color):
    v = []
    for i in range(N + 1):
        a = pi * (.04 + .92 * i / N); k = 1 + .10 * sin(a)
        for r, yy in ((r0, -th), (r1, -th), (r1, th), (r0, th)): v.append((r * k * cos(a), -.03 + yy + .03 * (r > .25), 1.650 + r * k * sin(a)))
    m.raw(v, [[4 * i + j, 4 * (i + 1) + j, 4 * (i + 1) + (j + 1) % 4, 4 * i + (j + 1) % 4] for i in range(N) for j in range(3)] + [[0, 1, 2, 3], [4 * N + 3, 4 * N + 2, 4 * N + 1, 4 * N]], 'plume', color, shade=.05)
brush(.165, .195, .040, TEAL2); brush(.190, .285, .034, ORANGE); brush(.280, .318, .044, WHITE)

# ---- lance with pennon
x, y = GR.x, GR.y
m.tube([(x, y, .02), (x, y, 1.62)], [.024, .022], WOOD, 'lance', seg=6); m.lathe('lance', (x, y, .02), [(.02, 0), (.036, .03), (.034, .10), (.026, .12)], STEEL, seg=6, metal=True)
m.lathe('lance', (x, y, 1.56), [(.030, 0), (.050, .02), (.046, .06), (.026, .10)], GOLD, seg=7, metal=True); m.plate('lance', [(-.035, 0), (.035, 0), (.075, .10), (.0, .38), (-.075, .10)], .055, STEEL, at=(x, y, 1.64), metal=True)
m.tube([(x, y, .78), (x, y, 1.02)], [.030, .030], TEAL2, 'lance', seg=6)
def penw(X, Y, Z): u = (Y - y) / .5; return {'lance': clamp(1 - u * 5) + 1e-4, 'pen1': clamp(u * 5) * (1 - smooth((u - .35) / .3)), 'pen2': smooth((u - .35) / .3)}
for z0, z1, c in ((1.46, 1.55, ORANGE), (1.37, 1.46, WHITE)):
    s = 1 if c == ORANGE else -1; v = [(x, y, z0), (x, y + .17, z0), (x, y + .34, z0), (x, y + .56, 1.46 + s * .115), (x, y + .34, z0 + .10 if s > 0 else z1), (x, y + .17, z1 + (.01 if s > 0 else 0)), (x, y, z1)]
    if s < 0: v = [(x, y, z0), (x, y + .17, z0), (x, y + .34, z0), (x, y + .56, 1.345), (x, y + .34, 1.46), (x, y + .17, 1.46), (x, y, 1.46)]
    m.raw(v, [[0, 1, 5, 6], [1, 2, 4, 5], [2, 3, 4]], [penw(*p) for p in v], c, shade=.05)
# ---- the great horn, drawn as it is when he blows it
HP = [(0, .30, .13), (0, .16, .055), (0, .0, .0), (0, -.20, -.005), (0, -.40, .09), (0, -.54, .27), (0, -.62, .47), (0, -.72, .64)]; HRr = [.020, .028, .040, .056, .076, .100, .128, .205]
hp = [GL + Vector(p) for p in HP]
m.tube(hp[:5], HRr[:5], HORN2, 'horn', seg=9, color2=HORN2); m.tube(hp[4:], HRr[4:], HORN, 'horn', seg=9, color2=WHITE)
m.lathe('horn', hp[0], [(.034, -.012), (.034, .012)], GOLD, seg=7, metal=True, rot=rx(-62))
def ringat(i, k, r, w, c, **kw):
    a, b = hp[i], hp[i + 1]; p = a.lerp(b, k); d = (b - a).normalized(); m.tube([p - d * w, p, p + d * w], [r * .98, r * 1.05, r * 1.0], c, 'horn', seg=9, cap=False, **kw)
ringat(1, .2, .038, .02, GOLD, metal=True); ringat(2, .75, .058, .035, TEAL); ringat(3, .95, .080, .030, GOLD, metal=True); ringat(4, .55, .096, .035, TEAL); ringat(5, .75, .126, .030, GOLD, metal=True)
d = (hp[7] - hp[6]).normalized(); m.tube([hp[7] - d * .025, hp[7] + d * .012], [.212, .218], GOLD, 'horn', seg=9, metal=True); m.tube([hp[7] + d * .013, hp[7] + d * .016], [.175, .170], '#5a2f1c', 'horn', seg=9)
# ---- the banner on his back
P0 = (.0, .235)
m.tube([(*P0, .98), (*P0, 2.52)], [.024, .020], WOOD, 'pole', seg=6); cube('pole', (.0, .205, 1.06), (.09, .07, .16), LEATH); cube('pole', (.0, .200, 1.28), (.08, .07, .06), LEATH)
m.tube([(-.40, .24, 2.45), (.40, .24, 2.45)], [.018, .018], WOOD, 'pole', seg=5)
for s in (-1, 1): m.ball('pole', (s * .41, .24, 2.45), .034, GOLD, seg=6, rings=4, metal=True)
m.plate('pole', [(-.03, 0), (.03, 0), (.055, .07), (.0, .20), (-.055, .07)], .05, GOLD, at=(.0, .235, 2.50), metal=True)
def flagw(X, Y, Z): u = clamp((2.44 - Z) / .70); return {'pole': clamp(1 - 7 * u) + 1e-4, 'flag1': clamp(7 * u) * (1 - smooth((u - .30) / .4)), 'flag2': smooth((u - .30) / .4)}
FR_ = [(2.45, -.35, .35), (2.25, -.35, .35), (2.05, -.355, .355), (1.87, -.36, .36), (1.70, -.37, .37)]
panel(FR_, 6, flagw, TEAL, .270, .012, .11, shade=.05); panel([FR_[0], (2.37, -.35, .35)], 6, flagw, WHITE, .264); panel([(1.87, -.362, .362), (1.70, -.372, .372)], 6, flagw, ORANGE, .262, 0, .11)
panel([FR_[0], (2.37, -.35, .35)], 6, flagw, WHITE, .276); panel([(1.87, -.362, .362), (1.70, -.372, .372)], 6, flagw, ORANGE, .280, 0, .11)
for yy in (.248, .292):
    crescent(flagw, (-.02, 2.14), .135, .125, yy, WHITE, 190, 395, n=10, back=yy > .27); star('flag1', (.055, yy, 2.02) if yy < .27 else (.055, yy, 2.02), .062, GOLD, th=.01)
# ---- effect props
B = GL + Vector((0, -.74, .69))
for b, r in (('blast1', .26), ('blast2', .20)):
    m.tube([B + Vector((r * cos(2 * pi * i / 10), 0, r * sin(2 * pi * i / 10))) for i in range(11)], [(.022, .040)] * 11, '#ffd27a' if b == 'blast1' else '#7ff0e4', b, seg=3, glow=3)
    for i in range(6): a = 2 * pi * i / 6; o = Vector((cos(a), 0, sin(a))); thorn(b, B + o * (r + .05), B + o * (r + .14) + Vector((0, -.12, 0)), .020, '#ffd27a' if b == 'blast1' else '#7ff0e4', seg=3, glow=3)
flat_ring('ring', .92, 1.0, 24, GOLD, glow=2.5); flat_ring('ring', .60, .635, 16, '#4ff0df', glow=2.5)
for i in range(8):
    a = 2 * pi * i / 8; q = rz(math.degrees(a) + 90); r = .78
    for h, k in ((.30, 1), (.12, .75)):
        o = [(-.13 * k, -.02), (0, .09 * k), (.13 * k, -.02), (.13 * k, .05), (0, .17 * k), (-.13 * k, .05)]; v = [Vector((r * cos(a), r * sin(a), h)) + q.q @ Vector((X, 0, Z)) for X, Z in o]
        m.raw(v, [[0, 1, 4, 5], [1, 2, 3, 4]], 'chev', GOLD if h > .2 else '#4ff0df', glow=2.5)
JT = Vector((x, y, 2.0))
for i in range(6): a = 2 * pi * i / 6; o = Vector((cos(a), sin(a), 0)); thorn('jab', JT - Vector((0, 0, .05)) + o * .06, JT + o * .26 - Vector((0, 0, .22)), .030, '#fff0c0', seg=3, glow=4)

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
MOUTH, WR = Vector((0, -.255, 1.462)), m.bones['hand_l'][0] - hp[0]
HELD = {'_l': lambda p, D: (D['head'] @ (MOUTH + WR / HEAD), quat(D['head']))}                                 # the horn's mouthpiece at his lips
BASE = dict(STD, hips=(0, 0, -.03, 2, 0, 0), chest=(5, 0, 0), head=(-4, 0, 0), RH=(-.53, -.25, .885, 0, 0, 0), wR=1.0, LH=(.58, -.20, 1.00, 80, 8, 0), EL=(.9, .4, -.3), ER=(-.9, .4, -.3), FL=(.03, -.03, 0, 0), FR=(-.03, .03, 0, 0),
            cheek=1.0, mous=(0, 0), wind=0.0, flag=1.0, flagk=.8, flutter=1.0, tab=0.0, tabb=0.0, tabk=1.0, penk=1.0, pole=(0, 0), b1=(0, 0), b2=(0, 0), ring=0.0, chev=(0, 0), jab=0.0)
def dress(p, v, t, vel):
    c = vel('chest', (0, 0, 1.3)); f = vel('pole', (0, .24, 2.45)); ln = vel('lance', (GR.x, GR.y, 1.46)); fl = v['flutter']
    p['pole'] = rx(clamp(c.y * 5, -8, 8) + v['pole'][0]) * ry(clamp(-c.x * 5, -7, 7) + v['pole'][1])
    w = Vector((-f.x * .35, -f.y * .22 + v['wind'], -f.z * .10))
    sag(p, 'flag1', v['flagk'], w + Vector((.05 * wave(t, .1) * fl, .07 * fl * wave(t, 0, 2), 0)), turn=size(v['flag'])); sag(p, 'flag2', v['flagk'], w * 1.4 + Vector((.07 * wave(t, -.1) * fl, .13 * fl * wave(t, -.22, 2), 0)))
    u = Vector((-ln.x * .4, -ln.y * .4 + v['wind'] * .9, -ln.z * .3))
    sag(p, 'pen1', .72 * v['penk'], u + Vector((.10 * wave(t, .2), .30, 0))); sag(p, 'pen2', .85 * v['penk'], u * 1.3 + Vector((.16 * wave(t, 0), .22 + .10 * wave(t, .3, 2), 0)))
    fw = []; o = quat(m.deltas(p, 'hips')['hips']); g = o.inverted() @ Vector((0, 0, -1)); pitch = math.degrees(math.atan2(-g.y, max(-g.z, .3)))
    for s in ('_l', '_r'): a = p['leg' + s].q @ Vector((0, 0, -1)); fw.append(math.degrees(math.atan2(-a.y, max(-a.z, .15))))
    p['tab_f'] = rx(max(max(fw) * .85 - 6, min((pitch * .8 - c.y * 12) * v['tabk'], 50), 0) + v['tab']); p['tab_b'] = rx(min(min(fw) * .8, clamp(pitch * .8 - c.y * 12, -45, 0), 0) - v['wind'] * 12 + v['tabb'])
    p['lance'] = size(1 / v['CS'])                                                                                    # the chest swells, the lance does not
    p['plume'] = rx(clamp(c.y * 7 + c.z * 5, -10, 14)); p['eyes'] = size(1, 1, v['eyes']); p['brow'] = move(0, 0, v['brow'][0]) * ry(v['brow'][1])
    a, b = v['mous']; p['mous_l'] = ry(-a) * rz(b); p['mous_r'] = ry(a) * rz(-b)
    for s in ('_l', '_r'): p['cheek' + s] = size(v['cheek'])
    for b, k in (('blast1', v['b1']), ('blast2', v['b2'])):
        if k[0] > .01: p[b] = move(0, -k[1], 0) * size(k[0]) * ry(90 * t)
    if v['jab'] > .01: p['jab'] = size(v['jab'])
    if v['ring'] > .01: p['ring'] = size(v['ring'])
    if v['chev'][0] > .01: p['chev'] = move(0, 0, v['chev'][1]) * size(v['chev'][0])

def idle(t):
    b = wave(t, 0, 2); tw = bump(t, .55, .60, .66) - bump(t, .60, .65, .72) + bump(t, .66, .71, .78); lk = track(t, (0, 0), (.12, 24), (.32, 26), (.48, -18), (.80, -20), (1, 0))
    return dict(hips=(.012 * wave(t), 0, -.030 + .006 * b, 2, 0, 0), chest=(5 + 1.8 * b, 0, 0), CS=1 + .008 * b, head=(-4 - b, 0, lk), LH=add(BASE['LH'], 0, 0, .010 * b, 2 * wave(t, .1, 2)), mous=(3 * b + 12 * tw, 0), eyes=1 - .9 * max(bump(t, .40, .42, .45), bump(t, .84, .86, .89)), brow=(.010 * bump(t, .52, .62, .80), 0))
def gait(t, stride, lift, duty, lean, bob):
    s = wave(t, .25); c = wave(t, .06, 2)
    return dict(feet(t, stride, lift, duty), hips=(.018 * wave(t, .02), 0, -.080 - .0025 * lean + bob * c, 2 - lean, 3 * wave(t, .02), -7 * s), chest=(6 - lean * .5, -2 * wave(t), 12 * s), head=(-4 + lean * 1.3, 0, -5 * s), fs=s, fc=c)
def walk(t):
    """Parade step: chest out, the lance beats time."""
    g = gait(t, .62, .13, .6, 0, .020); s = g.pop('fs'); c = g.pop('fc')
    return dict(g, wR=.6, RH=(-.50, -.27 - .05 * s, 1.09 + .03 * c, -6 - 7 * s, -5, 0), LH=add(BASE['LH'], 0, .04 * s, .012 * c, -4 * s), wind=.22, mous=(5 * c, 0), flutter=1.2)
def run(t):
    g = gait(t, .80, .20, .42, 14, .036); s = g.pop('fs'); c = g.pop('fc')
    return dict(g, wR=.7, RH=(-.42, -.24 - .06 * s, 1.08 + .03 * c, -58 - 3 * s, 0, 4), LH=add(BASE['LH'], 0, -.04 + .05 * s, .04 + .02 * c, -6), wind=.42, mous=(9 * c, 14), flutter=1.8, cheek=1.2 + .15 * c, brow=(.012, 0))
jab_k = keyed(hips=[(.18, (0, .08, -.09, 2, 0, -26)), (.33, (0, .13, -.10, 3, 0, -34)), (.44, (0, -.27, -.16, -9, 0, 26)), (.56, (0, -.27, -.16, -9, 0, 26)), (.74, (0, -.10, -.08, 0, 0, 6))], chest=[(.33, (4, 0, -22)), (.44, (-12, 0, 24)), (.56, (-12, 0, 24))], head=[(.33, (-4, 0, 52)), (.44, (12, 0, -44)), (.56, (12, 0, -44))],
              RH=[(.10, (-.50, -.28, 1.06, -20, 0, 0)), (.20, (-.42, -.06, 1.14, -80, 0, 0)), (.33, (-.38, .26, 1.16, -87, 0, -3)), (.44, (-.16, -.86, 1.20, -89, 0, 0)), (.50, (-.16, -.80, 1.20, -87, 0, 0)), (.56, (-.17, -.82, 1.19, -88, 0, 0)), (.72, (-.40, -.42, 1.16, -50, 0, 0)), (.88, (-.52, -.27, .96, -6, 0, 0))],
              LH=[(.33, (.44, -.40, 1.06, 74, 0, -10)), (.44, (.62, .02, 1.02, 66, 16, 0)), (.58, (.62, .02, 1.02, 68, 14, 0))], FL=[(.31, BASE['FL']), (.38, (.03, -.26, .11, 18)), (.445, (.03, -.46, 0, 0)), (.66, (.03, -.46, 0, 0)), (.75, (.03, -.24, .07, 0)), (.84, BASE['FL'])], FR=[(.36, BASE['FR']), (.45, (-.05, .16, .085, -26)), (.62, (-.05, .16, .085, -26)), (.76, (-.03, .06, .04, 0)), (.86, BASE['FR'])],
              jab=[(.40, 0), (.445, 1.1), (.54, 0), (1, 0)], brow=[(.3, (-.010, 9)), (.6, (-.010, 9))], cheek=[(.3, 1.25), (.44, .9), (.7, 1)], tab=[(.44, 10), (.6, 6)])
horn_k = keyed(hips=[(.16, (0, .02, -.05, 5, 0, 0)), (.36, (0, .07, -.02, 9, 0, 0)), (.44, (0, -.07, -.10, -7, 0, 0)), (.76, (0, -.02, -.08, -2, 0, 0))], chest=[(.20, (8, 0, 0)), (.36, (15, 0, 0)), (.44, (-9, 0, 0)), (.76, (-1, 0, 0))], CS=[(.20, 1.01), (.37, 1.075), (.44, 1.03), (.78, .97), (.9, 1)], head=[(.20, (-8, 0, 0)), (.36, (-8, 0, 0)), (.44, (18, 0, 0)), (.76, (10, 0, 0)), (.88, (-2, 0, 0))],
               gL=[(.06, 0), (.26, 1), (.80, 1), (.96, 0)], EL=[(.26, (1, .1, -.5)), (.8, (1, .1, -.5))], RH=[(.38, (-.55, -.20, .90, 2, -3, 0)), (.46, (-.55, -.24, .90, -2, -3, 0)), (.76, (-.55, -.24, .90, -2, -3, 0))], cheek=[(.26, 1), (.37, .75), (.44, 1.75), (.74, 1.55), (.82, .85), (.92, 1)], brow=[(.30, (.018, 0)), (.44, (.024, -6)), (.76, (.018, -6))], eyes=[(.30, 1), (.40, 1), (.45, .25), (.76, .25), (.82, 1)], tab=[(.36, 0), (.46, 14), (.7, 6)],
               FL=[(.38, BASE['FL']), (.42, (.04, -.12, .06, 10)), (.46, (.05, -.18, 0, 0)), (.84, (.05, -.18, 0, 0)), (.90, (.04, -.08, .05, 0)), (.95, BASE['FL'])], wind=[(.40, 0), (.50, .30), (.74, .25), (.86, 0), (1, 0)])
def blow(t):
    v = horn_k(t); k = ramp(t, .43, .47) * (1 - ramp(t, .74, .80)); s = wave(t, 0, 19)
    v['hips'] = add(v['hips'], 0, 0, 0, .5 * s * k); v['cheek'] += .10 * k * s; v['mous'] = (10 * k * wave(t, 0, 15) + 8 * k, 16 * k); v['flutter'] = 1 + 1.4 * k
    for b, o in (('b1', 0), ('b2', .5)):
        q = ((t - .43) / .125 + o) % 1.0
        if .43 + (.0625 if o else 0) < t < .82: v[b] = (lerp(.55, 2.1, q) * (1 - ramp(q, .82, 1)) + .001, 1.15 * q)
    return v
rally_k = keyed(hips=[(.14, (0, .02, -.13, -4, 0, 0)), (.30, (0, .03, .04, 8, 0, 0)), (.37, (0, .02, .05, 9, 0, 0)), (.45, (0, -.04, -.19, -10, 0, 0)), (.56, (0, -.03, -.16, -8, 0, 0)), (.70, (0, 0, -.02, 5, 0, 0)), (.86, (0, 0, -.02, 5, 0, 0))], chest=[(.14, (-6, 0, 0)), (.33, (14, 0, -8)), (.45, (-16, 0, 6)), (.56, (-14, 0, 6)), (.70, (14, 0, 0)), (.86, (13, 0, 0))],
                head=[(.14, (4, 0, 0)), (.33, (8, 0, 0)), (.45, (12, 0, 0)), (.70, (10, 0, 0)), (.86, (10, 0, 0))], CS=[(.33, 1.05), (.45, 1.0), (.70, 1.05), (.86, 1.05)], RH=[(.14, (-.40, -.40, .96, 0, 0, 0)), (.33, (-.36, -.26, 1.66, 4, 0, 0)), (.38, (-.36, -.28, 1.66, 4, 0, 0)), (.445, (-.40, -.48, .878, 0, 0, 0)), (.90, (-.42, -.46, .885, 0, 0, 0))],
                LH=[(.14, (.48, -.36, .96, 78, 0, 0)), (.33, (.56, -.24, 1.10, 70, 14, 0)), (.45, (.60, -.04, 1.06, 70, 16, 0)), (.56, (.60, -.04, 1.06, 70, 16, 0)), (.70, (.50, -.26, 1.62, 40, 22, 0)), (.86, (.50, -.26, 1.60, 40, 22, 0))], FL=[(.26, BASE['FL']), (.36, (.04, -.06, .09, -30)), (.44, (.10, -.08, 0, 0)), (.86, (.10, -.08, 0, 0)), (.91, (.06, -.05, .04, 0)), (.96, BASE['FL'])],
                FR=[(.26, BASE['FR']), (.36, (-.04, .06, .09, -30)), (.44, (-.10, .08, 0, 0)), (.90, (-.10, .08, 0, 0)), (.95, (-.06, .05, .04, 0)), (1, BASE['FR'])], ring=[(.435, 0), (.45, .5), (.58, 2.7), (.72, 3.0), (.82, 0), (1, 0)], chev=[(.45, (0, 0)), (.50, (.9, .1)), (.62, (1.7, .5)), (.80, (1.8, 1.2)), (.88, (0, 1.4)), (1, (0, 0))], flag=[(.40, 1), (.52, 1.22), (.84, 1.18), (.95, 1)], wind=[(.42, 0), (.52, .5), (.84, .4), (.95, 0), (1, 0)],
                flutter=[(.42, 1), (.52, 2.2), (.84, 2.0)], cheek=[(.33, 1.4), (.45, 1.0), (.70, 1.15)], mous=[(.45, (-14, 0)), (.55, (10, 0)), (.70, (14, 0)), (.86, (12, 0))], brow=[(.33, (.02, 0)), (.45, (-.010, 8)), (.70, (.02, 0)), (.86, (.02, 0))], tab=[(.30, 0), (.47, 16), (.6, 0)])
hit_k = keyed(hips=[(.22, (0, .11, -.06, 8, 0, 14)), (.5, (0, .06, -.06, 0, 0, 5))], chest=[(.22, (14, 5, 12)), (.5, (0, 0, 3))], head=[(.18, (10, 8, 18)), (.45, (-12, -4, -6))], RH=[(.25, (-.58, -.14, .90, 6, -8, 0)), (.55, (-.55, -.22, .885, 1, -3, 0))], LH=[(.22, (.62, -.32, 1.20, 60, 24, 0)), (.5, (.58, -.24, 1.04, 78, 10, 0))], mous=[(.2, (28, -10)), (.4, (-14, 0)), (.6, (8, 0))], cheek=[(.15, 1.6), (.35, .85), (.6, 1)], eyes=[(.12, .2), (.4, .2), (.5, 1)], brow=[(.2, (.02, -14)), (.6, (.008, -6))],
              FL=[(.08, BASE['FL']), (.16, (.03, .06, .06, 0)), (.24, (.03, .14, 0, 0)), (.66, (.03, .14, 0, 0)), (.78, (.03, .05, .05, 0)), (.90, BASE['FL'])], pole=[(.25, (6, 5)), (.5, (-5, -3)), (.75, (2, 1))])
LIE = .235
death_k = keyed(root=[(.46, Z6), (.52, (0, 0, .01, -10, 0, 0)), (.63, (0, 0, LIE, -88, 0, 0)), (.68, (0, 0, LIE + .07, -83, 0, 0)), (.74, (0, 0, LIE, -90, 0, 0)), (1, (0, 0, LIE, -90, 0, 0))], hips=[(.08, (0, .08, -.08, 8, 0, 12)), (.20, (-.04, 0, -.16, -6, -5, -14)), (.32, (0, 0, -.12, 0, 4, 4)), (.44, (0, 0, -.02, 3, 0, 0)), (.60, Z6), (1, Z6)],
                chest=[(.08, (12, 0, 12)), (.20, (-14, -4, -6)), (.32, (-6, 4, 0)), (.44, (8, 0, 0)), (.62, (7, 0, 0)), (1, (6, 0, 0))], head=[(.08, (8, 0, 16)), (.20, (-14, 8, -4)), (.32, (-2, -10, 0)), (.44, (4, 0, 0)), (.62, (34, 0, 0)), (.69, (40, 0, 6)), (.76, (27, 0, 12)), (1, (27, 0, 14))], RH=[(.10, (-.58, -.20, .90, 6, -8, 0)), (.20, (-.46, -.34, .885, 0, 4, 0)), (.44, (-.50, -.28, .885, 0, 0, 0)), (.60, (-.50, -.12, 1.10, 0, 0, 0)), (.68, (-.56, -.12, 1.60, 0, -20, 0)), (1, (-.56, -.13, 1.60, 0, -20, 0))],
                wR=[(.44, 1), (.56, 0), (1, 0)], LH=[(.10, (.62, -.30, 1.20, 60, 24, 0)), (.24, (.56, -.28, .98, 84, 4, 0)), (.44, (.56, -.24, 1.02, 80, 8, 0)), (.62, (.66, -.02, 1.20, 90, 30, 0)), (1, (.62, -.12, 1.10, 90, 30, 0))], FL=[(.05, BASE['FL']), (.10, (.03, .08, .05, 0)), (.14, (.04, .14, 0, 0)), (.24, (.04, .14, 0, 0)), (.30, (.03, .05, .05, 0)), (.36, (.02, 0, 0, 0)), (1, (.02, 0, 0, 0))],
                FR=[(.14, BASE['FR']), (.19, (-.04, -.06, .06, 0)), (.23, (-.05, -.12, 0, 0)), (.34, (-.05, -.12, 0, 0)), (.39, (-.03, -.05, .05, 0)), (.44, (-.02, 0, 0, 0)), (1, (-.02, 0, 0, 0))], free=[(.52, 0), (.62, 1), (1, 1)], TL=[(.55, Z3), (.66, (-14, -8, 0)), (.76, (2, -8, 0)), (1, (2, -8, 0))], TR=[(.55, Z3), (.68, (-10, 8, 0)), (.78, (2, 8, 0)), (1, (2, 8, 0))], KL=[(.55, 0), (.67, -40), (.78, -6), (1, -6)], KR=[(.55, 0), (.69, -26), (.80, -4), (1, -4)], AL=[(.5, 0), (.75, -62), (1, -62)], AR=[(.5, 0), (.75, -62), (1, -62)],
                pole=[(.10, (6, 4)), (.24, (-5, -5)), (.44, (0, 0)), (.60, (8, 0)), (.70, (-20, 0)), (.76, (-12, 3)), (.84, (-15, 4)), (1, (-15, 4))], flagk=[(.55, .8), (.66, .45), (.82, .10), (1, .10)], flutter=[(.6, 1), (.8, 0), (1, 0)], eyes=[(.06, .2), (.16, 1), (.60, 1), (.66, .1), (1, .1)], cheek=[(.08, 1.4), (.3, .9), (.44, 1.5), (.64, .8), (1, .8)], mous=[(.10, (24, 0)), (.3, (-18, 0)), (.44, (12, 0)), (.66, (-16, 0)), (1, (-20, 0))], brow=[(.1, (.02, -14)), (.44, (.02, 0)), (1, (.01, -8))], tab=[(.6, 0), (.75, -20), (1, -20)], penk=[(.5, 1), (.66, 0), (1, 0)], tabk=[(.46, 1), (.52, 0), (1, 0)])
def death(t):
    """Staggers, pulls himself together, stands to attention - and falls like a tree; the flag covers him."""
    def post(p):
        k = ramp(t, .47, .56)
        if k: b = bump(t, .66, .71, .77); place(p, 'lance', (lerp(-.52, -.80, k), lerp(-.27, -.62, ramp(t, .47, .66)), lerp(.90, .045, ramp(t, .47, .66) ** 2) + .05 * b + .15 * bump(t, .50, .585, .66)), rz(-12 * k) * rx(-90 * ramp(t, .47, .66) ** 1.7 + 4 * b) * rz(90 * k), k)
        k = ramp(t, .58, .66)
        if k: b = bump(t, .68, .73, .80); place(p, 'horn', (.62, -1.42, .20 + .07 * b), rz(18) * ry(-82 + 6 * b), k)
    return dict(death_k(t), post=post)
def sleep(t):
    b = wave(t); s = max(wave(t, .75), 0)
    return dict(hips=(0, .12, -.583, 6, 0, 0), chest=(0 + 1.5 * b, 0, 0), CS=1 + .010 * b, head=(-22 + 4 * b, 0, 10), free=1.0, TL=(80, -12, 0), TR=(82, 12, 0), KL=-4, KR=-8, AL=-14, AR=-16, tabb=-86, RH=(-.44, -.22, .892, 4, 3, 0), LH=(.40, -.30, 1.02, 78, 10, 12), eyes=.1, mous=(-8 + 14 * s, 10 * s), cheek=1 + .25 * s, brow=(.004 * b, 0), flutter=.4)
def eat(t):
    """Horns were made for drinking first. Up, gulps, down, and a wipe of the moustache."""
    k = ramp(t, .06, .22) * (1 - ramp(t, .66, .80)); g = wave(t, 0, 9) * ramp(t, .24, .28) * (1 - ramp(t, .60, .64)); aah = bump(t, .74, .84, .97)
    return dict(hips=(0, -.03 * k, -.03, 2 + 6 * k, 0, 0), chest=(5 + 10 * k - 3 * aah, 0, 0), head=(-4 + 38 * k + 2.5 * g - 4 * aah, 5 * aah * wave(t, 0, 5), 0), gL=k, EL=mix((.9, .4, -.3), (1, .1, -.4), k), cheek=1 + .35 * k + .22 * g + .3 * aah, mous=(12 * aah * wave(t, 0, 6) - 6 * k, 0), eyes=1 - .85 * ramp(t, .20, .26) * (1 - ramp(t, .84, .92)), brow=(.018 * k + .014 * aah, 0))
def work(t):
    """Stands guard: looks one way, then the other, knocks twice with the lance, heels together."""
    lk = track(t, (0, 0), (.08, 0), (.16, 50), (.30, 50), (.42, -46), (.58, -46), (.66, 0), (1, 0)); kn = bump(t, .68, .72, .76) + bump(t, .77, .81, .85); up = bump(t, .86, .90, .95); b = wave(t, 0, 3)
    return dict(hips=(0, 0, -.025 + .03 * up, 2, 0, lk * .10), chest=(8 + b, 0, lk * .14), CS=1.01 + .008 * b, head=(-5 + 4 * kn, 0, lk * .85), RH=(-.53, -.25, .885 + .13 * kn, 0, 0, 0), LH=add(BASE['LH'], 0, 0, .008 * b), FL=(.0 + .03 * (1 - up), -.03, .055 * up, -18 * up), FR=(-.03, .03, .055 * up, -18 * up), mous=(2 * b + 10 * up, 0), brow=(-.006 + .016 * up, 5 * (1 - up)), eyes=1 - .3 * bump(t, .16, .22, .30) - .3 * bump(t, .42, .5, .58))
def carried(t):
    s, k = wave(t), wave(t, 0, 2); q = wave(t, .25, 2)
    return dict(root=(0, 0, .42, 0, 6 * s, 0), hips=(0, 0, 0, 6, 0, 0), free=1.0, TL=(22 + 36 * k, -6, 0), TR=(22 - 36 * k, 6, 0), KL=-44 + 28 * k, KR=-44 - 28 * k, AL=-20, AR=-20, chest=(4, 4 * s, 0), head=(4, -6 * s, 18 * s), wR=0.0, RH=(-.60, -.26, 1.34 + .10 * k, -14 + 12 * q, -22, 0), LH=(.60, -.30, 1.30 - .12 * k, 60 + 14 * q, 24, 0), cheek=1.35 + .2 * q, mous=(12 * q, 0), brow=(.022, -12), wind=.05, pole=(4 * k, 4 * s), flutter=1.6)
def cheer(t):
    """Drum major: knees up on the spot, the lance goes round and round."""
    s = wave(t); j = abs(wave(t)); l, r = max(s, 0), max(-s, 0)
    return dict(hips=(.02 * s, 0, -.05 + .045 * j, 7, 0, 5 * s), chest=(10, 0, -6 * s), head=(4, 8 * s, 0), RH=(-.44, -.50, 1.50 + .05 * j, 0, 360 * t, 0), LH=(.60, -.18, 1.08 + .12 * j, 74, 10 + 10 * s, 0), FL=(.03, -.26 * l, .34 * l, -14 * l), FR=(-.03, -.26 * r, .34 * r, -14 * r), cheek=1.25 + .2 * j, mous=(18 * wave(t, 0, 2), 0), brow=(.02, 0), eyes=.45, flutter=2.0, pole=(0, -5 * s))
def spawn(t):
    """Marches in from behind, halts, plants the lance."""
    e = .56; u = clamp(t / e); go = 1 - ramp(t, e - .02, e + .09); g = gait(u * 2.0, .62, .15, .6, 0, .022); s = g.pop('fs'); c = g.pop('fc'); land = bump(t, .62, .68, .78); proud = bump(t, .70, .82, .97); up = bump(t, e - .02, .62, .68)
    st = {k: mix(BASE[k], g[k], go) for k in ('hips', 'chest', 'head')}; hop = .05 * sin(pi * clamp((t - e) / .09))
    return dict(st, root=(0, 2.0667 * (1 - u), 0, 0, 0, 0), RS=ramp(t, -.04, .06) + .001, FL=add(mix(BASE['FL'], g['FL'], go), 0, 0, hop), FR=add(mix(BASE['FR'], g['FR'], go), 0, 0, hop * .5), RH=mix(add(BASE['RH'], 0, 0, .16 * up), (-.50, -.27 - .05 * s, 1.09 + .03 * c, -6 - 7 * s, -5, 0), go), LH=add(BASE['LH'], 0, .04 * s * go, .02 * proud, -4 * s * go),
                CS=1 + .04 * proud, cheek=1 + .35 * proud, mous=(14 * proud * wave(t, 0, 7), 0), brow=(.018 * proud, 0), wind=.22 * go, tab=6 * land, flutter=1 + proud)

clip('idle', 3.8, idle)
clip('walk', .92, walk, speed=.62 / (.6 * .92))
clip('run', .54, run, speed=.80 / (.42 * .54))
clip('attack_a', 1.1, jab_k); clip('attack_b', 1.9, blow); clip('special', 2.3, rally_k)
clip('hit', .5, hit_k); clip('death', 2.4, death); clip('sleep', 3.6, sleep); clip('eat', 2.8, eat)
clip('work', 4.4, work); clip('carried', 1.1, carried); clip('cheer', 1.1, cheer); clip('spawn', 2.3, spawn)
m.attack('attack_a', 'Banner jab', 'melee', .48, 2.1, '#ffe2a0', about='A long thrust with the lance; the pennon in the eyes comes free of charge.')
m.attack('attack_b', 'Horn blast', 'cone', [.86, 1.10, 1.34], 4.0, '#ffd27a', effect='push', radius=1.6, bone='horn', at=tuple(hp[7]), about='Fills his chest and blows everything in front of him backwards.')
m.attack('special', 'Rally banner', 'area', 1.04, 0, GOLD, effect='rally', radius=3.2, bone='root', at=(-.40, -.48, .05), about='Plants the lance; all heroes near the banner hit harder and stop being afraid.')
check()
m.done()
