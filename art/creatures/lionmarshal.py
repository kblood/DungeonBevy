"""The Lion Marshal: boss of an invasion. An old, vain, very good commander in gold plate: white moustache and swept hair, a crown,
a lion-mane collar with ears that makes him a lion from afar, a lion-mask pauldron, a crimson sun cape and a two-handed sword."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import forge
from forge import *

GOLD, PALE, BRASS, RED, WINE, IVORY = '#d98f14', '#ffd154', '#80490f', '#c21f2b', '#7a1322', '#efe4cc'
MANE = ('#5a2210', '#a8481a', '#7d3214'); WARM, WHITE = '#efb02e', '#dfe5ec'; TAWNY, SKIN, SILVER, LEATHER, STEEL = '#ee9330', '#8d5535', '#f1f0ea', '#46281b', '#c9d3de'
LIGHT = '#ffe08a'
m = Model('lionmarshal', 'The Lion Marshal', height=2.3, side='heroes', about='Commander of the invasion. Comes with the last wave.')
V = Vector

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hips', (0, 0, .90), (0, 0, 1.06), 'root')
m.bone('chest', (0, 0, 1.10), (0, -.02, 1.55), 'hips')
m.bone('head', (0, -.02, 1.68), (0, -.04, 2.10), 'chest')
m.bone('brow', (0, -.25, 1.99), (0, -.32, 1.99), 'head')
m.bone('jaw', (0, -.12, 1.80), (0, -.28, 1.70), 'head')
m.bone('stache', (0, -.29, 1.84), (0, -.36, 1.82), 'head')
m.bone('crown', (0, -.02, 2.06), (0, -.02, 2.24), 'head')
m.bone('mane_f', (0, -.10, 1.62), (0, -.36, 1.45), 'chest')
m.bone('mane_b', (0, .14, 1.62), (0, .36, 2.0), 'chest')
m.bones_lr('mane', (.14, .02, 1.62), (.46, .02, 1.75), 'chest')
m.bones_lr('pad', (.38, 0, 1.54), (.62, 0, 1.54), 'chest')
m.bones_lr('arm', (.38, 0, 1.52), (.58, .04, 1.20), 'chest')
m.bones_lr('fore', (.58, .04, 1.20), (.56, -.26, .98), 'arm')
m.bones_lr('hand', (.56, -.26, .98), (.56, -.42, .94), 'fore')
m.bones_lr('leg', (.19, 0, .85), (.21, -.04, .48), 'hips')
m.bones_lr('shin', (.21, -.04, .48), (.23, .02, .12), 'leg')
m.bones_lr('foot', (.23, .02, .12), (.23, -.22, .06), 'shin')
m.bone('tab1', (0, -.27, 1.00), (0, -.31, .72), 'hips')
m.bone('tab2', (0, -.31, .72), (0, -.33, .42), 'tab1')
m.bone('cape1', (0, .29, 1.58), (0, .38, 1.08), 'chest')
m.bone('cape2', (0, .38, 1.08), (0, .46, .60), 'cape1')
m.bone('cape3', (0, .46, .60), (0, .54, .12), 'cape2')
m.bones_lr('capes', (.38, .30, .95), (.60, .42, .14), 'cape1')
G = V((-.56, -.36, .95))                                                    # grip of the sword, middle of the right fist
FL = V((.56, -.36, .95))
m.bone('sword', G, G + V((0, 0, .5)), 'hand_r')
m.bone('meal', FL, FL + V((0, 0, .3)), 'hand_l', hidden=True)
m.bone('aura', G, G + V((0, 0, .5)), 'sword', hidden=True)
m.bone('trail', (0, 0, 1.2), (0, -.5, 1.2), 'root', hidden=True)
m.bone('sunfx', (0, 0, 3.3), (0, 0, 3.6), 'root', hidden=True)
m.bone('skysword', (0, 0, 0), (0, 0, 1), 'root', hidden=True)
m.bone('ring', (0, 0, .05), (0, 0, .3), 'root', hidden=True)

# ---- torso
m.tube([(0, 0, .96), (0, 0, 1.12), (0, -.02, 1.28), (0, -.01, 1.47), (0, 0, 1.62)], [(.25, .20), (.28, .22), (.385, .30), (.41, .29), (.25, .19)],
       GOLD, ['hips', 'chest', 'chest'], seg=12, metal=True, color2=WARM)
m.tube([(0, 0, 1.10), (0, 0, 1.135), (0, 0, 1.17)], [(.285, .225), (.315, .25), (.325, .255)], BRASS, 'chest', seg=12, metal=True)
m.ball('hips', (0, 0, .90), (.26, .21, .15), LEATHER, seg=8, rings=5)
m.lathe('hips', (0, 0, .80), [(.36, 0), (.335, .09), (.29, .19)], BRASS, seg=12, squash=.8, metal=True)
m.lathe('hips', (0, 0, .98), [(.285, 0), (.315, .03), (.315, .08), (.285, .11)], RED, seg=12, squash=.8)      # sash
for a, x, y, w in ((22, .20, -.27, .115), (90, .36, .0, .15), (150, .19, .26, .115)):                          # tassets follow the thighs
    m.plate('hips', [(-w, 0), (-w * .9, -.20), (0, -.30), (w * .9, -.20), (w, 0)], .07, GOLD, at=(x, y, .90), rot=rz(a), mirror=True, metal=True, color2=WARM,
            bones=lambda X, Z: {'hips': 1 + Z * 2.2, 'leg_l': -Z * 2.2 + .001})
def star(n, r1, r2, turn=0): return [((r1 if i % 2 == 0 else r2) * sin(pi * i / n + turn), -(r1 if i % 2 == 0 else r2) * cos(pi * i / n + turn)) for i in range(2 * n)]
m.plate('hips', star(8, .12, .07), .06, PALE, at=(0, -.27, 1.03), metal=True); m.ball('hips', (0, -.30, 1.03), .045, RED, seg=6, rings=4, glow=1.6)
# tabard
def tabw(x, z): k = clamp((.72 - z) / .12 * .5 + .5); return {'tab1': 1 - k + 1e-4, 'tab2': k + 1e-4}
for i, (y, w, col, c0) in enumerate(((-.285, .165, PALE, 0), (-.30, .135, RED, .02))):
    rows = [(1.0, w), (.86, w), (.74, w * 1.05), (.62, w * 1.1), (.50 + c0, w * 1.12)]; vs, fs = [], []
    for z, ww in rows:
        yy = y - (1 - z) * .10
        vs += [(-ww, yy + .02, z), (0, yy, z), (ww, yy + .02, z), (ww, yy + .035, z), (-ww, yy + .035, z)]
    vs.append((0, y - .06, .40 + c0 * 1.6)); n = len(rows)
    for r in range(n - 1): fs += [[r * 5 + j, (r + 1) * 5 + j, (r + 1) * 5 + (j + 1) % 5, r * 5 + (j + 1) % 5] for j in range(5)]
    fs += [[(n - 1) * 5 + j, n * 5, (n - 1) * 5 + (j + 1) % 5] for j in range(5)] + [[4, 3, 2, 1, 0][::-1]]
    m.raw(vs, fs, [tabw(0, v[2]) for v in vs], col)
m.plate('tab2', star(6, .085, .04), .03, PALE, at=(0, -.345, .60), metal=True)
# chest sun, medals, scroll case
m.plate('chest', star(8, .15, .085), .06, IVORY, at=(0, -.315, 1.25)); m.ball('chest', (0, -.335, 1.25), (.05, .03, .05), LIGHT, seg=8, rings=5, glow=2.5)
for i, c in enumerate(('#2f66c4', '#2f9a58', '#f0ecdf')): m.box('chest', (-.33 + .055 * i, -.225 - .03 * i, 1.25), (.045, .03, .10), c, rot=rz(-38))
m.tube([(.30, .20, .97), (.42, -.12, .84)], .055, IVORY, 'hips', seg=8)
for a in ((.30, .20, .97), (.42, -.12, .84)): m.ball('hips', a, .066, RED, seg=8, rings=4)

# ---- mane collar: two rings of thick locks, high behind, low in front
def lock(a, layer, i):
    b = (1 - cos(a)) / 2; s = abs(sin(a)); d = V((sin(a), -cos(a), 0)); c = V((0, .02, 1.63))
    out = lerp(.37, .40, b) + .10 * s; z = lerp(-.27, .40, b) + .02 * s
    if layer: out *= .80; z = lerp(-.12, .52, b)
    base, tip = c + d * V((.17, .14, 0)).length * .8, c + d * out + V((0, 0, z)); mid = base.lerp(tip, .5) + V((0, 0, .06)) + d * .05
    bone = 'mane_f' if cos(a) > .6 else 'mane_b' if cos(a) < -.55 else 'mane_l' if a < pi else 'mane_r'
    m.tube([base, mid, tip], [.10, .088, .008], MANE[1 if layer else i % 2 * 2], bone, seg=4 if layer else 5, color2=TAWNY if layer else MANE[1])
for i in range(16): lock(2 * pi * i / 16, 0, i)
for i in range(13): lock(2 * pi * (i + .5) / 13, 1, i)
for i in range(3): m.spike('mane_f', ((i - 1) * .08, -.16, 1.60), ((i - 1) * .13, -.37, 1.45 - (i == 1) * .05), .07, IVORY, seg=5)
m.ball('mane_b', (.29, .16, 2.10), (.115, .055, .12), MANE[1], seg=8, rings=5, rot=ry(28), mirror=True)     # the lion's ears
m.ball('mane_b', (.285, .115, 2.095), (.07, .035, .075), '#f3cfa0', seg=6, rings=4, rot=ry(28), mirror=True)

# ---- head
m.ball('head', (0, -.06, 1.90), (.205, .215, .235), SKIN, seg=12, rings=8)
m.ball('jaw', (0, -.115, 1.785), (.155, .16, .105), SKIN, seg=8, rings=6)
m.tube([(0, .04, 1.60), (0, -.02, 1.80)], .12, SKIN, 'head')
m.tube([(0, -.235, 1.985), (0, -.305, 1.90), (0, -.27, 1.855)], [.03, .055, .04], '#a1623e', 'head', seg=6)
m.ball('head', (.088, -.232, 1.935), (.046, .035, .036), '#fffbe9', seg=8, rings=5, mirror=True)
m.ball('head', (.080, -.262, 1.932), (.021, .012, .026), '#1c2430', seg=6, rings=4, mirror=True)
m.tube([(.022, -.285, 1.972), (.10, -.272, 2.005), (.175, -.215, 2.015)], [.027, .036, .018], SILVER, 'brow', seg=5, mirror=True)
m.ball('jaw', (0, -.262, 1.775), (.07, .02, .03), '#3a1512', seg=8, rings=4)
m.tube([(.0, -.30, 1.845), (.10, -.305, 1.81), (.20, -.25, 1.775), (.275, -.22, 1.80), (.30, -.22, 1.87)], [.04, .056, .046, .028, .006], SILVER, 'stache', seg=6, mirror=True)
m.tube([(0, -.225, 1.75), (0, -.285, 1.67), (0, -.31, 1.56)], [.075, .06, .006], SILVER, 'jaw', seg=6)
m.ball('head', (.185, -.12, 1.86), (.04, .07, .10), SILVER, seg=7, rings=5, mirror=True)                     # mutton chops
m.tube([(-.10, -.245, 1.82), (-.135, -.225, 1.90), (-.15, -.19, 1.99)], [.006, .012, .006], '#e0a284', 'head', seg=4)                               # old scar
m.ball('head', (0, .0, 1.985), (.215, .215, .19), SILVER, seg=10, rings=6)
for x, y, r in ((0, .27, .08), (.11, .24, .07), (-.11, .24, .07)): m.spike('head', (x, .10, 2.06), (x * 1.5, y, 1.96), r, SILVER)
m.lathe('crown', (0, -.02, 2.035), [(.222, 0), (.238, .015), (.232, .075), (.215, .08)], GOLD, seg=14, metal=True, color2=WARM)
for i in range(7):
    a = 2 * pi * i / 7; h = .20 if i == 0 else .12; r = .21
    m.spike('crown', (r * sin(a), -.02 - r * cos(a), 2.09), (r * 1.18 * sin(a), -.02 - r * 1.18 * cos(a), 2.11 + h), .055, PALE, seg=4, metal=True)
m.ball('crown', (0, -.262, 2.085), (.032, .022, .042), '#ff3040', seg=6, rings=4, glow=2.4)

# ---- shoulders: plain plates on his right, a lion mask on his left
for z, x, r, c in ((1.43, -.56, .175, BRASS), (1.50, -.52, .195, GOLD), (1.575, -.475, .20, PALE)): m.ball('pad_r', (x, 0, z), (r, r * 1.05, r * .62), c, seg=8, rings=5, rot=ry(-24), metal=True)
m.spike('pad_r', (-.58, 0, 1.60), (-.76, 0, 1.76), .055, IVORY)
LQ = rz(38); LC = V((.51, -.02, 1.55))
def L(x, y, z): return LC + LQ.q @ V((x, y, z))
m.ball('pad_l', LC, (.225, .225, .185), GOLD, seg=10, metal=True, color2=WARM)
for i in range(9):
    a = pi * (-.12 + i * 1.24 / 8); m.spike('pad_l', L(.17 * cos(a), -.03, .02 + .15 * sin(a)), L(.32 * cos(a), .04, .03 + .27 * sin(a)), .055, MANE[1] if i % 2 else BRASS, seg=4, metal=i % 2 == 0)
m.ball('pad_l', L(0, -.20, -.03), (.10, .10, .075), PALE, seg=8, rings=5, metal=True); m.ball('pad_l', L(0, -.29, .0), (.04, .025, .028), LEATHER, seg=6, rings=4)
for k in (-1, 1):
    m.ball('pad_l', L(.085 * k, -.185, .065), (.034, .025, .024), '#ff3040', seg=6, rings=4, glow=2.4)
    m.tube([L(.03 * k, -.215, .075), L(.14 * k, -.165, .125)], .024, BRASS, 'pad_l', seg=4, metal=True)
    m.spike('pad_l', L(.05 * k, -.255, -.07), L(.05 * k, -.27, -.17), .024, IVORY, seg=4)

# ---- arms
m.tube([(.40, 0, 1.52), (.50, .02, 1.36), (.58, .04, 1.21)], [.115, .135, .095], RED, 'arm_l', mirror=True)
m.ball('fore_l', (.585, .05, 1.20), (.105, .11, .105), PALE, seg=8, rings=5, metal=True, mirror=True)
m.tube([(.58, .02, 1.185), (.57, -.10, 1.095), (.56, -.24, .995)], [.10, .105, .078], GOLD, 'fore_l', metal=True, mirror=True)
m.tube([(.572, -.06, 1.125), (.566, -.17, 1.045)], [.13, .10], BRASS, 'fore_l', metal=True, mirror=True)
m.ball('hand_l', FL, (.092, .10, .095), LEATHER, seg=7, rings=5, mirror=True)
m.ball('hand_l', FL + V((.05, .02, 0)), (.065, .085, .085), WHITE, seg=6, rings=4, metal=True, mirror=True)

# ---- legs
m.tube([(.18, 0, .90), (.20, -.02, .68), (.21, -.04, .48)], [.15, .145, .105], IVORY, 'leg_l', mirror=True)
m.ball('leg_l', (.21, -.075, .67), (.125, .11, .16), WHITE, seg=8, rings=5, metal=True, mirror=True)
m.ball('shin_l', (.21, -.09, .49), (.095, .085, .10), PALE, seg=8, rings=6, metal=True, mirror=True); m.spike('shin_l', (.21, -.13, .50), (.21, -.22, .55), .045, PALE, seg=5, metal=True, mirror=True)
m.tube([(.21, -.03, .47), (.222, .0, .30), (.23, .02, .11)], [.10, .125, .09], GOLD, 'shin_l', metal=True, mirror=True)
m.tube([(.21, -.04, .40), (.215, -.03, .35)], [.13, .125], RED, 'shin_l', mirror=True)
m.box('foot_l', (.235, -.07, .062), (.21, .40, .124), GOLD, taper=.8, metal=True, mirror=True); m.spike('foot_l', (.235, -.22, .06), (.235, -.36, .05), .075, PALE, seg=5, metal=True, mirror=True)

# ---- cape: a soft shell, with a sun on it
def cloth(u, v, off=0.0):
    x = u * lerp(.37, .78, v ** .8); torn = .05 * sin(u * 9) * (v > .97) + (.10 if v > .97 and u < -.8 else 0)
    y = .285 + .25 * v - .17 * u * u * (1 - .35 * v) + .045 * cos(u * pi * 3.2) * v
    side = clamp((abs(u) - .3) / .7) * ramp(v, .35, .85) * .75; w = {'chest': 1.0} if v < .02 else {k: q * (1 - side) for k, q in forge._along(['cape1', 'cape2', 'cape3'], v, .9).items()}
    if side > 0 and v >= .02: w['capes_l' if u > 0 else 'capes_r'] = side
    return V((x, y + off, lerp(1.60, .11, v) + torn)), w
def sheet(v0, v1, rows, col, col2=None, inner=WINE, cols=8):
    for off, c, c2, turn in ((0.028, col, col2, 1), (0.0, inner, inner, 0)):
        vs, ws, fs = [], [], []
        for r in range(rows + 1):
            for k in range(cols + 1): p, w = cloth(-1 + 2 * k / cols, lerp(v0, v1, r / rows), off); vs.append(p); ws.append(w)
        for r in range(rows):
            for k in range(cols):
                q = [r * (cols + 1) + k, r * (cols + 1) + k + 1, (r + 1) * (cols + 1) + k + 1, (r + 1) * (cols + 1) + k]; fs.append(q if turn else q[::-1])
        m.raw(vs, fs, ws, c, color2=c2, shade=.10)
sheet(0, .88, 6, '#a81826', '#d02a34'); sheet(.88, 1, 1, PALE, inner=BRASS)
sun = [cloth(0, .50, .05)] + [cloth(x / .55, .50 - z / 1.49, .05) for x, z in star(10, .36, .20)]
m.raw([p for p, _ in sun], [[0, (i + 1) % 20 + 1, i + 1] for i in range(20)], [w for _, w in sun], PALE)
sun = [cloth(0, .50, .062)] + [cloth(x / .55, .50 - z / 1.49, .062) for x, z in star(5, .12, .12)]
m.raw([p for p, _ in sun], [[0, (i + 1) % 10 + 1, i + 1] for i in range(10)], [w for _, w in sun], RED)
m.ball('chest', (.30, .14, 1.60), .065, PALE, seg=7, rings=4, metal=True, mirror=True)

# ---- the sword "Morning": blade up at rest, seen flat from the front
def at_g(*p): return G + V(p)
m.tube([at_g(0, 0, -.36), at_g(0, 0, -.1), at_g(0, 0, .12)], .034, WINE, 'sword', seg=6)
m.ball('sword', at_g(0, 0, -.40), (.065, .055, .065), PALE, seg=8, rings=5, metal=True); m.ball('sword', at_g(0, -.05, -.40), .03, '#ff3040', seg=6, rings=4, glow=2)
m.tube([at_g(-.27, 0, .22), at_g(-.17, 0, .135), at_g(0, 0, .12), at_g(.17, 0, .135), at_g(.27, 0, .22)], [.02, .045, .06, .045, .02], GOLD, 'sword', seg=6, metal=True)
for k in (-1, 1): m.ball('sword', at_g(.27 * k, 0, .225), .04, PALE, seg=6, rings=4, metal=True)
m.plate('sword', [(-.085, .14), (.085, .14), (.13, .28), (.115, 1.05), (.125, 1.20), (0, 1.46), (-.125, 1.20), (-.115, 1.05), (-.13, .28)], .075, STEEL, at=G, metal=True, color2='#f4f8fc')
m.plate('sword', [(-.035, .18), (.035, .18), (.028, 1.02), (0, 1.12), (-.028, 1.02)], .10, LIGHT, at=G, glow=2.2)
m.plate('sword', star(8, .115, .07), .13, PALE, at=at_g(0, 0, .15), metal=True)
m.plate('aura', [(-.15, .20), (.15, .20), (.19, .9), (.18, 1.25), (0, 1.66), (-.18, 1.25), (-.19, .9)], .13, LIGHT, at=G, glow=3)
# ---- meal, light effects
m.tube([FL + V((0, 0, -.12)), FL + V((0, 0, .18))], .022, IVORY, 'meal', seg=5); m.ball('meal', FL + V((0, 0, .27)), (.135, .12, .17), '#a4511f', seg=8, rings=6, color2='#d98438')
m.ball('meal', FL + V((0, 0, -.13)), .036, IVORY, seg=6, rings=4)
vs, fs = [], []                                                             # crescent; the blade is at -Y, the tail behind it at -X
for i in range(13):
    k = i / 12; a = -math.radians(115 * k); r1 = 1.92 - .10 * k; r0 = lerp(.95, 1.80, k ** .7); h = .035 * (1 - k)
    vs += [(r0 * sin(a), -r0 * cos(a), 1.2 + h), (r1 * sin(a), -r1 * cos(a), 1.2), (r0 * sin(a), -r0 * cos(a), 1.2 - h)]
for i in range(12): fs += [[i * 3 + j, i * 3 + 3 + j, i * 3 + 3 + (j + 1) % 3, i * 3 + (j + 1) % 3][::-1] for j in range(3)]
m.raw(vs, fs, 'trail', LIGHT, glow=2.6)
flat = rx(90)
m.plate('sunfx', star(12, .75, .38), .10, LIGHT, at=(0, 0, 3.3), rot=flat, glow=3); m.plate('sunfx', star(6, .36, .30), .20, '#fff6d8', at=(0, 0, 3.3), rot=flat, glow=4)
SK = (0, 0, 0)
m.plate('skysword', [(0, -.15), (.26, .35), (.24, 2.1), (.18, 2.25), (-.18, 2.25), (-.24, 2.1), (-.26, .35)], .20, LIGHT, at=SK, glow=2.8)
m.plate('skysword', [(0, .1), (.07, .4), (.06, 2.2), (-.06, 2.2), (-.07, .4)], .30, '#fff8e0', at=SK, glow=4)
m.tube([(-.62, 0, 2.5), (-.35, 0, 2.3), (0, 0, 2.28), (.35, 0, 2.3), (.62, 0, 2.5)], [.03, .09, .12, .09, .03], '#ffc23d', 'skysword', seg=6, glow=2.4)
m.tube([(0, 0, 2.3), (0, 0, 2.85)], .06, '#ffc23d', 'skysword', seg=6, glow=2.4); m.ball('skysword', (0, 0, 2.92), .13, '#fff8e0', seg=8, rings=5, glow=4)
vs, fs = [], []; N = 24
for i in range(N):
    a = 2 * pi * i / N; o = 1.0 if i % 2 else 1.18; vs += [(.70 * sin(a), -.70 * cos(a), .03), (.88 * sin(a), -.88 * cos(a), .16), (o * sin(a), -o * cos(a), .03)]
for i in range(N): j = (i + 1) % N; fs += [[i * 3 + k, j * 3 + k, j * 3 + (k + 1) % 3, i * 3 + (k + 1) % 3][::-1] for k in range(3)]
m.raw(vs, fs, 'ring', '#ffc23d', glow=2.4)

# ================= motion =================
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.12, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.12, -1, 0))]
GAP = {}; NOW = ['']
def basis(x, z):
    z = V(z).normalized(); x = V(x); x = x - z * x.dot(z); x = x.normalized() if x.length > 1e-4 else z.orthogonal().normalized(); y = z.cross(x)
    return Matrix((x, y, z)).transposed().to_quaternion()
def put(p, bone, pos, q=Quaternion(), s=1.0):
    """Places a bone in model space, whatever its parent does."""
    h, _, par = m.bones[bone]; M = m.deltas(p, par)[par].inverted() @ Matrix.Translation(V(pos)) @ q.to_matrix().to_4x4()
    p[bone] = Pose(M.to_quaternion(), M.translation - h, tuple(max(x, .001) for x in (s if isinstance(s, tuple) else (s,) * 3)))
def frame(p, f, at, d, e):
    if not f: return V(at), V(d).normalized(), V(e)
    D = m.deltas(p, f)[f]; r = D.to_quaternion(); return D @ V(at), (r @ V(d)).normalized(), r @ V(e)
def fist(p, s, at, d, bend=None):
    """Puts the middle of a fist at a point, its hole along d, the wrist on the shoulder's side."""
    k = 1 if s == '_l' else -1; F = FL if k > 0 else G; W = m.bones['hand' + s][0]
    back = m.deltas(p, 'chest')['chest'] @ m.bones['arm' + s][0] - V(at); d = V(d).normalized(); y = back - d * back.dot(d)
    y = y.normalized() if y.length > .02 else d.orthogonal().normalized(); q = basis(y.cross(d), d)
    m.reach(p, 'arm' + s, 'fore' + s, V(at) + q @ (W - F), bend or (k, .35, -.7), last='hand' + s, last_pose=Pose(q))
    return m.point(p, 'hand' + s, F)
