"""Goblin: the thief of the dungeon. All ears and nose, a crooked knife, one stolen boot, a pot lid for armour and a sack of other people's things."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

SKIN, SKIN2, DARK, PINK = '#4c7430', '#84a53c', '#33502a', '#c2705c'
VEST, RUST, OCHRE, PANTS, SACK, SACK2 = '#5d3463', '#b5432a', '#c98f35', '#43303a', '#a27a4a', '#7a5836'
STEEL, GOLD, BONE, INK, POISON, EYE = '#9ba0ae', '#e9b23c', '#efe2bd', '#1b1016', '#9dff3c', '#ffd83a'
m = Model('goblin', 'Goblin', height=1.2, side='dungeon', about='Cheap, quick and never alone. Steals whatever is not nailed down.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .04, .40), (0, .05, .54), 'root')
m.bone('chest', (0, .05, .54), (0, -.02, .74), 'hips')
m.bone('head', (0, -.05, .77), (0, -.12, 1.05), 'chest')
m.bone('jaw', (0, -.10, .84), (0, -.34, .81), 'head')
m.bone('nose', (0, -.30, .94), (0, -.44, .905), 'head')
m.bone('nosetip', (0, -.44, .905), (0, -.54, .77), 'nose')
m.bones_lr('ear', (.14, -.12, .95), (.32, -.06, 1.0), 'head')
m.bones_lr('eartip', (.32, -.06, 1.0), (.58, .02, 1.10), 'ear')
m.bones_lr('brow', (.08, -.30, 1.01), (.08, -.30, 1.06), 'head')
m.bone('tuft', (0, -.10, 1.07), (0, -.02, 1.22), 'head')
m.bone('lids', (0, -.20, .965), (0, -.20, 1.02), 'head', hidden=True)
m.bone('sack', (0, .12, .76), (0, .30, .52), 'chest')
m.bone('loot', (0, .27, .82), (0, .30, .98), 'sack')
m.bone('scarf', (-.11, -.10, .76), (-.15, -.15, .54), 'chest')
m.bones_lr('arm', (.15, .0, .70), (.30, .06, .50), 'chest')
m.bones_lr('fore', (.30, .06, .50), (.30, -.11, .36), 'arm')
m.bones_lr('hand', (.30, -.11, .36), (.30, -.18, .28), 'fore')
m.bone('fingers', (.30, -.17, .295), (.30, -.25, .22), 'hand_l')
m.bone('knife', (-.30, -.145, .315), (-.30, -.30, .33), 'hand_r')
m.bones_lr('leg', (.10, .03, .40), (.20, -.06, .24), 'hips')
m.bones_lr('shin', (.20, -.06, .24), (.15, .04, .07), 'leg')
m.bones_lr('foot', (.15, .04, .07), (.17, -.12, .04), 'shin')
m.bone('flap_f', (0, -.10, .42), (0, -.13, .22), 'hips')
m.bone('flap_b', (0, .15, .42), (0, .18, .24), 'hips')
m.bone('flask', (.16, -.07, .43), (.17, -.09, .30), 'hips')
# effects and props
m.bone('bottle', (.30, -.25, .26), (.30, -.25, .40), 'hand_l', hidden=True)
m.bone('meat', (.30, -.22, .27), (.30, -.22, .40), 'hand_l', hidden=True)
m.bone('coin', (0, 0, .03), (0, 0, .15), 'root', hidden=True)
m.bone('trail', (0, 0, .55), (0, 0, .70), 'root', hidden=True)
m.bone('jab', (0, -.50, .58), (0, -.50, .70), 'root', hidden=True)
m.bone('ring', (0, 0, .03), (0, 0, .18), 'root', hidden=True)
m.bone('toot', (0, -.45, .83), (0, -.45, .95), 'root', hidden=True)
m.bone('toot2', (0, -.45, .83), (0, -.45, .95), 'root', hidden=True)
m.bone('bubble', (0, -.545, .75), (0, -.545, .85), 'nosetip', hidden=True)
m.bone('bag', (0, .04, .0), (0, .04, .2), 'root', hidden=True)

def hoop(bone, c, R, r, color, axis='z', n=12, seg=3, sq=1.0, tilt=0, **kw):
    pts = []
    for i in range(n + 1):
        a = 2 * pi * i / n; x, y = R * cos(a), R * sq * sin(a)
        pts.append((c[0] + x, c[1] + y, c[2] + tilt * y) if axis == 'z' else (c[0] + x, c[1], c[2] + y) if axis == 'y' else (c[0], c[1] + x, c[2] + y))
    m.tube(pts, r, color, bone, seg=seg, cap=False, **kw)

def slab(bone, at, s, color, rot=None, **kw):
    q = rot.q if rot else Quaternion(); x, y, z = (v / 2 for v in s)
    v = [Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z))]
    m.raw(v, [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

# ---- trunk: pot belly, open vest with patches
m.tube([(0, .05, .35), (0, .04, .45), (0, .06, .57), (0, .04, .69), (0, -.02, .77)], [(.12, .10), (.155, .135), (.15, .13), (.165, .115), (.09, .08)], VEST, ['hips', 'chest'], seg=12)
m.ball('hips', (0, -.05, .49), (.095, .085, .105), SKIN2, seg=8, rings=6)                              # belly
m.ball('hips', (0, -.134, .47), (.014, .01, .016), DARK, seg=5, rings=3)
m.tube([(0, .0, .72), (0, -.05, .79), (0, -.10, .86)], [.07, .062, .07], SKIN, ['chest', 'head'], seg=8)
m.tube([(-.13, .04, .43), (0, -.005, .335), (.13, .04, .43)], [.09, .105, .09], PANTS, 'hips', seg=7)
hoop('hips', (0, .04, .425), .158, .02, '#2f1c14', sq=.9)                                             # belt
slab('hips', (0, -.108, .425), (.07, .03, .055), GOLD, metal=True)
slab('chest', (-.125, -.052, .60), (.075, .03, .08), OCHRE, rot=rz(-42) * ry(12))                    # patches
slab('chest', (.15, .0, .575), (.03, .085, .085), RUST, rot=rx(10))
m.ball('chest', (.115, -.085, .665), (.028, .014, .028), GOLD, seg=6, rings=4, metal=True)            # a hero's medal
m.tube([(-.10, .12, .77), (-.115, -.03, .775), (-.03, -.088, .68), (.075, -.095, .55), (.15, .0, .47), (.13, .12, .45)], [.024] * 6, '#7b4b28', ['chest', 'chest', 'hips'], seg=4)
hoop('chest', (0, -.03, .775), .105, .042, RUST, n=10, seg=5, sq=.95, tilt=.25)                       # scarf
m.plate('scarf', [(-.04, .02), (-.055, -.12), (-.035, -.20), (-.015, -.165), (.0, -.225), (.02, -.17), (.045, -.19), (.03, 0)], .035, RUST, at=(-.10, -.115, .755), rot=rx(-10) * ry(6))
m.plate('flap_f', [(-.075, 0), (-.085, -.12), (-.05, -.10), (-.025, -.18), (.01, -.13), (.05, -.20), (.08, -.10), (.075, 0)], .03, OCHRE, at=(0, -.115, .42), rot=rx(8))
m.plate('flap_b', [(-.10, 0), (-.11, -.14), (-.05, -.12), (-.01, -.20), (.04, -.14), (.09, -.18), (.10, 0)], .03, VEST, at=(0, .165, .42), rot=rx(-10))
# flask of something nasty on the belt, stolen spoon on the other side
m.ball('flask', (.175, -.09, .355), (.045, .045, .048), POISON, seg=7, rings=5, glow=1.8)
m.tube([(.172, -.085, .39), (.168, -.08, .425), (.166, -.078, .445)], [.02, .017, .022], '#8a5a33', 'flask', seg=6)
m.tube([(-.165, -.03, .43), (-.185, -.05, .33)], .01, STEEL, 'hips', seg=5, metal=True); m.ball('hips', (-.19, -.055, .30), (.028, .014, .04), STEEL, seg=6, rings=4, metal=True)

# ---- head
m.ball('head', (0, -.155, .955), (.175, .17, .15), SKIN, seg=11, rings=7, color2=SKIN2)
m.ball('jaw', (0, -.185, .845), (.115, .135, .035), INK, seg=9, rings=4)                              # mouth
m.ball('jaw', (0, -.19, .815), (.135, .165, .055), SKIN, seg=9, rings=5)
m.ball('jaw', (0, -.27, .857), (.045, .06, .014), '#a8443f', seg=6, rings=4)
m.ball('head', (.115, -.24, .895), (.055, .06, .045), SKIN2, seg=6, rings=4, mirror=True)             # cheeks
for x, h, c in ((-.085, .075, BONE), (-.042, .04, BONE), (.005, .045, GOLD), (.095, .055, BONE)):     # underbite, one gold tooth
    m.spike('jaw', (x, -.185 - .155 * math.sqrt(1 - (x / .14) ** 2), .84), (x * 1.08, -.20 - .165 * math.sqrt(1 - (x / .14) ** 2), .85 + h), .022, c, seg=3, metal=c == GOLD)
m.ball('head', (.080, -.280, .985), (.062, .052, .062), EYE, seg=8, rings=6, glow=2.0)                # one big eye, one mean one
m.ball('head', (-.077, -.284, .980), (.050, .045, .048), EYE, seg=8, rings=6, glow=2.0)
m.ball('head', (.074, -.325, .992), (.016, .014, .038), INK, rot=rx(14), seg=6, rings=4)
m.ball('head', (-.070, -.322, .987), (.013, .012, .030), INK, rot=rx(14), seg=6, rings=4)
m.ball('lids', (.080, -.280, .985), (.073, .064, .073), '#6a8c36', seg=8, rings=6); m.ball('lids', (-.077, -.284, .980), (.061, .057, .059), '#6a8c36', seg=8, rings=6)
m.tube([(.018, -.312, 1.020), (.085, -.285, 1.055), (.160, -.205, 1.100)], [.013, .018, .008], INK, 'brow_l', seg=5)
m.tube([(-.018, -.312, 1.012), (-.085, -.290, 1.032), (-.160, -.205, 1.065)], [.014, .020, .008], INK, 'brow_r', seg=5)
m.tube([(0, -.27, .955), (0, -.365, .955), (0, -.445, .905), (0, -.515, .825), (0, -.525, .75)], [.036, .042, .043, .046, .018], SKIN2, ['nose', 'nosetip'], seg=8)
m.ball('nosetip', (0, -.535, .79), (.05, .046, .052), PINK, seg=8, rings=5)
m.ball('nose', (.030, -.40, .966), .017, DARK, seg=5, rings=4)                                         # wart
EAR = [(0, -.055), (.10, -.085), (.22, -.065), (.34, .0), (.47, .13), (.31, .125), (.17, .125), (.05, .085), (0, .045)]
TORN = [(0, -.055), (.10, -.085), (.20, -.07), (.215, -.015), (.265, -.05), (.34, .0), (.47, .13), (.31, .125), (.17, .125), (.05, .085), (0, .045)]
def ear(k, out):
    s = '_l' if k > 0 else '_r'
    def w(x, z): u = smooth((abs(x) - .10) / .22); return {'ear' + s: 1 - u + 1e-6, 'eartip' + s: u + 1e-6}
    o = [(x * k, z) for x, z in out]; i = [(x * k * .8 + .02 * k, z * .62 + .008) for x, z in EAR]
    if k < 0: o.reverse(); i.reverse()
    q = rz(14 * k) * rx(34)
    m.plate('', o, .055, SKIN, at=(.135 * k, -.125, .955), rot=q, bones=w, color2=SKIN2)
    m.plate('', i, .03, PINK, at=(.135 * k, -.146, .972), rot=q, bones=w)
ear(1, EAR); ear(-1, TORN)
hoop('eartip_l', (.40, -.055, .93), .045, .010, GOLD, axis='y', n=8, metal=True)
m.tube([(0, -.10, 1.08), (0, -.085, 1.13), (0, -.05, 1.19), (0, .02, 1.21), (0, .07, 1.17)], [.022, .026, .040, .030, .004], INK, 'tuft', seg=6)
hoop('tuft', (0, -.088, 1.125), .026, .012, RUST, n=7)

# ---- sack of stolen things
m.lathe('sack', (0, .29, .62), [(.07, -.22), (.175, -.17), (.215, -.05), (.185, .08), (.115, .165), (.105, .19), (.15, .235), (.135, .24)], SACK2, seg=11, rot=rx(14), color2=SACK, jitter=.012)
hoop('sack', (0, .245, .795), .118, .017, RUST, n=9, tilt=.25)
slab('sack', (.10, .455, .60), (.12, .035, .11), VEST, rot=rz(24) * rx(4)); slab('sack', (-.17, .40, .52), (.035, .11, .10), OCHRE, rot=rz(-34))
m.ball('loot', (0, .235, .85), (.12, .12, .05), GOLD, seg=7, rings=4, metal=True, jitter=.012)
m.lathe('loot', (.065, .20, .87), [(.035, 0), (.012, .03), (.012, .055), (.045, .08), (.05, .13), (.042, .13)], GOLD, seg=7, rot=ry(24) * rx(10), metal=True)     # goblet
m.tube([(-.05, .25, .86), (-.085, .27, 1.04)], .016, STEEL, 'loot', seg=6, metal=True); m.lathe('loot', (-.082, .268, 1.02), [(.045, 0), (.05, .012), (.02, .02), (.02, .075)], BONE, seg=7, rot=ry(-10) * rx(-6))  # candlestick
m.tube([(.02, .31, .84), (.045, .36, 1.0)], .026, BONE, 'loot', seg=6); hoop('loot', (.034, .337, .925), .028, .009, RUST, n=6)                               # scroll

# ---- arms: long, thin, big hands
m.tube([(.13, .0, .715), (.21, .03, .62), (.30, .06, .50), (.305, -.02, .435), (.30, -.10, .37)], [.050, .042, .040, .046, .032], SKIN, ['arm_l', 'fore_l'], seg=6, mirror=True)
m.lathe('arm_l', (.185, .005, .725), [(.115, -.01), (.12, .0), (.09, .028), (.04, .042), (.018, .045), (.018, .06), (.03, .068), (.026, .085)], '#74747f', seg=9, rot=ry(42), metal=True)   # pot lid
m.tube([(-.125, .0, .72), (-.20, .025, .63)], [.066, .060], VEST, 'arm_r', seg=7)
for a, b in ((.30, .42), (.55, .67), (.8, .92)):                                                      # rag bandage
    m.tube([(-.303, lerp(.06, -.11, a), lerp(.5, .36, a)), (-.303, lerp(.06, -.11, b), lerp(.5, .36, b))], .052 - .008 * a, BONE, 'fore_r', seg=5)
m.tube([(.302, -.045, .415), (.30, -.10, .37)], [.054, .046], '#7b4b28', 'fore_l', seg=7)
m.ball('hand_l', (.30, -.145, .32), (.062, .05, .062), SKIN2, seg=8, rings=5)
for i in (-1, 0, 1):
    m.tube([(.30 + .036 * i, -.165, .30), (.30 + .052 * i, -.225, .265), (.30 + .055 * i, -.265, .20)], [.026, .024, .020], SKIN2, 'fingers', seg=4)
    m.spike('fingers', (.30 + .055 * i, -.258, .21), (.30 + .055 * i, -.285, .15), .016, INK, seg=3)
m.tube([(.255, -.14, .32), (.225, -.19, .295), (.232, -.23, .27)], [.024, .021, .012], SKIN2, 'hand_l', seg=5)
m.ball('hand_r', (-.30, -.14, .32), (.062, .062, .056), SKIN2, seg=8, rings=5)
for i in range(3): m.ball('hand_r', (-.312, -.105 - .037 * i, .283), (.040, .021, .026), SKIN2, seg=5, rings=3)
m.tube([(-.255, -.13, .335), (-.248, -.18, .325), (-.275, -.20, .30)], [.022, .021, .014], SKIN2, 'hand_r', seg=5)
# knife: bent twice, never cleaned
m.tube([(-.30, -.055, .305), (-.30, -.215, .318)], [.020, .024], '#6b3a22', 'knife', seg=6); m.ball('knife', (-.30, -.045, .304), .028, GOLD, seg=6, rings=4, metal=True)
m.tube([(-.30, -.22, .255), (-.30, -.225, .385)], [.018, .016], '#7a5a3a', 'knife', seg=5, metal=True)
m.tube([(-.30, -.225, .32), (-.30, -.31, .345), (-.30, -.40, .325), (-.30, -.50, .365), (-.30, -.60, .43)], [(.012, .034), (.014, .050), (.013, .046), (.011, .040), (.002, .004)], STEEL, 'knife', seg=6, metal=True)
m.tube([(-.30, -.235, .325), (-.30, -.30, .355)], [(.016, .02), (.017, .012)], '#8a4a2c', 'knife', seg=5)
# ---- bow legs: one stolen boot, one bare foot
m.tube([(.09, .035, .41), (.16, -.02, .32), (.20, -.06, .24)], [.085, .078, .062], PANTS, 'leg_l', seg=6, mirror=True)
m.tube([(.19, -.055, .25), (.205, -.04, .19), (.15, .04, .06)], [.042, .042, .034], SKIN, 'shin_l', seg=5, mirror=True)
slab('leg_l', (.205, -.105, .27), (.08, .03, .075), RUST, rot=rz(28))
m.tube([(.183, -.02, .165), (.155, .035, .08)], [.066, .056], '#5a3622', 'shin_l', seg=7); m.tube([(.19, -.035, .185), (.182, -.02, .16)], .074, '#8b5a34', 'shin_l', seg=7)
m.ball('foot_l', (.165, -.045, .052), (.072, .125, .052), '#5a3622', seg=8, rings=5); m.ball('foot_l', (.175, -.14, .055), (.062, .058, .052), '#8b5a34', seg=8, rings=5)
slab('foot_l', (.166, -.055, .014), (.13, .25, .026), '#2a1a14')
m.ball('foot_r', (-.16, -.035, .042), (.058, .105, .042), SKIN2, seg=8, rings=5)
for i in (-1, 0, 1):
    m.ball('foot_r', (-.172 + .042 * i, -.13, .03), (.026, .042, .028), SKIN2, seg=5, rings=3); m.spike('foot_r', (-.172 + .044 * i, -.16, .028), (-.172 + .047 * i, -.205, .012), .016, INK, seg=3)

# ---- effect props
m.ball('bottle', (.30, -.255, .25), (.078, .078, .078), POISON, seg=8, rings=5, glow=2.6)
m.tube([(.30, -.25, .30), (.30, -.25, .36)], [.026, .024], '#5b8a3a', 'bottle', seg=6); m.ball('bottle', (.30, -.25, .372), .025, '#8a5a33', seg=5, rings=4)
m.tube([(.30, -.22, .18), (.30, -.22, .32)], .017, BONE, 'meat', seg=5); m.ball('meat', (.30, -.22, .16), .028, BONE, seg=5, rings=4)
m.ball('meat', (.30, -.22, .36), (.062, .058, .080), '#a5522f', seg=8, rings=5, color2='#d08a4a')
m.lathe('coin', (0, 0, .03), [(.066, -.012), (.074, 0), (.066, .012)], GOLD, seg=8, metal=True)
n = 10; arc = [(math.radians(-62 + 124 * i / n), .055 * sin(pi * i / n)) for i in range(n + 1)]
v = [(sin(a) * r, -cos(a) * r, .55 + dz) for a, h in arc for r, dz in ((.76 - h * 2.4, 0), (.80, .010), (.76 - h * 2.4, .005))]
m.raw(v, [f for i in range(n) for q in (3 * i,) for f in ([q, q + 1, q + 4, q + 3], [q + 2, q + 5, q + 4, q + 1])], 'trail', '#c4e87a', glow=1.5)
m.tube([(0, -.30, .58), (0, -.62, .58), (0, -.90, .58)], [(.004, .004), (.05, .018), (.003, .003)], '#c4e87a', 'jab', seg=5, glow=1.5)
hoop('ring', (0, 0, .03), .5, .022, '#ffc83c', n=20, glow=2.5)
hoop('toot', (0, -.45, .83), .10, .016, '#ffc83c', axis='y', n=10, glow=2.5); hoop('toot2', (0, -.45, .83), .10, .016, '#ffc83c', axis='y', n=10, glow=2.5)
m.ball('bubble', (0, -.545, .705), .05, '#a9d6d8', seg=6, rings=4)
m.lathe('bag', (0, .04, 0), [(.22, .0), (.33, .10), (.33, .28), (.22, .46), (.09, .56), (.08, .60), (.16, .70), (.13, .70)], SACK2, seg=9, color2=SACK, jitter=.015)
hoop('bag', (0, .04, .58), .095, .022, RUST, n=9); slab('bag', (.12, -.27, .26), (.13, .05, .12), VEST, rot=rz(22))

# ================================================== rig helpers
R0, L0, F0 = (-.30, -.11, .36, 0, 0, 0), (.30, -.11, .36, 0, 0, 0), (0, 0, 0, 0)
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.9, -.75, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.9, -.75, 0))]
def arm(p, s, g, space='chest', bend=None):
    """g: wrist x y z in the resting body (carried along by `space`), then the hand's turn: rx, ry, rz."""
    k = 1 if s == '_l' else -1; d = m.deltas(p, space)[space]; q = (rz(g[5]) * ry(g[4]) * rx(g[3])).q
    to = d @ Vector(g[:3]); q = d.to_quaternion() @ q                            # knife, knuckles and claws stay above the floor
    low = to.z + min((q @ Vector(c)).z for c in ([(0, -.17, -.21), (.05, -.12, -.15), (-.05, -.12, -.15)] if k > 0 else [(0, -.49, .07), (0, -.39, -.06), (0, -.03, -.11), (0, .07, -.05)]))
    to.z += max(0, .012 - low)
    m.reach(p, 'arm' + s, 'fore' + s, to, d.to_3x3() @ Vector(bend or (.7 * k, .8, -.2)), last='hand' + s, last_pose=Pose(q))
