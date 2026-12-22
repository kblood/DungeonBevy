"""Skitterloom: the trapper. An eight-legged weaver; its abdomen is a wound spindle, its jaws are scissors, its hat a pincushion."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

CHIT, LEG, PALE, JOINT = '#4d2f66', '#71478f', '#b996cf', '#d9762b'
THREAD, WOOD, RED, MOSS, STEEL, CREAM = '#58f0a8', '#b07a42', '#e0392f', '#7f9a3a', '#93a3b8', '#f3e6c4'
m = Model('skitterloom', 'Skitterloom', height=1.3, side='dungeon', about='Weaves webs over doors and corridors and stabs what sticks.')

# ---- places
HIP = dict(a=(.12, -.20, .53), b=(.18, -.11, .50), c=(.20, .02, .50), d=(.15, .13, .50))
KNEE = dict(a=(.44, -.42, .84), b=(.50, -.34, .88), c=(.56, .08, .94), d=(.42, .38, .98))
FOOT = dict(a=(.28, -.88, .34), b=(.68, -.54, 0), c=(.80, .12, 0), d=(.58, .68, 0))
TILT = 38; AX = Vector((0, sin(math.radians(TILT)), cos(math.radians(TILT)))); P0 = Vector((0, .15, .58))
def ax(h): return P0 + AX * h

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('body', (0, -.02, .52), (0, -.02, .70), 'root')
m.bone('head', (0, -.20, .57), (0, -.34, .62), 'body')
m.bone('cushion', (0, -.29, .78), (0, -.29, .92), 'head')
m.bones_lr('jaw', (.075, -.47, .51), (.02, -.66, .40), 'head')
m.bones_lr('lid', (.098, -.490, .665), (.098, -.490, .72), 'head', hidden=True)
m.bone('abd', P0, ax(.3), 'body')
m.bone('spin', ax(.02), ax(.4), 'abd')
m.bone('tip', ax(.62), ax(.88), 'abd')
m.bone('bob', ax(.86), ax(.86) - Vector((0, 0, .22)), 'tip')
for k in 'abcd':
    m.bones_lr(k + 'up', HIP[k], KNEE[k], 'body'); m.bones_lr(k + 'lo', KNEE[k], FOOT[k], k + 'up')
m.bones_lr('thr', FOOT['a'], (.28, -.88, .44), 'alo')
m.bones_lr('streak', FOOT['a'], (.28, -.98, .34), 'alo', hidden=True)
m.bone('glob', ax(.92), ax(1.02), 'tip', hidden=True)
m.bone('web', (0, -.9, .03), (0, -.9, .2), 'root', hidden=True)
m.bone('snack', (0, -.70, .43), (0, -.70, .55), 'body', hidden=True)
m.bone('line', ax(.9), ax(.9) + Vector((0, 0, 1)), 'root', hidden=True)


def brick(bone, at, s, color, rot=None, mirror=False, taper=1.0, metal=False):
    """Plain box of 12 triangles."""
    q = rot.q if rot else Quaternion(); x, y, z = (k / 2 for k in s); v = [Vector(at) + q @ Vector((a * x * k, b * y * k, c * z)) for c, k in ((-1, 1), (1, taper)) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw(v, [[3, 2, 1, 0], [4, 5, 6, 7]] + [[i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i] for i in range(4)], bone, color, mirror=mirror, metal=metal)
def band(bone, at, prof, color, seg, rot=None, **kw):
    """A lathe without its hidden end caps."""
    q = rot.q if rot else Quaternion(); v = [Vector(at) + q @ Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), h)) for r, h in prof for j in range(seg)]
    m.raw(v, [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(prof) - 1) for j in range(seg)], bone, color, **kw)
def thorn(bone, a, b, r, color, seg=4, **kw): m.tube([a, b], [r, r * .05], color, bone, seg=seg, **kw)

# ---- thorax and shawl
m.ball('body', (0, -.03, .53), (.20, .26, .17), CHIT, seg=10, rings=6)
m.tube([(0, .10, .55), (0, .17, .60)], [.10, .055], CHIT, 'body', seg=8)
v, f, N, R = [], [], 10, 5
for i in range(R):
    y = lerp(-.20, .15, i / (R - 1))
    for j in range(N + 1):
        a = math.radians(lerp(-88, 88, j / N)); k = math.sqrt(max(0, 1 - (y / .34) ** 2)); hem = (.05 if j % 2 else -.02) if i == R - 1 else 0
        v.append((sin(a) * .235 * k, y - .02 + hem, .53 + cos(a) * .20 * k + (.03 if i == 0 else 0)))
for i in range(R - 1):
    for j in range(N): q = i * (N + 1) + j; f.append([q, q + 1, q + N + 2, q + N + 1])
m.raw(v, f, 'body', MOSS, color2='#a9c04c')
for i, (x, y) in enumerate(((.11, .02), (-.10, -.08))): brick('body', (x, y, .705 - i * .004), (.09, .08, .03), (RED, CREAM)[i], rot=ry(26 if x > 0 else -26))
m.tube([(.10, -.23, .62), (0, -.22, .735), (-.10, -.23, .62)], [.035] * 3, '#566a24', 'body', seg=6)
# ---- head
m.ball('head', (0, -.34, .625), (.225, .20, .200), CHIT, seg=10, rings=7)
m.ball('head', (0, -.46, .515), (.14, .09, .07), PALE, seg=8, rings=4)
m.ball('head', (.098, -.490, .665), (.090, .066, .100), '#ffd84a', seg=8, rings=6, glow=.55, mirror=True)
m.ball('head', (.080, -.545, .660), (.042, .020, .060), '#1c0f24', seg=6, rings=4, mirror=True); m.ball('head', (.096, -.566, .688), (.013, .006, .015), '#ffffff', seg=4, rings=3, mirror=True)
m.ball('lid_l', (.098, -.492, .665), (.100, .086, .110), LEG, seg=8, rings=5, mirror=True)
brick('head', (.108, -.525, .772), (.175, .06, .042), '#2a1838', rot=ry(-20), mirror=True)                 # brows
m.ball('head', (.205, -.41, .73), .036, THREAD, seg=5, rings=4, glow=1.6, mirror=True)                     # small eyes
m.ball('head', (.222, -.39, .63), .028, THREAD, seg=5, rings=3, glow=1.6, mirror=True)
r0 = [(.098 + .108 * cos(2 * pi * j / 10), -.518, .665 + .115 * sin(2 * pi * j / 10)) for j in range(11)]
m.tube(r0, .017, '#e0a93a', 'head', seg=4, metal=True)                                                   # loupe on one eye
m.tube([(.20, -.50, .69), (.235, -.36, .74), (.14, -.24, .79)], .012, '#e0a93a', 'head', seg=3, metal=True)
for s in (1, -1):                                                                                        # scissor jaws
    b = 'jaw_l' if s > 0 else 'jaw_r'; dz = .012 * s
    m.tube([(s * .085, -.44, .53), (s * .095, -.56, .47 + dz), (s * .05, -.66, .41 + dz), (-s * .035, -.74, .36 + dz)], [(.022, .035), (.018, .042), (.014, .036), (.003, .004)], STEEL, b, seg=6, metal=True)
    m.ball(b, (s * .085, -.45, .525), .042, JOINT, seg=6, rings=4)
# ---- pincushion hat
m.ball('cushion', (0, -.30, .855), (.145, .145, .090), RED, seg=9, rings=5)
for i in range(5):
    a = i * 2 * pi / 5 + .3; thorn('cushion', (0, -.30, .935), (.13 * cos(a), -.30 + .13 * sin(a), .915), .032, '#3f7a35')
for x, y, dx, dy, c in ((.05, -.36, .07, -.07, '#ffd54a'), (-.07, -.33, -.09, -.02, THREAD), (.02, -.24, .02, .06, '#ffffff'), (-.03, -.27, -.05, .04, '#ff8a3c')):
    a, b = Vector((x, y, .90)), Vector((x + dx, y + dy, 1.05)); m.tube([a, b], .009, STEEL, 'cushion', seg=3, metal=True); m.ball('cushion', b, .030, c, seg=5, rings=4)
# ---- spindle abdomen
R38 = rx(TILT)
m.lathe('abd', P0, [(.05, -.03), (.09, .02), (.10, .07)], CHIT, seg=10, rot=R38)
m.lathe('spin', P0, [(.10, .07), (.235, .085), (.25, .11), (.235, .135), (.12, .15)], WOOD, seg=12, rot=R38)      # whorl
for i in range(4):
    a = i * pi / 2; q = R38.q @ Vector((.25 * cos(a), .25 * sin(a), .11)); m.ball('spin', P0 + q, .042, JOINT if i % 2 else CREAM, seg=5, rings=4)
m.lathe('spin', P0, [(.15, .14), (.235, .30), (.22, .45), (.16, .56), (.09, .66)], CHIT, seg=10, rot=R38)
for i, (h, r, c) in enumerate(((.20, .195, CREAM), (.275, .235, RED), (.355, .247, None), (.435, .235, CREAM), (.51, .200, None), (.58, .155, RED))):
    tilt = R38 * (ry(6) if i % 2 else ry(-5))
    prof = [(r * .90, h - .040), (r * 1.10, h - .012), (r * 1.10, h + .012), (r * .86, h + .040)]
    if c: band('spin', P0, prof, c, 10, tilt)
    else: band('spin', P0, prof, THREAD, 10, tilt, glow=.7)
m.lathe('tip', P0, [(.10, .60), (.075, .66), (.055, .74), (.066, .77), (.045, .80), (.012, .90)], WOOD, seg=8, rot=R38)
m.tube([ax(.87), ax(.86) - Vector((0, -.03, .02)), ax(.86) - Vector((0, -.03, .16))], .010, THREAD, 'bob', seg=4, glow=3)
e = ax(.86) + Vector((0, .03, -.24)); m.lathe('bob', e, [(.055, 0), (.055, .02), (.028, .03), (.028, .08), (.055, .09), (.055, .11)], WOOD, seg=6)
# ---- legs
for k in 'abcd':
    h, n, t = Vector(HIP[k]), Vector(KNEE[k]), Vector(FOOT[k]); up = Vector((0, 0, 1))
    m.tube([h.lerp(n, -.1), h.lerp(n, .4) + up * .03, n], [.052, .070, .045], LEG, k + 'up_l', seg=6, mirror=True)
    m.ball(k + 'lo_l', n, .066, JOINT, seg=6, rings=4, mirror=True)
    thorn(k + 'lo_l', n + Vector((.01, 0, .03)), n + Vector((.06, .02, .14)), .032, JOINT, mirror=True)
    m.tube([n, n.lerp(t, .28), n.lerp(t, .78)], [.044, .062, .036], PALE if k == 'a' else LEG, k + 'lo_l', seg=6, mirror=True)
    if k == 'a': m.tube([n.lerp(t, .72), n.lerp(t, .80), t], [.044, .034, .002], '#dfe8f2', 'alo_l', seg=5, metal=True, mirror=True)
    else: m.tube([n.lerp(t, .74), t], [.042, .008], '#2a1838', k + 'lo_l', seg=5, mirror=True)
def sock(k, s, c1, c2):                                                                                  # one knitted sock, one bandage
    n, t = Vector(KNEE[k]), Vector(FOOT[k]); n.x *= s; t.x *= s
    for i in range(3): a = .38 + i * .13; m.tube([n.lerp(t, a), n.lerp(t, a + .065), n.lerp(t, a + .13)], [.066 - .005 * i, .080 - .005 * i, .064 - .005 * i], (c1, c2)[i % 2], k + ('lo_l' if s > 0 else 'lo_r'), seg=6, cap=i != 1)
sock('c', -1, RED, CREAM); sock('b', 1, MOSS, CREAM)
# ---- the thread between the forelegs: only end points, so it always runs straight from hand to hand
def on(k): return Vector(FOOT['a']).lerp(Vector(KNEE['a']), k)
def thread(i, j, r=.008):
    a, b = on(i), on(j); b.x *= -1; d = (b - a).normalized(); s1 = d.cross(Vector((0, 0, 1))).normalized() * r; s2 = d.cross(s1).normalized() * r
    m.raw([p + q for p in (a, b) for q in (s1, s2, -s1, -s2)], [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], [{'thr_l': 1}] * 4 + [{'thr_r': 1}] * 4, THREAD, glow=1.8)
for i, j in ((.08, .08), (.08, .34), (.34, .08), (.34, .34), (.34, .56), (.56, .34)): thread(i, j)
# ---- effect props
d = (Vector(FOOT['a']) - Vector(KNEE['a'])).normalized(); T = Vector(FOOT['a'])
for o in ((.07, 0, .04), (-.06, 0, .05), (0, 0, -.08)): thorn('streak_l', T + Vector(o) * .8, T + Vector(o) - d * .62, .030, THREAD, seg=3, glow=3, mirror=True)
thorn('streak_l', T - d * .05, T + d * .16, .05, '#ffffff', glow=4, mirror=True)
m.ball('glob', ax(.95), .10, THREAD, seg=7, rings=5, glow=2.5, jitter=.015)
for i in range(5):
    a = i * 2 * pi / 5; o = R38.q @ Vector((cos(a), sin(a), .5)); thorn('glob', ax(.95), ax(.95) + o * .20, .03, '#ffffff', seg=3, glow=3)
W = Vector((0, -.9, .03))
for i in range(8):
    a, b = i * pi / 4, (i + 1) * pi / 4; p = lambda r, a: W + Vector((r * cos(a), r * sin(a), 0))
    m.tube([W, p(1.0, a)], .016, '#d8ffee', 'web', seg=3, glow=2)
    for r in (.32, .62, .92): m.tube([p(r, a), p(r, b)], .016, THREAD, 'web', seg=3, glow=2.5)
m.ball('snack', (0, -.70, .43), (.13, .08, .08), CREAM, seg=7, rings=5, jitter=.008)
for x in (-.05, .03): band('snack', (x, -.70, .43), [(.070, -.014), (.086, 0), (.070, .014)], THREAD, 8, ry(80), glow=.8)
m.tube([ax(.9), ax(.9) + Vector((0, 0, 3))], .011, THREAD, 'line', seg=4, glow=3)

# ---------- poses
SGN = {'_l': 1, '_r': -1}
def side(p, s): return (p[0] * SGN[s], p[1], p[2])
A0 = FOOT['a']
def add(a, *b): return tuple(a[i] + b[i] for i in range(3))
def turn(deg): return Pose(Quaternion(AX, math.radians(deg)))
def feet(p, up=None, **over):
    """All eight legs. over: a_l=(x, y, z) in model space, or a=(...) for both sides with x mirrored."""
    for k in 'abcd':
        for s in SGN:
            t = over.get(k + s) or side(over.get(k) or FOOT[k], s)
            m.reach(p, k + 'up' + s, k + 'lo' + s, t, (SGN[s] * (.9 if k == 'a' else .35), 0, up if up is not None else .8 if k == 'a' else 1))
    return p
def hang(p, x=0, y=0):
    """The bobbin hangs straight down whatever the spindle does."""
    q = m.deltas(p, 'tip')['tip'].to_quaternion().inverted(); w = rx(x) * ry(y); p['bob'] = Pose(q @ w.q); return p
def curl(targets, up=None):
    """Leg turns for feet given in the body's own rest frame."""
    q = {}; feet(q, up, **targets); return q
