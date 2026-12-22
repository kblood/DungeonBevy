"""Ironhusk: an empty suit of plate, held together by blue smoke. Its own helmet hangs from the belt: there is no head to put it on."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import forge
from forge import *

STEEL, DARK, RUST, CLOTH, CLOTH2 = '#59628c', '#2c2c46', '#c65a20', '#7a30a4', '#43195f'
SMOKE, WISP, CORE, MOSS, HIDE, EDGE = '#2468d8', '#55c4ff', '#f2ffff', '#6d8f3c', '#4a2f22', '#a9b0c4'
m = Model('ironhusk', 'Ironhusk', height=2.2, side='dungeon', about='A suit of armour that forgot to stop fighting.')

# ---- bones. The sword is a child of the chest and both hands reach for its grip, so it can be aimed freely.
G = Vector((0, -.45, 1.10))                                             # the right hand's place on the grip
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .92), (0, 0, 1.08), 'root')
m.bone('waist', (0, 0, 1.04), (0, 0, 1.14), 'hips')
m.bone('chest', (0, 0, 1.15), (0, 0, 1.55), 'hips')
m.bone('head', (0, 0, 1.66), (0, -.02, 1.94), 'chest')
m.bone('smoke2', (0, .02, 1.98), (0, .07, 2.12), 'head')
m.bone('smoke3', (0, .07, 2.12), (0, .17, 2.26), 'smoke2')
m.bones_lr('pauldron', (.27, 0, 1.62), (.50, 0, 1.64), 'chest')
m.bones_lr('arm', (.37, 0, 1.56), (.47, .05, 1.22), 'chest')
m.bones_lr('elbow', (.47, .05, 1.22), (.55, .10, 1.22), 'arm')
m.bones_lr('fore', (.47, .05, 1.22), (.47, -.10, .90), 'arm')
m.bones_lr('hand', (.47, -.10, .90), (.47, -.12, .78), 'fore')
m.bones_lr('leg', (.17, 0, .90), (.20, -.08, .50), 'hips')
m.bones_lr('knee', (.20, -.08, .50), (.20, -.18, .50), 'leg')
m.bones_lr('shin', (.20, -.08, .50), (.20, .02, .10), 'leg')
m.bones_lr('foot', (.20, .02, .10), (.20, -.22, .05), 'shin')
m.bone('sword', G, G + Vector((0, 0, .4)), 'chest')
m.bone('tab', (0, -.23, .92), (0, -.25, .68), 'hips')
m.bone('tab2', (0, -.25, .68), (0, -.25, .42), 'tab')
m.bone('cape', (.10, .25, 1.60), (.10, .29, 1.25), 'chest')
m.bone('cape2', (.10, .29, 1.25), (.10, .31, .90), 'cape')
m.bone('cape3', (.10, .31, .90), (.10, .32, .55), 'cape2')
m.bone('helm', (-.31, -.10, .93), (-.34, -.12, .66), 'hips')
m.bone('trail', G, G + Vector((0, .2, 0)), 'sword', hidden=True)
m.bone('rubble', (0, -1.75, 0), (0, -1.75, .2), 'root', hidden=True)
m.bone('ram', (.52, 0, 1.60), (.75, 0, 1.60), 'pauldron_l', hidden=True)
m.bone('ring', (0, 0, .25), (0, 0, .5), 'root', hidden=True)
m.bone('jar', (.47, -.10, .90), (.47, -.10, 1.05), 'hand_l', hidden=True)
m.bone('spark', (.47, -.10, .80), (.47, -.10, .70), 'hand_l', hidden=True)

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

# ---- torso: a hollow shell
m.tube([(0, 0, 1.09), (0, 0, 1.16), (0, -.01, 1.32), (0, -.02, 1.48), (0, 0, 1.62), (0, 0, 1.68)],
       [(.24, .19), (.27, .21), (.34, .26), (.40, .28), (.35, .24), (.24, .20)], '#454c74', 'chest', seg=10, color2='#8f99bd', metal=True)
m.tube([(0, -.21, 1.10), (0, -.31, 1.32), (0, -.31, 1.48), (0, -.22, 1.64)], [(.03, .02), (.055, .03), (.05, .03), (.02, .02)], EDGE, 'chest', seg=4, metal=True)   # keel
m.tube([(-.10, -.285, 1.60), (-.17, -.285, 1.52), (-.12, -.305, 1.45), (-.21, -.275, 1.36), (-.17, -.265, 1.28)], [.006, .02, .016, .018, .004], WISP, 'chest', seg=4, glow=3)      # crack
ring('chest', (0, 0, 1.12), .265, .035, RUST, seg=10, squash=.80, metal=True)
m.lathe('chest', (0, 0, 1.60), [(.20, 0), (.27, .05), (.30, .13), (.26, .13), (.16, .03)], DARK, seg=10, squash=.88, metal=True)
ring('chest', (0, 0, 1.735), .285, .028, RUST, seg=10, squash=.88, metal=True)
m.tube([(0, 0, .96), (0, 0, 1.06), (0, 0, 1.16)], [(.17, .13), (.13, .10), (.18, .14)], SMOKE, 'waist', seg=8, glow=1.6)
m.lathe('hips', (0, 0, .82), [(.20, 0), (.30, .02), (.27, .13), (.21, .18)], DARK, seg=10, squash=.78, metal=True)
ring('hips', (0, 0, .955), .265, .035, HIDE, seg=10, squash=.80)
m.box('hips', (0, -.225, .955), (.15, .05, .11), RUST, metal=True)
m.ball('hips', (0, -.25, .955), (.04, .02, .03), WISP, seg=6, rings=3, glow=2)
# ---- smoke for a head
m.tube([(0, 0, 1.60), (0, -.01, 1.72), (0, -.03, 1.85), (0, -.02, 1.97), (0, .02, 2.06)], [.13, .20, .215, .16, .09], SMOKE, 'head', seg=10, glow=1.3)
m.tube([(0, -.01, 1.96), (0, .03, 2.08), (0, .10, 2.20), (0, .22, 2.30)], [.165, .115, .06, .008], '#3f8ff0', ['head', 'smoke2', 'smoke3'], seg=7, glow=1.6)
m.tube([(.13, .06, 1.84), (.21, .10, 1.96), (.20, .15, 2.08), (.26, .20, 2.17)], [.09, .06, .035, .005], WISP, ['head', 'smoke2'], seg=5, glow=2)
m.tube([(-.13, .08, 1.80), (-.22, .14, 1.90), (-.21, .20, 2.00), (-.27, .26, 2.06)], [.09, .06, .03, .005], WISP, ['head', 'smoke2'], seg=5, glow=2)
m.ball('head', (.085, -.205, 1.885), (.08, .035, .043), CORE, seg=8, rings=5, rot=ry(-24), glow=6, mirror=True)
m.tube([(-.13, -.185, 1.80), (-.08, -.225, 1.755), (-.04, -.235, 1.785), (0, -.24, 1.75), (.04, -.235, 1.785), (.08, -.225, 1.755), (.13, -.185, 1.80)], [.006, .022, .022, .022, .022, .022, .006], '#050a1c', 'head', seg=4)
# ---- shoulders: left one spiked for ramming, right one worn flat by the sword
m.ball('pauldron_l', (.42, 0, 1.62), (.23, .24, .19), STEEL, seg=9, rings=5, rot=ry(18), metal=True)
m.lathe('pauldron_l', (.45, 0, 1.50), [(.20, 0), (.225, .02), (.20, .09)], RUST, seg=8, rot=ry(18), metal=True)
for x, y, z, tx, ty, tz in ((.46, 0, 1.78, .60, 0, 2.02), (.58, -.10, 1.68, .80, -.16, 1.84), (.58, .10, 1.68, .80, .16, 1.84)): m.spike('pauldron_l', (x, y, z), (tx, ty, tz), .06, RUST, seg=6, metal=True)
m.ball('pauldron_r', (-.42, 0, 1.60), (.22, .24, .17), STEEL, seg=9, rings=5, rot=ry(-14), metal=True)
m.lathe('pauldron_r', (-.45, 0, 1.49), [(.20, 0), (.225, .02), (.20, .09)], RUST, seg=8, rot=ry(-18), metal=True)
m.box('pauldron_r', (-.42, 0, 1.755), (.26, .34, .06), HIDE, rot=ry(-10))
m.ball('pauldron_r', (-.34, .17, 1.71), (.10, .09, .05), MOSS, seg=7, rings=4, jitter=.015)
m.ball('pauldron_l', (.36, .19, 1.70), (.12, .08, .06), MOSS, seg=7, rings=4, jitter=.015)
m.tube([(.20, .22, 1.52), (.28, .52, 1.68)], [.012, .012], '#c9a066', 'chest', seg=5)                      # a hero's arrow, still in its back
m.plate('chest', [(-.05, -.09), (.05, -.09), (.05, .05), (0, .10), (-.05, .05)], .02, '#e8453c', at=(.283, .53, 1.69), rot=rx(62) * rz(20))
# ---- arms
m.tube([(.38, 0, 1.52), (.42, .02, 1.40), (.46, .04, 1.29)], [.085, .105, .09], STEEL, 'arm_l', seg=7, mirror=True, metal=True)
m.ball('elbow_l', (.47, .05, 1.22), .085, WISP, seg=6, rings=4, glow=1.8, mirror=True)
m.spike('fore_l', (.50, .10, 1.21), (.57, .24, 1.25), .065, RUST, mirror=True, seg=5, metal=True)
m.tube([(.47, .02, 1.17), (.47, -.02, 1.08), (.47, -.07, .97), (.47, -.085, .93)], [.10, .125, .095, .115], RUST, 'fore_l', seg=7, mirror=True, metal=True)
m.box('hand_l', (.47, -.10, .90), (.20, .21, .20), DARK, bevel=.3, mirror=True, metal=True)
m.box('hand_l', (.50, -.21, .90), (.15, .06, .19), STEEL, bevel=.3, mirror=True, metal=True)
m.spike('hand_l', (.37, -.05, .90), (.40, -.24, .95), .055, STEEL, seg=5, mirror=True, metal=True)
# ---- legs
m.tube([(.17, 0, .86), (.18, -.03, .74), (.195, -.06, .58)], [.125, .13, .095], DARK, 'leg_l', seg=7, mirror=True, metal=True)
m.box('leg_l', (.22, -.13, .76), (.23, .05, .25), STEEL, rot=rz(14) * rx(-6), taper=1.1, mirror=True, metal=True)
m.ball('knee_l', (.20, -.07, .50), .09, WISP, seg=6, rings=4, glow=1.8, mirror=True)
m.ball('shin_l', (.20, -.15, .50), (.09, .06, .10), RUST, seg=6, rings=4, mirror=True, metal=True)
m.tube([(.20, -.06, .43), (.20, -.02, .32), (.20, .01, .16), (.20, .01, .11)], [.10, .125, .10, .13], RUST, 'shin_l', seg=7, mirror=True, metal=True)
m.box('foot_l', (.20, -.03, .07), (.24, .29, .14), DARK, bevel=.3, taper=.85, mirror=True, metal=True)
m.box('foot_l', (.20, -.19, .055), (.23, .18, .11), STEEL, bevel=.35, taper=.8, mirror=True, metal=True)
m.spike('foot_l', (.20, -.23, .045), (.20, -.38, .06), .06, RUST, mirror=True, metal=True)
# ---- cloth and the helmet
cloth(['tab', 'tab2'], [(0, -.235, .93, .13), (0, -.27, .74, .14), (0, -.27, .56, .15), (0, -.265, .42, .145)], CLOTH, cols=6, jag=.07, color2='#8a45b0')
m.plate('tab', [(0, -.075), (.055, 0), (0, .075), (-.055, 0)], .03, '#e0a43c', at=(0, -.283, .735))
cloth(['cape', 'cape2', 'cape3'], [(.10, .235, 1.66, .24), (.10, .30, 1.42, .30), (.10, .33, 1.12, .33), (.12, .34, .84, .33), (.13, .35, .60, .30)], CLOTH2, cols=6, bow=-.05, jag=.16, color2=CLOTH)
m.tube([(-.29, -.08, .95), (-.32, -.11, .84)], [.012, .012], RUST, 'helm', seg=4)
m.lathe('helm', (-.35, -.12, .64), [(.10, 0), (.13, .02), (.125, .12), (.08, .19), (.02, .225)], STEEL, seg=8, rot=ry(14), metal=True, color2=EDGE)
m.box('helm', (-.352, -.235, .725), (.17, .04, .03), '#0c0c16', rot=ry(14))
m.spike('helm', (-.24, -.12, .78), (-.14, -.13, .90), .035, '#d9cba4', seg=5); m.tube([(-.44, -.12, .74), (-.49, -.12, .76)], [.035, .025], '#d9cba4', 'helm', seg=5)   # one horn is broken off
# ---- greatsword: edge along Y, one bite taken out of it
m.tube([(0, -.45, z) for z in (1.27, 1.34, 1.60, 1.78, 1.83, 1.88, 2.12, 2.36, 2.52, 2.74)], [(a, .034) for a in (.085, .135, .135, .14, .10, .14, .145, .15, .155, .006)], EDGE, 'sword', seg=4, up=(0, 1, 0), metal=True, color2='#d5dcec')
m.tube([(0, -.45, 1.30), (0, -.45, 1.8), (0, -.45, 2.45)], [(.035, .040), (.03, .040), (.004, .036)], WISP, 'sword', seg=4, up=(0, 1, 0), glow=2.5)
m.tube([(0, -.76, 1.32), (0, -.66, 1.255), (0, -.45, 1.235), (0, -.24, 1.255), (0, -.14, 1.32)], [.02, .04, .055, .04, .02], RUST, 'sword', seg=6, metal=True)
m.tube([(0, -.45, .84), (0, -.45, 1.24)], [.032, .032], HIDE, 'sword', seg=6)
m.ball('sword', (0, -.45, .81), .055, RUST, seg=7, rings=5, metal=True); m.ball('sword', (0, -.45, 1.24), (.075, .05, .05), WISP, seg=6, rings=4, glow=3)
# ---- effect props
crescent('trail', G, 1.66, .75, 0, 105, WISP, glow=2.5); crescent('trail', G, 1.70, .28, 0, 80, CORE, glow=4)
for i in range(8):
    a = i * 2 * pi / 8; R = .34 + .07 * (i % 3); m.spike('rubble', (R * cos(a) * .7, -1.75 + R * sin(a), -.02), (R * cos(a) * 1.3, -1.75 + R * 1.9 * sin(a), .24 + .10 * (i % 2)), .10, '#56505e', seg=4)
for i, (x, r, g) in enumerate(((.98, .20, CORE), (.84, .33, WISP), (.70, .44, SMOKE))):
    m.tube([(x - .16, r * cos(a), 1.62 + r * sin(a)) if j % 2 else (x, .8 * r * cos(a), 1.62 + .8 * r * sin(a)) for j, a in enumerate([i * .5 + q * 2 * pi / 8 for q in range(9)])], .03, g, 'ram', seg=3, glow=3)
ring('ring', (0, 0, .25), 2.5, .07, WISP, seg=16, glow=3); ring('ring', (0, 0, .32), 2.15, .04, CORE, seg=14, glow=4)
for i in range(8):
    a = i * 2 * pi / 8; m.spike('ring', (2.3 * cos(a), 2.3 * sin(a), .2), (2.75 * cos(a + .15), 2.75 * sin(a + .15), .55), .11, SMOKE, seg=4, glow=2)
m.lathe('jar', (.47, -.10, .98), [(.05, 0), (.09, .03), (.09, .13), (.045, .17), (.045, .21), (.06, .22)], WISP, seg=6, glow=2.5); m.lathe('jar', (.47, -.10, .97), [(.07, 0), (.1, .02), (.1, .04)], RUST, seg=6, metal=True)
m.box('spark', (.47, -.10, .79), (.09, .16, .05), '#8d8792')
for i in range(6): m.spike('spark', (.47, -.10, .77), (.47 + .22 * sin(i * 1.9), -.10 + .20 * cos(i * 2.7), .77 + .10 * sin(i * 1.3) - .06), .014, '#ffd45a', seg=3, glow=5)

# ---- posing
HOME = {s: Vector(m.bones['shin' + s][1]) for s in ('_l', '_r')}
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
S0, LH0 = (-.47, -.44, 1.22, -6, -44, 0), (.58, -.10, .97)      # sword on the shoulder: grip x y z in the chest's rest space, yaw, tilt (0 up, 90 forward), roll
OFF = Vector((0, 0, -.19))                                   # second hand on the grip
def sq(yaw, tilt, roll): return rz(yaw) * rx(-tilt) * rz(roll)
def smoke(t, n=2, big=1.0, back=0.0):
    f = {'head': size(1.24 * big * (1 + .035 * wave(t, 0, n))), 'smoke2': ry(10 * wave(t, 0, n)) * rx(back + 6 * wave(t, .3, n)), 'smoke3': ry(20 * wave(t, -.2, n)) * rx(back + 14 * wave(t, .1, n)), 'waist': size(1 + .05 * wave(t, .5, n))}
    for i, b in enumerate(('elbow_l', 'elbow_r', 'knee_l', 'knee_r')): f[b] = size(1 + .10 * wave(t, i * .27, n))
    return f
def lean(p, bone):
    z = m.deltas(p, bone)[bone].to_3x3() @ Vector((0, 0, 1)); return math.degrees(math.atan2(-z.y, z.z))
def pose(body, sw=S0, grip=0.0, lh=LH0, lq=None, feet=None, walk=None, drape=True, world=None, touch=None):
    """body: hips, chest, extras. sw: sword (see S0). grip: 0..1 left hand on the sword, else at lh. feet: (left xyz, right xyz) off rest.
    world: (k, position, yaw, tilt, roll) moves the sword to a place in the room. touch: left hand to a point on the sword's rest shape."""
    p = dict(body); p['sword'] = sq(*sw[3:]) * move(*(Vector(sw[:3]) - G))
    if world:
        k, at, *a = world; C = m.deltas(p, 'sword'); w = C['sword']; q = w.to_quaternion().slerp(sq(*a).q, k); at = (w @ G).lerp(Vector(at), k)
        p['sword'] = Pose(C['chest'].to_quaternion().inverted() @ q, C['chest'].inverted() @ at - G)
    if drape:
        a = lean(p, 'chest'); b = lean(p, 'hips'); p = merge(p, {'cape': rx(a * .65), 'cape2': rx(a * .15), 'tab': rx(max(b * .9, -8)), 'helm': rx(b * .8)})
    if walk: m.step(p, *walk)
    elif feet != 'free':
        for s, o in zip(('_l', '_r'), feet or ((0, 0, 0), (0, 0, 0))): m.reach(p, 'leg' + s, 'shin' + s, HOME[s] + Vector(o[:3]), last='foot' + s, last_pose=rx(o[3]) if len(o) > 3 else rz(8 if s == '_l' else -8))
    D = m.deltas(p); C, S = D['chest'], D['sword']; c3 = C.to_quaternion(); s3 = S.to_quaternion()
    m.reach(p, 'arm_r', 'fore_r', S @ G, bend=c3 @ Vector((-.8, .5, -.5)), last='hand_r', last_pose=Pose(s3))
    l = S @ Vector(touch) if touch else (C @ Vector(lh)).lerp(S @ (G + OFF), grip); q = c3 @ (lq.q if lq else Quaternion())
    m.reach(p, 'arm_l', 'fore_l', l, bend=c3 @ Vector((.8, .5, -.5)), last='hand_l', last_pose=Pose(q.slerp(s3, grip)))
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
    b = wave(t)
    return pose(merge(smoke(t, 3), {'hips': move(.015 * wave(t, .25), 0, -.025 + .008 * b), 'chest': rx(1.5 * b) * rz(2 * wave(t, .1)), 'head': rz(12 * wave(t, .15)), 'pauldron_l': ry(-2 * b), 'pauldron_r': ry(2 * b),
                                    'cape2': rx(-3 * wave(t, .1)), 'cape3': rx(-6 * b), 'helm': ry(4 * wave(t, .2))}),
                sw=(-.47, -.44, 1.22 + .008 * b, -6, -44 - 1.5 * b, 0), lh=(.58, -.10, .97 + .012 * b))