def hunch(p):
    for b, a in (('hips', -4), ('chest', -10), ('head', 20)): p[b] = rx(a) * p.get(b, Pose())
def arms(p, R=R0, L=L0, rs='chest', ls='chest', bent=True):
    if bent: hunch(p)
    arm(p, '_r', R, rs); arm(p, '_l', L, ls); return p
def feet(p, l=F0, r=F0):
    for g, f in zip(LEGS, (l, r)):
        m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + Vector(f[:3]), g['bend'], last=g['f'], last_pose=rx(f[3]))
    return p
def ears(l, r=None, back=0, tl=0, tr=None):
    """Degrees up of each ear, sweep back, extra bend of the tips."""
    r = l if r is None else r; tr = tl if tr is None else tr
    return {'ear_l': rz(back) * ry(-l), 'ear_r': rz(-back) * ry(r), 'eartip_l': rz(back * .5) * ry(-tl), 'eartip_r': rz(-back * .5) * ry(tr)}
def brows(a, up=0): return {'brow_l': ry(a) * move(0, 0, up), 'brow_r': ry(-a) * move(0, 0, up)}          # a>0: worried is minus, angry is plus

SPRING = [('ear_l', .07, .55), ('ear_r', .07, .55), ('eartip_l', .13, .45), ('eartip_r', .13, .45), ('tuft', .10, .7), ('nosetip', .07, .5), ('sack', .10, .35), ('loot', .13, .3),
          ('scarf', .10, .7), ('flap_f', .08, .55), ('flap_b', .10, .6), ('flask', .10, .6)]