NOTHR = {'thr_l': size(.001), 'thr_r': size(.001)}
def lids(k): return {'lid_l': size(k), 'lid_r': size(k)} if k > .05 else {}
def jaws(a): return {'jaw_l': rz(a), 'jaw_r': rz(-a)}

def idle(t):
    b = wave(t); c = wave(t, 0, 2)
    p = merge({'body': move(0, 0, .014 * b) * ry(1.5 * wave(t, .2)), 'head': rz(12 * wave(t, .1)) * ry(7 * wave(t, .35)), 'abd': rx(4 * wave(t, .8)) * rz(5 * wave(t, .15)), 'spin': turn(360 * smooth(t)),
               'tip': rx(6 * wave(t, .65)), 'cushion': rx(3 * c)}, jaws(5 + 5 * wave(t, 0, 3)), lids(bump(t, .60, .635, .67)))
    feet(p, a_l=add(A0, .05 * c, 0, .03 + .06 * b), a_r=add(side(A0, '_r'), -.05 * c, 0, .03 - .06 * wave(t, .1))); return hang(p, 5 * wave(t, .1), 8 * wave(t, .3))
PH = dict(a_l=.5, b_l=0, c_l=.5, d_l=0, a_r=0, b_r=.5, c_r=0, d_r=.5)
def gait(t, stride, lift, duty, run):
    o = {}
    for k in ('abcd' if run else 'bcd'):
        for s in SGN:
            h = (.32, -.70, 0) if k == 'a' else FOOT[k]; u = (t + PH[k + s] + (.06 if k in 'bd' else 0)) % 1
            if u < duty: y, z = lerp(-stride / 2, stride / 2, u / duty), 0
            else: g = (u - duty) / (1 - duty); y, z = lerp(stride / 2, -stride / 2, smooth(g)), lift * sin(pi * g)
            o[k + s] = (h[0] * SGN[s] * (1 - .25 * z), h[1] + y, h[2] + z)
    if not run: c = wave(t, .1, 2); o['a_l'] = add(A0, .04 * c, 0, .04 + .05 * wave(t)); o['a_r'] = add(side(A0, '_r'), -.04 * c, 0, .04 - .05 * wave(t))
    A = 1.7 if run else 1
    p = merge({'body': move(0, 0, -.02 + .016 * A * wave(t, .1, 2)) * ry(3 * A * wave(t)) * rz(4 * A * wave(t, .25)) * rx(-7 if run else 0), 'head': rz(-5 * wave(t, .25)) * rx(6 if run else 3 * wave(t, 0, 2)),
               'abd': rx((16 if run else 4) + 5 * A * wave(t, .85, 2)) * rz(-8 * A * wave(t, .1)), 'tip': rx(7 * A * wave(t, .7, 2)) * rz(-8 * wave(t, 0)), 'cushion': rx(5 * wave(t, .9, 2))}, jaws(14 if run else 4), NOTHR if run else {})
    return hang(feet(p, **o), (24 if run else 8) + 12 * wave(t, .5, 2), 14 * wave(t, .1))
