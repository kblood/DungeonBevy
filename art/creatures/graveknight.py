"""Graveknight: a death knight who got out of his grave and kept the lid. Skull face under a horned black helm with one broken
horn, bone ribs over a sickly green core, grave candles on one shoulder, a mouldy cape, a great flail and a coffin lid as shield.
The flail chain and the cape are strands with a small physics run for every clip, so they lag, whip and settle by themselves."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PLATE, PLATE2, CLOTH, BONE, BONE2, RUST, IRON = '#4b4260', '#5d5276', '#2b2534', '#e6d7a4', '#9c8862', '#a85a30', '#6f6a78'
CAPE, MOULD, WOOD, WOOD2, DARK, GREEN = '#2f5c40', '#93a04c', '#6a412c', '#95623a', '#191220', '#8dff5a'
m = Model('graveknight', 'Graveknight', height=2.3, side='dungeon', seed=4,
          about='Elite fighter of the crypt. Raises the dead, and never lets go of his own coffin lid.')
V = Vector

# ================= bones =================
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hips', (0, 0, .94), (0, 0, 1.16), 'root')
m.bone('chest', (0, 0, 1.18), (0, 0, 1.62), 'hips')
m.bone('core', (0, -.28, 1.40), (0, -.28, 1.55), 'chest')
m.bone('head', (0, 0, 1.70), (0, -.04, 2.20), 'chest')
m.bone('jaw', (0, -.07, 1.82), (0, -.30, 1.70), 'head')
m.bone('eyes', (0, -.31, 1.97), (0, -.31, 2.05), 'head')
m.bone('tab', (0, -.23, .92), (0, -.27, .42), 'hips')
m.bones_lr('pad', (.40, .02, 1.60), (.62, .02, 1.66), 'chest')
m.bone('flames', (-.50, .02, 1.86), (-.50, .02, 1.98), 'pad_r')
m.bones_lr('arm', (.46, .02, 1.55), (.66, .10, 1.24), 'chest')
m.bones_lr('fore', (.66, .10, 1.24), (.66, -.20, 1.04), 'arm')
m.bones_lr('hand', (.66, -.20, 1.04), (.66, -.34, .98), 'fore')
m.bones_lr('leg', (.20, 0, .92), (.23, -.07, .52), 'hips')
m.bones_lr('shin', (.23, -.07, .52), (.23, .03, .13), 'leg')
m.bones_lr('foot', (.23, .03, .13), (.23, -.20, .08), 'shin')
FIST = V((-.66, -.30, 1.0)); HD = V((-.15, -.70, .70)).normalized(); TIP = FIST + HD * .58
LINK, NL = .125, 5
CH = [TIP - V((0, 0, LINK * i)) for i in range(NL + 1)]; CH.append(CH[-1] - V((0, 0, .19)))      # last point: middle of the ball
for i in range(NL): m.bone(f'chain{i + 1}', CH[i], CH[i + 1], f'chain{i}' if i else 'hand_r')
m.bone('ball', CH[NL], CH[NL + 1], f'chain{NL}')
CP = {}
for s, x0, x1 in (('l', .34, .60), ('c', 0, 0), ('r', -.34, -.60)):
    CP[s] = [V((lerp(x0, x1, k), y, z)) for k, y, z in ((0, .27, 1.60), (.35, .40, 1.16), (.7, .47, .72), (1, .54, .22))]
    for i in range(3): m.bone(f'cape_{s}{i + 1}', CP[s][i], CP[s][i + 1], f'cape_{s}{i}' if i else 'chest')
LC, LQ = V((.82, -.40, .96)), rz(40)                                     # coffin lid: its middle and the way it looks
m.bone('lid', LC, LC + V((0, 0, .5)), 'hand_l')
m.bone('burst', LC + LQ.q @ V((0, -.16, 0)), LC + LQ.q @ V((0, -.4, 0)), 'lid', hidden=True)
m.bone('wisp', (.66, -.42, 1.02), (.66, -.42, 1.2), 'hand_l', hidden=True)
m.bone('trail', (-.35, -.10, 1.35), (-.35, -.10, 1.6), 'root', hidden=True)
m.bone('ring', (0, 0, .03), (0, 0, .3), 'root', hidden=True)
m.bone('dead_a', (0, 0, 0), (0, 0, .3), 'root', hidden=True)
m.bone('dead_b', (0, 0, 0), (0, .1, .3), 'root', hidden=True)

def box(bone, at, size3, color, rot=None, taper=1.0, **kw):
    """A plain box: 12 triangles."""
    q = rot.q if rot else Quaternion(); x, y, z = (a / 2 for a in size3)
    m.raw([V(at) + q @ V((i * x * k, j * y * k, h * z)) for h, k in ((-1, 1), (1, taper)) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
          [[3, 2, 1, 0], [4, 5, 6, 7]] + [[i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i] for i in range(4)], bone, color, **kw)
def spike(bone, base, tip, r, color, seg=4, **kw):
    """A plain pyramid."""
    a, b = V(base), V(tip); d = (b - a).normalized(); s = d.cross(V((0, 1, 0)) if abs(d.y) < .8 else V((1, 0, 0))).normalized(); o = d.cross(s)
    m.raw([a + (s * cos(2 * pi * i / seg) + o * sin(2 * pi * i / seg)) * r for i in range(seg)] + [b], [list(range(seg))[::-1]] + [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)

# ================= body =================
m.tube([(0, 0, .86), (0, 0, 1.02), (0, 0, 1.22), (0, 0, 1.42), (0, 0, 1.58), (0, 0, 1.69)],
       [(.23, .19), (.25, .20), (.33, .25), (.42, .30), (.38, .27), (.17, .16)], PLATE, ['hips', 'chest'], seg=12, metal=True)
m.ball('core', (0, -.285, 1.40), (.055, .05, .17), GREEN, seg=6, rings=5, glow=3.5)
for z, a, b in ((1.27, .35, .262), (1.39, .41, .295), (1.51, .40, .285)):                  # bone ribs over the plate
    m.tube([(.035, -b - .02, z - .02), (a * .55, -b * .86 - .02, z + .02), (a * .93, -b * .42, z + .06)], [.036, .033, .014], BONE, 'chest', seg=4, mirror=True)
m.lathe('chest', (0, 0, 1.60), [(.30, 0), (.29, .05), (.21, .14), (.20, .16)], PLATE2, seg=10, squash=.85, metal=True)     # gorget
m.lathe('hips', (0, 0, .91), [(.262, 0), (.285, .045), (.262, .09)], RUST, seg=12, squash=.82, metal=True)                 # belt
box('hips', (0, -.25, .955), (.15, .06, .13), BONE, taper=.7)
for x in (-.03, .03): spike('hips', (x, -.278, .94), (x, -.274, .995), .022, DARK)
m.plate('tab', [(-.10, .90), (-.13, .52), (-.07, .58), (-.03, .40), (.03, .50), (.09, .43), (.12, .56), (.10, .90)], .05, MOULD, at=(0, -.25, 0), color2=CAPE)
box('leg_l', (.17, -.195, .77), (.21, .07, .30), PLATE2, rot=rx(6), taper=.85, metal=True, mirror=True)                 # tassets
box('leg_l', (.315, .0, .78), (.07, .25, .30), PLATE, rot=ry(-10), taper=.85, metal=True, mirror=True)
m.tube([(.07, -.245, .625), (.27, -.235, .625)], .024, BONE, 'leg_l', seg=5, mirror=True)
# a dry funeral bouquet still in his belt, and the grave keys
for x, y, z, c in ((-.33, -.20, 1.13, '#c98a3a'), (-.25, -.26, 1.17, '#a8527c'), (-.38, -.13, 1.08, '#a8527c')):
    spike('hips', (-.26, -.17, .86), (x, y, z), .018, '#6d7a3a', seg=3); m.ball('hips', (x, y, z), .05, c, seg=5, rings=3, jitter=.012)
# ================= head =================
m.ball('head', (0, -.10, 1.99), (.205, .22, .215), BONE, seg=9, rings=6)
box('head', (0, -.20, 1.845), (.27, .22, .13), BONE, taper=1.15)
m.ball('head', (0, -.14, 1.775), (.11, .13, .06), DARK, seg=5, rings=3)
m.ball('head', (0, -.20, 1.765), (.07, .07, .04), GREEN, seg=5, rings=3, glow=2)                    # light in the throat
m.ball('head', (.09, -.288, 1.965), (.070, .046, .072), DARK, seg=7, rings=4, mirror=True)          # eye holes
m.ball('eyes', (.088, -.332, 1.965), (.042, .022, .036), GREEN, seg=6, rings=4, glow=5, mirror=True)
spike('head', (.0, -.318, 1.862), (0, -.322, 1.925), .034, DARK, seg=4)                           # nose hole
for i in range(5): x = (i - 2) * .045; spike('head', (x, -.30 + abs(x) * .3, 1.80), (x, -.305 + abs(x) * .3, 1.735), .026, '#f7eecb', seg=4)
m.tube([(.155, -.04, 1.83), (.145, -.16, 1.725), (0, -.29, 1.685), (-.145, -.16, 1.725), (-.155, -.04, 1.83)], [.035, .05, .06, .05, .035], BONE, 'jaw', seg=6)
for i in range(4): x = (i - 1.5) * .05; spike('jaw', (x, -.285 + abs(x) * .4, 1.70), (x, -.29 + abs(x) * .4, 1.765), .024, '#f7eecb', seg=4)
# ---- helm
m.ball('head', (0, .03, 2.05), (.272, .262, .255), PLATE, seg=10, rings=7, metal=True)
m.ball('head', (0, -.10, 2.12), (.238, .262, .15), PLATE2, seg=9, rings=5, metal=True)
box('head', (.115, -.345, 2.075), (.25, .06, .065), BONE, rot=ry(-20) * rz(16), taper=.7, mirror=True)      # angry bone brows
box('head', (.225, -.13, 1.86), (.055, .25, .30), PLATE2, rot=rx(-10) * ry(-6), taper=1.0, metal=True, mirror=True)
spike('head', (.215, -.23, 1.74), (.19, -.33, 1.63), .045, BONE, seg=4, mirror=True)
m.tube([(0, .10, 1.80), (0, .22, 1.76), (0, .30, 1.70)], [(.24, .12), (.25, .06), (.26, .02)], PLATE2, 'head', seg=8, metal=True)
for y, z, h in ((-.12, 2.25, .13), (.05, 2.28, .16), (.20, 2.20, .15)): spike('head', (0, y, z), (0, y + .10, z + h), .045, RUST, seg=4, metal=True)
m.tube([(.20, .02, 2.12), (.40, .03, 2.15), (.58, .0, 2.27), (.66, -.06, 2.46), (.60, -.14, 2.66)], [.105, .10, .082, .055, .006], BONE2, 'head', seg=7, color2='#fff3c4')
m.tube([(-.20, .02, 2.12), (-.37, .03, 2.15), (-.48, .0, 2.25)], [.10, .092, .078], BONE2, 'head', seg=7, color2=BONE)     # the broken one, splintered
for a in range(4): g = a * pi / 2 + .4; e = V((-.48, 0, 2.25)) + V((.55 * cos(g), .8 * sin(g), .55 * cos(g))) * .055; spike('head', e, e + V((-.07 + .02 * a, 0, .16 - .045 * (a % 3))), .045, BONE, seg=3)
m.tube([(.25, .02, 2.13), (.33, .027, 2.14)], .118, RUST, 'head', seg=7, metal=True, mirror=True)
# ================= shoulders =================
P = V((.51, .02, 1.60)); T = ry(24)
m.lathe('pad_l', P, [(.215, -.19), (.24, -.12), (.18, .0)], PLATE, seg=8, rot=T, metal=True, mirror=True)
m.lathe('pad_l', P, [(.25, -.05), (.26, .0), (.215, .11), (.09, .185)], PLATE2, seg=8, rot=T, metal=True, mirror=True)
m.lathe('pad_l', P, [(.272, -.065), (.272, -.015)], BONE, seg=8, rot=T, mirror=True)
for a, b in (((.56, .02, 1.76), (.66, .02, 2.02)), ((.66, -.08, 1.70), (.83, -.14, 1.90)), ((.66, .12, 1.70), (.83, .20, 1.90))): spike('pad_l', a, b, .055, BONE, seg=5)
for x, y, r, h in ((-.50, .0, .052, .20), (-.60, -.09, .042, .13), (-.58, .11, .045, .10)):          # grave candles
    m.lathe('pad_r', (x, y, 1.72 if x > -.55 else 1.70), [(r * 1.8, 0), (r * 1.15, .05), (r, h)], '#efe3bf', seg=6)
    z = (1.72 if x > -.55 else 1.70) + h; m.tube([(x, y, z), (x, y, z + .045), (x, y, z + .13)], [.014, .034, .003], GREEN, 'flames', seg=5, glow=5)
# ================= limbs =================
m.tube([(.44, .02, 1.56), (.56, .06, 1.40), (.66, .10, 1.24)], [.12, .10, .09], CLOTH, ['arm_l', 'arm_l', 'fore_l'], seg=7, mirror=True)
m.ball('fore_l', (.67, .11, 1.24), (.105, .105, .105), PLATE2, seg=6, rings=4, metal=True, mirror=True)
spike('fore_l', (.68, .18, 1.25), (.72, .34, 1.30), .05, BONE, seg=5, mirror=True)
m.tube([(.66, .07, 1.22), (.66, -.06, 1.133), (.66, -.17, 1.06)], [.085, .115, .15], PLATE, 'fore_l', seg=8, metal=True, mirror=True)
m.tube([(.66, -.15, 1.073), (.66, -.19, 1.047)], [.158, .158], BONE, 'fore_l', seg=8, mirror=True)
m.ball('hand_l', (.66, -.29, 1.0), (.105, .125, .11), CLOTH, seg=6, rings=4, mirror=True)
box('hand_l', (.66, -.30, 1.06), (.20, .19, .09), PLATE2, rot=rx(-20), metal=True, taper=.8, mirror=True)
for i in range(3): spike('hand_l', (.60 + i * .06, -.35, 1.08), (.60 + i * .06, -.40, 1.13), .028, BONE, seg=4, mirror=True)
for y, z in ((.0, 1.18), (-.07, 1.13)): m.tube([(-.66, y + .02, z + .012), (-.66, y - .02, z - .012)], .132, RUST, 'fore_r', seg=7, metal=True)
m.tube([(.20, 0, .97), (.22, -.03, .74), (.23, -.07, .52)], [.165, .15, .115], CLOTH, ['leg_l', 'leg_l', 'shin_l'], seg=8, mirror=True)
m.ball('shin_l', (.23, -.10, .53), (.115, .10, .115), PLATE2, seg=6, rings=4, metal=True, mirror=True)
spike('shin_l', (.23, -.17, .55), (.24, -.30, .63), .05, BONE, seg=5, mirror=True)
m.tube([(.23, -.06, .47), (.23, -.01, .30), (.23, .03, .10)], [.11, .15, .14], PLATE, 'shin_l', seg=8, metal=True, mirror=True)
m.box('foot_l', (.235, -.06, .075), (.23, .42, .15), PLATE2, metal=True, taper=.8, bevel=.35, mirror=True)
spike('foot_l', (.235, -.24, .06), (.24, -.42, .11), .075, BONE, seg=5, mirror=True)

# ================= cape: two thin sheets with folds and a torn hem =================
def cape():
    nx, hem = 9, [.34, .16, .42, .20, .30, .14, .46, .18, .36]; rows = 6; ver, wt, fa = [], [], []
    for side in (0, 1):
        for r in range(rows + 1):
            for c in range(nx):
                u = c / (nx - 1) * 2 - 1; k = r / rows; z = lerp(1.64, hem[c], k)
                q = clamp((1.60 - z) / 1.38); w = lerp(.40, .74, q)
                y = track(q, (0, .27), (.32, .40), (.64, .47), (1, .54)) - .10 * abs(u) ** 2 * (1 - q * .4) + (.035 if c % 2 else -.02) * q + side * .025
                ver.append((u * w, y, z))
                x = q * 3 - .0; i = min(int(x), 2); f = clamp((x - i) * 1.6 - .8) * .5; ws = {}
                segs = {i + 1: 1 - f, min(i + 2, 3): f} if f and i < 2 else {i + 1: 1.0}
                sides = {'c': 1 - abs(u), ('l' if u > 0 else 'r'): abs(u)}
                for a, p in segs.items():
                    for b, v in sides.items():
                        if p * v > .001: ws[f'cape_{b}{a}'] = ws.get(f'cape_{b}{a}', 0) + p * v
                if r == 0: ws = {'chest': 1.0}
                wt.append(ws)
    n = nx * (rows + 1); I = lambda s, r, c: s * n + r * nx + c
    for r in range(rows):
        for c in range(nx - 1):
            if (r, c) == (4, 5): continue                                        # a moth hole
            fa += [[I(0, r, c), I(0, r, c + 1), I(0, r + 1, c + 1), I(0, r + 1, c)][::-1], [I(1, r, c), I(1, r, c + 1), I(1, r + 1, c + 1), I(1, r + 1, c)]]
        for c in (0, nx - 1): fa.append([I(0, r, c), I(1, r, c), I(1, r + 1, c), I(0, r + 1, c)])
    for c in range(nx - 1): fa.append([I(0, rows, c), I(0, rows, c + 1), I(1, rows, c + 1), I(1, rows, c)])
    m.raw(ver, fa, wt, MOULD, color2=CAPE)
cape()
m.tube([(.42, .10, 1.66), (.26, .24, 1.70), (0, .30, 1.72), (-.26, .24, 1.70), (-.42, .10, 1.66)], [.05, .08, .09, .08, .05], CAPE, 'chest', seg=6)

# ================= flail =================
m.tube([FIST - HD * .26, FIST - HD * .20, FIST + HD * .40, FIST + HD * .50], [.045, .032, .032, .04], WOOD, 'hand_r', seg=6)
m.tube([FIST + HD * .42, FIST + HD * .52, FIST + HD * .60], [.05, .06, .03], RUST, 'hand_r', seg=6, metal=True)
spike('hand_r', FIST - HD * .24, FIST - HD * .40, .05, BONE, seg=5)
def link(bone, a, b, turn):
    c, h = (a + b) / 2, (a - b).length * .66; v, f = [], []
    for i in range(6):
        g = 2 * pi * i / 6 + pi / 6
        for rr, dy in ((1, 0), (.55, .022), (.55, -.022)):
            v.append(c + (V((cos(g) * .058 * rr, dy, sin(g) * h * (rr if rr == 1 else .7))) if turn else V((dy, cos(g) * .058 * rr, sin(g) * h * (rr if rr == 1 else .7)))))
    for i in range(6):
        for k in range(3):
            q = [i * 3 + k, i * 3 + (k + 1) % 3, (i + 1) % 6 * 3 + (k + 1) % 3, (i + 1) % 6 * 3 + k]; f.append(q if not turn else q[::-1])
    m.raw(v, f, bone, IRON if turn else RUST, metal=True)
for i in range(NL): link(f'chain{i + 1}', CH[i], CH[i + 1], i % 2)
B = CH[-1]; BR = .165
m.ball('ball', B, BR, IRON, seg=8, rings=6, metal=True)
m.lathe('ball', B, [(BR * .99, -.03), (BR * 1.07, 0), (BR * .99, .03)], GREEN, seg=8, glow=2.6)
for a in range(4):
    g = a * pi / 2; spike('ball', B + V((cos(g), sin(g), 0)) * BR * .9, B + V((cos(g), sin(g), 0)) * (BR + .14), .055, BONE, seg=4)
    g += pi / 4
    for z in (-.65, .65): d = V((cos(g) * .76, sin(g) * .76, z)); spike('ball', B + d * BR * .9, B + d * (BR + .13), .05, BONE, seg=4)
spike('ball', B - V((0, 0, BR * .9)), B - V((0, 0, BR + .15)), .055, BONE, seg=4)

# ================= the coffin lid =================
LID = [(-.17, -.64), (.17, -.64), (.35, .28), (.19, .64), (-.19, .64), (-.35, .28)]
def L(x, y, z): return LC + LQ.q @ V((x, y, z))
def slab(k, y0, y1, kk, col, **kw):
    v = [L(x * k, y0, z * (1 - (1 - k) * .6)) for x, z in LID] + [L(x * k * kk, y1, z * (1 - (1 - k * kk) * .6)) for x, z in LID] + [L(0, y0, 0), L(0, y1 - .015, 0)]
    m.raw(v, [[i, (i + 1) % 6, 6 + (i + 1) % 6, 6 + i] for i in range(6)] + [[(i + 1) % 6, i, 12] for i in range(6)] + [[6 + i, 6 + (i + 1) % 6, 13] for i in range(6)], 'lid', col, **kw)
slab(1.0, .045, -.04, .95, WOOD, color2='#7c4d34'); slab(.78, -.035, -.075, .9, WOOD2, color2='#a8743f')
for z, w in ((.36, .68), (-.42, .47)):
    box('lid', L(0, -.03, z), (w, .13, .07), IRON, rot=LQ, metal=True)
    for x in (-w * .40, w * .40): m.ball('lid', L(x, -.10, z), (.03, .03, .03), BONE, seg=5, rings=3)
for tri in ([(-.15, .24), (.15, .24), (0, .03)], [(0, .05), (.15, -.18), (-.15, -.18)]):          # a glowing hourglass: time is over
    m.raw([L(x, -.075, z) for x, z in tri] + [L(x * .86, -.115, .03 + (z - .03) * .92) for x, z in tri], [[0, 1, 2][::-1], [3, 5, 4][::-1], [0, 1, 4, 3], [1, 2, 5, 4], [2, 0, 3, 5]], 'lid', GREEN, glow=2.2)
for z in (.26, -.20): m.tube([L(-.20, -.10, z), L(.20, -.10, z)], .03, BONE, 'lid', seg=5)
for i in range(3): m.tube([L(.10 - i * .05, -.088, -.26), L(.04 - i * .05, -.082, -.36)], .011, DARK, 'lid', seg=3)      # his own scratches
box('lid', L(-.36, -.01, .10), (.09, .10, .15), RUST, rot=LQ * ry(18), metal=True)               # torn hinge
m.ball('lid', L(.27, -.03, .44), (.11, .07, .08), '#6f8a3c', seg=5, rings=3, rot=LQ, jitter=.02); m.ball('lid', L(-.15, -.03, -.60), (.10, .07, .07), '#6f8a3c', seg=5, rings=3, rot=LQ, jitter=.02)
m.tube([L(-.02, .04, .14), L(-.02, .13, .04), L(-.02, .04, -.10)], .03, '#3a2418', 'lid', seg=4)     # strap

# ================= effect props =================
n = 12; star = [L((.62 if i % 2 else .30) * cos(2 * pi * i / n) * .9, -.17, (.62 if i % 2 else .30) * sin(2 * pi * i / n) * 1.25) for i in range(n)]
m.raw(star + [L(0, -.26, 0), L(0, -.13, 0)], [[i, (i + 1) % n, n] for i in range(n)] + [[(i + 1) % n, i, n + 1] for i in range(n)], 'burst', '#a6ff62', glow=1.6)
m.ball('wisp', (.66, -.42, 1.04), (.075, .07, .08), GREEN, seg=6, rings=5, glow=2.5); spike('wisp', (.66, -.42, 1.08), (.70, -.38, 1.27), .055, GREEN, seg=5, glow=2.5)
for x in (-.03, .03): spike('wisp', (.66 + x, -.475, 1.03), (.66 + x, -.485, 1.08), .018, DARK)
def trail():
    c = V((-.35, -.10, 1.35)); v, f = [], []
    for i in range(10):
        a = math.radians(i * 13); k = i / 9; r1, r0 = 1.42 - .12 * k, lerp(.85, 1.28, k ** .7)
        for r in (r0, r1): v.append(c + V((0, -cos(a) * r, sin(a) * r)))
    for i in range(9): q = [2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2]; f += [q, q[::-1]]
    m.raw(v, f, 'trail', GREEN, glow=2.5)
trail()
rv = [V((cos(a) * r, sin(a) * r, z)) for a in [2 * pi * i / 20 for i in range(20)] for r, z in ((.86, .03), (.95, .10), (1.0, .03))]
m.raw(rv, [[i * 3 + k, (i * 3 + 3) % 60 + k, (i * 3 + 3) % 60 + k + 1, i * 3 + k + 1][::-1] for i in range(20) for k in (0, 1)], 'ring', GREEN, glow=2.5)
for i in range(6):                                                                                  # dead hands from the floor
    a = math.radians(-60 + 60 * i + (12 if i % 2 else -8)); r = 1.25 + .22 * (i % 3); c = V((cos(a) * r, sin(a) * r, 0)); b = 'dead_b' if i % 2 else 'dead_a'
    h, tw = .46 + .10 * (i % 3), a + i; s, o = V((cos(tw), sin(tw), 0)), V((-sin(tw), cos(tw), 0))
    m.tube([c, c + V((0, 0, h * .6)), c + V((0, 0, h))], [.075, .045, .055], '#5fae3e', b, seg=4, glow=.9)
    m.ball(b, c + V((0, 0, h + .06)), .085, GREEN, seg=5, rings=3, glow=1.6)
    for j in range(3):
        u = (j - 1) * .065; g = c + s * u + V((0, 0, h + .10))
        m.tube([g, g + s * u * .9 + o * .03 + V((0, 0, .13)), g + s * u * 1.3 + o * .12 + V((0, 0, .19))], [.026, .024, .008], GREEN, b, seg=3, glow=1.6)

# ================= posing helpers =================
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
RW, RD, LW = (-.72, -.22, 1.06), (-.28, -.62, .72), (.70, -.22, 1.05)
def fire(t, n=3, k=1.0): return {'flames': size(1, 1, max(k * (1 + .2 * wave(t, 0, n)), .001)) * ry(5 * wave(t, .3, n)), 'core': size(1 + .10 * wave(t))}
def arms(p, rw=RW, d=RD, lw=LW, lq=None, rb=(-.7, .8, -.3), lb=(.6, .8, -.3), up=True):
    """Hands to places in the chest's own space; d: where the flail handle points; lq: turn of the lid from its rest."""
    D = m.deltas(p, 'chest')['chest']; q = D.to_quaternion(); R = q.to_matrix()
    m.reach(p, 'arm_r', 'fore_r', D @ V(rw), R @ V(rb), last='hand_r', last_pose=Pose(q @ HD.rotation_difference(V(d).normalized())))
    m.reach(p, 'arm_l', 'fore_l', D @ V(lw), R @ V(lb), last='hand_l', last_pose=Pose(q @ (lq.q if lq else Quaternion())))
    for s in 'lr': p['pad_' + s] = Pose(Quaternion().slerp(p['arm_' + s].q, .42)) * p.get('pad_' + s, Pose())
    return p