def loose(fn, secs, loop):
    """Ears, nose, sack, scarf and rags trail behind: each turns a part of the way to where it was a moment ago."""
    def g(t):
        p = fn(t); now = m.deltas(p); old = {}
        for lag in {s[1] for s in SPRING}:
            u = t - lag / secs; old[lag] = m.deltas(fn(u % 1.0 if loop else max(u, 0.0)))
        for b, lag, k in SPRING:
            h, tip, par = m.bones[b]; v1 = (now[b] @ tip) - (now[b] @ h); v0 = (old[lag][b] @ tip) - (now[b] @ h)
            if v1.length < .02 or v0.length < 1e-4: continue
            q = v1.rotation_difference(v0); a = clamp(q.angle * k, 0, .75); q = Quaternion(q.axis, a) if q.angle > 1e-4 else Quaternion()
            d = now[par].to_quaternion(); p[b] = Pose(d.inverted() @ q @ d) * p.get(b, Pose())
        return p
    return g
def clip(name, secs, fn, speed=None): m.clip(name, secs, loose(fn, secs, name in LOOPS), speed)

# ================================================== clips
def idle(t):
    w, b = wave(t), wave(t, 0, 3); look = track(t, (0, 0), (.10, 0), (.16, 30), (.32, 26), (.38, -28), (.54, -24), (.60, 0), (1, 0))
    he = abs(wave(t, 0, 8)) * bump(t, .38, .46, .56); flip = track(t, (0, 0), (.64, 0), (.80, -360), (1, -360)); up = bump(t, .60, .70, .86)
    tap = 20 * max(0, wave(t, 0, 8)) * bump(t, .74, .84, .98)
    p = {'hips': move(.022 * w, 0, -.014 + .010 * b) * ry(-3 * w), 'chest': rx(1.5 * b + 6 * he) * ry(4 * w) * rz(look * .25), 'head': rz(look) * ry(-look * .3 - 2 * w) * rx(-2 * b + 5 * he),
         'jaw': rx(-3 - 11 * he), 'nose': rx(5 * wave(t, 0, 6) * bump(t, .14, .22, .34)), 'knife': rx(flip), 'fingers': rx(14 * wave(t, 0, 6)),
         'lids': size(max(bump(t, .115, .14, .165), bump(t, .345, .37, .395), bump(t, .57, .59, .61)))}
    p = merge(p, ears(6 * w + 24 * bump(t, .14, .20, .32), -6 * w + 26 * bump(t, .36, .42, .54) - 16 * bump(t, .66, .70, .76)), brows(5 * wave(t, .2), .012 * bump(t, .12, .2, .34)))
    arms(p, (-.30, -.13 - .03 * up, .37 + .07 * up + .008 * b, 0, 0, 6 * w), (.29 + .01 * w, -.12, .37 + .012 * wave(t, .2, 3), 8 + 8 * wave(t, .1, 3), 0, -14))
    return feet(p, r=(0, 0, 0, tap))

