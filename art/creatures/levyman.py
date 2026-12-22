"""Levyman: the cheap crowd of the heroes' side. A nervous villager in a kettle hat two sizes too big, with a spear, a shield
made of cellar planks, one boot, one clog, and his wife's frying pan on the back in place of armour."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

SKINC, HAIR, CREAM, GOLD, BLUE, RED = '#e2a579', '#b4501f', '#ecdcb8', '#f0b52e', '#2f6fc4', '#cf3b30'
STEEL, DARK, LEATHER, WOOD, WOOD2, TROUS, WHITE = '#b9c4d0', '#3b3f4c', '#6b4427', '#b07a42', '#8d5c30', '#5f6b4a', '#f7f4ea'
m = Model('levyman', 'Levyman', height=1.6, side='heroes', about='A villager with a spear. Many of them are a problem; one of them runs away.')

# ---- bones
BIG = 1.13                                     # the head and hat are made larger around the neck
def H(x, y, z): return (BIG * x, -.02 + BIG * (y + .02), 1.10 + BIG * (z - 1.10))
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .60), (0, .02, .76), 'root')
m.bone('chest', (0, .02, .78), (0, 0, 1.06), 'hips')
m.bone('head', (0, -.02, 1.10), (0, -.03, 1.40), 'chest')
m.bone('hat', H(0, .04, 1.40), H(0, .06, 1.62), 'head')
m.bone('eyes', H(0, -.17, 1.285), H(0, -.25, 1.285), 'head')
m.bone('mouth', H(0, -.19, 1.150), H(0, -.19, 1.20), 'head')
m.bones_lr('brow', H(.075, -.205, 1.378), H(.075, -.205, 1.42), 'head')
m.bone('scarf1', (.05, .15, 1.06), (.07, .24, .92), 'chest')
m.bone('scarf2', (.07, .24, .92), (.08, .27, .74), 'scarf1')
m.bone('pan', (-.02, .20, .98), (-.02, .22, .70), 'chest')
m.bone('bag', (.20, .04, .74), (.23, .05, .56), 'hips')
m.bones_lr('arm', (.18, .02, 1.02), (.30, .05, .84), 'chest')
m.bones_lr('fore', (.30, .05, .84), (.31, -.13, .72), 'arm')
m.bones_lr('hand', (.31, -.13, .72), (.31, -.13, .82), 'fore')
m.bone('spear', (-.31, -.13, .72), (-.31, -.13, 1.0), 'hand_r')
m.bone('ribbon', (-.31, -.13, 1.46), (-.31, .02, 1.40), 'spear')
m.bone('shield', (.31, -.13, .72), (.31, -.13, .95), 'hand_l')
m.bones_lr('leg', (.10, .02, .58), (.115, -.03, .33), 'hips')
m.bones_lr('shin', (.115, -.03, .33), (.115, .03, .08), 'leg')
m.bones_lr('foot', (.115, .03, .08), (.115, -.12, .04), 'shin')
m.bone('streak', (-.31, -.13, 1.2), (-.31, -.13, 1.6), 'spear', hidden=True)
m.bone('bonk', (.31, -.30, .76), (.31, -.40, .76), 'shield', hidden=True)
m.bone('shout1', (0, -.22, 1.16), (0, -.4, 1.2), 'head', hidden=True)
m.bone('shout2', (0, -.22, 1.16), (0, -.4, 1.2), 'head', hidden=True)
m.bone('bread', (-.31, -.13, .72), (-.31, -.2, .72), 'hand_r', hidden=True)
m.bone('sweat', (0, 0, 1.42), (0, 0, 1.6), 'head', hidden=True)

# ---- cloth: rings of (centre x, y, z, side radius, depth radius), hem follows the legs
def loft(rings, color, weight, seg=12, cap=True, **kw):
    v = [(x + a * cos(2 * pi * j / seg), y + b * sin(2 * pi * j / seg), z) for x, y, z, a, b in rings for j in range(seg)]
    f = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(rings) - 1) for j in range(seg)]
    if cap: v += [(rings[0][0], rings[0][1], rings[0][2] + .04), rings[-1][:3]]; n = len(rings) * seg; f += [[n, (j + 1) % seg, j] for j in range(seg)] + [[n + 1, n - seg + j, n - seg + (j + 1) % seg] for j in range(seg)]
    m.raw(v, f, [weight(*p) for p in v], color, **kw)
def coat(x, y, z):
    if z > .70: k = smooth((z - .70) / .16); return {'chest': k, 'hips': 1 - k}
    d = .72 * smooth((.68 - z) / .24); l = smooth(x / .20 + .5); return {'hips': 1 - d, 'leg_l': d * l, 'leg_r': d * (1 - l)}
loft([(0, .02, .42, .235, .195), (0, .02, .55, .205, .170), (0, .02, .68, .165, .135)], BLUE, coat)
loft([(0, .02, .66, .172, .142), (0, .015, .76, .185, .155), (0, .01, .92, .195, .160), (0, .015, 1.03, .165, .13), (0, .01, 1.10, .08, .075)], GOLD, coat)
for x in (-.115, .0, .115):                                                                                        # quilting seams, front
    m.tube([(x, -.105 + abs(x) * .28, .70), (x * 1.06, -.150 + abs(x) * .30, .84), (x * .95, -.130 + abs(x) * .28, 1.0)], .011, '#a8701a', ['hips', 'chest', 'chest'], seg=4)
m.box('chest', (-.075, -.150, .90), (.10, .03, .10), RED, rot=rz(-14) * ry(9))                                                # patch
loft([(0, .02, .645, .19, .16), (0, .02, .70, .188, .158)], LEATHER, lambda *p: {'hips': 1.0}); m.box('hips', (.0, -.145, .672), (.075, .035, .075), '#e0b040', metal=True)
m.tube([(-.16, .02, 1.05), (-.06, -.165, .95), (.09, -.170, .80), (.19, -.02, .70)], [.02] * 4, LEATHER, ['chest', 'chest', 'hips'], seg=4)
# bag with a loaf and a carrot
m.box('bag', (.225, .06, .62), (.11, .19, .17), '#8a6a3c', taper=.8); m.box('bag', (.268, .06, .665), (.04, .17, .08), LEATHER)
m.tube([(.21, .10, .66), (.22, .13, .80), (.23, .15, .90)], [.035, .04, .025], '#d99a4a', 'bag', seg=6); m.spike('bag', (.225, .0, .76), (.21, .02, .62), .028, '#f07a28', seg=5)
for i in range(3): m.spike('bag', (.225, 0, .75), (.225 + .03 * (i - 1), -.02 - .01 * i, .86), .012, '#5fa03c', seg=3)
# frying pan on the back
m.lathe('pan', (-.02, .215, .84), [(.13, -.02), (.155, .02), (.14, .025), (.12, -.005)], DARK, seg=11, rot=rx(-90) * rz(0), metal=True)
m.tube([(-.05, .225, .97), (-.11, .225, 1.12), (-.15, .22, 1.24)], [.018, .016, .022], DARK, 'pan', seg=5, metal=True)
# scarf
loft([(0, 0, 1.005, .140, .125), (0, -.005, 1.05, .155, .138), (0, -.0, 1.105, .105, .095)], RED, lambda *p: {'chest': 1.0}, seg=10)
m.tube([(.05, .12, 1.08), (.06, .20, 1.0), (.07, .25, .90), (.08, .275, .74)], [(.04, .03), (.055, .02), (.06, .018), (.07, .012)], RED, ['scarf1', 'scarf2'], seg=6)
# ---- head
N0 = len(m.v)
m.tube([(0, .01, 1.05), (0, -.01, 1.16)], .062, SKINC, 'head', seg=7)
m.ball('head', (0, -.02, 1.29), (.160, .165, .185), SKINC, seg=11, rings=8)
m.ball('head', (0, -.085, 1.155), (.085, .085, .055), SKINC, seg=8, rings=5)                                                 # chin
m.ball('head', (.175, .0, 1.265), (.035, .05, .070), '#e8967a', seg=7, rings=5, rot=ry(16), mirror=True)                                 # ears stick out
m.tube([(0, -.17, 1.265), (0, -.235, 1.235), (0, -.245, 1.205)], [.032, .046, .030], '#e2684f', 'head', seg=7)                                 # red nose
m.ball('head', (.074, -.160, 1.300), (.058, .045, .066), WHITE, seg=9, rings=6, mirror=True)                                                # big worried eyes
m.ball('eyes', (.070, -.203, 1.297), (.021, .014, .025), '#1d1a26', seg=6, rings=4, mirror=True)
m.box('brow_l', (.075, -.205, 1.378), (.095, .035, .028), HAIR, rot=ry(20), mirror=True)
m.ball('mouth', (0, -.160, 1.150), (.055, .022, .026), '#4a1a20', seg=8, rings=5); m.box('mouth', (0, -.180, 1.163), (.048, .014, .022), WHITE)
for x, z, l in ((.115, 1.21, .10), (.155, 1.26, .09)): m.spike('head', (x, -.09, z + .06), (x * 1.18, -.10, z - .04), .035, HAIR, seg=5, mirror=True)
for i in range(7):
    a = math.radians(15 + 25 * i); c, s = cos(a), sin(a); m.spike('head', (.135 * c, -.02 + .135 * s, 1.34), (.215 * c, .01 + .20 * s, 1.17 - .02 * (i % 2)), .062, HAIR, seg=5)
# kettle hat, too large and dented, with a goose feather
HR = ry(8) * rx(19)
m.lathe('hat', (0, .045, 1.40), [(.10, .02), (.305, -.04), (.315, -.025), (.205, .045), (.195, .12), (.135, .19), (.05, .22)], STEEL, seg=14, rot=HR, metal=True)
m.lathe('hat', (0, .045, 1.40), [(.205, .035), (.213, .05), (.208, .085), (.19, .09)], BLUE, seg=14, rot=HR)
m.spike('hat', (.03, .11, 1.595), (.04, .14, 1.665), .025, '#e0b040', seg=6, metal=True)
m.plate('hat', [(0, 0), (.05, .05), (.085, .16), (.07, .30), (.0, .40), (-.02, .26), (-.03, .10)], .035, GOLD, at=(.175, .10, 1.41), rot=rz(40) * ry(26) * rx(8), color2=WHITE)
for i in range(N0, len(m.v)): m.v[i] = Vector(H(*m.v[i]))
# ---- arms
m.tube([(.14, .02, 1.03), (.21, .03, .98), (.30, .05, .84), (.31, -.03, .785), (.31, -.10, .74)], [.075, .085, .068, .062, .055], CREAM, ['arm_l', 'fore_l'], seg=8, mirror=True)
m.tube([(.155, .02, 1.055), (.21, .03, 1.01), (.262, .04, .91)], [.075, .10, .095], GOLD, 'arm_l', seg=8, mirror=True)
m.ball('hand_l', (.31, -.13, .72), (.058, .062, .058), SKINC, seg=7, rings=5, mirror=True)
m.tube([(.31, -.045, .765), (.31, -.085, .74)], [.066, .066], RED, 'fore_l', seg=7); m.tube([(-.31, -.045, .765), (-.31, -.085, .74)], [.066, .066], LEATHER, 'fore_r', seg=7)
# ---- legs: patched trousers, a boot and a clog
m.tube([(.10, .02, .62), (.11, .0, .46), (.115, -.03, .33), (.115, .0, .20), (.115, .03, .10)], [.088, .085, .070, .066, .055], TROUS, ['leg_l', 'shin_l'], seg=8, mirror=True)
m.box('shin_l', (.115, -.098, .335), (.085, .03, .085), BLUE, rot=ry(12))
m.tube([(-.115, .03, .07), (-.115, .015, .17), (-.115, .0, .25)], [.066, .072, .084], LEATHER, 'shin_r', seg=8); m.ball('foot_r', (-.12, -.055, .055), (.070, .125, .055), LEATHER, seg=8, rings=5)
m.ball('foot_l', (.12, -.055, .055), (.075, .135, .055), GOLD, seg=8, rings=5); m.spike('foot_l', (.12, -.15, .065), (.12, -.235, .125), .045, GOLD, seg=6)
m.tube([(.115, .03, .09), (.115, .02, .15)], [.062, .062], WHITE, 'shin_l', seg=7)
# ---- spear: a crooked pole with a very big head, tied on with cord
X, Y = -.31, -.13
m.tube([(X, Y, .015), (X + .012, Y, .5), (X - .004, Y, .95), (X + .008, Y, 1.46)], [.020, .024, .022, .020], WOOD2, 'spear', seg=6)
m.tube([(X + .006, Y, 1.38), (X + .008, Y, 1.50)], [.036, .034], CREAM, 'spear', seg=6)
m.plate('spear', [(-.022, 0), (.022, 0), (.085, .10), (.060, .20), (0, .36), (-.060, .20), (-.085, .10)], .055, STEEL, at=(X + .008, Y, 1.49), metal=True)
m.plate('ribbon', [(0, 0), (.13, -.07), (.30, -.05), (.24, -.11), (.31, -.18), (.12, -.17), (0, -.07)], .02, RED, at=(X, Y + .02, 1.47), rot=rz(90))
# ---- shield: cellar planks, painted, one bitten off
C = Vector((.31, -.215, .76)); R = .27
for i, col in enumerate((GOLD, BLUE, GOLD, BLUE, GOLD)):
    x0, x1 = -R + i * R * .4, -R + (i + 1) * R * .4 - .008; h = lambda x: math.sqrt(max(R * R - x * x, .004)) * 1.04; k = .55 if i == 4 else 1
    m.plate('shield', [(x0, -h(x0)), (x1, -h(x1)), (x1, h(x1) * k), ((x0 + x1) / 2, h((x0 + x1) / 2) * (k if i < 4 else .8)), (x0, h(x0) * k)], .055, col, at=C)
for z in (-.12, .12): m.box('shield', C + Vector((-.01, .035, z)), (.44, .03, .05), WOOD2)
m.lathe('shield', C, [(.105, .0), (.095, .045), (.05, .085)], STEEL, seg=9, rot=rx(90), metal=True)                                  # boss (up turned to -Y below)
for a in range(8):
    if a != 1: b = 2 * pi * a / 8 + .2; m.ball('shield', C + Vector((.215 * cos(b), -.03, .215 * sin(b))), .02, STEEL, seg=5, rings=3, metal=True)
m.tube([C + Vector((-.13, -.02, .06)), C + Vector((-.17, -.17, .13)), C + Vector((-.21, -.30, .19))], .011, WOOD, 'shield', seg=4)                   # an arrow that nearly got him
m.plate('shield', [(0, -.05), (.05, -.05), (.05, .05), (0, .05)], .02, WHITE, at=C + Vector((-.20, -.27, .175)), rot=rz(-70)); 
# ---- effect props
m.tube([(X, Y - .03, .55), (X, Y - .03, 1.1), (X, Y - .03, 1.75), (X, Y - .03, 1.98)], [(.004, .004), (.035, .015), (.085, .025), (.01, .01)], '#fff3c4', 'streak', seg=6, glow=2)
star = [((.30 if i % 2 == 0 else .13) * cos(pi * i / 8), (.30 if i % 2 == 0 else .13) * sin(pi * i / 8)) for i in range(16)]
m.plate('bonk', star, .05, '#ffe27a', at=(.31, -.36, .76), glow=2.5)
def arcs(bone, r, color):
    for s in (-1, 0, 1):
        c = s * pi / 2 + pi / 2; m.tube([(r * cos(c + d), -.30, 1.16 + r * sin(c + d)) for d in (-.55, -.28, 0, .28, .55)], [.006, .022, .028, .022, .006], color, bone, seg=5, glow=3)
arcs('shout1', .22, '#ffd23c'); arcs('shout2', .34, '#ff9a3c')
m.ball('bread', (-.31, -.19, .75), (.055, .11, .055), '#d99a4a', seg=7, rings=5); m.ball('bread', (-.31, -.275, .765), (.035, .03, .035), CREAM, seg=6, rings=4)
for x, y, z in ((.41, -.16, 1.40), (-.41, -.14, 1.46), (.38, .06, 1.58)): m.spike('sweat', (x, y, z), (x * .82, y * .8, z + .09), .028, '#8fd8ff', seg=5, glow=1)

# ---- animation helpers
def put(p, bone, q=None, at=None, k=1.0):
    """Turns (and moves) a bone to an angle and place given in model space; k: how much of it."""
    par = m.deltas(p, m.bones[bone][2])[m.bones[bone][2]]; h = m.bones[bone][0]; old = p.get(bone, Pose())
    nq = par.to_quaternion().inverted() @ q.q if q else old.q; nl = par.inverted() @ Vector(at) - h if at else old.loc
    p[bone] = Pose(old.q.slerp(nq, k), old.loc.lerp(nl, k), old.s); return p
def feet(p, l=(0, 0, 0), r=(0, 0, 0), knee=(.25, -1, 0)):
    """Feet at their rest places plus (x outwards, y, z, tilt), in the root's frame."""
    D = m.deltas(p, 'root')['root']; rq = D.to_quaternion()
    for s, k, o in (('_l', 1, l), ('_r', -1, r)):
        t = m.bones['shin' + s][1] + Vector((o[0] * k, o[1], o[2]))
        m.reach(p, 'leg' + s, 'shin' + s, D @ t, rq @ Vector((knee[0] * k, knee[1], knee[2])), last='foot' + s, last_pose=Pose(rq @ rx(o[3] if len(o) > 3 else 0).q))
    return p