def feet(p, l=(0, 0, 0), r=(0, 0, 0), lt=0, rt=0, bend=(0, -1, 0)):
    for g, o, a in ((LEGS[0], l, lt), (LEGS[1], r, rt)):
        b = (bend[0] * (1 if g is LEGS[0] else -1), bend[1], bend[2])
        m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + V(o), b, last=g['f'], last_pose=rx(a))
    return p
def place(p, bone, at, rot, k=1.0):
    """Puts a bone (its head at a place in the world) by k of the way from where it is."""
    if k <= 0: return p
    D = m.deltas(p, bone); par = D[m.bones[bone][2]]; h = m.bones[bone][0]; pq = par.to_quaternion()
    pos = (D[bone] @ h).lerp(V(at), k); q = D[bone].to_quaternion().slerp(rot.q, k)
    p[bone] = Pose(pq.inverted() @ q, par.inverted() @ pos - h); return p
FRONT = rz(-40); FLAT = rx(90) * rz(-40)                                 # the lid upright and looking ahead; the lid on its back

# ================= strands: chain and cape =================
STR = [dict(at='hand_r', pts=CH, bones=[f'chain{i + 1}' for i in range(NL)] + ['ball'], inv=[0] + [1] * NL + [.12], keep=.9985, low=[0] + [.045] * NL + [BR + .07], ball=True)]
STR += [dict(at='chest', pts=CP[s], bones=[f'cape_{s}{i}' for i in (1, 2, 3)], inv=[0, 1, 1, 1], keep=.984, low=[0, .05, .05, .05], ball=False) for s in 'lcr']
for s in STR: s['len'] = [(b - a).length for a, b in zip(s['pts'], s['pts'][1:])]
IDLE0 = {}
HITP = (.20, -1.95)                                                     # where the ball lands in attack_a
def strands(name, secs, fn, loop, wind=0.0, floor=True, tail=.72, settle=True):
    """Runs the strands along a clip; gives the clip's function with their turns added."""
    N = max(8, round(secs * 60)); SUB = 4; dt = secs / N / SUB; g = V((0, wind, -9.8)); runs = []
    fr = [m.deltas(fn(i / N)) for i in range(N + 1)]
    fr = [{b: d[b] for b in ('hand_r', 'chest', 'hips', 'head')} for d in fr]
    inv = [{b: d[b].inverted() for b in ('chest', 'hips')} for d in fr]
    for si, s in enumerate(STR):
        pts = [fr[0][s['at']] @ q for q in s['pts']]
        if s['ball']:
            for i in range(1, len(pts)): pts[i] = pts[i - 1] - V((0, 0, s['len'][i - 1]))
        if si in IDLE0 and not loop and floor: pts = [q.copy() for q in IDLE0[si]]
        old = [q.copy() for q in pts]; rec = []
        passes = 4 if loop else 1
        pre = 0 if (si in IDLE0 and not loop and floor) else 60
        order = [0] * pre + [i for _ in range(passes) for i in range(N)]
        def solve(i, a0, a1, f):
            pts[0] = a0.lerp(a1, f)
            for j in range(1, len(pts)):
                v = (pts[j] - old[j]) * s['keep']; old[j] = pts[j].copy(); pts[j] = pts[j] + v + g * dt * dt
            lo = pts[0] + V((0, 0, 0))
            for _ in range(14):
                for j, ln in enumerate(s['len']):
                    d = pts[j + 1] - pts[j]; e = d.length or 1e-6; wa, wb = (0 if j == 0 else s['inv'][j]), s['inv'][j + 1]
                    c = d * ((e - ln) / e / (wa + wb)); pts[j] = pts[j] + c * wa; pts[j + 1] = pts[j + 1] - c * wb
                for j in range(1, len(pts)):
                    if s['ball']:
                        if j > 3:
                            a, b = fr[i]['hips'] @ V((0, 0, .75)), fr[i]['head'] @ V((0, -.05, 2.05)); ab = b - a
                            c = a + ab * clamp((pts[j] - a).dot(ab) / ab.length_squared); d = pts[j] - c; R = .34 + (BR + .08 if j == len(pts) - 1 else 0)
                            if d.length < R: pts[j] = c + d.normalized() * R
                    else:
                        b = 'chest' if j == 1 else 'hips'; q = inv[i][b] @ pts[j]; y = s['pts'][j].y - .05
                        if q.y < y: q.y = y; pts[j] = fr[i][b] @ q
                    if floor and pts[j].z < s['low'][j]:
                        pts[j].z = s['low'][j]; old[j].x = lerp(old[j].x, pts[j].x, .10); old[j].y = lerp(old[j].y, pts[j].y, .10)
        for n, i in enumerate(order):
            a0, a1 = fr[i][s['at']] @ s['pts'][0], fr[i if n < pre else i + 1][s['at']] @ s['pts'][0]
            if n >= pre and (n - pre) >= (passes - 2) * N or passes == 1 and n >= pre: rec.append([q.copy() for q in pts])
            for u in range(SUB): solve(i, a0, a1, (u + 1) / SUB)
        rec.append([q.copy() for q in pts])
        if loop:
            prev, cur = rec[:N + 1], rec[N:]; cur = cur[:N + 1]
            rec = [[a.lerp(b, ramp(i / N, .6, 1)) for a, b in zip(cur[i], prev[i])] for i in range(N + 1)]
        elif settle and si in IDLE0:
            rec = [[a.lerp(b, ramp(i / N, tail, 1)) for a, b in zip(rec[i], IDLE0[si])] for i in range(N + 1)]
        runs.append(rec)
        if name == 'idle': IDLE0[si] = [q.copy() for q in rec[0]]
    def out(t):
        p = dict(fn(t)); D = m.deltas(p); x = clamp(t) * N; i = min(int(x), N - 1); f = x - i
        for s, rec in zip(STR, runs):
            P = [a.lerp(b, f) for a, b in zip(rec[i], rec[i + 1])]; q = D[s['at']].to_quaternion()
            for j, b in enumerate(s['bones']):
                r = (s['pts'][j + 1] - s['pts'][j]).rotation_difference(q.inverted() @ (P[j + 1] - P[j])); p[b] = Pose(r); q = q @ r
        return p
    return out