def hold(p, at, d, e, f=None, both=1.0, free=((.62, -.25, 1.05), (0, -1, .3)), bend=None, bendl=None):
    """Right fist and sword go to `at`, the blade along d with its edge towards e. both: 1 = left hand on the grip too, 0 = at `free`."""
    at, d, e = frame(p, f, at, d, e); got = fist(p, '_r', at, d, bend); put(p, 'sword', got, basis(e, d))
    fa, fd, _ = frame(p, f, free[0], free[1], (1, 0, 0)); goal = fa.lerp(got - d * .20, both)
    g = fist(p, '_l', goal, fd.lerp(d, both), bendl); 
    if both > .98: GAP[NOW[0]] = max(GAP.get(NOW[0], 0), (g - goal).length)
    return got, d
def flow(t, keys):
    """Keys (time, at, dir, edge): a smooth path which does not stop at every key."""
    K = [(k[0], [V(x) for x in k[1:]]) for k in keys]
    if t <= K[0][0]: return K[0][1]
    for i in range(len(K) - 1):
        (t0, a), (t1, b) = K[i], K[i + 1]
        if t <= t1:
            h = t1 - t0; u = (t - t0) / h; pre, nxt = K[max(i - 1, 0)], K[min(i + 2, len(K) - 1)]; out = []
            for j in range(3):
                ma = (b[j] - pre[1][j]) / (t1 - pre[0]) * h if i else V(); mb = (nxt[1][j] - a[j]) / (nxt[0] - t0) * h if i + 2 < len(K) else V()
                out.append(a[j] * (2 * u**3 - 3 * u * u + 1) + ma * (u**3 - 2 * u * u + u) + b[j] * (3 * u * u - 2 * u**3) + mb * (u**3 - u * u))
            return out
    return K[-1][1]