RH, LH = (-.33, -.15, .80), (.25, -.24, .82)
def hands(p, r=RH, sp=(0, 0, 0), l=LH, sh=(0, 0, 0), space='chest', lspace=None, elbow=(.9, .7, -.5)):
    """Right hand at r with the spear turned by sp = (forward tilt, lean, turn), left hand at l with the shield turned by sh. The
    hands move with `space`; the angles are the model's (turned with the root)."""
    rq = m.deltas(p, 'root')['root'].to_quaternion()
    for s, k, at, a, sc in (('_r', -1, r, sp, space), ('_l', 1, l, sh, lspace or space)):
        D = m.deltas(p, sc)[sc]
        m.reach(p, 'arm' + s, 'fore' + s, D @ Vector(at), rq @ Vector((elbow[0] * k, elbow[1], elbow[2])), last='hand' + s, last_pose=Pose(rq @ (rz(a[2]) * ry(a[1]) * rx(-a[0])).q))
    return p
def worry(k=1, dart=0, up=0): return {'brow_l': ry(10 * k) * move(0, 0, .012 * k), 'brow_r': ry(-10 * k) * move(0, 0, .012 * k), 'eyes': move(.018 * dart, 0, .016 * up)}
def shut(k): return {'eyes': size(1) * move(0, .05 * k, 0), 'brow_l': move(0, 0, -.045 * k), 'brow_r': move(0, 0, -.045 * k)}
def say(k): return {'mouth': size(1 + .25 * k, 1, 1 + 1.9 * k)}
def flap(t, a=1, lift=0, n=1): return {'scarf1': rx(-lift) * rz(7 * a * wave(t, 0, n)), 'scarf2': rx(-lift * .7) * rz(12 * a * wave(t, -.18, n)), 'ribbon': rz(16 * a * wave(t, -.1, n)) * rx(6 * a * wave(t, .2, n)), 'pan': ry(3 * a * wave(t, .1, n)), 'bag': ry(3 * a * wave(t, .2, n))}
import numpy as np
_g = {}
def low(p, skip=('spear', 'ribbon', 'shield')):
    """Height of the lowest visible point of the skinned body."""
    if skip not in _g:
        hid = m.hidden | set(skip); ix = {b: i for i, b in enumerate(m.order)}; W = np.zeros((len(m.v), len(ix)))
        for i, w in enumerate(m.w):
            for b, x in w.items(): W[i, ix[b]] = x / sum(w.values())
        keep = np.array([not (set(w) & hid) for w in m.w]); _g[skip] = (W[keep], np.hstack([np.array(m.v), np.ones((len(m.v), 1))])[keep])
    W, V = _g[skip]; D = m.deltas(p); Z = np.array([list(D[b][2]) for b in m.order]); return float(((W @ Z) * V).sum(1).min())