def walk(t):
    c = cos(2 * pi * t); d = -cos(4 * pi * (t - .06))
    return pose(merge(smoke(t, 2, back=14), {'hips': move(.045 * sin(2 * pi * (t - .05)), 0, -.085 + .028 * d) * rx(-5) * ry(3 * sin(2 * pi * (t - .05))) * rz(-7 * c), 'chest': rz(13 * c) * ry(-4 * sin(2 * pi * (t - .05))) * rx(-3 + 2 * d),
                                             'head': rx(6) * rz(-6 * c), 'pauldron_l': ry(-5 * d), 'pauldron_r': ry(5 * d), 'cape': rx(-9), 'cape2': rx(-8 + 5 * d) * ry(5 * c), 'cape3': rx(-8 + 9 * cos(4 * pi * (t - .16))) * ry(7 * c),
                                             'tab': rx(12 + 8 * d), 'tab2': rx(-10 - 9 * cos(4 * pi * (t - .16))), 'helm': rx(14 * cos(2 * pi * (t - .1))) * ry(6 * d)}),
                sw=(-.47, -.44, 1.22 + .02 * d, -6, -44 - 4 * d, 0), lh=(.58, -.10 + .22 * c, .99 + .03 * abs(c)), lq=rx(-25 * c), walk=(t, LEGS, .66, .12, .6))