def feet(p, l=(0, 0, 0), r=(0, 0, 0), tl=0, tr=0, bl=(.12, -1, 0), br=(-.12, -1, 0)):
    for s, o, a, b in (('_l', l, tl, bl), ('_r', r, tr, br)): m.reach(p, 'leg' + s, 'shin' + s, m.bones['shin' + s][1] + V(o), b, last='foot' + s, last_pose=rx(a))
    return p
def fin(p, t, back=7, amp=2.5, n=1, sway=0, puff=0.0, tab=4, gravity=True):
    """What follows by itself: shoulder plates, cape (falls down in the world and stays off the floor), tabard, mane."""
    for s in ('_l', '_r'): p['pad' + s] = Pose(Quaternion().slerp(p['arm' + s].q, .38)) if 'arm' + s in p else Pose()
    w = lambda ph: wave(t, ph, n); hang = Quaternion()
    if gravity: qp = m.deltas(p, 'chest')['chest'].to_quaternion(); hang = qp.inverted() @ rz(math.degrees(qp.to_euler().z) * .75).q
    def lay(x):
        p['cape1'] = Pose(hang) * rx(-back * .5 - x * .12 + amp * .4 * w(0)) * ry(sway); p['cape2'] = rx(-back * .35 - x * .35 + amp * w(-.17)) * ry(sway * .6); p['cape3'] = rx(-back * .25 - x * .5 + amp * 1.5 * w(-.33)) * ry(sway * .5)
        p['capes_l'] = rx(-back * .4 - x * .75 + amp * 1.3 * w(-.25)) * ry(-3 + sway); p['capes_r'] = rx(-back * .4 - x * .75 + amp * 1.3 * w(-.4)) * ry(3 + sway)
    lay(0)
    if gravity:
        def low(): D = m.deltas(p, 'capes_r'); return min((D[b] @ V(q)).z for b, q in (('cape3', (0, .54, .10)), ('capes_l', (.68, .42, .10)), ('capes_r', (-.68, .42, .10))))
        if low() < .05:
            a, b = 0, 150
            for _ in range(7):
                c = (a + b) / 2; lay(c)
                if low() < .05: a = c
                else: b = c
            lay(b)
    p.setdefault('tab1', rx(tab + amp * .6 * w(0))); p.setdefault('tab2', rx(amp * w(-.2)))
    k = 1 + puff; p['mane_b'] = size(k) * rx(1.2 * amp * w(-.1)); p['mane_f'] = size(k) * rx(amp * w(-.2)); p['mane_l'] = size(k) * ry(amp * w(-.15)); p['mane_r'] = size(k) * ry(-amp * w(-.15))
    p.setdefault('stache', rz(1.5 * w(-.1)))
    return p