def clip(name, secs, fn, speed=None, **kw): m.clip(name, secs, strands(name, secs, fn, name in LOOPS, **kw), speed=speed)

# ================= clips =================
def idle(t):
    b, s = wave(t), wave(t, .12)
    p = merge({'hips': move(.018 * s, 0, -.030 + .012 * b), 'chest': rx(-4 + 2.2 * b) * ry(1.5 * s), 'head': rx(3 - 2.5 * wave(t, -.08)) * rz(7 * wave(t, .3)),
               'jaw': rx(5 + 4 * b), 'tab': rx(3 * b)}, fire(t, 4))
    return feet(arms(p, rw=(-.72, -.22, 1.06 + .02 * b), d=(-.28 + .05 * s, -.62, .72 + .05 * b), lw=(.70, -.22, 1.05 + .02 * wave(t, -.1))), (.05, -.10, 0), (-.05, .08, 0))
def base(p, **kw): return arms(p, **kw)
S_L, S_R = (.05, -.10, 0), (-.05, .08, 0)                                # the stance of idle
def walk(t):
    s, c = wave(t), wave(t, .25)                                        # left foot lands at t = 0
    p = merge({'hips': move(-.045 * s, 0, -.095 - .035 * wave(t, .05, 2)) * rx(-4) * ry(3.5 * s) * rz(-7 * c), 'chest': rx(-6 + 2.5 * wave(t, .1, 2)) * rz(13 * wave(t, .22)) * ry(-4 * s),
               'head': rx(8 - 3 * wave(t, .2, 2)) * rz(-6 * wave(t, .22)) * ry(-2 * s), 'jaw': rx(6 + 5 * wave(t, .1, 2)), 'tab': rx(12 + 8 * wave(t, .1, 2))}, fire(t, 4))
    arms(p, rw=(-.74, -.20 - .13 * c, 1.02), d=(-.35, -.62, .62 + .12 * c), lw=(.70, -.24 + .08 * c, 1.06 + .02 * s), lq=rz(4 * c))
    return m.step(p, t, LEGS, .62, .17, .62)