def ground(p):
    q = p.get('root', Pose()); p['root'] = Pose(q.q, q.loc - Vector((0, 0, low(p))), q.s); return p

STAND = dict(l=(.03, -.05, 0), r=(.03, .05, 0))
def base(b=0): return {'hips': move(0, 0, -.025 + .006 * b), 'chest': rx(-5 + 1.5 * b), 'head': rx(5)}

def idle(t):
    b = wave(t, 0, 2); look = track(t, (0, 0), (.12, 0), (.20, 1), (.42, 1), (.52, -1), (.76, -1), (.88, 0), (1, 0)); sh = .004 * wave(t, 0, 14)
    p = merge(base(b), {'hips': rz(3 * look), 'chest': rz(4 * look), 'head': rz(26 * look) * ry(3 * wave(t)), 'hat': rz(-7 * look) * rx(1.5 * wave(t, .1, 2))}, worry(1 + .3 * b, 1.1 * look), flap(t), say(.12 + .10 * wave(t, .3, 2)))
    return hands(feet(p, **STAND), (RH[0] + sh, RH[1], RH[2]), (4 + sh * 300, 0, 0), (LH[0], LH[1] - .02, LH[2] + .01 * b + sh), (0, 0, 12 * look), space='root', lspace='chest')
WALKR = (-.31, -.16, .92)
def walk(t):
    s, c2 = wave(t, .25), wave(t, .05, 2)
    p = merge({'hips': move(.012 * wave(t, .3), 0, -.045 + .015 * c2) * rx(-5) * rz(5 * s), 'chest': rx(-9) * rz(-9 * s), 'head': rx(12) * rz(14 * wave(t, .1)), 'hat': rx(4 * wave(t, -.1, 2)) * rz(-5 * wave(t, 0))}, worry(1, .9 * wave(t, .1)), flap(t, 1.3, 8), say(.15))
    m.step(p, t, LEGS, .46, .085, .6)
    return hands(p, (WALKR[0], WALKR[1] + .03 * s, WALKR[2] + .015 * c2), (13 + 3 * wave(t, .1, 2), 3, 0), (LH[0] - .03, LH[1] - .05 - .03 * s, LH[2] + .07 + .01 * c2), (4, 0, 8))