def walk(t):
    c, w = cos(2 * pi * t), wave(t)
    p = {'hips': move(.028 * w, 0, -.030 - .018 * cos(4 * pi * (t - .07))) * rx(-7) * ry(-7 * w) * rz(9 * c), 'chest': rx(-5) * ry(9 * w) * rz(-17 * c), 'head': rx(9 + 4 * wave(t, .1, 2)) * ry(-4 * w) * rz(9 * c), 'jaw': rx(-4)}
    p = merge(p, ears(9 * wave(t, .1, 2), None, 10), brows(5))
    arms(p, (-.30, -.13 - .09 * c, .40 + .02 * c, 8, 0, 10), (.31, -.05 + .13 * c, .39 - .03 * c, 20 - 25 * c, 0, 0))
    return m.step(p, t, LEGS, .36, .11, .6)
def run(t):
    c, w = cos(2 * pi * t), wave(t)
    p = {'hips': move(.015 * w, -.02, -.035 - .040 * cos(4 * pi * (t - .12))) * rx(-16) * ry(-5 * w) * rz(12 * c), 'chest': rx(-13) * ry(6 * w) * rz(-24 * c), 'head': rx(27 + 5 * wave(t, .1, 2)) * rz(12 * c), 'jaw': rx(-15)}
    p = merge(p, ears(6 + 12 * wave(t, .1, 2), None, 30, -4), brows(8), {'scarf': rx(-38), 'flap_b': rx(-34), 'tuft': rx(20)})
    arms(p, (-.32, -.10 - .17 * c, .47 - .05 * c, 15 - 20 * c, 0, 14), (.36, .02 + .20 * c, .50 - .02 * c, 45 - 40 * c, 0, 0))
    return m.step(p, t, LEGS, .50, .15, .42)