def swish(p, c, d, e, s):
    """Light trail: the blade's side at d, moving towards e."""
    if s > .02: q = basis(e, V(e).cross(-V(d))); put(p, 'trail', V(c), q, s)

S0 = ((-.13, -.53, 1.20), (-.44, -.30, .84), (.88, -.05, .45))              # guard: both hands before the belly, blade up and out to his right
SHOULDER = ((-.47, -.40, 1.33), (-.22, .80, .50), (1, .1, .30))             # resting on the plain pauldron
POST = ((-.44, -.50, 1.36), (.03, -.05, -1), (1, .25, 0))                  # point on the floor beside him
K = lambda t, s: (t, *s)

def idle(t):
    b = wave(t); p = {'hips': move(0, 0, -.035 + .008 * b) * rz(-6), 'chest': rx(1.8 * b) * rz(-4), 'head': rz(10 + 9 * wave(t, .1)) * rx(-2 * b), 'brow': move(0, 0, .010 * wave(t, .3)), 'jaw': rx(-1.5 - 1.5 * b)}
    feet(p, (.05, -.07, 0), (-.05, .07, 0)); a, d, e = S0
    hold(p, V(a) + V((0, 0, .012 * wave(t, -.1))), V(d) + V((.03 * wave(t, -.15), .05 * wave(t, -.1), 0)), e); return fin(p, t, amp=3.2)