def run(t):
    s, c2 = wave(t, .25), wave(t, .05, 2)
    p = merge({'hips': move(0, 0, -.045 + .035 * c2) * rx(-13) * rz(9 * s), 'chest': rx(-9) * rz(-17 * s), 'head': rx(20) * rz(5 * wave(t)) * ry(4 * s), 'hat': rx(7 * wave(t, -.15, 2) + 3) * move(0, 0, .015 + .015 * wave(t, -.2, 2))}, worry(2, 0, .5), flap(t, 1.6, 50, 1), say(.75 + .2 * wave(t, 0, 2)))
    p = merge(p, {'pan': rx(-7 - 7 * wave(t, -.1, 2)) * ry(9 * s), 'bag': ry(14 + 8 * wave(t, -.1, 2))}); m.step(p, t, LEGS, .70, .19, .42)
    return hands(p, (-.30, -.10 + .12 * s, .90 + .03 * c2), (52 + 7 * wave(t, 0, 2), 0, 0), (.33, -.12 - .15 * s, .86 + .03 * c2), (10 * s, -18, 42 + 10 * s))
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.15, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.15, -1, 0))]
def thrust(t):
    w = bump(t, .02, .30, .42); f = track(t, (.36, 0), (.46, 1), (.60, 1), (.90, 0)); q = .008 * wave(t, 0, 16) * w
    y = track(t, (0, 0), (.32, .10), (.46, -.34), (.60, -.31), (.92, 0), (1, 0))
    p = merge(base(), {'hips': move(0, y, track(t, (0, 0), (.32, -.06), (.46, -.11), (.62, -.09), (.92, 0), (1, 0))) * rx(track(t, (0, 0), (.32, 4), (.46, -14), (.62, -10), (.92, 0), (1, 0))) * rz(track(t, (0, 0), (.32, -24), (.46, 22), (.62, 18), (.92, 0), (1, 0))),
                       'chest': rz(track(t, (0, 0), (.32, -26), (.47, 28), (.64, 20), (.94, 0), (1, 0))) * rx(-6 * f), 'head': rz(track(t, (0, 0), (.32, 46), (.47, -44), (.64, -34), (.94, 0), (1, 0))) * rx(8 * f), 'hat': rx(track(t, (0, 0), (.42, 5), (.52, -17), (.66, -12), (.80, 6), (1, 0)))},
              worry(1 + w), shut(bump(t, .34, .45, .66)), say(.12 + .9 * bump(t, .34, .48, .75)), flap(t, 1 - ramp(t, 0, .1) + ramp(t, .9, 1), 40 * bump(t, .38, .5, .8)))
    fl = track(t, (.34, 0), (.46, -.40), (.68, -.40), (.90, 0)); fz = .09 * (bump(t, .34, .40, .46) + bump(t, .68, .79, .90))
    p = feet(p, (.03, -.05 + fl, fz, -14 * bump(t, .34, .40, .46)), (.03 + .02 * f, .05 - .03 * f, .10 * f, -30 * f))
    r = track(t, (0, RH), (.12, (-.30, -.05, .92)), (.32, (-.27, .26, .98)), (.46, (-.10, -.66, 1.00)), (.58, (-.11, -.60, 1.0)), (.76, (-.30, -.15, .95)), (1, RH))
    a = track(t, (0, 4), (.28, 84), (.46, 90), (.62, 86), (1, 4)); l = track(t, (0, (LH[0], LH[1] - .02, LH[2])), (.32, (.14, -.40, .93)), (.46, (.38, -.05, .86)), (.62, (.36, -.08, .85)), (1, (LH[0], LH[1] - .02, LH[2])))
    if .37 < t < .60: p['streak'] = move(0, 0, -.10 * ramp(t, .46, .6)) * size(max(.001, bump(t, .37, .46, .60)))
    return hands(p, (r[0] + q, r[1], r[2] + q), (a, 0, 0), l, (0, 0, track(t, (0, 0), (.32, -8), (.46, 45), (.62, 40), (1, 0))), space='root', lspace='root')
