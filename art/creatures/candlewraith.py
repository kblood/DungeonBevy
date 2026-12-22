"""Candlewraith: a ghost of melted crypt wax. Its head is a cold green flame in a brass dish; it carries its own snuffer on a chain."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

WAX, PALE, OLD, SHADE = '#dfcba4', '#fbf0d4', '#b3956a', '#4a3a38'
WINE, WINE2, BRASS, TEAL, MINT, CORE, VOID = '#7a1f3d', '#511430', '#d0a044', '#07915a', '#25d08a', '#d6ffd8', '#06282a'
m = Model('candlewraith', 'Candlewraith', height=1.8, side='dungeon', about='Drifts through closed doors and drinks the courage of the living.')

# ---- bones (it floats: the drips of the hem end at z = .08)
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .72), (0, .02, .92), 'root')
m.bone('skirt', (0, .02, .70), (0, .04, .42), 'hips')
m.bone('chest', (0, .02, .92), (0, -.02, 1.18), 'hips')
m.bone('head', (0, -.04, 1.25), (0, -.05, 1.5), 'chest')
m.bone('fl2', (0, -.02, 1.52), (0, .01, 1.68), 'head')
m.bone('fl3', (0, .02, 1.68), (0, .06, 1.84), 'fl2')
m.bones_lr('lick', (.14, -.01, 1.36), (.24, .02, 1.56), 'head')
m.bone('mouth', (0, -.22, 1.35), (0, -.30, 1.35), 'head')
m.bones_lr('arm', (.21, -.01, 1.11), (.38, -.02, .92), 'chest')
m.bones_lr('fore', (.38, -.02, .92), (.38, -.24, .76), 'arm')
m.bones_lr('hand', (.38, -.24, .76), (.38, -.36, .70), 'fore')
m.bones_lr('fing', (.38, -.36, .70), (.38, -.48, .63), 'hand')
for i in range(6):
    a = i * pi / 3; m.bone(f'hem{i}', (.28 * sin(a), .03 - .26 * cos(a), .42), (.33 * sin(a), .03 - .31 * cos(a), .15), 'skirt')
m.bone('cape1', (0, .15, 1.12), (0, .24, .80), 'chest')
m.bone('cape2', (0, .24, .80), (0, .38, .40), 'cape1')
m.bones_lr('stole', (.11, -.19, .90), (.13, -.30, .50), 'hips')
m.bone('cand', (.27, 0, 1.24), (.27, 0, 1.36), 'chest')
m.bone('snuff', (-.21, -.13, .78), (-.23, -.16, .52), 'hips')
m.bone('censer', (-.38, -.32, .70), (-.38, -.32, .42), 'hand_r', hidden=True)


def sheet(grid, colour, weight, th=.008):
    """Thin two-sided surface over a grid of points. colour(i, j) for each cell, weight(i, j) -> {bone: w} for each point."""
    ni, nj = len(grid), len(grid[0]); g = [[Vector(p) for p in r] for r in grid]; nor = {}
    for i in range(ni):
        for j in range(nj):
            a = g[min(i + 1, ni - 1)][j] - g[max(i - 1, 0)][j]; b = g[i][min(j + 1, nj - 1)] - g[i][max(j - 1, 0)]
            nor[i, j] = a.cross(b).normalized() * th
    groups = {}
    for i in range(ni - 1):
        for j in range(nj - 1): groups.setdefault(colour(i, j), []).append((i, j))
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
def hemw(a, k):
    """Weights at angle a (0 front, towards +X), k = 0 all skirt, 1 all hem."""
    x = (a / (pi / 3)) % 6; i = int(x) % 6; u = x - int(x); w = {f'hem{i}': (1 - u) * k, f'hem{(i + 1) % 6}': u * k}
    if k < 1: w['skirt'] = 1 - k
    return w

def brick(bone, at, s, color, rot=None, **kw):
    """Plain box of 12 triangles for small things."""
    q = rot.q if rot else Quaternion(); at = Vector(at); x, y, z = (a / 2 for a in s)
    m.raw([at + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z))],
          [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

# ---- melted body: rings (z, rx, ry, y), then a hem that runs out in drips
N = 14
RING = [(1.17, .10, .09, -.02), (1.12, .20, .15, -.01), (1.0, .215, .165, .01), (.85, .165, .145, .02), (.70, .205, .185, .02), (.54, .265, .245, .03), (.38, .32, .30, .03), (.24, .37, .345, .03)]
v, w = [Vector((0, -.02, 1.18))], [{'chest': 1.0}]
for r, (z, x, y, cy) in enumerate(RING):
    for j in range(N):
        a = 2 * pi * j / N; dz = (.085 if j % 2 else (-.07, -.02, -.10, -.04, -.08, 0, -.05)[j // 2]) if r == 7 else 0
        v.append(Vector((x * sin(a), cy - y * cos(a), z + dz)))
        w.append({'chest': 1.0} if r < 3 else {'chest': .5, 'hips': .5} if r == 3 else {'hips': .4, 'skirt': .6} if r == 4 else {'skirt': 1.0} if r == 5 else hemw(a, .55 if r == 6 else 1))
v.append(Vector((0, .03, .47))); w.append({'skirt': 1.0})
f = [[0, 1 + j, 1 + (j + 1) % N] for j in range(N)]
f += [[1 + i * N + j, 1 + (i + 1) * N + j, 1 + (i + 1) * N + (j + 1) % N, 1 + i * N + (j + 1) % N] for i in range(7) for j in range(N)]
m.raw(v, f, w, WAX, color2=PALE, shade=.10)
e = 1 + 7 * N; m.raw(v[e:], [[(j + 1) % N, j, N] for j in range(N)], w[e:], SHADE)                                       # dark inside
for j in range(0, N, 2):                                                                                            # the points of the hem run out in drips
    a = 2 * pi * j / N; z = .24 + (-.07, -.02, -.10, -.04, -.08, 0, -.05)[j // 2]; q = Vector((sin(a), -cos(a), 0)); c = Vector((.352 * sin(a), .03 - .327 * cos(a), z))
    m.tube([c + Vector((0, 0, .14)), c + Vector((0, 0, .03)), c - Vector((0, 0, .02)), Vector((c.x, c.y, .035 + .02 * (j % 3)))], [.022, .052, .036, .006], WAX, [f'hem{int(a / (pi / 3) + .5) % 6}'], seg=5)
for i, (a, z0, z1, r) in enumerate(((.35, .84, .42, .036), (1.15, .80, .50, .03), (1.9, .86, .36, .036), (3.6, .85, .40, .034), (4.4, .82, .54, .03), (5.0, .86, .38, .036), (5.85, .82, .5, .03))):    # runs of wax down the skirt
    def at(z):
        for (za, xa, ya, ca), (zb, xb, yb, cb) in zip(RING, RING[1:]):
            if zb <= z <= za: u = (za - z) / (za - zb); return Vector((lerp(xa, xb, u) * sin(a), lerp(ca, cb, u) - lerp(ya, yb, u) * cos(a), z))
    m.tube([at(z0), at(lerp(z0, z1, .5)), at(z1 + .04), at(z1)], [r * .5, r * .9, r * 1.25, r * .3], PALE, ['hips', 'skirt', 'skirt'], seg=4)
# ---- wine-red mantle, cape and stole
m.lathe('chest', (0, 0, .99), [(.27, -.02), (.285, .0), (.25, .07), (.20, .135), (.11, .175)], WINE, seg=12, squash=.80)
m.lathe('chest', (0, 0, .965), [(.262, 0), (.292, .005), (.292, .022), (.262, .03)], BRASS, seg=12, squash=.80, metal=True)
def cape(i, j):
    k = i / 6; a = (j / 6 - .5) * lerp(2.3, 1.7, k); r = lerp(.21, .52, k ** .9); z = lerp(1.12, .30, k)
    if i == 6: z += (.0, .10, -.05, .07, -.03, .12, .02)[j]
    return (r * sin(a), .0 + lerp(.17, .43, k) * (.35 + .65 * cos(a)) + .02 * (j % 2) * k, z)
def capew(i, j): k = clamp((i / 6 - .3) / .3); return {'cape1': 1 - k, 'cape2': k}
sheet([[cape(i, j) for j in range(7)] for i in range(7)], lambda i, j: WINE2 if i == 5 or j in (0, 5) else WINE, capew, th=.012)
for k, s, cut in ((1, '_l', 0), (-1, '_r', .10)):
    P = [(.12, -.215, 1.06), (.115, -.20, .95), (.11, -.195, .84), (.125, -.235, .70), (.135, -.295, .55), (.145, -.335, .44 + cut)]
    sheet([[((x - .05) * k, y - .005, z), (x * k, y - .02, z - (.04 if i == 5 else 0)), ((x + .05) * k, y + .02, z)][::1] for i, (x, y, z) in enumerate(P)], lambda i, j: BRASS if i == 4 else WINE, lambda i, j: {'chest': 1.0} if i < 1 else {'hips': 1.0} if i < 2 else {'stole' + s: 1.0}, th=.009)
m.lathe('hips', (.0, -.150, .86), [(.05, -.012), (.052, .0), (.03, .014)], '#b3243f', seg=8, rot=rx(-90) * rz(0))        # wax seal on the belly
m.tube([(.0, -.13, .875), (-.15, -.10, .84), (-.185, .02, .83), (0, .18, .85), (.185, .02, .84), (.15, -.10, .85), (0, -.13, .875)], .016, BRASS, 'hips', seg=4, metal=True)
# ---- brass dish with a ring to carry it, a wax pool and runs over its rim
D = ry(5)
m.lathe('chest', (0, -.02, 1.185), [(.09, -.02), (.21, .0), (.29, .045), (.305, .085), (.285, .085), (.25, .05), (.10, .035)], BRASS, seg=12, rot=D, metal=True)
m.lathe('chest', (0, -.02, 1.225), [(.24, 0), (.215, .03), (.12, .055), (.05, .075)], PALE, seg=10, rot=D)
m.tube([(-.06, .27, 1.25)] + [(-.06 + .0 * a, .335 + .075 * sin(b), 1.235 + .075 * cos(b)) for a, b in [(0, x * pi / 4 + .6) for x in range(6)]], .016, BRASS, 'chest', seg=4, metal=True)
for a, L in ((.5, .20), (1.5, .11), (-.35, .13), (-1.25, .24), (2.6, .2), (3.9, .16)):
    q = Vector((sin(a), -cos(a), 0)); c = Vector((0, -.02, 1.265 - .025 * sin(a)))
    m.tube([c + q * .20, c + q * .30 + Vector((0, 0, .012)), c + q * .315 - Vector((0, 0, L * .55)), c + q * .305 - Vector((0, 0, L))], [.03, .034, .024, .012], PALE, 'chest', seg=4)
m.tube([(0, -.03, 1.27), (.01, -.03, 1.33), (-.015, -.03, 1.40)], [.02, .018, .014], '#241a1c', 'chest', seg=5)                # wick
m.ball('chest', (-.015, -.03, 1.405), .022, MINT, seg=5, rings=4, glow=3)
# ---- stubs of candles on the left shoulder
for x, y, h in ((.225, -.05, .13), (.285, .035, .10), (.19, .07, .17)):
    m.tube([(x, y, 1.05), (x, y, 1.09 + h), (x, y, 1.10 + h)], [.040, .032, .015], (PALE, WAX)[h > .12], 'chest', seg=5)
    m.tube([(x, y, 1.11 + h), (x, y, 1.135 + h), (x, y, 1.19 + h)], [.010, .020, .002], MINT, 'cand', seg=4, glow=3)
# ---- the flame and its face
m.tube([(0, -.03, 1.265), (0, -.035, 1.32), (0, -.04, 1.43), (0, -.03, 1.55), (.01, -.005, 1.66), (-.005, .03, 1.76), (.02, .06, 1.86)], [.07, .185, .225, .185, .12, .06, .004], TEAL, ['head', 'head', 'fl2', 'fl3'], seg=9, glow=1.1)
m.tube([(.15, .0, 1.35), (.235, .02, 1.46), (.225, .03, 1.56), (.265, .05, 1.67)], [.06, .062, .036, .003], MINT, 'lick_l', seg=5, glow=1.2)
m.tube([(-.15, .0, 1.33), (-.23, .02, 1.42), (-.215, .03, 1.50), (-.25, .05, 1.58)], [.06, .058, .034, .003], MINT, 'lick_r', seg=5, glow=1.2)
m.tube([(0, .13, 1.36), (.02, .23, 1.47), (-.01, .23, 1.58), (.02, .28, 1.68)], [.07, .06, .036, .003], MINT, 'head', seg=5, glow=1.2)
m.tube([(.05, -.14, 1.56), (.06, -.15, 1.64), (.09, -.12, 1.74)], [.06, .04, .003], MINT, 'fl2', seg=5, glow=1.2)
m.ball('head', (0, -.14, 1.42), (.155, .13, .155), CORE, seg=10, rings=7, glow=1.1)
for k in (1, -1):
    m.ball('head', (.066 * k, -.245, 1.465), (.046, .034, .058 if k > 0 else .05), VOID, seg=7, rings=4, rot=ry(-18 * k))         # hollow eyes
    m.ball('head', (.060 * k, -.279, 1.455), (.013, .010, .015), MINT, seg=5, rings=3, glow=3)
    m.tube([(.018 * k, -.268, 1.500), (.07 * k, -.262, 1.532), (.145 * k, -.205, 1.575 + .02 * k)], [.012, .024, .003], VOID, 'head', seg=5)
m.ball('mouth', (0, -.243, 1.345), (.045, .034, .036), VOID, seg=7, rings=4)
for x in (-.022, .02): m.spike('mouth', (x, -.272, 1.375), (x, -.275, 1.335), .012, CORE, seg=4, glow=1.1)
# ---- sleeves of wax and long hands
m.tube([(.17, 0, 1.09), (.30, -.01, 1.03), (.38, -.02, .92), (.38, -.14, .835), (.38, -.225, .77)], [.085, .085, .075, .095, .125], WAX, ['arm_l', 'fore_l'], seg=7, mirror=True, color2=PALE)
m.ball('fore_l', (.38, -.232, .765), (.10, .035, .105), SHADE, seg=7, rings=3, rot=rx(-36), mirror=True)
for x, y, z, L in ((.38, -.12, .75, .17), (.31, -.14, .77, .09), (.45, -.17, .74, .12)): m.tube([(x, y, z + .05), (x, y, z - L * .6), (x, y, z - L)], [.034, .024, .006], WAX, 'fore_l', seg=4, mirror=True)
m.ball('hand_l', (.38, -.305, .725), (.068, .085, .045), PALE, seg=7, rings=5, rot=rx(-25), mirror=True)
for i in range(4):
    x = .323 + i * .038; o = (i - 1.5) * .014; L = (.9, 1.08, 1.0, .8)[i]
    m.tube([(x, -.35, .71), (x + o, -.35 - .09 * L, .69), (x + o * 1.6, -.35 - .15 * L, .635)], [.022, .021, .015], PALE, 'fing_l', seg=4, mirror=True)
    m.spike('fing_l', (x + o * 1.5, -.35 - .135 * L, .65), (x + o * 2, -.35 - .19 * L, .575), .018, MINT, seg=4, mirror=True, glow=1.2)
m.tube([(.325, -.28, .72), (.275, -.33, .70), (.265, -.385, .665)], [.024, .02, .006], PALE, 'hand_l', seg=5, mirror=True)
# ---- candle snuffer on its chain: at the belt, and the same in the hand for the rite
for b, o in (('snuff', Vector((-.205, -.135, .80))), ('censer', Vector((-.38, -.32, .70)))):
    for i in range(4): brick(b, o + Vector((0, 0, -.03 - i * .045)), (.03 if i % 2 else .014, .014 if i % 2 else .03, .045), BRASS, metal=True)
    m.lathe(b, o + Vector((0, 0, -.36)), [(.082, 0), (.086, .012), (.05, .07), (.03, .13), (.008, .17)], BRASS, seg=7, metal=True)
    m.ball(b, o + Vector((0, 0, -.352)), (.066, .066, .02), VOID, seg=6, rings=3)
# ---- effect props
m.bone('smoke', (-.38, -.32, .33), (-.38, -.32, .5), 'censer', hidden=True)
for i in range(4): m.ball('smoke', (-.38 + .05 * sin(i * 2), -.32 + .05 * cos(i * 2.3), .30 - .02 * i), .045 + .012 * i, '#8fd9c4', seg=5, rings=4, glow=.7)
m.bone('frost', (.38, -.42, .70), (.38, -.6, .70), 'hand_l', hidden=True)
for i in range(6):
    a = i * pi / 3; r = Vector((cos(a), 0, sin(a))); c = Vector((.38, -.42, .69)); m.spike('frost', c + r * .10, c + r * (.24 + .08 * (i % 3)) + Vector((0, -.12, 0)), .032, '#9fe8ff', seg=4, glow=1.5)
m.bone('glob', (-.38, -.36, .76), (-.38, -.36, .9), 'hand_r', hidden=True)
m.ball('glob', (-.38, -.36, .765), (.15, .15, .145), '#ffe48a', seg=8, rings=5, jitter=.02, glow=.9)
for i in range(5): a = i * 1.257; m.spike('glob', (-.38 + .08 * cos(a), -.36 + .08 * sin(a), .73), (-.38 + .10 * cos(a), -.36 + .10 * sin(a), .57 - .03 * (i % 2)), .045, '#ffe48a', seg=4, glow=.9)
m.bone('orb', (0, -.52, 1.08), (0, -.52, 1.25), 'chest', hidden=True)
m.ball('orb', (0, -.52, 1.08), .10, CORE, seg=7, rings=5, glow=3)
for i in range(6):
    a = i * pi / 3; r = Vector((cos(a), 0, sin(a))); t_ = Vector((-sin(a), 0, cos(a))); c = Vector((0, -.52, 1.08)); m.tube([c + r * .14, c + r * .20 + t_ * .05, c + r * .20 + t_ * .13], [.03, .024, .002], MINT, 'orb', seg=4, glow=3)
m.bone('puddle', (0, .02, 0), (0, .02, .1), 'root', hidden=True)
m.lathe('puddle', (0, .02, 0), [(.56, .004), (.55, .02), (.42, .035), (.1, .045)], WAX, seg=12)
for i in range(5): a = i * 1.26; m.ball('puddle', (.55 * cos(a), .02 + .52 * sin(a), .012), (.13 - .02 * (i % 3), .11, .018), WAX, seg=6, rings=3)
m.bone('wisp', (0, 0, .2), (0, 0, .5), None, hidden=True)
for i in range(5): m.ball('wisp', (.04 * sin(i * 2.1), .03 * cos(i * 1.7), .2 + .11 * i), (.05 + .012 * i,) * 3, ('#8fa9a4', '#b4c7c0')[i % 2], seg=5, rings=3)

# ================= motion =================
R0 = (.38, -.24, .76)
def mir(v): return (-v[0], v[1], v[2])
def fire(t, k=1.0, n=3, wild=1.0, side=0, back=0):
    """The flame head. k: size, side and back: blown over."""
    f = {'head': size(k, k, k * (1 + .045 * wild * wave(t, 0, n))), 'fl2': rx(back) * ry(side + 8 * wild * wave(t, -.1, n)) * size(1, 1, 1 + .10 * wild * wave(t, .2, n)), 'fl3': rx(back * 1.3) * ry(side * 1.3 + 15 * wild * wave(t, -.28, n)),
         'lick_l': ry(side * .8 + 9 * wild * wave(t, .1, n)) * size(1 + .15 * wild * wave(t, .4, n)), 'lick_r': ry(side * .8 - 9 * wild * wave(t, .45, n)) * size(1 + .15 * wild * wave(t, .9, n)),
         'cand': size(1, 1, 1 + .22 * wave(t, .3, n)) * ry(6 * wave(t, .6, n))}
    return f
def hem(t, flare=0, trail=0, side=0, rip=7, n=1):
    """The six parts of the hem: opened by `flare`, dragged back by `trail`, with a ripple that runs round."""
    p = {'skirt': rx(-trail * .45) * ry(side * .4)}
    for i in range(6): a = i * pi / 3; q = flare + rip * wave(t, i / 6, n); p[f'hem{i}'] = rx(q * cos(a) - trail * .7) * ry(-q * sin(a) + side * .6)
    return p
def drift(t, bob=.03, n=1, trail=0, flare=0, rip=7, sway=1.0):
    b = wave(t, 0, n)
    return merge(hem(t, flare, trail, 0, rip, n), {'hips': move(0, 0, bob * b), 'chest': rx(2.5 * wave(t, -.1, n)), 'cape1': rx(-trail * .18 - 3 + 3 * sway * wave(t, -.15, n)) * ry(2 * sway * wave(t, 0, n)),
                 'cape2': rx(-trail * .30 - 3 + 8 * sway * wave(t, -.32, n)) * ry(4 * sway * wave(t, -.2, n)), 'stole_l': rx(-trail * .25 + 4 * wave(t, -.2, n)), 'stole_r': rx(-trail * .25 + 4 * wave(t, .1, n)),
                 'snuff': rx(-trail * .5 + 5 * wave(t, -.2, n)) * ry(6 * wave(t, -.1, n))})
def hands(p, l=None, r=None, frame='chest', el=(.8, .35, -.55)):
    for s, k, h in (('_l', 1, l), ('_r', -1, r)):
        if h is not None: m.reach(p, 'arm' + s, 'fore' + s, m.point(p, frame, h) if frame else h, (k * el[0], el[1], el[2]))
    return p

def idle(t):
    p = merge(drift(t), fire(t), {'chest': rz(4 * wave(t, .1)), 'head': rz(12 * wave(t, .15)) * ry(4 * wave(t)), 'mouth': size(1, 1, 1 + .25 * wave(t, .2)), 'fing_l': rx(10 * wave(t, -.2)), 'fing_r': rx(10 * wave(t, .1)),
                                  'hand_l': rx(8 * wave(t, -.1)), 'hand_r': rx(8 * wave(t, .2))})
    return hands(p, (.38, -.24 + .02 * wave(t, .1), .77 + .035 * wave(t, -.1)), (-.38, -.24 + .02 * wave(t, .3), .77 + .035 * wave(t, .1)))
def glide(t, lean, trail, back):
    run = lean > 15
    p = merge(drift(t, .045 if run else .035, 1, trail, -13 if run else 0, 9 if run else 8), fire(t, 1, 3, 1, 0, back), {'hips': ry(4 * wave(t)) * move(.03 * wave(t, .25)) * rx(-lean), 'chest': rz(6 * wave(t, .1)), 'head': rx(lean * .7) * rz(-6 * wave(t, .1))})
    if run: p['mouth'] = size(1.1, 1, 1.6); p['fing_l'] = p['fing_r'] = rx(28 + 8 * wave(t)); p['hand_l'] = p['hand_r'] = rx(25); return hands(p, (.25, -.50, 1.08 + .05 * wave(t)), (-.25, -.50, 1.08 - .05 * wave(t)))
    return hands(p, (.36, -.28 + .06 * wave(t, .1), .80 + .03 * wave(t)), (-.36, -.28 - .06 * wave(t, .1), .80 - .03 * wave(t)))
def touch(t):
    c, s = bump(t, .02, .32, .46), bump(t, .34, .47, .95); yaw = track(t, (0, 0), (.32, 34), (.46, -36), (.62, -32), (1, 0))
    p = merge(drift(t, .01, 1, 26 * s - 8 * c), fire(t, 1 + .12 * s, 3, 1, -10 * s, 28 * s - 14 * c), {'hips': move(0, .10 * c - .30 * s, .07 * c + .01 * s) * rx(8 * c - 14 * s) * rz(yaw * .35), 'chest': rz(yaw * .65) * rx(5 * c - 10 * s), 'head': rz(-yaw * .8) * rx(-6 * c + 16 * s),
              'mouth': size(1 + .2 * s, 1, 1 + .8 * s), 'fore_l': size(1), 'cape2': rz(-yaw * .3)})
    hands(p, track(t, (0, R0), (.32, (.46, .16, 1.22)), (.46, (.10, -.62, 1.06)), (.62, (.08, -.60, 1.0)), (1, R0)), track(t, (0, mir(R0)), (.32, (-.30, -.34, .92)), (.48, (-.46, .12, .86)), (1, mir(R0))))
    p['hand_l'] = rx(44 * s + 40 * c) * size(1 + .45 * s); p['fing_l'] = rx(20 * s - 40 * c)
    if .40 < t < .80: p['frost'] = ry(120 * t) * size(track(t, (.40, .1), (.48, 1.15), (.62, .95), (.80, .01)))
    return p
def glob(t):
    c, s = bump(t, .22, .42, .54), bump(t, .46, .58, .95); yaw = track(t, (0, 0), (.18, 14), (.42, -34), (.58, 34), (.72, 24), (1, 0))
    p = merge(drift(t, .01, 1, 10 * s - 8 * c, 6 * c), fire(t, 1, 3, 1, 10 * c - 8 * s, 20 * s - 18 * c), {'hips': move(0, .10 * c - .10 * s, .07 * c + .03 * s) * rx(12 * c - 12 * s - 8 * bump(t, 0, .16, .3)), 'chest': rz(yaw) * rx(12 * c - 14 * s), 'head': rz(-yaw * .7) * rx(-10 * c + 14 * s),
              'mouth': size(1, 1, 1 + .5 * s)})
    hands(p, track(t, (0, R0), (.18, (.34, -.26, .84)), (.42, (.34, -.42, 1.16)), (.58, (.46, .08, .84)), (1, R0)),
          track(t, (0, mir(R0)), (.17, (-.07, -.34, .74)), (.24, (-.12, -.36, .80)), (.42, (-.50, .12, 1.38)), (.52, (-.30, -.22, 1.52)), (.60, (-.10, -.56, 1.0)), (.72, (-.02, -.46, .78)), (1, mir(R0))))
    p['hand_r'] = rx(20 * bump(t, 0, .18, .3) - 30 * c + 25 * s); p['fing_r'] = rx(60 * bump(t, .05, .2, .5) - 40 * s)
    if .10 < t < .56: p['glob'] = size(ramp(t, .10, .26) * 1.05 + .06 * wave(t, 0, 6), None, None)
    return p
def drain(t):
    c, s = bump(t, .02, .26, .38), ramp(t, .30, .40) * (1 - ramp(t, .80, .97)); q = s * wave(t, 0, 14)
    p = merge(drift(t, .01, 1, 24 * s - 8 * c, 16 * c + 6 * s, 5), fire(t, 1 - .22 * c + .30 * s, 9, 1 + .6 * s, 0, 30 * c - 34 * s), {'hips': move(0, .12 * c - .06 * s, .16 * c + .06 * s) * rx(13 * c - 9 * s), 'chest': rx(14 * c - 12 * s) * rz(1.2 * q), 'head': rx(16 * c - 2 * s) * rz(2 * q),
              'mouth': size(1 + .35 * s, 1 + .1 * s, 1 + 1.0 * s), 'cape1': rx(-8 * s), 'cape2': rx(-14 * s + 5 * q)})
    j = .012 * q
    l = track(t, (0, R0), (.26, (.60, .06, 1.40)), (.31, (.60, .06, 1.40)), (.40, (.20, -.40, 1.10)), (.80, (.20, -.42, 1.06)), (1, R0))
    hands(p, (l[0] + j, l[1], l[2] + j), (-l[0] + j, l[1], l[2] - j))
    p['hand_l'] = rx(60 * c + 30 * s) * rz(-26 * s); p['hand_r'] = rx(60 * c + 30 * s) * rz(26 * s); p['fing_l'] = p['fing_r'] = rx(-36 * c + 30 * s + 6 * q)
    if .30 < t < .90: p['orb'] = ry(-900 * t) * size(track(t, (.30, .1), (.42, 1.25), (.78, 1.55), (.90, .01)) + .08 * q)
    return p
def hit(t):
    k = bump(t, 0, .25, 1)
    p = merge(drift(t, .005, 1, -22 * k, 18 * k), fire(t, 1 - .25 * k, 2, 1, 42 * k, 46 * k), {'hips': move(0, .16 * k, .02 * k) * rx(18 * k) * rz(-10 * k), 'chest': rx(14 * k) * rz(-14 * k), 'head': rx(14 * k) * ry(14 * k), 'mouth': size(1 + .3 * k, 1, 1 + 1.2 * k), 'snuff': rx(40 * k)})
    return hands(p, track(t, (0, R0), (.25, (.58, -.16, 1.15)), (1, R0)), track(t, (0, mir(R0)), (.25, (-.52, -.30, 1.02)), (1, mir(R0))))
def death(t):
    f = track(t, (0, 1), (.12, 1.3), (.28, .75), (.36, .95), (.50, .001), (1, .001)); a = bump(t, 0, .14, .5); k = track(t, (0, 0), (.30, 0), (.55, .55), (.78, 1.03), (.88, .98), (1, 1)); z = 1 - .865 * k; w = 1 + .45 * k
    p = merge(drift(t, 0, 1, 0, 26 * k, 6 * (1 - k)), fire(t, max(f, .001), 5, 1.2, 0, 20 * a), {'root': size(w, w, z), 'hips': rx(12 * a - 6 * k), 'chest': rx(14 * a - 10 * k) * rz(16 * k), 'head': rx(12 * a), 'mouth': size(1 + .3 * a, 1, 1 + 1.3 * a), 'cand': size(max(1 - ramp(t, .4, .6), .001)),
              'puddle': size(max(k, .001) * .85, None, max(k, .001) * 1.6)})
    hands(p, track(t, (0, R0), (.14, (.52, -.22, 1.36)), (.30, (.46, -.30, 1.25)), (.62, (.54, -.18, .72)), (1, (.56, -.18, .66))), track(t, (0, mir(R0)), (.14, (-.52, -.22, 1.36)), (.30, (-.40, -.34, 1.2)), (.62, (-.50, -.28, .72)), (1, (-.52, -.30, .66))))
    if .48 < t < .98: g = (t - .48) / .5; p['wisp'] = move(.05 * sin(g * 6), 0, lerp(.55, 1.0, g) - .35 * k * (1 - g)) * size(bump(g, 0, .35, 1) * .9)
    return p
def sleep(t):
    b = wave(t); k = .42 + .04 * b
    p = merge(hem(t, 30, 0, 0, 1.5), fire(t, k, 3, .7, 6 * b), {'hips': move(0, 0, -.40 + .010 * b) * size(1.06), 'skirt': size(1.22, 1.22, .36 + .01 * b), 'chest': rx(-9 + 1.5 * b), 'cand': size(.4), 'cape1': rx(-12), 'cape2': rx(-14), 'stole_l': size(1, 1, .4) * rx(18), 'stole_r': size(1, 1, .45) * rx(18),
              'snuff': rx(30) * ry(26) * size(.75), 'puddle': size(.95 + .01 * b), 'mouth': size(1, 1, .3), 'hand_l': rx(-10), 'hand_r': rx(-14), 'fing_l': rx(-20), 'fing_r': rx(-20)})
    return hands(p, (.10, -.33, .90), (-.10, -.31, .92))
def eat(t):
    """Picks a scrap, drops it in its own flame, and the flame flares up."""
    g = bump(t, .46, .56, .90); a = track(t, (0, (-.36, -.36, .78)), (.10, (-.36, -.36, .78)), (.40, (-.10, -.42, 1.42)), (.52, (-.10, -.42, 1.40)), (.80, (-.36, -.36, .78)), (1, (-.36, -.36, .78))); c = wave(t, 0, 6) * bump(t, .50, .65, .95)
    p = merge(drift(t, .02), fire(t, 1 + .22 * g, 4, 1 + .5 * g), {'chest': rx(4 * g), 'head': rx(10 * bump(t, .15, .45, .8)), 'mouth': size(1 + .2 * g, 1, 1 + 1.1 * bump(t, .25, .44, .56) + .45 * c), 'hand_r': rx(50 * bump(t, .1, .42, .75)), 'fing_r': rx(30 * (1 - bump(t, .38, .48, .9)))})
    if t < .52: p['crumb'] = size(1.7 * ramp(t, 0, .1) * (1 - ramp(t, .46, .52)))
    return hands(p, (.22, -.34, .86 + .02 * wave(t)), a)
def work(t):
    """The crypt rite: swings the smoking snuffer, the other hand raised in blessing, head bowed."""
    s = wave(t); lag = wave(t, -.16)
    p = merge(drift(t, .02, 1, 0, 3), fire(t, 1, 4, .8, -7 * lag), {'chest': rz(9 * s) * rx(-5), 'head': rx(-9 + 4 * wave(t, 0, 2)) * rz(-8 * s), 'mouth': size(1, 1, 1 + .5 * wave(t, 0, 3)), 'snuff': size(.001), 'hand_l': rx(75), 'fing_l': rx(12 + 6 * s)})
    hands(p, (.30, -.32, 1.20 + .02 * wave(t, 0, 2)), (-.22 + .13 * s, -.44, 1.05 + .035 * abs(s)))
    d = m.deltas(p, 'hand_r')['hand_r'].to_quaternion()
    p['censer'] = Pose(d.inverted() @ (ry(-38 * lag) * rx(6)).q); p['smoke'] = move(-.05 * wave(t, -.3), 0, -.02) * size(.8 + .3 * wave(t, 0, 2))
    return p
def carried(t):
    k = wave(t, 0, 2); s = wave(t)
    p = merge(hem(t, 6, 0, 0, 6), fire(t, .9, 4, 1.4, 14 * s), {'root': move(0, 0, .28) * ry(8 * s), 'skirt': rx(20 * k) * ry(-10 * s), 'hem0': rx(16 * wave(t, -.12, 2)), 'hem3': rx(16 * wave(t, -.12, 2)), 'head': rz(18 * wave(t, .1, 2)), 'mouth': size(1.2, 1, 1.7 + .4 * k), 'cape1': rx(8 * k), 'cape2': rx(-14 * k), 'snuff': rx(-24 * wave(t, -.1, 2)),
              'stole_l': rx(16 * wave(t, -.1, 2)), 'stole_r': rx(16 * wave(t, .15, 2)), 'fing_l': rx(20 * k), 'fing_r': rx(-20 * k)})
    return hands(p, (.42, -.30 - .08 * k, 1.24 + .16 * k), (-.42, -.30 + .08 * k, 1.24 - .16 * k))
def cheer(t):
    """Tips its own flame like a hat, with a bow."""
    k = ramp(t, .02, .20) * (1 - ramp(t, .82, .98)); L = bump(t, .22, .42, .80); hold = .5 + .5 * wave(t, 0, 5)
    p = merge(drift(t, .01), fire(t, 1, 4, 1 + L), {'hips': move(0, .04 * L, .05 * hold * L) * rx(-14 * L), 'chest': rx(-13 * L) * rz(10 * L), 'mouth': size(1 + .5 * k, 1, 1 + .35 * k)})
    p['head'] = move(-.07 * L, -.05 * L, .26 * L) * ry(-22 * L) * rx(8 * L) * p['head']; p['cape2'] = rx(-14 * L)
    g = m.point(p, 'head', (-.21, -.10, 1.40)); h = m.point(p, 'chest', mir(R0))
    m.reach(p, 'arm_r', 'fore_r', h.lerp(g, k), (-.8, .2, -.5)); p['hand_r'] = rx(60 * k); p['fing_r'] = rx(24 * k)
    p['hand_l'] = rx(30 * L)
    return hands(p, blend3(R0, (.60, -.06, 1.12), ramp(t, .1, .35) * (1 - ramp(t, .75, .98))))
def blend3(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))
def spawn(t):
    """A pool of wax spreads, rises as a candle, then the flame bursts out."""
    z = track(t, (0, .02), (.15, .03), (.50, 1.10), (.60, .95), (.72, 1), (1, 1)); f = track(t, (0, .001), (.50, .001), (.62, 1.5), (.76, .9), (.88, 1.05), (1, 1)); w = track(t, (0, .2), (.15, 1.15), (.50, .90), (.62, 1.04), (.72, 1), (1, 1)); o = bump(t, .48, .62, .95)
    p = merge(drift(t, .01, 1, 0, 14 * o), fire(t, max(f, .001), 4, 1.3), {'root': size(w, w, z), 'cand': size(max(ramp(t, .6, .75), .001)), 'chest': rx(-16 * (1 - ramp(t, .4, .58)) + 10 * o), 'mouth': size(1 + .3 * o, 1, 1 + 1.1 * o),
              'puddle': size(bump(t, -.1, .16, .85) * 1.05 + .001, None, min(4, .9 / max(z, .05)))})
    return hands(p, track(t, (0, (.12, -.30, .9)), (.46, (.12, -.30, .9)), (.62, (.58, -.12, 1.32)), (.74, (.54, -.16, 1.2)), (1, R0)), track(t, (0, (-.12, -.30, .9)), (.46, (-.12, -.30, .9)), (.62, (-.58, -.12, 1.32)), (.74, (-.54, -.16, 1.2)), (1, mir(R0))))

m.bone('crumb', (-.38, -.47, .66), (-.38, -.47, .72), 'fing_r', hidden=True)
m.tube([(-.43, -.47, .655), (-.38, -.47, .665), (-.33, -.47, .655)], [.02, .012, .02], '#f3ead2', 'crumb', seg=5)     # a knuckle bone
for x in (-.43, -.33): m.ball('crumb', (x, -.47, .655), (.026, .03, .026), '#f3ead2', seg=5, rings=4)
m.clip('idle', 2.6, idle)
m.clip('walk', 1.2, lambda t: glide(t, 9, 22, 16), speed=1.2); m.clip('run', .8, lambda t: glide(t, 30, 46, 44), speed=3.0)
m.clip('attack_a', 1.0, touch); m.clip('attack_b', 1.2, glob); m.clip('special', 2.2, drain)
m.clip('hit', .45, hit); m.clip('death', 2.0, death); m.clip('sleep', 3.2, sleep); m.clip('eat', 2.0, eat)
m.clip('work', 2.0, work); m.clip('carried', 1.2, carried); m.clip('cheer', 1.8, cheer); m.clip('spawn', 1.8, spawn)
m.attack('attack_a', 'Cold touch', 'melee', .47, 1.3, '#9fe8ff', damage='cold', effect='slow')
m.attack('attack_b', 'Wax glob', 'projectile', .67, 7, PALE, radius=.6, effect='root', bone='hand_r', at=(-.38, -.36, .76), about='Hot wax that hardens round the feet.')
m.attack('special', 'Soul drain', 'beam', [.95, 1.2, 1.45, 1.7], 5, MINT, damage='magic', effect='drain', bone='orb', at=(0, -.52, 1.08), about='Drinks life through its hands; the flame grows.')
m.done()