ST = dict(l=(.05, -.07, 0), r=(-.05, .07, 0))
def walk(t):
    s = wave(t, .25); p = {'hips': move(.045 * wave(t, .0), 0, -.09 + .032 * wave(t, .1, 2)) * rx(-3) * ry(4 * wave(t)) * rz(7 * s), 'chest': rz(-15 * s) * rx(-2 + 2.5 * wave(t, .2, 2)) * ry(-3 * wave(t)), 'head': rz(4 * s) * rx(4), 'crown': rx(2 * wave(t, .3, 2))}
    m.step(p, t, LEGS, .66, .13, .6); a, d, e = SHOULDER
    hold(p, a, V(d) + V((0, .03 * wave(t, .3, 2), 0)), e, 'chest', both=0, free=((.60, -.14 + .30 * s, 1.0 + .05 * abs(s)), (.1, -.5, 1)))
    return fin(p, t, back=17, amp=4, n=2, sway=3 * wave(t, .1), tab=10 + 9 * wave(t, .2, 2))
def run(t):
    s = wave(t, .25); p = {'hips': move(0, 0, -.115 + .045 * wave(t, .15, 2)) * rx(-9) * rz(10 * s), 'chest': rz(-15 * s - 6) * rx(-9 + 2 * wave(t, .3, 2)), 'head': rz(5 * s + 6) * rx(15), 'jaw': rx(-7), 'brow': move(0, 0, -.012), 'crown': rx(3 * wave(t, .3, 2))}
    m.step(p, t, LEGS, .74, .22, .42)
    hold(p, (-.60, -.02 - .06 * s, 1.03 + .03 * wave(t, .3, 2)), (-.42, .88, .10 + .06 * wave(t, .35, 2)), (.9, .4, .2), both=0, free=((.52, -.32 + .34 * s, 1.18 + .10 * s), (0, -.3, 1)), bend=(-1, .6, 0))
    return fin(p, t, back=44, amp=7, n=2, sway=4 * wave(t, .1), tab=24 + 14 * wave(t, .2, 2), puff=.03)

def turn(a, z): a = math.radians(a); return (sin(a), -cos(a), z), (-cos(a), -sin(a), 0)
def sweep(t):
    keys = [K(0, S0)]
    for tt, a, g, z in ((.30, -132, (-.46, -.30, 1.30), .22), (.41, -142, (-.48, -.24, 1.32), .16), (.465, -78, (-.36, -.50, 1.22), .0), (.505, -5, (0, -.66, 1.14), -.06), (.545, 66, (.32, -.50, 1.14), -.04), (.60, 118, (.44, -.28, 1.20), .06), (.70, 132, (.44, -.24, 1.24), .16)):
        d, e = turn(a, z); keys.append((tt, g, d, e))
    keys += [(.85, (.16, -.52, 1.32), (.15, .10, 1), (.95, -.1, .1)), K(1, S0)]
    a, d, e = flow(t, keys); y = track(t, (0, 0), (.34, -1), (.41, -1.06), (.57, 1), (.70, 1.05), (1, 0)); low = bump(t, .02, .36, .5) * .06 + bump(t, .42, .56, .95) * .13
    st = track(t, (0, 0), (.40, 0), (.52, 1), (.78, 1), (.95, 0), (1, 0)); up = bump(t, .40, .46, .53) + bump(t, .78, .87, .95)
    p = {'hips': move(.05 * y, -.16 * st, -.035 - low) * rz(24 * y - 6 * (1 - abs(y))) * rx(-5 * st), 'chest': rz(36 * y - 4 * (1 - abs(y))) * rx(4 * (y < 0) * -y - 7 * st) * ry(5 * y), 'head': rz(-46 * y + 10 * (1 - abs(y))) * rx(5 * st), 'jaw': rx(-16 * bump(t, .38, .5, .75)), 'brow': move(0, 0, -.016 * bump(t, .1, .4, .9)), 'stache': ry(7 * y)}
    feet(p, (.05, -.07 - .30 * st, .10 * up), (-.05 - .05 * st, .07, 0), tl=14 * up)
    hold(p, a, d, e); s = ramp(t, .435, .485) * (1 - ramp(t, .60, .66)); hd = V(d).normalized(); hd.z = 0
    swish(p, (0, -.12, 1.14), hd.normalized(), (hd.y * -1, hd.x, 0), s if s > .45 else 0); return fin(p, t, back=9 + 16 * bump(t, .42, .60, .95), amp=2 * bump(t, .5, .75, 1), sway=-16 * bump(t, .42, .58, .85) + 6 * bump(t, .1, .35, .46))
def rising(t):
    keys = [K(0, S0), (.26, (-.44, -.26, 1.04), (-.55, .75, -.22), (.6, .5, .6)), (.42, (-.45, -.20, .98), (-.48, .82, -.28), (.55, .5, .7)), (.48, (-.36, -.46, .93), (-.82, -.25, -.42), (-.2, .6, .7)),
            (.525, (-.08, -.66, 1.08), (-.25, -.95, -.05), (-.3, .1, .95)), (.565, (.10, -.60, 1.42), (.28, -.62, .72), (-.3, .7, .6)), (.63, (.12, -.52, 1.68), (.46, .02, .92), (-.4, .9, .2)), (.76, (.12, -.52, 1.70), (.50, .12, .88), (-.2, .95, 0)), K(1, S0)]
    a, d, e = flow(t, keys); w, h = bump(t, .02, .34, .53), bump(t, .47, .62, 1); hold_up = ramp(t, .47, .6) * (1 - ramp(t, .74, .97)); y = -w + hold_up
    p = {'hips': move(-.05 * w, .05 * w - .14 * hold_up, -.035 - .17 * w + .03 * hold_up) * rz(26 * y - 6 * (1 - abs(y))) * rx(-7 * w), 'chest': rz(28 * y - 4 * (1 - abs(y))) * rx(-13 * w + 15 * hold_up), 'head': rz(-42 * y + 10 * (1 - abs(y))) * rx(14 * w - 6 * hold_up),
         'jaw': rx(-20 * h), 'brow': move(0, 0, -.018 * w + .012 * h), 'crown': move(0, 0, .035 * bump(t, .54, .63, .74))}
    st = track(t, (0, 0), (.44, 0), (.56, 1), (.8, 1), (.97, 0), (1, 0)); up = bump(t, .44, .5, .56) + bump(t, .8, .88, .97)
    feet(p, (.05 + .04 * w, -.07 - .26 * st, .10 * up), (-.05 - .05 * w, .07, .09 * hold_up), tl=16 * up, tr=-20 * hold_up); hold(p, a, d, e)
    g = ramp(t, .16, .4) * (1 - ramp(t, .56, .66)); p['aura'] = size(max(g * (1 + .05 * wave(t, 0, 14)), .001))
    s = ramp(t, .475, .53) * (1 - ramp(t, .62, .68)); D0, D1 = V(flow(max(t - .02, 0), keys)[1]).normalized(), V(flow(min(t + .02, 1), keys)[1]).normalized(); mo = D1 - D0
    if mo.length > .05: d1 = V(d).normalized(); mo = mo - d1 * mo.dot(d1); swish(p, (0, -.25, 1.25), d1, mo.normalized(), s if s > .45 else 0)
    return fin(p, t, back=9 + 26 * bump(t, .5, .64, 1), amp=3 * h, sway=8 * w - 9 * hold_up, puff=.10 * bump(t, .5, .6, .95), tab=6 + 18 * h)