def flurry(t):
    tw = track(t, (0, 0), (.16, -38), (.27, 26), (.35, 34), (.46, -24), (.56, -36), (.67, 24), (.78, 20), (1, 0))
    y = track(t, (0, 0), (.16, .05), (.27, -.06), (.35, -.05), (.46, -.09), (.56, .02), (.67, -.17), (.78, -.16), (1, 0)); z = track(t, (0, -.01), (.16, -.07), (.27, -.03), (.46, -.05), (.56, -.10), (.67, -.06), (1, -.01))
    R = track(t, (0, R0), (.16, (-.44, .06, .74, 40, 0, -70)), (.26, (-.24, -.38, .60, 26, 0, -10)), (.34, (.10, -.30, .46, 8, 0, 78)), (.38, (.10, -.27, .50, 0, 0, 84)), (.46, (-.18, -.42, .58, 26, 0, 0)),
              (.52, (-.42, -.16, .62, 20, 0, -75)), (.58, (-.34, .12, .50, 0, 0, -8)), (.67, (-.13, -.43, .74, 34, 0, -16)), (.78, (-.14, -.41, .72, 28, 0, -14)), (1, R0))
    L = track(t, (0, L0), (.16, (.24, -.28, .52, 40, 0, -30)), (.27, (.42, .05, .55, 30, 0, 20)), (.46, (.36, -.20, .56, 40, 0, 0)), (.67, (.44, .16, .66, 60, 0, 30)), (.8, (.42, .10, .62, 50, 0, 20)), (1, L0))
    yell = bump(t, .10, .27, .40) + bump(t, .38, .46, .56) + bump(t, .58, .67, .92)
    p = {'hips': move(0, y, z) * rx(track(t, (0, 0), (.16, 5), (.27, -8), (.56, 4), (.67, -17), (.8, -14), (1, 0))) * rz(tw * .35), 'chest': rz(tw * .8) * rx(-6 * yell), 'head': rz(-tw * .9) * rx(11 * yell), 'jaw': rx(-22 * yell)}
    p = merge(p, ears(track(t, (0, 0), (.16, -12), (.28, 18), (.56, -14), (.68, 10), (1, 0)), None, 24 * bump(t, .05, .5, 1)), brows(12 * bump(t, .05, .4, 1)))
    a, b, c = bump(t, .20, .28, .38), bump(t, .40, .47, .56), bump(t, .60, .68, .80)
    if a > .02 or b > .02:
        k = ramp(t, .20, .34) if a > b else ramp(t, .40, .52)
        p['trail'] = move(0, -.05, .02 if a > b else -.02) * (rz(lerp(-55, 50, k)) * ry(16) if a > b else rz(lerp(50, -55, k)) * ry(14)) * size(max(a, b))
    arms(p, R, L)
    if c > .02: p['jab'] = move(*(m.point(p, 'knife', (-.30, -.42, .34)) - Vector((0, -.50, .58)))) * size(c)
    s, bk = ramp(t, .57, .66), ramp(t, .82, .95); lift = bump(t, .57, .615, .67) + .7 * bump(t, .82, .885, .95)
    return feet(p, r=(0, -.17 * s * (1 - bk), .07 * lift, 14 * lift))