A0 = FOOT['a']
def stab(t):
    """Coils back, then one-two like a boxer, needle first."""
    l = track(t, (0, A0), (.22, (.30, -.50, .72)), (.33, (.10, -1.24, .34)), (.42, (.12, -1.18, .34)), (.62, (.34, -.66, .66)), (1, A0))
    r = track(t, (0, A0), (.30, (.34, -.46, .82)), (.44, (.30, -.44, .86)), (.54, (.06, -1.30, .30)), (.64, (.08, -1.24, .32)), (1, A0))
    p = merge({'body': move(0, track(t, (0, 0), (.22, .13), (.33, -.13), (.42, -.08), (.54, -.20), (.64, -.17), (1, 0)), track(t, (0, 0), (.22, -.05), (.33, 0), (.54, -.05), (1, 0)))
                       * rz(track(t, (0, 0), (.22, 16), (.33, -18), (.44, -20), (.54, 20), (.66, 16), (1, 0))) * rx(track(t, (0, 0), (.22, 9), (.33, -6), (.54, -11), (1, 0))),
               'head': rz(track(t, (0, 0), (.22, -12), (.33, 14), (.54, -16), (1, 0))) * rx(6 * bump(t, .2, .5, .9)), 'abd': rx(track(t, (0, 0), (.24, 16), (.38, -14), (.48, 4), (.60, -20), (.82, 7), (1, 0))),
               'tip': rx(track(t, (0, 0), (.3, 16), (.44, -20), (.64, -24), (.85, 10), (1, 0)))}, jaws(26 * bump(t, .1, .4, .85)))
    f = 1 - bump(t, .05, .4, .95)
    p['thr_l'] = p['thr_r'] = size(max(f, .001))
    a, b = bump(t, .24, .34, .46), bump(t, .45, .55, .70)
    if a > .02: p['streak_l'] = size(a)
    if b > .02: p['streak_r'] = size(b)
    return hang(feet(p, a_l=l, a_r=side(r, '_r')), 30 * bump(t, .3, .55, .95), 0)
