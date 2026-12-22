"""The Hollow Regent: the dungeon's boss. A towering antlered lord with nothing in his ribs but a cold turquoise fire.
One antler broke long ago and was capped with gold; his right arm has grown into a root claw; the keys at his belt open
every door below; the crown no longer touches him, it floats."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

BONE, BONE2, GOLD, FIRE = '#d9c9a3', '#f3e9cc', '#d9a23a', '#3df0d0'
CLOAK, CLOAK2, LINING, MOSS, MOSS2 = '#43226e', '#7d48ae', '#7c2440', '#5d7a35', '#8fa84c'
RIB, RIB2 = '#8f7a58', '#c9b487'
BARK, BARK2, HIDE, ANTLER, IRON = '#4b352c', '#7d5a41', '#4a3440', '#8d6a45', '#4a4752'
m = Model('hollowregent', 'The Hollow Regent', height=3.3, side='dungeon', about='Lord of the dungeon. There is only ever one.')

def cone(bone, base, tip, r, color, seg=4, **kw): m.tube([base, tip], [r, r * .05], color, bone, seg=min(seg, 5), **kw)      # half the triangles of spike()
m.spike = cone
TALLY, raw0 = {}, m.raw
def raw1(v, f, *a, **k):
    import inspect
    q = next(i.lineno for i in inspect.stack() if i.filename.endswith('hollowregent.py') and i.function in ('<module>', 'hand')); TALLY[q] = TALLY.get(q, 0) + sum(len(x) - 2 for x in f) * (2 if k.get('mirror') else 1); raw0(v, f, *a, **k)
m.raw = raw1

# ---- bones (the cloak comes early, so that its floor test is quick)
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hips', (0, .02, 1.36), (0, .02, 1.48), 'root')
m.bone('spine', (0, .06, 1.45), (0, .08, 1.62), 'hips')
m.bone('chest', (0, .08, 1.62), (0, .06, 2.25), 'spine')
m.bone('capeb1', (0, .32, 2.15), (0, .50, 1.40), 'chest'); m.bone('capeb2', (0, .50, 1.40), (0, .72, .70), 'capeb1'); m.bone('capeb3', (0, .72, .70), (0, 1.25, .05), 'capeb2')
for s, k in (('l', 1), ('r', -1)):
    m.bone(f'cape{s}1', (k * .5, .2, 2.15), (k * .80, .30, 1.15), 'chest'); m.bone(f'cape{s}2', (k * .80, .30, 1.15), (k * .98, .36, .12), f'cape{s}1')
m.bone('core', (0, -.02, 1.80), (0, -.02, 2.0), 'chest')
m.bone('neck', (0, -.02, 2.28), (0, -.14, 2.46), 'chest')
m.bone('head', (0, -.16, 2.46), (0, -.18, 2.85), 'neck')
m.bone('jaw', (0, -.28, 2.47), (0, -.60, 2.30), 'head')
m.bone('beard', (0, -.50, 2.32), (0, -.50, 1.98), 'jaw')
m.bone('eyes', (0, -.44, 2.72), (0, -.44, 2.80), 'head')
m.bone('crown', (0, -.14, 3.30), (0, -.14, 3.42), 'head')
m.bone('charm', (-.60, .02, 3.04), (-.60, .02, 2.70), 'head')
m.bones_lr('arm', (.52, .02, 2.20), (.70, .06, 1.70), 'chest')
m.bones_lr('fore', (.70, .06, 1.70), (.74, -.12, 1.20), 'arm')
m.bones_lr('hand', (.74, -.12, 1.20), (.75, -.17, .98), 'fore')
m.bones_lr('fing', (.75, -.17, .99), (.75, -.14, .62), 'hand')
m.bones_lr('leg', (.20, .03, 1.36), (.25, -.26, .96), 'hips')
m.bones_lr('shin', (.25, -.26, .96), (.25, .14, .46), 'leg')
m.bones_lr('foot', (.25, .14, .46), (.25, -.02, .02), 'shin')
m.bone('tab1', (0, -.23, 1.36), (0, -.28, .95), 'hips'); m.bone('tab2', (0, -.28, .95), (0, -.28, .50), 'tab1')
m.bone('keys', (.27, -.10, 1.34), (.30, -.12, 1.05), 'hips')
m.bone('orb', (0, -.12, 1.90), (0, -.12, 2.1), 'chest', hidden=True)
m.bone('snack', (-.75, -.20, .62), (-.75, -.20, .75), 'fing_r', hidden=True)
m.bone('trail', (0, 0, 1.5), (0, 0, 1.7), 'root', hidden=True)
m.bone('ring', (0, 0, .03), (0, 0, .2), 'root', hidden=True)
TR = 1.75
for i in range(4):
    a = pi / 4 + i * pi / 2; m.bone(f'tend{i}', (TR * cos(a), TR * sin(a), 0), (TR * cos(a), TR * sin(a), .4), 'root', hidden=True)

# ---- cloth: rows go from top to bottom, columns from the creature's right to its left
def cloth(rows, wfn, out, out2, inn, trim=(), trimc=GOLD, thick=.03):
    n, c = len(rows), len(rows[0]); mid = Vector((0, sum(p.y for r in rows for p in r) / (n * c) - .5, 0)); o = [p for r in rows for p in r]; ins = []
    for p in o: d = Vector((p.x - mid.x, p.y - mid.y, 0)).normalized(); ins.append(p - d * thick)
    allv = o + ins; N = n * c; F = {'o': [], 't': [], 'i': []}
    for i in range(n - 1):
        for j in range(c - 1):
            a, b, d, e = i * c + j, i * c + j + 1, (i + 1) * c + j + 1, (i + 1) * c + j
            F['t' if i in trim else 'o'].append([a, b, d, e]); F['i'].append([N + e, N + d, N + b, N + a])
        a, b = i * c, (i + 1) * c; F['t'].append([a, b, N + b, N + a]); a += c - 1; b += c - 1; F['t'].append([N + a, N + b, b, a])
    for j in range(c - 1):
        a = (n - 1) * c + j; F['t'].append([a, a + 1, N + a + 1, N + a]); F['t'].append([N + j, N + j + 1, j + 1, j])
    for k, c1, c2 in (('o', out, out2), ('t', trimc, trimc), ('i', inn, inn)):
        used = sorted({i for f in F[k] for i in f}); ix = {u: i for i, u in enumerate(used)}
        m.raw([allv[u] for u in used], [[ix[i] for i in f] for f in F[k]], [wfn(allv[u]) for u in used], c1, color2=c2)

COLS = 15
def cape_rows():
    out = []
    for v in (0, .1, .26, .45, .66, .86, .93, 1.0):
        row = []
        for j in range(COLS):
            u = -1 + 2 * j / (COLS - 1); a = math.radians(u * lerp(84, 112, smooth((v - .5) * 2))); b = max(cos(a), 0)
            fold = 1 + .075 * v * (1 if j % 2 else -1)
            rx_, ry_ = lerp(.44, 1.0, v ** .85) * fold, (lerp(.22, .52, v) + .52 * b * v ** 2.2) * fold
            zb = lerp(.17, .045, b) + (0 if j % 2 else .07 * (1 - .7 * b)) + (.10 if j in (3, 10) else 0)
            row.append(Vector((rx_ * sin(a), lerp(.12, .24, v) + ry_ * cos(a), max(lerp(2.34, zb, v ** .95), zb))))
        out.append(row)
    return out
def cape_w(p):
    side = smooth((abs(p.x) / max(abs(p.x) + max(p.y - .15, 0), .01) - .42) / .34); s = 'capel' if p.x > 0 else 'caper'
    top = ramp(p.z, 2.0, 2.28); w = {'chest': top}
    k1, k2 = ramp(p.z, 1.20, 1.60), ramp(p.z, .5, .9); r = 1 - top
    w['capeb1'] = r * (1 - side) * k1; w['capeb2'] = r * (1 - side) * (1 - k1) * k2; w['capeb3'] = r * (1 - side) * (1 - k1) * (1 - k2)
    k = ramp(p.z, .9, 1.4); w[s + '1'] = r * side * k; w[s + '2'] = r * side * (1 - k)
    return {b: x for b, x in w.items() if x > .002}
HEM = cape_rows()[-1]; cloth(cape_rows(), cape_w, CLOAK, CLOAK2, LINING, trim=(5,))
col = []
for v, z in ((1, 2.66), (.80, 2.57), (0, 2.26)):          # standing collar
    row = []
    for j in range(9):
        u = -1 + j / 4; a = math.radians(u * 92); up = .10 * (1 if j % 2 == 0 else -.6) * v - .20 * v * u * u
        row.append(Vector((lerp(.36, .66, v) * sin(a), .12 + lerp(.24, .50, v) * cos(a), z + up)))
    col.append(row)
cloth(col, lambda p: {'chest': 1.0}, CLOAK, CLOAK2, LINING, trim=(0,))

# ---- hollow trunk
m.ball('hips', (0, .03, 1.37), (.27, .20, .17), HIDE, seg=10, rings=6)
m.tube([(0, .10, 1.36), (0, .13, 1.55), (0, .17, 1.75), (0, .17, 2.0), (0, .08, 2.22)], [.09, .065, .07, .07, .09], RIB, ['hips', 'spine', 'chest', 'chest'], seg=6)
for i, z in enumerate((1.50, 1.58, 1.66)): m.spike(['spine', 'spine', 'chest'][i], (0, .08, z), (0, -.03, z - .02), .075, RIB2, seg=5)
for i, (z, w) in enumerate(((1.62, .27), (1.76, .36), (1.90, .41), (2.04, .41), (2.17, .36))):
    e = .10 if i else .16
    m.tube([(.03, .19, z + .05), (w * .78, .16, z + .05), (w, -.03, z - .01), (w * .66, -.27, z - .085), (e, -.31, z - .10 + .02 * i)],
           [.05, .05, .047, .038, .008], RIB, 'chest', seg=4, color2=RIB2, mirror=True)
m.tube([(-.56, 0, 2.23), (-.2, -.06, 2.27), (.2, -.06, 2.27), (.56, 0, 2.23)], [.075, .06, .06, .075], RIB2, 'chest', seg=6)
# the cold fire
m.ball('core', (0, -.04, 1.80), (.22, .19, .22), FIRE, seg=7, rings=5, glow=6); m.tube([(0, -.02, 1.52), (0, -.06, 1.62), (0, -.05, 1.76)], [.03, .13, .17], FIRE, 'core', seg=6, glow=6)
for i in range(5):
    a = i * 1.257; m.spike('core', (.10 * cos(a), -.03 + .09 * sin(a), 1.90), (.15 * cos(a + .5), -.03 + .12 * sin(a + .5), 2.17 + .06 * (i % 2)), .08, '#a8ffe9', seg=4, glow=4)
# belt, front cloth, keys, hip plates
m.lathe('hips', (0, .03, 1.40), [(.27, 0), (.30, .02), (.30, .09), (.27, .11)], '#6d3f28', seg=10, squash=.78)
m.ball('hips', (0, -.21, 1.45), (.10, .045, .10), GOLD, seg=8, rings=5, metal=True); m.ball('hips', (0, -.25, 1.45), (.045, .025, .06), FIRE, seg=6, rings=4, glow=3)
m.tube([(0, -.225, 1.40), (0, -.265, 1.15), (0, -.28, .90), (0, -.28, .62)], [(.17, .02), (.18, .02), (.17, .02), (.16, .02)], CLOAK, ['tab1', 'tab2'], color2=CLOAK2)
m.tube([(0, -.28, .64), (0, -.28, .56), (0, -.28, .44)], [(.172, .028), (.16, .028), (.02, .01)], GOLD, 'tab2')
m.plate('tab1', [(0, -.13), (.07, 0), (0, .13), (-.07, 0)], .05, GOLD, at=(0, -.29, 1.10))
for k in (1, -1):
    m.tube([(k * .25, .06, 1.45), (k * .33, .07, 1.25), (k * .36, .08, 1.06)], [(.13, .025), (.15, .025), (.03, .015)], '#8a5230', 'hips', up=(0, 1, 0))
m.lathe('keys', (.29, -.13, 1.20), [(.075, 0), (.125, .018), (.075, .024)], IRON, seg=8, rot=rx(80), metal=True)
for i, x in enumerate((-.05, .0, .055)):
    z = 1.0 - .03 * (i % 2); g = GOLD if i % 2 else IRON; m.tube([(.29 + x, -.15, z + .13), (.29 + x, -.15, z - .15)], .017, g, 'keys', seg=4, metal=True); m.tube([(.29 + x, -.15, z - .10), (.35 + x, -.15, z - .10)], .026, g, 'keys', seg=4, metal=True)
# ---- mantle of moss leaves
for i in range(20):
    a = math.radians(-128 + 256 * (i // 2) / 9); b = i % 2; r = .40 if b else .47
    x, y = sin(a), cos(a)
    m.spike('chest', (r * x * 1.1, .06 + r * .62 * y, 2.40 - .05 * b), (r * x * 1.62, .07 + r * 1.05 * y, 2.12 - .07 * b + .05 * (i % 3)),   .135, MOSS if b else MOSS2, seg=4, jitter=.01)
# gold pauldron on the left, stump with mushrooms on the right
m.lathe('chest', (.60, .0, 2.27), [(.24, -.05), (.25, 0), (.20, .11), (.10, .18), (.02, .19)], GOLD, seg=9, rot=ry(24), metal=True)
for i in range(3): m.spike('chest', (.60 + .05 * i, -.10 + .10 * i, 2.40), (.76 + .08 * i, -.18 + .18 * i, 2.62 - .03 * i), .045, BONE2, seg=5)
m.lathe('chest', (-.62, .02, 2.22), [(.22, -.06), (.25, .02), (.21, .12), (.20, .24)], BARK, seg=8, rot=ry(-20), jitter=.03, color2=BARK2)
m.lathe('chest', (-.70, .02, 2.445), [(.17, 0), (.16, .02)], '#c79a62', seg=6, rot=ry(-20))
m.spike('chest', (-.72, .12, 2.36), (-1.0, .26, 2.62), .05, BARK2, seg=5)
for x, y, z, r in ((-.68, -.17, 2.36, .10), (-.83, -.08, 2.32, .075), (-.60, -.21, 2.24, .06)):
    m.lathe('chest', (x, y, z), [(r * .3, -r), (r * .3, 0), (r, .01), (r * .8, r * .6), (r * .2, r * .95)], '#ffb04a', seg=7, rot=rx(25), glow=1.6)

# ---- head, bigger than life: written at small size, grown around the neck
def H(x, y, z, k=1.35): return (x * k, -.16 + (y + .16) * k, 2.46 + (z - 2.46) * k)
m.tube([(0, .02, 2.22), (0, -.08, 2.36), (0, -.16, 2.50)], [.13, .11, .13], BARK, ['chest', 'neck', 'head'], seg=7)
m.ball('head', H(0, -.19, 2.62), (.225, .25, .215), BONE, seg=9, rings=6, color2=BONE2)
m.tube([H(0, -.24, 2.61), H(0, -.40, 2.565), H(0, -.54, 2.50), H(0, -.62, 2.455)], [(.19, .165), (.14, .125), (.105, .09), (.07, .05)], BONE, 'head', seg=8, color2=BONE2)
m.spike('head', H(0, -.30, 2.74), H(0, -.58, 2.525), .055, BONE2, seg=4)                                              # nose ridge
m.ball('head', H(.032, -.605, 2.475), (.024, .026, .03), '#33202a', seg=5, rings=3, mirror=True)                   # nostrils
m.ball('head', H(.108, -.325, 2.635), (.085, .06, .08), '#24142c', seg=6, rings=4, mirror=True, rot=rz(28))         # sockets
m.ball('eyes', H(.116, -.362, 2.642), (.060, .045, .060), FIRE, seg=6, rings=4, mirror=True, glow=6)
m.tube([H(.015, -.43, 2.655), H(.10, -.39, 2.70), H(.20, -.27, 2.765)], [.028, .05, .018], BONE2, 'head', seg=5, mirror=True)       # angry brows
m.spike('head', H(.15, -.28, 2.56), H(.20, -.36, 2.44), .045, BONE, seg=5, mirror=True)                                # cheek spurs
for x in (.035, .075): m.spike('head', H(x, -.54 + x, 2.475), H(x * 1.05, -.55 + x, 2.40), .024, BONE2, seg=4, mirror=True)
m.spike('head', H(.075, -.47, 2.475), H(.08, -.485, 2.36), .03, GOLD, seg=4, metal=True)                                 # one gold fang
m.tube([H(0, -.22, 2.48), H(0, -.38, 2.43), H(0, -.54, 2.385)], [(.13, .05), (.10, .045), (.05, .03)], BONE, 'jaw', seg=7)
for i, (x, l) in enumerate(((-.09, .17), (-.04, .27), (.02, .34), (.08, .22))):
    m.spike('beard', (x * 1.1, -.55 + abs(x) * .9, 2.37), (x * 1.5, -.52 + abs(x) * .5, 2.34 - l), .062, MOSS2 if i % 2 else MOSS, seg=5)
m.lathe('beard', (.028, -.53, 2.16), [(.05, 0), (.05, .05)], GOLD, seg=6, metal=True)
m.tube([H(-.09, -.33, 2.76), H(-.06, -.36, 2.715), H(-.10, -.375, 2.68)], .008, GOLD, 'head', seg=4)                      # mended crack
m.plate('head', [(0, -.05), (.10, .02), (.24, .0), (.14, .08), (.0, .05)], .05, HIDE, at=H(.14, -.10, 2.64), rot=rz(20), mirror=True)   # ears
# ---- antlers: the left whole, the right broken and capped
def branch(pts, r0, r1, seg=6): n = len(pts) - 1; m.tube(pts, [lerp(r0, r1, (i / n) ** .8) for i in range(n + 1)], ANTLER, 'head', seg=seg, color2=BONE2)
branch([(.13, -.13, 2.84), (.34, -.04, 2.96), (.66, .06, 3.02), (.94, .02, 3.18), (1.06, -.12, 3.44)], .125, .018)
branch([(.36, -.04, 2.97), (.42, -.10, 3.18), (.36, -.18, 3.40)], .080, .014, 5); branch([(.66, .06, 3.03), (.73, .10, 3.28), (.67, .04, 3.52)], .080, .014, 5)
branch([(.90, .02, 3.15), (1.10, .10, 3.22), (1.28, .06, 3.36)], .065, .012, 5); branch([(.24, -.10, 2.90), (.36, -.32, 2.92), (.38, -.54, 3.08)], .075, .014, 5)
branch([(-.13, -.13, 2.84), (-.34, -.04, 2.96), (-.62, .04, 3.05)], .125, .085)
branch([(-.36, -.04, 2.97), (-.46, -.12, 3.18), (-.42, -.20, 3.38)], .080, .014, 5); branch([(-.24, -.10, 2.90), (-.38, -.30, 2.92), (-.46, -.46, 3.06)], .075, .014, 5)
m.tube([(-.56, .03, 3.03), (-.66, .05, 3.065), (-.69, .06, 3.075)], [.108, .10, .06], GOLD, 'head', seg=7, metal=True)
m.tube([(-.60, .03, 3.03), (-.60, .03, 2.84)], .010, GOLD, 'charm', seg=4, metal=True)                                  # small lantern on a chain
m.lathe('charm', (-.60, .03, 2.66), [(.05, 0), (.065, .02), (.065, .03)], IRON, seg=6, metal=True); m.ball('charm', (-.60, .03, 2.735), (.045, .045, .055), '#ffb04a', seg=6, rings=4, glow=4)
m.lathe('charm', (-.60, .03, 2.775), [(.07, 0), (.05, .035), (.015, .07)], IRON, seg=6, metal=True)
# ---- floating crown: six equal shards, so one sixth of a turn looks like a whole one
for i in range(6):
    q = rz(60 * i); at = Vector((0, -.14, 3.30)); P = lambda x, y, z: at + q.q @ Vector((x, y, z))
    m.plate('crown', [(-.15, -.08), (.15, -.08), (.17, .07), (.06, .08), (0, .34), (-.06, .08), (-.17, .07)], .09, GOLD, at=P(0, -.35, 0), rot=q * rx(-10), metal=True)
    m.ball('crown', P(0, -.40, .02), (.05, .04, .07), FIRE, seg=4, rings=3, glow=5)

m.tube([Vector((0, -.14, 3.24)) + Vector((.25 * cos(i * pi / 5), .25 * sin(i * pi / 5), 0)) for i in range(11)], .022, FIRE, 'crown', seg=3, glow=4)   # what holds it up

# ---- arms
m.tube([(.50, .02, 2.24), (.61, .04, 1.96), (.70, .06, 1.72), (.72, .01, 1.55)], [.13, .115, .115, .13], CLOAK, ['arm_l', 'arm_l', 'fore_l'], seg=7, color2=CLOAK2, mirror=True)
m.tube([(.70, .04, 1.66), (.73, -.06, 1.38), (.745, -.13, 1.16)], [.065, .05, .055], BONE, 'fore_l', seg=6)
m.tube([(.71, .03, 1.62), (.735, -.03, 1.44), (.75, .02, 1.26)], [(.125, .125), (.16, .18), (.20, .27)], CLOAK, 'fore_l', seg=8, color2=CLOAK2)
m.tube([(.75, .015, 1.275), (.752, .02, 1.235)], [(.205, .275), (.205, .275)], GOLD, 'fore_l', seg=8); m.tube([(.752, .02, 1.24), (.752, .02, 1.230)], [(.17, .235), (.165, .23)], '#2a1238', 'fore_l', seg=6)
m.lathe('fore_l', (.742, -.115, 1.20), [(.07, -.02), (.078, 0), (.07, .05)], GOLD, seg=7, metal=True)
def hand(k, s, col, col2, tip, r):
    b = '_l' if k > 0 else '_r'; W = Vector((k * .74, -.12, 1.20)); P = lambda x, y, z: W + Vector((k * x, y, z)) * s
    m.tube([P(0, .01, .03), P(.005, -.035, -.10), P(.01, -.04, -.20)], [(.055 * s, .05 * s), (.10 * s, .05 * s), (.105 * s, .045 * s)], col, 'hand' + b, seg=7, color2=col2)
    for i in range(4):
        x = -.085 + i * .06; f = (i - 1.5) * .022; l = (.88, 1.05, 1, .82)[i]
        m.tube([P(x, -.04, -.17), P(x + f, -.075, -.17 - .13 * l), P(x + 1.8 * f, -.06, -.17 - .25 * l)], [r * s, r * 1.05 * s, r * .75 * s], col, 'fing' + b, seg=4, color2=col2)
        m.spike('fing' + b, P(x + 1.7 * f, -.063, -.17 - .23 * l), P(x + 2.1 * f, .02, -.17 - .43 * l), r * .85 * s, tip, seg=5)
    m.tube([P(-.08, -.03, -.07), P(-.16, -.06, -.14), P(-.17, -.07, -.21)], [r * s, r * s, r * .8 * s], col, 'hand' + b, seg=5, color2=col2)
    m.spike('hand' + b, P(-.17, -.07, -.20), P(-.14, -.05, -.33), r * .8 * s, tip, seg=5)
hand(1, 1.15, BONE, BONE2, '#33202a', .025)
hand(-1, 1.75, BARK, BARK2, BONE2, .032)
for i in range(4): m.lathe('fing_l', (.74 - .085 * 1.15 + i * .069, -.165, .98), [(.034, 0), (.034, .025)], GOLD if i != 2 else FIRE, seg=5, metal=i != 2, glow=3 if i == 2 else 0)
m.tube([(-.70, .05, 1.70), (-.72, -.02, 1.48), (-.74, -.10, 1.28), (-.745, -.13, 1.14)], [.09, .115, .12, .10], BARK, 'fore_r', seg=7, jitter=.02, color2=BARK2)
for a, b in (((-.80, .02, 1.45), (-1.02, .16, 1.60)), ((-.74, .06, 1.35), (-.80, .28, 1.40))): m.spike('fore_r', a, b, .05, BARK2, seg=5)
m.tube([(-.80, -.12, 1.52), (-.70, -.16, 1.42), (-.64, -.12, 1.28), (-.70, .0, 1.2)], .022, FIRE, 'fore_r', seg=4, glow=2.5)               # fire in the cracks
# ---- legs of a stag
m.tube([(.19, .05, 1.42), (.22, -.10, 1.18), (.25, -.24, .98), (.25, -.17, .84), (.25, .04, .60), (.25, .13, .47)], [.15, .15, .10, .095, .07, .055], HIDE, ['leg_l', 'shin_l'], seg=6, blendness=.25, mirror=True)
m.ball('shin_l', (.25, -.28, .95), (.095, .08, .11), BONE, seg=6, rings=4, mirror=True)
m.tube([(.25, .15, .48), (.25, .07, .28), (.25, .0, .12)], [.06, .05, .062], HIDE, 'foot_l', seg=6, mirror=True)
m.spike('foot_l', (.25, .13, .46), (.25, .27, .52), .05, MOSS, seg=5, mirror=True)
m.tube([(.25, .02, .20), (.25, .01, .15)], [.075, .08], GOLD, 'foot_l', seg=7, metal=True)
for x in (.205, .295): m.tube([(x, -.055, .012), (x, -.05, .075), (x, -.02, .16)], [(.05, .11), (.045, .095), (.035, .05)], '#2c1d2b', 'foot_l', seg=6, mirror=True)

# ---- effect props
m.ball('orb', (0, -.12, 1.90), .21, '#6a2fd8', seg=9, rings=6, glow=2)
for r, q in ((.27, rx(20)), (.31, ry(60))):
    n = 10; pts = [Vector((0, -.12, 1.90)) + q.q @ Vector((r * cos(2 * pi * i / n), r * sin(2 * pi * i / n), 0)) for i in range(n + 1)]
    m.tube(pts, .018, FIRE if r < .3 else '#a565ff', 'orb', seg=3, glow=4)
for i in range(5):
    d = Vector((cos(i * 1.257), .5 * sin(i * 2.3), sin(i * 1.257))).normalized(); c = Vector((0, -.12, 1.90)); m.spike('orb', c + d * .15, c + d * .34, .05, '#5b2a96', seg=4, glow=1.5)
m.tube([(-.75, -.20, .50), (-.75, -.20, .62)], .035, BONE2, 'snack', seg=6); m.lathe('snack', (-.75, -.20, .60), [(.12, 0), (.115, .04), (.06, .10), (.01, .12)], '#d8452f', seg=8)
v, f = [], []                                                                    # swing trail: three crescents, leading edge at -Y, tail towards his right
for q, (r0, r1, z0) in enumerate(((1.10, 1.34, .16), (1.40, 1.72, 0), (1.76, 1.92, -.15))):
    n0 = len(v)
    for i in range(8):
        a = math.radians(-115 * i / 7); k = sin(pi * min(1, .12 + i / 7 * .88)) ; w = (r1 - r0) * .5 * k; c = (r0 + r1) / 2
        for rr, dz in ((c - w, 0), (c, .03), (c + w, 0), (c, -.03)): v.append((rr * sin(a), -rr * cos(a), 1.5 + z0 + dz + .16 * i / 7))
    for i in range(7):
        for j in range(4): a, b = n0 + i * 4 + j, n0 + i * 4 + (j + 1) % 4; f.append([a, b, b + 4, a + 4])
m.raw(v, f, 'trail', FIRE, glow=3)
n = 20; v = [(r * cos(2 * pi * i / n), r * sin(2 * pi * i / n), z) for r, z in ((.86, .02), (.95, .09), (1.0, .02)) for i in range(n)]
m.raw(v, [[r * n + i, (r + 1) * n + i, (r + 1) * n + (i + 1) % n, r * n + (i + 1) % n][::-1] for r in range(2) for i in range(n)], 'ring', FIRE, glow=4)
for i in range(12):
    a = i * pi / 6 + pi / 12; g = i // 3; r = TR + (.12, -.22, .12)[i % 3]; h = (1.25, 1.85, 1.35)[i % 3]; w = .5 * (1 if i % 2 else -1)
    P = lambda rr, z, s=0: (rr * cos(a + s * .25), rr * sin(a + s * .25), z)
    m.tube([P(r, -.05), P(r + .22, h * .30, w), P(r + .20, h * .62, w * 1.6), P(r - .10, h * .88, w), P(r - .42, h)], [.16, .13, .09, .06, .03], '#3a2350', f'tend{g}', seg=4, color2='#7a45a8')
    m.spike(f'tend{g}', P(r - .36, h * .98), P(r - .66, h * .92), .06, FIRE, seg=4, glow=4)
    if i % 3 != 1: m.spike(f'tend{g}', P(r + .20, h * .36, w), P(r + .48, h * .50, w), .045, BONE2, seg=4)
    if i % 2: m.ball(f'tend{g}', P(r, .02), (.32, .30, .13), '#4a3527', seg=6, rings=3, jitter=.03)

# ================= motion =================
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
IDLE_L, IDLE_R = (.92, -.42, 1.62), (-.90, -.26, 1.36)
PALMUP = rx(95) * rz(165)
Z = Vector((0, 0, 1))
def upright(q, k):
    """Local turn which brings a bone hanging in a frame of rotation q back to hang straight down (k: how much)."""
    s = (q @ Z).rotation_difference(Z); return Pose(Quaternion().slerp(q.inverted() @ s @ q, k))
def in_world(p, bone, at, turn=None, s=1.0):
    par = m.bones[bone][2]; d = m.deltas(p, par)[par]; h = m.bones[bone][0]
    p[bone] = Pose(d.to_quaternion().inverted() @ (turn.q if turn else Quaternion()), d.inverted() @ Vector(at) - h, (s,) * 3); return p

def drape(p, back=0.0, side=0.0, swing=0.0, follow=.85, floor=True):
    """Cloak: hangs straight, streams back by `back`, opens by `side`, and never goes through the floor."""
    q = m.deltas(p, 'chest')['chest'].to_quaternion(); up = upright(q, follow)
    low = clamp((2.0 - m.point(p, 'chest', (0, .32, 2.15)).z) / .9) if floor else 0
    def chain(names, tips, bend):
        def put(a):
            for i, b in enumerate(names): p[b] = bend(a, i)
            d = m.deltas(p, names[-1]); return min((d[b] @ x).z for b, x in tips)
        if not floor or put(0) >= .02: put(0); return
        lo, hi = 0.0, 110.0
        for _ in range(9):
            mid = (lo + hi) / 2; lo, hi = (lo, mid) if put(mid) >= .02 else (mid, hi)
        put(hi)
    chain(['capeb1', 'capeb2', 'capeb3'], [('capeb3', x) for x in HEM[4:11]] + [('capeb3', Vector((0, .72, .70))), ('capeb2', Vector((0, .5, 1.4)))],
          lambda a, i: (up * rx(-back * .5 - a * lerp(.30, .06, low)) * ry(swing * .5)) if i == 0 else rx(-back * .3 - a * (lerp(.62, .80, low) if i == 1 else lerp(.62, .10, low))) * ry(swing * .6))
    for s, k in (('l', 1), ('r', -1)):
        chain([f'cape{s}1', f'cape{s}2'], [(f'cape{s}2', x) for x in HEM if x.x * k > .5] + [(f'cape{s}2', Vector((k * .8, .3, 1.15)))],
              lambda a, i: (up * ry(-k * (side * .6 + a * lerp(.30, .14, low)) + swing * .6) * rx(-back * .5 - a * lerp(.25, .20, low))) if i == 0 else ry(-k * (side * .5 + a * lerp(.5, .16, low)) + swing * .6) * rx(-back * .4 - a * lerp(.45, .75, low)))

def dress(p, t=0, L=IDLE_L, R=IDLE_R, hl=None, hr=None, wl=PALMUP, wr=None, fl=18, fr=8, el=(1, .9, -.2), er=(-1, .9, -.2), Lw=None, Rw=None, legs='plant',
          turn=60, bob=1, crown=None, **cloak):
    """Adds legs, cloak, arms and hanging things to a body pose. L, R: wrists in the chest's rest frame; Lw, Rw: in the world.
    hl, hr: hand turned against the forearm; wl, wr: turned with the chest (or in the world, with Lw, Rw). fl, fr: how far the fingers close."""
    if legs == 'plant': m.plant(p, LEGS)
    drape(p, **cloak); D = m.deltas(p, 'chest')['chest']
    for s, tgt, w, bend, h, wh, fc in (('l', L, Lw, el, hl, wl, fl), ('r', R, Rw, er, hr, wr, fr)):
        m.reach(p, 'arm_' + s, 'fore_' + s, w or (D @ Vector(tgt)), D.to_3x3() @ Vector(bend))
        if h is None and wh is not None:
            q = m.deltas(p, 'fore_' + s)['fore_' + s].to_quaternion(); p['hand_' + s] = Pose(q.inverted() @ (wh.q if w else D.to_quaternion() @ wh.q))
        elif h is not None: p['hand_' + s] = h
        p['fing_' + s] = rx(-fc)
    hd = m.deltas(p, 'jaw')
    p['beard'] = upright(hd['jaw'].to_quaternion(), .75) * rx(4 * wave(t, .2)); p['charm'] = upright(hd['head'].to_quaternion(), .9) * rx(9 * wave(t, .1)) * ry(8 * wave(t, .35))
    hq = m.deltas(p, 'hips')['hips'].to_quaternion()
    hz = m.point(p, 'hips', (0, .02, 1.36)).z if cloak.get('floor', True) else 2.0; lo = clamp((.76 - hz) / .3); tilt = math.degrees(math.acos(clamp((hz - .10) / .98)))   # near the floor these lie down
    p.setdefault('tab1', upright(hq, 1) * rx(3 * wave(t, .15) + tilt)); p.setdefault('tab2', rx(5 * wave(t, .0) + 16 * lo)); p.setdefault('keys', upright(hq, .8) * ry(5 * wave(t, .3) - 82 * lo))
    p.setdefault('core', size(1 + .07 * bob * wave(t, 0, 2)))
    if crown: crown(p)
    else: p.setdefault('crown', rz(turn * t) * move(0, 0, .035 * bob * wave(t, .7)))
    return p
def mix(a, b, k): return tuple(lerp(x, y, k) for x, y in zip(a, b))
def turnto(a, b, k): return Pose(a.q.slerp(b.q, k))

def idle(t):
    b = wave(t)
    p = {'hips': move(.02 * wave(t, .25), 0, -.045 + .02 * b), 'spine': rx(1.5 * b), 'chest': rx(4 + 2 * wave(t, -.06)) * rz(3 * wave(t, .2)), 'neck': rx(-2 * b),
         'head': rx(3 - 2 * wave(t, -.1)) * rz(11 * wave(t, .12)), 'jaw': rx(-3 + 3 * wave(t, .3))}
    return dress(p, t, L=(.92, -.42 + .02 * b, 1.62 + .03 * wave(t, -.1)), R=(-.90, -.28, 1.38 - .03 * b), fl=20 + 9 * wave(t, .3), fr=10 + 12 * wave(t, .55), swing=2 * wave(t, .3), back=2 * b)

def gait(t, run):
    w, s = wave(t, .25), wave(t, .30)
    lean, stride, lift, duty = (24, 1.26, .34, .46) if run else (5, .92, .20, .60)
    p = {'hips': move(.045 * wave(t, .52), 0, (-.17 if run else -.09) + (.06 if run else .035) * wave(t, .08 if run else .10, 2)) * rx(-lean * .4) * rz(7 * w) * ry(3 * wave(t, .5)),
         'spine': rx(-lean * .3) * rz(-4 * w), 'chest': rx(-lean * .4) * rz(-9 * s) * ry(-2.5 * wave(t, .45)), 'neck': rx(lean * .35), 'head': rx(lean * .45 + 2) * rz(5 * w) * rx(2 * wave(t, .3, 2)), 'jaw': rx(-14 if run else -3)}
    m.step(p, t, LEGS, stride, lift, duty)
    if run: return dress(p, t, legs=None, L=(1.02, .22 - .22 * s, 1.62), R=(-1.08, -.10 + .26 * s, 1.60 + .08 * s), wl=None, hl=rx(18), hr=rx(20), fl=-8, fr=-10 + 12 * s, back=46 + 7 * wave(t, .2, 2), side=12, swing=5 * wave(t, .1), turn=120)
    return dress(p, t, legs=None, L=(.90, -.40 - .10 * s, 1.60 + .02 * w), R=(-.86, -.12 + .30 * s, 1.30 + .05 * abs(s)), fl=22, fr=14 + 10 * s, back=13 + 4 * wave(t, .2, 2), swing=6 * wave(t, .12))

def sweep(t):
    y = track(t, (0, 0), (.34, -1), (.42, -.95), (.53, 1), (.66, 1.08), (1, 0)); hy = track(t, (0, 0), (.30, -1), (.38, -.9), (.49, 1), (.66, 1), (1, 0))
    c = bump(t, 0, .35, .6) * .6 + bump(t, .36, .53, 1)
    p = {'hips': move(0, track(t, (0, 0), (.34, .12), (.52, -.30), (.68, -.28), (1, 0)), -.045 - .16 * c) * rz(16 * hy) * rx(-6 * bump(t, .36, .53, .95)), 'spine': rz(16 * y),
         'chest': rz(24 * y) * rx(track(t, (0, 4), (.34, 10), (.53, -14), (.68, -12), (1, 4))) * ry(track(t, (0, 0), (.34, -8), (.53, 9), (1, 0))),
         'head': rz(-36 * y) * rx(3), 'jaw': rx(-28 * bump(t, .30, .50, .85) - 3)}
    R = track(t, (0, IDLE_R), (.32, (-1.22, .36, 2.38)), (.41, (-1.24, .38, 2.42)), (.47, (-1.02, -.70, 2.02)), (.53, (-.10, -1.06, 1.66)), (.60, (.42, -.70, 1.50)), (.68, (.46, -.62, 1.46)), (1, IDLE_R))
    L = track(t, (0, IDLE_L), (.34, (.70, -.62, 1.85)), (.53, (1.10, .40, 1.72)), (.68, (1.08, .38, 1.66)), (1, IDLE_L))
    p = dress(p, t, L=L, R=R, wl=turnto(PALMUP, rx(40), bump(t, .05, .4, .95)), hr=rx(track(t, (0, 0), (.36, 38), (.53, -12), (.68, -25), (1, 0))) * ry(track(t, (0, 0), (.36, 40), (.60, 40), (1, 0))),
              fr=track(t, (0, 10), (.36, -28), (.47, -18), (.58, 48), (.7, 45), (1, 10)), fl=20, back=18 * bump(t, .4, .56, .95), swing=track(t, (0, 0), (.38, 9), (.56, -20), (.74, 9), (1, 0)))
    if .41 < t < .70:
        q = m.point(p, 'fing_r', (-.75, -.14, .62)); h = m.point(p, 'chest', (0, .08, 1.62)); a = math.degrees(math.atan2(q.x - h.x, h.y - q.y))
        p['trail'] = move(h.x, h.y, max(q.z, 1.0) - 1.5) * rz(a) * size(max(.001, ramp(t, .41, .48) * (1 - ramp(t, .56, .70))) * 1.0)
    return p

def orb(t):
    """Both hands draw the night out of his ribs, the left lifts it high, and he hurls it."""
    g = ramp(t, .02, .20) * (1 - ramp(t, .76, 1)); up = track(t, (0, 0), (.30, 0), (.48, 1), (.55, 1.08), (.63, 0), (1, 0)); push = track(t, (0, 0), (.55, 0), (.65, 1.08), (.74, 1), (.98, 0), (1, 0)); u, th = clamp(up), clamp(push)
    p = {'hips': move(.03 * up, .12 * up - .26 * push, -.045 + .05 * up - .13 * push) * rx(3 * up - 5 * push) * rz(9 * up - 12 * push), 'spine': rx(5 * up - 7 * push) * rz(8 * up - 10 * push),
         'chest': rx(4 - 6 * g * (1 - u) * (1 - th) + 8 * up - 12 * push) * rz(14 * up - 20 * push) * ry(-7 * up + 5 * push), 'neck': rx(-6 * g * (1 - u) + 3 * push), 'head': rx(3 - 12 * g * (1 - u) * (1 - th) + 7 * push) * rz(-22 * up + 34 * push), 'jaw': rx(-3 - 24 * push - 8 * up)}
    ribs, high, out = Vector((0, -.60, 2.02)), Vector((.98, -.05, 3.24)), Vector((.42, -1.42, 2.22)); c = ribs.lerp(high, up).lerp(out, th)
    f = 2 * pi * ramp(t, .06, .36); hold = lambda s: tuple(ribs + Vector((s * .36 * cos(f), .08, .28 * sin(f) * s - .02)))
    p = dress(p, t, L=mix(mix(mix(IDLE_L, hold(1), g), (.94, -.02, 2.68), u), (.46, -1.02, 2.06), th), R=mix(mix(mix(IDLE_R, hold(-1), g), (-.62, -.98, 1.86), u), (-1.18, .30, 1.70), th),
              wl=turnto(turnto(turnto(PALMUP, rx(100) * rz(-75), g), rx(165) * rx(-70), u), rx(140), th), wr=turnto(turnto(turnto(rx(24), rx(100) * rz(75), g), rx(95), u), rx(10), th),
              fl=20 + 10 * g - 25 * u - 40 * th, fr=10 + 10 * g - 20 * th, back=26 * th - 6 * up, side=14 * th + 8 * u, swing=8 * up - 9 * push)
    if .04 < t < .66:
        e = ramp(t, .05, .24); o = Vector((0, 0, 1.86)).lerp(c, e); p['orb'] = Pose(loc=o - Vector((0, -.12, 1.90))) * rz(540 * t) * rx(200 * t) * size(max(.001, (lerp(.25, 1.0, e) + .5 * ramp(t, .28, .52)) * ramp(t, .04, .12)))
    p['core'] = size(lerp(1, .5, bump(t, .06, .30, .9)) + .8 * bump(t, 0, .06, .14)); return p

def tendrils(t):
    up = track(t, (0, 0), (.24, 1), (.40, 1.06), (.49, 0), (1, 0)); d = track(t, (0, 0), (.42, 0), (.495, 1.06), (.53, 1), (.78, 1), (1, 0)); sh = wave(t, 0, 24) * bump(t, .22, .40, .44)
    p = {'hips': move(0, .05 * up - .06 * d, -.045 + .05 * up - .50 * d) * rx(4 * up - 14 * d), 'spine': rx(6 * up - 20 * d), 'chest': rx(4 + 13 * up - 26 * d + sh) * rz(1.5 * sh),
         'neck': rx(6 * up + 16 * d), 'head': rx(3 + 14 * up + 26 * d) * rz(8 * wave(t, 0, 3) * bump(t, .52, .66, .82)), 'jaw': rx(-3 - 30 * bump(t, .1, .32, .46) - 24 * bump(t, .44, .55, .85))}
    m.plant(p, LEGS); D = m.deltas(p, 'chest')['chest']
    def hnd(s, home):
        a = Vector(mix(home, (s * 1.12, -.18, 2.92), up)); w = D @ a; return tuple(w.lerp(Vector((s * .62, -1.12, .40 if s > 0 else .56)), clamp(d)))
    tw = 0
    p = dress(p, t, Lw=hnd(1, IDLE_L), Rw=hnd(-1, IDLE_R), wl=turnto(turnto(PALMUP, rx(170), clamp(up)), rx(120), clamp(d)), wr=turnto(turnto(rx(24), rx(170), clamp(up)), rx(120), clamp(d)),
              fl=20 - 34 * clamp(up) - 10 * clamp(d), fr=10 - 30 * clamp(up) - 10 * clamp(d), side=26 * clamp(up) + 30 * bump(t, .44, .54, .8), back=22 * bump(t, .43, .52, .75))
    p['crown'] = rz(track(t, (0, 0), (.40, 420), (.5, 720), (.8, 1020), (1, 1080))) * move(0, 0, .34 * up + .10 * bump(t, .5, .6, .8)) * size(1 + .35 * clamp(up))
    p['core'] = size(1 + .8 * clamp(up) + .5 * bump(t, .46, .52, .8))
    if .485 < t < .66: p['ring'] = size(track(t, (.485, .3), (.66, 3.2)))
    for i in range(4):
        a = .485 + .022 * i; k = track(t, (a, 0), (a + .055, 1.16), (a + .10, 1.0), (.80 + .01 * i, 1.0), (.92 + .01 * i, 0))
        if k > .002: p[f'tend{i}'] = size(k) * rz(12 * wave(t, .25 * i, 5) * clamp(k)) * rx(5 * wave(t, .3 * i, 4) * clamp(k))
    return p

def hit(t):
    k = track(t, (0, 0), (.22, 1), (.40, .85), (.72, -.12), (1, 0)); a = clamp(k)
    p = {'hips': move(.03 * k, .14 * k, -.045 - .07 * a) * rx(5 * k), 'spine': rx(9 * k), 'chest': rx(4 + 15 * k) * rz(-16 * k), 'neck': rx(10 * k), 'head': rx(3 + 14 * k) * rz(-22 * k) * ry(12 * k), 'jaw': rx(-3 - 26 * a)}
    p['crown'] = rz(60 * t) * move(track(t, (0, 0), (.3, .22), (1, 0)), track(t, (0, 0), (.3, -.16), (1, 0)), track(t, (0, 0), (.3, .10), (.6, -.08), (1, 0))) * ry(-34 * bump(t, .02, .32, 1)); p['core'] = size(1 - .4 * a)
    return dress(p, t, L=mix(IDLE_L, (.22, -.52, 1.88), a), R=mix(IDLE_R, (-1.25, -.35, 1.75), a), wl=turnto(PALMUP, rx(100) * rz(-80), a), fl=20 + 15 * a, fr=10 - 28 * a, back=-14 * k, swing=8 * k)

def fold(p, k, hocks, turns, bends):
    """Legs from standing (k 0) to a pose on the floor (k 1)."""
    for g, h, q, b in zip(LEGS, hocks, turns, bends):
        home = m.bones[g['l']][1]; m.reach(p, g['u'], g['l'], home.lerp(Vector(h), k) + Vector((0, 0, .20 * sin(pi * k))), Vector((0, -1, 0)).lerp(Vector(b), k), last=g['f'], last_pose=turnto(Pose(), q, k))
def death(t):
    st = bump(t, 0, .12, .34); kn = track(t, (0, 0), (.14, 0), (.36, 1.04), (.41, .98), (.45, 1), (1, 1)); fa = track(t, (0, 0), (.50, 0), (.68, 1.03), (.74, .96), (.80, 1), (1, 1)); re = bump(t, .28, .46, .64)
    p = {'hips': move(0, .20 * st + .06 * kn + .06 * fa, -.045 - .71 * kn - .06 * fa) * rx(4 * st - 22 * fa), 'spine': rx(9 * st - 7 * kn - 26 * fa), 'chest': rx(4 + 12 * st - 8 * kn + 6 * re - 27 * fa) * ry(9 * fa),
         'neck': rx(9 * st - 6 * kn + 10 * re - 4 * fa), 'head': rx(3 + 10 * st - 12 * kn + 26 * re + 40 * fa) * rz(20 * fa) * ry(-10 * fa), 'jaw': rx(-3 - 26 * st - 14 * re - 14 * fa)}
    fold(p, clamp(kn), [(.30, .60, .15), (-.30, .66, .15)], [rx(-108), rx(-108)], [(.25, -1, -.9), (-.25, -1, -.9)])
    D = m.deltas(p, 'chest')['chest']
    def hnd(home, mid, end): return tuple((D @ Vector(mix(home, mid, clamp(max(st, kn))))).lerp(Vector(end), clamp(fa)))
    L = mix((.62, -.62, 1.55), (.50, -.70, 2.55), re)
    p = dress(p, t, legs=None, Lw=hnd(IDLE_L, L, (1.05, -.86, .20)), Rw=hnd(IDLE_R, (-.30, -.52, 1.78), (-.72, -1.32, .31)), wl=turnto(PALMUP, rx(88) * rz(30), clamp(kn)), wr=turnto(turnto(rx(24), rx(90) * rz(70), clamp(kn)), rx(86), clamp(fa)),
              fl=20 - 10 * clamp(fa), fr=14, bob=0, follow=lerp(.85, .55, clamp(fa)), back=10 * st)
    p['core'] = size(1 + 1.0 * bump(t, 0, .08, .2) - .45 * ramp(t, .1, .3) + .16 * wave(t, 0, 14) * (1 - ramp(t, .4, .6)) - .47 * ramp(t, .52, .85)); p['eyes'] = size(1, 1, 1 - .5 * ramp(t, .2, .4)) * size(1 - .97 * ramp(t, .74, .88))
    hov = m.point({k: v for k, v in p.items() if k != 'crown'}, 'head', (0, -.14, 3.30)); f = ramp(t, .20, .30)      # the crown falls, bounces, and spins out like a coin
    z = track(t, (.24, hov.z), (.46, .12), (.54, .62), (.63, .16), (.68, .28), (.74, .13), (1, .125)) if t > .24 else hov.z; k = ramp(t, .26, .74); tip = 40 * bump(t, .28, .5, .72) + 16 * wave(t, 0, 9) * bump(t, .60, .72, .95)
    to = Vector((1.15, -1.62, 0)); in_world(p, 'crown', (lerp(hov.x, to.x, k), lerp(hov.y, to.y, k), z), rz(400 * k) * rx(tip) if t > .24 else rz(0)); return p

def sit(p, spread=1.0): fold(p, 1, [(-.10, -.56, .20), (.14, -.74, .17)], [rz(-62) * rx(60), rz(62) * rx(60)], [(1, -.35, .35), (-1, -.35, .35)])
def sleep(t):
    b = wave(t)
    p = {'hips': move(0, .10, -1.10) * rx(4), 'spine': rx(-8 + 1.5 * b), 'chest': rx(-13 + 2 * b) * ry(3) * size(1 + .012 * b), 'neck': rx(-12 - 1.5 * b), 'head': rx(-20 - 3 * b) * rz(8) * ry(-9), 'jaw': rx(-4 - 5 * (.5 + .5 * b)),
         'eyes': size(1, 1, .14), 'core': size(.62 + .10 * b), 'crown': move(.40, -.02, -.02) * ry(-24 + 3 * wave(t, .2)) * rx(8), 'tab2': rx(12)}
    sit(p); return dress(p, t, legs=None, Lw=(.46, -.52, .50 + .02 * b), Rw=(-.55, -.62, .56 + .02 * b), wl=rx(80) * rz(35), wr=rx(74) * rz(-30), fl=25, fr=22, side=14)

def eat(t):
    """There is no stomach: he posts mushrooms straight into the hollow."""
    a = track(t, (0, 0), (.12, 0), (.40, 1), (.55, 1), (.85, 0), (1, 0)); ch = bump(t, .50, .62, .95); c = wave(t, 0, 6) * ch
    p = {'hips': move(0, 0, -.06 - .05 * (1 - a)), 'spine': rx(-4), 'chest': rx(-8 + 7 * a + 4 * ch) * rz(-10 + 22 * a), 'neck': rx(-8), 'head': rx(-12 - 10 * a + 14 * ch) * rz(8 - 14 * a), 'jaw': rx(-12 * ch + 9 * c - 4)}
    R = mix((-.72, -.92, 1.35), (-.30, -.86, 2.06), a)
    p = dress(p, t, L=(.86, -.30, 1.62), R=R, wr=turnto(rx(66), rx(82) * rz(60), a), fr=track(t, (0, 34), (.46, 34), (.54, -12), (.85, -10), (1, 34)), fl=20 + 14 * wave(t, 0, 2))
    if t < .62 or t > .93:
        s = ramp(t, .93, .99) if t > .5 else 1.0; at = m.point(p, 'fing_r', (-.75, -.22, .60)); k = ramp(t, .46, .60) if t < .7 else 0.0
        at = at.lerp(m.point(p, 'core', (0, -.02, 1.84)), k); at.z += .12 * sin(pi * k); in_world(p, 'snack', at, rx(160 * k), max(.001, s * (1.5 - (1.1 * ramp(t, .55, .62) if t < .7 else 0))))
    p['core'] = size(1 + .75 * bump(t, .56, .64, .95) + .06 * c); return p

def work(t):
    """A rite: he turns the dungeon's night into a ball above his hands."""
    a = 2 * pi * t; b = wave(t)
    p = {'hips': move(.03 * b, 0, -.10 + .03 * wave(t, .25)), 'spine': rx(3 + 2 * b), 'chest': rx(2 + 3 * wave(t, .9)) * rz(9 * b), 'neck': rx(4), 'head': rx(4 + 4 * wave(t, .1)) * rz(-7 * b), 'jaw': rx(-9 + 8 * wave(t, 0, 3))}
    p = dress(p, t, L=(.58 + .10 * cos(a), -.66 + .10 * sin(a), 1.86 + .20 * sin(a)), R=(-.58 + .10 * cos(a), -.66 - .10 * sin(a), 1.86 - .20 * sin(a)), wl=rx(105) * rz(150), wr=rx(105) * rz(-150), fl=22 + 14 * b, fr=22 - 14 * b, side=8, swing=5 * wave(t, .8), turn=180)
    p['orb'] = move(.10 * sin(a), -.72 + .05 * cos(a), .52 + .06 * wave(t, .3)) * rz(360 * t) * rx(12) * size(1.05 + .16 * wave(t, 0, 2)); p['core'] = size(1.05 + .25 * wave(t, 0, 2)); return p

