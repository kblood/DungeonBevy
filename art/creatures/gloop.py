"""Gloop: a jelly that eats leftovers. A dead knight's helmet, skull, sword and boot still drift in it; two eyes on top.

How it moves: nearly all bones hang on the root and are placed by one warp function (squash, lean, twist, travelling
wave) computed for each bone's rest point, with a time lag that grows with height. So waves run through the body and
all sizes stay uniform."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

DEEP, MID, LIGHT, CORE = '#123f52', '#1c8f83', '#63dba6', '#c0f09c'
BONE, TINT, RUST, RUST2, STEEL = '#f3ead0', '#6fbf8c', '#6e3a22', '#c8743a', '#8d929c'
PLUME, LEATHER, DARK, ACID = '#8a3fa0', '#6b3f26', '#142a1a', '#d6ff2a'
m = Model('gloop', 'Gloop', height=1.1, side='dungeon', about='Eats leftovers, corpses and rubbish; splits in two when it is hit hard.')
H = .86
V = Vector

# ---- the shape of the body: radius for angle (degrees from the front, + is its left) and height
PROF = [(0, .50), (.04, .565), (.10, .575), (.18, .53), (.27, .475), (.37, .445), (.47, .425), (.57, .385), (.66, .335), (.74, .27), (.80, .19), (.84, .10), (.86, .0)]
LUMPS = [(-140, .50, .085), (62, .57, .06), (178, .30, .09), (-75, .32, .05), (118, .40, .05)]     # bulges under the skin
LOBES = [20 + 60 * i for i in range(6)]
def rad(a, z):
    for (z0, r0), (z1, r1) in zip(PROF, PROF[1:]):
        if z <= z1: r = lerp(r0, r1, clamp((z - z0) / (z1 - z0))); break
    else: r = 0
    q = math.radians(a)
    for a1, z1, amp in LUMPS: r += amp * math.exp(-(((a - a1 + 180) % 360 - 180) / 26) ** 2 - ((z - z1) / .13) ** 2)
    return r * (1 + .085 * cos(6 * (q - math.radians(20))) * clamp(1 - z / .24) + .05 * sin(2 * q + 6 * z) * clamp(z / .3) + .03 * cos(3 * q - 9 * z))
def surf(a, z, out=0.0):
    r = rad(a, z) + out; q = math.radians(a); return V((r * sin(q), -r * cos(q), z))

# ---- bones: flat under the root, placed by the warp
m.bone('root', (0, 0, 0), (0, 0, .1))
LEV = [('base', 0), ('belly', .21), ('mid', .43), ('chest', .65), ('top', H)]
REST = {}
def free(n, p, parent='root', hidden=False): p = V(p); REST[n] = p; return m.bone(n, p, p + V((0, 0, .08)), parent, hidden)
for n, z in LEV: free(n, (0, 0, z))
for i, a in enumerate(LOBES): free(f'lobe{i}', V((.46 * sin(math.radians(a)), -.46 * cos(math.radians(a)), 0)))
EYE = {'l': (V((.165, -.17, .955)), .135), 'r': (V((-.125, -.13, .915)), .105)}
for s, (p, r) in EYE.items():
    free('stalk_' + s, (p.x * .8, p.y * .75, p.z - .13)); free('eye_' + s, p); m.bone('lid_' + s, p, p + V((0, 0, .08)), 'eye_' + s)
ARM = {'r': [V(p) for p in ((-.32, -.02, .46), (-.41, -.05, .45), (-.49, -.09, .40), (-.55, -.13, .33), (-.58, -.16, .25))],
       'l': [V(p) for p in ((.32, -.05, .38), (.42, -.09, .37), (.50, -.13, .32), (.55, -.16, .25))]}
for s, pts in ARM.items():
    for i, p in enumerate(pts): free(f'arm{i}_{s}', p)
MOUTH = surf(0, .47); free('mouth', MOUTH)
JUNK = {'skull': (-42, .23, .07), 'helmet': (-105, .67, .09), 'sword': (150, .62, .07), 'boot': (118, .19, .06), 'femur': (42, .23, .05)}   # angle, height, lowest z
for n, (a, z, _) in JUNK.items(): free(n, surf(a, z))
BUB = [(14, .4), (75, .1), (-160, .75), (-25, .62)]
for i, (a, _) in enumerate(BUB): free(f'bub{i}', surf(a, .4))
for n, p in (('acid', (0, -.62, .50)), ('snore', (.05, -.47, .47)), ('snack', ARM['l'][-1]), ('splash', (0, 0, .05)), ('trail', (0, 0, .4)), ('ring', (0, 0, .03)), ('puddle', (0, 0, .0))):
    free(n, p, hidden=True)

# ---- helpers for the mesh
def paint(n0, fn):
    for i in range(n0, len(m.v)): m.c[i] = tuple(clamp(x) for x in fn(m.v[i], m.c[i]))
def mix(a, b, k): return tuple(lerp(x, y, clamp(k)) for x, y in zip(a, b))
def lw(z):
    z = clamp(z, 0, H)
    for (n0, z0), (n1, z1) in zip(LEV, LEV[1:]):
        if z <= z1: k = (z - z0) / (z1 - z0); return {n0: 1 - k, n1: k} if 0 < k < 1 else {n0 if k <= 0 else n1: 1.0}
def soft(path, radii, color, ws, seg=7, **kw):
    """Tube with given weights for every ring."""
    n0 = len(m.v); m.tube(path, radii, color, 'root', seg=seg, **kw)
    for i in range(n0, len(m.v)): m.w[i] = ws[min(max((i - n0 - 1) // seg, 0), len(path) - 1)] if i > n0 else ws[0]
    m.w[-1] = ws[-1]
class Fr:
    """A place on the skin: front is outwards. p() gives points, q the turn."""
    def __init__(s, a, z, tilt=None, out=0.0): s.o = surf(a, z, out); s.r = rz(a) * tilt if tilt else rz(a)
    def p(s, x, y, z): return s.o + s.r.q @ V((x, y, z))
def rot(f, r): return f.r * r

# ---- jelly
cD, cM, cL, cC = rgb(DEEP), rgb(MID), rgb(LIGHT), rgb(CORE)
def jelly(v, c=None):
    r = math.hypot(v.x, v.y); d = (v - V((.02, -.44, .40))).length; back = (v - V((-.1, .42, .36))).length
    k = mix(cD, cM, .15 + v.z * 1.5); k = mix(k, cC, smooth(1.15 - d / .30) * .9); k = mix(k, cL, smooth(1.0 - back / .30) * .55)
    k = mix(k, cL, smooth((v.z - .60) / .24) * .7); k = mix(k, cL, smooth((.075 - v.z) / .06) * .9)
    return mix(k, cL, .22 * noise.noise(v * 7))
SEG = 22; vs, ws = [V((0, 0, 0))], [{'base': 1.0}]
for z, _ in PROF[:-1]:
    for j in range(SEG):
        a = 360 * j / SEG; vs.append(surf(a, z)); k = clamp(1 - z / .22) * .85; w = {b: x * (1 - k) for b, x in lw(z).items()}
        if k > 0:
            u = ((a - LOBES[0]) / 60) % 6; i = int(u); f = u - i
            for b, x in ((i, 1 - f), ((i + 1) % 6, f)): w[f'lobe{b}'] = w.get(f'lobe{b}', 0) + x * k
        ws.append(w)
vs.append(V((0, 0, H))); ws.append({'top': 1.0})
n0 = len(m.v); m.raw(vs, sys.modules['forge']._skin(len(PROF) - 1, SEG), ws, MID); paint(n0, jelly)
for i, a in enumerate(LOBES):                                                        # toes of the skirt, thin and bright at the edge
    n0 = len(m.v); q = math.radians(a + 6); r = .53 + .02 * (i % 3); s = .155 + .02 * ((i * 2) % 3)
    m.ball(f'lobe{i}', (r * sin(q), -r * cos(q), .052), (s, s, .054), MID, seg=8, rings=4); paint(n0, lambda v, c: mix(cL, mix(cM, cL, .45), (v.z - .02) / .06))
for a, z, sx, sz, b in ((-24, .70, .055, .035, 'chest'), (-40, .60, .022, .02, 'chest'), (28, .745, .04, .022, 'top'), (100, .42, .03, .06, 'mid'), (-150, .66, .06, .03, 'chest')):    # wet shine
    f = Fr(a, z, rx(38)); m.ball(b, f.p(0, 0, 0), (sx, .012, sz), '#f6ffdf', seg=6, rings=3, rot=f.r, shade=.02)

# ---- eyes on stalks
for s, (p, r) in EYE.items():
    k = 1 if s == 'l' else -1; st = REST['stalk_' + s]; foot = V((p.x * .62, p.y * .5, .73))
    n0 = len(m.v); soft([foot, st, p - V((0, 0, r * .35))], [.115, .078, .085], MID, [lw(.73), {'stalk_' + s: 1.0}, {'eye_' + s: 1.0}]); paint(n0, lambda v, c: mix(cM, cL, (v.z - .7) / .2))
    m.ball('eye_' + s, p, r, '#fff6cf', seg=10, rings=6, glow=1.1)
    look = rz(5 * k) * rx(24)
    m.ball('eye_' + s, p + look.q @ V((0, -r * .88, 0)), (r * .50, r * .16, r * .56), '#e0761c', seg=7, rings=4, rot=look, shade=.02)
    m.ball('eye_' + s, p + look.q @ V((0, -r * .98, 0)), (r * .27, r * .10, r * .42), '#1a0d16', seg=6, rings=4, rot=look, shade=0)
    m.ball('eye_' + s, p + look.q @ V((-r * .22, -r * 1.0, r * .22)), r * .12, '#ffffff', seg=4, rings=3, shade=0)
    R = r * 1.2
    n0 = len(m.v); m.lathe('lid_' + s, p, [(R * .97, -R * .12), (R * 1.03, 0), (R * .80, R * .62), (R * .22, R)], MID, seg=9, rot=rz(-10 * k) * rx(80 if s == 'l' else 62)); paint(n0, lambda v, c: mix(cM, cL, .35 + (v.z - p.z) / r * .5))

# ---- mouth: a crooked grin, acid inside, borrowed teeth
def mp(x, z, out=.004): return surf(math.degrees(math.asin(x / .425)), z, out)
xs = (-.215, -.16, -.08, 0, .08, .16, .225); hs = (.012, .035, .062, .070, .066, .042, .012); zs = [.50 + 1.25 * x * x + .05 * x for x in xs]
m.tube([mp(x, z - .03, -.012) for x, z in zip(xs, zs)], [(.045, h + .020) for h in hs], '#17655f', 'mouth', seg=6)
m.tube([mp(x, z - .03, .008) for x, z in zip(xs, zs)], [(.045, h) for h in hs], DARK, 'mouth', seg=7, shade=0)
m.tube([mp(x, z - .056, .034) for x, z in zip(xs[1:-1], zs[1:-1])], [(.034, h * .52) for h in hs[1:-1]], ACID, 'mouth', seg=6, glow=2.4)
for x, l, w in ((-.105, .055, .022), (.03, .075, .027), (.115, .045, .02)): m.spike('mouth', mp(x, .535 + .9 * x * x, .05), mp(x * .98, .535 - l, .065), w, BONE, seg=5)
m.spike('mouth', mp(-.04, .415, .055), mp(-.045, .475, .07), .02, BONE, seg=5)

# ---- arms
for s, pts in ARM.items():
    path, w = [], []; rr = [.135, .115, .098, .090, .095] if s == 'r' else [.12, .10, .088, .088]; rs = []
    for i, p in enumerate(pts):
        path.append(p); w.append({f'arm{i}_{s}': 1.0}); rs.append(rr[i])
        if i < len(pts) - 1: path.append((p + pts[i + 1]) / 2); w.append({f'arm{i}_{s}': .5, f'arm{i + 1}_{s}': .5}); rs.append((rr[i] + rr[i + 1]) / 2)
    n0 = len(m.v); soft(path, rs, MID, w); e = f'arm{len(pts) - 1}_{s}'; p = pts[-1]; big = 1.15 if s == 'r' else .92
    m.ball(e, p + V((0, -.01, -.01)), (.115 * big, .118 * big, .108 * big), MID, seg=9, rings=6)
    paint(n0, lambda v, c: mix(cM, cL, (.42 - v.z) / .25))

# ---- the last knight, in pieces. The tint at the lower side is the jelly over it.
def rim(b, f, rx_, rz_, y=.0): m.ball(b, f.p(0, y, 0), (rx_, .035, rz_), CORE, seg=8, rings=3, rot=f.r, shade=.04)
f = Fr(-42, .23, rx(10) * ry(-16), .045); rim('skull', f, .165, .165, -.005)
m.ball('skull', f.p(0, -.015, .025), (.128, .11, .118), TINT, color2=BONE, seg=9, rings=6, rot=f.r)
m.box('skull', f.p(0, -.055, -.075), (.125, .085, .075), TINT, rot=f.r, color2='#d9dba4', taper=1.15)
for x, s in ((-.045, .034), (.047, .029)): m.ball('skull', f.p(x, -.105, .012), (s, .02, s * 1.1), DARK, seg=6, rings=4, rot=f.r, shade=0)
m.spike('skull', f.p(0, -.10, -.045), f.p(0, -.115, -.005), .016, DARK, seg=4)
for x in (-.036, -.012, .012, .036): m.spike('skull', f.p(x, -.095, -.062), f.p(x, -.102, -.112), .011, BONE, seg=4)

f = Fr(-105, .67, rx(26) * rz(62), -.02)
m.ball('helmet', f.p(0, .0, -.01), (.225, .20, .05), CORE, seg=8, rings=3, rot=f.r, shade=.04)
m.lathe('helmet', f.p(0, 0, 0), [(.215, .0), (.225, .018), (.165, .04), (.168, .10), (.150, .17), (.095, .235), (.03, .262)], RUST, color2=RUST2, seg=10, rot=f.r, metal=True)
m.box('helmet', f.p(0, 0, .145), (.035, .345, .245), STEEL, rot=f.r, metal=True, taper=.45)              # comb
m.box('helmet', f.p(0, -.172, .06), (.045, .03, .15), STEEL, rot=f.r, metal=True)                      # nose guard
for x in (-1, 1): m.ball('helmet', f.p(x * .068, -.158, .080), (.040, .018, .020), '#120d12', seg=6, rings=3, rot=rot(f, rz(x * 24)))
m.tube([f.p(0, .03, .25), f.p(0, .06, .37), f.p(.02, .15, .43), f.p(.03, .25, .37), f.p(.02, .31, .26)], [.022, .055, .068, .05, .008], PLUME, 'helmet', seg=6, color2='#c065d0')

f = Fr(150, .62, rx(-44) * ry(14), -.05)
m.ball('sword', f.p(0, .0, .02), (.085, .085, .045), CORE, seg=8, rings=3, rot=f.r, shade=.04)
m.box('sword', f.p(0, 0, .02), (.085, .026, .24), STEEL, rot=f.r, metal=True)
m.box('sword', f.p(0, 0, .15), (.27, .05, .045), RUST2, rot=f.r, metal=True)
for x in (-.135, .135): m.ball('sword', f.p(x, 0, .155), .032, RUST2, seg=6, rings=4, metal=True)
m.tube([f.p(0, 0, .17), f.p(0, 0, .25), f.p(0, 0, .32)], [.024, .029, .024], LEATHER, 'sword', seg=6)
m.ball('sword', f.p(0, 0, .345), .042, '#c98bff', seg=7, rings=5, glow=1.6)

f = Fr(118, .19, rx(-68) * rz(25), -.02); rim('boot', Fr(118, .19, None, .0), .12, .12)
m.tube([f.p(0, .03, -.08), f.p(0, .02, .06), f.p(0, .0, .14), f.p(0, -.02, .20)], [.07, .068, .064, .058], TINT, 'boot', seg=8, color2=LEATHER)
m.ball('boot', f.p(0, -.075, .195), (.066, .125, .056), LEATHER, seg=8, rings=5, rot=f.r)
m.box('boot', f.p(0, -.06, .238), (.12, .24, .026), '#2e1c14', rot=f.r)
m.box('boot', f.p(0, .005, .11), (.155, .15, .026), RUST2, rot=f.r)

f = Fr(42, .23, ry(38), .0); rim('femur', f, .06, .10, .02)
m.tube([f.p(0, .05, -.11), f.p(0, -.03, .02), f.p(0, -.06, .12)], [.026, .024, .027], TINT, 'femur', seg=6, color2=BONE)
for x in (-.03, .03): m.ball('femur', f.p(x, -.065, .145), .040, BONE, seg=6, rings=4)

for i, (a, _) in enumerate(BUB): m.ball(f'bub{i}', surf(a, .4), (.045, .052, .04, .035)[i], '#eaffc4', seg=6, rings=4, shade=.2)

# ---- effect props
m.ball('acid', (0, -.62, .50), .12, ACID, seg=9, rings=6, glow=3.5)
for x, y, z, r in ((.13, -.60, .56, .04), (-.12, -.58, .45, .05), (.03, -.70, .39, .035), (-.03, -.55, .65, .03)): m.ball('acid', (x, y, z), r, ACID, seg=6, rings=3, glow=3.5)
m.ball('snore', (.05, -.56, .47), .10, '#cdf0a0', seg=8, rings=6, color2='#f4ffe0'); m.ball('snore', (.015, -.645, .515), (.022, .012, .018), '#ffffff', seg=5, rings=4)
p = ARM['l'][-1] + V((0, -.09, -.02))
m.tube([p, p + V((0, -.06, .05)), p + V((0, -.13, .11))], [.022, .020, .022], BONE, 'snack', seg=6); m.ball('snack', p + V((0, -.16, .14)), (.085, .10, .085), '#a8512c', seg=8, rings=6, color2='#d98245')
for i in range(9):
    a = 2 * pi * i / 9; r = .55 + .07 * (i % 3); q = V((r * sin(a), -r * cos(a), .05 + .05 * (i % 2)))
    m.tube([q * .95, q * 1.06 + V((0, 0, .05)), q * 1.2 + V((0, 0, .13 + .04 * (i % 3)))], [.022, .042 + .012 * (i % 2), .008], LIGHT, 'splash', seg=5, color2=CORE)
m.tube([(.62 * sin(2 * pi * i / 14), -.62 * cos(2 * pi * i / 14), .03) for i in range(15)], [(.05, .02)] * 15, LIGHT, 'ring', seg=4, glow=1.3)
n0 = len(m.v); m.raw([V((0, 0, .012))] + [V(((.70 + .09 * sin(5 * a) + .05 * cos(3 * a)) * k * cos(a), (.70 + .09 * sin(5 * a) + .05 * cos(3 * a)) * k * sin(a), z)) for k, z in ((.86, .012), (1, .002)) for a in [2 * pi * j / 26 for j in range(26)]],
                     [[0, 1 + j, 1 + (j + 1) % 26] for j in range(26)] + [[1 + j, 27 + j, 27 + (j + 1) % 26, 1 + (j + 1) % 26] for j in range(26)], 'puddle', MID)
paint(n0, lambda v, c: mix(cM, cL, (math.hypot(v.x, v.y) - .35) / .4))

# ---------- movement ----------
STILL = dict(sz=1.0, w=1.0, lx=0.0, ly=0.0, tw=0.0, x=0.0, y=0.0, z=0.0, wa=0.0, wp=0.0, tp=0.0, js=1.0)
def S(**k): return {**STILL, **k}
def warp(s, p):
    """Where a rest point of the jelly goes: position, turn, width."""
    h = clamp(p.z / H, 0, 1.4); sz = s['sz']
    w = s['w'] * sz ** -.5 * (1 + s['tp'] * (1 - 2 * min(h, 1))) * (1 + s['wa'] * sin(2 * pi * (s['wp'] - h * .8)))
    c = V((s['x'] + s['lx'] * h ** 1.4, s['y'] + s['ly'] * h ** 1.4, s['z'] + sz * p.z))
    an = lambda l: clamp(math.degrees(math.atan(1.2 * l / (H * max(sz, .3)))), -42, 42) * min(h, 1) ** .8 * min(sz, 1)
    r = ry(an(s['lx'])) * rx(an(s['ly'])) * rz(s['tw'] * h)
    return c + r.q @ V((p.x * w, p.y * w, 0)), r, w
def spline(pts, u):
    u = clamp(u, 0, len(pts) - 1.0001); i = int(u); k = u - i; P = [V(pts[clamp(i + d, 0, len(pts) - 1)]) for d in (-1, 0, 1, 2)]
    return ((P[1] * 2) + (P[2] - P[0]) * k + (P[0] * 2 - P[1] * 5 + P[2] * 4 - P[3]) * k * k + (P[1] * 3 - P[0] - P[2] * 3 + P[3]) * k ** 3) / 2
def jig(t, t0, f=3, d=6): return sin(2 * pi * f * (t - t0)) * math.exp(-d * (t - t0)) if t > t0 else 0.0

def blob(st, t, loop=True, lag=.07, lob=None, arms=None, shut=(0, 0), look=((0, 0), (0, 0)), up=(0, 0), mouth=(1, 1), junk=None, fx=None, bubbles=1, eyesize=1.0, bob=1.0):
    """lob(angle) -> (outwards, y, z) of a skirt lobe. arms: side -> (tip, k, arc, fat). shut: lids of l, r (0..1)."""
    at = lambda h: st((t - lag * h) % 1.0 if loop else max(t - lag * h, 0.0))
    P = {}
    def put(b, pos, r, s=1.0): P[b] = Pose(r.q, pos - REST[b], (max(s, .001),) * 3)
    for b, z in LEV: q, r, w = warp(at(z / H), REST[b]); put(b, q, r, w)
    for i, a in enumerate(LOBES):
        q, r, w = warp(at(0), REST[f'lobe{i}']); o, dy, dz = lob(a) if lob else (0, 0, 0); n = math.radians(a)
        put(f'lobe{i}', q + V((o * sin(n), -o * cos(n) + dy, dz)), r, w)
    now = at(.5); js = now['js']; flat = clamp((.8 - now['sz']) / .65)
    def lie(a, k=72): return rz(a) * rx(k * flat) * rz(-a)
    for i, s in enumerate('lr'):
        p, rr = EYE[s]; lift = V((0, 0, up[i])); low = rr * .8
        q, r, w = warp(at(1.0), REST['stalk_' + s]); q += lift * .5; q.z = max(q.z, low * .5); g = .75 * eyesize + .25 * min(w, 1.3); put('stalk_' + s, q, r, g)
        q, r, w = warp(at(1.7), p); q += lift; q.z = max(q.z, low); half = Quaternion().slerp(r.q, .5)
        put('eye_' + s, q, Pose(half) * rz(look[i][0]) * rx(look[i][1]), eyesize)
        P['lid_' + s] = rx(-(138 if s == 'l' else 118) * shut[i])
    q, r, w = warp(at(.55), MOUTH); q.z = max(q.z, .05); P['mouth'] = Pose((r * lie(0)).q, q - MOUTH, (max(mouth[0] * js, .01), max(js, .01), max(mouth[1] * js, .01)))
    for i, (b, (a, z, low)) in enumerate(JUNK.items()):
        q, r, w = warp(at(z / H + .15), REST[b]); q.z = max(q.z + bob * .012 * wave(t, i * .37), low); r = r * lie(a, 40) * rx(bob * 3 * wave(t, i * .37 + .2)) * ry(bob * 4 * wave(t, i * .21))
        e = (junk or {}).get(b); put(b, q + (e.loc if e else V()), r * Pose(e.q) if e else r, js * (e.s.x if e else 1))
    for s, pts in ARM.items():
        n = len(pts); tip, k, arc, fat = (arms or {}).get(s, (None, 0, (0, 0, 0), 1)); pos = []
        for i, p in enumerate(pts):
            q, r, w = warp(at(p.z / H + .35 * i), p); q.z = max(q.z, .10 if i else .03); pos.append(q)
        if tip is not None and k > 0:
            tip = V(tip); M = (pos[0] + tip) / 2 + V(arc)
            pos = [q.lerp(pos[0] * (1 - u) ** 2 + M * 2 * u * (1 - u) + tip * u * u, k) for i, q in enumerate(pos) for u in [i / (n - 1)]]
        for i in range(n):
            d0 = pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]; d1 = pos[min(i + 1, n - 1)] - pos[max(i - 1, 0)]
            turn = d0.rotation_difference(d1) if d1.length > 1e-4 else Quaternion()
            put(f'arm{i}_{s}', pos[i], Pose(turn), js * lerp(1, lerp(1, fat, i / (n - 1)), k))
    for i, (a, ph) in enumerate(BUB):
        p = (t * (1 if loop else 2) + ph) % 1.0; z = .12 + .60 * p; q, r, w = warp(at(z / H), surf(a + 10 * wave(p, 0, 2), z, .004)); put(f'bub{i}', q, r, max(ramp(p, 0, .3) * (1 - ramp(p, .90, .99)) * (.55 + .6 * p) * bubbles * js, .001))
    for b, v in (fx or {}).items():
        if v.s.x > .002: P[b] = v
    return P
def blink(t, *at): return max([bump(t, a - .035, a, a + .05) for a in at] + [0])
def tint(b, pos, s, r=None): return Pose(r.q if r else None, V(pos) - REST[b], (max(s, .001),) * 3)

BL = .12       # the right lid hangs a little
def rest(t): return S(sz=1 + .03 * wave(t), wa=.03, wp=t, lx=.02 * wave(t, .1), ly=.012 * wave(t, .3))
def idle(t):
    lk = track(t, (0, 0), (.12, 0), (.2, 24), (.42, 24), (.5, -20), (.72, -20), (.82, 0), (1, 0)); b = blink(t, .16, .47, .53)
    return blob(rest, t, lag=.10, shut=(b, max(b, BL)), look=((lk, 0), (track(t, (0, 0), (.25, 0), (.33, 22), (.55, 22), (.63, -16), (.85, 0), (1, 0)), 4 * wave(t))), mouth=(1 + .03 * wave(t), 1 + .10 * wave(t, .2)),
                lob=lambda a: (.022 * wave(t, a / 360), 0, 0))

def hop(t, T, speed, duty, hi, amp):
    A = speed * T * duty
    def foot(p):
        p %= 1.0
        if p < duty: return lerp(-A / 2, A / 2, p / duty), 0.0
        k = (p - duty) / (1 - duty); return lerp(A / 2, -A / 2, lerp(k, smooth(k), .4)), hi * 4 * k * (1 - k)
    def st(p):
        y, z = foot(p); air = lerp(duty, 1, .5)
        return S(y=y, z=z, sz=1 + amp * track(p, (0, .18), (duty * .42, -.36), (duty * .95, .34), (air, .02), (1, .18)), ly=amp * track(p, (0, .10), (duty * .45, -.20), (duty, -.16), (air, .06), (1, .10)),
                 tp=amp * track(p, (0, 0), (duty * .42, .14), (duty, -.10), (air, .08), (1, 0)), wa=.03, wp=p, lx=.02 * wave(p))
    def lob(a):
        c = cos(math.radians(a)); y0, z0 = foot(t); y1, z1 = foot(t + .07 * c); land = bump((t + .1) % 1, .06, .1 + duty * .42, .1 + duty); return .05 * amp * land, y1 - y0, z1 - z0
    air = ramp(t, duty * .8, lerp(duty, 1, .4)) * (1 - ramp(t, .9, 1)); land = bump(t, 0, duty * .4, duty); y, z = foot(t)
    ar = {s: ((k * .72, y - .12 + .25 * air, .22 + z + .5 * air), .75 * air, (0, 0, .08), 1.05) for s, k in (('l', 1), ('r', -1))}
    return blob(st, t, lag=.05, lob=lob, arms=ar, shut=(.32 * land, max(.4 * land, BL)), look=((0, 14 * air), (0, 14 * air)), mouth=(1 + .12 * land, .65 + .75 * air), bob=1.6,
                junk={'helmet': move(0, 0, .035 * amp * bump(t, duty, lerp(duty, 1, .7), 1)) * rx(7 * amp * wave(t, .1))},
                fx={'splash': tint('splash', (0, y, .02 + .04 * land), .9 * bump(t, 0, duty * .3, duty * .8) * (amp > 1.2))})

SLAP = [ARM['r'][-1], (-.95, .42, 1.12), (-1.12, -.38, .98), (.02, -1.22, .22), (.34, -1.04, .13), (.0, -.76, .24), ARM['r'][-1]]
def slap_u(t): return track(t, (0, 0), (.30, 1), (.37, 1.12), (.47, 3.0), (.60, 4.0), (.80, 5.1), (1, 6))
def slap(t):
    a = track(t, (0, 0), (.33, 1), (.47, -1), (.62, -.7), (.88, 0), (1, 0)); hitj = jig(t, .47, 3.5, 7)
    st = lambda t: (lambda a: S(sz=1 + track(t, (0, 0), (.33, .16), (.47, -.24), (.62, -.10), (1, 0)) + .08 * jig(t, .5, 4, 7), lx=track(t, (0, 0), (.33, .15), (.47, .10), (.7, .05), (.92, 0)), ly=a * .17, tw=-a * 38, y=.05 * a, wa=.03 + .03 * bump(t, .4, .55, .9), wp=2 * t))(track(t, (0, 0), (.33, 1), (.47, -1), (.62, -.7), (.88, 0), (1, 0)))
    u = slap_u(t); wide = bump(t, .25, .42, .7)
    return blob(st, t, False, .05, lob=lambda q: (.05 * bump(t, .42, .5, .8), 0, 0), arms={'r': (spline(SLAP, u), ramp(t, .04, .24) * (1 - ramp(t, .78, .97)), (-.16 * bump(t, .1, .3, .55), 0, .30 - .12 * ramp(t, .4, .5)), track(t, (0, 1), (.3, 1.35), (.47, 1.7 + .1 * hitj), (.7, 1.2), (1, 1)))},
                shut=(.35 * wide, max(.45 * wide, BL)), look=((-20 * bump(t, .1, .3, .42), 0), (-20 * bump(t, .1, .3, .42), 0)), mouth=(1 + .1 * wide, 1 + 1.0 * bump(t, .32, .47, .75)),
                fx={'trail': tint('trail', REST['trail'], 1.0) if .43 < t < .52 else size(.001), 'splash': tint('splash', (.16, -1.14, .02), .55 * bump(t, .44, .54, .72))})
def spit(t):
    puff = track(t, (0, 0), (.38, 1), (.48, 1.08), (.55, -.5), (.72, .1), (.9, 0), (1, 0))
    def st(t):
        p = track(t, (0, 0), (.38, 1), (.48, 1.08), (.55, -.6), (.72, .1), (.9, 0), (1, 0))
        return S(sz=1 + .10 * p + .09 * jig(t, .56, 4, 7), w=1 + .13 * max(p, 0) - .05 * max(-p, 0), ly=.20 * p - .0 * t, y=.06 * p + .10 * bump(t, .54, .66, .95), wa=.03 + .06 * bump(t, .1, .35, .52), wp=3 * t)
    g = ramp(t, .22, .46); o = bump(t, .47, .54, .80)
    q, _, _ = warp(st(max(t - .03, 0)), MOUTH); fly = ramp(t, .47, .55)
    ball = tint('acid', q + V((0, -.07 - .10 * g - .32 * fly, .01)), .25 + 1.15 * g + .12 * jig(t, .24, 5, 4)) if .24 < t < .555 else size(.001)
    return blob(st, t, False, .05, shut=(.55 * bump(t, .2, .42, .5) + .95 * o, max(BL, .6 * bump(t, .2, .42, .5) + .95 * o)), up=(-.05 * g * (1 - ramp(t, .5, .6)) + .07 * o,) * 2, look=((0, 18 * bump(t, .1, .4, .55)),) * 2,
                mouth=(track(t, (0, 1), (.2, .85), (.46, .95), (.55, 1.05), (.75, .95), (1, 1)), track(t, (0, 1), (.2, .7), (.46, 1.3), (.55, 2.7), (.72, 1.3), (1, 1))),
                arms={s: ((k * .60, -.30 + .35 * max(puff, 0) - .15 * o, .34 + .1 * puff), .8 * bump(t, .05, .4, .9), (k * .15, 0, .05), 1.1) for s, k in (('l', 1), ('r', -1))},
                lob=lambda a: (-.04 * max(puff, 0) + .07 * o, 0, 0), fx={'acid': ball})
def engulf(t):
    def st(t):
        gulp = bump(t, .56, .62, .84); r = bump(t, .02, .32, .50)
        return S(sz=track(t, (0, 1), (.10, .80), (.33, 1.42), (.41, 1.46), (.50, .50), (.58, .62), (.80, .62), (.90, 1.10), (1, 1)) + .07 * gulp * sin(2 * pi * 10 * t), y=track(t, (0, 0), (.33, .16), (.41, .18), (.50, -.52), (.80, -.44), (.93, 0), (1, 0)),
                 ly=track(t, (0, 0), (.10, -.08), (.33, .20), (.40, .24), (.49, -.42), (.60, -.20), (.80, -.14), (.92, .04), (1, 0)), tp=-.24 * r + .10 * gulp, w=1 - .06 * r, wa=.03 + .07 * gulp, wp=4 * t)
    r = ramp(t, .10, .34) * (1 - ramp(t, .43, .50)); sl = ramp(t, .43, .50) * (1 - ramp(t, .74, .92)); g = bump(t, .54, .62, .86); ch = sin(2 * pi * 10 * t)
    def lob(a):
        c = cos(math.radians(a)); f = max(c, 0); return .10 * sl, -.16 * f * r - .26 * f * sl, .34 * f * f * r
    tip = lambda k: (V((k * .62, -.18, 1.18)) if t < .40 else V((k * .62, -.18, 1.18)).lerp(V((k * .30, -1.32, .14)), ramp(t, .41, .50))) if t < .7 else V((k * .30, -1.32, .14)).lerp(V((k * .6, -.5, .2)), ramp(t, .7, .88))
    return blob(st, t, False, .035, lob=lob, arms={s: (tip(k), ramp(t, .08, .30) * (1 - ramp(t, .80, .95)), (k * .30, 0, .12), 1.25) for s, k in (('l', 1), ('r', -1))},
                shut=(.5 * g + .3 * g * ch, max(BL, .5 * g - .3 * g * ch)), look=((0, -14 * r),) * 2, mouth=(track(t, (0, 1), (.33, 1.35), (.46, 1.5), (.53, 1), (1, 1)), track(t, (0, 1), (.12, .6), (.33, 2.6), (.46, 3.1), (.54, .5), (.84, .5), (.90, 1.5), (1, 1))),
                fx={'ring': tint('ring', (0, -.62, .03), track(t, (.48, .0), (.50, 1.05), (.62, 1.75), (.64, 0))) if .48 < t < .635 else size(.001), 'splash': tint('splash', (0, -.58, .02), 1.25 * bump(t, .47, .53, .68)),
                    'snore': tint('snore', (.03, -.42 + .0 * t, .50 + .5 * ramp(t, .88, 1)), .9 * bump(t, .83, .92, .99))})
def hit(t):
    k = bump(t, 0, .22, .9)
    st = lambda t: S(sz=1 - .24 * bump(t, 0, .2, .55) + .10 * jig(t, .35, 3, 5), ly=.26 * bump(t, 0, .24, .85), y=.09 * bump(t, 0, .25, 1), lx=.07 * bump(t, 0, .3, .9), wa=.03 + .10 * bump(t, .05, .3, .9), wp=2 * t, tw=18 * bump(t, 0, .25, .9))
    return blob(st, t, False, .06, shut=(0, BL * (1 - k)), up=(.10 * k, .06 * k), look=((32 * k, 10 * k), (-38 * k, 14 * k)), mouth=(1 - .3 * k, 1 + 1.1 * k), arms={'l': ((.78, -.10, .72), k, (.1, 0, .1), 1.1), 'r': ((-.82, -.05, .66), k, (-.1, 0, .1), 1.1)},
                junk={'helmet': move(0, 0, .09 * k) * ry(-12 * k)}, fx={'splash': tint('splash', (0, 0, .25 * k + .02), .95 * bump(t, 0, .3, .7))})
def death(t):
    def st(t):
        return S(sz=track(t, (0, 1), (.10, .82), (.24, 1.24), (.34, 1.18), (.62, .16), (.70, .21), (.80, .13), (1, .13)), w=track(t, (0, 1), (.30, .95), (.62, .53), (1, .53)), lx=track(t, (0, 0), (.12, -.10), (.24, .14), (.36, -.06), (.6, 0)), wa=.03 + .05 * bump(t, .2, .5, .8), wp=2 * t)
    d = ramp(t, .34, .64); k = bump(t, .08, .24, .5); land = .05 * bump(t, .62, .69, .77)
    return blob(st, t, False, .05, bob=1 - d, bubbles=1 - ramp(t, .5, .7), shut=(.72 * ramp(t, .66, .84), max(BL, .95 * ramp(t, .60, .74))), up=(.14 * k, .10 * k), look=((38 * k - 30 * d, 55 * d), (-38 * k + 34 * d, 30 * d)), eyesize=1 - .12 * d,
                mouth=(1 - .25 * d, 1 + 1.3 * k - .55 * d), lob=lambda a: (d * (.02 + .07 * sin(math.radians(a * 2 + 40))), 0, 0),
                junk={'helmet': move(.05 * d, 0, land) * ry(-14 * d) * rx(-16 * d), 'sword': move(0, -.10 * d, 1.0 * land) * rx(-34 * d) * rz(20 * d), 'skull': move(0, 0, land) * rz(16 * d), 'boot': rx(-14 * d)},
                arms={s: ((q * .8, -.1, .75), .8 * k, (0, 0, .1), 1) for s, q in (('l', 1), ('r', -1))} if t < .5 else None, fx={'puddle': size(1.50 * ramp(t, .40, .72), 1.42 * ramp(t, .40, .72), 1), 'splash': tint('splash', (0, 0, .02), 1.25 * bump(t, .52, .60, .76))})
def sleep(t):
    b = wave(t); st = lambda t: S(sz=.46 + .045 * wave(t), w=.86, wa=.025, wp=t, ly=-.05)
    z = track(t, (0, .1), (.45, 1.05), (.62, .9), (.95, .1), (1, .1))
    return blob(st, t, lag=.10, bob=.4, bubbles=.6, shut=(1, 1), look=((14, -14 + 3 * b), (-10, -14 - 3 * b)), up=(-.05, -.07), mouth=(.7, .55 + .12 * b), lob=lambda a: (.03 * wave(t, a / 720), 0, 0), arms={'l': ((.42, -.80, .10), 1, (.12, 0, 0), .95)},
                fx={'puddle': size(1.08 + .02 * b, 1.08 + .02 * b, 1), 'snore': tint('snore', (.06, -.60, .30), z)})
def eat(t):
    st = lambda t: S(sz=1 + track(t, (0, 0), (.14, -.16), (.38, .10), (.50, .02), (.58, -.13), (.66, .06), (.74, -.11), (.82, .05), (.90, -.04), (1, 0)), ly=track(t, (0, -.05), (.14, -.13), (.40, .10), (.55, -.04), (1, -.05)), wa=.03 + .08 * bump(t, .52, .75, .98), wp=2 * t, tp=.08 * bump(t, .5, .75, 1))
    tip = spline([(.44, -.62, .22), (.42, -.86, .11), (.52, -.88, .55), (.15, -.84, .50), (.35, -.76, .34), (.44, -.62, .22)], track(t, (0, 0), (.15, 1), (.32, 2), (.46, 3), (.6, 3.6), (1, 5)))
    op = bump(t, .24, .42, .54); ch = .5 + .5 * cos(2 * pi * 6 * t); c = ramp(t, .52, .58) * (1 - ramp(t, .92, 1))
    snack = tint('snack', tip, 1.15 * ramp(t, .08, .16) * (1 - ramp(t, .46, .53)), rx(-10) * rz(track(t, (.15, 0), (.40, -150)))) if .08 < t < .53 else size(.001)
    return blob(st, t, lag=.05, arms={'l': (tip, 1, (.24, 0, .10), 1.05)}, shut=(.55 * c, max(BL, .55 * c)), look=((track(t, (0, 14), (.2, 14), (.42, 0), (1, 14)), track(t, (0, -24), (.2, -24), (.42, -6), (.7, 8), (1, -24))),) * 2, mouth=(1 - .15 * c, 1 + 1.7 * op - .5 * c * ch), fx={'snack': snack},
                junk={'skull': move(0, -.01, 0) * rz(14 * c * sin(2 * pi * 6 * t))})
def work(t):
    st = lambda t: S(sz=.74 + .05 * wave(t, 0, 2), w=.97, x=.13 * wave(t), y=-.05 + .07 * wave(t, .25), lx=.10 * wave(t, .10), ly=-.12, tw=30 * wave(t, .05), wa=.05, wp=2 * t)
    def tip(k, ph): return (k * .36 + .30 * wave(t, ph), -.80 + .16 * wave(t, ph + .25), .10)
    return blob(st, t, lag=.08, lob=lambda a: (.05 * wave(t, a / 180), 0, .0), arms={'l': (tip(1, 0), 1, (.24, 0, .10), 1.25), 'r': (tip(-1, .5), 1, (-.24, 0, .10), 1.25)}, shut=(.12 + blink(t, .5), .30), look=((16 * wave(t, .1), -20), (16 * wave(t, .1), -20)), mouth=(.85, .75 + .35 * wave(t, 0, 2)),
                fx={'puddle': move(0, -.12, 0) * size(1.02 + .05 * wave(t, .2), 1.05 - .04 * wave(t, .2), 1)})
def carried(t):
    s = wave(t); st = lambda t: S(z=.44, sz=1.20 + .05 * wave(t, 0, 2), tp=.20, w=.94, lx=.13 * wave(t), x=-.13 * wave(t), ly=.05 * wave(t, .25), y=-.05 * wave(t, .25), wa=.05, wp=2 * t, tw=14 * wave(t, .3))
    k2 = wave(t, 0, 3)
    return blob(st, t, lag=.05, lob=lambda a: (-.10 + .06 * wave(t, a / 360, 2), 0, -.09 + .09 * wave(t, a / 360, 2)), arms={'l': ((.80, -.18 + .24 * k2, 1.02 + .22 * wave(t, .25, 3)), 1, (.06, 0, -.12), 1.1), 'r': ((-.84, -.18 - .24 * k2, 1.02 - .22 * wave(t, .25, 3)), 1, (-.06, 0, -.12), 1.1)},
                shut=(0, .0), up=(.04, .04), look=((24 * wave(t, .2), -26), (24 * wave(t, .45), -26)), mouth=(.75, 1.9 + .35 * wave(t, 0, 3)), bob=2, junk={'helmet': ry(10 * s), 'boot': rx(24 * wave(t, 0, 3))})
def cheer(t):
    du = .42; air = lambda p: clamp((p - du) / (1 - du)); hi = lambda p: .38 * 4 * air(p) * (1 - air(p))
    st = lambda p: S(z=hi(p), sz=1 + track(p, (0, .16), (.16, -.38), (.40, .32), (.70, 0), (1, .16)), wa=.03 + .05 * bump(p, 0, .2, .5), wp=2 * p, lx=.05 * wave(p, 0, 1), tp=track(p, (0, 0), (.16, .12), (.45, -.1), (.7, .1), (1, 0)))
    f = clamp((t - .40) / .60) if t > .40 else 0; fl = 4 * f * (1 - f); u = ramp(t, .30, .52) * (1 - ramp(t, .86, 1)); w = wave(t, 0, 3); z = hi(t); squ = bump(t, 0, .16, .4)
    return blob(st, t, lag=.05, lob=lambda a: (.05 * squ - .05 * u, 0, -.06 * u * ramp(z, .05, .15)), arms={'l': ((.66 + .12 * w, -.15, 1.05 + z), .25 + .75 * u, (.18, 0, -.05), 1.2), 'r': ((-.72 + .12 * w, -.15, 1.05 + z), .25 + .75 * u, (-.18, 0, -.05), 1.2)},
                shut=(.75 * squ, max(BL, .75 * squ)), up=(.12 * u, .12 * u), look=((-22 * u, 34 * u), (-22 * u, 34 * u)), mouth=(1.12, 1.1 + 1.2 * u), junk={'helmet': move(.10 * fl, 0, .62 * fl) * rx(-360 * f)}, fx={'splash': tint('splash', (0, 0, .02), 1.0 * bump(t, 0, .10, .3))})
def spawn(t):
    def st(t):
        return S(sz=track(t, (0, .10), (.46, .13), (.62, 1.42), (.72, .82), (.82, 1.08), (.92, 1), (1, 1)), w=track(t, (0, .04), (.20, .44), (.46, .47), (.62, .92), (.75, 1), (1, 1)), js=track(t, (0, .0), (.46, .02), (.62, 1), (1, 1)), wa=.03 + .07 * bump(t, .5, .7, .95), wp=2 * t, tw=track(t, (.46, -90), (.68, 14), (.85, 0), (1, 0)))
    pop = track(t, (0, 0), (.14, 0), (.26, 1), (.44, 1), (.50, .3), (.6, 0), (1, 0)); lk = track(t, (.24, 0), (.29, 55), (.34, 55), (.39, -55), (.44, -55), (.50, 0)); b = blink(t, .315, .74)
    return blob(st, t, False, .04, bob=ramp(t, .6, .9), shut=(max(b, 1 - ramp(t, .22, .27)), max(b, BL, 1 - ramp(t, .24, .30))), look=((lk, 0), (lk, 0)), up=(.34 * pop, .24 * pop), eyesize=ramp(t, .05, .2),
                mouth=(1, 1 + 1.6 * bump(t, .52, .64, .85)), arms={'l': ((.8, -.1, 1.15), bump(t, .5, .64, .84), (.1, 0, 0), 1.2), 'r': ((-.84, -.1, 1.15), bump(t, .5, .64, .84), (-.1, 0, 0), 1.2)}, junk={'helmet': move(0, 0, .45 * bump(t, .56, .68, .80))},
                fx={'puddle': size(max(1.12 * ramp(t, 0, .25) * (1 - ramp(t, .52, .72)), .001)) , 'splash': tint('splash', (0, 0, .02 + .1 * ramp(t, .5, .7)), 1.2 * bump(t, .48, .58, .76)), 'ring': tint('ring', (0, 0, .03), 1.6 * ramp(t, .60, .82)) if .6 < t < .80 else size(.001)})

# the slap's trail follows the way of the hand
arc = [V((p.x * .90, p.y * .90, p.z)) for p in (spline(SLAP, u) for u in (1.5, 1.8, 2.1, 2.4, 2.7, 2.95))]
m.tube(arc, [(.006, .006), (.012, .04), (.016, .07), (.02, .10), (.02, .09), (.01, .03)], '#35c98f', 'trail', seg=6, glow=.7)

m.clip('idle', 3.0, idle)
m.clip('walk', .80, lambda t: hop(t, .80, .95, .50, .15, .8), speed=.95)
m.clip('run', .58, lambda t: hop(t, .58, 2.2, .40, .27, 1.25), speed=2.2)
m.clip('attack_a', 1.0, slap); m.clip('attack_b', 1.1, spit); m.clip('special', 2.0, engulf)
m.clip('hit', .5, hit); m.clip('death', 1.6, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 1.8, eat)
m.clip('work', 1.4, work); m.clip('carried', 1.2, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.9, spawn)
m.attack('attack_a', 'Pseudopod slap', 'melee', .47, 1.5, '#63dba6', radius=.4, about='The right arm grows long and comes round from behind.')
m.attack('attack_b', 'Acid spit', 'projectile', .60, 6, '#d6ff2a', damage='acid', radius=.5, effect='poison', bone='mouth', at=(0, -.50, .50), about='Puffs up and spits a ball of glowing acid.')
m.attack('special', 'Engulf', 'melee', 1.0, 1.4, '#63dba6', damage='acid', radius=.6, effect='root', about='Rears up, falls over one hero and digests it for a while.')
m.done()
