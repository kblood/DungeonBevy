"""Chestnapper: the vault guard. A greedy old treasure chest on lion-claw furniture legs, with a mouth full of teeth and coins,
a very long tongue, a stolen crown, a string of pearls between its teeth and the axe of somebody who tried."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
import numpy as np

WOOD, GOLD, IRON, MAW, TOOTH, TONGUE, COIN = ('#8c4527', '#7a3820', '#9b5230'), '#e2a63a', '#544b5e', '#3d1030', '#f6e8c4', '#d8407f', '#ffc83d'
m = Model('chestnapper', 'Chestnapper', height=1.0, side='dungeon', about='Guards the vault. Sits as still as furniture until somebody touches the gold.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('body', (0, 0, .30), (0, 0, .55), 'root')
m.bone('lid', (0, .29, .60), (0, -.29, .62), 'body')
EL, ER = (.175, -.262, .835), (-.170, -.262, .815)
for s, e, r in (('l', EL, .125), ('r', ER, .100)):
    m.bone('eye_' + s, e, (e[0], e[1] - .1, e[2]), 'lid'); m.bone('blink_' + s, e, (e[0], e[1], e[2] + .1), 'eye_' + s)
    m.bone('brow_' + s, (e[0], e[1] - .03, e[2] + r + .01), (e[0] * 1.5, e[1], e[2] + r + .02), 'lid')
m.bone('crown', (-.20, .06, .845), (-.23, .07, .97), 'lid')
m.bone('lock', (0, -.335, .625), (0, -.34, .50), 'lid')
m.bone('beads', (-.24, -.32, .585), (-.24, -.35, .40), 'body')
TP = [Vector(p) for p in ((.02, .12, .555), (.07, -.06, .570), (.12, -.22, .600), (.165, -.36, .590), (.19, -.435, .490), (.20, -.445, .375), (.20, -.455, .260), (.20, -.51, .165), (.20, -.60, .150))]
for i in range(8): m.bone(f'tongue{i}', TP[i], TP[i + 1], f'tongue{i - 1}' if i else 'body')
for n, y in (('f', -1), ('b', 1)):
    m.bones_lr('leg' + n, (.27, .17 * y, .30), (.40, .24 * y, .20), 'body')
    m.bones_lr('shin' + n, (.40, .24 * y, .20), (.365, .235 * y, .055), 'leg' + n)
    m.bones_lr('foot' + n, (.365, .235 * y, .055), (.385, .235 * y - .12, .04), 'shin' + n)
m.bone('tipcoin', (.20, -.585, .165), (.20, -.585, .23), 'tongue7', hidden=True)
m.bone('goblet', (0, -.18, .62), (0, -.18, .75), 'root', hidden=True)
m.bone('pile_a', (.27, -.66, 0), (.27, -.66, .1), 'root', hidden=True)
m.bone('pile_b', (-.27, -.66, 0), (-.27, -.66, .1), 'root', hidden=True)
m.bone('chomp', (0, -.42, .60), (0, -.42, .75), 'body', hidden=True)
m.bone('trail', (0, -.05, .52), (0, -.05, .62), 'root', hidden=True)
for n in 'abc': m.bone('spray_' + n, (0, -.34, .66), (0, -.34, .8), 'root', hidden=True)
m.bone('spill', (0, -.40, 0), (0, -.40, .15), 'root', hidden=True)

# ---- shapes of its own
def hexa(bone, lo, hi, color, **kw):
    """Eight corners: lower and upper ring, both counter-clockwise from above."""
    m.raw(list(lo) + list(hi), [[3, 2, 1, 0], [4, 5, 6, 7]] + [[i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i] for i in range(4)], bone, color, **kw)
def rect(x, y, z):
    (x0, x1), (y0, y1) = sorted(x), sorted(y); return [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)]
def slab(bone, x0, x1, a, b, th, color, **kw):
    """Bar along X whose outer face runs from a to b (points y, z, going front to back over the top); th: thickness inwards."""
    d = Vector((b[0] - a[0], b[1] - a[1], 0)).normalized(); n = Vector((d.y, -d.x)) * th
    q = [(a[0], a[1]), (b[0], b[1]), (b[0] + n.x, b[1] + n.y), (a[0] + n.x, a[1] + n.y)]
    m.raw([(x0, y, z) for y, z in q] + [(x1, y, z) for y, z in q], [[0, 1, 2, 3], [7, 6, 5, 4]] + [[i, 4 + i, 4 + (i + 1) % 4, (i + 1) % 4] for i in range(4)], bone, color, **kw)
def coin(bone, at, r, rot=None, glow=0, seg=7): m.lathe(bone, at, [(r, -.011), (r, .011)], COIN, seg=seg, rot=rot, **(dict(glow=glow) if glow else dict(metal=True)))

def cone(b, base, tip, r, color, seg=4, **kw):
    """Cheap open cone whose foot is buried in something: teeth, claws, thorns."""
    base, tip = Vector(base), Vector(tip); d = (tip - base).normalized(); s = d.cross(Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))).normalized(); n = d.cross(s)
    m.raw([base + (s * cos(2 * pi * i / seg) + n * sin(2 * pi * i / seg)) * r for i in range(seg)] + [tip], [[i, (i + 1) % seg, seg] for i in range(seg)], b, color, **kw)

# ---- box, wider at the top
def hx(z): return .375 + .045 * (z - .23) / .34
def hy(z): return .250 + .045 * (z - .23) / .34
for i in range(3):
    z0, z1 = .23 + i * .113, .23 + (i + 1) * .113 - .005; e = .006 * (i % 2)
    for s in (-1, 1):
        for a, b, c in ((-1, .10, 0), (.115, 1, 1)) if i != 1 else ((-1, -.25, 2), (-.235, 1, 0)):                 # planks front and back
            hexa('body', *(rect((a * hx(z), b * hx(z)), (s * (hy(z) + e), s * (hy(z) - .05)), z) for z in (z0, z1)), WOOD[(i + c) % 3])
        hexa('body', *(rect((s * (hx(z) + e), s * (hx(z) - .05)), (-hy(z), hy(z)), z) for z in (z0, z1)), WOOD[(i + 1) % 3])
hexa('body', rect((-.36, .36), (-.235, .235), .222), rect((-.37, .37), (-.24, .24), .30), '#4a2418')
hexa('body', rect((-.375, .375), (-.25, .25), .49), rect((-.375, .375), (-.25, .25), .535), MAW)
for sx in (-1, 1):
    for sy in (-1, 1):                                                                                            # brass corners and straps
        for zz in ((.215, .30), (.47, .578)):
            hexa('body', *(rect((sx * (hx(z) + .02), sx * (hx(z) - .062)), (sy * (hy(z) + .02), sy * (hy(z) - .062)), z) for z in zz), GOLD, metal=True)
        hexa('body', *(rect((sx * .235 - .035, sx * .235 + .035), (sy * (hy(z) + .014), sy * (hy(z) - .03)), z) for z in (.215, .575)), IRON, metal=True)
    m.tube([(sx * .425, -.10, .46), (sx * .475, -.10, .43), (sx * .50, 0, .385), (sx * .475, .10, .43), (sx * .425, .10, .46)], .018, IRON, 'body', seg=5, metal=True)   # handles
    hexa('body', rect((sx * .36, sx * .428), (-.30, .30), .558), rect((sx * .36, sx * .432), (-.305, .305), .588), GOLD, metal=True)
    hexa('body', rect((-.40, .40), (sx * .245, sx * .303), .558), rect((-.40, .40), (sx * .245, sx * .306), .586), GOLD, metal=True)
hexa('body', rect((-.095, .095), (-.318, -.27), .40), rect((-.115, .115), (-.330, -.28), .555), GOLD, metal=True)             # lock plate
m.ball('body', (0, -.325, .495), (.026, .012, .026), '#1c0a14', seg=7, rings=4); m.spike('body', (0, -.322, .495), (0, -.320, .425), .022, '#1c0a14', seg=4)
m.raw([(.505, .01, .39), (.53, .045, .26), (.535, .0, .21), (.53, -.05, .265)], [[0, 1, 2, 3], [3, 2, 1, 0]], 'body', '#f0e2b8'); m.ball('body', (.535, 0, .265), (.008, .02, .02), '#c02f3a', seg=6, rings=3)   # sales tag with a seal

# ---- lid: a barrel of slats
arc = [(-.305, .600), (-.312, .655)] + [(-.305 * cos(pi * i / 7), .665 + .20 * sin(pi * i / 7)) for i in range(1, 7)] + [(.312, .655), (.305, .600)]
def wide(p): return p[0] * 1.05, .60 + (p[1] - .60) * 1.05
for i, (a, b) in enumerate(zip(arc, arc[1:])):
    e = .004 * (i % 2); slab('lid', -.40 - e, .40 + e, a, b, .05, WOOD[(i * 2) % 3])
    for x in (-.235, .235): slab('lid', x - .036, x + .036, wide(a), wide(b), .03, IRON, metal=True)
for s in (-1, 1):                                                                                                  # ends
    n = len(arc); v = [(s * .385, y * .96, z - .006) for y, z in arc] + [(s * .34, y * .94, z - .01) for y, z in arc]
    f = [list(range(n)), list(range(2 * n - 1, n - 1, -1))] + [[n + i, n + (i + 1) % n, (i + 1) % n, i] for i in range(n)]
    m.raw(v, f if s < 0 else [q[::-1] for q in f], 'lid', WOOD[1])
    hexa('lid', rect((s * .36, s * .432), (-.315, .305), .592), rect((s * .36, s * .428), (-.315, .305), .628), GOLD, metal=True)
hexa('lid', rect((-.42, .42), (-.330, -.27), .592), rect((-.42, .42), (-.326, -.27), .632), GOLD, metal=True)
hexa('lid', rect((-.36, .36), (-.28, .27), .604), rect((-.35, .35), (-.27, .26), .640), MAW)
for x in (-.235, .235):
    for y, z in ((-.12, .875), (.12, .875), (.27, .79)): m.ball('lid', (x, y, z), (.020, .020, .012), '#fff0b0', seg=4, rings=3, metal=True)
# ---- teeth
for x, l in ((-.33, .10), (-.235, .075), (-.14, .115), (-.045, .08), (.05, .095), (.30, .115), (.375, .08)): cone('body', (x, -.275, .575), (x + .008, -.292, .59 + l), .038, TOOTH, seg=5)
for x, l in ((-.375, .13), (-.285, .09), (-.09, .095), (.0, .085), (.095, .13), (.245, .10), (.345, .145)): cone('lid', (x, -.312, .610), (x * .98, -.325, .595 - l), .040, TOOTH, seg=5)
for s in (-1, 1):
    for y, l in ((-.17, .08), (-.05, .10), (.08, .07)): cone('body', (s * .385, y, .575), (s * .392, y, .585 + l), .034, TOOTH, seg=5)
    for y, l in ((-.23, .11), (-.11, .08), (.02, .10), (.14, .06)): cone('lid', (s * .405, y, .61), (s * .415, y, .595 - l), .034, TOOTH, seg=5)
cone('lid', (-.185, -.313, .615), (-.183, -.328, .46), .045, '#ffd34d', seg=5, metal=True)                          # a gold tooth
# ---- hoard inside
for i, (x, y, a, b) in enumerate(((-.25, -.08, 20, 10), (-.15, .08, -14, 22), (.25, .06, 10, -24), (-.30, .12, 30, 0), (.30, -.10, 22, 14), (.12, .16, -30, 8), (-.06, .17, 24, 30), (-.10, -.12, 8, -12), (.22, .17, 35, 20))):
    coin('body', (x, y, .555 + .012 * (i % 3)), .062, rx(a) * ry(b), glow=.9 if i % 2 else 0)
m.ball('body', (-.21, .02, .575), .04, '#e8385a', seg=6, rings=4, glow=1.4); m.ball('body', (.17, .02, .575), .034, '#4ad9d0', seg=6, rings=4, glow=1.4)
# ---- eyes
for s, e, r in (('l', EL, .125), ('r', ER, .100)):
    k = 1 if s == 'l' else -1
    m.ball('eye_' + s, e, r, '#c8ff6a', seg=10, rings=7, glow=1.3)
    m.ball('eye_' + s, (e[0] - k * .014, e[1] - r * .91, e[2] + .004), (r * .26, r * .12, r * .60), '#1a0812', seg=7, rings=5)
    m.lathe('blink_' + s, e, [(r * 1.14, -.004), (r * 1.0, r * .56), (r * .58, r * .99), (r * .1, r * 1.14)], WOOD[2], seg=10, rot=rx(38) * ry(-12 * k))
    m.tube([(e[0] - k * r * .95, e[1] - r * .55, e[2] + r * .78), (e[0], e[1] - r * .45, e[2] + r * 1.18), (e[0] + k * r * 1.25, e[1] + r * .1, e[2] + r * 1.05)], [.020, .030, .012], '#6d6478', 'brow_' + s, seg=5, metal=True)
# ---- crown, padlock, pearls, axe
cr = ry(-14) * rx(-6); c0 = Vector((-.205, .06, .835))
m.lathe('crown', c0, [(.088, 0), (.096, .065)], '#ffd34d', seg=10, rot=cr, metal=True, squash=.95)
for i in range(5):
    a = 2 * pi * i / 5 - pi / 2; d = Vector((cos(a), sin(a) * .95, 0)); cone('crown', c0 + cr.q @ (d * .082 + Vector((0, 0, .055))), c0 + cr.q @ (d * .115 + Vector((0, 0, .15))), .046, '#ffd34d', seg=4, metal=True)
    m.ball('crown', c0 + cr.q @ (d * .117 + Vector((0, 0, .155))), .017, '#e8385a', seg=5, rings=3, glow=1.6)
m.tube([(-.035, -.340, .56), (-.035, -.345, .61), (0, -.348, .632), (.035, -.345, .61), (.035, -.340, .56)], .012, IRON, 'lock', seg=5, metal=True)
m.box('lock', (0, -.352, .515), (.115, .045, .10), IRON, metal=True, bevel=.3); m.ball('lock', (0, -.378, .515), (.016, .008, .022), '#120810', seg=5, rings=3)
for i in range(6): m.ball('beads', (-.24 - .012 * sin(i * 1.3), -.338 - .003 * i, .565 - i * .036), .022, '#f4efe6', seg=6, rings=3)
m.ball('beads', (-.245, -.36, .335), (.030, .022, .038), '#3fe0c8', seg=6, rings=4, glow=1.8)
ax, ad = Vector((.17, .16, .82)), Vector((.42, .60, .62)).normalized()
m.tube([ax - ad * .06, ax + ad * .19, ax + ad * .40], [.017, .017, .021], '#b98448', 'lid', seg=6); m.ball('lid', ax + ad * .41, .027, '#c02f3a', seg=6, rings=4)
_b = Vector((-.8, .2, .2)); _b = (_b - ad * _b.dot(ad)).normalized(); _n = ad.cross(_b)                                    # axe head bitten into the lid
aq = Pose(Matrix((_b, _n, ad)).transposed().to_quaternion())
m.plate('lid', [(-.05, -.03), (.03, -.035), (.13, -.10), (.16, .0), (.13, .09), (.03, .045), (-.05, .04)], .05, '#b9c2cc', at=ax + ad * .05, rot=aq, metal=True)
# ---- tongue and legs
m.tube([TP[0], TP[1], TP[2], (TP[2] + TP[3]) / 2, TP[3], (TP[3] + TP[4]) / 2, TP[4], TP[5], TP[6], TP[7], TP[7].lerp(TP[8], .6), TP[8]],
       [(.075, .030), (.085, .034), (.085, .034), (.084, .033), (.083, .033), (.082, .032), (.080, .031), (.076, .029), (.074, .028), (.072, .027), (.055, .022), (.012, .008)],
       '#ff7fa8', [f'tongue{i}' for i in range(8)], seg=8, color2=TONGUE, up=(1, 0, 0))
for n, y in (('f', -1), ('b', 1)):
    m.tube([(.29, .18 * y, .29), (.375, .23 * y, .245), (.402, .245 * y, .19), (.375, .235 * y, .11), (.365, .235 * y, .05)], [.055, .072, .064, .041, .045], GOLD, [f'leg{n}_l', f'shin{n}_l'], seg=6, mirror=True, metal=True)
    m.ball(f'foot{n}_l', (.37, .235 * y - .035, .042), (.075, .085, .042), GOLD, seg=8, rings=4, mirror=True, metal=True)
    for i in (-1, 0, 1):
        m.ball(f'foot{n}_l', (.37 + i * .046, .235 * y - .098, .030), (.029, .038, .030), '#f2c25a', seg=6, rings=3, mirror=True, metal=True)
        cone(f'foot{n}_l', (.37 + i * .050, .235 * y - .112, .032), (.37 + i * .058, .235 * y - .165, .006), .019, TOOTH, seg=4, mirror=True)
# ---- props and effects
coin('tipcoin', (.20, -.585, .172), .060, rx(12))
m.lathe('goblet', (0, -.18, .56), [(.05, 0), (.018, .02), (.018, .06), (.065, .085), (.075, .16)], '#ffd34d', seg=6, metal=True); m.ball('goblet', (0, -.252, .69), .02, '#e8385a', seg=5, rings=3, glow=1.5)
for b, x, n in (('pile_a', .27, 4), ('pile_b', -.27, 6)):
    for i in range(n): coin(b, (x + .012 * sin(i * 2.1), -.66 + .012 * cos(i * 1.7), .014 + i * .025), .066, seg=6)
    for i in range(2): coin(b, (x + .13 * cos(i * 2.2 + x), -.66 + .12 * sin(i * 2.2 + x), .014), .058, seg=6)
for i in range(7):
    a = pi * i / 6 + pi; e = Vector((cos(a) * 1.25, -.25, sin(a) * .5 * (1 if i % 2 else -1))); m.spike('chomp', Vector((0, -.42, .60)) + e * .26, Vector((0, -.42, .60)) + e * .44, .035, '#fff0b0', seg=4, glow=2.4)
v, f = [], []
for i in range(13):
    a = math.radians(-60 + 10 * i); w = .17 * sin(pi * (i + .6) / 13.2)
    for r, z in ((1.34, .52), (1.34 - w, .55)): v.append((r * sin(a), -.05 - r * cos(a), z))
for i in range(12): q = [2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1]; f += [q, q[::-1]]
m.raw(v, f, 'trail', '#ff6fa8', glow=.8)
for n, o in (('a', 0), ('b', 1.3), ('c', 2.6)):
    for i in range(4):
        a = i * 2.4 + o; q = .03 + .028 * i; coin('spray_' + n, (q * 1.4 * cos(a), -.34 - .10 * ((i * 2 + 1) % 5) / 2, .66 + q * sin(a)), .052, rx(40 * i + 20) * ry(50 * i), glow=1.0 if i % 2 else 0, seg=6)
for i in range(11):
    a = i * 2.4; q = .055 * math.sqrt(i) * 1.5; coin('spill', (q * cos(a) * 1.7 - .04, -.52 + q * sin(a) * .9, .016 + .018 * max(0, 3 - i // 3)), .058, rx(9 * (i % 3) - 6) * ry(8 * (i % 4) - 9), glow=.8 if i % 4 == 0 else 0, seg=6)

# ---------- posing help ----------
def _frames(pts):
    out, side = [], Vector((1, 0, 0))
    for a, b in zip(pts, pts[1:]):
        d = (b - a).normalized(); s = side - d * side.dot(d); side = s.normalized() if s.length > 1e-4 else side; n = d.cross(side)
        out.append(Matrix((side, n, d)).transposed())
    return out
FR = _frames(TP)
def tongue(p, pts):
    """Lays the tongue along nine points given in the rest frame of the body; it may stretch."""
    pts = [Vector(q) for q in pts]; last = Matrix()
    for i, (r, w) in enumerate(zip(FR, _frames(pts))):
        M = Matrix.Translation(pts[i]) @ (w @ r.transposed()).to_4x4() @ Matrix.Translation(-TP[i])
        L = last.inverted() @ M; p[f'tongue{i}'] = Pose(L.to_quaternion(), (L @ TP[i]) - TP[i]); last = M
    return p
def mix(a, b, k): return [Vector(x).lerp(Vector(y), k) for x, y in zip(a, b)]
def keys(t, *ks):
    if t <= ks[0][0]: return ks[0][1]
    for (t0, a), (t1, b) in zip(ks, ks[1:]):
        if t <= t1: return mix(a, b, smooth((t - t0) / (t1 - t0)))
    return ks[-1][1]
IN = [(.0, .16, .555), (.0, .09, .565), (.01, .02, .575), (.02, -.05, .580), (.03, -.11, .585), (.03, -.16, .590), (.03, -.20, .593), (.03, -.23, .596), (.03, -.255, .600)]
def fan(h, L, curl, z=.60, arch=.0, end=0.0):
    """Out of the mouth and away: heading h (0 forward, + to its left), length, side curl in degrees, arch up and height of the end."""
    pts = [Vector((0, .10, .565)), Vector((.0, -.10, .60)), Vector((.05 * sin(math.radians(h)), -.30, .625))]
    for i in range(6):
        k = (i + 1) / 6; a = math.radians(h + curl * k); q = pts[-1]; pts.append(Vector((q.x + sin(a) * L / 6, q.y - cos(a) * L / 6, lerp(z, z + end, k) + arch * sin(pi * k))))
    return pts
def loll(sw=0.0, up=0.0, out=0.0):
    """Hanging over the lip: sw swings the hanging part sideways, up lifts its end, out pushes it from the box."""
    r = []
    for i, q in enumerate(TP):
        k = max(0, i - 3) / 5; r.append(q + Vector((sw * k * k, -out * k, up * k ** 1.5 + abs(sw) * .25 * k * k)))
    return r
NAMES = [('f', 'l', 1), ('f', 'r', -1), ('b', 'l', 1), ('b', 'r', -1)]
def feet(p, **off):
    """fl, fr, bl, br or all = (x outwards, y, z, tilt) from where the foot stands."""
    for n, s, k in NAMES:
        x, y, z, a = off.get(n + s, off.get('all', (0, 0, 0, 0))); l = f'shin{n}_{s}'
        m.reach(p, f'leg{n}_{s}', l, m.bones[l][1] + Vector((x * k, y, z)), (k, -.35 if n == 'f' else .35, .25), last=f'foot{n}_{s}', last_pose=rx(a))
    return p
def legs(phases): return [dict(u=f'leg{n}_{s}', l=f'shin{n}_{s}', f=f'foot{n}_{s}', phase=q, bend=(k, -.35 if n == 'f' else .35, .25)) for (n, s, k), q in zip(NAMES, phases)]
TROT, BOUND = legs((0, .5, .5, 0)), legs((0, .12, .5, .62))
_np = {}
def ground(p, k=1.0):
    """Lifts the whole model so that nothing is under the floor, and lets it down on the floor by k."""
    if not _np:
        ix = {b: i for i, b in enumerate(m.order)}; keep = [i for i, w in enumerate(m.w) if not set(w) & m.hidden]; W = np.zeros((len(keep), len(ix)))
        for n, i in enumerate(keep):
            for b, x in m.w[i].items(): W[n, ix[b]] = x / sum(m.w[i].values())
        _np.update(W=W, V=np.array([[*m.v[i], 1] for i in keep]))
    d = m.deltas(p); low = float((_np['W'] * (_np['V'] @ np.array([list(d[b][2]) for b in m.order]).T)).sum(1).min())
    return merge(p, {'root': move(0, 0, -low if low < 0 else -low * k)})
def ring(t, t0, f, d): return sin(2 * pi * f * (t - t0)) * math.exp(-d * (t - t0)) if t > t0 else 0.0
def eyes(shut=0.0, angry=0.0, look=(0, 0), big=1.0):
    """angry > 0: brows low in the middle; < 0: lifted. look: degrees to its left, and up."""
    p = {}
    for s, k in (('l', 1), ('r', -1)): p['eye_' + s] = rz(look[0]) * rx(look[1]) * size(big); p['blink_' + s] = rx(-114 * shut); p['brow_' + s] = ry(-angry * k) * move(0, 0, -.0010 * angry if angry > 0 else -.0016 * angry)
    return p
def gear(sw=0.0, fwd=0.0, cr=0.0): return {'lock': ry(sw) * rx(fwd), 'beads': ry(sw * .8) * rx(fwd * .7), 'crown': ry(cr)}
OPEN = 11                                                                                              # how far the mouth stands open at rest

# ---------- clips ----------
def idle(t):
    b = wave(t); q = bump(t, .60, .63, .67); g = track(t, (0, 0), (.15, 0), (.22, 16), (.42, 16), (.50, -15), (.76, -15), (.84, 0), (1, 0))
    p = merge({'body': move(0, 0, -.018 + .010 * b) * rz(2.5 * wave(t, .1)) * ry(1.2 * wave(t, .3)), 'lid': rx(OPEN + 2.5 * wave(t, -.08))}, eyes(.05 + .95 * q, 8, (g, 3 * b)), gear(5 * wave(t, .1), 2 * b, 2 * wave(t, -.1)))
    return feet(tongue(p, loll(.05 * wave(t, .05), .02 * wave(t, .2, 2), .02)))
def walk(t):
    u = wave(t, .1, 2)
    p = merge({'body': move(.018 * wave(t), 0, -.022 + .015 * u) * ry(6 * wave(t)) * rz(5 * wave(t, .25)) * rx(2 * wave(t, .3, 2)), 'lid': rx(OPEN - 1 + 5 * wave(t, -.1, 2))}, eyes(.05, 10, (-6 * wave(t, .25), 0)), gear(-14 * wave(t, -.1), 8 * wave(t, .0, 2), -5 * wave(t, -.12)))
    return m.step(tongue(p, loll(-.11 * wave(t, -.12), .04 * wave(t, -.15, 2), .03)), t, TROT, .25, .065, .6)
def run(t):
    u = wave(t, .05); v = wave(t, -.12)
    p = merge({'body': move(0, 0, -.022 + .034 * wave(t, .30)) * rx(7 * u) * ry(3 * wave(t, .2)), 'lid': rx(OPEN + 12 + 13 * v)}, eyes(0, 20, (0, -3), 1.05), gear(8 * wave(t, .1, 2), 26 * v, 6 * v))
    # the tongue streams back along its left side like a flag
    s = [(.02, .12, .555), (.10, -.04, .59), (.24, -.17, .63), (.40, -.20, .64), (.52, -.10, .60), (.57, .05, .57), (.60, .20, .56), (.62, .35, .55), (.64, .50, .54)]
    s = [Vector(q) + Vector((.03 * wave(t, -.1 * i, 2), 0, (.018 * i) * wave(t, -.13 * i, 1))) * (i > 2) for i, q in enumerate(s)]
    return m.step(tongue(p, s), t, BOUND, .29, .11, .42)
def snap(t):
    o = track(t, (0, OPEN), (.12, OPEN - 6), (.34, 64), (.42, 70), (.50, -1), (.56, 7), (.62, 0), (.8, 4), (1, OPEN)); w = ring(t, .50, 8, 9)
    y = track(t, (0, 0), (.34, .13), (.40, .13), (.50, -.42), (.66, -.42), (.88, 0), (1, 0)); z = track(t, (0, -.018), (.34, -.09), (.45, .13), (.51, -.07), (.62, -.04), (.70, -.05), (.79, .05), (.88, -.05), (1, -.018))
    a = track(t, (0, 0), (.34, 12), (.41, 10), (.50, -13), (.62, -7), (.85, 0), (1, 0))
    p = merge({'body': move(0, y, z) * rx(a) * ry(5 * w), 'lid': rx(o)}, eyes(track(t, (0, .05), (.3, -.1), (.47, .0), (.51, .9), (.60, .85), (.72, .05), (1, .05)), 24 * bump(t, .02, .35, .9) + 8, (0, 0), 1 + .12 * bump(t, .1, .4, .5)), gear(26 * w, 20 * w - a, 14 * w))
    if .48 < t < .66: p['chomp'] = size(track(t, (.48, .3), (.54, 1.15), (.60, 1), (.66, .01)))
    tongue(p, keys(t, (0, loll()), (.24, IN), (.76, IN), (.96, loll()), (1, loll())))
    hop = lambda d: (track(t, (0, 0), (.41 + d, 0), (.50 + d * .5, -.42), (.70 + d, -.42), (.86 + d, 0), (1, 0)), .13 * bump(t, .40 + d, .45 + d, .51 + d) + .07 * bump(t, .70 + d, .78 + d, .87 + d))
    f, b = hop(0), hop(.035); return feet(p, fl=(.03, f[0], f[1], 22 * bump(t, .4, .45, .5)), fr=(.03, f[0], f[1], 22 * bump(t, .4, .45, .5)), bl=(0, b[0], b[1], -25 * bump(t, .41, .46, .53)), br=(0, b[0], b[1], -25 * bump(t, .41, .46, .53)))
def whip(t):
    yaw = track(t, (0, 0), (.34, 28), (.40, 30), (.56, -34), (.66, -28), (.9, 0), (1, 0)); o = track(t, (0, OPEN), (.20, 40), (.34, 48), (.54, 34), (.70, 30), (.84, 6), (.9, 14), (1, OPEN)); w = ring(t, .56, 6, 8)
    back = [(.0, .12, .56), (.02, -.05, .60), (.08, -.22, .66), (.24, -.36, .74), (.42, -.40, .90), (.56, -.32, 1.06), (.62, -.16, 1.14), (.58, .02, 1.12), (.50, .12, 1.04)]
    if t < .38: c = keys(t, (0, loll()), (.14, loll(.05, .12, .10)), (.34, back), (.38, back))
    elif t < .66:
        h = track(t, (.38, 62), (.44, 42), (.56, -40), (.66, -52)); cu = track(t, (.38, 95), (.46, 75), (.53, -5), (.60, -70), (.66, -80)); L = track(t, (.38, .55), (.48, 1.22), (.56, 1.25), (.66, .95))
        c = mix(back, fan(h, L, cu, .60, .05, -.06), ramp(t, .38, .45))
    else: c = keys(t, (.66, fan(-52, .95, -80, .60, .05, -.06)), (.80, loll(-.10, .10, .10)), (.92, loll(.05, 0, .0)), (1, loll()))
    p = merge({'body': move(.03 * yaw / 30, 0, -.018 - .015 * bump(t, .05, .4, .95)) * rz(yaw) * ry(-yaw * .28) * rx(5 * bump(t, .1, .36, .5)), 'lid': rx(o + 6 * w) * rz(-yaw * .08)}, eyes(track(t, (0, .05), (.3, .0), (.5, .3), (.7, .05)), 8 + 14 * bump(t, .05, .4, .9), (-yaw * .5, 0)), gear(-yaw * .7 + 20 * w, 10 * w, -yaw * .3))
    if .44 < t < .62: p['trail'] = rz(track(t, (.44, 45), (.56, -12), (.62, -20))) * size(track(t, (.44, .75), (.52, 1), (.58, 1), (.62, .01)))
    return feet(tongue(p, c), fl=(.02 * bump(t, .1, .35, .9), -.03 * bump(t, .1, .35, .9), 0, 0), fr=(.03 * bump(t, .1, .5, .9), 0, 0, 0))
def spray(t):
    g = bump(t, .0, .30, .40); r = track(t, (0, 0), (.30, 1), (.36, 1), (.44, 0), (1, 0)); on = ramp(t, .38, .44) * (1 - ramp(t, .80, .86)); s = wave(t, 0, 12) * on; k = abs(wave(t, 0, 5)) * on; w = ring(t, .84, 7, 14)
    turn = track(t, (0, 0), (.40, 0), (.48, 17), (.62, -17), (.78, 14), (.88, 0), (1, 0))
    p = merge({'body': move(.010 * s, .05 * r + .05 * k, -.018 + .05 * r - .02 * on) * rx(26 * r + 3 * on + 5 * k) * rz(turn) * size(1 + .07 * g),
               'lid': rx(track(t, (0, OPEN), (.12, 2), (.32, 0), (.42, 62), (.78, 56), (.86, -1), (.92, 5), (1, OPEN)) + 7 * k)}, eyes(track(t, (0, .05), (.15, .6), (.32, .75), (.42, -.1), (.8, -.1), (.86, .8), (1, .05)), 8 + 10 * on - 24 * g, (0, 0), 1 + .16 * on), gear(18 * s, 30 * k, 8 * s + 10 * w))
    tongue(p, keys(t, (0, loll()), (.18, IN), (.40, IN), (.48, loll(.0, .08, .06)), (.78, loll(-.04, .05, .06)), (.90, loll()), (1, loll())))
    for i, n in enumerate('abc'):
        c = (t - .40 - i * .055) / .165
        if c > 0 and t < .86 + i * .02:
            c -= int(c); a = math.radians(turn + 5 * (i - 1)); d = 1.35 * c
            p['spray_' + n] = move(sin(a) * d, -cos(a) * d, .12 * sin(pi * c) - .22 * c * c) * rx(200 * c) * size(track(c, (0, .35), (.5, 1.35), (.85, 1.5), (1, .3)))
    q = .15 * r; j = .03 * r * wave(t, 0, 9); return feet(p, fl=(0, -.05 * r, q + j, 26 * r), fr=(0, -.05 * r, q - j, 26 * r))
def hit(t):
    k = track(t, (0, 0), (.2, 1), (.5, .5), (1, 0)); w = ring(t, .05, 3.2, 3) * (1 - ramp(t, .7, 1))
    p = merge({'body': move(0, .09 * k, -.018 + .03 * k) * rx(13 * k) * rz(12 * k) * ry(6 * w), 'lid': rx(OPEN + 24 * k + 12 * w)}, eyes(.05 + .8 * bump(t, 0, .2, .6), 8 - 30 * k), gear(34 * w, 24 * w, 24 * w))
    return feet(tongue(p, loll(.16 * w, .16 * k, .12 * k)), fl=(.02 * k, .03 * k, .06 * k, 15 * k), fr=(0, 0, 0, 0))
def death(t):
    k = ramp(t, .26, .46); s = wave(t, 0, 5) * bump(t, 0, .12, .34); w = ring(t, .46, 5, 8); e = ramp(t, .62, .92)
    p = merge({'body': move(0, 0, track(t, (0, -.018), (.12, .05), (.26, .02), (.46, -.212), (.53, -.17), (.60, -.212), (1, -.212))) * rx(8 * bump(t, 0, .14, .35) - 5 * k) * ry(5 * s + 4 * k) * rz(6 * s - 9 * k),
               'lid': rx(track(t, (0, OPEN), (.14, 40), (.28, 22), (.46, 76), (.58, 60), (.66, 58), (.80, 16), (.85, 23), (.91, 15), (1, 15)) + 4 * w)}, eyes(track(t, (0, .05), (.2, .0), (.6, .35), (.92, 1)), -20 + 8 * e, (12 * s, 0)), gear(20 * s + 18 * w, 20 * w, 26 * s - 34 * ramp(t, .40, .52)))
    # in body space the floor is higher when the body is down: the tongue lies out in front
    lay = [(.02, .12, .555), (.08, -.06, .570), (.15, -.22, .600), (.20, -.36, .570), (.23, -.46, .40), (.24, -.60, .285), (.19, -.76, .270), (.09, -.89, .262), (-.05, -.96, .255)]
    fly = [(.02, .12, .555), (.08, -.06, .60), (.14, -.22, .70), (.18, -.36, .80), (.20, -.48, .86), (.21, -.60, .86), (.20, -.72, .80), (.17, -.82, .70), (.10, -.90, .60)]
    tongue(p, keys(t, (0, loll()), (.14, loll(.1, .3, .2)), (.30, loll(-.1, .1, .1)), (.46, fly), (.64, lay), (1, lay)))
    if t > .44: p['spill'] = size(track(t, (.44, .1), (.58, 1.08), (.66, 1), (1, 1)))
    q = lambda i: .05 * bump(t, .30, .40, .5) + .025 * abs(wave(t, i * .3, 7)) * bump(t, .55, .68, .85)
    feet(p, fl=(.11 * k, -.07 * k, q(0), 20 * k), fr=(.11 * k, -.05 * k, q(1), 12 * k), bl=(.11 * k, .08 * k, q(2), 0), br=(.11 * k, .10 * k, q(3), -14 * k))
    return ground(p, 0)
def shut(k, b=0.0):
    """k = 1: nothing but a chest on the floor, legs pulled in."""
    p = merge({'body': move(0, 0, -.018 - .197 * k), 'lid': rx(lerp(OPEN, 1.5 + 3.5 * b, k))}, eyes(.05 + .95 * k, 8 * (1 - k)), gear(2 * b * k, -3 * k, 2 * b * k))
    tongue(p, mix(loll(), [(.05, .16, .555), (.07, .06, .57), (.09, -.04, .58), (.11, -.14, .585), (.13, -.23, .592), (.14, -.30, .594), (.145, -.355, .575), (.147, -.372, .535), (.147, -.374 - .015 * b, .490 + .012 * b)], k))
    return feet(p, all=(.015 * k, 0, 0, 0))
def sleep(t): return shut(1, .5 + .5 * wave(t, -.25))
def eat(t):
    # throws a stolen goblet up, catches it, chews it, burps
    g = clamp((t - .12) / .36); h = .62 * sin(pi * g); c = max(0, wave(t, .0, 6)) * ramp(t, .50, .54) * (1 - ramp(t, .84, .88)); bu = bump(t, .88, .93, .99); d = bump(t, .0, .10, .16)
    o = track(t, (0, OPEN), (.08, 14), (.14, 50), (.30, 44), (.40, 58), (.49, 58), (.53, -1), (.88, 0), (.93, 24), (1, OPEN)) + 17 * c
    p = merge({'body': move(0, 0, -.02 - .05 * d - .03 * bump(t, .46, .52, .60) + .012 * c) * rx(16 * bump(t, .12, .36, .52) + 5 * bu - 6 * d) * ry(4 * wave(t, 0, 3) * c), 'lid': rx(o)}, eyes(.05 + .75 * ramp(t, .52, .58) * (1 - ramp(t, .84, .9)), -10, (0, 26 * bump(t, .12, .3, .48))), gear(8 * wave(t, 0, 3), 12 * c, 5 * c))
    if .02 < t < .50: p['goblet'] = move(0, .02 * g, .04 + h) * rx(-360 * g) * size(ramp(t, .02, .12) * (1 - ramp(t, .485, .50)) * 1.15)
    tongue(p, keys(t, (0, loll()), (.10, IN), (.86, IN), (.93, loll(0, .12, .12)), (1, loll()))); return feet(p)
def work(t):
    # counts the vault: the tongue carries coins from one pile to the other, eyes on the coin
    x = track(t, (0, .27), (.08, .27), (.42, -.27), (.52, -.27), (.92, .27), (1, .27)); up = .20 * bump(t, .08, .25, .42) + .14 * bump(t, .52, .72, .92); has = t < .46
    e = Vector((x, -.66, .185 + up)); top = Vector((.10 + x * .25, -.36, .62))
    ctrl = [top, top.lerp(e, .28) + Vector((0, -.05, .07)), top.lerp(e, .52) + Vector((0, -.06, .06)), top.lerp(e, .72) + Vector((0, -.04, .02)), top.lerp(e, .88) + Vector((0, 0, .015)), e + Vector((0, -.055, .01))]
    p = merge({'body': move(0, 0, -.03) * rz(x * 32) * rx(-4 + 2 * wave(t, 0, 2)), 'lid': rx(OPEN + 7 + 3 * wave(t, 0, 4))}, eyes(.05 + .6 * bump(t, .43, .47, .52), -8, (x * 70, -16)), gear(-20 * wave(t, .1), 4 * wave(t, 0, 2), 5 * wave(t, .1)))
    inv = m.deltas(p, 'body')['body'].inverted(); tongue(p, [(.02, .12, .555), (.05, -.06, .575), (.08, -.22, .61)] + [inv @ q for q in ctrl])
    if has: p['tipcoin'] = size(track(t, (0, .01), (.06, 1), (.42, 1), (.46, .01)))
    p['pile_a'] = size(1); p['pile_b'] = size(1); return feet(p)
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    p = merge({'root': move(0, 0, .32) * ry(9 * s) * rx(5 * wave(t, .25)), 'lid': rx(OPEN + 12 + 14 * wave(t, .1, 2))}, eyes(-.1, -24, (18 * s, 0), 1.1), gear(-20 * wave(t, -.1), 14 * k, -8 * s)); tongue(p, loll(-.16 * wave(t, -.12), .05 * k, .04))
    for (n, sd, q), ph in zip(NAMES, (0, .5, .5, 0)): u = wave(t, ph, 2); p[f'leg{n}_{sd}'] = rx(30 * u) * ry(-14 * q); p[f'shin{n}_{sd}'] = rx(-18 * wave(t, ph + .15, 2)) * ry(16 * q); p[f'foot{n}_{sd}'] = rx(-24 + 14 * u)
    return p
def cheer(t):
    # castanets with the lid, and the tongue rolls out like a party blower
    j = max(0, wave(t, 0, 2)); z = .17 * j; o = bump(t, .02, .22, .48); c = max(0, wave(t, .1, 4)) * bump(t, .5, .75, 1); sd = 1 if t < .5 else -1
    p = merge({'body': move(0, 0, -.03 + z - .04 * max(0, -wave(t, .0, 2))) * ry(9 * j * sd) * rz(12 * wave(t)) * rx(5 * o), 'lid': rx(lerp(10, 34, o) + 30 * c)}, eyes(.3 + .4 * o, -14), gear(20 * wave(t, .1, 2), 20 * j, 12 * wave(t, .05, 2)))
    q = Vector((.02, -.30, .63)); roll = [Vector((0, .12, .56)), Vector((.01, -.10, .60)), q]
    for i in range(6): r = math.radians(14 + (i + 1) / 6 * 330 * (1 - o)); st = lerp(.075, .155, o); q = q + Vector((0, -cos(r) * st, sin(r) * st)); roll.append(q)
    tongue(p, roll); return feet(p, all=(.02, 0, z, -26 * j))
def spawn(t):
    # falls in as a plain chest, waits, peeps out, jumps up on its legs
    z = track(t, (0, 1.5), (.02, 1.5), (.18, 0)) if t < .18 else .09 * bump(t, .18, .23, .29); k = 1 - ramp(t, .56, .66); w = ring(t, .18, 7, 14); q = ring(t, .29, 8, 18); peek = bump(t, .38, .43, .52)
    p = merge(shut(k), {'root': move(0, 0, z), 'body': move(0, 0, .10 * bump(t, .58, .66, .74) - .05 * bump(t, .72, .77, .88)) * ry(9 * w + 6 * q) * rz(11 * wave(t, 0, 7) * bump(t, .78, .87, 1)), 'lid': rx(16 * abs(w) + 9 * peek + 40 * bump(t, .60, .70, .84)), 'blink_l': rx(70 * peek), 'eye_l': rz(-24 * bump(t, .38, .47, .55)), 'crown': ry(26 * w)}, gear(16 * w, 14 * w))
    return feet(p, all=(.015 * k, 0, z + .10 * bump(t, .60, .66, .73), 0))

m.clip('idle', 3.2, idle)
m.clip('walk', .62, walk, speed=.25 / (.6 * .62)); m.clip('run', .40, run, speed=.29 / (.42 * .40))
m.clip('attack_a', 1.0, snap); m.clip('attack_b', 1.15, whip); m.clip('special', 2.0, spray)
m.clip('hit', .5, hit); m.clip('death', 1.7, death); m.clip('sleep', 3.2, sleep); m.clip('eat', 2.4, eat)
m.clip('work', 2.4, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.3, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Snap', 'melee', .50, 1.2, '#fff0b0', bone='body', at=(0, -.42, .60), about='Leaps with its lid wide open and slams it shut.')
m.attack('attack_b', 'Tongue whip', 'melee', .60, 1.7, '#ff9ac0', effect='push', bone='tongue7', at=(.20, -.60, .15), about='A lash from side to side; hits all in front of it.')
m.attack('special', 'Coin spray', 'cone', [.96, 1.24, 1.52], 3.5, '#ffc83d', bone='body', at=(0, -.34, .66), about='Rears up, gulps and spits its own hoard. It counts every coin back in afterwards.')
CHK = [('walk', TROT, .25, .6), ('run', BOUND, .29, .42)]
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