def shove(t):
    w = bump(t, .02, .30, .44); f = track(t, (.36, 0), (.47, 1), (.62, 1), (.92, 0)); y = track(t, (0, 0), (.32, .15), (.47, -.40), (.62, -.36), (.94, 0), (1, 0)); hop = bump(t, .34, .42, .50)
    p = merge(base(), {'hips': move(0, y, -.13 * w - .06 * f + .05 * hop) * rx(5 * w - 20 * f) * rz(18 * w - 34 * f), 'chest': rz(16 * w - 24 * f) * rx(-12 * w - 2 * f), 'head': rz(-30 * w + 46 * f) * rx(6 * w + 16 * f) * move(0, 0, -.05 * w - .03 * f), 'hat': rx(track(t, (0, 0), (.30, 2), (.48, -4), (.55, 15), (.68, -9), (1, 0))) * move(0, 0, .09 * bump(t, .47, .54, .66))},
              worry(1 + w), shut(bump(t, .40, .49, .70)), say(.12 + .5 * f), flap(t, 1 - ramp(t, 0, .1) + ramp(t, .9, 1), 45 * bump(t, .38, .52, .85)))
    fl = track(t, (.34, 0), (.47, -.34), (.70, -.34), (.92, 0)); fr = track(t, (.38, 0), (.50, -.20), (.62, -.20), (.82, 0))
    p = feet(p, (.03, -.05 + fl, .10 * (bump(t, .34, .41, .47) + bump(t, .70, .81, .92))), (.04, .05 + fr, .07 * f + .06 * (bump(t, .38, .44, .50) + bump(t, .62, .72, .82)), -22 * f))
    s = (LH[0], LH[1] - .02, LH[2]); l = track(t, (0, s), (.30, (.13, -.13, .82)), (.38, (.13, -.12, .86)), (.47, (.10, -.80, 1.02)), (.54, (.10, -.74, 1.0)), (.62, (.10, -.76, 1.0)), (1, s)); r = track(t, (0, RH), (.32, (-.34, .20, .84)), (.47, (-.40, .02, .90)), (.65, (-.38, .0, .88)), (1, RH))
    if .44 < t < .66: p['bonk'] = ry(60 * t) * size(max(.001, 1.25 * bump(t, .44, .50, .66)))
    return hands(p, r, (track(t, (0, 4), (.32, 24), (.47, -34), (.66, -26), (1, 4)), track(t, (0, 0), (.32, -10), (.47, -16), (1, 0)), 0), l, (track(t, (0, 0), (.30, -14), (.47, 7), (1, 0)), 0, track(t, (0, 0), (.30, 10), (.47, 0), (1, 0))), space='root')