def run(t):
    c = cos(2 * pi * t); d = -cos(4 * pi * (t - .10))
    return pose(merge(smoke(t, 1, back=34), {'hips': move(.03 * sin(2 * pi * t), 0, -.11 + .045 * d) * rx(-13) * rz(-10 * c), 'chest': rz(18 * c) * rx(-14 + 3 * d), 'head': rx(16) * move(0, .02, 0), 'pauldron_l': ry(-9 * d), 'pauldron_r': ry(9 * d),
                                             'cape': rx(-26), 'cape2': rx(-16 + 9 * d), 'cape3': rx(-12 + 16 * cos(4 * pi * (t - .2))), 'tab': rx(22 + 14 * d), 'tab2': rx(-20 - 12 * d), 'helm': rx(25 * c) * ry(12 * d)}),
                sw=(-.56, .06, 1.04 + .02 * d, 6 + 4 * c, -113 - 3 * d, 0), lh=(.52, -.22 + .32 * c, 1.12 + .08 * abs(c)), lq=rx(50 - 25 * c), walk=(t, LEGS, .84, .19, .42))
def cleave(t):
    sw = track(t, (0, S0), (.16, (-.34, -.42, 1.52, 0, -58, 0)), (.38, (-.03, -.24, 1.88, 0, -122, 0)), (.43, (-.03, -.26, 1.88, 0, -112, 0)), (.53, (-.05, -.44, 1.21, 0, 76, 0)), (.57, (-.05, -.44, 1.23, 0, 72, 0)), (.60, (-.05, -.44, 1.21, 0, 76, 0)), (.72, (-.05, -.44, 1.21, 0, 76, 0)), (.86, (-.32, -.46, 1.40, 0, 10, 0)), (1, S0))
    y, z = track(t, (0, (0, -.025)), (.36, (.12, -.04)), (.50, (-.26, -.19)), (.72, (-.24, -.17)), (1, (0, -.025))); st = track(t, (.34, 0), (.49, -.42), (.76, -.42), (.92, 0)); up = .12 * (bump(t, .34, .42, .49) + bump(t, .76, .84, .92))
    a = track(t, (0, 0), (.36, 17), (.50, -30), (.72, -27), (1, 0)); k = bump(t, .43, .54, .68)
    p = merge(smoke(t, 3, back=track(t, (0, 0), (.36, -20), (.48, 55), (.8, 0))), {'hips': move(0, y, z) * rx(a * .35), 'chest': rx(a), 'head': rx(-a * .45), 'cape2': rx(track(t, (0, 0), (.3, 6), (.52, -30), (.66, 10), (1, 0))), 'cape3': rx(track(t, (0, 0), (.36, 8), (.58, -45), (.74, 14), (1, 0))),
                                                    'pauldron_l': ry(-18 * bump(t, .1, .38, .5)), 'pauldron_r': ry(18 * bump(t, .1, .38, .5)), 'tab2': rx(30 * bump(t, .4, .55, .8)), 'helm': rx(track(t, (0, 0), (.36, -14), (.55, 40), (.7, -12), (.85, 6), (1, 0)))})
    if .42 < t < .66: p['trail'] = size(ramp(t, .42, .47) * (1 - ramp(t, .55, .66))); 
    if .5 < t < .9: p['rubble'] = size(track(t, (.51, .1), (.56, 1.1), (.72, 1), (.9, .01)))
    return pose(p, sw=sw, grip=ramp(t, .18, .34) * (1 - ramp(t, .76, .9)), feet=((0, st, up), (0, 0, 0)))