TIP = ax(.95)
def shot(t):
    """Braces on all eight and whips the spindle over its own head."""
    a = track(t, (0, 0), (.20, 22), (.44, -78), (.50, -84), (.57, -58), (.66, -72), (1, 0)); g = track(t, (0, 0), (.22, 14), (.46, -26), (.51, -34), (.57, 24), (.68, -16), (1, 0)); k = bump(t, .08, .42, .95)
    p = merge({'body': move(0, track(t, (0, 0), (.44, -.05), (.57, .10), (.7, .05), (1, 0)), -.13 * k) * rx(track(t, (0, 0), (.2, 8), (.45, -17), (.57, -6), (1, 0))), 'head': rx(track(t, (0, 0), (.2, 2), (.45, 14), (.57, 2), (1, 0))),
               'abd': rx(a), 'tip': rx(g), 'spin': turn(track(t, (0, 0), (.2, 0), (.52, 540), (.6, 720), (1, 720)))}, jaws(20 * k))
    p['thr_l'] = p['thr_r'] = size(max(1 - ramp(t, .05, .16) + ramp(t, .85, .98), .001))
    if .20 < t < .55: p['glob'] = size(track(t, (.20, .1), (.50, 1.35), (.55, 1.0)))
    fa = track(t, (0, A0), (.24, (.40, -.72, 0)), (.76, (.40, -.72, 0)), (1, A0))
    return hang(feet(p, a=fa), 45 * bump(t, .4, .6, .9), 0)
