"""Oathguard: captain of the shield line. Blue and gold, a tower on the shield, her oath rolled up at the belt."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import forge
from forge import *

STEEL, DARK, BLUE, NAVY, GOLD, WHITE = '#8492b2', '#454f6b', '#2560d8', '#173a8c', '#f5b52e', '#eef0ea'
SKIN, HAIR, HIDE, MAIL, RED, LIGHT = '#a8683f', '#2e1a16', '#6e4527', '#6d7688', '#d23b34', '#ffe27a'
m = Model('oathguard', 'Oathguard', height=1.85, side='hero', about='Leads the invasion from behind a shield as tall as a dwarf.')

# ---- bones. Sword and shield are children of the chest; the hands reach for their grips.
G, H = Vector((-.40, -.25, .98)), Vector((.40, -.32, .92))
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .78), (0, 0, .94), 'root')
m.bone('chest', (0, 0, .97), (0, 0, 1.30), 'hips')
m.bone('head', (0, 0, 1.38), (0, -.02, 1.62), 'chest')
m.bone('visor', (0, .01, 1.62), (0, -.20, 1.62), 'head')
m.bone('lids', (0, -.12, 1.555), (0, -.2, 1.555), 'head', hidden=True)
m.bone('plume', (0, -.02, 1.80), (0, .13, 1.95), 'head')
m.bone('plume2', (0, .13, 1.95), (0, .30, 1.78), 'plume')
m.bone('braid', (-.14, -.08, 1.46), (-.17, -.20, 1.28), 'head')
m.bone('braid2', (-.17, -.20, 1.28), (-.17, -.24, 1.08), 'braid')
m.bones_lr('pauldron', (.20, 0, 1.36), (.38, 0, 1.36), 'chest')
m.bones_lr('arm', (.26, 0, 1.32), (.37, .04, 1.04), 'chest')
m.bones_lr('fore', (.37, .04, 1.04), (.38, -.10, .79), 'arm')
m.bones_lr('hand', (.38, -.10, .79), (.38, -.12, .69), 'fore')
m.bones_lr('leg', (.13, 0, .78), (.155, -.07, .44), 'hips')
m.bones_lr('shin', (.155, -.07, .44), (.155, .02, .10), 'leg')
m.bones_lr('foot', (.155, .02, .10), (.155, -.18, .04), 'shin')
m.bone('sword', G, G + Vector((0, 0, .3)), 'chest')
m.bone('shield', H, H + Vector((0, 0, .3)), 'chest')
m.bone('cape', (0, .19, 1.36), (0, .23, 1.05), 'chest')
m.bone('cape2', (0, .23, 1.05), (0, .26, .75), 'cape')
m.bone('cape3', (0, .26, .75), (0, .28, .42), 'cape2')
m.bone('tab', (0, -.18, .84), (0, -.20, .62), 'hips')
m.bone('tab2', (0, -.20, .62), (0, -.20, .40), 'tab')
m.bone('scroll', (-.22, -.12, .84), (-.24, -.14, .66), 'hips')
m.bone('scabbard', (.20, .02, .87), (.25, .33, .42), 'hips')
m.bone('trail', G, G + Vector((0, .2, 0)), 'sword', hidden=True)
m.bone('bash', H + Vector((0, -.16, 0)), H + Vector((0, -.36, 0)), 'shield', hidden=True)
m.bone('wall', (0, -.55, .02), (0, -.55, .3), 'root', hidden=True)
m.bone('dust', (0, 0, .02), (0, 0, .2), 'root', hidden=True)
m.bone('bread', (-.38, -.10, .79), (-.38, -.10, .95), 'hand_r', hidden=True)

# ---- shapes of our own
def cloth(bones, rows, color, cols=6, bow=0.0, jag=0.0, thick=.02, **kw):
    """Hanging sheet; rows from top to bottom: (x, y, z, half width). bow: the edges go back; jag: torn hem."""
    v, w, n = [], [], len(rows)
    for s in (-1, 1):
        for i, (x, y, z, h) in enumerate(rows):
            for j in range(cols + 1):
                u = 2 * j / cols - 1; dz = jag * (1 if j % 2 else -.45) * (.6 + .4 * sin(j * 2.3)) if i == n - 1 else 0
                v.append((x + u * h, y + bow * u * u + s * thick / 2 + .012 * (j % 2) * (i > 0), z + dz)); w.append(forge._along(bones, i / (n - 1), .8))
    k = cols + 1; b = n * k; f = []
    for i in range(n - 1):
        for j in range(cols):
            a = i * k + j; f += [[a, a + k, a + k + 1, a + 1], [b + a, b + a + 1, b + a + k + 1, b + a + k]]
        for a, r in ((i * k, 0), (i * k + cols, 1)):
            q = [a, b + a, b + a + k, a + k]; f.append(q[::-1] if r else q)
    for j in range(cols):
        f.append([j, j + 1, b + j + 1, b + j]); a = (n - 1) * k + j; f.append([a, b + a, b + a + 1, a + 1])
    m.raw(v, f, w, color, **kw)
def ring(bone, at, R, r, color, seg=12, sec=3, squash=1.0, rot=None, **kw):
    q = rot.q if rot else Quaternion(); at = Vector(at); v, f = [], []
    for i in range(seg):
        a = 2 * pi * i / seg
        for j in range(sec):
            b = 2 * pi * j / sec; v.append(at + q @ Vector(((R + r * cos(b)) * cos(a), (R + r * cos(b)) * sin(a) * squash, r * sin(b))))
            f.append([i * sec + j, (i + 1) % seg * sec + j, (i + 1) % seg * sec + (j + 1) % sec, i * sec + (j + 1) % sec])
    m.raw(v, f, bone, color, **kw)
def crescent(bone, c, R, width, a0, a1, color, n=8, **kw):
    """Swing trail in the YZ plane, broad at angle a0 (from +Z towards +Y), thin at a1."""
    v, f = [], []; c = Vector(c)
    for i in range(n):
        k = i / (n - 1); a = math.radians(lerp(a0, a1, k)); d = Vector((0, sin(a), cos(a))); w = width * (1 - k) ** .8 + .004
        v += [c + d * R, c + d * (R - w) + Vector((.012, 0, 0)), c + d * (R - w) - Vector((.012, 0, 0))]
    for i in range(n - 1):
        for j in range(3): f.append([i * 3 + j, i * 3 + (j + 1) % 3, i * 3 + 3 + (j + 1) % 3, i * 3 + 3 + j])
    m.raw(v, f + [[2, 1, 0], [n * 3 - 3, n * 3 - 2, n * 3 - 1]], bone, color, **kw)

def panel(bone, c, half, z0, z1, bow, color, u0=-1, u1=1, cols=6, rows=4, arch=0.0, point=0.0, thick=.03, rot=None, **kw):
    """Curved shield piece around c, front to -Y. u0..u1: which part of the width, so that the halves can have their own colour."""
    q = rot.q if rot else Quaternion(); v = []; k = cols + 1; b = k * (rows + 1); f = []
    for s in (-1, 1):
        for i in range(rows + 1):
            for j in range(k):
                u = lerp(u0, u1, j / cols); h = i / rows; z = lerp(z0 - point * (1 - u * u), z1 + arch * (1 - u * u), h); w = half * (1 - .22 * max(0, .3 - h) / .3 * (point > 0))
                v.append(Vector(c) + q @ Vector((u * w, bow * u * u + s * thick / 2, z)))
    for i in range(rows):
        for j in range(cols): a = i * k + j; f += [[a, a + 1, a + k + 1, a + k], [b + a, b + a + k, b + a + k + 1, b + a + 1]]
        a = i * k; f.append([a, a + k, b + a + k, b + a]); a += cols; f.append([a, b + a, b + a + k, a + k])
    for j in range(cols): a = rows * k + j; f += [[j, b + j, b + j + 1, j + 1], [a, a + 1, b + a + 1, b + a]]
    m.raw(v, f, bone, color, **kw)
def rim(bone, c, half, z0, z1, bow, r, color, arch=0.0, point=0.0, **kw):
    up = [(u, 0) for u in (-1, -.5, 0, .5, 1)] + [(1, .3), (1, 1), (.5, 1), (0, 1), (-.5, 1), (-1, 1), (-1, .3), (-1, 0)]; pts = []
    for u, h in up:
        w = half * (1 - .22 * max(0, .3 - h) / .3 * (point > 0)); pts.append((c[0] + u * w, c[1] + bow * u * u, c[2] + lerp(z0 - point * (1 - u * u), z1 + arch * (1 - u * u), h)))
    m.tube(pts, r, color, bone, seg=4, up=(0, 1, 0), **kw)

def brick(bone, at, size3, color, rot=None, taper=1.0, **kw):
    """Plain box of 12 triangles; taper scales the top's width."""
    q = rot.q if rot else Quaternion(); x, y, z = (a / 2 for a in size3); v = [Vector(at) + q @ Vector((a * x * (taper if c > 0 else 1), b * y, c * z)) for c in (-1, 1) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw(v, [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
def tower(bone, c, k, color, thick=.03, **kw):
    c = Vector(c); brick(bone, c + Vector((0, 0, -.07 * k)), (.25 * k, thick, .28 * k), color, taper=.72, **kw); brick(bone, c + Vector((0, 0, .115 * k)), (.30 * k, thick * 1.3, .10 * k), color, **kw)
    for x in (-1, 0, 1): brick(bone, c + Vector((x * .11 * k, 0, .20 * k)), (.08 * k, thick * 1.3, .08 * k), color, **kw)

# ---- body: blue surcoat over mail and plate
m.tube([(0, 0, .90), (0, 0, 1.0), (0, -.01, 1.16), (0, 0, 1.30), (0, 0, 1.38)], [(.19, .15), (.20, .155), (.255, .195), (.25, .17), (.14, .12)], NAVY, 'chest', seg=10, color2=BLUE)
m.tube([(0, 0, .74), (0, 0, .84), (0, 0, .95)], [(.19, .15), (.215, .17), (.19, .15)], BLUE, 'hips', seg=10)
ring('hips', (0, 0, .885), .195, .032, HIDE, seg=10, squash=.8); brick('hips', (0, -.175, .885), (.10, .05, .09), GOLD, metal=True)
tower('chest', (0, -.200, 1.14), .72, GOLD, metal=True)
m.lathe('chest', (0, 0, 1.31), [(.22, 0), (.20, .04), (.15, .08), (.155, .12), (.12, .10)], STEEL, seg=10, squash=.85, metal=True)
ring('chest', (0, 0, 1.43), .15, .018, GOLD, seg=10, squash=.88, metal=True)
# ---- head: open helmet, visor on a hinge
m.ball('head', (0, -.03, 1.55), (.15, .155, .17), SKIN, seg=10, rings=7)
m.ball('head', (0, -.095, 1.455), (.09, .08, .06), SKIN, seg=8, rings=5)                                   # jaw
m.spike('head', (0, -.165, 1.555), (0, -.225, 1.505), .028, '#b97749', seg=5)
m.ball('head', (.062, -.168, 1.558), (.036, .02, .030), '#ffffff', seg=8, rings=5, mirror=True)
m.ball('head', (.058, -.184, 1.557), (.017, .012, .024), '#20120e', seg=6, rings=4, mirror=True)
brick('head', (.068, -.180, 1.604), (.09, .035, .024), HAIR, rot=ry(-15), mirror=True)                      # brows: she means it
m.tube([(-.05, -.163, 1.458), (0, -.176, 1.448), (.055, -.160, 1.468)], [.006, .013, .006], '#7a2f2a', 'head', seg=4)
m.tube([(.085, -.150, 1.535), (.105, -.125, 1.475)], [.006, .006], '#dc9b78', 'head', seg=3)                # an old scar
m.ball('lids', (.062, -.170, 1.558), (.042, .026, .036), '#96592f', seg=7, rings=4, mirror=True)
m.lathe('head', (0, .0, 1.60), [(.185, 0), (.195, .02), (.19, .10), (.14, .18), (.05, .215)], STEEL, seg=12, rot=rx(9), metal=True, color2='#b9c5da')
ring('head', (0, .0, 1.615), .185, .018, GOLD, seg=12, rot=rx(9), metal=True)
brick('head', (.168, .005, 1.505), (.05, .18, .21), STEEL, mirror=True, metal=True)
m.ball('head', (0, .09, 1.49), (.19, .12, .12), STEEL, seg=8, rings=5, metal=True)
m.ball('visor', (.195, .01, 1.62), .035, GOLD, seg=6, rings=4, mirror=True, metal=True)
panel('visor', (0, -.235, 0), .19, 1.475, 1.625, .20, STEEL, cols=6, rows=1, point=.05, thick=.025, metal=True, color2='#b9c5da')
for x in (-.075, .075): brick('visor', (x, -.222, 1.568), (.085, .03, .018), '#10131f', rot=rz(12 if x > 0 else -12))
m.tube([(0, -.02, 1.79), (0, .02, 1.92), (0, .13, 1.97), (0, .26, 1.90), (0, .35, 1.72), (0, .37, 1.62)], [(.04, .06), (.07, .09), (.09, .10), (.09, .10), (.065, .08), (.008, .008)], '#ffc22e', ['plume', 'plume2'], seg=7, color2='#ffe08a')
m.tube([(-.13, -.07, 1.47), (-.165, -.16, 1.36), (-.17, -.22, 1.26), (-.17, -.235, 1.15), (-.165, -.24, 1.06)], [.04, .05, .042, .046, .03], HAIR, ['braid', 'braid2'], seg=6)
m.ball('braid2', (-.166, -.24, 1.07), .036, GOLD, seg=6, rings=4, metal=True); m.spike('braid2', (-.166, -.24, 1.05), (-.16, -.24, .97), .032, HAIR, seg=5)
# ---- shoulders and arms
m.ball('pauldron_l', (.315, 0, 1.36), (.175, .185, .14), STEEL, seg=8, rings=5, rot=ry(20), mirror=True, metal=True, color2='#b9c5da')
m.lathe('pauldron_l', (.335, 0, 1.275), [(.155, 0), (.17, .015), (.15, .05)], GOLD, seg=8, rot=ry(22), mirror=True, metal=True)
m.tube([(.27, 0, 1.31), (.32, .02, 1.17), (.37, .04, 1.04)], [.075, .075, .07], MAIL, 'arm_l', seg=7, mirror=True)
m.ball('fore_l', (.37, .05, 1.04), (.085, .085, .075), STEEL, seg=6, rings=4, mirror=True, metal=True)
m.tube([(.372, .02, 1.0), (.377, -.03, .92), (.38, -.075, .83)], [.075, .095, .085], STEEL, 'fore_l', seg=7, mirror=True, metal=True)
m.box('hand_l', (.38, -.10, .79), (.17, .18, .17), HIDE, bevel=.3, mirror=True)
brick('hand_l', (.41, -.185, .79), (.13, .045, .15), STEEL, mirror=True, metal=True)
# ---- legs
m.tube([(.13, 0, .80), (.14, -.03, .64), (.155, -.065, .50)], [.12, .11, .085], MAIL, 'leg_l', seg=7, mirror=True)
brick('leg_l', (.165, -.11, .66), (.17, .05, .22), STEEL, rot=rz(12) * rx(-10), taper=1.15, mirror=True, metal=True)
m.ball('shin_l', (.155, -.10, .45), (.08, .075, .085), GOLD, seg=6, rings=4, mirror=True, metal=True)
m.tube([(.155, -.06, .43), (.155, -.02, .30), (.155, .01, .15), (.155, .01, .10)], [.08, .105, .08, .10], STEEL, 'shin_l', seg=7, mirror=True, metal=True)
m.box('foot_l', (.155, -.02, .06), (.18, .24, .12), DARK, bevel=.3, taper=.85, mirror=True, metal=True)
m.box('foot_l', (.155, -.15, .05), (.175, .19, .10), STEEL, bevel=.4, taper=.75, mirror=True, metal=True)
# ---- cloth
CAPE = [(0, .175, 1.38, .20), (0, .235, 1.18, .27), (0, .255, .92, .32), (0, .27, .66, .36), (0, .285, .44, .38)]
cloth(['cape', 'cape2', 'cape3'], CAPE, NAVY, cols=6, bow=-.07, color2=BLUE)
cloth('cape3', [(0, .285, .45, .385), (0, .29, .39, .39)], GOLD, cols=6, bow=-.07, thick=.03) if False else m.tube([(u * .385, .285 - .07 * u * u, .43) for u in (-1, -.6, -.2, .2, .6, 1)], .024, GOLD, 'cape3', seg=4)
cloth(['tab', 'tab2'], [(-.07, -.185, .86, .068), (-.075, -.215, .64, .074), (-.08, -.215, .42, .08)], WHITE, cols=2)
cloth(['tab', 'tab2'], [(.07, -.185, .86, .068), (.075, -.215, .64, .074), (.08, -.215, .42, .08)], BLUE, cols=2)
m.tube([(-.16, -.215, .42), (.16, -.215, .42)], .02, GOLD, 'tab2', seg=4)
m.tube([(-.30, -.13, .76), (-.17, -.17, .72)], [.042, .042], '#f3e3b8', 'scroll', seg=7); m.tube([(-.235, -.10, .86), (-.235, -.14, .76)], .012, HIDE, 'scroll', seg=4)
m.ball('scroll', (-.24, -.195, .735), (.03, .015, .03), RED, seg=6, rings=4); m.plate('scroll', [(-.03, -.08), (.0, -.05), (.03, -.08), (.02, .0), (-.02, .0)], .012, RED, at=(-.24, -.19, .71))
m.tube([(.20, .02, .87), (.228, .19, .62), (.262, .40, .31)], [(.07, .036), (.07, .034), (.06, .03)], NAVY, 'scabbard', seg=5, up=(0, .8, .6)); m.ball('scabbard', (.20, .02, .86), (.055, .085, .05), GOLD, seg=6, rings=4, metal=True); m.spike('scabbard', (.255, .365, .365), (.275, .475, .20), .062, GOLD, seg=5, metal=True)
# ---- tower shield
SH = Vector((H.x, H.y - .11, H.z)); SHAPE = dict(arch=.07, point=.09)
panel('shield', SH, .34, -.52, .46, .12, NAVY, u0=-1, u1=0, cols=3, rows=4, color2=BLUE, **SHAPE); panel('shield', SH, .34, -.52, .46, .12, '#cfd4d6', u0=0, u1=1, cols=3, rows=4, color2=WHITE, **SHAPE)
rim('shield', SH, .34, -.52, .46, .12, .028, GOLD, metal=True, **SHAPE)
tower('shield', SH + Vector((0, -.022, -.02)), 1.15, GOLD, thick=.05, metal=True); brick('shield', SH + Vector((0, -.05, -.17)), (.09, .03, .13), NAVY, taper=.7)
for i in range(3): m.tube([(SH.x + .13 + .055 * i, SH.y + .0 + .02 * i, SH.z + .36 - .03 * i), (SH.x + .06 + .055 * i, SH.y - .012 + .012 * i, SH.z + .16 - .03 * i)], [.004, .013], '#3a3f52', 'shield', seg=4)   # claws were here
m.tube([(H.x, H.y, H.z - .11), (H.x, H.y, H.z + .11)], .022, HIDE, 'shield', seg=5)
# ---- longsword, edge along Y
m.tube([G + Vector((0, 0, z)) for z in (.10, .16, .50, .74, .92)], [(.06, .022), (.068, .024), (.062, .022), (.055, .02), (.004, .004)], '#dfe7f3', 'sword', seg=4, up=(0, 1, 0), metal=True, color2='#ffffff')
m.tube([G + Vector((0, 0, .12)), G + Vector((0, 0, .70))], [(.018, .029), (.006, .026)], BLUE, 'sword', seg=4, up=(0, 1, 0), metal=True)
m.tube([G + Vector((0, y, z)) for y, z in ((-.19, .135), (-.10, .10), (0, .095), (.10, .10), (.19, .135))], [.022, .028, .036, .028, .022], GOLD, 'sword', seg=5, metal=True)
m.tube([G + Vector((0, 0, -.13)), G + Vector((0, 0, .10))], .024, HIDE, 'sword', seg=5); m.ball('sword', G + Vector((0, 0, -.15)), .042, GOLD, seg=6, rings=4, metal=True)
# ---- effect props
crescent('trail', G, 1.06, .50, 0, 115, '#8fc0ff', glow=2.5); crescent('trail', G, 1.09, .18, 0, 85, '#ffffff', glow=4)
for i in range(8):
    a = i * 2 * pi / 8; r = .62 + .22 * (i % 2); c = SH + Vector((0, -.02, 0)); m.spike('bash', c + Vector((.30 * cos(a), 0, .38 * sin(a))), c + Vector((r * cos(a), -.22, 1.1 * r * sin(a))), .06, LIGHT if i % 2 else GOLD, seg=3, glow=4)
for x in (-1, 1):
    c = (x * .78, -.38, .64); rim('wall', c, .32, -.52, .46, .10, .03, LIGHT, glow=3, **SHAPE); tower('wall', (c[0], c[1] - .02, c[2]), .9, GOLD, glow=2)
    c = (x * 1.42, -.10, .64); rim('wall', c, .28, -.50, .40, .10, .02, GOLD, glow=2, **SHAPE)
for i in range(8):
    a = i * 2 * pi / 8; m.ball('dust', (.55 * cos(a), .55 * sin(a), .07), .13 + .04 * (i % 3), '#8b8296', seg=5, rings=3, jitter=.02)
m.ball('bread', (-.38, -.12, .95), (.10, .09, .15), '#d98a35', seg=7, rings=5, color2='#f0b964'); m.ball('bread', (-.37, -.13, 1.075), (.075, .065, .035), '#fbe7b5', seg=6, rings=3)

# ---- posing
HOME = {s: Vector(m.bones['shin' + s][1]) for s in ('_l', '_r')}
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
S0, B0 = (-.42, -.24, .98, -10, 42, 0), (.40, -.31, .93, 26, 0, 0)      # sword and shield: x y z in the chest's rest space, yaw, tilt (0 up, 90 forward), roll
UP = 100                                                                 # visor open
def sq(yaw, tilt, roll): return rz(yaw) * rx(-tilt) * rz(roll)
def mix(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))
def lean(p, bone):
    z = m.deltas(p, bone)[bone].to_3x3() @ Vector((0, 0, 1)); return math.degrees(math.atan2(-z.y, z.z))
def place(p, b, at, a, k=1.0):
    """Moves sword or shield to a place in the room."""
    D = m.deltas(p, b); h = m.bones[b][0]; w = D[b]; q = w.to_quaternion().slerp(sq(*a).q, k); at = (w @ h).lerp(Vector(at), k)
    p[b] = Pose(D['chest'].to_quaternion().inverted() @ q, D['chest'].inverted() @ at - h)
def pose(body, sw=S0, sh=B0, visor=UP, right=None, left=None, feet=None, walk=None, drape=True, sword_at=None, shield_at=None, sheath=False):
    """right, left: (k, point, Pose): the hand lets go and goes to a point, in the chest's rest space or, with a fourth value, in the room.
    sword_at, shield_at: (k, point, angles) in the room."""
    p = merge(body, {'visor': rx(visor), 'head': size(1.13) * rx(0 if feet == 'free' and not drape and visor < 60 else 6)}); p['sword'] = sq(*sw[3:]) * move(*(Vector(sw[:3]) - G)); p['shield'] = sq(*sh[3:]) * move(*(Vector(sh[:3]) - H))
    if sheath: D = m.deltas(p, 'scabbard')['scabbard']; place(p, 'sword', D @ Vector((.187, -.06, .975)), (-9, -146, 0))
    if sword_at: place(p, 'sword', sword_at[1], sword_at[2], sword_at[0])
    if shield_at: place(p, 'shield', shield_at[1], shield_at[2], shield_at[0])
    if drape:
        if 'hips' in p: p['scabbard'] = rx(min(0, (p['hips'].loc.z + .06) * 150))
        a, b = lean(p, 'chest'), lean(p, 'hips'); h = lean(p, 'head'); p = merge(p, {'cape': rx(a * .7), 'cape2': rx(a * .1), 'tab': rx(max(b * .9, -8)), 'scroll': rx(b * .8), 'braid': rx(clamp(h, -8, 40) * .7)})
    if walk: m.step(p, *walk)
    elif feet != 'free':
        for s, o in zip(('_l', '_r'), feet or ((0, 0, 0), (0, 0, 0))): m.reach(p, 'leg' + s, 'shin' + s, HOME[s] + Vector(o[:3]), last='foot' + s, last_pose=rx(o[3]) if len(o) > 3 else rz(9 if s == '_l' else -9))
    D = m.deltas(p); C = D['chest']; c3 = C.to_quaternion()
    for s, x, tool, h, free in (('_r', -1, 'sword', G, right), ('_l', 1, 'shield', H, left)):
        at, q = D[tool] @ h, D[tool].to_quaternion()
        if free: at = at.lerp(Vector(free[1]) if len(free) > 3 else C @ Vector(free[1]), free[0]); q = q.slerp(c3 @ free[2].q, free[0])
        m.reach(p, 'arm' + s, 'fore' + s, at, bend=c3 @ Vector((.8 * x, .5, -.5)), last='hand' + s, last_pose=Pose(q))
    return p
def scatter(p, goal):
    """Loose pieces: goal bone -> (k, place in the room of the bone's head, Pose). The rest follows its parent."""
    D = m.deltas(p); W, out = {}, dict(p)
    for b in m.order:
        h, _, par = m.bones[b]
        w = W[par] @ (D[par].inverted() @ D[b]) if par and D[par].determinant() > 1e-6 else D[b]
        if b in goal and goal[b][0] > 0:
            k, at, o = goal[b]; q = D[b].to_quaternion().slerp(o.q, clamp(k)); at = (D[b] @ h).lerp(Vector(at), k)
            w = Matrix.Translation(at) @ q.to_matrix().to_4x4() @ Matrix.Translation(-h); l = W[par].inverted() @ w
            out[b] = Pose(l.to_quaternion(), l @ h - h, p[b].s if b in p else None)
        W[b] = w
    return out


def idle(t):
    b = wave(t); lid = bump(t, .56, .585, .61)
    p = {'hips': move(-.012 * wave(t, .2), 0, -.02 + .006 * b), 'chest': rx(1.5 * b), 'head': rz(track(t, (0, 0), (.18, 0), (.28, 16), (.48, 16), (.60, -12), (.82, -12), (.94, 0), (1, 0))) * rx(-1.5 * b), 'plume': rx(3 * wave(t, .2, 2)), 'plume2': rx(6 * wave(t, .05, 2)), 'cape2': rx(-3 * wave(t, .1)), 'cape3': rx(-6 * b), 'braid2': rx(3 * b)}
    if lid > .1: p['lids'] = size(1)
    return pose(p, sw=(-.42, -.24, .98 + .008 * b, -10, 42 + 2 * b, 0), sh=(.40, -.31, .93 + .006 * b, 26, 0, 0))
def walk(t):
    c = cos(2 * pi * t); d = -cos(4 * pi * (t - .06)); s = sin(2 * pi * (t - .05)); l = cos(4 * pi * (t - .16))
    p = {'hips': move(.03 * s, 0, -.068 + .022 * d) * rx(-4) * ry(3 * s) * rz(-7 * c), 'chest': rz(11 * c) * ry(-4 * s) * rx(-3 + 1.5 * d), 'head': rx(6) * rz(-4 * c), 'plume': rx(-6 + 5 * l), 'plume2': rx(-8 + 10 * l), 'cape': rx(-10), 'cape2': rx(-7 + 5 * d) * ry(5 * c), 'cape3': rx(-8 + 9 * l) * ry(6 * c),
         'tab': rx(10 + 8 * d), 'tab2': rx(-10 - 8 * l), 'braid': rx(5 * l), 'braid2': rx(6 * l), 'scroll': rx(12 * c), 'pauldron_l': ry(-4 * d), 'pauldron_r': ry(4 * d)}
    return pose(p, sw=(-.42, -.22 - .10 * c, .97 + .015 * d, -10, 46 + 4 * c, 0), sh=(.39, -.32, .95 + .015 * d, 22 - 5 * c, 0, 0), walk=(t, LEGS, .56, .11, .6))
def run(t):
    c = cos(2 * pi * t); d = -cos(4 * pi * (t - .10)); l = cos(4 * pi * (t - .2))
    p = {'hips': move(.02 * sin(2 * pi * t), 0, -.10 + .04 * d) * rx(-12) * rz(-9 * c), 'chest': rz(14 * c) * rx(-10 + 3 * d), 'head': rx(16), 'plume': rx(-18 + 6 * l), 'plume2': rx(-14 + 12 * l), 'cape': rx(-26), 'cape2': rx(-15 + 9 * d), 'cape3': rx(-12 + 15 * l), 'tab': rx(24 + 14 * d), 'tab2': rx(-22 - 12 * d),
         'braid': rx(14 * l), 'braid2': rx(14 * l), 'scroll': rx(28 * c), 'pauldron_l': ry(-8 * d), 'pauldron_r': ry(8 * d)}
    return pose(p, sw=(-.44, -.06 - .22 * c, 1.0 + .05 * abs(c), -14, 66 + 16 * c, 0), sh=(.33, -.36, 1.02 + .02 * d, 6 - 8 * c, 10, 0), walk=(t, LEGS, .72, .17, .42))
def slash(t):
    sw = track(t, (0, S0), (.12, (-.42, -.20, 1.12, -40, 20, 40)), (.32, (-.50, .02, 1.26, -128, 58, 90)), (.37, (-.50, .02, 1.26, -132, 60, 90)), (.47, (-.10, -.44, 1.10, 20, 88, 90)), (.55, (0, -.40, 1.02, 72, 98, 90)), (.68, (.0, -.39, 1.02, 78, 102, 90)), (.86, (-.32, -.36, 1.04, 20, 60, 30)), (1, S0))
    r = track(t, (0, 0), (.31, -34), (.36, -36), (.50, 36), (.66, 40), (.95, 0), (1, 0)); y = track(t, (0, 0), (.32, .07), (.47, -.20), (.68, -.20), (1, 0)); st = track(t, (.32, 0), (.46, -.34), (.74, -.34), (.90, 0)); up = .10 * (bump(t, .32, .39, .46) + bump(t, .74, .82, .90)); a = track(t, (0, 0), (.33, 7), (.48, -14), (.68, -12), (1, 0))
    p = {'hips': move(0, y, -.02 - .09 * bump(t, .2, .5, .95)) * rz(r * .4), 'chest': rx(a) * rz(r * .8), 'head': rz(-r * .85) * rx(-a * .3), 'plume': ry(-r * .4) * rx(8 * bump(t, .4, .55, .8)), 'plume2': ry(track(t, (0, 0), (.33, 14), (.5, -26), (.65, 12), (.85, 0))), 'cape2': ry(track(t, (0, 0), (.33, 10), (.52, -18), (.7, 8), (1, 0))) * rx(-14 * bump(t, .36, .5, .75)), 'cape3': ry(track(t, (0, 0), (.36, 14), (.56, -26), (.76, 10), (1, 0))) * rx(-20 * bump(t, .4, .55, .8)),
         'braid2': ry(track(t, (0, 0), (.33, -20), (.52, 40), (.7, -10), (.9, 0))), 'tab2': ry(-r * .3)}
    if .38 < t < .66: p['trail'] = size(ramp(t, .38, .44) * (1 - ramp(t, .54, .66)))
    return pose(p, sw=sw, sh=track(t, (0, B0), (.32, (.32, -.36, 1.0, 34, 0, 0)), (.50, (.52, .06, 1.02, 82, 0, 8)), (.68, (.52, .06, 1.02, 82, 0, 8)), (1, B0)), feet=((0, .06 * bump(t, .1, .3, 1), 0), (0, st, up)))
def bash(t):
    r = track(t, (0, 0), (.30, 34), (.34, 34), (.44, -34), (.60, -30), (.90, 0), (1, 0)); y = track(t, (0, 0), (.30, .12), (.44, -.42), (.60, -.38), (.90, 0), (1, 0)); a = track(t, (0, 0), (.30, 8), (.43, -16), (.52, -8), (.62, -10), (.92, 0), (1, 0)); st = track(t, (.26, 0), (.41, -.56), (.64, -.56), (.82, 0)); up = .11 * (bump(t, .26, .34, .41) + .8 * bump(t, .64, .73, .82))
    fr = track(t, (.40, 0), (.52, -.16), (.72, -.16), (.88, 0)); ur = .05 * (bump(t, .40, .46, .52) + bump(t, .72, .80, .88))
    sh = track(t, (0, B0), (.30, (.38, -.20, 1.06, -8, -14, 0)), (.34, (.38, -.19, 1.06, -8, -12, 0)), (.43, (.20, -.49, 1.16, 40, -8, 0)), (.50, (.21, -.46, 1.14, 37, -12, 0)), (.60, (.20, -.48, 1.14, 36, -8, 0)), (1, B0))
    p = {'hips': move(0, y, -.02 - .10 * bump(t, .05, .32, .95)) * rz(r * .35), 'chest': rx(a) * rz(r * .75), 'head': rz(-r) * rx(-a * .4), 'plume': rx(track(t, (0, 0), (.3, 5), (.42, -16), (.52, 22), (.7, 0))), 'plume2': rx(track(t, (0, 0), (.3, 5), (.43, -26), (.55, 28), (.72, -6), (.9, 0))), 'cape2': rx(track(t, (0, 0), (.3, 6), (.45, -28), (.62, 10), (1, 0))), 'cape3': rx(track(t, (0, 0), (.3, 6), (.48, -36), (.66, 14), (1, 0))),
         'tab': rx(16 * bump(t, .3, .45, .8)), 'braid2': rx(track(t, (0, 0), (.42, -20), (.54, 34), (.75, 0)))}
    if .38 < t < .64: p['bash'] = size(ramp(t, .38, .46) * (1 - ramp(t, .50, .64)))
    return pose(p, sw=track(t, (0, S0), (.30, (-.46, -.06, .98, -30, 60, 0)), (.45, (-.50, .10, 1.0, -40, 96, 0)), (.62, (-.50, .08, 1.0, -36, 92, 0)), (1, S0)), sh=sh, visor=UP - 0 * t, feet=((0, st, up), (0, fr, ur)))
def wall(t):
    k = track(t, (0, 0), (.14, -.25), (.27, 1), (.80, 1), (.96, 0), (1, 0)); q = clamp(k); j = bump(t, .26, .30, .42); br = .008 * wave(t, 0, 5) * q
    p = {'hips': move(.02 * q, -.04 * q, -.02 - .27 * k * (1 if k > 0 else .5) - .03 * j + br) * rz(-10 * q), 'chest': rx(-12 * q) * rz(-14 * q), 'head': rz(22 * q) * rx(2 * q), 'plume': rx(-18 * j), 'plume2': rx(track(t, (.2, 0), (.27, 16), (.34, -30), (.45, 8), (.6, 0))), 'cape2': rx(-6 * q), 'cape3': rx(-30 * q), 'tab': rx(26 * q), 'braid2': rx(20 * j)}
    g = track(t, (.27, 0), (.36, 1.10), (.42, 1), (.76, 1), (.86, 0)) * (1 + .015 * wave(t, 0, 8))
    if g > .01: p['wall'] = size(g)
    if .27 < t < .5: p['dust'] = move(0, -.45, 0) * size(ramp(t, .26, .36) * (1 - ramp(t, .36, .5)) + .001)
    v = track(t, (0, UP), (.27, UP), (.33, -4), (.36, 4), (.40, 0), (.84, 0), (.94, UP + 8), (1, UP))
    return pose(p, sw=mix(S0, (-.36, -.24, 1.27, -6, 78, 0), q), sh=mix(B0, (.36, -.36, 1.16, 10, 0, 0), bump(t, .02, .14, .26)), visor=v, shield_at=(ramp(t, .16, .27) * (1 - ramp(t, .82, .95)), (.03, -.47, .625), (0, -5, 0)), feet=((.04 * q, -.10 * q, 0), (-.07 * q, .20 * q, .07 * q, -24 * q)))
def hit(t):
    k = bump(t, 0, .22, 1); s = bump(t, .05, .4, 1)
    return pose({'hips': move(0, .08 * k, -.02 - .06 * k) * rx(5 * k), 'chest': rx(15 * k) * rz(14 * k), 'head': rx(16 * k) * rz(-22 * k), 'plume': rx(-20 * k), 'plume2': rx(-34 * k + 20 * s), 'cape2': rx(14 * s), 'tab': rx(24 * s), 'braid': rx(20 * k), 'braid2': rx(30 * s), 'lids': size(1 if .08 < t < .6 else .001)},
                sw=tuple(a + b * k for a, b in zip(S0, (-.06, .10, .10, -30, -22, 0))), sh=tuple(a + b * k for a, b in zip(B0, (-.06, -.02, .16, -16, -12, 8))), visor=track(t, (0, UP), (.2, 6), (.55, 14), (.85, UP), (1, UP)))
def death(t):
    k = ramp(t, .04, .32); w = wave(t, 0, 3) * bump(t, .1, .25, .42); f = track(t, (.40, 0), (.62, 1), (.67, .965), (.72, 1))
    p = pose({'hips': move(.02 * w, .10 * k, -.02 - .34 * k + .10 * bump(t, .38, .47, .58)) * rx(6 * bump(t, 0, .12, .3) - 4 * k), 'chest': rx(14 * bump(t, 0, .12, .28) - 18 * k) * ry(8 * w), 'head': rx(-16 * k) * ry(-8 * w), 'plume2': rx(12 * w), 'cape3': rx(-46 * k), 'cape2': rx(-20 * k), 'tab': rx(40 * k), 'lids': size(1 if t > .22 else .001)},
             visor=track(t, (0, UP), (.40, UP), (.56, 12), (.62, 0), (.68, 6), (.74, 0)), sh=mix(B0, (.36, -.28, 1.20, 20, -12, 0), k), sw=mix(S0, (-.42, -.22, .94, -10, 84, 0), k), feet=((.02, .26 * k, .13 * k, -58 * k), (-.02, .22 * k, .13 * k, -58 * k)))
    down = {'hips': rx(-88) * move(0, .30, -.55), 'chest': rz(4), 'head': rz(38) * rx(8), 'plume': rx(18), 'plume2': rx(10), 'cape': rx(4), 'cape2': rx(6) * ry(6), 'cape3': rx(4) * ry(8), 'tab': rx(-10), 'tab2': rx(-2), 'arm_l': rx(150) * ry(-24), 'fore_l': rx(12) * ry(20), 'hand_l': rx(0), 'arm_r': rx(-14) * ry(38), 'fore_r': rx(8) * ry(-14),
            'leg_l': ry(-10) * rx(-3), 'shin_l': rx(-6), 'leg_r': ry(12), 'shin_r': rx(-10), 'foot_l': rx(-62), 'foot_r': rx(-66) * rz(-20), 'scabbard': rx(34), 'visor': rx(track(t, (0, 0), (.6, 0), (.7, 8), (.78, 0))), 'lids': size(1), 'braid': rx(-62) * ry(30), 'braid2': rx(-34), 'sword': p['sword'], 'shield': p['shield'], 'scroll': rx(-6), 'pauldron_l': ry(-14)}
    s0, h0 = m.deltas(p, 'sword')['sword'], m.deltas(p, 'shield')['shield']; q = blend(p, down, f); q['hips'] = move(0, 0, .11 * sin(pi * clamp(f)) ** .7) * q['hips']
    if t > .30:      # what she drops falls on its own
        ks, kh = track(t, (.30, 0), (.42, 1), (.45, .9), (.48, 1)), track(t, (.36, 0), (.58, 1), (.62, .95), (.67, 1))
        at = (s0 @ G).lerp(Vector((-.72, -.30, .05)), ks); aq = s0.to_quaternion().slerp(sq(-24, 90, 90).q, ks); bt = (h0 @ H).lerp(Vector((.78, -.16, .10)), kh) + Vector((0, 0, .16 * sin(pi * kh))); bq = h0.to_quaternion().slerp((rz(28) * rx(88)).q, kh)
        q = scatter(q, {'sword': (1, at, Pose(aq)), 'shield': (1, bt, Pose(bq))})
    return q
def sleep(t):
    b = wave(t); z = track(t, (0, 0), (.5, 1), (1, 0))
    return pose({'root': rx(90) * move(0, -.88, .26), 'chest': size(1 + .012 * b), 'head': rx(-12 + 2 * b) * rz(10), 'plume': rx(-46), 'plume2': rx(-20), 'cape': rx(4), 'cape2': rx(0), 'cape3': rx(0), 'tab': rx(0), 'braid': rx(10), 'braid2': rx(14), 'lids': size(1), 'scabbard': rx(52), 'leg_l': rx(8) * ry(-7), 'shin_l': rx(-12), 'leg_r': rx(34) * ry(4), 'shin_r': rx(-58), 'foot_l': rx(-14) * rz(20), 'foot_r': rx(14)},
                visor=10 + 26 * z, drape=False, feet='free', sword_at=(1, (-.56, .02, .10), (-8, 90, 90)), shield_at=(1, (.05, .10, .53 + .014 * b), (8, -92 + 1.5 * b, 0)))
def eat(t):
    k = track(t, (0, 0), (.24, 1), (.50, 1), (.72, 0), (1, 0)); c = wave(t, 0, 6)
    return pose({'hips': move(.02, 0, -.02) * rz(4), 'chest': rx(3 * k) * rz(6 * k), 'head': rx(-5 * k + 3 * c * (.4 + .6 * (1 - k))) * rz(-6 * k + 8 * (1 - k)), 'plume2': rx(5 * c), 'cape3': rx(-4 * wave(t)), 'bread': size(1), 'braid2': rx(3 * c), 'lids': size(1 if .62 < t < .92 else .001)},
                sheath=True, right=(1, tuple(lerp(a, b, k) for a, b in zip((-.36, -.32, 1.10), (-.14, -.42, 1.30))), rx(22 * k) * ry(18 * k)), sh=(.44, -.24, .92, 48, 0, 0))
def work(t):
    h = track(t, (0, 0), (.08, 0), (.20, 38), (.38, 38), (.55, -36), (.74, -36), (.88, 0), (1, 0)); s = wave(t); tap = 18 * max(0, wave(t, 0, 6)) * bump(t, .56, .62, .78); lid = 1 if .455 < t < .485 or .90 < t < .93 else .001
    b = wave(t, 0, 2)
    return pose({'hips': move(.022 * s, 0, -.02 + .004 * b) * ry(1.5 * s), 'chest': rx(3 + 1.5 * b) * rz(h * .15), 'head': rz(h) * rx(-4), 'plume': ry(-h * .15), 'plume2': rx(5 * b) * ry(6 * wave(t, .1)), 'cape2': rx(-2 * b), 'cape3': rx(-5 * s) * ry(4 * s), 'braid2': rx(3 * b), 'lids': size(lid)},
                sword_at=(1, (-.30, -.38, 1.06), (0, 180, 0)), shield_at=(1, (.52, -.20, .63), (18, -4, 0)), left=(1, (.50, -.26, 1.20), rx(-30), 'room'), feet=((.02, 0, 0), (-.04, -.02, 0, tap)))
def carried(t):
    s, k = wave(t), wave(t, 0, 2); a = 7 * s
    return pose({'root': ry(a) * move(-1.8 * sin(math.radians(a)), 0, .48), 'chest': rx(6) * rz(9 * wave(t, .3)), 'head': rz(28 * wave(t, .1, 2)) * rx(8), 'plume': rx(10 * k), 'plume2': rx(16 * wave(t, .1, 2)), 'cape': rx(-10), 'cape2': rx(5), 'cape3': rx(10 * s), 'tab': rx(14 * k), 'braid': rx(10 * k), 'braid2': rx(16 * wave(t, .1, 2)), 'scroll': rx(20 * k),
                 'leg_l': rx(26 + 36 * k), 'leg_r': rx(26 - 36 * k), 'shin_l': rx(-40 + 24 * wave(t, -.12, 2)), 'shin_r': rx(-40 - 24 * wave(t, -.12, 2)), 'foot_l': rx(-20), 'foot_r': rx(-20)},
                sw=(-.44, -.30, 1.42 + .08 * k, -20 + 24 * wave(t, .1, 2), 40 + 26 * k, 0), sh=(.50, -.20, .98, 62 + 10 * s, 8 * k, 12 * s), visor=UP - 30 * max(0, k), feet='free', drape=False)
def cheer(t):
    j = abs(sin(2 * pi * t)); x = .5 + .5 * cos(4 * pi * t); s = wave(t); z = -.13 + .19 * j; f = .10 * max(0, j - .45) / .55
    return pose({'hips': move(0, 0, z) * ry(4 * s), 'chest': rx(5) * ry(-5 * s), 'head': rx(8) * ry(12 * s), 'plume': rx(-14 * x) * ry(-14 * s), 'plume2': rx(-20 * wave(t, .1, 2)) * ry(-18 * s), 'cape2': rx(-10 * j), 'cape3': rx(-16 * wave(t, .1, 2)), 'tab2': rx(24 * j), 'braid2': rx(24 * j) * ry(12 * s), 'scroll': ry(20 * s)},
                sw=mix((-.46, -.20, 1.42, -6, 4, 0), (-.10, -.44, 1.18, 52, 66, 0), x), sh=mix((.38, -.32, 1.02, 4, -8, 0), (.32, -.36, 1.08, -14, -4, 0), x), visor=UP - 94 * x, feet=((.03, 0, f, 12 * f), (-.03, 0, f, 12 * f)))
def spawn(t):
    z = 2.0 * (1 - clamp(t / .34) ** 2) if t < .34 else 0; k = bump(t, .33, .42, .82); air = 1 - ramp(t, .24, .34); g = track(t, (.42, 1), (.52, 1), (.80, 0)) if t >= .34 else ramp(t, .1, .34)
    p = {'root': move(0, 0, z), 'hips': move(0, 0, -.02 - .33 * max(k, .35 * air)), 'chest': rx(-24 * k - 6 * air), 'head': rx(8 * k + 6 * air), 'plume': rx(26 * air - 16 * k), 'plume2': rx(40 * air - 24 * k), 'cape': rx(-54 * air), 'cape2': rx(-34 * air), 'cape3': rx(-24 * air - 34 * k), 'tab': rx(24 * k), 'tab2': rx(-30 * air), 'braid2': rx(60 * air)}
    if .32 < t < .66: p['dust'] = size(.4 + 1.3 * ramp(t, .32, .5) - 1.69 * ramp(t, .5, .66)) * move(0, 0, 0)
    v = track(t, (0, 0), (.80, 0), (.88, UP + 10), (.94, UP), (1, UP)); l = .10 * air
    return pose(p, sw=mix(S0, (-.48, .02, 1.16, -50, 96, 0), g), sh=mix(B0, (.26, -.38, 1.20, 6, -8, 0), g), visor=v, feet=((.05 * g, -.10 * g, z + l, -26 * air), (-.06 * g, .16 * g, z + l * .4, -30 * air)))

W, R = .88, .54
m.clip('idle', 3.6, idle)
m.clip('walk', W, walk, speed=.56 / (.6 * W)); m.clip('run', R, run, speed=.72 / (.42 * R))
m.clip('attack_a', 1.05, slash); m.clip('attack_b', 1.0, bash); m.clip('special', 2.2, wall)
m.clip('hit', .5, hit); m.clip('death', 1.9, death); m.clip('sleep', 3.6, sleep); m.clip('eat', 2.2, eat)
m.clip('work', 4.0, work); m.clip('carried', 1.2, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.6, spawn)
m.attack('attack_a', 'Long slash', 'melee', .50, 1.5, '#8fc0ff', radius=.8, about='A wide cut from right to left.')
m.attack('attack_b', 'Shield bash', 'melee', .43, 1.2, '#f5b52e', radius=.6, effect='stun', about='Drives the tower shield into the enemy.')
m.attack('special', 'Shield wall', 'self', .62, 0, '#ffe27a', radius=1.8, effect='shield', bone='shield', at=tuple(SH), about='Plants the shield; shields of light stand up on both sides.')
m.done()