def ram(t):
    y, z = track(t, (0, (0, -.025)), (.30, (.20, -.20)), (.47, (-.66, -.15)), (.62, (-.62, -.17)), (.88, (-.02, -.05)), (1, (0, -.025))); r = track(t, (0, 0), (.30, -62), (.44, -80), (.62, -76), (.90, 0), (1, 0)); a = track(t, (0, 0), (.30, 8), (.46, -26), (.54, -16), (.62, -20), (.88, 0), (1, 0))
    fl = track(t, (.28, 0), (.44, -.86), (.70, -.86), (.86, 0)); fr = track(t, (.08, 0), (.22, .14), (.36, .14), (.50, -.38), (.62, -.38), (.76, 0))
    ul, ur = .16 * (bump(t, .28, .36, .44) + .7 * bump(t, .70, .78, .86)), .12 * (.5 * bump(t, .08, .15, .22) + bump(t, .36, .43, .50) + bump(t, .62, .69, .76)); k = ramp(t, .05, .28) * (1 - ramp(t, .66, .92))
    p = merge(smoke(t, 2, back=track(t, (0, 0), (.3, 0), (.44, 60), (.6, -25), (.8, 0))), {'hips': move(0, y, z) * rx(a) * rz(r * .42), 'chest': rz(r * .58) * ry(14 * k), 'head': rz(-r * .85) * rx(-6 * k), 'pauldron_l': ry(-16 * k) * move(.05 * k, 0, .03 * k),
                                                    'cape2': rx(track(t, (0, 0), (.3, 5), (.45, -40), (.6, 12), (1, 0))), 'cape3': rx(track(t, (0, 0), (.3, 5), (.48, -45), (.65, 16), (1, 0))), 'tab': rx(20 * k), 'helm': ry(30 * bump(t, .3, .45, .7))})
    if .34 < t < .66: p['ram'] = size(ramp(t, .34, .44) * (1 - ramp(t, .5, .66)))
    s1 = (-.52, .04, 1.08, 58, -96, 0)
    return pose(p, sw=tuple(lerp(u, v, k) for u, v in zip(S0, s1)), lh=tuple(lerp(u, v, k) for u, v in zip(LH0, (.34, -.36, 1.32))), lq=rx(70 * k), feet=((0, fl, ul), (0, fr, ur)))