def trap(t):
    """Rears up with a web between its arms and slaps it on the floor."""
    k = track(t, (0, 0), (.12, -.25), (.38, 1), (.50, 1.06), (.60, -.22), (.72, -.15), (1, 0))
    fa = track(t, (0, A0), (.12, (.14, -.70, .34)), (.38, (.50, -.56, 1.46)), (.50, (.54, -.46, 1.54)), (.60, (.42, -.92, .05)), (.74, (.42, -.90, .05)), (1, A0))
    p = merge({'body': rx(40 * k) * move(0, .14 * k, .20 * k), 'head': rx(-16 * k), 'abd': rx(-20 * k + 18 * bump(t, .5, .66, .9)), 'tip': rx(-26 * bump(t, .5, .62, .9)), 'spin': turn(track(t, (0, 0), (.12, 0), (.6, 720), (1, 720))),
               'cushion': rx(10 * bump(t, .55, .65, .8))}, jaws(28 * bump(t, .1, .5, .9)))
    p['thr_l'] = p['thr_r'] = size(max(1 - ramp(t, .12, .22) + ramp(t, .85, .98), .001))
    if .14 < t < .98:
        if t < .50: h = ramp(t, .14, .42); p['web'] = rx(80) * move(0, lerp(.25, .30, h), lerp(.55, 1.12, h)) * size(.10 + .46 * h)
        else: h = ramp(t, .50, .60); p['web'] = rx(80 * (1 - h)) * move(0, lerp(.30, -.10, h), lerp(1.12, 0, h)) * size(lerp(.56, 1.15, ramp(t, .50, .66)) * (1 - ramp(t, .86, .97)))
    return hang(feet(p, a=fa), 30 * wave(t, 0, 2) * bump(t, .3, .6, .95), 0)