def sky(t):
    keys = [K(0, S0), (.10, (-.20, -.52, 1.02), (-.42, -.48, .78), (.9, -.1, .4)), (.24, (-.36, -.24, 2.10), (-.06, .04, 1), (1, 0, .05)), (.38, (-.36, -.22, 2.14), (-.05, .02, 1), (1, 0, 0)), (.52, (-.34, -.20, 2.16), (-.02, .12, 1), (1, 0, 0)), (.565, (-.18, -.52, 1.90), (0, -.70, .60), (1, 0, 0)),
            (.60, (-.04, -.72, 1.50), (0, -.90, -.55), (1, 0, 0)), (.635, (0, -.72, 1.34), (0, -.10, -1), (1, 0, 0)), (.80, (0, -.70, 1.34), (0, -.07, -1), (1, 0, 0)), (.90, (-.16, -.62, 1.26), (-.75, -.62, .05), (.6, -.6, .6)), K(1, S0)]
    a, d, e = flow(t, keys); r = ramp(t, .10, .26) * (1 - ramp(t, .52, .60)); kn = ramp(t, .555, .64) * (1 - ramp(t, .80, .95)); dip = bump(t, 0, .1, .22); jolt = bump(t, .62, .65, .74); calm = 1 - max(r, kn)
    p = {'hips': move(0, -.10 * kn, -.035 - .06 * dip + .035 * r - .375 * kn - .03 * jolt) * rz(-6 * calm) * rx(-5 * kn), 'chest': rz(-4 * calm - 12 * r) * rx(12 * r - 19 * kn - 5 * jolt), 'head': rz(10 * calm + 10 * r) * rx(17 * r + 14 * kn + 7 * jolt),
         'jaw': rx(-22 * bump(t, .18, .42, .72)), 'brow': move(0, 0, .02 * r - .018 * kn), 'crown': move(0, 0, .05 * jolt), 'tab1': rx(4 + 30 * kn), 'tab2': rx(-10 * kn)}
    feet(p, (.05 + .05 * kn, -.07 - .22 * kn, .10 * bump(t, .55, .59, .63)), (-.05, .07 + .32 * kn, .16 * kn), tr=-52 * kn, br=(-.12, -1, -.6 * kn))
    two = 1 - ramp(t, .08, .18) * (1 - ramp(t, .51, .57)); fl = (.80, -.30 + .04 * wave(t, 0, 3), 1.42 + .06 * r)
    hold(p, a, d, e, both=two, free=(fl, (.5, -.7, .5))); g = ramp(t, .22, .34) * (1 - ramp(t, .70, .82)); p['aura'] = size(max(g * (1 + .06 * wave(t, 0, 16)), .001))
    s = bump(t, .18, .42, .60); put(p, 'sunfx', (-.30, -.30, 3.95 - .1 * s), rz(150 * t).q, s)
    if t > .50: put(p, 'skysword', (0, -1.95, track(t, (.50, 5.5), (.62, 0), (.63, 0), (1, 0))), Quaternion(), (1.1 * (g2 := min(ramp(t, .50, .54), 1 - ramp(t, .76, .86))), 1.1 * g2, 1.1 * (g2 > .04)))
    o = ramp(t, .615, .80); sink = ramp(t, .72, .84); put(p, 'ring', (0, -1.95, .05 - .5 * sink), rz(40 * t).q, .5 + 2.0 * o if .615 < t < .85 else 0)
    return fin(p, t, back=8 + 14 * r + 26 * bump(t, .55, .66, .9), amp=5 * r + 2 * kn, n=4 if .001 < r < 1 or r == 1 else 1, puff=.10 * r + .14 * jolt, tab=4)

def hit(t):
    k = track(t, (0, 0), (.22, 1), (.5, .55), (1, 0)); p = {'hips': move(.03 * k, .16 * k, -.035 - .09 * k) * rz(-6 + 10 * k), 'chest': rx(27 * k) * rz(-4 + 24 * k) * ry(8 * k), 'head': rx(20 * k) * rz(10 - 34 * k) * ry(-10 * k), 'jaw': rx(-22 * k), 'brow': move(0, 0, .02 * k), 'crown': move(0, 0, .05 * bump(t, .05, .3, .6)) * ry(-14 * k), 'stache': rx(18 * k)}
    feet(p, **{**ST, 'r': (-.05, .07 + .28 * k, .05 * bump(t, .02, .14, .3) + .05 * bump(t, .5, .75, 1))}); a, d, e = S0; hold(p, V(a) + V((-.03 * k, .02 * k, .08 * k)), V(d) + V((-.55 * k, -.1 * k, 0)), e, 'chest', both=1 - ramp(k, .1, .8), free=((.92, -.30, 1.50), (.4, -.6, .6)))
    return fin(p, t, back=7 - 5 * k, amp=3, puff=.10 * k, sway=7 * k)