def carried(t):
    s, k = wave(t), wave(t, 0, 2)
    p = {'root': move(0, 0, .62) * ry(6 * s) * rz(5 * wave(t, .2)), 'hips': rx(10 + 4 * k), 'spine': rx(-7), 'chest': rx(-8 + 3 * k), 'neck': rx(-6), 'head': rx(4 + 5 * k) * rz(24 * s), 'jaw': rx(-14 - 12 * wave(t, 0, 3)),
         'leg_l': rx(8 + 34 * k), 'leg_r': rx(8 - 34 * k), 'shin_l': rx(-12 - 26 * wave(t, .2, 2)), 'shin_r': rx(-12 + 26 * wave(t, .2, 2)), 'foot_l': rx(-22 + 14 * k), 'foot_r': rx(-22 - 14 * k), 'tab1': rx(12 * k), 'tab2': rx(-14 * k)}
    p['crown'] = rz(60 * t) * move(-.05 * s, 0, .05 - .10 * wave(t, .3, 2)) * ry(12 * s)
    return dress(p, t, legs=None, floor=False, L=(1.12, -.30 - .28 * k, 1.90 + .32 * wave(t, .15, 2)), R=(-.80, -.62, 2.42 + .22 * wave(t, 0, 3)), wl=None, hl=rx(20 * k), hr=rx(12 * wave(t, .1, 3)), fl=-6, fr=68, side=16, back=4 + 7 * k, swing=-8 * s)