def shout(t):
    inh = bump(t, .02, .28, .42); sh = track(t, (.32, 0), (.42, 1), (.74, 1), (.90, 0)); q = wave(t, 0, 18) * (sh + .5 * inh); kn = .05 * wave(t, 0, 11) * bump(t, 0, .2, .4)
    p = merge(base(), {'hips': move(0, .03 * inh - .02 * sh, -.09 * inh + .025 * sh) * rx(-7 * inh + 3 * sh), 'chest': rx(-12 * inh + 17 * sh) * rz(.8 * q) , 'head': rx(-14 * inh + 9 * sh) * rz(1.6 * q), 'hat': move(0, 0, track(t, (.34, 0), (.46, .20), (.56, .05), (.64, .09), (.74, 0))) * ry(14 * bump(t, .36, .48, .64)) * rx(-9 * inh)},
              worry(1.6), shut(.85 * bump(t, .05, .25, .36) + .8 * sh), say(.12 - .1 * inh + 1.35 * sh + .12 * q), flap(t, 1 - ramp(t, 0, .1) + ramp(t, .9, 1), 26 * sh), {'pan': ry(1.6 * q), 'sweat': size(max(.001, bump(t, .02, .2, .40) + sh * .8)) * move(0, 0, .05 * sh)})
    p = feet(p, (.03 + .05 * sh, -.05 - .10 * sh, .0), (.03 + .05 * sh, .05 + .02 * sh, 0), knee=(.25 + kn * 9, -1, 0))
    for i, b in enumerate(('shout1', 'shout2')):
        c = ((t - .38) * 5 + i * .5) % 1
        if .38 < t < .80: p[b] = move(0, -.28 * c, .02) * size(max(.001, (.7 + 1.1 * c) * min(1, (1 - c) * 3) * min(1, (.80 - t) * 12)))
    s = (LH[0], LH[1] - .02, LH[2]); r = track(t, (0, RH), (.28, (-.22, -.25, .92)), (.42, (-.36, -.10, 1.40)), (.50, (-.36, -.10, 1.36)), (.74, (-.36, -.10, 1.38)), (1, RH)); l = track(t, (0, s), (.28, (.10, -.28, .96)), (.43, (.46, -.10, 1.16)), (.74, (.45, -.10, 1.14)), (1, s))
    return hands(p, (r[0] + .006 * q, r[1], r[2]), (track(t, (0, 4), (.28, -4), (.42, 10), (.74, 6), (1, 4)), track(t, (0, 0), (.42, -14), (.74, -12), (1, 0)), 0), l, (track(t, (0, 0), (.28, -10), (.43, -8), (1, 0)), track(t, (0, 0), (.43, 24), (.74, 20), (1, 0)), track(t, (0, 0), (.43, 26), (.74, 24), (1, 0))), space='root')
def hit(t):
    k = bump(t, 0, .22, 1); j = bump(t, .05, .38, 1)
    p = merge(base(), {'hips': move(0, .12 * k, -.09 * k) * rx(10 * k), 'chest': rx(17 * k) * rz(14 * k), 'head': rx(-12 * k) * rz(18 * k) * move(0, 0, -.04 * k), 'hat': rx(-24 * j) * move(0, -.03 * j, -.03 * j), 'sweat': size(max(.001, k))}, worry(2), shut(k), say(.12 + .8 * k), flap(t, 0, 20 * j), {'pan': rx(-14 * j)})
    p = feet(p, (.03, -.05, 0), (.05, .05 + .16 * k, .03 * k, -10 * k))
    return hands(p, (RH[0] - .06 * k, RH[1] + .06 * k, RH[2] + .10 * k), (4 - 24 * k, -16 * k, 0), (LH[0] - .12 * k, LH[1] - .10 * k, LH[2] + .24 * k), (-14 * k, 0, 0), space='root')
def death(t):
    f = track(t, (0, 0), (.16, -7), (.34, 8), (.58, 92), (.66, 82), (.73, 90), (1, 90)); k = ramp(t, .34, .58); sp = ramp(t, .22, .56); w = bump(t, .02, .18, .40); kick = bump(t, .60, .70, .82)
    p = merge({'root': rx(f), 'hips': move(0, 0, -.12 * w), 'chest': rx(-12 * w) * rz(16 * w), 'head': rx(track(t, (0, 5), (.18, -14), (.5, 22), (.62, -6), (1, -4))) * rz(26 * ramp(t, .6, .8)), 'hat': rx(track(t, (0, 0), (.3, 6), (.58, 20), (.78, -52), (.86, -44), (1, -48))) * move(0, track(t, (.58, 0), (.78, -.10)), track(t, (.58, 0), (.70, .12), (.80, .03)))},
              worry(2), shut(.9 * ramp(t, .5, .6)), say(.12 + bump(t, .05, .2, .6)), {'scarf1': rx(20 * k), 'pan': rx(0)})
    q = feet(dict(p), (.03, -.05, 0), (.03, .05, .0)); lie = {'leg_l': ry(8) * rx(8 + 46 * kick), 'shin_l': rx(-14 - 20 * kick), 'leg_r': ry(-14) * rx(34 + 30 * kick), 'shin_r': rx(-66), 'foot_l': ry(16), 'foot_r': rx(10)}
    for b, v in lie.items(): p[b] = Pose(q[b].q.slerp(v.q, k))
    r = track(t, (0, RH), (.18, (-.34, -.22, 1.02)), (.36, (-.50, -.12, 1.20)), (.58, (-.52, .04, 1.16)), (.80, (-.54, .15, .98)), (1, (-.54, .15, .98))); l = track(t, (0, LH), (.18, (.14, -.30, 1.0)), (.40, (.42, -.10, 1.24)), (.60, (.28, -.10, .95)), (1, (.18, -.17, .86)))
    hands(p, r, (4, 0, 0), l, (0, 0, 0)); ground(p)
    # the spear stands a moment by itself, then tips over beside him; the shield lands on his belly
    a = track(t, (0, 4), (.24, 4), (.33, -5), (.62, 89), (.70, 84), (.76, 89)); q = rz(-10 * sp) * rx(a)
    p['ribbon'] = rz(88 * sp); put(p, 'spear', q, Vector((-.46, -.25, .035)) + q.q @ Vector((0, 0, .705)), ramp(t, .12, .22))
    if t > .36: b = track(t, (.36, 0), (.62, 1)); put(p, 'shield', rx(lerp(0, 84, b)) * ry(20 * b), (lerp(.36, .06, b), lerp(-.2, .74, b), track(t, (.36, .95), (.48, 1.05), (.64, .28), (.71, .36), (.78, .285))), b)
    return p