def run(t):
    s, c = wave(t), wave(t, .25)
    p = merge({'hips': move(-.03 * s, 0, -.12 + .05 * wave(t, .62, 2)) * rx(-13) * ry(4 * s) * rz(-9 * c), 'chest': rx(-12 + 4 * wave(t, .3, 2)) * rz(16 * wave(t, .22)) * ry(-4 * s),
               'head': rx(20 - 4 * wave(t, .4, 2)) * rz(-7 * c), 'jaw': rx(16 + 6 * wave(t, 0, 2)), 'tab': rx(28 + 12 * wave(t, .1, 2))}, fire(t, 3))
    arms(p, rw=(-.80, .02 - .10 * c, 1.20 + .04 * s), d=(-.55, .35, .75), lw=(.42, -.46 + .05 * c, 1.18), lq=rz(-26 + 4 * c) * rx(6))
    return m.step(p, t, LEGS, .84, .22, .46)
def swing(t):
    """One and a half turns over the head, then down on the floor with the whole body behind it."""
    a = math.radians(-100 - 520 * (ramp(t, .10, .50) * .5 + clamp((t - .10) / .40) * .5)); wh = ramp(t, .06, .16) * (1 - ramp(t, .46, .53))
    d = V(track(t, (0, RD), (.12, (-.3, -.4, .9)), (.49, (-.1, .55, .8)), (.575, (.10, -1, .15)), (.64, (.12, -1, -.38)), (.78, (.10, -1, -.25)), (1, RD))).normalized()
    d = d * (1 - wh) + V((.62 * cos(a), .62 * sin(a), .85)) * wh
    w = track(t, (0, RW), (.15, (-.70, -.10, 1.80)), (.46, (-.62, .02, 2.02)), (.57, (-.42, -.52, 1.55)), (.64, (-.34, -.62, 1.16)), (.78, (-.40, -.56, 1.10)), (1, RW))
    lean = track(t, (0, -4), (.14, 3), (.45, 13), (.60, -30), (.70, -35), (.82, -24), (1, -4)); tw = track(t, (0, 0), (.18, -10), (.46, -26), (.60, 20), (.75, 22), (1, 0))
    st = ramp(t, .44, .56) * (1 - ramp(t, .82, .97)); up = bump(t, .44, .50, .56) + bump(t, .82, .90, .98)
    p = merge({'hips': move(0, track(t, (0, 0), (.42, .08), (.60, -.20), (.78, -.18), (1, 0)), track(t, (0, -.03), (.40, -.02), (.50, .02), (.62, -.20), (.78, -.17), (1, -.03))) * rz(tw * .4) * rx(lean * .3),
               'chest': rx(lean * .8) * rz(tw * .7) * ry(-8 * bump(t, .1, .35, .55)), 'head': rx(-lean * .75 + 3) * rz(-tw * .8) , 'jaw': rx(track(t, (0, 5), (.4, 8), (.55, 34), (.7, 26), (1, 5))), 'tab': rx(20 * st)}, fire(t, 6))
    arms(p, rw=w, d=d, lw=track(t, (0, LW), (.4, (.74, -.30, 1.16)), (.6, (.82, .02, 1.12)), (.78, (.80, .0, 1.10)), (1, LW)), lq=rz(12 * bump(t, .45, .6, .95)), rb=(-1, .35, -.2))
    feet(p, (.05, -.10, 0), (-.05, .08 - .42 * st, .16 * up), rt=-14 * up)
    if .50 < t < .74: p['trail'] = rx(track(t, (.50, 95), (.572, -48), (.74, -54))) * size(track(t, (.50, .8), (.56, 1.32), (.64, 1.32), (.74, .01)))
    if .585 < t < .82: p['ring'] = move(*HITP, 0) * size(.95 * ramp(t, .575, .76)) * size(1, 1, 1 - ramp(t, .66, .82))
    return p