def hit(t):
    k = bump(t, 0, .22, 1); s = bump(t, .1, .4, 1)
    p = merge({'body': move(.02 * k, .13 * k, -.07 * k) * rx(15 * k) * ry(-9 * k), 'head': rx(22 * k) * rz(-20 * k), 'abd': rx(22 * s) * rz(16 * s), 'tip': rx(26 * s), 'cushion': rx(20 * s)}, jaws(35 * k), lids(ramp(t, .04, .12) * (1 - ramp(t, .5, .65))))
    return hang(feet(p, a_l=add(A0, .22 * k, .30 * k, .50 * k), a_r=add(side(A0, '_r'), -.24 * k, .24 * k, .38 * k)), 40 * s, 15 * s)
DEAD = dict(a=(.06, -.46, -.04), b=(.03, -.24, -.17), c=(-.02, .00, -.22), d=(.04, .24, -.17))
OUT = dict(a=(.42, -.80, .60), b=(.72, -.50, .25), c=(.84, .12, .25), d=(.60, .66, .30))
def death(t):
    """Jumps, turns over in the air, lands on its back; the legs fold like an umbrella."""
    a = track(t, (0, 0), (.14, -10), (.44, 184), (.56, 172), (.68, 180), (1, 178)); z = track(t, (0, 0), (.12, -.10), (.28, .42), (.44, -.17), (.52, -.10), (.60, -.17), (1, -.17)); k = ramp(t, .18, .44); c = ramp(t, .24, .43)
    p = merge({'body': move(0, .04 * k, z) * ry(a), 'head': rx(-50 * k) * rz(12 * k), 'abd': rx(50 * k), 'tip': rx(-6 * k), 'spin': turn(300 * ramp(t, .4, 1)), 'cushion': rx(-8 * k)}, jaws(track(t, (0, 0), (.3, 35), (.8, 35), (1, 14))), lids(ramp(t, .5, .6)))
    legs = blend(curl(OUT), curl(DEAD, 0), clamp(c - .11 * abs(wave(t, 0, 5)) * bump(t, .45, .56, .85)))
    if t < .14: feet(p)
    else: p.update(blend(feet(dict(p)), legs, ramp(t, .14, .26))) if t < .26 else p.update(legs)
    p['body'] = move(0, .04 * k, z) * ry(a); p['thr_l'] = p['thr_r'] = size(max(1 - ramp(t, .1, .3), .001))
    return hang(p, 0, 0)