def throw(t):
    tw = track(t, (0, 0), (.14, 16), (.38, 46), (.52, -36), (.64, -40), (.84, 0), (1, 0)); y = track(t, (0, 0), (.38, .08), (.52, -.12), (.64, -.13), (.88, 0), (1, 0))
    L = track(t, (0, L0), (.13, (.27, -.10, .47, 0, 0, -40)), (.38, (.36, .17, .90, 165, 0, 0)), (.42, (.35, .16, .93, 160, 0, 0)), (.51, (.17, -.36, .90, 75, 0, 0)), (.62, (-.02, -.33, .46, -20, 0, -30)), (.80, (.24, -.18, .44, 0, 0, -20)), (1, L0))
    R = track(t, (0, R0), (.38, (-.24, -.36, .62, 30, 0, -12)), (.52, (-.42, .06, .50, 10, 0, -30)), (.68, (-.40, .04, .50, 10, 0, -25)), (1, R0)); he = abs(wave(t, 0, 9)) * bump(t, .68, .80, .99)
    p = {'hips': move(0, y, track(t, (0, -.01), (.16, -.06), (.38, -.02), (.52, -.07), (.66, -.09), (1, -.01))) * rx(track(t, (0, 0), (.14, -5), (.38, 13), (.52, -16), (.66, -20), (.86, 0), (1, 0))) * rz(tw * .35),
         'chest': rz(tw * .8) * rx(5 * he), 'head': rz(-tw * .95) * rx(8 * bump(t, .4, .55, .8) + 7 * he), 'jaw': rx(-20 * bump(t, .40, .53, .72) - 13 * he),
         'flask': size(max(1 - ramp(t, .10, .15), ramp(t, .86, .98)))}
    p = merge(p, ears(track(t, (0, 0), (.38, 22), (.54, -16), (.72, 14), (1, 0)), None, 12 * bump(t, .4, .55, .8)), brows(10 * bump(t, .1, .4, .8)))
    if .11 < t < .515: p['bottle'] = size(ramp(t, .10, .16))
    arms(p, R, L)
    up = bump(t, .16, .38, .52); s = ramp(t, .38, .51) * (1 - ramp(t, .74, .90))
    return feet(p, r=(0, -.05 * up - .19 * s, .15 * up + .05 * bump(t, .74, .82, .90), 25 * up))

def whistle(t):
    k = ramp(t, .02, .26) * (1 - ramp(t, .60, .70)); blow = ramp(t, .37, .42) * (1 - ramp(t, .58, .64)); suck = bump(t, .12, .34, .43); sh = wave(t, 0, 16) * blow
    war = ramp(t, .62, .72) * (1 - ramp(t, .88, 1)); hop = bump(t, .64, .72, .80)
    hand = tuple(lerp(a, b, k) for a, b in zip(L0, (.215, -.35, .775, 62, 0, -92)))
    R = track(t, (0, R0), (.34, (-.42, .02, .52, 0, 0, -30)), (.45, (-.44, .08, .60, 10, 0, -40)), (.60, (-.44, .06, .58, 10, 0, -40)), (.72, (-.27, -.05, 1.12, 80, 0, 0)), (.80, (-.25, -.12, 1.12, 70, 0, 0)), (.87, (-.24, -.38, .74, 5, 0, 0)), (1, R0))
    p = {'hips': move(0, .05 * suck - .06 * blow, -.012 - .05 * suck - .04 * blow + .11 * hop) * rx(10 * suck - 9 * blow), 'chest': rx(13 * suck - 13 * blow + 6 * war) * size(1 + .09 * suck - .04 * blow),
         'head': rx(12 * suck + 13 * blow + 9 * war) * rz(2.5 * sh + 12 * war * wave(t, 0, 4)), 'jaw': rx(-4 - 6 * blow - 24 * war), 'nose': rx(14 * blow + 4 * sh), 'lids': size(.98 * suck if suck > .15 else .001)}
    p = merge(p, ears(-26 * suck + 46 * blow + 3 * sh + 10 * war, None, 10 * suck, 14 * blow), brows(-10 * suck + 10 * war, .014 * blow))
    if .40 < t < .70: p['ring'] = size(.4 + 1.9 * ((t - .40) / .30) ** .7)
    for n, t0 in (('toot', .40), ('toot2', .49)):
        u = (t - t0) / .15
        if 0 < u < 1: p[n] = move(0, -.08 - .42 * u, .02) * size((.55 + 1.6 * u) * (1 if u < .75 else (1 - u) * 4))
    hunch(p); arm(p, '_r', R); arm(p, '_l', hand, 'head' if k > .5 else 'chest', bend=(.9, .1, -.5))
    return feet(p, (0, 0, .11 * hop, 0), (0, 0, .11 * hop, -10 * hop))

def hit(t):
    k = bump(t, 0, .24, 1)
    p = {'hips': move(.02 * k, .08 * k, -.05 * k) * rx(10 * k), 'chest': rx(20 * k) * rz(-20 * k), 'head': rx(20 * k) * rz(-26 * k) * ry(12 * k), 'jaw': rx(-26 * k), 'lids': size(ramp(k, .3, .7))}
    p = merge(p, ears(34 * k, -14 * k, -18 * k), brows(-16 * k))
    arms(p, tuple(lerp(a, b, k) for a, b in zip(R0, (-.46, -.12, .66, 40, 0, -50))), tuple(lerp(a, b, k) for a, b in zip(L0, (.46, -.16, .74, 90, 0, 30))))
    return feet(p, r=(0, .06 * k, 0, 0))

def lying(t):
    """Flat on the face, chin on the floor, the sack on top."""
    kick = bump(t, .70, .77, .86) + .45 * bump(t, .86, .90, .95); jolt = bump(t, .59, .64, .72)
    p = {'root': rx(-90) * move(0, .28, .125 + .05 * jolt), 'chest': rx(4), 'head': rx(80) * rz(16) * move(0, .02, .0), 'jaw': rx(-7), 'lids': size(1), 'sack': rx(-12 + 14 * jolt) * rz(8),
         'leg_l': ry(-8), 'leg_r': rx(5) * ry(10), 'shin_r': rx(-75 * kick), 'foot_l': rx(-50) * rz(-25), 'foot_r': rx(-50) * rz(25), 'flap_f': rx(-10), 'scarf': rx(-8), 'flask': size(.9), 'nosetip': rx(12)}
    p = merge(p, ears(-26 + 34 * jolt, -22 + 34 * jolt, 0, -12), brows(-14))
    return arms(p, (-.42, -.035, .84, 88, 0, 24), (.44, -.02, .80, 100, 0, -30), bent=False)
