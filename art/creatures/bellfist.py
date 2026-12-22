"""Bellfist: a wandering monk. She fights with wrapped fists, and with the forehead against the bronze bell she carries."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ROPE = '#80603a'
SKIN, SKIN2, ROBE, ROBE2, TROU, WRAP = '#ab6840', '#c47e54', '#e2402a', '#a82318', '#2c3f78', '#f4ecd8'
SASH, BRONZE, BRONZE2, PATINA, HAIR, GOLD = '#ffc12e', '#c07a34', '#e0a24c', '#5fae96', '#231a24', '#ffd257'
m = Model('bellfist', 'Bellfist', height=1.75, side='hero', about='Fast monk who runs past the front line to reach the casters.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, 0, .72), (0, 0, .88), 'root')
m.bone('chest', (0, 0, .92), (0, 0, 1.22), 'hips')
m.bone('head', (0, 0, 1.29), (0, -.02, 1.60), 'chest')
m.bone('hair1', (0, .05, 1.66), (0, .15, 1.78), 'head')
m.bone('hair2', (0, .15, 1.78), (0, .30, 1.62), 'hair1')
m.bones_lr('lid', (.072, -.175, 1.50), (.072, -.175, 1.55), 'head', hidden=True)
m.bones_lr('arm', (.235, 0, 1.21), (.44, .04, 1.00), 'chest')
m.bones_lr('fore', (.44, .04, 1.00), (.43, -.19, .81), 'arm')
m.bones_lr('hand', (.43, -.19, .81), (.43, -.31, .71), 'fore')
m.bones_lr('leg', (.11, 0, .70), (.15, -.10, .40), 'hips')
m.bones_lr('shin', (.15, -.10, .40), (.15, .04, .09), 'leg')
m.bones_lr('foot', (.15, .04, .09), (.15, -.14, .04), 'shin')
m.bone('skirt', (0, -.13, .78), (0, -.18, .42), 'hips')
m.bone('sash1', (.17, -.12, .82), (.20, -.15, .62), 'hips')
m.bone('sash2', (.20, -.15, .62), (.22, -.16, .42), 'sash1')
m.bone('bell', (0, .30, 1.36), (0, .30, 1.56), 'root')
m.bone('clapper', (0, .44, 1.20), (0, .44, .70), 'bell')
m.bones_lr('flash', (.43, -.27, .75), (.43, -.37, .67), 'hand', hidden=True)
m.bone('trail', (-.15, .04, .09), (-.15, .04, -.05), 'shin_r', hidden=True)
m.bone('ring', (0, -.66, .05), (0, -.66, .25), 'root', hidden=True)
m.bone('bowl', (.43, -.27, .80), (.43, -.27, .92), 'hand_l', hidden=True)
m.bone('sticks', (-.43, -.27, .76), (-.43, -.27, .92), 'hand_r', hidden=True)


def brick(bone, at, s, color, rot=None, mirror=False, taper=1.0, metal=False):
    """Plain box of 12 triangles."""
    q = rot.q if rot else Quaternion(); x, y, z = (k / 2 for k in s); v = [Vector(at) + q @ Vector((a * x * k, b * y * k, c * z)) for c, k in ((-1, 1), (1, taper)) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw(v, [[3, 2, 1, 0], [4, 5, 6, 7]] + [[i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i] for i in range(4)], bone, color, mirror=mirror, metal=metal)
def band(bone, at, prof, color, seg, rot=None, **kw):
    """A lathe without its hidden end caps."""
    q = rot.q if rot else Quaternion(); v = [Vector(at) + q @ Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), h)) for r, h in prof for j in range(seg)]
    m.raw(v, [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(prof) - 1) for j in range(seg)], bone, color, **kw)
def thorn(bone, a, b, r, color, seg=4, **kw): m.tube([a, b], [r, r * .05], color, bone, seg=seg, **kw)

# ---- body
m.tube([(0, .01, .64), (0, .01, .74), (0, 0, .88), (0, 0, 1.02), (0, .01, 1.16), (0, .01, 1.25), (0, 0, 1.31)], [(.15, .12), (.185, .145), (.165, .125), (.205, .15), (.225, .15), (.15, .11), (.075, .07)], ROBE, ['hips', 'chest', 'chest'], seg=12)
m.ball('chest', (-.13, -.045, 1.14), (.115, .118, .115), SKIN, seg=8, rings=6)                              # bare right shoulder
m.ball('chest', (-.20, .0, 1.20), (.10, .10, .085), SKIN, seg=8, rings=5)
m.tube([(-.215, -.05, .98), (-.07, -.165, 1.08), (.08, -.150, 1.21), (.17, -.04, 1.285), (.15, .10, 1.27)], [(.018, .038)] * 5, SASH, 'chest', seg=5)     # hem of the robe
m.tube([(0, 0, 1.24), (0, -.005, 1.36)], [.082, .078], SKIN, ['chest', 'head'], seg=8)
m.tube([(0, 0, .765), (0, 0, .80), (0, 0, .87), (0, 0, .895)], [(.175, .14), (.205, .165), (.198, .158), (.165, .125)], SASH, 'hips', seg=12)
m.ball('hips', (.165, -.135, .83), (.06, .05, .055), '#e89a18', seg=6, rings=4)
for dx, l in ((0, 1), (.07, .78)):
    a = Vector((.165 + dx, -.155, .82)); m.tube([a, a + Vector((.02, -.03, -.18 * l)), a + Vector((.035, -.03, -.40 * l))], [(.030, .012), (.042, .012), (.052, .010)], SASH, ['sash1', 'sash2'], seg=6, up=(1, 0, 0))
m.tube([(0, -.125, .80), (0, -.175, .64), (0, -.195, .47)], [(.10, .02), (.125, .022), (.145, .018)], ROBE, 'skirt', seg=8, up=(1, 0, 0))
m.tube([(0, -.194, .50), (0, -.197, .455)], [(.146, .024), (.152, .022)], SASH, 'skirt', seg=8, up=(1, 0, 0))
m.tube([(0, .13, .80), (0, .19, .66), (0, .20, .50)], [(.12, .02), (.16, .022), (.17, .018)], ROBE2, 'hips', seg=8, up=(1, 0, 0))
for i in range(9):                                                                                       # big prayer beads
    a = 2 * pi * (i + .5) / 9 + pi / 2; x, k = cos(a) * .155, (1 - sin(a)) / 2
    m.ball('chest', (x, lerp(.10, -.185, k) , lerp(1.31, 1.06, k ** .8)), .046 if i != 4 else .060, '#6e3a1e' if i % 4 else '#36b09a', seg=5, rings=4)
# ---- head
m.ball('head', (0, -.02, 1.485), (.172, .180, .185), SKIN, seg=10, rings=7)
m.ball('head', (0, -.065, 1.385), (.112, .122, .085), SKIN, seg=8, rings=5)
m.ball('head', (0, .034, 1.555), (.190, .180, .175), HAIR, seg=10, rings=6)
m.ball('head', (.176, -.01, 1.475), (.030, .045, .058), SKIN2, seg=6, rings=4, mirror=True)
m.lathe('head', (.196, -.02, 1.375), [(.034, 0), (.028, .02), (.012, .05)], GOLD, seg=6, metal=True, mirror=True)   # bell earrings
m.ball('head', (.072, -.172, 1.500), (.050, .032, .046), '#ffffff', seg=8, rings=5, mirror=True)
m.ball('head', (.066, -.199, 1.497), (.021, .010, .027), '#2a140c', seg=6, rings=4, mirror=True)
m.ball('lid_l', (.072, -.174, 1.500), (.054, .044, .051), SKIN2, seg=6, rings=5, mirror=True)
brick('head', (.080, -.192, 1.566), (.105, .045, .022), HAIR, rot=ry(-14), mirror=True)
m.ball('head', (0, -.212, 1.455), (.036, .040, .032), SKIN2, seg=6, rings=4)
m.plate('head', [(-.070, .012), (-.045, -.026), (.030, -.034), (.075, .020), (.062, .030), (0, .008)], .024, '#a3302c', at=(.004, -.186, 1.392))
m.plate('head', [(-.056, .008), (-.036, -.012), (.028, -.018), (.063, .018), (0, .004)], .024, '#ffffff', at=(.004, -.193, 1.394))
brick('head', (.125, -.150, 1.440), (.075, .04, .026), ROBE, rot=rz(38) * ry(-8)); brick('head', (-.125, -.150, 1.440), (.075, .04, .026), ROBE, rot=rz(-38) * ry(8))   # cheek paint
m.plate('head', [(-.016, .05), (0, -.03), (.016, .05), (0, .035)], .02, ROBE, at=(0, -.200, 1.575))
m.ball('hair1', (0, .055, 1.735), (.075, .075, .062), HAIR, seg=7, rings=4)
m.tube([(0, .045, 1.69), (0, .055, 1.72)], [.070, .068], ROBE, 'hair1', seg=8)
m.tube([(0, .07, 1.74), (0, .15, 1.80), (0, .25, 1.75), (0, .32, 1.62), (0, .34, 1.52)], [.03, .045, .052, .036, .004], HAIR, ['hair1', 'hair2'], seg=5)
m.tube([(0, .125, 1.785), (0, .165, 1.80)], [.056, .058], ROBE, 'hair1', seg=6)
# ---- arms: left with a sleeve, right bare
S, E, H = Vector((.235, 0, 1.21)), Vector((.44, .04, 1.00)), Vector((.43, -.19, .81))
def mx(p): return Vector((-p[0], p[1], p[2]))
m.tube([S - Vector((.05, 0, -.01)), S.lerp(E, .3), S.lerp(E, .7), E, E.lerp(H, .3)], [.085, .098, .078, .068, .07], SKIN, ['arm_l', 'fore_l'], mirror=True, seg=7)
m.tube([S - Vector((.07, 0, -.015)), S.lerp(E, .25), S.lerp(E, .78), S.lerp(E, .86)], [.10, .118, .128, .10], ROBE, 'arm_l')
m.tube([S.lerp(E, .74), S.lerp(E, .84)], [.131, .131], SASH, 'arm_l')
for k in (.42, .58): m.tube([mx(S.lerp(E, k)), mx(S.lerp(E, k + .07))], [.097 - (k - .42) * .1, .093 - (k - .42) * .1], ROBE, 'arm_r', cap=False)     # arm rings, paint
m.tube([E.lerp(H, .12), E.lerp(H, .3), E.lerp(H, .5), E.lerp(H, .75), H], [.068, .090, .092, .080, .066], WRAP, 'fore_l', mirror=True, seg=7)
for k in (.3, .55, .8): m.tube([E.lerp(H, k - .04), E.lerp(H, k + .05)], [.094 - max(0, k - .5) * .05, .097 - max(0, k - .5) * .05], '#cdbfa0', 'fore_l', mirror=True, cap=False)
u = (H - E).normalized(); ang = math.degrees(math.atan2(-u.z, -u.y)); FQ = rx(-ang)                         # box axes turned so that -Y is along the forearm
F = H + u * .075; m.box('hand_l', F, (.155, .15, .135), WRAP, rot=FQ, bevel=.28, mirror=True)
brick('hand_l', H + u * .150, (.142, .06, .118), SKIN2, rot=FQ, mirror=True)
m.tube([H + u * .178 + FQ.q @ Vector((x, 0, .034)) for x in (-.07, .07)], .019, GOLD, 'hand_l', seg=5, metal=True, mirror=True)
m.ball('hand_l', F + FQ.q @ Vector((-.085, -.02, .03)), (.026, .05, .026), SKIN2, seg=6, rings=4, rot=FQ, mirror=True)
m.tube([H - u * .02 + Vector((.05, .03, 0)), H + Vector((.08, .06, -.06)), H + Vector((.085, .07, -.15))], [(.02, .006), (.024, .006), (.012, .005)], WRAP, 'hand_l', seg=4)     # loose end
# ---- legs
m.tube([(.10, .0, .74), (.125, -.03, .62), (.15, -.09, .44), (.15, -.075, .34), (.15, -.01, .23), (.15, .015, .185)], [.125, .135, .122, .125, .112, .065], TROU, ['leg_l', 'shin_l'], mirror=True, seg=8)
m.tube([(.15, .005, .215), (.15, .025, .15), (.15, .04, .08)], [.066, .064, .060], WRAP, 'shin_l', mirror=True, seg=6)
m.tube([(.15, .012, .185), (.15, .022, .16)], [.074, .074], ROBE, 'shin_l', mirror=True, cap=False)
m.ball('foot_l', (.15, -.045, .055), (.062, .125, .048), SKIN, seg=8, rings=5, mirror=True)
brick('foot_l', (.15, -.045, .014), (.135, .27, .028), '#8a6a34', mirror=True)
m.tube([(.09, -.07, .03), (.15, -.09, .108), (.21, -.07, .03)], [.013] * 3, ROBE, 'foot_l', seg=4, mirror=True)
# ---- the bell
B = Vector((0, .44, .66))
m.lathe('bell', B, [(.24, .30), (.29, .06), (.345, 0), (.375, .0), (.385, .045), (.345, .085), (.318, .16), (.298, .34), (.282, .48), (.235, .60), (.14, .675), (.05, .69)], BRONZE, seg=12, metal=True, color2=BRONZE2)
m.lathe('bell', B, [(.262, .20), (.262, .21)], '#2a1a16', seg=8)
for h, r, c in ((.115, .342, PATINA), (.40, .302, BRONZE2), (.565, .262, PATINA)): band('bell', B, [(r - .02, h - .032), (r + .006, h - .018), (r + .006, h + .018), (r - .03, h + .032)], c, 12, metal=c != PATINA)
for i in range(8):
    a = 2 * pi * (i + .5) / 8
    m.ball('bell', B + Vector((.292 * cos(a), .292 * sin(a), .485)), .034, GOLD, seg=5, rings=3, metal=True)
for i in (1, 3, 5, 7):
    a = 2 * pi * i / 8; q = rz(math.degrees(a) + 90); brick('bell', B + Vector((.306 * cos(a), .306 * sin(a), .255)), (.13, .04, .15), PATINA if i != 1 else ROBE, rot=q)
m.tube([(.07, .44, 1.33), (.085, .44, 1.42), (0, .44, 1.49), (-.085, .44, 1.42), (-.07, .44, 1.33)], [.03, .034, .036, .034, .03], BRONZE2, 'bell', seg=6, metal=True)
m.tube([(0, .44, 1.18), (0, .44, .80)], [.016, .022], '#6e4524', 'clapper', seg=5); m.ball('clapper', (0, .44, .72), (.072, .072, .085), '#8c5a30', seg=6, rings=5)
m.tube([(.085, .38, 1.40), (0, .30, 1.42), (-.085, .38, 1.40)], [.028] * 3, ROPE, 'bell', seg=5)
for s in (1, -1): m.tube([(s * .05, .24, 1.36), (s * .15, .12, 1.32), (s * .185, -.03, 1.285), (s * .185, -.150, 1.14), (s * .20, -.08, .96), (s * .19, .10, .92)], [.028, .032, .032, .030, .028, .026], ROPE, 'chest', seg=5)    # ropes
# ---- effect props
K = H + u * .19
for i in range(8):
    a = i * pi / 4; o = FQ.q @ Vector((cos(a), 0, sin(a))); thorn('flash_l', K, K + o * (.24 if i % 2 else .15), .040, GOLD if i % 2 else '#ffffff', seg=3, glow=4, mirror=True)
for i in range(3):
    a = i * 2 * pi / 3 + .5; o = FQ.q @ Vector((cos(a), 0, sin(a))) * .11; thorn('flash_l', H + o, H + o - u * .42, .028, SASH, seg=3, glow=3, mirror=True)
for i in range(5):
    a = i * 2 * pi / 5; o = Vector((.13 * cos(a), .13 * sin(a), 0)); b = Vector((-.15, .02, .06)) + o; thorn('trail', b, b + Vector((0, -.10, .62 + .12 * (i % 2))), .038, ('#ff8a2a', GOLD)[i % 2], seg=3, glow=4)
for i in range(6):
    a = i * pi / 3; b = Vector((-.15, -.02, -.02)); thorn('trail', b, b + Vector((cos(a) * .24, sin(a) * .24, .02)), .04, '#ffffff', seg=3, glow=4)
def hoop(bone, c, r, w, col, g, n=16): m.tube([c + Vector((r * cos(2 * pi * i / n), r * sin(2 * pi * i / n), 0)) for i in range(n + 1)], [(w, w * .5)] * (n + 1), col, bone, seg=3, glow=g)
C = Vector((0, -.66, .05)); hoop('ring', C, 1.0, .05, GOLD, 3)
b = Vector((.43, -.27, .83)); m.lathe('bowl', b, [(.05, -.05), (.10, -.01), (.115, .04), (.10, .04)], '#3d6fc4', seg=9); m.ball('bowl', b + Vector((0, 0, .04)), (.098, .098, .05), '#ffffff', seg=6, rings=4)
for x in (-.012, .014): m.tube([(-.43 + x, -.27, .70), (-.43 + x * .4, -.27, 1.02)], [.009, .007], ROBE2, 'sticks', seg=4)
m.ball('sticks', (-.43, -.27, 1.02), .028, '#ffffff', seg=6, rings=4)

# ---------- poses
GL, GR = (.16, -.50, 1.14), (-.33, -.22, .97)          # guard: left fist in front, right at the ribs
FL, FR = (.17, -.20, .09), (-.20, .15, .09)
BH = Vector((0, .30, 1.36))
def bell_at(bottom, q): return Pose(q.q, Vector(bottom) - BH - q.q @ (B - BH))
def on_back(p, sx=0, sy=0):
    d = m.deltas(p, 'chest'); q = d['root'].inverted() @ d['chest']; return Pose((Pose(q.to_quaternion()) * rx(sx) * ry(sy)).q, q @ BH - BH)
def level(p, bone, parent, q): p[bone] = Pose(m.deltas(p, parent)[parent].to_quaternion().inverted() @ q.q) * size(1)
def man(p, hl=GL, hr=GR, fl=FL, fr=FR, tl=None, tr=None, kl=(.35, -1, 0), kr=(-.35, -1, 0), el=(.8, .5, -.6), er=(-.8, .5, -.6), legs=True, bell=None, swing=(0, 0), skirt=None, sash=(0, 0)):
    """Legs, then arms to their targets, then the bell on the back, then the cloth."""
    if legs:
        m.reach(p, 'leg_l', 'shin_l', fl, kl, last='foot_l', last_pose=tl); m.reach(p, 'leg_r', 'shin_r', fr, kr, last='foot_r', last_pose=tr)
    p['bell'] = bell or on_back(p, *swing); p.setdefault('clapper', rx(-swing[0] * 2.2) * ry(-swing[1] * 2.2))
    hl, hr = (h(p) if callable(h) else h for h in (hl, hr))
    m.reach(p, 'arm_l', 'fore_l', hl, el); m.reach(p, 'arm_r', 'fore_r', hr, er)
    if skirt is None:
        d = m.deltas(p); inv = d['hips'].inverted(); y = min((inv @ (d['leg' + s] @ m.bones['leg' + s][1])).y for s in ('_l', '_r')); skirt = clamp(math.degrees(math.atan2(-y - .10, .32)), 0, 70) * .8
    p['skirt'] = p.get('skirt', Pose()) * rx(skirt); p['sash1'] = rx(skirt * .7 + sash[0]) * ry(sash[1] + 4); p['sash2'] = rx(sash[0] * 1.3) * ry(sash[1] * 1.3)
    return p
def lids(k): return {'lid_l': size(k), 'lid_r': size(k)} if k > .05 else {}
def add(a, *b): return tuple(a[i] + b[i] for i in range(3))
STAND = move(0, .0, -.075)

def idle(t):
    b = wave(t); c = wave(t, 0, 2)
    p = merge({'hips': STAND * move(.012 * b, 0, .014 * c) * rz(-14), 'chest': rx(-9 + 2 * c) * rz(-4 + 3 * b), 'head': rz(17 - 2 * b) * rx(6 - 2 * c), 'hair1': rx(5 * wave(t, .85, 2)), 'hair2': rx(8 * wave(t, .7, 2)) * ry(6 * wave(t, .2))}, lids(bump(t, .40, .43, .47)))
    return man(p, add(GL, .015 * b, .02 * wave(t, .2, 2), .025 * wave(t, .1, 2)), add(GR, 0, .02 * wave(t, .4, 2), .02 * wave(t, .3, 2)), swing=(2 * wave(t, .8, 2), 2.5 * wave(t, .2)), sash=(4 * wave(t, .7, 2), 5 * wave(t, .1)))
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
def gait(t, stride, lift, duty, run):
    s = wave(t, .25); c = wave(t, .06, 2); A = 1.5 if run else 1              # s: +1 when the left foot is in front
    p = {'hips': move(0, 0, -.075 + .024 * A * c) * rz(-9 * A * -s) * ry(3 * wave(t)) * rx(-9 if run else 0), 'chest': rx(-13 if run else -7) * rz(17 * A * -s) * ry(-3 * wave(t)), 'head': rx(17 if run else 6) * rz(8 * A * s),
         'hair1': rx((26 if run else 4) + 8 * A * wave(t, .85, 2)), 'hair2': rx((30 if run else 4) + 14 * A * wave(t, .7, 2)) * ry(12 * wave(t, .1))}
    m.step(p, t, LEGS, stride, lift, duty, sway=-.25 if run else -.1)
    if run: hl, hr = (.30 - .10 * max(0, -s), -.16 + .32 * s, 1.02 - .14 * s), (-.30 + .10 * max(0, s), -.16 - .32 * s, 1.02 + .14 * s)
    else: hl, hr = (.33 - .05 * max(0, -s), -.18 + .20 * s, .94 - .08 * s), (-.33 + .05 * max(0, s), -.18 - .20 * s, .94 + .08 * s)
    return man(p, hl, hr, legs=False, swing=(4 * A * wave(t, .85, 2), 6 * A * wave(t, .9)), sash=((-26 if run else -6) + 8 * A * wave(t, .7, 2), 7 * wave(t, .1)))
def combo(t):
    """Jab, cross, uppercut."""
    yaw = track(t, (0, 0), (.13, 20), (.25, -24), (.32, -28), (.43, 48), (.50, 44), (.60, 34), (.72, -42), (.80, -36), (1, 0))
    fy = track(t, (0, 0), (.13, .05), (.25, -.12), (.43, -.20), (.60, -.14), (.72, -.20), (1, 0)); fz = track(t, (0, 0), (.13, -.03), (.25, 0), (.43, -.04), (.60, -.15), (.73, .07), (.82, .03), (1, 0))
    hl = track(t, (0, GL), (.13, (.26, -.22, 1.14)), (.25, (.06, -.82, 1.24)), (.31, (.07, -.80, 1.24)), (.43, (.22, -.34, 1.16)), (.60, (.24, -.30, .74)), (.72, (.05, -.66, 1.55)), (.81, (.06, -.58, 1.62)), (1, GL))
    hr = track(t, (0, GR), (.15, (-.24, -.28, 1.10)), (.33, (-.32, -.02, 1.08)), (.43, (-.03, -.96, 1.20)), (.49, (-.04, -.94, 1.20)), (.62, (-.20, -.42, 1.18)), (1, GR))
    p = {'hips': STAND * move(0, fy, fz) * rz(-14 + yaw * .45), 'chest': rx(-9 - 5 * bump(t, .1, .43, .6) + 16 * bump(t, .6, .74, .95)) * rz(-4 + yaw * .7), 'head': rz(17 - yaw * .95) * rx(6 + 8 * bump(t, .6, .74, .95)),
         'hair1': rz(track(t, (0, 0), (.2, -18), (.33, 20), (.5, -34), (.65, 10), (.8, 30), (1, 0))) * rx(20 * bump(t, .1, .45, .95)), 'hair2': rz(track(t, (0, 0), (.25, -24), (.38, 24), (.55, -44), (.7, 0), (.85, 34), (1, 0)))}
    for b, f in (('flash_l', bump(t, .20, .26, .34) + bump(t, .66, .73, .84)), ('flash_r', bump(t, .38, .44, .53))):
        if f > .02: p[b] = size(f)
    rise = bump(t, .62, .74, .92); lf = track(t, (0, FL), (.10, FL), (.22, (.17, -.42, .09)), (.84, (.17, -.42, .09)), (1, FL))
    if .10 < t < .22 or t > .84: lf = add(lf, 0, 0, .05 * sin(pi * ((t - .10) / .12 if t < .5 else (t - .84) / .16)))
    return man(p, hl, hr, fl=add(lf, 0, 0, .03 * rise), fr=add(FR, 0, -.02 * rise, .05 * rise + .03 * bump(t, .33, .44, .6)), tr=rx(-20 * rise - 14 * bump(t, .33, .44, .6)), tl=rx(-10 * rise), er=(-.9, .2, -.5), el=(.8, .3, -.7),
               swing=(5 * wave(t, 0, 3) * bump(t, .1, .5, .98), 9 * wave(t, .1, 2) * bump(t, .1, .5, .98)), sash=(-22 * bump(t, .15, .45, .95), 16 * wave(t, 0, 2) * bump(t, .1, .5, .98)))
def kick(t):
    """Crouch, leap, right heel first, land in front, hop back."""
    y = track(t, (0, 0), (.18, .06), (.44, -.42), (.56, -.52), (.68, -.52), (.82, -.50), (.96, 0), (1, 0)); z = track(t, (0, 0), (.18, -.20), (.40, .44), (.52, .44), (.66, -.02), (.72, -.17), (.84, .02), (.90, .05), (1, 0))
    k = ramp(t, .22, .42) * (1 - ramp(t, .54, .66)); c = bump(t, 0, .18, .32)
    hop = ramp(t, .80, .96); up = .09 * sin(pi * clamp((t - .80) / .16)); fl0, fr0 = add(FL, 0, -.52 + .52 * hop, up), add(FR, 0, -.52 + .52 * hop, up * .8)
    air_l, air_r = (.13, y + .20, .66 + z - .20), track(t, (0, (-.12, y - .10, .52 + z)), (.32, (-.12, y - .20, .66 + z)), (.42, (-.05, y - .655, .74 + z)), (1, (-.05, y - .655, .72 + z)))
    off, on = ramp(t, .20, .32), ramp(t, .56, .67)
    l = lambda a, b, q: tuple(lerp(a[i], b[i], q) for i in range(3))
    fl, fr = l(l(FL, air_l, off), fl0, on), l(l(FR, air_r, off), fr0, on)
    p = {'hips': STAND * move(0, y, z) * rz(-14 + 62 * k) * rx(27 * k - 14 * c), 'chest': rx(-9 + 30 * k - 22 * c - 16 * bump(t, .6, .72, .9)) * rz(-4 - 16 * k), 'head': rz(17 - 42 * k) * rx(6 - 40 * k + 20 * c + 10 * bump(t, .6, .72, .9)),
         'hair1': rx(track(t, (0, 0), (.18, -10), (.4, 50), (.6, 30), (.72, -30), (.86, 14), (1, 0))), 'hair2': rx(track(t, (0, 0), (.22, -20), (.45, 60), (.6, 50), (.75, -40), (.9, 16), (1, 0)))}
    tr = bump(t, .34, .44, .62)
    if tr > .02: p['trail'] = size(tr)
    hl = track(t, (0, GL), (.18, (.40, .06, .80)), (.40, (.34, y0 - .38, 1.62)), (.55, (.36, -.80, 1.60)), (.70, (.38, -.70, .92)), (.84, (.24, -.84, 1.12)), (1, GL)) if (y0 := -.40) else 0
    hr = track(t, (0, GR), (.18, (-.42, .10, .80)), (.40, (-.44, -.16, 1.32)), (.55, (-.46, -.26, 1.30)), (.70, (-.40, -.62, .84)), (.84, (-.28, -.70, 1.00)), (1, GR))
    return man(p, hl, hr, fl, fr, tl=rx(-45 * k), tr=rx(84 * k), kl=(.3, -1, .1), kr=(-.35, -1 + .7 * k, 1.2 * k), swing=(track(t, (0, 0), (.18, 6), (.40, -14), (.6, 6), (.72, 15), (.85, -7), (1, 0)), 0), skirt=62 * k + 20 * c + 24 * bump(t, .62, .72, .9), sash=(-55 * k + 14 * c, 0))
def toll(t):
    """Heaves the bell over her head, plants it on the floor and rings it with her forehead."""
    G = (0, -.70, 0); lift = track(t, (0, 0), (.12, 0), (.13, 0), (.36, 1), (.42, 2), (.76, 2), (.90, 3), (.96, 3), (1, 3))
    front = ramp(t, .32, .42) * (1 - ramp(t, .76, .84)); over = bump(t, .16, .31, .42) + bump(t, .74, .84, .94)
    butt = track(t, (0, 0), (.42, 0), (.52, -1), (.56, 1), (.60, .8), (.72, .25), (.78, 0), (1, 0)); crouch = bump(t, 0, .11, .24)
    diz = bump(t, .58, .64, .80); w = wave(t, 0, 11) * bump(t, .555, .575, .74)
    p = {'hips': STAND * move(0, -.10 * front + .10 * over - .06 * max(butt, 0) + .05 * max(-butt, 0), -.12 * crouch - .17 * front - .06 * max(butt, 0) + .08 * max(-butt, 0) + .03 * over) * rz(-14 * (1 - front) * (1 - clamp(over))) * rx(-10 * front),
         'chest': rx(-9 - 20 * crouch - 18 * front - 24 * max(butt, 0) + 44 * max(-butt, 0) + 16 * over) * rz(-4 * (1 - front)) * ry(7 * diz * wave(t, 0, 7)), 'head': rx(6 + 14 * crouch - 14 * max(butt, 0) + 26 * max(-butt, 0) - 6 * over) * rz(17 * (1 - front)) * ry(18 * diz * wave(t, .1, 7)) * rz(14 * diz * wave(t, .35, 7)),
         'hair1': rx(track(t, (0, 0), (.3, -20), (.42, 40), (.52, 30), (.58, -60), (.68, 10), (1, 0))), 'hair2': rx(track(t, (0, 0), (.3, -20), (.45, 40), (.52, 40), (.6, -70), (.7, 14), (1, 0)))}
    back = on_back(p); free = ramp(t, .10, .18) * (1 - ramp(t, .92, 1))
    fly = lambda a, b, u: track(clamp(u), (0, (0, .52, .62, 0)), (.38, (0, .60, 1.20, 12)), (.70, (0, .06, 1.78, 0)), (.85, (0, -.60, 1.45, -26)), (1, (0, -.70, 0, 0)))
    u = (t - .12) / .30 if t < .6 else 1 - (t - .76) / .20
    x, y, z, a = fly(0, 0, u); z = max(z, 0) + (.05 * bump(t, .42, .445, .48)); tip = a + 2.5 * w - 9 * bump(t, .55, .575, .64); z = max(z, .38 * (abs(sin(math.radians(tip))) + abs(sin(math.radians(3 * w)))))
    bell = blend(dict(b=back), dict(b=bell_at((x + .02 * w, y, z), rx(tip) * ry(3 * w))), free)['b']
    hz = track(t, (0, .10), (.31, .03), (.42, .30), (.76, .30), (.86, .03), (1, .10)); grip = ramp(t, .02, .12) * (1 - ramp(t, .90, 1))
    def hold(s, g): return lambda q: tuple(lerp(g[i], m.point(q, 'bell', B + Vector((s * lerp(.40, .33, hz / .3), -.10, hz)))[i], grip) for i in range(3))
    p['clapper'] = move(0, 0, .16 * free) * rx(30 * w)
    if t > .55 and t < .80: p['ring'] = size(track(t, (.55, .30), (.68, 2.3), (.80, 2.7))) * move(0, -.04, .02)
    return man(merge(p, lids(1) if .565 < t < .70 else {}), hold(1, GL), hold(-1, GR), fl=lerp3(FL, (.30, -.24, .09), t), fr=lerp3(FR, (-.30, -.10, .09), t), kl=(.9, -1, 0), kr=(-.9, -1, 0), el=(1, .3, -.2), er=(-1, .3, -.2), bell=bell, sash=(10 * wave(t, 0, 3) * bump(t, .05, .5, .95), 0))
def lerp3(a, b, t):
    """A short step to b at the start of the bell toll and back at its end."""
    k = ramp(t, .04, .12) - ramp(t, .92, 1.0); s = .04 * (sin(pi * clamp((t - .04) / .08)) + sin(pi * clamp((t - .92) / .08))); return (lerp(a[0], b[0], k), lerp(a[1], b[1], k), a[2] + s)
def hit(t):
    k = bump(t, 0, .22, 1); s = bump(t, .12, .42, 1)
    p = merge({'hips': STAND * move(.02 * k, .10 * k, -.04 * k) * rz(-14 - 14 * k) * rx(8 * k), 'chest': rx(-9 + 26 * k) * rz(-4 - 18 * k), 'head': rx(6 + 18 * k) * rz(17 + 22 * k) * ry(-12 * k), 'hair1': rx(-40 * k + 20 * s), 'hair2': rx(-50 * s)}, lids(ramp(t, .04, .12) * (1 - ramp(t, .5, .65))))
    return man(p, add(GL, .16 * k, .14 * k, .22 * k), add(GR, -.18 * k, .06 * k, .20 * k), swing=(-14 * s, 9 * s), sash=(24 * s, 10 * s))
def death(t):
    """Knees give way, falls on her face; the bell rolls off and rocks itself to rest."""
    kn = ramp(t, .10, .32); f = track(t, (0, 0), (.30, .12), (.52, 1), (.58, .95), (.64, 1), (1, 1)); st = bump(t, 0, .10, .3)
    p = merge({'hips': move(.0, lerp(.0, .02, f) + .05 * st, lerp(-.075 - .30 * kn, -.555, f)) * rz(-14 * (1 - kn)) * rx(10 * st - 87 * f), 'chest': rx(-9 + 20 * st - 10 * kn * (1 - f) + 8 * f) * rz(-4 * (1 - f)), 'head': rx(6 + 14 * st + 4 * f) * rz(17 * (1 - f) - 72 * ramp(t, .35, .6)),
               'hair1': rx(-30 * bump(t, .3, .5, .7)) * rz(-20 * f), 'hair2': rz(-40 * ramp(t, .45, .7)) * rx(-30 * f)}, lids(ramp(t, .40, .50)))
    kneel_l, kneel_r = (.15, .22, .10), (-.17, .26, .10); lie_l, lie_r = (.20, .64, .10), (-.13, .66, .10)
    L = lambda a, b, k: tuple(lerp(a[i], b[i], k) for i in range(3)); fl, fr = L(L(FL, kneel_l, kn), lie_l, f), L(L(FR, kneel_r, kn), lie_r, f)
    hl = track(t, (0, GL), (.12, (.44, -.10, 1.30)), (.32, (.42, -.30, .66)), (.52, (.38, -.98, .09)), (1, (.38, -1.00, .08))); hr = track(t, (0, GR), (.12, (-.46, -.06, 1.24)), (.32, (-.40, -.10, .60)), (.52, (-.50, -.42, .09)), (1, (-.52, -.40, .08)))
    r = ramp(t, .46, .66); rock = 22 * cos((t - .66) * 34) * math.exp(-(t - .66) * 9) if t > .66 else 22 * r; hop = .10 * bump(t, .46, .55, .64); yb = -.42
    lie = bell_at((.80 + rock * .0065, yb, .385), rz(-14) * rx(99) * rz(-rock - 60 + 60 * r)); back = on_back(p, -8 * st + 10 * kn * (1 - f), 6 * st)
    b = blend(dict(b=back), dict(b=lie), r)['b']; b.loc.z += .30 * sin(pi * r) * (1 - r) + hop; p['clapper'] = rx(-25 * ramp(t, .5, .66)) * ry(.6 * rock) * size(1)
    return man(p, hl, hr, fl, fr, tl=rx(-30 * kn - 135 * f), tr=rx(-30 * kn - 135 * f), kl=(.4, -1 + .6 * f, -.9 * f), kr=(-.4, -1 + .6 * f, -.9 * f), el=(.9, .4, .1), er=(-.9, .4, .1), bell=b, skirt=lerp(34 * kn, 4, f), sash=(10 * st + 45 * kn * (1 - f) ** 2 - 14 * f, 0))
def sleep(t):
    b = wave(t); p = merge({'hips': move(0, -.13, -.53) * rx(7), 'chest': rx(6 + 2.5 * b) * size(1 + .012 * b), 'head': rx(-24 + 5 * b) * ry(13 + 2 * b), 'hair1': rx(-20) * ry(10), 'hair2': rx(-24 + 4 * b)}, lids(1))
    return man(p, (.33, -.36, .30), (-.33, -.36, .30), (-.13, -.42, .075), (.13, -.50, .075), tl=rz(70) * ry(20), tr=rz(-70) * ry(-20), kl=(1, -.35, .12), kr=(-1, -.35, .12), bell=bell_at((0, .40, 0), rx(-3)), skirt=74, sash=(-34, 24))
def eat(t):
    """Rice, fast: the sticks go bowl, mouth, bowl, mouth."""
    k = .5 + .5 * wave(t, .75, 2); c = wave(t, 0, 4)
    p = {'hips': STAND * rz(-6), 'chest': rx(-7) * rz(4 * wave(t)), 'head': rx(-10 + 9 * k + 2 * c) * rz(5), 'hair1': rx(5 * c), 'hair2': rx(8 * wave(t, .8, 4))}
    man(p, (.15, -.33, 1.13), (lerp(-.02, -.07, k), lerp(-.52, -.44, k), lerp(1.22, 1.26, k)), el=(.9, .2, -.5), er=(-1, .1, .1), swing=(2 * c, 0), sash=(3 * c, 0))
    level(p, 'bowl', 'hand_l', rx(8)); level(p, 'sticks', 'hand_r', rx(lerp(-150, 52, k) if False else lerp(30, 62, k)) * ry(lerp(38, 30, k))); return p
def work(t):
    """Stands guard on one leg, like a crane, and keeps wobbling."""
    b = wave(t); w = wave(t, 0, 3) * (.5 + .5 * wave(t, .1)); o = .5 - .5 * cos(2 * pi * t)
    p = merge({'hips': move(-.10 + .02 * w, 0, -.02 + .012 * wave(t, 0, 2)) * ry(-3 + 4 * w), 'chest': rx(-3 + 2 * b) * ry(4 - 7 * w), 'head': rx(3) * rz(24 * wave(t, .15)) * ry(-4 * w), 'hair1': ry(8 * w), 'hair2': ry(14 * w) * rx(5 * b)}, lids(bump(t, .45, .5, .55)))
    return man(p, (lerp(.085, .56, o) - .02, lerp(-.40, -.12, o), lerp(1.17, 1.42, o) + .05 * w), (lerp(-.085, -.60, o) - .02, lerp(-.40, -.12, o), lerp(1.17, 1.42, o) - .05 * w), fl=(.02, -.13, .52 + .02 * b), fr=(-.11, .0, .09), tl=rx(-38) * rz(-20), kl=(1, -.9, .2), kr=(-.2, -1, 0), el=(1, .2, -.7), er=(-1, .2, -.7), swing=(2 * b, -6 * w), skirt=24, sash=(4 * b, 8 * w))
def carried(t):
    s = wave(t); k = wave(t, 0, 2); q = wave(t, .25, 2); U = .50
    p = merge({'root': move(0, 0, U), 'hips': rx(-10 + 4 * k) * ry(7 * s) * rz(8 * s), 'chest': rx(-6) * ry(4 * s), 'head': rx(20) * rz(22 * wave(t, .1)), 'hair1': rx(-16 + 8 * k), 'hair2': rx(-20 + 14 * q)})
    return man(p, (.44 + .10 * q, -.22 - .20 * k, 1.42 + U + .16 * q), (-.44 - .10 * q, -.22 + .20 * k, 1.42 + U - .16 * q), (.16, -.12 - .28 * k, .20 + U - .02 * k), (-.16, -.12 + .28 * k, .20 + U + .02 * k), tl=rx(-25), tr=rx(-25), el=(1, .4, -.3), er=(-1, .4, -.3), swing=(9 - 3 * k, -9 * s), sash=(8 * k, 12 * s))
def cheer(t):
    """Hip bumps left and right, so that the bell on her back rings along."""
    s = wave(t); j = abs(wave(t, .25)); u = clamp(1.5 * s, -1, 1); a = .5 + .5 * u
    p = {'hips': move(.09 * u, 0, -.10 + .07 * j) * ry(-13 * u) * rz(8 * u), 'chest': ry(17 * u) * rx(4), 'head': ry(-14 * u) * rx(8), 'hair1': ry(-26 * wave(t, .9)), 'hair2': ry(-36 * wave(t, .8))}
    return man(p, (lerp(.40, .34, a), lerp(-.30, -.10, a), lerp(1.04, 1.76, a)), (lerp(-.34, -.40, a), lerp(-.10, -.30, a), lerp(1.76, 1.04, a)), (.21, -.02, .09 + .09 * max(0, -s)), (-.21, -.02, .09 + .09 * max(0, s)), tl=rx(-20 * max(0, -s)), tr=rx(-20 * max(0, s)), el=(1, .1, -.3), er=(-1, .1, -.3), swing=(0, 20 * wave(t, .9)), sash=(0, -20 * wave(t, .85)))
def spawn(t):
    """Drops in, lands on fist and knee, the bell rings on; then rises and salutes, fist on fist."""
    z = track(t, (0, 2.6), (.27, 0), (1, 0)) if t > .27 else 2.6 * (1 - (t / .27) ** 2); c = track(t, (0, 0), (.22, .1), (.32, 1), (.46, .92), (.66, 0), (1, 0)); a = 1 - ramp(t, .22, .30); sal = bump(t, .60, .70, .96) if t < .70 else 1 - ramp(t, .84, 1)
    p = merge({'hips': STAND * move(0, 0, z - .30 * c + .10 * a) * rz(-14 + 14 * sal) * rx(-14 * c), 'chest': rx(-9 - 26 * c + 8 * sal - 12 * bump(t, .66, .76, .90)) * rz(-4 + 4 * sal + 22 * c), 'head': rx(6 + 22 * c - 16 * bump(t, .66, .76, .90)) * rz(17 - 17 * sal - 14 * c),
               'hair1': rx(60 * a - 40 * bump(t, .26, .36, .55)), 'hair2': rx(70 * a - 50 * bump(t, .28, .4, .6))}, lids(bump(t, .68, .76, .86)))
    L = lambda a, b, k: tuple(lerp(a[i], b[i], k) for i in range(3))
    hl = L(L(GL, (.50, .10, 1.05), c), (.075, -.42, 1.19), sal * (1 - c)); hr = L(L(GR, (-.10, -.44, .16), c), (-.075, -.42, 1.19), sal * (1 - c)); hl, hr = add(hl, .25 * a, .3 * a, z + .4 * a), add(hr, -.2 * a, .15 * a, z + .45 * a)
    if .28 < t < .50: p['ring'] = size(track(t, (.28, .2), (.42, 1.1), (.50, 1.2))) * move(0, .50, 0)
    sw = math.exp(-max(0, t - .3) * 7) * (t > .27) * (1 - ramp(t, .85, 1))
    return man(p, hl, hr, add(FL, 0, .0, z + .20 * a), add(FR, 0, .10 * c, z + .10 * a + .11 * c), tl=rx(-25 * a), tr=rx(-40 * a - 40 * c), swing=(20 * sin((t - .27) * 40) * sw, 8 * sin((t - .27) * 34) * sw), sash=(-50 * a + 14 * bump(t, .27, .36, .5), 0))

m.clip('idle', 2.4, idle)
m.clip('walk', .84, lambda t: gait(t, .62, .11, .6, False), speed=.62 / (.6 * .84))
m.clip('run', .50, lambda t: gait(t, .80, .20, .40, True), speed=.80 / (.40 * .50))
m.clip('attack_a', 1.1, combo); m.clip('attack_b', 1.25, kick); m.clip('special', 2.6, toll)
m.clip('hit', .45, hit); m.clip('death', 1.8, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 1.3, eat)
m.clip('work', 3.6, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Three-beat combo', 'melee', [.28, .48, .80], 1.2, GOLD, about='Jab, cross, uppercut.')
m.attack('attack_b', 'Flying kick', 'leap', .55, 3.5, '#ff8a2a', effect='push', radius=.6, bone='foot_r', at=(-.15, -.05, .05), about='Leaps at a caster behind the line, heel first.')
m.attack('special', 'Bell toll', 'area', 1.46, 0, GOLD, damage='holy', effect='stun', radius=3.0, bone='bell', at=(0, .44, .70), about='Plants the bell and rings it with her forehead; everything near is stunned.')
m.done()