BURST = {'hips': (.0, .15, .62), 'chest': (.05, .62, 1.55), 'head': (0, -.05, 1.25), 'pauldron_l': (1.15, -.25, 2.05), 'pauldron_r': (-1.05, .15, 2.25), 'arm_l': (1.45, .55, 1.55), 'fore_l': (1.15, -.95, 1.35), 'arm_r': (-1.55, .35, 1.45),
         'fore_r': (-1.20, -.80, 1.05), 'leg_l': (.95, .80, .85), 'shin_l': (.80, -.55, .55), 'leg_r': (-.85, .95, .95), 'shin_r': (-.60, -.95, .50), 'sword': (-.15, -1.25, 1.35), 'helm': (-.50, -.45, 1.75), 'waist': (0, 0, 1.0)}
def burst(t):
    k = track(t, (0, 0), (.33, 0), (.43, 1), (.52, 1.06), (.68, 1), (.79, -.04), (.84, 0), (1, 0)); c = bump(t, 0, .30, .36); land = bump(t, .77, .82, 1); jit = .018 * c * sin(t * 150)
    p = pose(merge(smoke(t, 5, big=track(t, (0, 1), (.30, .55), (.42, 1.9), (.66, 1.6), (.80, .9), (1, 1))), {'hips': move(jit, 0, -.025 - .16 * c - .10 * land) * rx(-8 * c), 'chest': rx(-20 * c - 8 * land) * move(0, 0, jit), 'head': move(0, 0, -.05 * c),
                    'pauldron_l': ry(14 * c), 'pauldron_r': ry(-14 * c), 'cape2': rx(-60 * clamp(k)), 'cape3': rx(-30 * clamp(k)), 'tab': rx(50 * clamp(k))}), lh=tuple(lerp(u, v, c) for u, v in zip(LH0, (.36, -.34, 1.10))))
    if abs(k) > .001:
        w = (t - .33) * 260 * clamp(k); g = {}
        for i, (b, at) in enumerate(BURST.items()): g[b] = (k, Vector(at) + Vector((0, 0, .06 * sin(t * 22 + i))), Pose() if b == 'head' else rx(w * (.5 + .13 * (i % 4)) * (-1) ** i) * rz(w * .6) * ry(20 * i) if b != 'chest' else rx(28) * rz(w * .15))
        g['sword'] = (k, BURST['sword'], sq(w * 1.6, 90, 90)); p = scatter(p, g)
    if .33 < t < .62: p['ring'] = size(lerp(.12, 1, 1 - (1 - ramp(t, .33, .55)) ** 2) * (1 - ramp(t, .56, .62)) + .001)
    return p