def death(t):
    r = bump(t, 0, .10, .26); w = wave(t, 0, 5) * bump(t, .10, .24, .44); k = track(t, (0, 0), (.34, 0), (.47, .25), (.60, 1), (1, 1))
    p = {'hips': move(.04 * w, .07 * r, -.02 - .05 * ramp(t, .1, .3)) * rx(12 * r) * ry(9 * w), 'chest': rx(18 * r) * ry(9 * w), 'head': rx(22 * r + 6) * rz(26 * w) * ry(-14 * w), 'jaw': rx(-22), 'lids': size(ramp(t, .12, .3))}
    if t < .6: p = merge(p, ears(30 * r - 20 * ramp(t, .15, .35)), brows(-14))
    a = ramp(t, 0, .12)
    arms(p, tuple(lerp(x, y, a) for x, y in zip(R0, (-.44, -.10 + .05 * w, .70, 30, 0, -40))), tuple(lerp(x, y, a) for x, y in zip(L0, (.44, -.10 - .05 * w, .72, 60, 0, 30))))
    q = blend(feet(p, r=(0, .05 * a, 0, 0)), lying(t), k); q['root'] = move(0, 0, .16 * bump(k, 0, .35, 1)) * q['root']; return q

def sleep(t):
    b = .5 - .5 * cos(2 * pi * t); sn = bump(t, .08, .45, .62); bl = ramp(t, .5, .93) * (1 - ramp(t, .95, .985)); tw = wave(t, 0, 6) * bump(t, .62, .70, .80)
    p = {'hips': move(0, .06, -.245) * rx(24), 'chest': rx(10 - 3 * b) * size(1 + .035 * b), 'head': rx(-40 + 10 * b) * ry(-22) * rz(-12), 'jaw': rx(-6 - 16 * sn), 'lids': size(1), 'nosetip': rx(4 * wave(t, 0, 3) * sn),
         'sack': rx(-2) * move(0, .03, .05), 'flap_f': rx(42), 'flap_b': rx(75), 'flask': rx(-20), 'bubble': size(.15 + 1.5 * bl if bl > .02 else .001)}
    p = merge(p, ears(-34 + 5 * b, -40 + 5 * b + 9 * tw, 14, -14), brows(-8))
    arms(p, (-.33, -.13, .37, -30, 0, -50), (.13, -.17, .51, 0, 0, -65), bent=False)
    for s, k, g in (('_l', 1, (.22, -.30, .10)), ('_r', -1, (-.27, -.24, .085))):
        m.reach(p, 'leg' + s, 'shin' + s, g, (.75 * k, 0, 1), last='foot' + s, last_pose=rz(24 * k) * rx(48 + (8 * tw if k < 0 else 0)))
    return p

def eat(t):
    rip = track(t, (0, 0), (.10, 0), (.24, 1), (.34, 0), (1, 0)); ch = abs(wave(t, 0, 3)) * ramp(t, .30, .38) * (1 - ramp(t, .84, .92)); at = 1 - bump(t, .10, .5, .95); sway = wave(t)
    p = {'hips': move(.01 * sway, .02, -.10 + .012 * ch) * rx(-7) * ry(3 * sway), 'chest': rx(-7 + 9 * rip) * rz(-7), 'head': rx(-6 + 22 * rip + 4 * ch) * rz(8 + 18 * (1 - at) + 10 * rip), 'jaw': rx(-15 * (1 - ramp(t, .02, .10)) - 17 * ch - 15 * ramp(t, .92, 1)),
         'meat': rx(0) * size(1), 'lids': size(bump(t, .08, .2, .32))}
    p = merge(p, ears(8 * ch + 16 * rip, 8 * ch + 16 * bump(t, .5, .6, .75)), brows(8 * at))
    arms(p, (-.27, -.24, .42, 30, 0, 10), (lerp(.17, .085, at), lerp(-.34, -.325, at) - .02 * rip, lerp(.60, .715, at) - .03 * rip, 62, 0, -24), ls='head')
    return feet(p, (.02, 0, 0, 0), (-.02, 0, 0, 0))

COIN = Vector((0, 0, .03))
def work(t):
    """Picks a coin off the floor, bites it, and over the shoulder it goes."""
    dn = bump(t, .0, .14, .32); bite = ramp(t, .28, .38) * (1 - ramp(t, .54, .62)); ch = abs(wave(t, 0, 10)) * bump(t, .38, .45, .54); fling = bump(t, .58, .68, .86)
    p = {'hips': move(.03 * dn, -.03 * dn, -.012 - .15 * dn - .02 * fling) * rx(-26 * dn + 5 * fling), 'chest': rx(-24 * dn + 6 * fling) * rz(-14 * dn + 22 * fling), 'head': rx(26 * dn + 5 * ch) * rz(-14 * bite + track(t, (0, 0), (.62, 0), (.70, 40), (.82, 36), (.88, -30), (.95, -26), (1, 0))) * ry(12 * bite),
         'jaw': rx(-14 * bite * (1 - ch) - 14 * fling), 'sack': rx(9 * bump(t, .80, .84, .92)), 'loot': move(0, 0, .03 * bump(t, .80, .83, .90)), 'lids': size(.001)}
    p = merge(p, ears(10 * bite + 26 * fling - 10 * dn, 22 * bump(t, .84, .9, .99) + 10 * bite), brows(6 * dn - 8 * bite, .012 * bite))
    L = track(t, (0, (.30, -.20, .36, 10, 0, -10)), (.14, (.20, -.36, .36, 0, 0, -10)), (.36, (.19, -.35, .74, 62, 0, -80)), (.54, (.19, -.35, .74, 62, 0, -80)), (.60, (.24, -.30, .66, 60, 0, -30)), (.68, (.22, .02, 1.06, 150, 0, 0)), (.78, (.26, -.02, 1.02, 130, 0, 0)), (1, (.30, -.20, .36, 10, 0, -10)))
    arms(p, (-.33, -.10 + .10 * dn, .39 + .04 * dn, 6, 0, -12), L)
    hold = m.point(p, 'hand_l', (.30, -.27, .21)); hold.z = max(hold.z, .03); to = m.point(p, 'sack', (0, .24, .88)); u = clamp((t - .67) / .14)
    floor = Vector((hold.x, hold.y, .03))
    if t < .14: c, q = floor, Pose()
    else: c, q = hold.lerp(to, u) + Vector((0, 0, .75 * u * (1 - u) * 2)), rx(80 * ramp(t, .15, .3) + 720 * u)
    p['coin'] = move(*(c - COIN)) * q * size(ramp(t, 0, .05)) if t < .82 else move(*(floor - COIN)) * size(.001)
    return feet(p, (.03, 0, 0, 0), (-.02, .02, 0, 0))