def cheer(t):
    """Dignity takes a night off: a hoof dance with the crown spinning on one claw."""
    w = wave(t); j = abs(wave(t, .25)); p = {'hips': move(.10 * w, 0, -.13 + .10 * j) * ry(9 * w) * rz(9 * w), 'spine': ry(-9 * w), 'chest': ry(-8 * w) * rx(3) * rz(-8 * w), 'neck': ry(6 * w), 'head': ry(12 * w) * rx(3 + 5 * wave(t, 0, 2)), 'jaw': rx(-22 - 8 * wave(t, 0, 2))}
    legs = [dict(g, phase=ph) for g, ph in zip(LEGS, (.55, .05))]; m.step(p, t, legs, .02, .50, .55)
    def spin(p): tip = m.point(p, 'fing_r', (-.75, -.12, .44)); in_world(p, 'crown', tip + Vector((0, 0, .06)), rx(12 * wave(t, 0, 2)) * ry(10 * wave(t, .25, 2)) * rz(360 * t), 1.05)
    return dress(p, t, legs=None, L=(.60, -.06, 1.50), R=(-.82, -.42, 2.80 + .06 * wave(t, 0, 2)), wl=rx(20) * rz(-70), wr=rx(168), fl=40, fr=12, el=(1, .4, 0), er=(-1, .1, -.3), crown=spin, swing=-16 * wave(t, .9), side=8)