def hit(t):
    k = bump(t, 0, .22, 1); s = bump(t, 0, .4, 1)
    return pose(merge(smoke(t, 2, back=-0 + 60 * s), {'hips': move(0, .10 * k, -.025 - .05 * k) * rx(6 * k), 'chest': rx(17 * k) * rz(-16 * k), 'head': move(0, .12 * k, .03 * k) * rx(14 * k) * rz(20 * k), 'pauldron_l': move(.03 * k, 0, .07 * k) * ry(-18 * k), 'pauldron_r': move(-.03 * k, 0, .04 * k) * ry(14 * k),
                                              'helm': rx(-30 * s), 'cape2': rx(18 * s), 'tab': rx(30 * s)}), sw=tuple(a + b * k for a, b in zip(S0, (-.02, .04, .10, -8, 16, 0))), lh=(.66, -.10 - .10 * k, .97 + .28 * k), lq=rx(30 * k))

HEAP = {'hips': ((0, .44, .26), rx(-80)), 'chest': ((0, .20, .32), rx(-80) * rz(8)), 'pauldron_l': ((.52, -.62, .33), rz(-20) * ry(24)), 'pauldron_r': ((-.44, -.55, .32), rz(30) * ry(-20)), 'arm_l': ((.62, .22, .13), rz(35) * rx(88)), 'fore_l': ((.88, -.20, .18), rz(20) * rx(86)),
        'arm_r': ((-.62, .10, .12), rz(-50) * rx(88)), 'fore_r': ((-.86, -.35, .18), rz(-15) * rx(88)), 'leg_l': ((.26, .52, .14), rz(125) * rx(84)), 'shin_l': ((.62, .80, .27), rz(105) * rx(80)), 'leg_r': ((-.22, .56, .14), rz(-150) * rx(84)), 'shin_r': ((-.42, .98, .27), rz(-160) * rx(80)),
        'sword': ((-1.02, .45, .09), sq(-8, 90, 90)), 'helm': ((.12, -1.0, .29), rx(24) * rz(-24))}