def bash(t):
    """Turns away behind the lid, then drives it ahead with the shoulder and a long step."""
    k = ramp(t, .40, .51) * (1 - ramp(t, .70, .96)); c = bump(t, .02, .32, .46); up = bump(t, .36, .44, .51) + bump(t, .74, .84, .94)
    tw = track(t, (0, 0), (.32, 30), (.52, -30), (.66, -26), (1, 0)); jolt = bump(t, .50, .54, .62)
    p = merge({'hips': move(0, track(t, (0, 0), (.32, .15), (.51, -.36), (.68, -.32), (1, 0)), track(t, (0, -.03), (.32, -.15), (.44, -.06), (.52, -.13), (.68, -.12), (1, -.03))) * rz(tw * .45),
               'chest': rx(track(t, (0, -4), (.32, 4), (.52, -20), (.60, -13), (.72, -15), (1, -4))) * rz(tw * .65), 'head': rx(7 * k) * rz(-tw * .9), 'jaw': rx(5 + 26 * k), 'tab': rx(24 * k)}, fire(t, 5))
    arms(p, rw=track(t, (0, RW), (.32, (-.60, -.42, 1.20)), (.55, (-.88, .22, 1.18)), (.72, (-.86, .16, 1.15)), (1, RW)), d=track(t, (0, RD), (.32, (.2, -.5, .85)), (.55, (-.75, .45, .45)), (.72, (-.75, .4, .4)), (1, RD)),
         lw=track(t, (0, LW), (.32, (.66, -.06, 1.14)), (.51, (.34, -.70, 1.28)), (.57, (.33, -.62, 1.27)), (.70, (.34, -.64, 1.26)), (1, LW)), lq=rz(track(t, (0, 0), (.32, -10), (.51, -12), (.70, -12), (1, 0))) * rx(track(t, (0, 0), (.32, 10), (.51, 14), (.7, 10), (1, 0)) + 7 * jolt))
    feet(p, (.05, -.10 - .44 * k, .17 * up), (-.05, .08 + .06 * k, 0), lt=16 * up)
    if .47 < t < .72: p['burst'] = size(track(t, (.47, .15), (.55, .85), (.62, .9), (.72, .01))) * ry(18 * t)
    return p