def death(t):
    kn = ramp(t, .16, .40); f = track(t, (0, 0), (.50, 0), (.72, 1), (.77, .965), (.83, 1), (1, 1)); st = bump(t, 0, .13, .32); q = rz(track(t, (0, 0), (.5, 0), (.75, 12), (1, 12)))
    p = {'root': q * rx(-86 * f) * move(.10 * f, .62 * f, .33 * f + .20 * sin(pi * clamp(f)) ** 1.5), 'hips': move(0, .10 * st - .20 * kn * (1 - f), -.035 - .40 * kn) * rz(-6 * (1 - kn)) * rx(-4 * kn), 'chest': rx(15 * st - 16 * kn * (1 - f) + 2 * f) * rz(-4 + 10 * kn), 'head': rx(16 * st - 20 * kn * (1 - f) + 20 * f) * rz(10 - 10 * kn - 50 * f), 'jaw': rx(-20 * st - 8 * kn), 'brow': move(0, 0, .018 * kn)}
    # knees: the feet stay and roll on their toes while he sinks forward; in the fall the legs stretch out behind him
    root = p.pop('root'); feet(p, (.05, -.07 + .20 * kn, .16 * kn), (-.05, .07 + .08 * kn, .16 * kn), tl=-52 * kn, tr=-52 * kn, bl=(.12, -1, -.6 * kn), br=(-.12, -1, -.6 * kn))
    out = {}
    for s, k in (('_l', 1), ('_r', -1)): out['leg' + s] = rx(3) * ry(-6 * k); out['shin' + s] = rx(-6 if k > 0 else -16); out['foot' + s] = rx(-62)
    legs = blend({b: p[b] for b in out}, out, f); p.update(legs); p['root'] = root
    keys = [K(0, S0), (.13, (-.24, -.48, 1.32), (-.6, -.1, .8), S0[2]), (.24, (-.50, -.60, 1.45), (-.75, -.65, -.1), (.6, -.6, .3)), (.36, (-.56, -.66, 1.18), (-.04, -.06, -1), (1, .15, 0)), (.55, (-.56, -.66, 1.16), (-.02, -.03, -1), (1, .15, 0)), (1, (-.56, -.66, 1.16), (-.02, -.03, -1), (1, .15, 0))]
    a, d, e = flow(min(t, .55), keys); two = 1 - ramp(t, .08, .2); let = ramp(t, .52, .74)
    D = m.deltas(p, 'root')['root']; hold(p, a, d, e, both=two, free=(D @ V((.42, -.30, .80 - .05 * kn)), (.2, -.8, .4))); sw = m.deltas(p, 'sword')['sword']
    if let > 0:                                                              # the sword stays in the floor, the hand slides off it
        fist(p, '_r', V(a).lerp(V((-.62, -1.02, .10)), let), V(d).lerp(V((.5, -.8, .1)), let)); fist(p, '_l', (D @ V((.42, -.30, .75))).lerp(V((.95, -.95, .10)), let), (.2, -1, .2))
        put(p, 'sword', V(a) + V((.02 * wave(t, 0, 9) * (1 - ramp(t, .6, .8)), 0, 0)), basis(e, d))
    if t > .60:                                                              # the crown rolls away
        k = ramp(t, .60, .90); h0 = m.point({**p, 'crown': Pose()}, 'crown', m.bones['crown'][0]); put(p, 'crown', h0.lerp(V((.62, -1.95, .06)), k) + V((0, 0, .12 * bump(t, .60, .70, .80))), (rz(200 * k) * rx(-86 * (1 - k)) * ry(16 * bump(t, .7, .85, 1))).q)
    lie = ramp(t, .5, .75); fin(p, t, back=8, amp=2 * (1 - lie), gravity=lie == 0, tab=0, puff=-.06 * lie)
    if lie > 0:
        flat = {b: p[b] for b in ('cape1', 'cape2', 'cape3', 'capes_l', 'capes_r')}; up = dict(p); fin(up, .5, back=8, amp=0); w = bump(t, .5, .68, .84)
        for b in flat: p[b] = Pose(up[b].q.slerp((rx({'cape1': 2, 'cape2': 8, 'cape3': 7}.get(b, 9) - 16 * w) * ry(0)).q, lie))
    p['tab1'] = rx(4 + 14 * kn * (1 - lie) - 14 * lie); p['tab2'] = rx(0); return p
def sleep(t):
    b = wave(t); p = {'root': rx(88) * move(0, -1.05, .345), 'chest': rx(3 * b) * size(1 + .03 * b), 'head': rx(-14 + 2 * b) * rz(14), 'jaw': rx(-14 - 14 * b), 'brow': move(0, 0, -.022), 'stache': rx(16 * clamp(wave(t, -.12)) + 9 * wave(t, 0, 12) * clamp(-b)) , 'crown': rx(-26) * move(0, -.07, .015),
                      'leg_l': rx(46) * ry(8), 'shin_l': rx(-92), 'foot_l': rx(22), 'leg_r': ry(-9) * rx(2), 'shin_r': rx(-2), 'foot_r': rx(-14) * rz(-30)}
    hold(p, (-.02, -.47 - .012 * b, 1.42), (-.05, .05, -1), (1, 0, 0), 'chest'); fin(p, t, back=0, amp=0, gravity=False, tab=-2); p['cape1'] = rx(10); p['cape2'] = rx(3); p['cape3'] = rx(4); p['capes_l'] = p['capes_r'] = rx(12)
    p['tab2'] = rx(-3); p['mane_b'] = rx(-24); p['mane_l'] = p['mane_r'] = rx(-14); return p
def eat(t):
    k = track(t, (0, 0), (.05, 0), (.22, 1), (.36, 1), (.60, 0), (1, 0)); tear = bump(t, .27, .40, .50); chew = wave(t, 0, 8) * ramp(t, .44, .5) * (1 - ramp(t, .90, .98)); lunge = bump(t, .14, .26, .36); glad = bump(t, .48, .66, .9)
    p = {'hips': move(.02 * k, 0, -.035 - .03 * lunge) * rz(-4 + 6 * tear), 'chest': rx(-9 * lunge + 9 * tear + 5 * glad) * rz(6 * k - 16 * tear), 'head': rx(-14 * lunge + 14 * tear + 9 * glad) * rz(4 + 14 * k - 34 * tear) * ry(5 * chew + 6 * glad), 'jaw': rx(-26 * bump(t, .08, .21, .28) - 9 - 9 * chew),
         'stache': rx(14 * chew) * ry(9 * chew), 'brow': move(0, 0, .018 * glad + .008 * chew - .014 * tear), 'meal': size(1), 'crown': ry(4 * chew)}
    feet(p, **ST); out = V((.80, -.50, 1.22)) + V((0, 0, .05 * chew * glad)); bite = V((.36, -.52, 1.72)).lerp(V((.62, -.66, 1.66)), tear)
    hold(p, *POST, both=0, free=(out.lerp(bite, k), V((.1, -.25, 1)).lerp(V((-.92, .10, .34)), k)), bendl=(1, .2, -.6)); return fin(p, t, amp=3, puff=.04 * glad)
def work(t):
    """On guard: strokes his moustache, sends somebody off with a wide arm, thumps the sword on the floor."""
    twirl = ramp(t, .04, .11) * (1 - ramp(t, .24, .31)); k = track(t, (0, 0), (.34, 0), (.38, -.25), (.45, 1), (.64, 1), (.74, 0), (1, 0)); th = max(bump(t, .78, .83, .865), bump(t, .87, .92, .955)); boom = max(bump(t, .855, .875, .92), bump(t, .945, .965, 1))
    nod = bump(t, .46, .51, .55) + bump(t, .55, .60, .65); q = wave(t, 0, 10) * twirl
    p = {'hips': move(.03 * k, 0, -.03 + .025 * th - .02 * boom) * rz(12 * k), 'chest': rz(20 * k - 5 * twirl) * rx(-3 * k + 6 * th - 5 * boom + 3 * twirl) * ry(4 * k), 'head': rz(26 * k - 16 * twirl) * rx(7 * twirl - 9 * nod + 4 * th - 7 * boom) * ry(-8 * twirl), 'jaw': rx(-22 * nod - 14 * boom - 2),
         'brow': move(0, 0, .02 * twirl - .016 * max(k, 0) - .01 * boom), 'stache': ry(-8 * twirl + 5 * q), 'crown': move(0, 0, .03 * boom)}
    feet(p, (.06, -.02, 0), (-.06, .0, 0)); a, d, e = POST; hip, lip = V((.62, -.14, 1.04)), V((.33, -.46, 1.74 + .03 * q)); far = V((.84, -.52, 2.02 - .16 * nod))
    goal = hip.lerp(lip, twirl) if t < .33 else hip.lerp(far, k); fd = V((.3, -.6, .6)).lerp(V((-.3, -.2, 1)), twirl) if t < .33 else V((.3, -.6, .6)).lerp(V((.6, -.6, .55)), max(k, 0))
    hold(p, V(a) + V((0, 0, .17 * th)), d, e, both=0, free=(goal, fd), bendl=(.7, .5, -.6)); return fin(p, t, amp=3, puff=.09 * boom)