def fall(t, a, b): return track(t, (a, 0), (b - .10, .38), (b, 1), (b + .05, .95), (b + .10, 1))
def heap(p, ks): return scatter(p, {b: (ks[b], Vector(HEAP[b][0]) + Vector((0, 0, (.40 if b[:4] == 'shin' else .24) * sin(pi * clamp(ks[b])) ** .7)), HEAP[b][1]) for b in HEAP})
LIMP = {'cape': rx(2), 'cape2': rx(16), 'cape3': rx(14) * ry(10), 'tab': rx(-16), 'tab2': rx(0)}
def drop(p, k): p.update(blend({b: p.get(b, Pose()) for b in LIMP}, LIMP, k)); return p
def death(t):
    k = ramp(t, .05, .30); f = 1 - ramp(t, .30, .55); s = ramp(t, .34, .6)
    p = pose(merge(smoke(t, 4, big=max(track(t, (0, 1), (.16, 1.35), (.30, 1.1), (.58, .001)), .001)), {'hips': move(0, .02 * k, -.025 - .22 * k), 'chest': rx(-16 * k), 'head': move(.05 * wave(t, 0, 3) * s, 0, 1.0 * s), 'smoke2': rx(20 * k)}), lh=(.58, -.16, .97))
    for b in ('elbow_l', 'elbow_r', 'knee_l', 'knee_r', 'waist'): p[b] = size(max(f, .001))
    order = dict(shin_l=(.26, .46), shin_r=(.28, .48), leg_l=(.26, .48), leg_r=(.28, .50), hips=(.26, .47), chest=(.30, .56), pauldron_l=(.34, .60), pauldron_r=(.36, .64), arm_l=(.32, .60), arm_r=(.34, .62), fore_l=(.30, .58), fore_r=(.30, .56), sword=(.27, .54), helm=(.30, .74))
    p = heap(p, {b: fall(t, *order[b]) for b in HEAP}); z = ramp(t, .3, .55)
    return drop(p, z)
def spawn(t):
    order = dict(shin_l=(.18, .34), shin_r=(.22, .38), leg_l=(.26, .42), leg_r=(.28, .44), hips=(.30, .48), helm=(.38, .56), chest=(.36, .54), arm_l=(.46, .62), arm_r=(.48, .64), fore_l=(.52, .68), fore_r=(.54, .70), pauldron_l=(.60, .74), pauldron_r=(.62, .76), sword=(.62, .82))
    j = .012 * sin(t * 170) * ramp(t, .02, .12) * (1 - ramp(t, .2, .8)); a = ramp(t, .1, .3)
    p = pose(merge(smoke(t, 4, big=track(t, (0, .25), (.14, .5), (.70, .7), (.80, 1.5), (.9, 1))), {'hips': move(0, 0, -.025 - .10 * bump(t, .74, .82, .97)), 'chest': rx(track(t, (.74, 0), (.82, 12), (1, 0)))}))
    for b in ('elbow_l', 'elbow_r', 'knee_l', 'knee_r', 'waist'): p[b] = size(max(a, .001) * (1 + .5 * bump(t, .2, .5, .8)))
    g = {b: (lerp(1, -.05, ramp(t, *order[b])) + .05 * ramp(t, order[b][1], order[b][1] + .06), Vector(HEAP[b][0]) + Vector((j, 0, abs(j) + (.45 if b[:4] == 'shin' else .2) * bump(t, order[b][0] - .02, sum(order[b]) / 2, order[b][1]))), HEAP[b][1]) for b in HEAP}
    w = track(t, (0, 0), (.12, 1), (.60, 3.2), (.76, 3.5)); R = .55 * (1 - ramp(t, .6, .76)); g['head'] = (1 - ramp(t, .66, .78), Vector((R * sin(w * 2.6), -R * cos(w * 2.6), track(t, (0, .5), (.2, .9), (.6, 2.1), (.76, 1.75)))), rz(20 * wave(t, 0, 2)))
    p = scatter(p, g); z = 1 - ramp(t, .36, .54); return drop(p, z)