def raise_dead(t):
    """Both arms up, down on one knee, the lid rammed into the floor like a gravestone, and the floor answers."""
    u = ramp(t, .04, .28) * (1 - ramp(t, .34, .43)); k = ramp(t, .34, .435) * (1 - ramp(t, .76, .93)); tr = wave(t, 0, 16) * bump(t, .44, .5, .74)
    p = merge({'hips': move(0, -.03 * k + .05 * u, -.03 + .04 * u - .40 * k), 'chest': rx(-4 + 19 * u - 15 * k + 1.0 * tr), 'head': rx(16 * u + track(t, (0, 0), (.43, -8), (.60, 22), (.74, 20), (1, 0))) * rz(1.5 * tr),
               'jaw': rx(5 + 26 * u + 26 * bump(t, .46, .58, .80)), 'tab': rx(18 * k)}, fire(t, 8, 1 + .9 * bump(t, .3, .5, .85)))
    p['core'] = size(1 + .5 * u + .6 * k)
    arms(p, rw=track(t, (0, RW), (.28, (-.74, -.22, 2.02)), (.36, (-.72, -.26, 2.05)), (.44, (-.80, -.28, 1.18)), (.58, (-.84, -.14, 1.75)), (.74, (-.84, -.14, 1.78)), (1, RW)),
         d=track(t, (0, RD), (.28, (-.25, -.1, 1)), (.36, (-.2, .1, 1)), (.44, (-.5, -.8, .3)), (.58, (-.35, -.2, 1)), (.74, (-.35, -.2, 1)), (1, RD)),
         lw=track(t, (0, LW), (.28, (.62, -.32, 2.0)), (.36, (.60, -.34, 2.04)), (.44, (.42, -.60, 1.28)), (.76, (.42, -.60, 1.28)), (1, LW)), lq=rz(-18 * u))
    feet(p, (.09, -.10 - .24 * k, 0), (-.05, .08 + .36 * k, .21 * k), rt=-52 * k)
    place(p, 'lid', (.34, -.80, .67 - .012 * abs(tr)), FRONT * rz(3 * tr), ramp(t, .37, .435) * (1 - ramp(t, .78, .90)))
    h, h2 = ramp(t, .44, .54) * (1 - ramp(t, .74, .86)), ramp(t, .49, .60) * (1 - ramp(t, .78, .90))
    if h > 0: p['dead_a'] = rz(5 * wave(t, 0, 7) * h) * size(1, 1, h * (1 + .10 * wave(t, 0, 6)))
    if h2 > 0: p['dead_b'] = rz(-5 * wave(t, .3, 7) * h2) * size(1, 1, h2 * (1 + .10 * wave(t, .4, 6)))
    if .42 < t < .70: p['ring'] = size(2.0 * ramp(t, .42, .62) + .05) * size(1, 1, 1 - ramp(t, .5, .70))
    return p