def spawn(t):
    z = track(t, (0, -3.55), (.14, -3.55), (.52, .07), (.60, 0), (1, 0)); o = bump(t, .44, .66, 1); cur = 1 - ramp(t, .34, .58)
    p = {'root': move(0, 0, z), 'hips': move(0, 0, -.045 - .06 * bump(t, .5, .6, .75)), 'spine': rx(-6 * cur + 5 * o), 'chest': rx(4 - 14 * cur + 11 * o), 'neck': rx(-10 * cur + 5 * o), 'head': rx(3 - 18 * cur + 12 * o) * rz(14 * wave(t, 0, 1) * ramp(t, .7, .8) * (1 - ramp(t, .9, 1))), 'jaw': rx(-3 - 30 * o),
         'eyes': size(max(.02, ramp(t, .44, .52)))}
    p.update({k: v for k, v in m.plant({'hips': p['hips']}, LEGS).items() if k != 'hips'})
    # arms are crossed over the hollow, then thrown wide
    p = dress(p, t, legs=None, floor=False, L=mix(mix(IDLE_L, (-.02, -.50, 1.98), cur), (1.22, -.40, 2.15), o), R=mix(mix(IDLE_R, (.05, -.58, 1.80), cur), (-1.24, -.40, 2.10), o), wl=turnto(turnto(PALMUP, rx(120) * rz(-60), cur), rx(110) * rz(170), o),
              wr=turnto(turnto(rx(24), rx(120) * rz(60), cur), rx(110) * rz(-170), o), fl=20 - 20 * o, fr=10 - 26 * o, side=30 * o, back=12 * o)
    home = m.point({k: v for k, v in p.items() if k != 'crown'}, 'head', (0, -.14, 3.30)); k = ramp(t, .44, .60)            # the crown comes first and waits in the air
    first = Vector((0, -.14, track(t, (0, -.45), (.16, 1.0), (.40, 3.45), (1, 3.45)))); in_world(p, 'crown', first.lerp(home, k) if first.z > home.z or k > 0 else first, rz(540 * smooth(t)))
    p['core'] = size(lerp(.5, 1, 1 - cur) + .9 * o)
    for i in range(4):
        a = .10 + .03 * i; g = track(t, (a, 0), (a + .12, .85), (.56, .80), (.74 + .02 * i, 0))
        if g > .002: p[f'tend{i}'] = move(-.55 * cos(pi / 4 + i * pi / 2), -.55 * sin(pi / 4 + i * pi / 2), 0) * size(g) * rz(16 * wave(t, .25 * i, 3))
    if .48 < t < .66: p['ring'] = size(track(t, (.48, .3), (.66, 2.3)))
    return p