def sleep(t):
    b = wave(t); s = .5 + .5 * b
    p = merge({'body': move(0, 0, -.29 + .012 * b), 'head': rx(5 + 3 * b) * ry(9), 'abd': rx(32 + 2 * b), 'spin': size(1 + .03 * b), 'tip': rx(16 + 4 * b)}, jaws(3 + 8 * s), lids(1), NOTHR)
    return hang(feet(p, a_l=(.14, -.60, .02), a_r=(-.22, -.62, .02), b=(.46, -.46, 0), c=(.52, .08, 0), d=(.44, .48, 0)), 0, 5 * b)
def eat(t):
    c = wave(t, 0, 4); n = wave(t)
    p = merge({'body': rx(-5) * move(0, 0, -.02), 'head': rx(-9 + 4 * c) * rz(6 * n), 'abd': rx(3 * wave(t, .2, 2)), 'snack': rx(0) * ry(12 * n) * move(0, 0, .04 + .01 * c), 'tip': rx(5 * wave(t, 0, 2))}, jaws(20 + 18 * wave(t, .1, 4)), NOTHR)
    return hang(feet(p, a_l=(.13, -.75, .44 + .03 * n), a_r=(-.13, -.75, .44 - .03 * n)), 6 * n, 6 * n)
def work(t):
    """Weaves an upright web: over, under, over, under, with the spindle whirring."""
    a, b = 2 * pi * 2 * t, 2 * pi * 2 * t + pi
    p = merge({'body': rx(8) * move(0, .05, .03 + .015 * wave(t, 0, 2)) * rz(6 * wave(t)), 'head': rz(18 * wave(t, .05)) * rx(-4 + 5 * wave(t, 0, 2)), 'abd': rx(6 + 4 * wave(t, 0, 2)), 'spin': turn(720 * t), 'tip': rx(6 * wave(t, .2, 2)),
               'web': rx(84) * move(0, .02, .60) * size(.44 + .02 * wave(t, 0, 2))}, jaws(12 + 12 * wave(t, 0, 2)))
    return hang(feet(p, a_l=(.20 + .20 * cos(a), -.84, .68 + .22 * sin(a)), a_r=(-.20 - .20 * cos(b), -.84, .68 + .22 * sin(b))), 10 * wave(t, 0, 2), 18 * wave(t))
def carried(t):
    s = wave(t); o = {}
    for k in 'abcd':
        for i, d in enumerate(SGN):
            f = OUT[k]; w = wave(t, PH[k + d] + ord(k) * .11, 2); o[k + d] = (f[0] * SGN[d] * (.86 + .10 * w), f[1] * .9 - .10 * w, .10 + .20 * w + (.3 if k == 'a' else 0))
    p = merge(curl(o), {'root': move(0, 0, .52), 'body': rx(-22) * ry(9 * s) * rz(8 * wave(t, .2)), 'head': rx(24) * rz(20 * wave(t, .1)), 'abd': rx(-14) * ry(-6 * s), 'tip': rx(-6), 'cushion': ry(6 * wave(t, .3))}, jaws(20 + 15 * wave(t, 0, 3)))
    return hang(p, 0, 20 * wave(t, .2))