def hit(t):
    k = track(t, (0, 0), (.22, 1), (.5, .45), (1, 0)); j = bump(t, 0, .16, .5)
    p = merge({'hips': move(0, .09 * k, -.03 - .05 * k) * rz(-9 * k), 'chest': rx(-4 + 22 * k) * rz(-15 * k), 'head': rx(20 * bump(t, .05, .34, 1)) * rz(26 * bump(t, .02, .28, 1)) * move(0, 0, .05 * j), 'jaw': rx(5 + 34 * j),
               'eyes': size(1, 1, 1 - .7 * j)}, fire(t, 2))
    arms(p, rw=(-.72 - .10 * k, -.22 - .06 * k, 1.06 + .14 * k), d=(-.28 - .3 * k, -.62, .72 - .2 * k), lw=(.70 - .12 * k, -.22 - .16 * k, 1.05 + .16 * k), lq=rz(-14 * k) * rx(12 * k))
    return feet(p, S_L, S_R)
def death(t):
    """Sways, falls back like a felled tree, and his lid comes down on him: closed."""
    f = track(t, (0, 0), (.10, 8), (.20, -7), (.27, -5), (.48, 90), (.53, 86), (.58, 90), (1, 90)); k = ramp(t, .25, .48); s = bump(t, 0, .1, .22)
    dead = ramp(t, .44, .60); bnc = bump(t, .70, .75, .80)
    p = merge({'root': rx(f) * move(0, .18 * k, .315 * k), 'hips': move(0, 0, -.03 * (1 - k)), 'chest': rx(-4 * (1 - k) + 7 * s), 'head': rx(-6 * s + 9 * bump(t, .46, .50, .60) - 6 * dead) * rz(30 * dead),
               'jaw': rx(5 + 24 * bump(t, .02, .15, .4) + 30 * dead + 5 * bnc), 'eyes': size(1, 1, 1 - .7 * bump(t, .04, .08, .12) - .7 * bump(t, .16, .2, .25)) * size(max(1 - ramp(t, .56, .72), .001)), 'tab': rx(20 * bump(t, .27, .4, .6))}, fire(t, 6, 1 - ramp(t, .30, .46)))
    p['core'] = size(max(1 - ramp(t, .74, .92), .001))
    arms(p, rw=track(t, (0, RW), (.12, (-.95, -.15, 1.25)), (.30, (-1.08, -.05, 1.45)), (.50, (-1.08, .10, 1.30)), (1, (-1.08, .10, 1.30))), d=track(t, (0, RD), (.12, (-.8, -.4, .4)), (.30, (-1, -.2, .2)), (.50, (-1, .10, -.35)), (1, (-1, .10, -.35))),
         lw=track(t, (0, LW), (.12, (.9, -.25, 1.4)), (.30, (.85, -.5, 1.55)), (.52, (.92, .16, 1.10)), (1, (.92, .16, 1.10))), rb=(-.6, .5, .6), lb=(.6, .5, .6))
    if k < .02: feet(p, S_L, S_R)
    else: p.update({'leg_l': rx(16 * bump(t, .27, .42, .56)) * ry(-5 * k), 'leg_r': rx(28 * bump(t, .27, .44, .60)) * ry(5 * k), 'shin_r': rx(-14 * bump(t, .27, .44, .60)), 'foot_l': rx(14 * dead) * rz(10 * dead), 'foot_r': rx(14 * dead) * rz(-14 * dead)})
    if t > .27:
        at = track(t, (.27, tuple(m.deltas(p, 'lid')['lid'] @ LC) if t < .30 else (.8, -.35, 1.3)), (.48, (.30, .35, 2.15)), (.70, (0, 1.02, .80)), (.75, (.01, 1.02, .87)), (.80, (0, 1.02, .80)), (1, (0, 1.02, .80)))
        rot = Pose(rz(0).q.slerp(FLAT.q, ramp(t, .30, .68))) * rx(5 * bnc); place(p, 'lid', at, rot, ramp(t, .27, .40))
    return p
def sleep(t):
    """Sits against nothing, tucked in to the chest under his own lid, snoring."""
    b = wave(t)
    p = merge({'hips': move(0, .10, -.70) * rx(8), 'chest': rx(-9 + 2.5 * b), 'head': rx(-20 + 5 * wave(t, -.06)) * ry(9), 'jaw': rx(10 + 9 * wave(t, .08)), 'eyes': size(1, 1, .16), 'tab': rx(75)}, fire(t, 3, .35))
    p['core'] = size(.55 + .10 * b)
    arms(p, rw=(-.52, -.38, 1.14 + .01 * b), d=(-1, -.35, .12), lw=(.36, -.46, 1.13 + .01 * b))
    feet(p, (.02, -.66, .02), (-.02, -.62, .02), lt=62, rt=58, bend=(.35, -.2, 1))
    return place(p, 'lid', (0, -.86, .50 + .012 * b), rx(83 - 1.2 * b) * rz(-40))
def eat(t):
    """The lid stands beside him; he picks a little wisp out of the air, looks at it and bites it off."""
    up = track(t, (0, 0), (.30, 1), (.52, 1), (.72, 0), (1, 0)); ch = wave(t, 0, 7) * bump(t, .46, .60, .95); g = bump(t, .26, .37, .46)
    p = merge({'hips': move(0, 0, -.04), 'chest': rx(-6 + 3 * up - 1.0 * ch) * rz(-9 * up), 'head': rx(-7 * up + 2.5 * ch + 12 * bump(t, .66, .80, .97)) * rz(12 * up), 'jaw': rx(6 + 40 * g + 11 * (ch + abs(ch)))}, fire(t, 4))
    p['core'] = size(1 + .5 * bump(t, .72, .86, 1))
    lw = track(t, (0, (.62, -.50, 1.12)), (.30, (.22, -.46, 1.70)), (.40, (.13, -.36, 1.79)), (.52, (.16, -.40, 1.76)), (.76, (.66, -.46, 1.10)), (1, (.62, -.50, 1.12)))
    arms(p, lw=lw, lq=rz(-28 * up) * rx(14 * up), lb=(1, .3, -.4)); feet(p, S_L, S_R)
    if t < .42 or t > .82: p['wisp'] = size(ramp(t, .84, .99) if t > .5 else 1 - ramp(t, .37, .42)) * rz(10 * wave(t, 0, 5))
    return place(p, 'lid', (.98, -.28, .67), rx(5) * rz(-22))
