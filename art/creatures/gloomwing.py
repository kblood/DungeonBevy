"""Gloomwing: the scout. A big dusky moth with a cream mane, rust hind wings, burning eye-spots and a spyglass on its belt."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PLUM, FUR, MAUVE, DARK, RUST, CREAM, SAND, AMBER, BONE = '#46344f', '#6a4f6b', '#7f618a', '#2c2036', '#b8592c', '#ecd9b2', '#c39a68', '#ffc23c', '#f0e4c8'
LEATHER, BRASS, INK = '#5d3520', '#c9973f', '#150d1a'
m = Model('gloomwing', 'Gloomwing', height=1.5, side='dungeon', about='Flies ahead, spies on invaders and blinds them with wing dust.')

# ---- bones (it hovers: the talons hang at z = .25)
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .04, .74), (0, .02, .86), 'root')
m.bone('chest', (0, .02, .86), (0, -.02, 1.02), 'body')
m.bone('head', (0, -.05, 1.04), (0, -.08, 1.28), 'chest')
m.bone('abd1', (0, .07, .74), (0, .17, .58), 'body')
m.bone('abd2', (0, .17, .58), (0, .26, .36), 'abd1')
m.bones_lr('arm', (.15, -.04, .92), (.27, -.06, .78), 'chest')
m.bones_lr('fore', (.27, -.06, .78), (.22, -.24, .72), 'arm')
m.bones_lr('hand', (.22, -.24, .72), (.21, -.33, .70), 'fore')
m.bones_lr('leg', (.09, 0, .72), (.15, -.10, .55), 'body')
m.bones_lr('shin', (.15, -.10, .55), (.13, 0, .38), 'leg')
m.bones_lr('foot', (.13, 0, .38), (.13, -.1, .32), 'shin')
m.bones_lr('ant', (.07, -.10, 1.27), (.17, -.12, 1.42), 'head')
m.bones_lr('antt', (.17, -.12, 1.42), (.33, -.08, 1.52), 'ant')
m.bones_lr('lid', (.115, -.20, 1.19), (.115, -.20, 1.27), 'head', hidden=True)


def qwing(tilt, dih, k=1): return Quaternion((0, 1, 0), math.radians(-dih * k)) @ Quaternion((1, 0, 0), math.radians(tilt))
def line(pts, s):
    x = clamp(s) * (len(pts) - 1); i = min(int(x), len(pts) - 2); u = x - i
    return tuple(lerp(a, b, u) for a, b in zip(pts[i], pts[i + 1]))
def sheet(grid, colour, weight, th=.008, skip=()):
    """Thin two-sided surface over a grid of points. colour(i, j) for each cell, weight(i, j) -> {bone: w} for each point."""
    ni, nj = len(grid), len(grid[0]); g = [[Vector(p) for p in r] for r in grid]; nor = {}
    for i in range(ni):
        for j in range(nj):
            a = g[min(i + 1, ni - 1)][j] - g[max(i - 1, 0)][j]; b = g[i][min(j + 1, nj - 1)] - g[i][max(j - 1, 0)]
            nor[i, j] = a.cross(b).normalized() * th
    groups = {}
    for i in range(ni - 1):
        for j in range(nj - 1):
            if (i, j) not in skip: groups.setdefault(colour(i, j), []).append((i, j))
    for c, cells in groups.items():
        ix, v, w, f, edges = {}, [], [], [], {}
        def vert(p):
            if p not in ix:
                ix[p] = len(v); q = g[p[0]][p[1]]; v.extend((q + nor[p], q - nor[p])); w.extend((weight(*p),) * 2)
            return ix[p]
        for i, j in cells:
            k = [vert(p) for p in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]
            f += [k, [x + 1 for x in reversed(k)]]
            for a, b in zip(k, k[1:] + k[:1]):
                if (b, a) in edges: del edges[b, a]
                else: edges[a, b] = 1
        f += [[b, a, a + 1, b + 1] for a, b in edges]
        m.raw(v, f, w, c)

def brick(bone, at, s, color, rot=None, **kw):
    """Plain box of 12 triangles for small things."""
    q = rot.q if rot else Quaternion(); at = Vector(at); x, y, z = (a / 2 for a in s)
    m.raw([at + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z))],
          [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

# ---- wings
FR, HR = Vector((.10, .10, .99)), Vector((.09, .13, .90))        # roots
FT, FD, HT, HD = 28, 22, 8, -4                                   # tilt (rear up), dihedral
def fpt(x, y, z=0, k=1): p = FR + qwing(FT, FD) @ Vector((x, y, z)); return Vector((p.x * k, p.y, p.z))
def hpt(x, y, z=0, k=1): p = HR + qwing(HT, HD) @ Vector((x, y, z)); return Vector((p.x * k, p.y, p.z))
m.bones_lr('fw', FR, fpt(.38, -.05), 'chest'); m.bones_lr('fwt', fpt(.38, -.05), fpt(.95, -.12), 'fw')
m.bones_lr('hw', HR, hpt(.22, .22), 'chest'); m.bones_lr('hwt', hpt(.25, .30), hpt(.45, .70), 'hw')
FL = [(0, -.05), (.18, -.16), (.36, -.28), (.55, -.38), (.76, -.44), (1.0, -.40)]
FE = [(0, .10), (.16, .22), (.34, .29), (.55, .28), (.80, .16), (1.05, -.18)]
HL_ = [(0, -.02), (.22, .0), (.45, .06), (.63, .18), (.70, .34)]
HE = [(0, .10), (.05, .38), (.16, .60), (.38, .70), (.62, .56)]
def zig(i, j, n): return .035 * (1 if i % 2 else -.4) if j == n else 0
for k, s in ((1, '_l'), (-1, '_r')):
    grid = []
    for i in range(10):
        a, b = line(FL, i / 9), line(FE, i / 9); row = []
        for j in range(4):
            u = (0, .42, .78, 1)[j]; x, y = lerp(a[0], b[0], u), lerp(a[1], b[1], u) + zig(i, j, 3)
            row.append(fpt(x, y, .05 * sin(pi * u) * (1 - i / 14) - .05 * (i / 9) ** 2, k))
        grid.append(row)
    fk = lambda i, j: clamp((i / 9 - .24) / .16)
    sheet(grid, lambda i, j: DARK if i == 8 or (j == 2 and i) else SAND if i == 7 else PLUM if i < 2 else MAUVE,
          lambda i, j: {'fw' + s: 1 - fk(i, j), 'fwt' + s: fk(i, j)}, skip={(5, 2)} if k > 0 else ())          # left wing is torn
    grid = []
    for i in range(8):
        a, b = line(HL_, i / 7), line(HE, i / 7); row = []
        for j in range(4):
            u = (0, .42, .78, 1)[j]; row.append(hpt(lerp(a[0], b[0], u), lerp(a[1], b[1], u) + zig(i, j, 3), .04 * sin(pi * u), k))
        grid.append(row)
    hk = lambda i, j: clamp((max(i / 7, (0, .42, .78, 1)[j] * .8) - .3) / .3)
    sheet(grid, lambda i, j: DARK if j == 2 or i == 6 else PLUM if i == 0 else SAND if j == 0 and i in (2, 4) else RUST, lambda i, j: {'hw' + s: 1 - hk(i, j), 'hwt' + s: hk(i, j)})
    tail = [((.24, .60), (.40, .62)), ((.32, .74), (.41, .74)), ((.40, .86), (.47, .84)), ((.43, .95), (.57, .90)), ((.52, 1.05), (.59, 1.01))]
    sheet([[hpt(*a, -.01, k), hpt(*b, -.01, k)] for a, b in tail], lambda i, j: DARK if i < 2 else RUST, lambda i, j: 'hwt' + s and {'hwt' + s: 1.0})
    # eye-spots: rim, glow, pupil on both faces of the wing
    q, qh = Pose(qwing(FT, FD, k)), Pose(qwing(HT, HD, k))
    m.ball('fwt' + s, fpt(.60, -.07, .018, k), (.135, .155, .036), CREAM, seg=10, rings=3, rot=q)
    m.ball('fwt' + s, fpt(.60, -.07, .018, k), (.105, .12, .052), AMBER, seg=10, rings=3, rot=q, glow=1.8)
    m.ball('fwt' + s, fpt(.61, -.08, .018, k), (.045, .075, .070), INK, seg=6, rings=3, rot=q)
    m.ball('hwt' + s, hpt(.44, .38, .025, k), (.07, .07, .036), INK, seg=8, rings=3, rot=qh)
    m.ball('hwt' + s, hpt(.44, .38, .025, k), (.035, .035, .050), AMBER, seg=6, rings=3, rot=qh, glow=1.8)
    m.tube([FR.lerp(fpt(0, -.05), .5) * 1 if k > 0 else Vector((-FR.x, FR.y, FR.z)), fpt(.36, -.27, .0, k), fpt(.76, -.43, -.02, k), fpt(1.0, -.39, -.05, k)], [.035, .028, .02, .006], DARK, ['fw' + s, 'fwt' + s], seg=4)
    # feather antennae
    stem = [(.07, -.10, 1.27), (.12, -.13, 1.36), (.17, -.14, 1.43), (.24, -.13, 1.49), (.32, -.10, 1.53), (.40, -.05, 1.54), (.47, .01, 1.52)]
    rows = []
    for i in range(11):
        c = Vector(line(stem, i / 10)); d = (Vector(line(stem, min(i / 10 + .08, 1))) - Vector(line(stem, max(i / 10 - .08, 0)))).normalized()
        side = d.cross(Vector((0, -.75, .65))).normalized(); r = (.095 if i % 2 else .035) * sin(pi * (.12 + .84 * i / 10)) + .006
        rows.append([Vector(((c + side * o * r).x * k, (c + side * o * r).y, (c + side * o * r).z + (.02 if o else 0))) for o in (-1, 0, 1)])
    ak = lambda i: clamp((i / 10 - .25) / .25)
    sheet(rows, lambda i, j: CREAM if i % 4 < 2 else SAND, lambda i, j: {'ant' + s: 1 - ak(i), 'antt' + s: ak(i)}, th=.007)
brick('fwt_r', fpt(.44, .13, .045, -1), (.15, .12, .02), '#4f7a6c', rot=Pose(qwing(FT, FD, -1) @ Quaternion((0, 0, 1), .4)))      # sewn patch
for i in range(3): brick('fwt_r', fpt(.39 + .05 * i, .075 + .02 * i, .05, -1), (.012, .05, .02), CREAM, rot=Pose(qwing(FT, FD, -1) @ Quaternion((0, 0, 1), .4)))

# ---- body
m.ball('chest', (0, .02, .89), (.17, .15, .17), FUR, seg=9, rings=6)
m.ball('body', (0, .03, .74), (.135, .125, .12), PLUM, seg=8, rings=5)
P = [(0, .05, .78), (0, .12, .68), (0, .18, .58), (0, .225, .48), (0, .25, .38), (0, .25, .25)]; R = [.13, .175, .165, .135, .095, .012]
for i in range(5): m.tube([P[i], P[i + 1]], [R[i] * 1.06, R[i + 1] * (.95 if i < 4 else 1)], (PLUM, SAND)[i % 2] if i < 4 else RUST, 'abd1' if i < 2 else 'abd2', seg=8)
for ring, (n, r0, r1, z0, dz, c) in enumerate(((13, .12, .30, .98, .20, SAND), (12, .11, .27, 1.04, .10, CREAM))):       # mane
    for i in range(n):
        a = 2 * pi * (i + .5 * ring) / n; f = max(cos(a), 0)                       # longer in front: a bib
        s_ = sin(a)
        m.spike('chest', (r0 * .7 * s_, -.02 - r0 * .6 * cos(a), z0), (r1 * s_, -.02 - (r1 - .02 + .0 * f) * cos(a), z0 - dz - .06 * f - .02 * (i % 2)), .09, c, seg=3)
# ---- head
m.ball('head', (0, -.09, 1.17), (.205, .175, .165), FUR, seg=11)
m.ball('head', (0, -.18, 1.10), (.13, .105, .085), CREAM, seg=9, rings=5)
m.ball('head', (.115, -.195, 1.195), (.09, .08, .10), AMBER, seg=9, rings=5, glow=1.8, mirror=True)
m.ball('head', (.108, -.262, 1.19), (.032, .024, .062), INK, seg=6, rings=5, mirror=True)
m.ball('head', (.128, -.280, 1.222), (.014, .010, .016), '#ffffff', seg=5, rings=4, glow=2, mirror=True)
m.ball('lid_l', (.115, -.195, 1.195), (.098, .098, .108), FUR, seg=7, rings=4, mirror=True)
m.tube([(.030, -.275, 1.265), (.10, -.285, 1.30), (.215, -.20, 1.36)], [.022, .034, .004], DARK, 'head', seg=4, mirror=True)   # brows
m.ball('head', (0, -.285, 1.115), (.03, .02, .02), INK, seg=6, rings=4)            # nose
brick('head', (0, -.272, 1.062), (.10, .03, .022), INK, rot=ry(5))                 # crooked grin
m.spike('head', (.032, -.278, 1.066), (.036, -.292, .995), .016, BONE, seg=4, mirror=True)
for x, y, h in ((-.05, -.05, .09), (.0, -.10, .13), (.05, -.03, .10), (0, .04, .08)): m.spike('head', (x, y, 1.31), (x * 1.7, y + .05, 1.31 + h), .05, FUR, seg=4)
# ---- limbs
m.tube([(.13, -.03, .94), (.22, -.05, .85), (.27, -.06, .78)], [.06, .055, .04], FUR, 'arm_l', seg=5, mirror=True)
m.tube([(.27, -.06, .79), (.25, -.15, .75), (.22, -.24, .72)], [.042, .05, .03], PLUM, 'fore_l', seg=5, mirror=True)
m.ball('hand_l', (.22, -.265, .715), (.045, .045, .035), DARK, seg=6, rings=4, mirror=True)
for i in (-1, 0, 1): m.spike('hand_l', (.22 + i * .028, -.29, .715), (.215 + i * .045, -.385, .685), .016, BONE, seg=4, mirror=True)
m.tube([(.085, 0, .76), (.125, -.05, .65), (.15, -.10, .55)], [.075, .08, .045], FUR, 'leg_l', seg=6, mirror=True)
m.tube([(.15, -.10, .56), (.14, -.05, .47), (.13, 0, .38)], [.042, .036, .03], DARK, 'shin_l', seg=5, mirror=True)
m.ball('foot_l', (.13, -.03, .365), (.055, .07, .042), DARK, seg=6, rings=4, mirror=True)
for i in (-1, 0, 1): m.tube([(.13 + i * .035, -.07, .365), (.13 + i * .06, -.17, .345), (.13 + i * .068, -.215, .255)], [.028, .024, .002], BONE, 'foot_l', seg=4, mirror=True)
m.tube([(.13, .02, .365), (.13, .085, .34), (.13, .10, .27)], [.024, .02, .002], BONE, 'foot_l', seg=4, mirror=True)
# ---- scout's gear
m.tube([(-.15, -.07, .80), (0, -.115, .78), (.15, -.07, .76), (.165, .05, .75), (0, .17, .77), (-.165, .05, .79), (-.15, -.07, .80)], .024, LEATHER, 'body', seg=4)
brick('body', (0, -.13, .78), (.075, .035, .065), BRASS, metal=True)
m.box('body', (.20, .05, .67), (.10, .16, .15), LEATHER, rot=ry(-8)); m.box('body', (.218, .05, .72), (.105, .175, .06), '#7c4a2b', rot=ry(-8))
m.tube([(.19, .10, .70), (.23, .13, .90)], .028, CREAM, 'body', seg=6); m.tube([(.206, .112, .78), (.214, .118, .82)], .033, RUST, 'body', seg=6)   # map
m.bone('belt', (-.19, -.02, .76), (-.22, -.02, .56), 'body')
m.bone('glass', (-.115, -.28, 1.19), (-.115, -.55, 1.19), 'head', hidden=True)
for b, a, d in (('belt', Vector((-.19, -.02, .77)), Vector((-.03, .03, -.27))), ('glass', Vector((-.112, -.27, 1.19)), Vector((-.01, -.40, .02)))):
    m.tube([a, a + d * .5], .036, LEATHER, b, seg=7); m.tube([a + d * .42, a + d], [.044, .05], BRASS, b, seg=7, metal=True); m.tube([a + d * .97, a + d * 1.03], .042, '#8fd8e8', b, seg=7, glow=1)
m.bone('book', (0, -.36, .84), (0, -.36, .94), 'chest', hidden=True)
for k in (1, -1):
    brick('book', (.075 * k, -.375, .86), (.155, .022, .21), RUST, rot=rz(-14 * k)); brick('book', (.07 * k, -.352, .865), (.13, .03, .185), CREAM, rot=rz(-14 * k))
    brick('book', (.075 * k, -.390, .87), (.05, .01, .07), BRASS, rot=rz(-14 * k), metal=True)
# ---- effect props
m.bone('gust', (0, -.25, .85), (0, -.6, .85), 'root', hidden=True)
for i in range(4):
    r = .28 + .2 * i; z = .85 + (.16, -.12, .06, -.18)[i]
    pts = [(r * sin(a) * 1.05, -.2 - r * cos(a), z + .10 * sin(a * 2 + i)) for a in [math.radians(-58 + 19.34 * q) for q in range(7)]]
    m.tube(pts, [(.05 + .012 * i) * sin(pi * (.04 + .92 * q / 6)) for q in range(7)], ('#e9def7', '#bfa6dd')[i % 2], 'gust', seg=4, flat=.35, glow=.9)
m.bone('dust', (0, 0, .75), (0, 0, 1), 'root', hidden=True)
for i in range(20):
    a = i * 2.4; r = .35 + .65 * ((i * 5) % 21) / 21; z = .85 + .42 * sin(i * 1.7)
    if i % 3: m.ball('dust', (r * cos(a), r * sin(a), z), .022 + .012 * (i % 4), (AMBER, '#ffe9a8')[i % 2], seg=4, rings=2, glow=2.5)
    else: m.ball('dust', (r * cos(a), r * sin(a), z * .9), .09 + .02 * (i % 4), ('#a98bb8', '#d6c3dd')[i // 3 % 2], seg=6, rings=4, jitter=.025)

# ================= motion =================
HAND = {1: Vector((.22, -.24, .72)), -1: Vector((-.22, -.24, .72))}
def wing(up=0, tip=0, sweep=0, twist=0, hup=None, hsweep=None):
    """Both pairs. up: degrees raised, sweep: + back and - forward, twist: + front edge up."""
    hup, hsweep = up * .8 if hup is None else hup, sweep * .7 if hsweep is None else hsweep; p = {}
    for k, s in ((1, '_l'), (-1, '_r')):
        p['fw' + s] = rz(k * sweep) * ry(-k * up) * rx(twist); p['fwt' + s] = ry(-k * tip)
        p['hw' + s] = rz(k * hsweep) * ry(-k * hup) * rx(twist * .6); p['hwt' + s] = ry(-k * tip * .8)
    return p
def flap(t, n=3, amp=30, base=0, sweep=0, ph=0):
    return wing(base + amp * wave(t, ph, n), .75 * amp * wave(t, ph - .16, n), sweep, -9 * wave(t, ph + .25, n), base * .7 + .8 * amp * wave(t, ph - .08, n))
def air(t, n=3, bob=.03, dangle=1.0):
    """Body, belly, legs and feelers answering the wing beat."""
    b = -wave(t, -.1, n)
    return {'body': move(0, 0, bob * b), 'abd1': rx(5 * wave(t, -.2, n)), 'abd2': rx(7 * wave(t, -.32, n)), 'belt': rx(7 * wave(t, -.2, n)),
            'leg_l': rx(dangle * (4 * wave(t, -.2, n) + 6 * wave(t))), 'leg_r': rx(dangle * (4 * wave(t, -.2, n) - 6 * wave(t))), 'shin_l': rx(6 * wave(t, -.3, n)), 'shin_r': rx(6 * wave(t, -.3, n)),
            'ant_l': rx(5 * wave(t, -.15, n)), 'ant_r': rx(5 * wave(t, -.15, n)), 'antt_l': rx(9 * wave(t, -.3, n)), 'antt_r': rx(9 * wave(t, -.3, n))}
def hands(p, l=None, r=None, frame='chest'):
    """Hands to points given in the frame of a bone (rest space)."""
    for s, k, h in (('_l', 1, l), ('_r', -1, r)):
        if h is not None: m.reach(p, 'arm' + s, 'fore' + s, m.point(p, frame, h) if frame else h, (k * .9, .35, -.45))
    return p
def mir(v): return (-v[0], v[1], v[2])
def both(*keys):
    return lambda t: (track(t, *keys), mir(track(t, *keys)))
H0 = tuple(HAND[1])

def idle(t):
    p = merge(air(t), flap(t, 3, 27, 4), {'body': rz(3 * wave(t)) * move(.02 * wave(t)), 'head': rz(13 * wave(t, .1)) * ry(5 * wave(t, .3)), 'chest': rx(2 * wave(t, .2))})
    b = bump(t, .56, .62, .70)
    if b > .02: p['lid_l'] = p['lid_r'] = size(b)
    return hands(p, (.22, -.24 + .015 * wave(t, .1, 2), .73 + .02 * wave(t, 0, 2)), (-.22, -.24 + .015 * wave(t, .4, 2), .73 + .02 * wave(t, .35, 2)))
def fly(t, lean, amp, sway):
    p = merge(air(t, 3, .045, .5), flap(t, 3, amp, 4, 14 if lean > 30 else 5),
              {'body': move(sway * wave(t), 0, 0) * ry(5 * wave(t, .2)) * rx(-lean), 'head': rx(lean * .75) * rz(5 * wave(t)), 'abd1': rx(-lean * .15), 'leg_l': rx(-lean * .55), 'leg_r': rx(-lean * .5), 'shin_l': rx(-lean * .3), 'shin_r': rx(-lean * .4),
               'ant_l': rx(lean * .5), 'ant_r': rx(lean * .5)})
    if lean > 30: return hands(p, (.13, -.18, .70), (-.13, -.18, .70))
    return hands(p, H0, mir(H0))
def kick(t):
    y, z = track(t, (0, 0), (.30, .22), (.46, -.50), (.60, -.46), (1, 0)), track(t, (0, 0), (.30, .26), (.46, -.02), (.60, .02), (.82, .06), (1, 0))
    pitch = track(t, (0, 0), (.30, -22), (.45, 46), (.60, 38), (.82, -5), (1, 0))
    c = bump(t, .02, .28, .45); s = bump(t, .33, .46, .85)
    p = merge(air(t, 3, .03 * (1 - s)), {'body': move(0, y, z) * rx(pitch), 'head': rx(-pitch * .7), 'chest': rx(-8 * s), 'abd1': rx(-34 * s - 10 * c), 'abd2': rx(-26 * s)},
              wing(track(t, (0, 4), (.30, 58), (.42, 36), (.58, 30), (.72, -28), (.86, 26), (1, 4)), track(t, (0, 0), (.24, -10), (.34, 25), (.48, 20), (.76, 22), (.9, -15), (1, 0)), track(t, (0, 0), (.30, 12), (.44, 48), (.6, 38), (.75, 0), (1, 0)), 18 * c - 10 * s))
    p['leg_l'] = rx(75 * c + 66 * s) * ry(-7 * s); p['leg_r'] = rx(75 * c + 40 * s) * ry(7 * s); p['shin_l'] = rx(-85 * c + 38 * s); p['shin_r'] = rx(-85 * c + 28 * s); p['foot_l'] = p['foot_r'] = rx(30 * c + 52 * s) * size(1 + .5 * s)
    p['ant_l'] = p['ant_r'] = rx(30 * s - 12 * c)
    return hands(p, *both((0, H0), (.3, (.30, -.20, 1.0)), (.46, (.36, .10, .82)), (.62, (.34, .05, .82)), (1, H0))(t))
def gust(t):
    c, s = bump(t, .02, .30, .44), bump(t, .36, .46, .85); q = 2.5 * wave(t, 0, 9) * bump(t, .15, .32, .40)
    p = merge(air(t, 3, .02 * (1 - c)), {'body': move(0, .14 * c + track(t, (0, 0), (.4, 0), (.5, -.12), (.66, .16), (1, 0)), .14 * c - .04 * s) * rx(20 * c - 22 * s), 'head': rx(-12 * c + 14 * s), 'chest': rx(8 * c - 10 * s),
               'abd1': rx(-14 * c + 24 * s), 'abd2': rx(-14 * c + 20 * s), 'leg_l': rx(34 * s - 18 * c), 'leg_r': rx(28 * s - 24 * c), 'ant_l': rx(26 * c - 40 * s), 'ant_r': rx(26 * c - 40 * s)},
              wing(track(t, (0, 4), (.30, 52), (.38, 50), (.46, 2), (.60, -14), (.78, 24), (1, 4)) + q, track(t, (0, 0), (.3, 18), (.44, 34), (.56, -22), (.8, 12), (1, 0)),
                   track(t, (0, 0), (.30, 38), (.38, 38), (.47, -46), (.62, -52), (1, 0)), track(t, (0, 0), (.3, 22), (.38, 10), (.46, -62), (.64, -50), (1, 0)), hsweep=track(t, (0, 0), (.3, 15), (.38, 15), (.5, -38), (.64, -36), (1, 0))))
    if .42 < t < .84:
        g = (t - .42) / .42; p['gust'] = move(0, -.9 * g, 0) * size((.35 + 1.1 * g) * min(1, (1 - g) * 5))
    return hands(p, *both((0, H0), (.32, (.34, .02, .98)), (.46, (.20, -.38, .92)), (.64, (.22, -.36, .90)), (1, H0))(t))
def dust(t):
    c, o = bump(t, .02, .30, .42), bump(t, .34, .44, .96); turn = 720 * ramp(t, .36, .92)
    p = merge(air(t, 3, .02), {'body': move(0, 0, -.02 * c + .20 * o) * rz(turn) * rx(-26 * c + 10 * o), 'head': rx(-24 * c + 16 * o), 'abd1': rx(38 * c - 12 * o), 'abd2': rx(34 * c), 'leg_l': rx(62 * c) * ry(-22 * o), 'leg_r': rx(62 * c) * ry(22 * o),
               'shin_l': rx(-70 * c), 'shin_r': rx(-70 * c), 'ant_l': rx(-30 * c + 14 * o), 'ant_r': rx(-30 * c + 14 * o)},
              wing(track(t, (0, 4), (.30, -34), (.36, -34), (.43, 34), (.55, 6), (.67, 26), (.8, 4), (.9, 16), (1, 4)), track(t, (0, 0), (.3, -26), (.4, -30), (.5, 24), (.65, -8), (.8, 8), (1, 0)), track(t, (0, 0), (.30, -72), (.36, -72), (.44, 8), (1, 0)), -14 * c, hsweep=track(t, (0, 0), (.3, -40), (.36, -40), (.44, 6), (1, 0))))
    if c > .05: p['lid_l'] = p['lid_r'] = size(min(1, c * 1.6))
    if .37 < t < .97: p['dust'] = move(0, 0, .12 - .14 * ramp(t, .5, .97)) * rz(200 * t) * size(track(t, (.37, .05), (.55, 1.2), (.8, 1.4), (.97, .05)))
    return hands(p, *both((0, H0), (.3, (.07, -.24, .92)), (.36, (.07, -.24, .92)), (.44, (.42, -.12, 1.12)), (.8, (.38, -.12, 1.05)), (1, H0))(t))
def hit(t):
    k = bump(t, 0, .25, 1)
    return merge(air(t, 1, .02), wing(4 + 44 * k, 20 * k, -14 * k, 16 * k), {'body': move(0, .18 * k, .05 * k) * rx(26 * k) * rz(-12 * k), 'head': rx(-26 * k) * ry(14 * k), 'abd1': rx(30 * k), 'arm_l': ry(-50 * k), 'arm_r': ry(50 * k), 'leg_l': rx(35 * k), 'leg_r': rx(15 * k),
                 'ant_l': rx(-30 * k), 'ant_r': rx(-30 * k), 'lid_l': size(.95 * k), 'lid_r': size(.5 * k)})
def flat(turn, sweep, droop, hs, hd):
    """Wings laid level on the floor while the body is pitched by `turn`."""
    p = {}
    for k, s in ((1, '_l'), (-1, '_r')):
        p['fw' + s] = rx(-turn) * rz(k * sweep) * ry(k * droop) * rx(FT) * ry(k * FD); p['hw' + s] = rx(-turn) * rz(k * hs) * ry(k * hd) * rx(HT) * ry(k * HD)
        p['fwt' + s] = ry(-k * droop * .4); p['hwt' + s] = ry(-k * hd * .3)
    return p
DEAD = merge(flat(86, 8, 17, -4, 12), {'body': move(.05, .10, -.42) * rz(24) * rx(86), 'head': rx(10) * rz(28), 'abd1': rx(16), 'abd2': rx(34), 'leg_l': rx(62), 'leg_r': rx(38), 'shin_l': rx(-105), 'shin_r': rx(-88), 'foot_l': rx(-30), 'foot_r': rx(-20),
              'arm_l': rx(55), 'arm_r': rx(30), 'fore_l': rx(70) * rz(-30), 'fore_r': rx(60) * rz(30), 'ant_l': rx(12), 'ant_r': rx(25), 'lid_l': size(1), 'lid_r': size(1)})
def death(t):
    k = ramp(t, .12, .60); f = 1 - ramp(t, .35, .62)
    a = merge(air(t, 4, .04), flap(t, 5, 34, 18), {'body': move(0, 0, .16 * bump(t, 0, .16, .4)) * rz(-150 * ramp(t, .08, .6)), 'arm_l': ry(-55 * ramp(t, 0, .12)), 'arm_r': ry(55 * ramp(t, 0, .12)), 'head': rx(18 * ramp(t, 0, .12))})
    if t > .6: a = {}
    p = blend(a, DEAD, k); j = bump(t, .58, .66, .76); w = bump(t, .72, .80, .92) + .6 * bump(t, .86, .92, 1)
    p['body'] = p['body'] * move(0, 0, .07 * j + .13 * bump(t, .24, .42, .62))
    for s in ('_l', '_r'): p['lid' + s] = size(max(.001, ramp(t, .4, .6)))
    p['leg_l'] = p['leg_l'] * rx(14 * w); p['leg_r'] = p['leg_r'] * rx(-16 * w)
    return p
def sleep(t):
    b = wave(t)
    p = merge(flat(-72, 52, 20 - 1.5 * b, 40, 17 - b), {'body': move(0, .10, -.43 + .008 * b) * rx(-72), 'chest': size(1 + .025 * b), 'head': rx(36 + 2 * b) * rz(8), 'abd1': rx(-8 + 2 * b), 'abd2': rx(-12 + 3 * b), 'leg_l': rx(-8), 'leg_r': rx(-14), 'shin_l': rx(-28), 'shin_r': rx(-20), 'foot_l': rx(-50), 'foot_r': rx(-50),
               'ant_l': rx(14 + 3 * wave(t, -.1)), 'ant_r': rx(8 + 10 * bump(t, .5, .55, .62)), 'antt_l': rx(20), 'antt_r': rx(20), 'lid_l': size(1), 'lid_r': size(1)})
    return hands(p, (.17, -.50, .07), (-.19, -.46, .07), None)
def eat(t):
    n = .5 + .5 * wave(t, 0, 4); side = wave(t)
    p = merge(air(t, 3, .02), flap(t, 3, 20, 8), {'chest': rx(-4), 'head': rx(-12 - 7 * n) * rz(-10 * side), 'ant_l': rx(6 * n), 'ant_r': rx(6 * n), 'book': move(.05 * side, .055, .10 + .012 * n) * rx(24)})
    return hands(p, (.17, -.36, .84), (-.17, -.36, .84), 'book')
def work(t):
    look = track(t, (0, -34), (.30, -34), (.42, 6), (.55, 6), (.70, 36), (.86, 36), (1, -34)); u = track(t, (0, 6), (.42, 6), (.55, -8), (.7, 4), (1, 6))
    z = 1 + .14 * bump(t, .02, .10, .3) + .14 * bump(t, .72, .78, .86)
    p = merge(air(t, 3, .025), flap(t, 3, 24, 4), {'body': rz(look * .45) * rx(-6), 'chest': rz(look * .2), 'head': rz(look * .4) * rx(u), 'belt': size(.001), 'glass': size(1, z, 1), 'lid_l': size(1), 'leg_l': rx(-14)})
    hands(p, None, (-.13, -.36, 1.15), 'head')
    return hands(p, (.19, -.16, .80), None)          # left hand on the hip bag
def carried(t):
    k = wave(t, 0, 2); p = merge(air(t, 3, 0), flap(t, 3, 30, 14), {'root': move(0, 0, .22) * ry(8 * wave(t)), 'body': rx(-6), 'head': rx(16) * rz(16 * wave(t, 0, 2)), 'leg_l': rx(30 + 42 * k), 'leg_r': rx(30 - 42 * k), 'shin_l': rx(-30 + 25 * k), 'shin_r': rx(-30 - 25 * k),
                                  'abd1': rx(12 * wave(t, .2, 2)), 'abd2': rx(16 * wave(t, .1, 2))})
    p['fw_r'] = ry(14 + 30 * wave(t, .5, 3)); p['fwt_r'] = ry(20 * wave(t, .35, 3))              # beats out of time, in panic
    return hands(p, (.30, -.24, 1.05 + .12 * k), (-.30, -.24, 1.05 - .12 * k))
def cheer(t):
    r = 360 * ramp(t, .18, .82); z = track(t, (0, 0), (.14, -.10), (.5, .62), (.88, -.05), (1, 0)); k = bump(t, .12, .5, .9)
    p = merge(air(t, 3, .02), flap(t, 3, 30, 10, 20 * k), {'body': move(0, 0, z) * rx(r), 'abd1': rx(30 * k), 'abd2': rx(30 * k), 'leg_l': rx(50 * k) * ry(-24 * k), 'leg_r': rx(50 * k) * ry(24 * k), 'head': rx(14 * (1 - k)), 'ant_l': rx(-18 * k), 'ant_r': rx(-18 * k)})
    return hands(p, (.32, -.14, 1.20 + .05 * wave(t, 0, 3)), (-.32, -.14, 1.20 - .05 * wave(t, 0, 3)))
def spawn(t):
    z = track(t, (0, 1.05), (.28, .95), (.55, -.16), (.72, .10), (.86, -.02), (1, 0)); c = 1 - ramp(t, .38, .52)
    p = merge(air(t, 3, .02), {'root': size(ramp(t, -.02, .14)), 'body': move(0, 0, z) * rz(180 * c) * rx(180 * (1 - ramp(t, .22, .46))), 'abd1': rx(24 * c), 'leg_l': rx(-10 * c), 'leg_r': rx(-10 * c), 'head': rx(-14 * c)},
              wing(track(t, (0, -34), (.38, -34), (.52, 58), (.64, -22), (.76, 26), (.88, -8), (1, 4)), track(t, (0, -26), (.4, -26), (.52, -10), (.62, 28), (.74, -20), (.88, 12), (1, 0)), -72 * c, 0, hsweep=-40 * c))
    if c > .3: p['lid_l'] = p['lid_r'] = size(c)
    return hands(p, *both((0, (.07, -.22, .92)), (.40, (.07, -.22, .92)), (.54, (.42, -.1, 1.1)), (.75, (.36, -.14, 1.0)), (1, H0))(t))

m.clip('idle', 1.6, idle)
m.clip('walk', 1.0, lambda t: fly(t, 16, 31, .03), speed=1.5); m.clip('run', .8, lambda t: fly(t, 44, 36, .02), speed=3.6)
m.clip('attack_a', 1.1, kick); m.clip('attack_b', 1.2, gust); m.clip('special', 1.8, dust)
m.clip('hit', .45, hit); m.clip('death', 1.7, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 1.4, eat)
m.clip('work', 3.2, lambda t: work(t), ); m.clip('carried', 1.2, carried); m.clip('cheer', 1.3, cheer); m.clip('spawn', 1.6, spawn)
m.attack('attack_a', 'Dive kick', 'melee', .50, 1.3, BONE)
m.attack('attack_b', 'Wing gust', 'cone', .56, 3.5, '#cdb8e6', radius=2.0, effect='push', bone='chest', at=(0, -.4, .9), about='A beat of all four wings throws invaders back.')
m.attack('special', 'Blinding dust', 'area', .80, 0, '#ffd66b', damage='magic', radius=2.8, effect='blind', bone='chest', at=(0, 0, .9), about='Whirls and shakes glowing scales from its wings.')
m.done()
