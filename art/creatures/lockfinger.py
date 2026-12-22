"""Lockfinger: a masked thief on tiptoe, with a long nose, a hood that droops into a point, two daggers, and a sack on
her back that is almost as big as herself. What sticks out of it was not hers this morning."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
from forge import _skin

NAVY, NAVY2, PINK, PINK2, WHITE, CANVAS = '#28407e', '#1d2c5c', '#ff3d86', '#c41f62', '#f6f1e4', '#efdcae'
SKIN, SKIN2, HAIR, MASK, STEEL, GOLD, LEATH, SMOKE = '#f0bd90', '#eb9f78', '#2a1a2c', '#1c1626', '#d9e4f2', '#ffc93a', '#8a5230', '#8f86b8'
HEAD, KNEE = 1.06, .55
m = Model('lockfinger', 'Lockfinger', height=1.6, side='hero', about='Opens every door and every purse. Walks past the fight straight to the vault, and leaves in a cloud of smoke.')

# ---- bones
G = (.40, -.215)
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .02, .72), (0, .02, .86), 'root')
m.bone('chest', (0, .01, .88), (0, -.01, 1.12), 'hips')
m.bone('head', (0, -.05, 1.15), (0, -.07, 1.40), 'chest')
m.bone('eyes', (0, -.23, 1.345), (0, -.23, 1.40), 'head')
m.bone('brow', (0, -.24, 1.40), (0, -.24, 1.45), 'head')
m.bone('nose', (0, -.24, 1.305), (0, -.42, 1.27), 'head')
m.bone('mouth', (0, -.215, 1.225), (0, -.215, 1.18), 'head')
m.bone('lock', (-.05, -.18, 1.46), (-.17, -.24, 1.30), 'head')
m.bone('tip1', (.02, .02, 1.53), (.17, .04, 1.63), 'head')
m.bone('tip2', (.17, .04, 1.63), (.33, .02, 1.40), 'tip1')
m.bone('tail1', (.10, .08, 1.14), (.19, .20, .96), 'chest')
m.bone('tail2', (.19, .20, .96), (.24, .26, .70), 'tail1')
m.bone('sack', (0, .13, 1.12), (0, .40, .90), 'chest')
m.bone('loot', (.02, .34, 1.22), (.02, .36, 1.45), 'sack')
m.bones_lr('arm', (.17, 0, 1.08), (.35, .05, .88), 'chest')
m.bones_lr('fore', (.35, .05, .88), (.40, -.15, .72), 'arm')
m.bones_lr('hand', (.40, -.15, .72), (.40, -.26, .72), 'fore')
m.bone('knife_l', (*G, .72), (*G, 1.0), 'hand_l')
m.bone('knife_r', (-G[0], G[1], .72), (-G[0], G[1], 1.0), 'hand_r')
m.bones_lr('leg', (.10, .02, .72), (.14, -.06, .40), 'hips')
m.bones_lr('shin', (.14, -.06, .40), (.14, .03, .08), 'leg')
m.bones_lr('foot', (.14, .03, .08), (.14, -.13, .04), 'shin')
m.bone('keys', (.20, -.07, .76), (.22, -.08, .56), 'hips')
m.bone('bomb', (*G, .80), (*G, .95), 'hand_l', hidden=True)
m.bone('cloud', (0, 0, .30), (0, 0, .6), 'root', hidden=True)
m.bone('cloud2', (0, 0, .30), (0, 0, .7), 'root', hidden=True)
m.bone('swish', (0, 0, .95), (0, 0, 1.1), 'root', hidden=True)
m.bone('pad', (*G, .78), (*G, .95), 'hand_l', hidden=True)
m.bone('shackle', (G[0] - .07, G[1], .92), (G[0] - .07, G[1], 1.05), 'pad', hidden=True)
m.bone('apple', (-G[0], G[1], 1.10), (-G[0], G[1], 1.2), 'knife_r', hidden=True)
m.bone('rope', (0, -.24, 1.5), (0, -.24, 1.7), 'root', hidden=True)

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
# ---- body: striped shirt, navy jerkin
m.tube([(0, .02, .66), (0, .02, .78), (0, .01, .90), (0, 0, 1.02), (0, .0, 1.12), (0, -.01, 1.18)], [(.135, .11), (.150, .118), (.125, .10), (.155, .118), (.140, .105), (.07, .065)], NAVY, ['hips', 'chest'], seg=10)
cloth([(.60, .02, .215, .185), (.72, .02, .175, .145), (.80, .018, .152, .122)], lambda x, y, z: {'hips': 1.0}, NAVY, seg=12, arc=(-60, 240), rag=lambda an, i: 0 if i else (.04 if round(an / 25) % 2 else -.04), color2=NAVY)     # jagged skirt of the jerkin
m.lathe('hips', (0, .018, .785), [(.150, 0), (.166, .012), (.164, .045), (.148, .055)], LEATH, seg=10, squash=.82); cube('hips', (0, -.125, .812), (.075, .03, .065), GOLD, metal=True)
cube('hips', (-.155, -.03, .765), (.07, .10, .11), '#a5683c'); cube('hips', (-.165, -.03, .805), (.075, .11, .04), LEATH)
m.plate('chest', [(-.055, .10), (0, -.13), (.055, .10)], .03, WHITE, at=(0, -.108, 1.04)); m.plate('chest', [(-.045, .012), (-.03, -.012), (.03, -.012), (.045, .012)], .034, NAVY, at=(0, -.112, 1.08)); m.plate('chest', [(-.028, .012), (-.018, -.012), (.018, -.012), (.028, .012)], .034, NAVY, at=(0, -.110, 1.02))
m.tube([(.165, -.02, 1.13), (.08, -.115, 1.02), (-.05, -.128, .90), (-.150, -.04, .82)], [(.030, .010)] * 4, CANVAS, 'chest', seg=4)                       # strap of the sack
# short cape round the shoulders
def capw(x, y, z):
    a = clamp((abs(x) - .10) / .16) * .7; w = {'chest': 1 - a + 1e-4}
    if a: w['arm_l' if x > 0 else 'arm_r'] = a
    return w
cloth([(1.00, .0, .265, .195), (1.12, .0, .215, .165), (1.20, -.01, .11, .10)], capw, NAVY2, seg=12, arc=(0, 360), color2=NAVY, rag=lambda an, i: 0 if i else (.03 if round(an / 30) % 2 else -.045))
cloth([(1.00, .0, .265, .195), (1.03, .0, .255, .189)], capw, PINK, seg=12, arc=(0, 360), off=.008, rag=lambda an, i: (.03 if round(an / 30) % 2 else -.045) * (1 if i == 0 else .9))
# ---- scarf
m.tube([(.115 * cos(a), -.02 + .115 * sin(a), 1.185 + .015 * sin(3 * a)) for a in (i * pi / 5 for i in range(11))], .052, PINK, 'chest', seg=6)
m.ball('chest', (.095, .075, 1.165), .050, PINK2, seg=6, rings=4)
m.tube([(.09, .08, 1.16), (.15, .15, 1.05), (.19, .20, .95), (.22, .24, .82), (.25, .27, .68)], [(.035, .012), (.048, .012), (.055, .012), (.062, .012), (.066, .008)], PINK, ['tail1', 'tail2'], seg=5, up=(1, 0, 0))
m.tube([(.11, .08, 1.15), (.20, .13, 1.06), (.26, .17, .96), (.30, .20, .86)], [(.030, .012), (.042, .012), (.048, .012), (.052, .008)], PINK2, ['tail1', 'tail1', 'tail2'], seg=5, up=(1, 0, 0))
# ---- arms: stripes, gloves without fingers, lock picks in the left bracer
for x in (1, -1):
    s = '_l' if x > 0 else '_r'
    bands([(x * .14, 0, 1.10), (x * .24, .02, 1.00), (x * .35, .05, .88), (x * .375, -.05, .80)], [.066, .070, .066, .058], (WHITE, NAVY), ['arm' + s, 'arm' + s, 'fore' + s], 8, seg=7)
    m.tube([(x * .370, -.03, .815), (x * .385, -.09, .768), (x * .40, -.15, .72)], [.068, .066, .054], PINK2 if x > 0 else LEATH, 'fore' + s, seg=7)
    fist(s, (x * G[0], G[1], .72), .050, MASK, SKIN)
for i in range(3): m.tube([(.412 + .022 * i, -.045 - .01 * i, .86), (.420 + .022 * i, -.13 - .01 * i, .775)], .009, GOLD, 'fore_l', seg=3, metal=True)
# ---- legs, soft boots with long curled toes
m.tube([(.09, .02, .74), (.125, -.03, .56), (.14, -.055, .40), (.14, -.02, .27)], [.092, .080, .062, .058], '#4b4f78', ['leg_l', 'leg_l', 'shin_l'], seg=7, mirror=True)
m.tube([(.14, -.035, .33), (.14, .0, .20), (.14, .03, .07)], [.070, .060, .056], LEATH, 'shin_l', seg=7, mirror=True); m.tube([(.14, -.040, .345), (.14, -.025, .285)], [.086, .076], PINK, 'shin_l', seg=8, mirror=True)
m.tube([(.14, .07, .05), (.14, .0, .058), (.14, -.10, .045), (.14, -.19, .045), (.14, -.235, .085), (.14, -.215, .125)], [.045, .060, .056, .036, .020, .006], LEATH, 'foot_l', seg=5, mirror=True)
m.lathe('leg_r', (-.113, -.012, .57), [(.085, 0), (.094, .01), (.092, .04), (.08, .05)], PINK2, seg=8)
for i in (-1, 1): m.plate('leg_r', [(-.016, 0), (.0, -.11), (.016, 0), (.014, .07), (-.014, .07)], .018, STEEL, at=(-.175 - .008 * i, -.012 + .045 * i, .60), rot=rz(90), metal=True)     # knives for throwing
# ---- keys
m.tube([(.20 + .055 * cos(a), -.10, .70 + .055 * sin(a)) for a in (i * pi / 4 for i in range(9))], .009, STEEL, 'keys', seg=3, metal=True)
for dx, L, c in ((-.03, .13, GOLD), (.01, .17, STEEL), (.05, .12, GOLD)):
    m.tube([(.20 + dx, -.105, .655), (.21 + dx * 1.7, -.11, .655 - L)], .011, c, 'keys', seg=4, metal=True); cube('keys', (.228 + dx * 1.7, -.11, .665 - L), (.036, .014, .034), c, metal=True)

# ---- head
m.ball('head', (0, -.08, 1.325), (.160, .165, .165), SKIN, seg=10, rings=7); m.ball('head', (0, -.125, 1.215), (.105, .100, .075), SKIN, seg=8, rings=5)
m.tube([(0, 0, 1.12), (0, -.03, 1.22)], [.07, .07], SKIN2, ['chest', 'head'], seg=7)
m.tube([(0, -.20, 1.325), (0, -.30, 1.310), (0, -.385, 1.285), (0, -.435, 1.262)], [.046, .040, .032, .012], SKIN2, 'nose', seg=6)
m.plate('head', [(-.180, .055), (-.150, -.020), (-.085, -.055), (0, -.018), (.085, -.055), (.150, -.020), (.180, .055), (.085, .052), (0, .030), (-.085, .052)], .055, MASK, at=(0, -.222, 1.345))
for x in (1, -1): m.tube([(x * .150, -.215, 1.355), (x * .172, -.11, 1.355), (x * .165, .0, 1.36)], [(.030, .012), (.034, .012), (.03, .012)], MASK, 'head', seg=4)
m.ball('eyes', (.075, -.243, 1.345), (.050, .024, .036), '#ffffff', seg=8, rings=5, mirror=True, rot=ry(-10)); m.ball('eyes', (.064, -.266, 1.343), (.017, .010, .024), '#1d5a48', seg=6, rings=4, mirror=True)
m.plate('brow', [(-.055, -.010), (.055, .022), (.060, .042), (-.05, .016)], .03, MASK, at=(.085, -.250, 1.392), mirror=True)
m.plate('mouth', [(-.055, .004), (-.012, -.026), (.050, -.018), (.088, .036), (.040, .012), (-.01, .0)], .026, '#6e1c2c', at=(.004, -.222, 1.222)); m.plate('mouth', [(-.036, .002), (-.008, -.012), (.042, -.006), (.066, .020), (.030, .008)], .024, '#ffffff', at=(.004, -.230, 1.223))
cube('mouth', (.040, -.238, 1.224), (.018, .014, .020), GOLD, metal=True)
m.ball('head', (.108, -.175, 1.272), (.036, .022, .026), '#e8785e', seg=6, rings=3, mirror=True)
m.tube([(.03, -.17, 1.475), (-.06, -.215, 1.455), (-.135, -.215, 1.380), (-.165, -.195, 1.285), (-.150, -.205, 1.215)], [.030, .048, .042, .028, .004], HAIR, 'lock', seg=5); m.tube([(-.02, -.215, 1.480), (-.10, -.250, 1.425), (-.160, -.232, 1.335), (-.175, -.215, 1.25)], [.010, .020, .017, .003], PINK, 'lock', seg=4)
m.tube([(.05, -.16, 1.475), (.135, -.17, 1.42), (.165, -.14, 1.33), (.155, -.13, 1.22)], [.03, .036, .028, .004], HAIR, 'head', seg=5)
# ---- hood: rings from the face's edge to the back, then the long tip
v, n = [], 12
for y, z, a, b in ((-.180, 1.335, .190, .195), (-.150, 1.335, .214, .220), (-.03, 1.345, .222, .222), (.08, 1.36, .190, .190)):
    for j in range(n):
        an = 2 * pi * j / n; up = max(sin(an), 0); v.append((a * cos(an), y - (.050 * up if y < -.1 else 0) + (.05 * max(-sin(an), 0) if y < -.1 else 0), z + b * sin(an) + .02 * up ** 4))
f = [[i * n + j, (i + 1) * n + j, (i + 1) * n + (j + 1) % n, i * n + (j + 1) % n] for i in range(3) for j in range(n)]
m.raw(v, f, 'head', NAVY2, color2=NAVY)
m.tube([Vector(v[j % n]) + Vector((0, -.004, 0)) for j in range(n + 1)], .016, PINK, 'head', seg=4)
m.tube([(-.01, .04, 1.36), (-.01, .035, 1.47), (.04, .03, 1.575), (.15, .035, 1.635), (.255, .03, 1.585), (.315, .02, 1.47), (.335, .015, 1.35)], [.205, .165, .115, .082, .062, .042, .018], NAVY, ['head', 'head', 'tip1', 'tip2'], seg=8, blendness=.8)
m.ball('tip2', (.337, .015, 1.32), .046, PINK, seg=6, rings=4); m.tube([(.085, .032, 1.603), (.120, .034, 1.620)], [.105, .100], PINK, 'tip1', seg=8)

# ---- the sack
SK = Vector((0, .40, .97))
m.ball('sack', SK, (.300, .270, .285), CANVAS, seg=10, rings=7, jitter=.030, shade=.2)
m.tube([(0, .39, 1.18), (.0, .375, 1.245), (.0, .36, 1.29), (.0, .355, 1.33)], [.150, .092, .100, .150], CANVAS, ['sack', 'loot'], seg=9)
m.tube([(.0, .372, 1.250), (.0, .368, 1.275)], [.106, .108], PINK, 'sack', seg=8)
m.tube([(.0, .27, 1.25), (.06, .16, 1.20), (.12, .04, 1.165)], [.030, .028, .026], CANVAS, 'sack', seg=5)
cube('sack', (.255, .42, 1.02), (.03, .15, .14), PINK, rot=rz(8) * ry(14)); cube('sack', (-.19, .56, .92), (.15, .03, .14), '#5fb7c9', rot=rz(38) * rx(-8))                  # patches
star('sack', (.0, .678, .99), .105, GOLD, n=4, inner=.55, th=.03, metal=True)                                                               # sun coin sewn on
for i in range(7):                                                                                                                          # a crown, crooked on top
    a = 2 * pi * i / 7; c = Vector((-.04, .36, 1.33)); o = Vector((cos(a), sin(a), 0)); thorn('loot', c + o * .100, c + o * .125 + Vector((0, 0, .125)), .046, GOLD, seg=3, metal=True)
m.lathe('loot', (-.04, .36, 1.315), [(.098, 0), (.112, .01), (.114, .05), (.10, .055)], GOLD, seg=9, metal=True); m.ball('loot', (-.04, .245, 1.345), .026, '#e0324a', seg=5, rings=4)
m.tube([(.10, .38, 1.27), (.20, .40, 1.50)], [.022, .020], GOLD, 'loot', seg=5, metal=True); m.lathe('loot', (.20, .40, 1.50), [(.03, 0), (.062, .02), (.055, .035)], GOLD, seg=7, metal=True, rot=ry(20)); m.tube([(.21, .40, 1.52), (.24, .405, 1.62)], [.022, .020], '#fff6e2', 'loot', seg=5)      # candlestick
m.tube([(-.13, .44, 1.26), (-.20, .47, 1.44)], [.014, .014], STEEL, 'loot', seg=4, metal=True); m.ball('loot', (-.215, .475, 1.49), (.040, .016, .058), STEEL, seg=6, rings=4, rot=ry(-20), metal=True)     # silver spoon

# ---- daggers
def dagger(bone, x):
    y, z = G[1], .72
    m.tube([(x, y, z - .085), (x, y, z + .075)], [.020, .022], PINK2, bone, seg=6); m.ball(bone, (x, y, z - .10), .032, GOLD, seg=6, rings=4, metal=True)
    m.tube([(x - .085, y, z + .100), (x, y, z + .080), (x + .085, y, z + .100)], [.012, .022, .012], GOLD, bone, seg=4, metal=True)
    m.plate(bone, [(-.034, 0), (.034, 0), (.052, .20), (.0, .42), (-.030, .20)], .030, STEEL, at=(x, y, z + .085), metal=True)
dagger('knife_l', G[0]); dagger('knife_r', -G[0])
# ---- effect props
b = Vector((*G, .86)); m.ball('bomb', b, .085, '#3a3350', seg=7, rings=5); m.tube([b + Vector((-.082, 0, 0)), b + Vector((0, -.082, 0)), b + Vector((.082, 0, 0)), b + Vector((0, .082, 0)), b + Vector((-.082, 0, 0))], .012, PINK, 'bomb', seg=3)
m.tube([b + Vector((0, 0, .07)), b + Vector((.01, 0, .13)), b + Vector((.05, 0, .16))], .012, CANVAS, 'bomb', seg=4); star('bomb', b + Vector((.055, 0, .17)), .06, '#ffd860', n=6, th=.04, glow=5)
rn = random.Random(4)
for bn, cnt, r0, c in (('cloud', 9, .50, SMOKE), ('cloud2', 8, .36, '#c3bbe2')):
    for i in range(cnt):
        a = 2 * pi * i / cnt + (.4 if bn == 'cloud2' else 0); k = rn.uniform(.8, 1.15); z = .30 + (.0 if bn == 'cloud' else .42) + .14 * (i % 2)
        m.ball(bn, (r0 * k * cos(a), r0 * k * sin(a), z), (.34 if bn == 'cloud' else .30) * k, c, seg=6, rings=3, shade=.25, jitter=.02)
m.ball('cloud2', (0, 0, 1.0), .40, '#c3bbe2', seg=7, rings=5, shade=.2)
v = [];N = 14                                                                                                                              # crescent of a cut
for i in range(N + 1):
    a = math.radians(-215 + 250 * i / N); w = .13 * sin(pi * i / N) ** .7; v += [((.72 - w) * cos(a), (.72 - w) * sin(a), .95 + .10 * (i / N - .5)), (.72 * cos(a), .72 * sin(a), .95 + .10 * (i / N - .5))]
m.raw(v, [[2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(N)] + [[2 * i + 2, 2 * i + 3, 2 * i + 1, 2 * i] for i in range(N)], 'swish', '#ff9cc4', glow=2.5)
p0 = Vector((*G, .86)); m.box('pad', p0, (.19, .09, .17), GOLD, metal=True); m.ball('pad', p0 + Vector((0, -.045, .01)), (.022, .012, .022), MASK, seg=6, rings=4); cube('pad', p0 + Vector((0, -.048, -.03)), (.016, .012, .05), MASK)
m.tube([p0 + Vector((-.06, 0, .07)), p0 + Vector((-.06, 0, .15)), p0 + Vector((0, 0, .20)), p0 + Vector((.06, 0, .15)), p0 + Vector((.06, 0, .07))], .018, STEEL, 'shackle', seg=5, metal=True)
ap = Vector((-G[0], G[1], 1.13)); m.ball('apple', ap, (.088, .088, .080), '#e63a3a', seg=7, rings=5); m.tube([ap + Vector((0, 0, .06)), ap + Vector((.02, 0, .13))], .012, LEATH, 'apple', seg=4); m.plate('apple', [(0, 0), (.05, -.01), (.09, .03), (.04, .035)], .015, '#5cb83c', at=ap + Vector((.01, 0, .10)))
m.tube([(0, -.24, .0), (0, -.24, 3.8)], .022, CANVAS, 'rope', seg=5)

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
BASE = dict(STD, hips=(0, .03, -.13, -10, 0, 0), chest=(-13, 0, 0), head=(26, 0, 0), RH=(-.31, -.34, .90, -52, 0, 18), LH=(.33, -.26, .84, -38, 0, -14), EL=(.9, .5, -.1), ER=(-.9, .5, -.1),
            KS=(1.0, 1.0), mouth=1.0, wind=0.0, sack=(0, 0), loot=0.0, bomb=0.0, cloud=0.0, cloud2=0.0, swish=0.0, sspin=0.0, pad=0.0, shackle=0.0, apple=0.0, rope=0.0, ropez=0.0, nose=0.0, tail=0.0, FL=(.03, -.06, 0, 0), FR=(-.03, .08, 0, 0))
def dress(p, v, t, vel):
    c = vel('chest', (0, .1, 1.1)); hd = vel('head', (0, 0, 1.45)); w = Vector((-c.x * .5, -c.y * .5 + v['wind'], -c.z * .25)); hw = Vector((-hd.x * .5, -hd.y * .5 + v['wind'], -hd.z * .35))
    p['sack'] = rx(clamp(c.y * 10 + c.z * 12, -14, 14) + v['sack'][0]) * ry(clamp(-c.x * 14, -14, 14) + v['sack'][1]); p['loot'] = rx(clamp(c.z * 16 + c.y * 8, -18, 18)) * ry(clamp(-c.x * 18, -18, 18) + v['loot'])
    k = 1 - v['tail']
    sag(p, 'tail1', .75 * k, w * 1.3 + Vector((.12, .12, 0)), keep=(.2, 1, 0)); sag(p, 'tail2', .85 * k, w * 2.1 + Vector((.08 * wave(t, .1, 2), .10, .10 * abs(v['wind']) * wave(t, .3, 2))), keep=(.2, 1, 0))
    sag(p, 'tip1', .28 * k, hw + Vector((.9, 0, .2))); sag(p, 'tip2', .38 * k, hw * 1.6 + Vector((.25 + .05 * wave(t), .0, 0)), keep=(1, 0, 0)); sag(p, 'keys', .9 * k, w * 1.2)
    p['lock'] = rx(clamp(hd.y * 14 + hd.z * 8, -14, 22)) * ry(clamp(-hd.x * 16, -18, 18))
    p['eyes'] = size(1, 1, v['eyes']); p['brow'] = move(0, 0, v['brow'][0]) * ry(v['brow'][1]); p['nose'] = rx(v['nose'] + clamp(-hd.z * 8, -10, 10)); p['mouth'] = size(v['mouth'])
    for b, x in zip(('knife_l', 'knife_r'), v['KS']): p[b] = size(x) if x > .02 else size(.001)
    for b in ('bomb', 'pad', 'apple', 'rope'):
        if v[b] > .01: p[b] = size(v[b])
    if 'pad' in p: p['shackle'] = move(0, 0, .05 * v['shackle']) * rz(-120 * v['shackle'])
    if 'rope' in p: p['rope'] = move(0, 0, v['ropez']) * size(v['rope'])
    for b, q in (('cloud', 50), ('cloud2', -80)):
        if v[b] > .01: p[b] = size(v[b], v[b], v[b] * .72) * rz(q * t)
    if v['swish'] > .01: p['swish'] = size(v['swish']) * rz(v['sspin']) * ry(8)

def idle(t):
    """Looks over one shoulder, then the other; the right dagger gets a spin in between."""
    c = wave(t, 0, 2); look = track(t, (0, 0), (.10, 0), (.18, 42), (.34, 46), (.44, -40), (.62, -44), (.72, 0), (1, 0)); sp = 360 * ramp(t, .72, .88)
    return dict(hips=(.018 * wave(t), .03, -.13 + .012 * c, -10, 0, look * .10), chest=(-13 + 1.5 * c, 0, look * .16), head=(26 - c, 0, look), RH=add(BASE['RH'], 0, 0, .014 * c + .03 * bump(t, .70, .78, .90), -sp), LH=add(BASE['LH'], 0, 0, .014 * c, 5 * c), eyes=1 - .9 * max(bump(t, .38, .40, .43), 0) - .35 * bump(t, .18, .28, .36), brow=(.010 * bump(t, .72, .80, .92), 0), nose=4 * wave(t, 0, 6) * bump(t, .18, .27, .36), loot=2 * wave(t, .1))
def walk(t):
    """On tiptoe: knees high, body low, a short stop at each step."""
    s = wave(t, .25); c = wave(t, .08, 2); f = feet(t, .46, .17, .56, .02); f = {k: (v[0], v[1], v[2] + .070, v[3] - 26) for k, v in f.items()}
    return dict(f, hips=(.035 * wave(t, .02), .02, -.10 + .035 * c, -13, 4 * wave(t, .02), -6 * s), chest=(-15 + 4 * c, -4 * wave(t), 10 * s), head=(26 - 4 * c, 0, -4 * s + 14 * wave(t, .1)), RH=(-.27, -.40 - .08 * s, 1.04 + .05 * c, -34 - 12 * s, 0, 24), LH=(.27, -.40 + .08 * s, 1.04 - .02 * c, -34 + 12 * s, 0, -24), wind=.08, loot=5 * wave(t, .85), brow=(.008, 0))
def run(t):
    s = wave(t, .25); c = wave(t, .28, 2)
    return dict(feet(t, .74, .20, .40, -.05), hips=(.016 * wave(t, .02), 0, -.10 + .040 * c, -24, 4 * wave(t), -8 * s), chest=(-18, 0, 12 * s), head=(38 + 3 * c, 0, -5 * s), RH=(-.42, .30 - .05 * s, 1.02 + .03 * c, 110, -10, 0), LH=(.42, .30 + .05 * s, 1.02 + .03 * c, 110, 10, 0), EL=(.7, .3, .5), ER=(-.7, .3, .5), wind=.85, loot=6 * wave(t, .9, 2), sack=(5 * wave(t, .8, 2), 0), mouth=1.1, brow=(-.006, 4))
stab = keyed(hips=[(.10, (0, .05, -.17, -8, 0, -16)), (.20, (0, -.12, -.17, -14, 0, 20)), (.27, (0, -.12, -.17, -13, 0, 18)), (.40, (0, -.18, -.18, -14, 0, -20)), (.47, (0, -.18, -.17, -13, 0, -18)), (.58, (0, -.06, -.24, -8, 0, 46)), (.70, (0, -.20, -.15, -12, 0, -40)), (.80, (0, -.18, -.15, -11, 0, -44))],
             chest=[(.10, (-8, 0, -20)), (.20, (-16, 0, 26)), (.40, (-16, 0, -26)), (.58, (-10, 0, 40)), (.70, (-10, 0, -40)), (.80, (-8, 0, -44))], head=[(.10, (17, 0, 32)), (.20, (22, 0, -40)), (.40, (22, 0, 40)), (.58, (16, 0, -56)), (.70, (16, 0, 60)), (.80, (14, 0, 66))],
             RH=[(.10, (-.36, .02, 1.00, -84, 0, 14)), (.20, (-.06, -.55, 1.12, -56, 0, 4)), (.26, (-.07, -.52, 1.12, -56, 0, 4)), (.40, (-.34, -.10, .98, -70, 0, 18)), (.58, (.16, -.36, 1.12, -80, 0, 70)), (.70, (-.50, -.22, .98, -84, 0, -62)), (.80, (-.50, -.14, .96, -80, 0, -74))],
             LH=[(.20, (.34, -.02, .96, -70, 0, -14)), (.30, (.34, .04, .98, -84, 0, -14)), (.40, (.06, -.55, 1.14, -56, 0, -4)), (.46, (.07, -.52, 1.14, -56, 0, -4)), (.58, (.44, -.10, 1.10, -60, 0, 40)), (.70, (.12, -.44, 1.02, -84, 0, -50)), (.80, (-.02, -.40, 1.00, -84, 0, -66))],
             FL=[(.10, BASE['FL']), (.15, (.03, -.20, .06, 10)), (.20, (.03, -.30, 0, 0)), (.86, (.03, -.30, 0, 0)), (.92, (.03, -.18, .05, 0)), (.98, BASE['FL'])], FR=[(.22, BASE['FR']), (.40, (-.03, .10, .05, -18)), (.58, (-.03, .10, 0, 0)), (.70, (-.03, .08, .06, -24)), (.88, (-.03, .08, 0, 0))],
             swish=[(.60, 0), (.64, .9), (.71, 1.1), (.78, 0), (1, 0)], sspin=[(.60, 60), (.74, -50), (1, -50)], brow=[(.10, (-.010, 6)), (.8, (-.010, 6))], mouth=[(.2, 1.15), (.8, 1.25)])
def throw(t):
    """Tosses the dagger up, lets it spin, catches it by the blade and throws it."""
    v = throw_k(t)
    if .10 < t < .36:
        def post(p):
            q = clamp((t - .12) / .20); at = (lerp(-.34, -.36, q) , -.46, 1.02 + 1.9 * q * (1 - q) * .55 + .02); k = ramp(t, .10, .13) * (1 - ramp(t, .32, .35)); place(p, 'knife_r', at, rx(-52 - 720 * q), k)
        v['post'] = post
    v['KS'] = (1, 1 - ramp(t, .505, .52) + ramp(t, .80, .88)); return v
throw_k = keyed(hips=[(.10, (0, .03, -.18, -8, 0, 0)), (.18, (0, .03, -.08, -8, 0, 0)), (.34, (0, .08, -.12, 0, 0, -30)), (.43, (0, .13, -.10, 8, -5, -42)), (.52, (0, -.18, -.18, -18, 0, 24)), (.66, (0, -.18, -.18, -17, 0, 26))], chest=[(.18, (-6, 0, 0)), (.34, (0, 0, -20)), (.43, (8, 0, -30)), (.52, (-22, 0, 28)), (.66, (-20, 0, 30))],
                head=[(.14, (24, 0, -6)), (.22, (38, 0, -10)), (.34, (10, 0, 40)), (.43, (4, 0, 64)), (.52, (28, 0, -44)), (.66, (26, 0, -46))], RH=[(.08, (-.32, -.40, .82, -52, 0, 10)), (.14, (-.32, -.42, 1.06, -52, 0, 10)), (.30, (-.34, -.40, 1.02, -52, 0, 10)), (.43, (-.42, .16, 1.34, 40, 0, 0)), (.48, (-.30, -.20, 1.42, -20, 0, 0)), (.53, (-.04, -.56, 1.10, -100, 0, 10)), (.64, (.10, -.44, .84, -130, 0, 20)), (.80, (-.24, -.20, .84, -60, 0, 0))],
                LH=[(.34, (.20, -.50, 1.16, -60, 0, 10)), (.43, (.18, -.54, 1.20, -60, 0, 10)), (.53, (.42, .04, .96, -20, 0, -30)), (.66, (.42, .06, .94, -20, 0, -30))], FL=[(.33, BASE['FL']), (.42, (.03, -.26, .26, 24)), (.50, (.03, -.40, 0, 0)), (.76, (.03, -.40, 0, 0)), (.84, (.03, -.22, .06, 0)), (.92, BASE['FL'])],
                FR=[(.46, BASE['FR']), (.53, (-.03, .06, .08, -30)), (.68, (-.03, .06, .08, -30)), (.82, BASE['FR'])], eyes=[(.36, 1), (.41, .35), (.50, .35), (.56, 1)], brow=[(.2, (.016, 0)), (.43, (-.010, 8)), (.6, (-.008, 8))], nose=[(.22, 10), (.36, 0)])
smoke_k = keyed(hips=[(.14, (0, .04, -.12, -4, 0, -10)), (.26, (0, .06, .0, 8, 0, -12)), (.34, (0, -.02, -.24, -20, 0, 6)), (.46, (0, .02, -.34, -18, 0, 0)), (.68, (0, .02, -.34, -18, 0, 0)), (.80, (0, .02, -.10, -6, 0, 0))], chest=[(.26, (8, 0, -10)), (.34, (-30, 0, 10)), (.50, (-28, 0, 0)), (.68, (-28, 0, 0)), (.80, (-6, 0, 0))],
                head=[(.14, (12, 0, 14)), (.26, (22, 0, 14)), (.34, (22, 0, -6)), (.52, (34, 0, 20)), (.66, (34, 0, -20)), (.80, (12, 0, 0))], LH=[(.12, (.24, -.44, 1.16, 0, 0, 0)), (.18, (.24, -.44, 1.18, 0, 0, 0)), (.27, (.36, -.04, 1.56, 20, 0, 0)), (.335, (.16, -.46, .74, -80, 0, 0)), (.42, (.30, -.38, .80, -60, 0, -14)), (.68, (.16, -.42, 1.06, -20, 0, -50)), (.80, (.44, -.34, 1.24, 10, 40, -10))],
                RH=[(.26, (-.40, .10, .92, -20, 0, 20)), (.34, (-.42, .08, 1.0, 20, 0, 0)), (.50, (-.18, -.42, 1.04, -20, 0, 50)), (.68, (-.18, -.42, 1.06, -20, 0, 50)), (.80, (-.44, -.34, 1.24, 10, -40, 10))], bomb=[(.04, 0), (.10, 1.15), (.325, 1.15), (.34, 0), (1, 0)], cloud=[(.32, 0), (.36, .8), (.48, 1.9), (.66, 2.1), (.80, 1.3), (.90, 0), (1, 0)], cloud2=[(.34, 0), (.40, .8), (.52, 1.5), (.68, 1.65), (.82, 1.0), (.92, 0), (1, 0)],
                FR=[(.20, BASE['FR']), (.27, (-.03, .0, .12, 10)), (.33, (-.05, .06, 0, 0)), (.90, (-.05, .06, 0, 0)), (.98, BASE['FR'])], eyes=[(.12, 1), (.15, .3), (.21, .3), (.25, 1)], mouth=[(.14, 1.3), (.3, 1.1), (.8, 1.4), (.9, 1.3)], brow=[(.14, (.016, 0)), (.33, (-.008, 6)), (.8, (.018, 0))])
def smoke(t):
    v = smoke_k(t); v['KS'] = (1 - ramp(t, .03, .10) + ramp(t, .44, .54), 1); return v
hit_k = keyed(hips=[(.22, (.02, .13, -.16, 8, 0, 16)), (.5, (0, .08, -.16, -4, 0, 6))], chest=[(.22, (10, 5, 14)), (.5, (-14, 0, 4))], head=[(.18, (30, 8, 20)), (.45, (8, -6, -10))], RH=[(.22, (-.46, -.24, 1.24, 10, -30, 0)), (.5, (-.36, -.28, 1.0, -30, 0, 10))], LH=[(.22, (.46, -.26, 1.20, 10, 30, 0)), (.5, (.36, -.28, .96, -30, 0, -10))], eyes=[(.12, .2), (.4, .2), (.5, 1)], brow=[(.2, (.020, -14)), (.6, (.01, -8))], mouth=[(.2, .7), (.6, .7)],
              FR=[(.08, BASE['FR']), (.16, (-.03, .18, .05, 0)), (.24, (-.03, .24, 0, 0)), (.66, (-.03, .24, 0, 0)), (.78, (-.03, .16, .04, 0)), (.90, BASE['FR'])])
LIE = .635
death_k = keyed(root=[(.36, Z6), (.54, (0, -.30, LIE - .05, 84, 0, 0)), (.60, (0, -.30, LIE + .06, 78, 0, 0)), (.68, (0, -.30, LIE - .03, 88, 0, 0)), (.76, (0, -.30, LIE, 86, 0, 0)), (1, (0, -.30, LIE, 86, 0, 0))], hips=[(.10, (0, .08, -.16, 4, 0, 14)), (.22, (.03, -.02, -.10, -10, 6, -10)), (.36, (0, .06, -.10, 6, -5, 0)), (.56, (0, 0, 0, -22, 0, 0)), (1, (0, 0, 0, -24, 0, 0))],
                chest=[(.10, (8, 0, 16)), (.24, (-16, 6, -8)), (.38, (10, -6, 0)), (.56, (14, 0, 0)), (1, (12, 0, 0))], head=[(.10, (28, 10, 16)), (.24, (10, -12, -14)), (.38, (24, 12, 0)), (.55, (-24, 0, 0)), (.64, (44, 0, 10)), (1, (50, 0, 24))], RH=[(.10, (-.44, -.26, 1.20, 0, -30, 0)), (.30, (-.52, -.10, 1.18, 0, -60, 0)), (.54, (-.50, -.26, 1.30, 10, -60, 0)), (.66, (-.46, .34, 1.36, 60, -20, 0)), (1, (-.46, .36, 1.34, 60, -20, 0))],
                LH=[(.10, (.44, -.26, 1.16, 0, 30, 0)), (.30, (.52, -.10, 1.24, 0, 60, 0)), (.54, (.50, -.26, 1.24, 10, 60, 0)), (.66, (.52, .28, 1.12, 50, 40, 0)), (1, (.52, .32, 1.10, 50, 40, 0))], FL=[(.14, BASE['FL']), (.19, (.05, -.12, .07, 0)), (.25, (.06, -.18, 0, 0)), (1, (.06, -.18, 0, 0))], FR=[(.24, BASE['FR']), (.30, (-.03, .20, .07, 0)), (.35, (-.03, .22, 0, 0)), (1, (-.03, .22, 0, 0))], free=[(.36, 0), (.48, 1), (1, 1)],
                TL=[(.36, Z3), (.54, (50, -10, 0)), (.66, (-24, -12, 0)), (1, (-20, -12, 0))], TR=[(.36, Z3), (.56, (70, 10, 0)), (.69, (-10, 14, 0)), (1, (-6, 14, 0))], KL=[(.36, 0), (.54, -30), (.68, -34), (1, -36)], KR=[(.36, 0), (.56, -10), (.70, -46), (1, -50)], AL=[(.4, 0), (.7, 20), (1, 20)], AR=[(.4, 0), (.7, 26), (1, 26)], sack=[(.36, (0, 0)), (.56, (-10, 0)), (.66, (4, 0)), (1, (0, 0))], eyes=[(.10, .3), (.2, 1), (.56, 1), (.66, .1), (1, .1)], brow=[(.12, (.02, -14)), (1, (.01, -10))], mouth=[(.12, .7), (.4, 1.2), (.7, .7), (1, .7)], tail=[(.5, 0), (.65, .7), (1, .7)])
def death(t):
    def post(p):
        k = ramp(t, .44, .54)                                                          # the daggers and the crown fall
        if k: b = bump(t, .60, .65, .70); place(p, 'knife_r', (-.66, lerp(.2, .46, k), lerp(1.0, .035, ramp(t, .46, .60) ** 1.6) + .06 * b), rz(40) * rx(88), k); place(p, 'knife_l', (.72, lerp(.1, .20, k), lerp(1.0, .035, ramp(t, .47, .62) ** 1.6) + .06 * b), rz(-150) * rx(88), k)
    return dict(death_k(t), post=post)
def sleep(t):
    """On her back with the sack for a pillow, one leg over the other, a foot that keeps time."""
    b = wave(t); s = wave(t, .3)
    def post(p):
        place(p, 'sack', (0, .33, .55), rz(0) * rx(28) * size(1)); p['loot'] = rx(4 * b)
        place(p, 'knife_l', (.52, -.12, .035), rz(20) * rx(88)); place(p, 'knife_r', (.62, -.16, .035), rz(34) * rx(88))
    return dict(root=(0, -.80, .165, 72, 0, 0), hips=(0, 0, 0, 6, 0, 0), chest=(-14 + 1.5 * b, 0, 0), head=(-24 - 2 * b, 0, 12), free=1.0, TL=(62, -4, 0), TR=(76, 26, 0), KL=-98, KR=-64, AL=24, AR=10 + 12 * wave(t, 0, 2), eyes=.12, brow=(.004 * b, 0), nose=5 * s, mouth=.9 + .15 * max(b, 0),
                RH=(-.10, -.205 - .010 * b, .98, -10, 0, 60), LH=(.12, -.215 - .010 * b, .92, -10, 0, -60), EL=(1, .1, .0), ER=(-1, .1, .0), tail=.6, post=post)
def eat(t):
    """An apple from the point of the dagger."""
    k = bump(t, .06, .28, .46) + bump(t, .52, .72, .92); ch = wave(t, 0, 8) * (1 - k); a = (1 if t < .28 else .86) if t < .72 else (.72 if t < .97 else 1)
    return dict(hips=(.012 * wave(t), .03, -.12, -7, 0, 0), chest=(-9 - 3 * k, 0, 8 * k), head=(13 - 6 * k + 3 * ch, 0, -8 + 10 * wave(t, .3) * (1 - k)), RH=mix((-.30, -.34, .92, -18, 10, 0), (-.40, -.37, 1.11, 0, 68, 10), k), LH=(.34, -.10, .90, -30, 0, 10), apple=a, KS=(1, 1), mouth=.85 + .6 * k + .15 * ch, eyes=1 - .8 * bump(t, .24, .30, .44) - .8 * bump(t, .68, .74, .90), nose=8 * k, brow=(.012 * k, 0))
def work(t):
    """Picks a padlock, ear close to it; it springs open and she grins."""
    op = ramp(t, .60, .63) * (1 - ramp(t, .90, .97)); w = wave(t, 0, 14) * (1 - ramp(t, .52, .58)) * ramp(t, .02, .08); tw = track(t, (0, 0), (.15, 25), (.28, -20), (.42, 30), (.58, 0), (.61, 60), (.9, 60), (1, 0)); joy = bump(t, .60, .68, .92); jump = .05 * bump(t, .60, .64, .70)
    return dict(hips=(0, .02, -.24 + jump + .10 * joy, -14 + 6 * joy, 0, 0), chest=(-16 + 14 * joy, 0, 6 - 6 * joy), head=(18 - 8 * joy, 16 * (1 - joy), 22 - 22 * joy), LH=mix((.12, -.44, 1.00, 0, 0, 0), (.12, -.46, 1.10, 0, 0, 0), joy), RH=mix((-.17 + .004 * w, -.48, 1.06 + .006 * w, tw * .4, 70, 0), (-.30, -.42, 1.16, 0, 20 + 20 * wave(t, 0, 8), 0), joy), KS=(0, .62), pad=1.15, shackle=op, eyes=1 - .55 * (1 - joy) * bump(t, .04, .3, .6), mouth=1 + .5 * joy, brow=(-.004 + .022 * joy, 0), nose=3 * w)
def carried(t):
    s, k = wave(t), wave(t, 0, 2); q = wave(t, .25, 2)
    return dict(root=(0, 0, .40, 0, 8 * s, 0), hips=(0, 0, 0, 6, 0, 6 * s), free=1.0, TL=(24 + 42 * k, -6, 0), TR=(24 - 42 * k, 6, 0), KL=-50 + 32 * k, KR=-50 - 32 * k, AL=-24, AR=-24, chest=(-2, 5 * s, 0), head=(14, -8 * s, 22 * s), RH=(-.44, -.22 - .10 * q, 1.32 + .12 * k, -10 + 30 * q, -24, 0), LH=(.44, -.22 + .10 * q, 1.32 - .12 * k, -10 - 30 * q, 24, 0), EL=(1, .3, -.4), ER=(-1, .3, -.4), brow=(.022, -12), mouth=1.2, loot=10 * k, sack=(6 * q, 6 * s), nose=6 * k)
def cheer(t):
    """Shakes the sack over her shoulders so that it rings, hips the one way, treasure the other."""
    s = wave(t); j = abs(s); q = wave(t, .25, 2)
    return dict(hips=(.075 * s, .02, -.11 + .06 * j, -4, -12 * s, 10 * s), chest=(2, 18 * s, 0), head=(10, -14 * s, -8 * s), RH=(-.38, -.20, 1.42 + .10 * s, 0, -20 + 20 * s, 0), LH=(.38, -.20, 1.42 - .10 * s, 0, 20 + 20 * s, 0), EL=(1, .2, -.3), ER=(-1, .2, -.3), FL=(.05, -.04, .13 * max(-s, 0), -24 * max(-s, 0)), FR=(-.05, -.04, .13 * max(s, 0), -24 * max(s, 0)), sack=(6 * q, -16 * s), loot=-22 * s, mouth=1.45, eyes=.35, brow=(.02, 0), nose=6 * q)
def spawn(t):
    """Down a rope from the dark above, a jump off, a look round."""
    z = track(t, (0, 2.5), (.34, .42), (.44, 0), (1, 0)) if t > .34 else lerp(2.5, .42, (t / .34) ** .8); on = 1 - ramp(t, .32, .40); land = bump(t, .41, .50, .64); look = track(t, (0, 0), (.58, 0), (.66, 44), (.74, 44), (.84, -40), (.90, -40), (1, 0))
    v = dict(root=(0, 0, z, 0, 0, 50 * wave(t, 0, 2) * on), hips=(0, .03 + .08 * on, -.13 - .20 * land + .06 * on, -10 - 6 * land + 6 * on, 0, 0), chest=(-13 - 12 * land + 8 * on, 0, 0), head=(26 + 4 * land - 14 * on, 0, look), free=on, TL=(64 + 6 * wave(t, 0, 5), 8, 0), TR=(50 - 6 * wave(t, 0, 5), -8, 0), KL=-92, KR=-78, AL=-10, AR=-10, RH=mix(BASE['RH'], (-.035, -.30, 1.46, 0, -80, 0), on), LH=mix(BASE['LH'], (.035, -.30, 1.32, 0, 80, 0), on), EL=(.9, .1, -.5), ER=(-.9, .1, -.5),
             rope=1.0 if t < .56 else 0.0, ropez=4.0 * ramp(t, .38, .56), KS=(1 - on, 1 - on), eyes=1 - .5 * land, brow=(.012 * on, 0))
    return v

clip('idle', 4.0, idle)
clip('walk', 1.0, walk, speed=.46 / (.56 * 1.0))
clip('run', .50, run, speed=.74 / (.40 * .50))
clip('attack_a', 1.15, stab); clip('attack_b', 1.4, throw); clip('special', 2.2, smoke)
clip('hit', .45, hit_k); clip('death', 1.8, death); clip('sleep', 3.4, sleep); clip('eat', 2.6, eat)
clip('work', 3.4, work); clip('carried', 1.0, carried); clip('cheer', .9, cheer); clip('spawn', 2.0, spawn)
m.attack('attack_a', 'Stab combo', 'melee', [.23, .46, .78], 1.2, '#ff9cc4', about='Right, left, and a cut with both daggers.')
m.attack('attack_b', 'Thrown dagger', 'projectile', .73, 7, STEEL, bone='knife_r', at=(-G[0], G[1], 1.0), effect='poison', about='Shows off with it first. There is always one more dagger.')
m.attack('special', 'Smoke bomb', 'area', .75, 0, SMOKE, effect='blind', radius=2.2, bone='root', at=(0, -.35, .1), about='Blinds all in the cloud; she herself cannot be hit until 1.7 s.')
check()
m.done()
