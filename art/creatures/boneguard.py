"""Boneguard: the cheap foot soldier. Bare bones held together by a small green soul light, under a cooking pot."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

BONE, BONE2, DARK, SOUL = '#cdbb94', '#efe4c4', '#241722', '#6dffb0'
POT, RUST, STEEL, CLOTH, MOSS, LEATHER = '#75584c', '#b4562a', '#9c958f', '#7a3f92', '#5d7a3a', '#5b3822'
m = Model('boneguard', 'Boneguard', height=1.7, side='dungeon', about='Cheap foot soldier; rises from the crypt and does not mind falling apart.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .72), (0, .02, .82), 'root')
m.bone('spine', (0, .05, .80), (0, .06, .93), 'hips')
m.bone('chest', (0, .06, .94), (0, .03, 1.2), 'spine')
m.bone('neck', (0, .03, 1.21), (0, .0, 1.28), 'chest')
m.bone('head', (0, -.01, 1.29), (0, -.01, 1.56), 'neck')
m.bone('jaw', (0, -.04, 1.36), (0, -.18, 1.31), 'head')
m.bone('eyes', (0, -.18, 1.47), (0, -.18, 1.55), 'head')
m.bone('helmet', (0, .01, 1.55), (0, .01, 1.72), 'head')
m.bone('soul', (0, .0, 1.04), (0, .0, 1.16), 'chest')
m.bone('scarf1', (.06, .13, 1.21), (.10, .22, 1.02), 'chest')
m.bone('scarf2', (.10, .22, 1.02), (.13, .26, .80), 'scarf1')
m.bone('rag', (0, -.10, .72), (0, -.12, .45), 'hips')
m.bone('ragb', (0, .12, .72), (0, .15, .45), 'hips')
m.bones_lr('arm', (.24, .03, 1.17), (.31, .03, .93), 'chest')
m.bones_lr('fore', (.31, .03, .93), (.34, -.07, .71), 'arm')
m.bones_lr('hand', (.34, -.07, .71), (.35, -.10, .62), 'fore')
m.bones_lr('leg', (.10, .02, .70), (.12, -.02, .39), 'hips')
m.bones_lr('shin', (.12, -.02, .39), (.12, .03, .09), 'leg')
m.bones_lr('foot', (.12, .03, .09), (.12, -.12, .04), 'shin')
m.bone('shield', (.35, -.15, .655), (.35, -.15, .85), 'hand_l')
m.bone('sword', (-.35, -.105, .645), (-.35, -.35, .645), 'hand_r')
m.bone('mug', (-.35, -.105, .645), (-.35, -.105, .80), 'hand_r', hidden=True)
m.bone('drops', (0, -.02, .95), (0, -.02, 1.05), 'root', hidden=True)
m.bone('trail', (-.20, -.15, 1.05), (-.20, -.15, 1.25), 'root', hidden=True)
m.bone('dirt', (0, 0, .02), (0, 0, .2), 'root', hidden=True)
m.bone('wisps', (0, 0, .4), (0, 0, .6), 'root', hidden=True)


# ---- body
def V(*a): return Vector(a[0] if len(a) == 1 else a)
def cube(bone, at, size3, color, rot=None, taper=1.0, **kw):
    """A plain block of 12 triangles, for teeth and vertebrae."""
    q = rot.q if rot else Quaternion(); x, y, z = (a / 2 for a in size3); k = taper
    v = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z)]
    m.raw([V(at) + q @ V(p) for p in v], [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
def stick(bone, a, b, r, mirror=True, seg=5, knob=1.75, color=BONE):
    """A long bone with knobs, a little shorter than its joints so that gaps show."""
    a, b = V(a), V(b); d = b - a
    m.tube([a + d * k for k in (.05, .13, .30, .70, .87, .95)], [r * .9, r * knob, r * .92, r * .92, r * knob, r * .9], color, bone, seg=seg, mirror=mirror, color2=BONE2)

# pelvis
m.ball('hips', (.085, .035, .755), (.085, .04, .085), BONE, seg=8, rings=5, rot=ry(32), mirror=True, color2=BONE2)
cube('hips', (0, .055, .74), (.10, .08, .13), BONE, taper=1.2)
cube('hips', (0, -.03, .67), (.15, .06, .05), BONE)
# spine and ribs
for i in range(3):
    z = .825 + i * .05; cube('spine', (0, .055 + .004 * i, z), (.085, .075, .036), BONE, taper=1.15); m.spike('spine', (0, .08, z), (0, .145, z - .015), .018, BONE, seg=4)
for i in range(4):
    cube('chest', (0, .115 - .012 * i, .965 + i * .062), (.07, .06, .045), BONE)
for i, (z, w, f) in enumerate(((1.165, .165, .10), (1.10, .205, .135), (1.03, .21, .14), (.965, .175, .10))):
    for s in (1, -1):
        path = [(0, .115, z), (s * w * .72, .13, z + .012), (s * w, .03, z - .015), (s * w * .72, -f * .85, z - .035), (s * .022, -f - .01, z - .03)]
        if i == 3: path = path[:3] if s > 0 else path[:4]                       # short last pair, one broken off
        m.tube(path, [.019, .022, .022, .021, .019][:len(path)], BONE, 'chest', seg=4, color2=BONE2)
m.tube([(0, -.115, 1.18), (0, -.15, 1.09), (0, -.15, .985)], [.032, .03, .014], BONE2, 'chest', seg=5)
m.tube([(.02, -.09, 1.185), (.13, -.06, 1.205), (.225, .02, 1.195)], [.02, .017, .028], BONE2, 'chest', seg=5, mirror=True)
m.plate('chest', [(.08, 1.15), (.11, 1.02), (.20, 1.17), (.13, 1.19)], .05, BONE, at=(0, .125, 0), mirror=True)
for i in range(2): cube('neck', (0, .02 - i * .012, 1.225 + i * .04), (.07, .065, .03), BONE2)
# soul light
m.tube([(0, 0, .985), (0, 0, 1.01), (0, 0, 1.05), (0, .005, 1.10), (0, .0, 1.15)], [.012, .046, .056, .028, .003], SOUL, 'soul', seg=6, glow=4)
# ---- skull
m.ball('head', (0, .0, 1.475), (.19, .195, .165), BONE, seg=12, rings=8, color2=BONE2)
m.box('head', (0, -.115, 1.375), (.21, .15, .095), BONE, taper=1.25, color2=BONE2)
m.ball('head', (.125, -.12, 1.41), (.055, .055, .035), BONE2, seg=6, rings=4, mirror=True)
m.ball('head', (.080, -.165, 1.47), (.062, .042, .060), DARK, seg=8, rings=5)
m.ball('head', (-.082, -.162, 1.475), (.070, .045, .069), DARK, seg=8, rings=5)                    # one socket bigger
m.tube([(.018, -.205, 1.52), (.08, -.212, 1.545), (.145, -.165, 1.53)], [.017, .024, .014], BONE2, 'head', seg=5)
m.tube([(-.018, -.205, 1.515), (-.085, -.208, 1.565), (-.155, -.155, 1.565)], [.017, .025, .014], BONE2, 'head', seg=5)   # raised brow
m.ball('eyes', (.076, -.208, 1.468), (.029, .014, .029), SOUL, seg=6, rings=4, glow=5)
m.ball('eyes', (-.080, -.208, 1.476), (.036, .014, .036), SOUL, seg=6, rings=4, glow=5)
m.plate('head', [(-.024, 1.392), (.024, 1.392), (.004, 1.445)], .03, DARK, at=(0, -.196, 0))
for i, x in enumerate((-.078, -.047, -.016, .016, .078)): cube('head', (x, -.182 + abs(x) * .25, 1.325), (.026, .026, .042), BONE2)     # a gap: lost tooth
cube('head', (0, -.14, 1.345), (.17, .06, .02), DARK)
for a, b in (((.10, 1.60), (.135, 1.50)), ((.135, 1.55), (.17, 1.56))): m.tube([(a[0], -.13, a[1] - .03), (b[0], -.115, b[1] - .02)], .007, DARK, 'head', seg=4)
# jaw
m.tube([(.135, .0, 1.375), (.13, -.06, 1.30), (.085, -.15, 1.275), (0, -.185, 1.27), (-.085, -.15, 1.275), (-.13, -.06, 1.30), (-.135, .0, 1.375)], [.018, .028, .032, .038, .032, .028, .018], BONE, 'jaw', seg=5, color2=BONE2)
for x in (-.062, -.031, 0, .031, .062): cube('jaw', (x, -.18 + abs(x) * .4, 1.310), (.025, .024, .032), BONE2)
# ---- cooking pot
R = rx(21) * ry(-7)
m.lathe('helmet', (0, .025, 1.56), [(.235, -.02), (.25, .0), (.247, .018), (.213, .03), (.218, .12), (.20, .165), (.07, .178)], POT, seg=12, rot=R, metal=True, jitter=.012, color2='#94776a')
m.lathe('helmet', (0, .025, 1.56), [(.226, .035), (.229, .062), (.226, .065)], RUST, seg=12, rot=R, metal=True)
m.tube([(-.19, .07, 1.655), (-.29, .115, 1.68), (-.40, .16, 1.70), (-.475, .19, 1.705)], [(.022, .026), (.022, .02), (.024, .033), (.02, .038)], LEATHER, 'helmet', seg=6)
m.ball('helmet', (.09, -.10, 1.735), (.075, .06, .02), RUST, seg=7, rings=4, rot=R)
m.ball('helmet', (-.06, .1, 1.705), (.05, .07, .02), RUST, seg=7, rings=4, rot=R)
cube('helmet', (.215, -.06, 1.61), (.04, .10, .07), '#4c3a38', rot=R * rz(18))                              # riveted patch
# ---- scarf
ring = [(.115 * sin(a) * 1.05, .02 - .115 * cos(a), 1.215 + .018 * cos(a)) for a in [2 * pi * i / 9 for i in range(10)]]
m.tube(ring, [.040, .046, .038, .044, .04, .046, .038, .044, .046, .040], CLOTH, 'chest', seg=5)
m.tube([(.06, .12, 1.22), (.08, .19, 1.12), (.10, .23, 1.0), (.12, .26, .88), (.13, .27, .78)], [(.045, .024), (.062, .016), (.075, .014), (.085, .012), (.05, .008)], CLOTH, ['scarf1', 'scarf2'], seg=6, color2='#93539f')
# ---- belt, rag
m.tube([(.125 * sin(a) , .02 - .115 * cos(a), .725 + .02 * sin(a)) for a in [2 * pi * i / 8 for i in range(9)]], .024, LEATHER, 'hips', seg=5)
cube('hips', (.03, -.105, .73), (.075, .03, .065), RUST, metal=True, rot=ry(14))
m.plate('rag', [(-.075, .72), (-.085, .50), (-.045, .44), (-.01, .50), (.03, .41), (.07, .52), (.075, .72)], .03, CLOTH, at=(0, -.105, 0))
m.plate('ragb', [(-.075, .72), (-.08, .54), (-.03, .45), (.01, .52), (.05, .47), (.08, .55), (.075, .72)], .03, '#5f3173', at=(0, .13, 0))
cube('hips', (-.135, .03, .66), (.07, .10, .10), LEATHER, rot=ry(-12))                                       # purse
# ---- arms and legs
stick('arm_l', (.24, .03, 1.17), (.31, .03, .93), .026)
stick('fore_l', (.30, .03, .93), (.33, -.07, .71), .019, knob=1.6)
stick('fore_l', (.335, .03, .92), (.36, -.06, .72), .014, seg=4, knob=1.5)
m.ball('hand_l', (.352, -.095, .672), (.032, .055, .042), BONE, seg=6, rings=4, mirror=True, color2=BONE2)
for i in range(3):
    y = -.140 + i * .036
    m.tube([(.375, y, .675), (.398, y, .63), (.365, y - .004, .595), (.33, y, .605)], [.015, .017, .015, .008], BONE2, 'hand_l', seg=4, mirror=True)
m.tube([(.335, -.13, .68), (.305, -.145, .655), (.315, -.15, .62)], [.016, .015, .007], BONE2, 'hand_l', seg=4, mirror=True)
stick('leg_l', (.10, .02, .70), (.12, -.02, .39), .029)
stick('shin_l', (.112, -.022, .39), (.112, .02, .09), .021, knob=1.7)
stick('shin_l', (.145, -.01, .37), (.142, .03, .10), .013, seg=4, knob=1.4)
m.ball('leg_l', (.12, -.055, .395), (.032, .022, .036), BONE2, seg=5, rings=3, mirror=True)
m.ball('foot_r', (-.12, .035, .045), (.04, .055, .042), BONE, seg=6, rings=4)
for i in range(3): m.tube([(-.095 - i * .026, .0, .055), (-.085 - i * .036, -.09, .038), (-.078 - i * .043, -.165, .014)], [.02, .017, .013], BONE2, 'foot_r', seg=4)
m.tube([(.122, .025, .27), (.122, .03, .20), (.122, .035, .10)], [.082, .066, .068], LEATHER, 'shin_l', seg=8)         # the one boot it still has
m.tube([(.122, .025, .28), (.122, .025, .245)], .088, '#7d5232', 'shin_l', seg=8)
m.ball('foot_l', (.125, -.03, .055), (.075, .135, .058), LEATHER, seg=8, rings=5)
cube('foot_l', (.125, -.03, .015), (.15, .27, .03), '#33201a')
# pauldron on the sword arm
m.lathe('arm_r', (-.255, .03, 1.165), [(.115, 0), (.12, .015), (.10, .06), (.05, .09)], RUST, seg=8, rot=ry(-28), metal=True, color2='#c98250')
m.spike('arm_r', (-.285, .03, 1.235), (-.345, .03, 1.35), .03, STEEL, seg=5, metal=True)
# ---- shield: chipped, with an arrow still in it
SH = V(.35, -.165, .655); N = 16
rad = [.265] * N; rad[2], rad[3], rad[10] = .185, .215, .225
out = [(rad[i] * cos(2 * pi * i / N), rad[i] * sin(2 * pi * i / N)) for i in range(N)]
m.plate('shield', out, .06, MOSS, at=SH, color2='#7d9a48')
rim = [SH + V(x * 1.01, .0, z * 1.01) for x, z in out]
m.tube([rim[(4 + i) % N] for i in range(15)], .022, POT, 'shield', seg=5, metal=True, color2='#94776a')
m.lathe('shield', SH + V(0, -.02, 0), [(.085, 0), (.08, .025), (.045, .055), (.012, .065)], RUST, seg=8, rot=rx(-90), metal=True)
for a in (55, 175, 295):                                                                                            # three painted fangs
    q = ry(a).q; tri = [q @ V(-.045, 0, .115), q @ V(.045, 0, .115), q @ V(0, 0, .215)]
    m.plate('shield', [(p.x, p.z) for p in tri], .022, BONE2, at=SH + V(0, -.030, 0))
m.tube([SH + V(.07, .05, .09), SH + V(.13, -.26, .19)], .011, '#8a6238', 'shield', seg=5)
for r in (0, 90): m.plate('shield', [(-.035, -.05), (.035, -.05), (.035, .035), (0, .0), (-.035, .035)], .008, '#c44f3a', at=SH + V(.127, -.245, .185), rot=rx(-72) * rz(r))
# ---- sword: from the fist forward (-Y), width up and down
G = V(-.35, -.105, .645); Q = rx(-90) * rz(90)
m.tube([G + V(0, .085, 0), G + V(0, -.07, 0)], .018, LEATHER, 'sword', seg=6)
m.ball('sword', G + V(0, .10, 0), .032, RUST, seg=6, rings=4, metal=True)
cube('sword', G + V(0, -.085, 0), (.05, .04, .23), RUST, metal=True)
m.plate('sword', [(-.05, .10), (.05, .10), (.052, .30), (.034, .33), (.054, .36), (.058, .56), (.040, .60), (.062, .63), (.06, .74), (-.02, .88), (-.055, .72), (-.052, .47), (-.036, .44), (-.052, .40)], .04, STEEL, at=G, rot=Q, metal=True)
m.plate('sword', [(-.03, .10), (.035, .10), (.02, .27), (.036, .40), (.0, .50), (-.02, .33)], .052, RUST, at=G, rot=Q)

# ---- effect props
m.lathe('mug', G + V(0, 0, -.07), [(.06, 0), (.066, .03), (.062, .13), (.05, .13)], LEATHER, seg=8)
m.lathe('mug', G + V(0, 0, -.07), [(.069, .025), (.069, .045)], STEEL, seg=8, metal=True)
m.ball('mug', G + V(0, 0, .065), (.058, .058, .03), '#f0d9a0', seg=7, rings=4)
for x, y, z in ((0, -.03, 1.0), (.05, 0, .90), (-.04, .02, .82), (.02, -.05, .70), (-.03, 0, .58)): m.tube([(x, y, z - .035), (x, y, z - .012), (x, y, z + .035)], [.008, .021, .002], '#e8a33a', 'drops', seg=5, glow=1.2)
def crescent(bone, c, a0, a1, r0, r1, color, glow, n=10):
    v = []
    for i in range(n + 1):
        k = i / n; a = math.radians(lerp(a0, a1, k)); w = (r1 - r0) * k ** .7 * (1 if i < n else .5)
        v += [V(c) + V(0, -sin(a), cos(a)) * (r1 - w), V(c) + V(0, -sin(a), cos(a)) * r1]
    f = [[2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(n)]
    m.raw(v, f, bone, color, glow=glow); m.raw([p + V(.004, 0, 0) for p in v], [x[::-1] for x in f], bone, color, glow=glow)
crescent('trail', (-.20, -.15, 1.05), -30, 108, .92, 1.20, '#8fe8b8', .9)
for i in range(9):
    a = i * 2 * pi / 9; r = .34 + .07 * (i % 2); m.ball('dirt', (r * cos(a), r * sin(a), .035), .075 + .025 * (i % 3), '#4a3527', seg=5, rings=3, jitter=.02)
for i in range(8):
    a = i * 2.4; r = .50 - .02 * i; z = .12 + i * .14; b = a - .45
    m.tube([(r * cos(b), r * sin(b), z - .05), (r * cos(b + .22), r * sin(b + .22), z - .02), (r * cos(a), r * sin(a), z)], [.003, .014, .026], SOUL, 'wisps', seg=4, glow=4)

# ======== posing: key poses are dicts laid over IDLE
IDLE = dict(root=(0, 0, 0), hip=(0, 0, -.035), hr=(0, 0, -6), sp=(-5, 0, 2), ch=(-6, 0, 4), he=(19, -4, 4), jaw=8, neck=0,
            rh=(-.43, -.17, .83), ra=(38, 0, 8), lh=(.36, -.25, .93), la=(22, 0, 30), fl=(.03, -.05, 0), fr=(-.03, .04, 0), tl=0, tr=0, scarf=0, rag=0, hat=(0, 0, 0), hup=0)
def E(a): return rz(a[2]) * ry(a[1]) * rx(a[0])
def T(v): return Matrix.Translation(v)
def keys(t, *ks):
    ks = [(a, {**IDLE, **d}) for a, d in ks]; return {n: track(t, *[(a, d[n]) for a, d in ks]) for n in IDLE}
def arm(p, s, at, ang):
    """Wrist goes to `at`, given as if the chest stood in rest; the hand turns with the chest as well."""
    k = 1 if s == 'l' else -1; d = m.deltas(p, 'chest')['chest']; qd = d.to_quaternion()
    m.reach(p, 'arm_' + s, 'fore_' + s, d @ V(at), qd @ V(.75 * k, .7, -.55), last='hand_' + s, last_pose=Pose(qd @ E(ang).q))
def body(K, t=0, legs=True, n=2):
    p = {'root': move(*K['root']), 'hips': E(K['hr']) * move(*K['hip']), 'spine': E(K['sp']), 'chest': E(K['ch']), 'neck': rx(K['neck']), 'head': E(K['he']), 'jaw': rx(-K['jaw']),
         'helmet': E(K['hat']) * move(0, 0, K['hup']), 'scarf1': rx(-K['scarf']) * rz(6 * wave(t, .2, n)), 'scarf2': rx(-K['scarf'] * .6 + 7 * wave(t, .0, n)) * rz(8 * wave(t, .05, n)),
         'rag': rx(K['rag'] + 2 * wave(t, .3, n)), 'ragb': rx(K['rag'] - 4 + 2 * wave(t, .1, n)), 'soul': size(1 + .10 * wave(t, 0, n * 2)) * move(0, 0, .012 * wave(t, .1, n))}
    arm(p, 'l', K['lh'], K['la']); arm(p, 'r', K['rh'], K['ra'])
    if legs:
        for s, k in (('l', 1), ('r', -1)):
            m.reach(p, 'leg_' + s, 'shin_' + s, m.bones['shin_' + s][1] + V(K['f' + s]) + V(K['root']), (.3 * k, -1, 0), last='foot_' + s, last_pose=rz(10 * k) * rx(K['t' + s]))
    return p
def put(p, b, at, q, k=1.0):
    """Draws bone b away from its parent, to a place in the world."""
    if k <= 0: return p
    D = m.deltas(p, b); h = m.bones[b][0]; s = p[b].s if b in p else V(1, 1, 1)
    q = q.q if isinstance(q, Pose) else q; pos = (D[b] @ h).lerp(V(at), k); rot = D[b].to_quaternion().slerp(q, k)
    L = D[m.bones[b][2]].inverted() @ T(pos) @ rot.to_matrix().to_4x4() @ T(-h)
    p[b] = Pose(L.to_quaternion(), L @ h - h, s); return p
def aim(b, d, roll=0):
    h, t, _ = m.bones[b]; d = V(d).normalized(); return Quaternion(d, math.radians(roll)) @ (t - h).rotation_difference(d)
def scatter(base, heap, prog):
    """Every bone in `heap` (bone -> place, turn) goes its own way. prog(b) -> (sideways 0..1, down 0..1, hop, swirl degrees)."""
    D = m.deltas(base); W, p = {}, dict(base)
    for b in m.order:
        h, _, par = m.bones[b]
        if b not in heap: W[b] = (W[par] @ D[par].inverted() @ D[b]) if par else D[b]; continue
        at, q = heap[b]; q = q.q if isinstance(q, Pose) else q; kh, kz, hop, sw = prog(b); a = D[b] @ h; pos = a.lerp(V(at), kh)
        if sw: pos = Quaternion((0, 0, 1), math.radians(sw)) @ pos
        pos.z = lerp(a.z, at[2], kz) + hop; qa = D[b].to_quaternion()
        W[b] = T(pos) @ qa.slerp(q, clamp(kh)).to_matrix().to_4x4() @ T(-h)
        L = W[par].inverted() @ W[b]; p[b] = Pose(L.to_quaternion(), L @ h - h, base[b].s if b in base else None)
    return p

HEAP = {'hips': ((-.22, .10, .13), rx(62) * rz(25)), 'rag': ((-.24, .0, .20), aim('rag', (-.5, -1, -.25))), 'ragb': ((-.24, .24, .07), aim('ragb', (-.8, .5, -.05))), 'spine': ((-.30, -.16, .05), aim('spine', (-.5, -.8, 0))), 'chest': ((.02, -.10, .17), rx(80) * rz(14)), 'neck': ((.26, -.34, .04), aim('neck', (1, .3, 0))),
        'head': ((.0, .02, .29), ry(9) * rx(12)), 'jaw': ((-.03, -.36, .09), rx(14) * rz(-12)),
        'arm_l': ((.36, .10, .05), aim('arm_l', (-.35, -1, .10))), 'fore_l': ((.30, -.38, .05), aim('fore_l', (-1, .25, .06))), 'hand_l': ((.44, -.18, .05), aim('hand_l', (.8, -.5, 0))),
        'arm_r': ((-.12, -.32, .06), aim('arm_r', (-1, .45, .0))), 'fore_r': ((-.05, .34, .05), aim('fore_r', (-1, .3, .05))), 'hand_r': ((-.46, -.22, .05), aim('hand_r', (-.7, -.7, 0))),
        'leg_l': ((.38, .24, .07), aim('leg_l', (-1, .25, .05))), 'shin_l': ((.12, .30, .09), aim('shin_l', (.9, .5, 0))), 'foot_l': ((.24, -.12, .09), rz(28)),
        'leg_r': ((-.38, -.08, .10), aim('leg_r', (.9, -.75, .1))), 'shin_r': ((-.42, .32, .05), aim('shin_r', (.35, -1, .03))), 'foot_r': ((-.22, -.24, .09), rz(-30)),
        'shield': ((.44, .16, .10), rz(20) * ry(-12) * rx(84)), 'sword': ((-.46, .22, .13), rz(50) * rx(-3) * ry(80)),
        'scarf1': ((.10, .15, .22), aim('scarf1', (.6, .8, -.25))), 'soul': ((0, 0, .86), Quaternion())}
GRAVE = {**HEAP, 'head': ((.13, -.36, .02), rz(12) * ry(16) * rx(34)), 'jaw': ((-.16, -.50, .09), rx(14) * rz(-35)), 'arm_r': ((-.10, -.30, .20), aim('arm_r', (-1, .2, -.38))),
         'sword': ((-.02, .16, .77), rz(8) * ry(5) * rx(-90)), 'helmet': ((-.02, .165, .80), rx(-14) * ry(9)), 'chest': ((.06, -.06, .17), rx(80) * rz(14))}
ORDER = ['foot_r', 'foot_l', 'shin_r', 'shin_l', 'leg_l', 'leg_r', 'hips', 'rag', 'ragb', 'spine', 'chest', 'scarf1', 'soul', 'arm_l', 'arm_r', 'fore_r', 'fore_l', 'hand_l', 'hand_r', 'shield', 'sword', 'neck', 'head', 'jaw', 'helmet']
def drop(s, z0, z1, hop=.05):
    """Free fall for s seconds from z0 to z1, then one small hop."""
    d = math.sqrt(max(z0 - z1, .02) / 5.5); k = clamp(s / d); u = (s - d) / .22
    return k, k * k, hop * 4 * u * (1 - u) if 0 < u < 1 else 0

# ======== clips
def blink(t, *at): return size(1, 1, 1 - .92 * max(bump(t, a - .025, a, a + .025) for a in at))
def idle(t):
    b = wave(t); look = track(t, (0, 0), (.3, 0), (.4, 1), (.62, 1), (.72, 0), (1, 0))
    K = {**IDLE, 'hip': (.012 * wave(t, .2), 0, -.04 + .008 * b), 'ch': (-6 + 2 * b, 0, 4), 'he': (19 - 2 * b, -4 + 14 * look, 4 + 22 * look), 'jaw': 7 + 5 * wave(t, .3) + 14 * bump(t, .62, .70, .78),
         'rh': (-.43, -.17, .83 + .012 * wave(t, .1)), 'ra': (38 + 5 * wave(t, .1), 0, 8), 'lh': (.36, -.25, .93 + .01 * wave(t, .2)), 'hat': (0, 5 * look, 0), 'scarf': 4}
    return merge(body(K, t, n=1), {'eyes': blink(t, .18, .66)})
def gait(t, run):
    a = 1.5 if run else 1; w = wave(t, .25); st = abs(wave(t, .12)); lean = 15 if run else 5
    K = {**IDLE, 'hip': (.022 * wave(t, .5) / a, 0, (-.085 if run else -.055) + .024 * a * wave(t, .12, 2)), 'hr': (-lean, 4 * wave(t, .5), 9 * a * -w), 'sp': (-3, 0, 5 * w), 'ch': (-4, 0, 10 * a * w), 'he': (lean + 13 + 5 * wave(t, .3, 2), 5 * wave(t, .1), -6 * w),
         'jaw': 10 + 9 * wave(t, .45, 2), 'rh': (-.44, -.10 + .13 * a * w, .84 + .03 * wave(t, .2, 2)) if not run else (-.45, .10 + .10 * w, .98), 'ra': (45 + 12 * w, 0, 5) if not run else (78 + 10 * wave(t, .3, 2), 0, 0),
         'lh': (.34, -.27 - .06 * w, .95) if not run else (.24, -.36, 1.03 + .02 * wave(t, .3, 2)), 'la': (18 + 4 * wave(t, .2, 2), 0, 28) if not run else (24, 0, 14), 'scarf': 14 + 6 * wave(t, 0, 2) if not run else 58 + 9 * wave(t, 0, 2), 'rag': 9 * wave(t, .35, 2) - (4 if not run else 18), 'hup': .014 * a * (1 + wave(t, .4, 2)) , 'hat': (3 * a * wave(t, .5, 2), 0, 0)}
    return m.step(body(K, t, legs=False), t, LEGS, *((.62, .15, .4) if run else (.46, .10, .6)))
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.25, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.25, -1, 0))]
def chop(t):
    down = dict(hip=(0, -.17, -.11), hr=(-12, 0, 12), sp=(-10, 0, 8), ch=(-14, 0, 16), he=(24, 0, -14), jaw=24, rh=(-.16, -.42, 1.00), ra=(2, 0, -4), lh=(.42, -.02, .92), la=(10, 0, 62), fr=(-.03, -.30, 0), fl=(.04, .02, 0), scarf=34, rag=16)
    K = keys(t, (0, {}), (.13, dict(hip=(0, .03, -.09), ch=(-10, 0, -8), rh=(-.45, -.02, .92), ra=(70, 0, 0), jaw=2)),
             (.32, dict(hip=(0, .08, -.02), hr=(8, 0, -16), sp=(6, 0, -8), ch=(12, 0, -14), he=(-6, 0, 24), jaw=30, rh=(-.30, .06, 1.53), ra=(158, 0, 0), lh=(.26, -.42, 1.06), la=(12, 0, 12), fr=(-.03, -.02, .10), tr=-10, scarf=-6, rag=-10, hat=(6, 0, 0))),
             (.43, {**down, 'rh': (-.22, -.44, 1.14), 'ra': (22, 0, 0)}), (.50, down), (.57, {**down, 'hip': (0, -.17, -.125), 'ra': (-3, 0, -6), 'scarf': 50, 'hat': (-14, 0, 0)}), (.68, {**down, 'scarf': 12, 'hat': (-10, 0, 0)}),
             (.84, dict(hip=(0, -.04, -.05), rh=(-.42, -.22, .80), ra=(20, 0, 4), fr=(-.03, -.10, .06))), (.93, dict(hat=(3, 0, 0), jaw=14)), (1, {}))
    p = body(K, t)
    if .365 < t < .58: p['trail'] = rx(track(t, (.36, 70), (.41, 6), (.50, -30))) * size(1 - ramp(t, .47, .58))
    return p
PLANTED = (-.47, -.24, .77)
def skull(t):
    grope = 1 if .5 < t < .74 else 0
    K = keys(t, (0, {}), (.12, dict(hip=(0, -.05, -.12), ch=(-14, 0, 6), sp=(-8, 0, 0), rh=(-.45, -.24, 1.02), ra=(-66, 0, 0), he=(4, 0, -10))),
             (.21, dict(rh=(-.21, -.01, 1.47), ra=(60, 0, -20), lh=(.40, -.16, .92), la=(10, 0, 48), he=(0, 8, 0), jaw=16)),
             (.32, dict(hip=(0, .09, -.10), hr=(6, 0, -20), sp=(4, 0, -12), ch=(8, 0, -22), rh=(-.50, .20, 1.30), ra=(95, 0, 0), lh=(.24, -.42, 1.10), la=(8, 0, 10), fl=(.03, -.20, .12), tl=14, jaw=34, scarf=-4)),
             (.41, dict(hip=(0, -.12, -.09), hr=(-10, 0, 16), sp=(-8, 0, 10), ch=(-12, 0, 22), rh=(-.20, -.43, 1.32), ra=(40, 0, 0), lh=(.44, .02, .95), la=(8, 0, 66), fl=(.03, -.26, 0), jaw=34, scarf=40, rag=14)),
             (.49, dict(hip=(0, -.12, -.12), hr=(-14, 0, 22), sp=(-10, 0, 12), ch=(-16, 0, 26), rh=(.02, -.38, .90), ra=(-20, 0, 0), lh=(.46, .05, .95), la=(8, 0, 70), fl=(.03, -.26, 0), scarf=20)),
             (.58, dict(ch=(-4, 0, -16), rh=(-.34, -.36, 1.12), ra=(10, 0, 0), lh=(.36, -.32, 1.04), la=(20, 0, 40), neck=-14)), (.65, dict(ch=(-4, 0, 18), rh=(-.30, -.38, 1.22), ra=(20, 0, 0), lh=(.40, -.28, 1.0), la=(20, 0, 46), neck=10)),
             (.74, dict(ch=(-2, 0, 0), rh=(-.24, -.32, 1.36), ra=(60, 0, 0), lh=(.40, -.22, 1.0), la=(20, 0, 50))),
             (.80, dict(hip=(0, .08, -.08), hr=(9, 0, 0), ch=(8, 0, 0), rh=(-.22, -.02, 1.54), ra=(70, 0, -30), lh=(.42, -.12, .95), la=(14, 0, 56), scarf=-8, he=(0, 0, 0), jaw=30)),
             (.86, dict(hip=(0, 0, -.09), rh=(-.20, -.02, 1.50), ra=(70, 0, -30), he=(4, 0, 0), jaw=0)), (.93, dict(hip=(0, -.04, -.10), ch=(-12, 0, 4), rh=(-.46, -.22, .88), ra=(-70, 0, 0), jaw=4)), (1, {}))
    p = body(K, t); p = put(p, 'sword', PLANTED, rx(-90), min(ramp(t, .08, .13), 1 - ramp(t, .92, .97)))
    if .19 < t < .42:
        w = m.point(p, 'hand_r', m.bones['hand_r'][0]); off = track(t, (.21, (.20, .0, -.20)), (.32, (.02, -.01, .05)), (.41, (.02, -.12, .01)))
        put(p, 'head', w + V(off), rx(track(t, (.2, 5), (.32, 22), (.41, -8))) * rz(-10), ramp(t, .19, .23))
    elif t < .72 and t >= .42: p['head'] = size(.001)
    elif .72 <= t < .82:
        k = clamp((t - .72) / .075); put(p, 'head', V(0, -1.15, 1.42).lerp(m.point(p, 'head', m.bones['head'][0]), k), rx(-360 * (1 - k)), 1 - ramp(t, .79, .82)); p['head'] = p['head'] * size(ramp(t, .71, .74))
    elif t < .93: p['head'] = p['head'] * rz(360 * (1 - ramp(t, .82, .91)))                      # screws itself on again
    return p
def special(t):
    s = t * 2.6; up0 = 1.35                                      # seconds; from up0 the soul pulls everything back
    K = keys(t, (0, {}), (.05, dict(hip=(0, 0, -.01), he=(18, 0, 0), jaw=26, hup=.03)), (.10, dict(jaw=20)), (.7, dict(jaw=4)), (.86, dict(hip=(0, 0, .02), ch=(6, 0, 0), sp=(3, 0, 0), he=(14, 0, 0), jaw=20, hup=.05, rh=(-.50, -.10, 1.0), lh=(.46, -.2, 1.02))), (.93, dict(hip=(0, 0, -.075), jaw=0)), (1, {}))
    base = body(K, t); D = m.deltas(base)
    def prog(b):
        i = ORDER.index(b); h = D[b] @ m.bones[b][0]; t0 = up0 + i * .030; back = ramp(s, t0, t0 + .34)
        if b == 'soul': k = ramp(s, .1, .5) * (1 - ramp(s, 1.55, 1.9)); return k, k, .04 * wave(s, 0, 2) * k, 0
        kh, kz, hop = drop(s - .12 - .008 * i, h.z, HEAP[b][0][2]); j = 1 - back
        return kh * j, kz * j, hop + (.10 * sin(pi * back)), 110 * sin(pi * back) * (1 if i % 2 else .7)
    p = scatter(base, HEAP, prog); g = bump(s, .5, 1.4, 2.2)
    if .7 < s < 1.7: p['head'] = p['head'] * rz(38 * sin((s - .7) * 2 * pi / .8) * bump(s, .7, 1.1, 1.6))
    p['eyes'] = blink(t, .30, .42); p['soul'] = p['soul'] * size(1 + 1.1 * g)
    if .55 < s < 2.3: p['wisps'] = rz(-420 * (s - .5)) * size(max(.001, 1.05 * bump(s, .6, 1.5, 2.3)))
    if .35 < s < 1.0: p['dirt'] = size(.95 * bump(s, .35, .6, 1.0) + .001)
    return p
def hit(t):
    k = bump(t, 0, .22, 1); j = wave(t, 0, 5) * (1 - t) * ramp(t, 0, .1)
    K = keys(t, (0, {}), (.22, dict(hip=(0, .09, -.07), hr=(10, 0, 14), sp=(12, 0, 8), ch=(14, 6, 16), he=(22, 16, 18), jaw=42, rh=(-.52, -.05, 1.02), ra=(65, 0, -25), lh=(.50, -.12, 1.05), la=(35, 0, 50), scarf=-10, rag=22, hup=.10, hat=(10, 14, 0))), (.5, dict(hip=(0, .03, -.08), ch=(-12, 0, 0), he=(0, -8, 0), jaw=4, hat=(-8, 0, 0))), (1, {}))
    p = body(K, t); return merge(p, {'chest': rz(7 * j), 'head': rz(-12 * j), 'hips': ry(4 * j), 'eyes': size(1, 1, 1 - .6 * k)})
def death(t):
    s = t * 2.2
    K = keys(min(t, .26), (0, {}), (.10, dict(hip=(0, .06, -.05), hr=(6, 0, 10), ch=(12, 0, 12), he=(16, 12, 0), jaw=40, rh=(-.5, -.08, 1.0), ra=(60, 0, 0), lh=(.5, -.12, 1.0))), (.26, dict(hip=(.02, .0, -.07), ch=(-12, 6, -6), sp=(-8, 0, 0), he=(-10, -14, 0), jaw=14, rh=(-.43, -.12, .80), ra=(-10, 0, 0), lh=(.40, -.12, .80), la=(-6, 0, 40))))
    base = body(K, 0); base['soul'] = Pose(); D = m.deltas(base)
    def prog(b):
        i = ORDER.index(b); h = D[b] @ m.bones[b][0]
        if b == 'soul': k = ramp(s, .5, 1.3); return 0, -k * 4.2, 0, 0
        if b == 'helmet': u = clamp((s - .62) / .75); return smooth(u), u, .75 * 4 * u * (1 - u), 0
        if b == 'sword': u = clamp((s - .52) / .48); return smooth(u), u, .45 * 4 * u * (1 - u), 0
        kh, kz, hop = drop(s - .55 - .010 * i, h.z, GRAVE[b][0][2], .07 if b == 'head' else .045); return kh, kz, hop, 0
    p = scatter(base, GRAVE, prog); f = 1 - ramp(s, .3, .75)
    p['eyes'] = size(max(.001, f * (.75 + .25 * wave(s, 0, 7)))); p['soul'] = p['soul'] * size(max(.001, 1 + .5 * bump(s, 0, .3, .7) - ramp(s, .75, 1.3)))
    p['helmet'] = p['helmet'] * ry(12 * sin((s - 1.37) * 22) * math.exp(-(s - 1.37) * 7) if s > 1.37 else 300 * (1 - clamp((s - .62) / .75)) * (s > .62) * 1.2)
    if .8 < s < 1.7: p['dirt'] = size(.95 * bump(s, .8, 1.1, 1.7) + .001)
    return p
def sleep(t):
    b = wave(t); K = {**IDLE, 'hip': (0, 0, 0), 'hr': (0, 0, 0), 'sp': (0, 0, 0), 'ch': (-3 + 1.5 * b, 0, 0), 'he': (-4 + 2 * b, 10, 14), 'jaw': 20 + 16 * wave(t, -.1), 'rh': (-.07, -.24, 1.06), 'ra': (-86, 0, 0), 'lh': (.08, -.22, 1.00), 'la': (-60, 0, -30), 'scarf': -22, 'hat': (-19, 0, 0), 'rag': -3}
    p = body(K, 0, legs=False); p['root'] = rx(90) * move(0, -.80, .235); p['soul'] = size(.72 + .14 * b); p['eyes'] = size(1, 1, .10)
    p['leg_l'] = ry(-5); p['leg_r'] = ry(5) * rx(4); p['foot_l'] = rz(24); p['foot_r'] = rz(-30); p['ragb'] = rx(6)
    return put(p, 'shield', (.62, -.05, .06), rz(35) * rx(90))
def eat(t):
    d = track(t, (0, 0), (.22, 1), (.52, 1), (.68, 0), (1, 0)); q = track(t, (0, 0), (.56, 0), (.70, 1), (.86, 1), (1, 0)); g = wave(t, 0, 6) * bump(t, .2, .35, .55)
    K = {**IDLE, 'sp': (-5 + 9 * d, 0, 0), 'ch': (-6 + 11 * d - 5 * q, 0, 4), 'he': (8 + 20 * d - 36 * q, 0 + 14 * q, 4), 'jaw': 6 + 26 * d + 7 * g, 'rh': (lerp(-.38, -.05, d), lerp(-.28, -.285, d), lerp(.92, 1.345, d)), 'ra': (58 * d, 0, 8 * d), 'lh': (.46, -.08, .88), 'la': (12, 0, 62), 'scarf': 4 - 6 * d}
    p = body(K, t, n=1); put(p, 'sword', (-.66, .02, .77), rz(-35) * rx(-90)); p['mug'] = size(1.35)
    f = clamp((t - .30) / .42)
    if 0 < f < 1: p['drops'] = move(-.02, -.06, .16 - .42 * f * f) * size(ramp(f, 0, .2) * (1 - ramp(f, .75, 1)) * 1.7 + .001)
    p['eyes'] = blink(t, .72, .80); return p
def work(t):
    """Drill: shield bash, then a flat cut."""
    bash = dict(hip=(0, -.12, -.09), hr=(-8, 0, -26), sp=(-6, 0, -8), ch=(-6, 0, -16), he=(14, 0, 36), lh=(.16, -.46, 1.10), la=(8, 0, 22), rh=(-.50, .02, .95), ra=(60, 0, -30), fl=(.03, -.24, 0), jaw=22, scarf=26)
    cut = dict(hip=(0, -.10, -.10), hr=(-8, 0, 24), sp=(-6, 0, 8), ch=(-8, 0, 22), he=(14, 0, -30), rh=(-.08, -.44, 1.04), ra=(18, 0, 50), lh=(.44, .02, .98), la=(14, 0, 70), fl=(.03, -.24, 0), jaw=26, scarf=30)
    K = keys(t, (0, {}), (.14, dict(hip=(0, .06, -.06), ch=(2, 0, 14), hr=(4, 0, 10), lh=(.36, -.10, 1.0), fl=(.03, -.10, .09))), (.27, bash), (.38, {**bash, 'scarf': 8}), (.52, dict(hip=(0, -.02, -.07), hr=(2, 0, -24), ch=(2, 0, -26), he=(6, 0, 42), rh=(-.56, .10, 1.10), ra=(20, 0, -78), lh=(.26, -.38, 1.06), la=(12, 0, 20), fl=(.03, -.24, 0))), (.66, cut), (.76, {**cut, 'ra': (13, 0, 66), 'scarf': 8}), (.9, dict(fl=(.03, -.12, .07))), (1, {}))
    return body(K, t)
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    K = {**IDLE, 'hip': (0, 0, -.02), 'hr': (10 * k, 0, 10 * s), 'sp': (4 * k, 0, 0), 'ch': (6, 0, 6 * s), 'he': (0, 0, 0), 'jaw': 24 + 12 * wave(t, .2, 4), 'rh': (-.56, -.10 + .14 * k, 1.22 + .10 * wave(t, .2, 2)), 'ra': (50 + 28 * k, 0, -18), 'lh': (.54, -.14 - .12 * k, 1.18 - .10 * wave(t, .1, 2)), 'la': (30 - 14 * k, 0, 48), 'scarf': 6, 'rag': 12 * k, 'hat': (0, 0, 0), 'hup': .02}
    p = body(K, t, legs=False); q = ry(9 * s) * rx(6 * wave(t, .25)); c = V(0, 0, 1.65)
    p['root'] = Pose(q.q, c - q.q @ c + V(0, 0, .42)); p['chest'] = p['chest'] * move(0, 0, -.025); p['spine'] = p['spine'] * move(0, 0, -.02); p['neck'] = move(0, 0, -.015)     # it stretches at the joints
    for x, y in (('l', 1), ('r', -1)): u = wave(t, .0 if y > 0 else .5, 2); p['leg_' + x] = rx(22 + 40 * u) * ry(-7 * y); p['shin_' + x] = rx(-38 + 30 * wave(t, .0 if y > 0 else .5, 2)); p['foot_' + x] = rx(-22 + 14 * u)
    p['eyes'] = size(1.18); return p
def cheer(t):
    """Two hops; the skull jumps off, turns once in the air and lands again."""
    a = abs(wave(t)); g = .5 - .5 * cos(4 * pi * t); u = clamp((t - .08) / .34) if t < .5 else clamp((t - .58) / .34); left = 1 if t < .5 else -1; f = 4 * u * (1 - u)
    air = .15 * f; kick = f * .16
    K = {**IDLE, 'hip': (.02 * left * f, 0, -.10 + .10 * smooth(f * 1.6) + air), 'hr': (0, 8 * left * f, 0), 'ch': (4, -10 * left * f, 0), 'he': (6, 0, 0), 'jaw': 10 + 28 * f, 'rh': (-.44, -.10, 1.34 + .12 * f), 'ra': (92 + 10 * wave(t, .1, 2), 0, -22), 'lh': (.44, -.16, 1.24 + .14 * f), 'la': (32, 0, 34), 'fl': (.03 + kick * (left < 0), -.05 - .10 * f * (left > 0), air * (1.0 if left > 0 else 1.5)), 'fr': (-.03 - kick * (left > 0), .04 - .1 * f * (left < 0), air * (1.0 if left < 0 else 1.5)), 'scarf': 10 + 40 * f, 'rag': 14 * f, 'hup': .07 * f}
    p = body(K, t); p['head'] = p['head'] * rz(360 * smooth(u) * left) * move(0, 0, .26 * f); p['neck'] = move(0, 0, 0); p['soul'] = p['soul'] * size(1 + .4 * f); return p
def spawn(t):
    z = track(t, (0, -2.62), (.13, -1.62), (.20, -1.72), (.32, -1.66), (.40, -1.72), (.58, .10), (.66, 0), (1, 0)); wv = wave(t, 0, 9) * bump(t, .12, .25, .40)
    up = dict(rh=(-.32, -.06, 1.58), ra=(92, 0, 0), lh=(.34, -.10, .80), la=(10, 0, 70), he=(-12, 0, 0), sp=(0, 0, 0), ch=(0, 0, 0), hr=(0, 0, 0), jaw=2)
    K = keys(t, (0, up), (.45, up), (.58, {**up, 'jaw': 30, 'he': (10, 0, 0), 'lh': (.48, -.18, 1.1), 'scarf': -20, 'hup': .10, 'fl': (.05, -.05, 0)}), (.68, dict(hip=(0, 0, -.15), ch=(-16, 0, 0), he=(-6, 0, 0), rh=(-.46, -.18, .92), jaw=0, scarf=20)), (.80, dict(ch=(0, 0, 0), jaw=22)), (1, {}))
    K['root'] = (0, 0, z); K['ra'] = (K['ra'][0], 24 * wv, K['ra'][2]); sh = wave(t, 0, 11) * bump(t, .68, .78, .95)
    p = merge(body(K, t), {'head': rz(24 * sh), 'chest': rz(-7 * sh), 'helmet': rz(-14 * sh)})
    p['dirt'] = move(0, 0, -z) * size(max(.001, .55 * ramp(t, 0, .1) * (1 - ramp(t, .38, .5)) + 1.15 * bump(t, .36, .55, 1.0))); return p

m.clip('idle', 3.0, idle)
m.clip('walk', .95, lambda t: gait(t, False), speed=.46 / (.6 * .95))
m.clip('run', .52, lambda t: gait(t, True), speed=.62 / (.4 * .52))
m.clip('attack_a', 1.1, chop); m.clip('attack_b', 2.0, skull); m.clip('special', 2.6, special)
m.clip('hit', .5, hit); m.clip('death', 2.2, death); m.clip('sleep', 3.2, sleep); m.clip('eat', 2.6, eat)
m.clip('work', 1.8, work); m.clip('carried', 1.3, carried); m.clip('cheer', 1.3, cheer); m.clip('spawn', 2.1, spawn)
m.attack('attack_a', 'Rusty chop', 'melee', .47, 1.4, '#c8ffd9')
m.attack('attack_b', 'Skull throw', 'projectile', .82, 7, '#efe4c4', bone='hand_r', at=(-.33, -.19, .86), about='Throws its own skull with the pot on; the skull flies back and arrives at the neck 1.6 s into the clip.')
m.attack('special', 'Fall to pieces', 'self', .45, 0, SOUL, effect='shield', about='Drops into a heap from .45 to 1.5 s; blows pass through it. Then the soul light pulls the bones together again.')
m.done()