def sleep(t):
    b = wave(t); flat = (rx(66 - 4), )
    p = merge(smoke(t, 4, big=.62 + .07 * b), {'hips': move(0, .30, -.68 + .004 * b) * rx(6), 'chest': rx(-20 + 2.2 * b), 'head': move(0, 0, -.05 + .01 * b) * rx(-8), 'cape2': rx(-16), 'cape3': rx(-50), 'tab': rx(58), 'tab2': rx(16), 'helm': rx(20) * ry(24) * move(0, 0, .06)})
    return pose(p, world=(1, (-.50, -.13, .47 + .006 * b), 84, 90, 90), touch=(.12, -.45, 1.92), feet=((.08, -.46, .0, 62), (-.10, -.40, .0, 52)))
def eat(t):
    k = track(t, (0, 0), (.30, 1), (.68, 1), (.95, 0), (1, 0)); g = k * wave(t, 0, 6); lh = track(t, (0, (.56, -.24, 1.08)), (.32, (.24, -.52, 1.84)), (.68, (.24, -.52, 1.86)), (.95, (.56, -.24, 1.08)), (1, (.56, -.24, 1.08)))
    p = pose(merge(smoke(t, 4, big=1 + .10 * k + .05 * g), {'hips': move(0, 0, -.03), 'chest': rx(7 * k) * rz(-6 * k), 'head': rx(13 * k) * rz(4) * move(0, 0, .02 * g), 'jar': size(1)}), lh=lh, lq=rx(74 * k) * ry(-24 * k)); return p
def work(t):
    k = .5 - .5 * cos(2 * pi * t); d = 1.45 + .42 * k; go = max(sin(2 * pi * t), 0)
    p = merge(smoke(t, 3), {'hips': move(0, 0, -.05) * rz(4 * k), 'chest': rx(-9) * rz(-6 + 9 * k), 'head': rx(-12) * rz(4 + 10 * k), 'spark': size(.55 + .75 * go), 'pauldron_l': ry(-6 * k)})
    return pose(p, sw=(-.40, -.36, 1.16, 74, 80, 0), touch=(0, -.45 + .29, d), lq=rz(-10))
def carried(t):
    s, k = wave(t), wave(t, 0, 2); a = 6 * s
    p = merge(smoke(t, 3, back=8), {'root': ry(a) * move(-2.2 * sin(math.radians(a)), 0, .55), 'chest': rx(5) * rz(8 * wave(t, .3)), 'head': rz(34 * wave(t, .1, 2)) * rx(-6), 'cape': rx(-12), 'cape2': rx(6), 'cape3': rx(10 * s), 'helm': rx(20 * k) * ry(14 * s), 'tab': rx(12 * k),
                                    'leg_l': rx(24 + 34 * k), 'leg_r': rx(24 - 34 * k), 'shin_l': rx(-38 + 22 * wave(t, -.12, 2)), 'shin_r': rx(-38 - 22 * wave(t, -.12, 2)), 'foot_l': rx(-22), 'foot_r': rx(-22), 'pauldron_l': ry(-20), 'pauldron_r': ry(12)})
    return pose(p, sw=(-.60, -.12, 1.10, 10 * s, 168 + 8 * wave(t, -.15), 0), lh=(.60, -.18 + .16 * k, 1.90 + .10 * wave(t, .25, 2)), lq=rx(150), feet='free', drape=False)
def cheer(t):
    j = abs(sin(2 * pi * t)); pop = .5 - .5 * cos(2 * pi * t)
    p = merge(smoke(t, 2), {'hips': move(0, 0, -.13 + .11 * j) * ry(5 * wave(t)), 'chest': rx(6) * ry(-5 * wave(t)), 'head': move(0, 0, .42 * pop) * rz(360 * smooth(t)), 'pauldron_l': ry(-26 * j), 'pauldron_r': ry(22 * j), 'cape2': rx(-8 * j), 'cape3': rx(-16 * wave(t, .1, 2)), 'helm': ry(26 * wave(t, .1)), 'tab2': rx(20 * j)})
    return pose(p, sw=(-.50, -.16, 1.78 + .20 * j, 0, 8 - 12 * j, 0), lh=(.62, -.20, 1.62 + .34 * j), lq=rx(170) * rz(0))

W, R = 1.05, .62
m.clip('idle', 2.8, idle)
m.clip('walk', W, walk, speed=.66 / (.6 * W)); m.clip('run', R, run, speed=.84 / (.42 * R))
m.clip('attack_a', 1.4, cleave); m.clip('attack_b', 1.2, ram); m.clip('special', 2.4, burst)
m.clip('hit', .5, hit); m.clip('death', 2.2, death); m.clip('sleep', 3.6, sleep); m.clip('eat', 2.4, eat)
m.clip('work', 1.1, work); m.clip('carried', 1.3, carried); m.clip('cheer', 1.4, cheer); m.clip('spawn', 2.2, spawn)
m.attack('attack_a', 'Overhead cleave', 'melee', .74, 2.1, '#55c4ff', radius=.6, about='Two hands, straight down; the floor cracks.')
m.attack('attack_b', 'Shoulder ram', 'melee', .56, 1.4, '#2468d8', radius=.7, effect='push', about='Charges with the spiked shoulder.')
m.attack('special', 'Come apart', 'area', .95, 0, '#55c4ff', radius=2.6, effect='push', bone='head', at=(0, 0, 1.8), about='The armour bursts apart, strikes all around it, and joins again.')
m.done()