def carried(t):
    s, k, j = wave(t), wave(t, 0, 2), wave(t, .25, 2); a = 8 * s
    p = {'root': move(-1.05 * sin(math.radians(a)), .02 * k, .36) * ry(a) * rz(14 * wave(t, .2)), 'hips': rx(6 * k) * rz(10 * k), 'chest': rx(9) * rz(-12 * k), 'head': rx(-4 + 5 * j) * rz(20 * s), 'jaw': rx(-20 - 8 * k), 'flap_f': rx(8 * k)}
    p = merge(p, ears(30 + 8 * k, 30 - 8 * k, 0, 10), brows(-8 - 6 * k))
    arms(p, (-.36, -.16 - .12 * j, .88 + .16 * k, 45 + 35 * k, 0, 14), (.38, -.12 + .16 * j, .86 - .16 * k, 100 - 30 * k, 0, 0))
    for sd, x, f in (('_l', 1, 0), ('_r', -1, .5)):
        c, u = cos(2 * pi * (2 * t + f)), sin(2 * pi * (2 * t + f)); d = m.deltas(p, 'hips')['hips']
        m.reach(p, 'leg' + sd, 'shin' + sd, d @ Vector((.17 * x, -.04 - .17 * c, .085 + .08 * u)), d.to_3x3() @ Vector((.7 * x, -.9, 0))); p['foot' + sd] = rx(-24 + 18 * u)
    return p

def cheer(t):
    """A jig from foot to foot while the ears try to fly."""
    w, c = wave(t), wave(t, .25); j = abs(w); l, r = max(0, w), max(0, -w); fl = wave(t, 0, 4)
    p = {'hips': move(-.05 * w, 0, -.05 + .13 * j) * ry(12 * w) * rz(16 * c), 'chest': ry(-10 * w) * rx(7), 'head': ry(16 * w) * rx(9 + 6 * wave(t, 0, 2)) * rz(-8 * c), 'jaw': rx(-22 - 8 * wave(t, 0, 2)), 'loot': move(0, 0, .04 * j), 'lids': size(ramp(j, .55, .8))}
    p = merge(p, ears(10 + 34 * fl, None, 0, 12 * fl), brows(-10, .012))
    arms(p, (-.31, -.10, 1.06 + .09 * w, 90 + 28 * w, 0, 0), (.33, -.08, 1.02 - .10 * w, 165 - 20 * w, 0, 0))
    base = .055 * j
    return feet(p, (.03, -.12 * l, base + .19 * l, 20 * l), (-.03, -.12 * r, base + .19 * r, 20 * r))

def spawn(t):
    """A sack lies there. It wriggles. Out he pops, with everything in it."""
    b = ramp(t, .37, .50); z = track(t, (0, 0), (.40, 0), (.56, .52), (.70, 0), (1, 0)); air = bump(t, .38, .56, .70); sq = bump(t, .67, .74, .90); sh = wave(t, 0, 9) * bump(t, .76, .84, .97)
    p = {'hips': move(0, 0, z * .9 - .12 * sq - (1 - b) * .12 - .01) * rz(-360 * ramp(t, .38, .68)) * size(max(b, .001)), 'chest': rx(10 * air - 16 * sq), 'head': rx(10 * air + 8 * sq) * rz(24 * sh), 'jaw': rx(-22 * air - 10 * bump(t, .74, .84, 1))}
    p = merge(p, ears(40 * air - 24 * sq + 10 * sh, 40 * air - 24 * sq - 10 * sh), brows(8 * sq))
    arms(p, tuple(lerp(x, y, air) for x, y in zip(R0, (-.36, -.10, 1.02, 80, 0, 0))), tuple(lerp(x, y, air) for x, y in zip(L0, (.38, -.08, 1.0, 150, 0, 0))))
    if t < .40:
        g = 1 - ramp(t, .30, .42); w = wave(t, 0, 9) * ramp(t, .04, .30)
        p['bag'] = move(0, 0, .10 * bump(t, .16, .22, .28)) * ry(11 * w) * rx(7 * wave(t, .2, 7) * ramp(t, .1, .3)) * size(1 + .06 * w, 1 + .06 * w, (1 - .08 * w) * (1 - .25 * bump(t, .30, .37, .42)))
    elif t < .86:
        f = ramp(t, .40, .54); p['bag'] = size((1 + .45 * f) * (1 - ramp(t, .74, .86)), (1 + .45 * f) * (1 - ramp(t, .74, .86)), 1 - .93 * f)
    if t < .70:                                                                  # legs hang from the hips while he flies
        d = m.deltas(p, 'hips')['hips']
        for sd, x in (('_l', 1), ('_r', -1)):
            y = m.bones['shin' + sd][1]; p['leg' + sd] = rx(26 * air * x); p['shin' + sd] = rx(-34 * air); p['foot' + sd] = rx(-10 * air)
        q = feet(dict(p)); return blend(p, q, ramp(t, .64, .70))
    return feet(p)

clip('idle', 3.4, idle)
clip('walk', .66, walk, speed=.36 / (.6 * .66)); clip('run', .42, run, speed=.50 / (.42 * .42))
clip('attack_a', 1.1, flurry); clip('attack_b', 1.2, throw); clip('special', 1.8, whistle)
clip('hit', .5, hit); clip('death', 1.7, death); clip('sleep', 3.2, sleep); clip('eat', 1.6, eat); clip('work', 2.4, work)
clip('carried', 1.1, carried); clip('cheer', 1.0, cheer); clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Knife flurry', 'melee', [.30, .51, .74], 1.0, '#c4e87a', about='Two quick slashes and a stab with a long step.')
m.attack('attack_b', 'Stolen bottle', 'projectile', .61, 6.5, POISON, damage='poison', radius=1.0, effect='poison', bone='hand_l', at=(.30, -.25, .26), about='Breaks on the floor and leaves a green stink.')
m.attack('special', 'Gang whistle', 'area', .74, 5.0, '#ffc83c', damage='none', radius=5.0, effect='rally', bone='head', at=(0, -.42, .83), about='Two fingers in the mouth: every goblin nearby gets quicker and braver.')
m.done()