def sleep(t):
    b = wave(t); puff = .5 + .5 * b
    p = merge({'root': rx(88), 'chest': size(1 + .02 * b) * rx(-5), 'head': rx(-10) * rz(6), 'hat': rx(-96 + 4 * b) * move(0, -.235 - .012 * b, -.17), 'leg_l': rx(66) * ry(6), 'shin_l': rx(-112), 'foot_l': rx(44), 'leg_r': rx(6) * ry(-9), 'shin_r': rx(-10), 'foot_r': ry(-16), 'scarf1': rx(20), 'pan': rx(0)}, shut(1), say(.1 + .5 * puff))
    hands(p, (-.13, -.26, 1.0), (0, 0, 0), (.13, -.24, .90), (0, 0, 0)); ground(p)
    p['ribbon'] = rz(88); put(p, 'spear', rz(5) * rx(88), (-.52, .75, .05)); return put(p, 'shield', rx(80 + 2 * b) * ry(8), (.06, .74, .325 + .014 * b))
def eat(t):
    k = track(t, (0, 0), (.16, 0), (.30, 1), (.46, 1), (.60, 0), (1, 0)); c = wave(t, 0, 8) * bump(t, .40, .58, .98); s = wave(t)
    p = merge({'root': move(0, .18, 0), 'hips': move(0, 0, -.475) * rx(6), 'chest': rx(-11 - 3 * k) * rz(5 * s), 'head': rx(4 - 9 * k + 1.5 * c) * rz(20 * bump(t, .55, .72, .95)), 'hat': rx(1.5 * c)}, worry(.6, bump(t, .55, .72, .95)), say(.25 + .9 * bump(t, .20, .34, .42) + .45 * c), {'bread': size(1.15), 'scarf1': rx(8), 'bag': move(.02, 0, .10)})
    p = feet(p, (.13, -.36, .02, 24), (.13, -.24, .0, 0), knee=(.55, -.4, 1))
    hands(p, track(t, (0, (-.22, -.24, .80)), (.16, (-.22, -.24, .80)), (.30, (-.045, -.215, 1.105)), (.46, (-.045, -.215, 1.105)), (.60, (-.22, -.24, .80)), (1, (-.22, -.24, .80))), (0, 0, -30 * k), (.20, -.26, .78 + .01 * c), (0, 0, 0))
    p['ribbon'] = rz(88); put(p, 'spear', rz(8) * rx(88), (-.56, .35, .045)); return put(p, 'shield', rz(20) * rx(88), (.62, .16, .10))
def work(t):
    n = track(t, (0, 0), (.12, .15), (.24, .45), (.30, .35), (.44, 1), (.475, 1.05), (.51, -.3), (.58, 0), (1, 0)); a = bump(t, .47, .52, .66); look = track(t, (.56, 0), (.62, 1), (.72, 1), (.79, -1), (.89, -1), (.97, 0)); b = wave(t, 0, 3)
    p = merge({'hips': move(-.03 * n, 0, -.02 - .05 * n + .07 * a), 'chest': rx(1 - 15 * n) * ry(-5 * n) * rz(5 * look), 'head': rx(4 - 26 * n) * rz(36 * look) * ry(-9 * n), 'hat': rx(-10 * n) * move(0, 0, .10 * a) * rz(-8 * look)},
              worry(1 - max(0, n) + a, look), shut(clamp(1.3 * n)), say(.12 + .3 * max(0, n) * (.5 + .5 * b) + .7 * a), flap(t, .6, 0, 2), {'sweat': size(max(.001, a * 1.1))})
    p = feet(p, (.05, -.02, .07 * bump(t, .485, .52, .56)), (.05, .02, .07 * bump(t, .485, .52, .56)), knee=(.3, -1, 0))
    return hands(p, (RH[0], RH[1] - .02, RH[2] + .10 + .02 * a), (-2 + 2 * n, 2 - 2 * n, 0), (LH[0] + .05, LH[1] + .02, LH[2] - .03 * n + .12 * a), (4 * n, 0, 16 + 12 * look), space='root', lspace='chest')
def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    p = merge({'root': move(0, 0, .40) * ry(9 * s) * rx(-10), 'chest': rx(-10) * rz(8 * k), 'head': rx(18) * rz(-16 * s), 'hat': rx(-9 + 6 * wave(t, -.1, 2)) * rz(8 * k), 'sweat': size(.9 + .2 * k)}, worry(2, s, -.7), say(1.0 + .3 * k), flap(t, 2.2, 0, 2), {'scarf1': rx(60), 'pan': rx(-14 + 5 * k), 'bag': ry(12 * k)},
              {'leg_l': rx(28 + 44 * k), 'leg_r': rx(28 - 44 * k), 'shin_l': rx(-52 + 32 * wave(t, .2, 2)), 'shin_r': rx(-52 - 32 * wave(t, .2, 2)), 'foot_l': rx(-22), 'foot_r': rx(-22)})
    return hands(p, (-.42, -.16 + .10 * k, 1.0 + .10 * wave(t, .1, 2)), (22 + 20 * k, -26, 0), (.44, -.14 - .10 * k, 1.02 + .10 * wave(t, .4, 2)), (18 * k, 24, 24))