def carried(t):
    s, k = wave(t), wave(t, 0, 2); p = {'root': move(0, 0, .72) * ry(6 * s) * rz(5 * wave(t, .25)), 'hips': rx(6), 'chest': rx(9 + 3 * k) * rz(8 * s), 'head': rx(-14 + 4 * k) * rz(14 * s), 'jaw': rx(-13 - 9 * k), 'brow': move(0, 0, -.018), 'crown': rx(-13) * ry(5 * s), 'stache': rx(10 * k),
                                        'leg_l': rx(20 + 32 * k), 'leg_r': rx(20 - 32 * k), 'shin_l': rx(-38 + 24 * wave(t, .1, 2)), 'shin_r': rx(-38 - 24 * wave(t, .1, 2)), 'foot_l': rx(-22), 'foot_r': rx(-22)}
    hold(p, (-.66, -.34, 1.52 + .10 * s), (-.72, -.30, .60 + .40 * s), (.6, 0, .7), 'chest', both=0, free=((.50, -.48 + .08 * k, 1.62 + .10 * k), (.1, .1, 1))); return fin(p, t, back=2, amp=4, puff=.12, sway=-7 * s, tab=8)
def cheer(t):
    j = abs(wave(t)); late = abs(wave(t, -.07)); q = wave(t); p = {'hips': move(0, 0, -.10 + .32 * j) * rz(12 * q), 'chest': rx(6 + 5 * j) * ry(5 * q), 'head': rx(10 + 6 * j) * ry(-9 * q), 'jaw': rx(-12 - 14 * j), 'brow': move(0, 0, .02 * j), 'crown': move(0, 0, .17 * max(late - .25, 0) * 2) * ry(16 * q * late), 'stache': rx(-16 + 30 * late)}
    lift = max(0, .32 * j - .09); feet(p, (.05 + .10 * j, -.03, lift + .05 * j * (q > 0)), (-.05 - .10 * j, -.03, lift + .05 * j * (q < 0)), tl=-24 * j, tr=-24 * j)
    hold(p, (-.52, -.26, 1.70 + .32 * j), (-.30 - .25 * q, -.05, 1), (1, 0, .3), 'hips', both=0, free=((.60, -.32, 1.78 + .20 * wave(t, .1, 2)), (-.1, .1, 1))); return fin(p, t, back=5 + 20 * late, amp=4, n=2, puff=.16 * late, tab=6 + 20 * late)
def spawn(t):
    z = track(t, (0, 3.2), (.05, 3.1), (.24, 0), (1, 0)) if t > .05 else 3.2; air = 1 - ramp(t, .18, .25); kn = ramp(t, .16, .27) * (1 - ramp(t, .52, .80)); j = bump(t, .23, .28, .42); calm = 1 - max(kn, air)
    p = {'root': move(0, 0, z), 'hips': move(0, -.04 * kn, -.035 - .36 * kn - .03 * j) * rz(-6 * calm) * rx(-5 * kn), 'chest': rx(6 * air - 20 * kn - 6 * j) * rz(-4 * calm), 'head': rx(-14 * air - 8 * kn * (1 - ramp(t, .36, .5)) + 18 * kn * ramp(t, .36, .5)) * rz(10 * calm), 'brow': move(0, 0, -.018 * kn), 'crown': move(0, 0, .06 * j), 'jaw': rx(-16 * bump(t, .55, .75, .95)), 'tab1': rx(4 + 30 * kn), 'tab2': rx(-8 * kn)}
    U = lambda o: V(o) + V((0, 0, z)); feet(p, U((.05 + .05 * kn, -.07 - .16 * kn - .1 * air, .10 * air)), U((-.05, .07 + .30 * kn + .12 * air, .16 * kn + .16 * air)), tr=-52 * kn - 20 * air, tl=-15 * air, br=(-.12, -1, -.6 * kn))
    keys = [(0, (0, -.44, 1.80), (0, -.10, -1), (1, 0, 0)), (.17, (0, -.50, 1.80), (0, -.10, -1), (1, 0, 0)), (.25, (0, -.66, 1.34), (0, -.08, -1), (1, 0, 0)), (.52, (0, -.64, 1.34), (0, -.07, -1), (1, 0, 0)), (.70, (-.16, -.60, 1.30), (-.85, -.50, .05), (.6, -.6, .6)), K(.88, S0), K(1, S0)]
    a, d, e = flow(t, keys); hold(p, a + V((0, 0, z)), d, e); o = ramp(t, .23, .45)
    put(p, 'ring', (0, -.3, .05 - .35 * ramp(t, .40, .52)), rz(60 * t).q, .4 + 1.3 * o if .23 < t < .53 else 0); p['aura'] = size(max(1 - ramp(t, .35, .6), .001))
    up = 60 * air * (t > 0) + 20 * bump(t, .2, .3, .5); return fin(p, t, back=8 + up, amp=4 * bump(t, .3, .6, 1) + 5 * air, n=3, puff=.12 * j + .12 * bump(t, .55, .75, 1), tab=10)

def named(n, f):
    def g(t): NOW[0] = n; return f(t)
    return g
def clip(n, s, f, **k): m.clip(n, s, named(n, f), **k)
clip('idle', 3.0, idle); clip('walk', 1.0, walk, speed=.66 / (.6 * 1.0)); clip('run', .64, run, speed=.74 / (.42 * .64))
clip('attack_a', 1.2, sweep); clip('attack_b', 1.4, rising); clip('special', 2.7, sky)
clip('hit', .5, hit); clip('death', 2.2, death); clip('sleep', 3.4, sleep); clip('eat', 2.6, eat); clip('work', 4.0, work); clip('carried', 1.2, carried); clip('cheer', 1.1, cheer); clip('spawn', 2.0, spawn)
m.attack('attack_a', 'Wide sweep', 'melee', .61, 2.1, LIGHT, radius=1.9, effect='push', about='One great cut from right to left; hits everything before him.')
m.attack('attack_b', 'Light wave', 'projectile', .78, 9, LIGHT, damage='holy', radius=.9, bone='sword', at=tuple(G + V((0, 0, 1.0))), about='A rising cut throws a blade of light.')
m.attack('special', 'Sword from the sky', 'area', 1.67, 6, '#ffc23d', damage='holy', radius=2.6, effect='stun', about='Calls the sun; a great sword of light falls and the ground rings.')

def check():
    """Depth below the floor and a slipping left hand, in centimetres."""
    solid = [(v, w) for v, w in zip(m.v, m.w) if not set(w) & m.hidden]
    for n, (_, fn) in m.clips.items():
        lo = (9, 0, '')
        for i in range(17):
            D = m.deltas(fn(i / 16))
            for v, w in solid:
                b = max(w, key=w.get)
                if b == 'sword': continue
                z = sum(((D[x] @ v).z * k for x, k in w.items()), 0) / sum(w.values()); lo = min(lo, (z, i / 16, b))
        print(f'FORGE: check {n}: lowest {lo[0] * 100:.0f} cm at t={lo[1]:.2f} ({lo[2]}), left hand off the grip by {GAP.get(n, 0) * 100:.0f} cm')
if '--check' in sys.argv: check()
m.done()