def work(t):
    """Swings the flail like a censer over the graves and mutters, one hand on the standing lid; the dead stir."""
    s = wave(t)
    p = merge({'hips': move(.05 * wave(t, .05), 0, -.06) * ry(2 * s), 'chest': rx(-9 + 1.5 * wave(t, 0, 2)) * rz(7 * s) * ry(3 * s), 'head': rx(-4 + 3 * wave(t, .1, 2)) * rz(-9 * wave(t, -.05)), 'jaw': rx(12 + 10 * wave(t, 0, 4))}, fire(t, 4))
    p['core'] = size(1.1 + .2 * wave(t, 0, 2))
    arms(p, rw=(-.40 + .10 * s, -.55, 1.38), d=(.12 * s, -1, .36), lw=(.74, -.30, 1.34), lb=(1, .4, 0)); feet(p, S_L, S_R)
    p['dead_a'] = size(1, 1, .42 + .22 * wave(t, .2)) * rz(4 * wave(t, 0, 2))
    return place(p, 'lid', (.80, -.42, .67), rx(4) * rz(-24))
def carried(t):
    s, k = wave(t), wave(t, 0, 3)
    p = merge({'root': move(0, 0, .55) * ry(8 * s) * rz(6 * wave(t, .2)), 'hips': rx(9 + 4 * wave(t, .1)), 'chest': rx(8) * rz(8 * k), 'head': rx(-6) * rz(24 * wave(t, .1, 3)), 'jaw': rx(18 + 15 * wave(t, 0, 6)), 'tab': rx(16 * k)}, fire(t, 4))
    arms(p, rw=(-.78, -.40 + .12 * k, 1.62 + .16 * wave(t, .2, 3)), d=(-.3, -.6 + .3 * k, .75), lw=(.86, -.26 + .08 * k, 1.42 + .10 * wave(t, .6, 3)), lq=ry(-24 + 7 * k) * rx(8 * k))
    p.update({'leg_l': rx(22 + 34 * k), 'leg_r': rx(22 - 34 * k), 'shin_l': rx(-32 - 24 * wave(t, .12, 3)), 'shin_r': rx(-32 + 24 * wave(t, .12, 3)), 'foot_l': rx(-20), 'foot_r': rx(-20)})
    return p
def cheer(t):
    """Lasso with the flail, stamping, and the whole head goes round while the jaw claps."""
    a = 2 * pi * 3 * t - pi / 2; s = wave(t, 0, 2); l, r = max(0, s), max(0, -s)
    p = merge({'hips': move(-.05 * s, 0, -.06 + .05 * abs(s)) * ry(4 * s), 'chest': rx(5) * ry(-6 * s), 'head': rz(360 * ramp(t, .20, .80)) * move(0, 0, .07 * bump(t, .15, .5, .85)), 'jaw': rx(18 + 17 * wave(t, 0, 8)), 'tab': rx(12 * abs(s))}, fire(t, 6, 1.3))
    arms(p, rw=(-.78 + .05 * cos(a), -.12 + .05 * sin(a), 1.98), d=(.5 * cos(a), .5 * sin(a), .9), lw=(.80, -.28, 1.42 + .16 * abs(s)), lq=ry(-10 * s) * rz(6), rb=(-1, .3, -.2))
    return feet(p, (.06, -.04, .22 * l), (-.06, -.02, .22 * r), lt=10 * l, rt=10 * r)
def spawn(t):
    """The lid lies on the floor, rattles, flies up, and he climbs out of the ground behind it."""
    z = track(t, (0, -2.85), (.24, -2.75), (.44, -1.15), (.52, -1.10), (.72, .04), (.78, 0), (1, 0)); r = wave(t, 0, 14) * bump(t, .02, .16, .30); h = bump(t, .20, .40, .72)
    p = merge({'root': move(0, 0, z), 'hips': move(0, 0, track(t, (0, 0), (.70, 0), (.80, -.12), (1, -.03))), 'chest': rx(track(t, (0, 0), (.45, -16), (.68, -20), (.82, 9), (1, -4))) * rz(12 * wave(t, 0, 2) * h), 'head': rx(track(t, (0, 0), (.45, 20), (.68, 10), (.84, 16), (1, 0))) * rz(-14 * wave(t, 0, 2) * h),
               'jaw': rx(5 + 32 * bump(t, .74, .84, .97))}, fire(t, 6, ramp(t, .4, .7)))
    arms(p, rw=track(t, (0, (-.62, -.25, 2.05)), (.45, (-.70, -.40, 1.95)), (.66, (-.82, -.40, 1.30)), (.84, (-.86, -.15, 1.36)), (1, RW)), d=track(t, (0, (-.1, -.2, 1)), (.45, (-.3, -.4, .9)), (.84, (-.7, -.4, .7)), (1, RD)),
         lw=track(t, (0, (.55, -.35, 2.02)), (.45, (.66, -.40, 1.95)), (.66, (.78, -.35, 1.35)), (.84, (.84, -.20, 1.30)), (1, LW)))
    feet(p, V(S_L) + V((0, 0, z)), V(S_R) + V((0, 0, z)))
    hop = bump(t, .20, .34, .46)
    place(p, 'lid', track(t, (0, (0, 0, .08)), (.20, (0, 0, .08 + .03 * abs(r))), (.36, (.45, -.30, 1.25)), (.62, (.80, -.45, .98))), rx(track(t, (0, 90), (.20, 90 + 4 * r), (.40, 20), (.62, 0))) * ry(3 * r) * rz(track(t, (0, -40), (.3, -40), (.62, 0))), 1 - ramp(t, .52, .76))
    g = bump(t, .0, .26, .62)
    if g > 0: p['ring'] = size(max(.9 * g, .001))
    if .14 < t < .8: p['dead_a'] = size(.72, .72, max(bump(t, .14, .42, .80), .001)) * rz(5 * wave(t, 0, 5))
    return p

clip('idle', 3.0, idle)
clip('walk', 1.25, walk, speed=.62 / (.62 * 1.25), wind=1.5)
clip('run', .78, run, speed=.84 / (.46 * .78), wind=6)
clip('attack_a', 1.8, swing, tail=.80); clip('attack_b', 1.3, bash); clip('special', 2.8, raise_dead, tail=.8)
clip('hit', .55, hit, tail=.5); clip('death', 2.4, death, settle=False); clip('sleep', 3.6, sleep); clip('eat', 2.6, eat)
clip('work', 1.8, work); clip('carried', 1.8, carried); clip('cheer', 2.0, cheer); clip('spawn', 2.6, spawn, floor=False, tail=.82)
m.attack('attack_a', 'Flail fall', 'melee', 1.05, 2.0, GREEN, radius=.8, bone='ball', at=tuple(B), about='Whirls the flail over his head and drops it on the floor.')
m.attack('attack_b', 'Coffin bash', 'melee', .67, 1.4, '#c8ff8a', radius=.6, effect='stun', bone='lid', at=tuple(L(0, -.12, 0)), about='Drives the coffin lid ahead with a long step.')
m.attack('special', 'Wake the graves', 'area', 1.25, 0, GREEN, damage='shadow', radius=2.4, effect='root', about='Rams his coffin lid into the floor; green hands come up and hold everybody near.')
m.done()