m.clip('idle', 4.0, idle)
m.clip('walk', 1.3, lambda t: gait(t, False), speed=.92 / (.60 * 1.3))
m.clip('run', .80, lambda t: gait(t, True), speed=1.26 / (.46 * .80))
m.clip('attack_a', 1.5, sweep); m.clip('attack_b', 1.9, orb); m.clip('special', 3.2, tendrils)
m.clip('hit', .55, hit); m.clip('death', 3.0, death); m.clip('sleep', 5.0, sleep); m.clip('eat', 2.6, eat)
m.clip('work', 2.8, work); m.clip('carried', 1.4, carried); m.clip('cheer', 1.2, cheer); m.clip('spawn', 3.2, spawn)
m.attack('attack_a', 'Root claw', 'melee', .76, 2.6, FIRE, radius=1.9, effect='push', about='One wide sweep; everybody in front of him is thrown aside.')
m.attack('attack_b', 'Void orb', 'projectile', 1.24, 11, '#7d3fd0', damage='shadow', radius=1.4, effect='drain', bone='orb', at=(0, -.12, 1.90), about='Pulled out of his own ribs; what it takes comes back to him.')
m.attack('special', 'Crown of tendrils', 'area', [1.6, 2.0], 0, '#7a45a8', damage='shadow', radius=3.2, effect='root', about='Roots break out in a ring around him and hold all who stand there.')
if '--tally' in sys.argv:
    for k, n in sorted(TALLY.items(), key=lambda x: -x[1])[:40]: print('FORGE tally', k, n)
if '--floor' in sys.argv:                          # what goes below the floor, per clip and bone
    for c, (secs, fn) in m.clips.items():
        worst = {}
        for k in range(13):
            d = m.deltas(fn(k / 12))
            for v, w in zip(m.v, m.w):
                b = max(w, key=w.get)
                if b in m.hidden: continue
                z = sum((d[x] @ v).z * q for x, q in w.items()); worst[b] = min(worst.get(b, (9, 0)), (z, k))
        print('FORGE floor', c, {b: (round(z, 2), k) for b, (z, k) in sorted(worst.items(), key=lambda x: x[1]) if z < -.03})
m.done()