def cheer(t):
    j = abs(wave(t)) ** .8; s = wave(t); up = abs(wave(t, -.06))
    p = merge({'hips': move(.03 * s, 0, .19 * j - .05) * ry(5 * s) * rz(12 * s), 'chest': rx(6) * ry(-6 * s), 'head': rx(8) * ry(9 * s), 'hat': rx(-26 + 15 * up) * move(0, -.03, -.055 + .16 * up) * rz(20 * s)}, worry(-.6, 0, .5), say(.9 + .3 * j), flap(t, 1.6, 30 * j, 2))
    p = merge(p, {'pan': ry(12 * wave(t, .1, 2)), 'brow_l': move(0, .06 * (1 - up), 0), 'brow_r': move(0, .06 * (1 - up), 0)}); g = max(0, .19 * j - .04)
    p = feet(p, (.05 + .10 * j, -.03, g + .10 * max(0, s), -20 * j), (.05 + .10 * j, .03, g + .10 * max(0, -s), -20 * j), knee=(.9, -.8, 0))
    return hands(p, (-.36, -.10, 1.30 + .07 * j), (6 * s, -12 + 12 * wave(t, .1, 2), 0), (.40, -.12, 1.26 - .07 * s), (0, 20 + 14 * wave(t, .3, 2), 22))
def spawn(t):
    """Pushed in from behind: four stumbling steps, hat over the eyes, pushes it up and stands to attention."""
    y = track(t, (0, 1.15), (.44, -.08), (.56, .02), (.62, 0)) if t < .62 else 0.0; run_ = 1 - ramp(t, .36, .50); s = wave(t, 0, 5) * run_; o = bump(t, .36, .46, .62); a = track(t, (.66, 0), (.76, 1), (.90, 1), (1, 0)); push = bump(t, .54, .66, .78)
    p = merge(base(), {'root': move(0, y, 0), 'hips': rx(-16 * run_ - 8 * o) * rz(10 * s) * move(0, 0, -.05 * run_ - .07 * o + .02 * a), 'chest': rx(-12 * run_ - 14 * o + 11 * a) * rz(-12 * s), 'head': rx(12 * run_ - 10 * o + 5 * a) * rz(8 * s), 'hat': rx(track(t, (0, 6), (.34, 9), (.46, -34), (.58, -32), (.68, 7), (.78, 0))) * move(0, -.03 * bump(t, .36, .48, .66), -.05 * bump(t, .36, .48, .66) + .03 * abs(s))},
              worry(1.5 - a), say(.12 + .8 * run_ + .4 * o), flap(t, run_, 45 * run_, 3), {'pan': rx(-14 * run_) * ry(12 * s), 'brow_l': move(0, .06 * ramp(t, .32, .42) * (1 - ramp(t, .60, .68)), 0), 'brow_r': move(0, .06 * ramp(t, .32, .42) * (1 - ramp(t, .60, .68)), 0)})
    st = lambda ph: (lambda c: (0.0, -.30 + .60 * c * 2 if c < .5 else .30 - .60 * (c - .5) * 2, 0 if c < .5 else .15 * sin(pi * (c - .5) * 2)))((t * 5 + ph) % 1)
    l, r = [tuple(v * run_ + w * (1 - run_) for v, w in zip(st(ph), rest)) for ph, rest in ((0, STAND['l']), (.5, STAND['r']))]
    p = feet(p, l, r); sl = (LH[0], LH[1] - .02, LH[2])
    R = track(t, (0, (-.44, -.16, 1.10)), (.34, (-.46, -.12, 1.16)), (.48, (-.34, -.30, .92)), (.58, RH), (1, RH)); Lh = track(t, (0, (.44, -.12, 1.14)), (.34, (.46, -.10, 1.12)), (.48, (.34, -.32, .95)), (.58, (.22, -.32, 1.20)), (.67, (.20, -.33, 1.32)), (.80, sl), (1, sl))
    return hands(p, (R[0], R[1] + .10 * s, R[2] + .02 * a), (track(t, (0, 40), (.34, 46), (.48, 26), (.62, 4), (.76, 0), (.9, 0), (1, 4)), -22 * run_, 0), (Lh[0], Lh[1] - .10 * s, Lh[2]), (0, 26 * run_, 30 * run_ + 34 * push), space='root')

m.clip('idle', 3.2, idle)
m.clip('walk', .84, walk, speed=.46 / (.6 * .84)); m.clip('run', .48, run, speed=.70 / (.42 * .48))
m.clip('attack_a', 1.0, thrust); m.clip('attack_b', 1.05, shove); m.clip('special', 1.8, shout)
m.clip('hit', .5, hit); m.clip('death', 1.6, death); m.clip('sleep', 3.2, sleep); m.clip('eat', 2.4, eat)
m.clip('work', 5.0, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Spear thrust', 'melee', .46, 1.9, '#fff3c4', about='A lunge with his eyes shut.')
m.attack('attack_b', 'Shield shove', 'melee', .50, 1.2, '#ffe27a', effect='push', about='Throws himself behind the shield and pushes one enemy back.')
m.attack('special', 'Brave shout', 'self', .76, 0, '#ffd23c', effect='rally', bone='head', at=(0, -.25, 1.16), about='His voice cracks, but it helps: he does not flee for a while.')
if '--check' in sys.argv:
    for c, (s, fn) in m.clips.items():
        zs = [low(fn(i / 24)) for i in range(25)]; za = [low(fn(i / 24), ()) for i in range(25)]
        print(f'FORGE: check {c}: body lowest {min(zs):.3f} at {zs.index(min(zs)) / 24:.2f}, highest low {max(zs):.3f}; with gear {min(za):.3f} at {za.index(min(za)) / 24:.2f}')
m.done()