def cheer(t):
    """A clog dance: hips swing, the needles point left and right, the spindle whirls."""
    s = wave(t); j = abs(s); u = clamp(s * 1.6, -1, 1)
    p = merge({'body': move(.09 * u, 0, .05 + .12 * j) * ry(12 * u), 'head': ry(-20 * u) * rx(10), 'abd': ry(-20 * u) * rx(-10), 'spin': turn(720 * t), 'tip': ry(-18 * wave(t, .9)), 'cushion': size(1 + .10 * wave(t, .1, 2))}, jaws(16 + 16 * wave(t, 0, 4)))
    o = dict(a_l=(.34 + .24 * u, -.52, 1.02 + .26 * u), a_r=(-.34 + .24 * u, -.52, 1.02 - .26 * u))
    for k in 'bcd':
        for d in SGN: f = side(FOOT[k], d); up = max(0, wave(t, 0 if d == '_l' else .5)); o[k + d] = (f[0], f[1], f[2] + (.16 if k != 'c' else .06) * up)
    return hang(feet(p, **o), 0, 40 * wave(t, .85))
def spawn(t):
    """Comes down from the ceiling on its own thread, lands, shakes itself open."""
    z = track(t, (0, 2.3), (.42, .42), (.50, .52), (.62, 0), (1, 0)); b = track(t, (0, 0), (.62, 0), (.69, -.22), (.80, .05), (.92, 0), (1, 0)); k = ramp(t, .44, .57)
    p = merge({'root': move(0, 0, z) * rz(track(t, (0, -200), (.5, 0), (1, 0))), 'body': move(0, 0, b), 'abd': rx(-20 * (1 - ramp(t, .58, .72)) + 14 * bump(t, .62, .72, .9)), 'head': rz(22 * wave(t, 0, 3) * bump(t, .72, .85, .99)) * rx(-10 * bump(t, .6, .7, .85)), 'spin': turn(720 * ramp(t, 0, .6))}, jaws(20 * bump(t, .6, .8, 1)))
    if k < .02: p.update(curl(dict(DEAD, a=(.14, -.66, .40)), .3)); 
    elif k < 1:
        g = dict(p); feet(g, **{q + s: side(FOOT[q], s)[:2] + (FOOT[q][2] + z,) for q in 'abcd' for s in SGN}); L = blend(curl(dict(DEAD, a=(.14, -.66, .40)), .3), {n: g[n] for n in g if n[1:3] in ('up', 'lo')}, k); p.update(L)
    else: feet(p)
    p['thr_l'] = p['thr_r'] = size(max(ramp(t, .75, .92), .001))
    if t < .62: d = m.deltas(p, 'tip'); p['line'] = Pose(loc=d['root'].inverted() @ d['tip'] @ ax(.88) - ax(.9)) * size(1)      # hangs from the thread
    return hang(p, 0, 15 * wave(t, 0, 3) * (1 - ramp(t, .8, 1)))

m.clip('idle', 2.8, idle)
m.clip('walk', .8, lambda t: gait(t, .42, .13, .6, False), speed=.42 / (.6 * .8))
m.clip('run', .44, lambda t: gait(t, .62, .17, .5, True), speed=.62 / (.5 * .44))
m.clip('attack_a', .95, stab); m.clip('attack_b', 1.2, shot); m.clip('special', 1.6, trap)
m.clip('hit', .45, hit); m.clip('death', 1.5, death); m.clip('sleep', 3.2, sleep); m.clip('eat', 1.4, eat)
m.clip('work', 1.4, work); m.clip('carried', 1.3, carried); m.clip('cheer', .95, cheer); m.clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Needle one-two', 'melee', [.31, .51], 1.3, THREAD, about='Two quick stabs with the needle legs.')
m.attack('attack_b', 'Web shot', 'projectile', .65, 7, THREAD, effect='root', bone='tip', at=tuple(round(x, 3) for x in TIP), about='Whips the spindle over its head; the ball of thread glues feet to the floor.')
m.attack('special', 'Thread trap', 'area', .96, 1.5, THREAD, effect='root', radius=1.6, about='Slaps a sticky web on the floor; heroes in it stay where they are.')
m.done()
