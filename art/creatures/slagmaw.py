"""Slagmaw: the charger. A furnace boar that broke out of a smithy: chimney on its back, collar and snapped chain, fire inside."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

HIDE, HIDE2, CRUST, IRON, DARK, TUSK, BRASS = '#9a4a30', '#54292a', '#2f282d', '#6d7078', '#43444c', '#d8d2c6', '#c08a3a'
FIRE, HOT, EYE = '#ff6a1c', '#ffd25a', '#ffe14a'
m = Model('slagmaw', 'Slagmaw', height=1.3, side='dungeon', about='A furnace boar. Charges into the front line and breathes fire.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .05, .66), (0, .05, .90), 'root')
m.bone('hips', (0, .34, .66), (0, .60, .66), 'body')
m.bone('chest', (0, -.08, .70), (0, -.40, .74), 'body')
m.bone('belly', (0, .08, .62), (0, .08, .42), 'body')
m.bone('neck', (0, -.46, .72), (0, -.64, .70), 'chest')
m.bone('head', (0, -.64, .70), (0, -.95, .66), 'neck')
m.bone('jaw', (0, -.78, .52), (0, -1.12, .42), 'head')
m.bone('snout', (0, -1.06, .63), (0, -1.24, .61), 'head')
m.bones_lr('ear', (.20, -.68, .88), (.38, -.62, 1.04), 'head')
m.bones_lr('lid', (.16, -1.0, .81), (.16, -1.0, .88), 'head', hidden=True)
m.bone('mane1', (0, -.34, 1.02), (0, -.24, 1.30), 'chest')
m.bone('mane2', (0, .06, .98), (0, .16, 1.22), 'body')
m.bone('stack', (.17, .30, .88), (.22, .34, 1.2), 'hips')
m.bone('tail1', (0, .74, .68), (0, .88, .76), 'hips')
m.bone('tail2', (0, .88, .76), (0, .98, .90), 'tail1')
m.bone('chain1', (.27, -.63, .55), (.29, -.65, .40), 'neck')
m.bone('chain2', (.29, -.65, .40), (.30, -.66, .22), 'chain1')
m.bones_lr('fleg', (.27, -.34, .66), (.30, -.46, .37), 'chest')
m.bones_lr('fshin', (.30, -.46, .37), (.28, -.36, .09), 'fleg')
m.bones_lr('ffoot', (.28, -.36, .09), (.28, -.50, .05), 'fshin')
m.bones_lr('bleg', (.23, .46, .62), (.26, .63, .35), 'hips')
m.bones_lr('bshin', (.26, .63, .35), (.25, .51, .09), 'bleg')
m.bones_lr('bfoot', (.25, .51, .09), (.25, .37, .05), 'bshin')
m.bone('smoke1', (.225, .36, 1.24), (.225, .36, 1.4), 'stack', hidden=True)
m.bone('smoke2', (.225, .36, 1.24), (.225, .36, 1.4), 'stack', hidden=True)
m.bone('breath', (0, -1.10, .50), (0, -1.5, .46), 'head', hidden=True)
m.bone('trail', (0, -.60, .70), (0, -.60, .9), 'head', hidden=True)
m.bone('coal', (0, -1.16, .50), (0, -1.16, .6), 'head', hidden=True)
m.bone('ring', (0, -.45, .03), (0, -.45, .2), 'root', hidden=True)

# ---- body: stations of (y, z, half width, half height)
S = [(.78, .64, .09, .11), (.62, .64, .27, .26), (.34, .64, .33, .30), (.04, .66, .38, .34), (-.24, .71, .43, .39), (-.46, .71, .36, .35), (-.64, .70, .24, .25)]
def prof(y):
    for a, b in zip(S, S[1:]):
        if y >= b[0]: k = clamp((a[0] - y) / (a[0] - b[0])); return [lerp(p, q, k) for p, q in zip(a, b)]
    return S[-1]
def surf(y, deg, out=0.0):
    _, z, rs, rd = prof(y); a = math.radians(deg); return Vector(((rs + out) * cos(a), y, z + (rd + out) * sin(a)))
def body_w(v, belly=0.0):
    h, c = ramp(v.y, .1, .5), ramp(-v.y, -.02, .32)
    w = {'hips': h * (1 - belly), 'chest': c * (1 - belly), 'body': max(1 - h - c, 0) * (1 - belly), 'belly': belly}
    return {b: x for b, x in w.items() if x > 1e-4}
def rew(n, fn):
    for i in range(n, len(m.v)): m.w[i] = fn(m.v[i])

def brick(bone, at, s, color, rot=None, **kw):
    q = rot.q if rot else Quaternion(); at = Vector(at); x, y, z = (k / 2 for k in s)
    m.raw([at + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z))],
          [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

n = len(m.v)
m.tube([(0, s[0], s[1]) for s in S], [(s[2], s[3]) for s in S], HIDE, 'body', seg=14, color2=HIDE2); rew(n, body_w)
# glowing seams climb the flanks; they hang half on the belly bone: belly bigger = brighter, belly small = fire out
n = len(m.v)
for sx in (1, -1):
    for i, (y, lo, hi, wd) in enumerate([(.51, -50, 40, .038), (.33, -62, 56, .052), (.14, -62, 36, .056), (-.05, -62, 52, .056)]):
        vs, fs, cnt = [], [], 8
        for j in range(cnt):
            k = j / (cnt - 1); yy = y + (.035 if j % 2 else -.03) * (1 if (i + sx) % 2 else -1); w = wd * sin(pi * (.12 + .88 * k)) + .003
            for e in (-w, w): p = surf(yy + e, lerp(lo, hi, k), .012); vs.append((p.x * sx, p.y, p.z))
        for j in range(cnt - 1): fs.append([2 * j, 2 * j + 1, 2 * j + 3, 2 * j + 2])
        m.raw(vs, fs, 'body', FIRE, glow=3)
rew(n, lambda v: body_w(v, .45))
m.ball('belly', (0, .12, .36), (.20, .36, .05), FIRE, seg=8, rings=5, glow=3)
for y in (-.06, .12, .30): m.tube([(-.24, y, .40), (0, y, .295), (.24, y, .40)], .03, CRUST, 'body', seg=5)
# slag crust plates
for y, deg, r in ((-.30, 46, (.18, .21, .08)), (-.06, 66, (.14, .14, .06)), (.46, 60, (.15, .17, .065)), (.21, 74, (.13, .14, .055))):
    n = len(m.v); m.ball('body', surf(y, deg, -.005), r, CRUST, seg=7, rings=4, rot=ry(90 - deg), jitter=.014, mirror=True); rew(n, body_w)
# mane: slag shards, hot at the tips
def shard(bone, y, deg, ln, r, sx=1, back=.45):
    b = surf(y, deg, -.05); d = Vector((cos(math.radians(deg)) * 1.1, back, 1)).normalized() * (ln + .05)
    b.x *= sx; d.x *= sx; m.tube([b, b + d * .62], [r, r * .46], CRUST, bone, seg=5); m.tube([b + d * .60, b + d], [r * .45, .002], FIRE, bone, seg=3, glow=3)
for y, ln in ((-.54, .20), (-.40, .30), (-.24, .34), (-.08, .27)): shard('mane1' if y < -.1 else 'mane2', y, 90, ln, .085)
for y, ln in ((.08, .22), (.24, .17), (.40, .13), (.56, .10)): shard('mane2' if y < .3 else 'hips', y, 90, ln, .06)
for sx in (1, -1):
    for y, ln in ((-.50, .15), (-.33, .24), (-.15, .22 if sx < 0 else .15), (.03, .15)): shard('mane1' if y < -.1 else 'mane2', y + .02 * sx, 66, ln, .06, sx)
# chimney with a short brother, both smoking hot
R = ry(12) * rx(9)
m.lathe('stack', (.17, .30, .84), [(.10, 0), (.10, .05), (.075, .06), (.072, .27), (.105, .28), (.105, .345), (.07, .35)], IRON, seg=8, rot=R, metal=True)
m.lathe('stack', (.17, .30, .84), [(.066, .351), (.05, .366)], HOT, seg=8, rot=R, glow=4)
m.lathe('stack', (.20, .47, .79), [(.075, 0), (.055, .03), (.052, .16), (.072, .165), (.072, .20), (.05, .204)], BRASS, seg=7, rot=ry(18) * rx(22), metal=True)
m.lathe('stack', (.20, .47, .79), [(.046, .205), (.03, .215)], HOT, seg=7, rot=ry(18) * rx(22), glow=4)
# riveted patch on the right haunch
P = surf(.46, 24, .012); P.x *= -1
brick('hips', P, (.035, .25, .20), IRON, rot=ry(-24), metal=True)
for a in (-1, 1):
    for b in (-1, 1): m.ball('hips', P + ry(-24).q @ Vector((-.022, a * .095, b * .07)), .018, BRASS, seg=5, rings=3, metal=True)
# tail with an ember tuft
m.tube([(0, .72, .68), (0, .88, .74), (0, .97, .88)], [.045, .03, .02], HIDE2, ['tail1', 'tail2'], seg=6)
m.tube([(0, .95, .85), (0, 1.0, .95), (0, .97, 1.08)], [.02, .055, .004], FIRE, 'tail2', seg=6, glow=3)

# ---- head
m.ball('head', (0, -.80, .69), (.30, .31, .28), HIDE, seg=12, rings=8, color2=HIDE2)
m.tube([(0, -.90, .67), (0, -1.08, .635), (0, -1.23, .615)], [(.22, .18), (.175, .145), (.155, .13)], HIDE, ['head', 'snout'], seg=10, color2='#7a3a2c')
m.lathe('snout', (0, -1.215, .615), [(.165, 0), (.185, .015), (.185, .05), (.15, .062)], IRON, seg=10, rot=rx(-90), squash=.84, metal=True)      # iron nose plate
m.ball('snout', (.066, -1.278, .625), (.034, .014, .05), FIRE, seg=6, rings=4, glow=4, mirror=True)
m.tube([(0, -.76, .47), (0, -.98, .425), (0, -1.15, .425)], [(.21, .09), (.185, .075), (.125, .055)], HIDE2, 'jaw', seg=10)
m.ball('jaw', (0, -.98, .485), (.145, .18, .025), HOT, seg=8, rings=4, glow=4)               # fire in the mouth
for i in range(3): m.tube([(.165 - i * .022, -.98 - i * .075, .455), (.17 - i * .022, -1.0 - i * .075, .55)], [.028, .003], IRON, 'jaw', seg=4, metal=True, mirror=True)
m.ball('head', (.16, -1.0, .81), (.080, .062, .066), EYE, seg=8, rings=5, glow=3, mirror=True)
m.ball('head', (.155, -1.058, .81), (.022, .012, .034), '#200a08', seg=6, rings=4, mirror=True)
m.ball('lid_l', (.16, -1.0, .81), (.092, .074, .078), '#6b352b', seg=8, rings=5, mirror=True)
brick('head', (.165, -.96, .895), (.27, .10, .055), DARK, rot=ry(-24), metal=True, mirror=True)          # iron brows, furious
m.ball('head', (0, -.80, .905), (.20, .21, .085), CRUST, seg=8, rings=4, jitter=.012)
m.spike('head', (0, -.86, .95), (0, -.76, 1.10), .055, CRUST, seg=5)
m.tube([(-.16, -1.05, .70), (-.11, -1.12, .73), (-.10, -1.16, .69)], [.006, .016, .005], '#e8a07a', 'head', seg=4)     # scar
# tusks: the left one whole, the right one snapped and capped with brass
m.tube([(.13, -1.0, .47), (.28, -1.10, .46), (.41, -1.20, .58), (.43, -1.27, .78), (.34, -1.32, .97)], [.06, .075, .066, .045, .003], TUSK, 'head', seg=7, metal=True)
m.tube([(-.13, -1.0, .47), (-.28, -1.10, .46), (-.40, -1.19, .57), (-.43, -1.23, .70)], [.06, .075, .064, .056], TUSK, 'head', seg=7, metal=True)
m.tube([(-.41, -1.205, .62), (-.44, -1.24, .75)], [.070, .062], BRASS, 'head', seg=7, metal=True)
m.spike('head', (.17, -1.12, .56), (.225, -1.17, .70), .035, TUSK, seg=5, metal=True, mirror=True)
m.plate('ear_l', [(0, 0), (.09, .05), (.11, .17), (.03, .33), (-.07, .19), (-.07, .06)], .07, HIDE, at=(.19, -.68, .87), rot=ry(48) * rx(14), color2='#d98a5a')
m.plate('ear_r', [(0, 0), (.07, .06), (.03, .13), (.07, .17), (-.01, .25), (-.11, .17), (-.09, .05)], .07, HIDE, at=(-.19, -.68, .87), rot=ry(-48) * rx(14), color2='#d98a5a')
# collar and snapped chain
ring = [(.315 * cos(a), -.62 + .05 * sin(a), .70 + .315 * sin(a)) for a in [2 * pi * i / 14 for i in range(15)]]
m.tube(ring, .044, DARK, 'neck', seg=5, metal=True)
for i in range(7): a = 2 * pi * (i + .5) / 7; m.ball('neck', (.355 * cos(a), -.62 + .05 * sin(a), .70 + .355 * sin(a)), .028, BRASS, seg=5, rings=3, metal=True)
for i in range(5):
    brick('chain1' if i < 2 else 'chain2', (.275 + .007 * i, -.635 - .006 * i, .515 - .068 * i), (.055, .022, .085) if i % 2 else (.022, .055, .085), IRON, metal=True)
# ---- legs
m.tube([(.24, -.32, .72), (.29, -.40, .52), (.30, -.455, .37), (.29, -.41, .23), (.28, -.36, .10)], [.18, .15, .10, .08, .085], HIDE2, ['fleg_l', 'fshin_l'], seg=7, color2=HIDE, mirror=True)
m.tube([(.20, .44, .66), (.25, .52, .50), (.26, .62, .35), (.255, .57, .22), (.25, .51, .10)], [.20, .165, .09, .07, .08], HIDE2, ['bleg_l', 'bshin_l'], seg=7, color2=HIDE, mirror=True)
for b, x, y in (('ffoot_l', .28, -.385), ('bfoot_l', .25, .485)):
    for dx in (-.05, .05): m.tube([(x + dx, y, 0), (x + dx, y + .015, .115)], [(.052, .105), (.040, .070)], IRON, b, seg=6, metal=True, mirror=True)
    for i in range(3): a = pi * (.0 + .5 * i); m.tube([(x + .072 * cos(a), y + .02 + .065 * sin(a), .20), (x + .12 * cos(a), y + .02 + .12 * sin(a), .05)], [.055, .004], CRUST, b, seg=4, mirror=True)
# ---- effect props
for b in ('smoke1', 'smoke2'):
    for d, r in (((0, 0, 0), .11), ((.08, .05, .07), .08), ((-.07, .03, .08), .085)): m.ball(b, Vector((.225, .36, 1.24)) + Vector(d), r, '#6a5f66', seg=6, rings=4, jitter=.015, color2='#a89a9a')
for a, l, r in ((0, .95, .17), (-17, .75, .12), (17, .75, .12)):
    d = rz(a).q @ Vector((0, -1, -.10)); b = Vector((0, -1.10, .50))
    m.tube([b, b + d * l * .3, b + d * l * .65, b + d * l], [.05, r * .8, r, .01], FIRE, 'breath', seg=7, glow=4)
b = Vector((0, -1.10, .53)); m.tube([b, b + Vector((0, -.3, 0)), b + Vector((0, -.72, -.04))], [.04, .11, .01], HOT, 'breath', seg=6, glow=6)
for sx in (1, -1):
    vs = []
    for i in range(8):
        a = math.radians(-8 - 88 * i / 7); w = .085 * (1 - i / 7) + .004
        for rr in (.70 - w, .70 + w): vs.append((sx * .42, -.60 - rr * cos(a), .84 + rr * sin(a)))
    m.raw(vs, [[2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(7)], 'trail', '#ffb45a', glow=3)
m.ball('coal', (0, -1.18, .49), (.10, .09, .08), '#241f26', seg=6, rings=4, jitter=.02); m.ball('coal', (.02, -1.23, .51), .045, FIRE, seg=5, rings=3, glow=3)
m.tube([(.62 * cos(a), -.45 + .62 * sin(a), .04) for a in [2 * pi * i / 15 for i in range(16)]], .045, FIRE, 'ring', seg=5, glow=3)
for i in range(9): a = 2 * pi * i / 9; m.ball('ring', (.74 * cos(a), -.45 + .74 * sin(a), .07 + .05 * (i % 2)), .07 + .03 * (i % 3), CRUST, seg=5, rings=3, jitter=.02)

# ---- motion
LEGS = []
for k, u, l, f, ph in (('fl', 'fleg_l', 'fshin_l', 'ffoot_l', 0), ('fr', 'fleg_r', 'fshin_r', 'ffoot_r', .5), ('bl', 'bleg_l', 'bshin_l', 'bfoot_l', .5), ('br', 'bleg_r', 'bshin_r', 'bfoot_r', 0)):
    h, kn, e = m.bones[u][0], m.bones[l][0], m.bones[l][1]; ax = (e - h).normalized()
    LEGS.append(dict(k=k, u=u, l=l, f=f, phase=ph, bend=(kn - h) - ax * (kn - h).dot(ax)))
def feet(p, off={}, tilt={}, bend={}):
    """off: leg or pair -> (outwards, y, up) from the foot's home place."""
    for g in LEGS:
        k = g['k']; o = off.get(k) or off.get(k[0]) or (0, 0, 0); home = m.bones[g['l']][1]; s = 1 if home.x > 0 else -1; b = bend.get(k[0])
        m.reach(p, g['u'], g['l'], home + Vector((o[0] * s, o[1], o[2])), Vector((b[0] * s, b[1], b[2])) if b else g['bend'], last=g['f'], last_pose=tilt.get(k) or tilt.get(k[0]))
    return p
def life(t, wag=1, n=1):
    return {'tail1': rz(18 * wag * wave(t, 0, 2 * n)) * rx(6 * wave(t, .2, n)), 'tail2': rz(24 * wag * wave(t, -.12, 2 * n)), 'chain1': rx(7 * wave(t, 0, n)) * ry(5 * wave(t, .2, n)), 'chain2': rx(10 * wave(t, -.15, n)),
            'belly': size(1.03 + .03 * wave(t, 0, n))}
def lids(a, b=None): return {'lid_l': size(max(a, .001)), 'lid_r': size(max(a if b is None else b, .001))}
def puff(name, t, a, b, s=1.0):
    k = clamp((t - a) / (b - a)); return {name: move(.10 * k, .22 * k, .55 * k) * size(s * (.35 + 1.2 * k) * smooth((1 - k) * 4))} if 0 < k < 1 else {}

def idle(t):
    b = wave(t); s = bump(t, .55, .62, .74)
    return feet(merge({'body': move(0, 0, -.012 + .010 * b), 'chest': rx(1.5 * b), 'neck': rz(8 * wave(t, .1)) * rx(-3 - 2 * b), 'head': rx(-2 * b + 7 * s) * rz(6 * wave(t, 0)) * ry(3 * wave(t, .2)),
                       'snout': rx(12 * s), 'jaw': rx(-3 - 2 * b - 5 * s), 'ear_l': ry(22 * bump(t, .2, .26, .36)), 'ear_r': ry(-22 * bump(t, .62, .68, .8)), 'mane1': rx(2 * b + 5 * s)}, life(t), lids(1 if .40 < t < .47 else 0)))
def walk(t):
    p = merge({'body': move(0, 0, -.025 + .018 * wave(t, .1, 2)) * ry(4 * wave(t)) * rx(2 * wave(t, .3, 2)), 'chest': rz(5 * wave(t, .25)), 'hips': rz(-6 * wave(t, .25)) * ry(-3 * wave(t)),
               'neck': rx(-7 + 4 * wave(t, .4, 2)) * rz(-4 * wave(t, .25)), 'head': rx(3 * wave(t, .25, 2)) * ry(-4 * wave(t)), 'jaw': rx(-4 + 3 * wave(t, .1, 2)), 'ear_l': ry(10 * wave(t, .1, 2)), 'ear_r': ry(-10 * wave(t, .1, 2)),
               'mane1': rx(4 * wave(t, 0, 2)), 'stack': ry(3 * wave(t, .1))}, life(t))
    return m.step(p, t, LEGS, .42, .10, .6)
RUN = [dict(g, phase=ph) for g, ph in zip(LEGS, (.38, .50, .88, 0))]
def run(t):
    p = merge({'body': move(0, 0, -.045 + .05 * wave(t, .05, 2)) * rx(9 * wave(t, -.10)), 'chest': rx(-6 * wave(t, .1)), 'hips': rx(-9 * wave(t, .05)), 'neck': rx(-14 - 8 * wave(t, -.2)), 'head': rx(-6 - 5 * wave(t, -.25)), 'jaw': rx(-10 + 4 * wave(t)),
               'ear_l': ry(20 + 14 * wave(t, -.2)) * rx(20), 'ear_r': ry(-20 - 14 * wave(t, -.2)) * rx(20), 'mane1': rx(8 + 7 * wave(t, -.3)), 'mane2': rx(6 + 6 * wave(t, -.4))}, life(t, .5))
    p['tail1'] = rx(-25 + 12 * wave(t, -.3)); p['chain1'] = rx(-40 + 18 * wave(t, -.3)); p['chain2'] = rx(-20 + 20 * wave(t, -.45))
    return m.step(p, t, RUN, .56, .17, .42)
def gore(t):
    d = track(t, (0, 0), (.30, 1), (.36, 1), (.48, 0), (1, 0)); u = track(t, (.34, 0), (.50, 1), (.60, .9), (1, 0)); y = track(t, (0, 0), (.30, .13), (.47, -.24), (.62, -.20), (1, 0))
    p = {'body': move(0, y, .035 * d + .02 * u) * rx(-7 * d + 9 * u) * rz(-7 * d + 8 * u), 'chest': rx(-5 * d + 8 * u) * rz(-6 * d + 8 * u), 'neck': rx(-19 * d + 24 * u) * rz(-16 * d + 18 * u), 'head': rx(-20 * d + 26 * u) * rz(-12 * d + 14 * u) * ry(-22 * d + 26 * u),
         'jaw': rx(-6 * d - 14 * u), 'ear_l': ry(28 * d - 24 * u), 'ear_r': ry(-28 * d + 24 * u), 'mane1': rx(-8 * d + 14 * u), 'hips': rx(6 * d - 6 * u)}
    if .38 < t < .66: p['trail'] = size(1 if t < .52 else 1 - ramp(t, .52, .66))
    return feet(merge(p, life(t)), {'fl': (0, -.16 * u, 0), 'fr': (0, 0, .10 * u)})
def charge(t):
    paw = sin(2 * pi * clamp((t - .06) / .34) * 2) if .06 < t < .40 else 0; low = track(t, (0, 0), (.10, 1), (.44, 1.2), (.52, 0), (1, 0))
    rear = track(t, (.44, 0), (.56, 1), (.60, 1), (.655, 0), (1, 0)); slam = track(t, (.60, 0), (.66, 1), (.76, .8), (.90, 0)); y = track(t, (0, 0), (.42, .16), (.50, .16), (.65, -.62), (.78, -.62), (.95, 0), (1, 0))
    air = .20 * bump(t, .48, .57, .655) + .07 * bump(t, .78, .87, .96)
    p = {'root': move(0, y, air), 'body': rx(-6 * low + 26 * rear - 8 * slam) * move(0, 0, -.005 * low - .06 * slam), 'neck': rx(-14 * low + 8 * rear - 7 * slam), 'head': rx(-10 * low + 10 * rear - 8 * slam) * rz(5 * paw), 'jaw': rx(-4 * low - 26 * rear - 6 * slam),
         'hips': rx(6 * low - 8 * rear), 'mane1': rx(12 * rear - 14 * slam), 'mane2': rx(8 * rear - 10 * slam), 'ear_l': ry(30 * low - 20 * rear + 40 * slam), 'ear_r': ry(-30 * low + 20 * rear - 40 * slam)}
    if .62 < t < .92: p['ring'] = move(0, 0, -air) * size(track(t, (.62, .15), (.76, 1.15), (.92, 1.35)) * (1 - ramp(t, .80, .92)))
    pw = 1 if .06 < t < .40 else 0; g = 2 * pi * clamp((t - .06) / .34) * 2
    # root carries the jump: feet are solved in the body's own frame, so root is taken out while solving
    r = p.pop('root'); hop = .05 * bump(t, .78, .87, .96)
    p = feet(merge(p, life(t), puff('smoke1', t, .08, .34), puff('smoke2', t, .26, .52)), {'fr': (0, -.10 * sin(g) * pw - .20 * rear, .09 * max(cos(g + .6), 0) * pw + .42 * rear + hop), 'fl': (0, -.24 * rear, .34 * rear + hop), 'b': (0, .10 * bump(t, .5, .58, .65), hop)}, {'f': rx(35 * rear)})
    p['root'] = r; return p
def breath(t):
    i = track(t, (0, 0), (.32, 1), (.38, 1), (.45, 0), (1, 0)); o = track(t, (.37, 0), (.45, 1), (.78, 1), (.88, 0)); sw = track(t, (.42, -24), (.60, 24), (.76, -14), (.92, 0)) * o; sh = wave(t, 0, 16) * o
    p = {'body': move(0, .12 * i - .10 * o, -.03 * i - .03 * o) * rx(9 * i - 5 * o), 'chest': rx(6 * i - 2 * o) * rz(sw * .25), 'neck': rx(16 * i - 6 * o + sh) * rz(sw * .5), 'head': rx(12 * i + 2 * o + 1.5 * sh) * rz(sw * .7), 'jaw': rx(-4 * i - 34 * o + 2 * sh),
         'snout': rx(14 * o), 'ear_l': ry(-14 * i + 40 * o), 'ear_r': ry(14 * i - 40 * o), 'mane1': rx(-10 * i + 12 * o + 3 * sh), 'mane2': rx(-6 * i + 8 * o - 3 * sh), 'stack': ry(4 * sh)}
    q = life(t); q['belly'] = size(1.03 + .14 * i - .02 * o + .02 * sh)
    if .40 < t < .86: p['breath'] = rx(-6) * size(o * (1 + .16 * wave(t, 0, 11)))
    return feet(merge(p, q, puff('smoke1', t, .20, .50), puff('smoke2', t, .84, .99, .8)), {'f': (.03 * o, 0, 0)})
def hit(t):
    k = bump(t, 0, .25, 1); s = wave(t, 0, 3) * (1 - t)
    return feet(merge({'body': move(0, .10 * k, -.03 * k) * rx(6 * k) * ry(5 * s), 'neck': rx(12 * k) * rz(22 * k), 'head': rx(12 * k) * ry(18 * k), 'jaw': rx(-22 * k), 'ear_l': ry(40 * k), 'ear_r': ry(-40 * k), 'mane1': rx(-14 * k), 'tail1': rx(30 * k)}, lids(1 if .08 < t < .6 else 0)))
def death(t):
    b = track(t, (0, 0), (.18, .55), (.30, .4), (.42, 1), (1, 1)); f = track(t, (.40, 0), (.62, 1), (.69, .93), (.76, 1), (1, 1)); st = wave(t, 0, 3) * (1 - ramp(t, .1, .42)); l = ramp(t, .5, .7)
    p = {'body': move(0, 0, -.16 * b * (1 - f)) * rx(-7 * b * (1 - f)) * ry(5 * st), 'neck': rx(-11 * b + 13 * f) * rz(10 * st), 'head': rx(-10 * b + 14 * f) * rz(8 * st) * ry(-6 * f), 'jaw': rx(-8 * b * (1 - f)), 'ear_l': ry(30 * b), 'ear_r': ry(-35 * b + 60 * f), 'tail1': rx(-30 * f), 'tail2': rx(-20 * f),
         'belly': size(1.05 - .27 * ramp(t, .45, .95)), 'mane1': ry(6 * f), 'chain1': ry(-18 * f), 'chain2': ry(16 * f)}
    k = clamp((t - .66) / .33); sm = {'smoke1': move(-.55 * k, .15 * k, .08 * k) * size(1.1 * (.35 + 1.2 * k) * smooth((1 - k) * 4))} if 0 < k < 1 else {}      # the body lies on its side: up is -X here
    p = feet(merge(p, lids(ramp(t, .5, .75)), sm), {'fl': (-.02 * f, .10 * l, .03 * f), 'fr': (-.16 * l, -.24 * l, .02), 'bl': (.0, .12 * l, .02 * l), 'br': (-.14 * l, -.18 * l, .02)}, {'f': rx(-35 * l), 'b': rx(-25 * l)})
    p['root'] = ry(82 * f) * move(-.42 * f, 0, .385 * f); return p
def sleep(t):
    b = wave(t)
    p = {'body': move(0, 0, -.265 + .012 * b), 'chest': rx(-2 + 1.5 * b), 'neck': rx(-3) * rz(16), 'head': rx(4 + 1.5 * b) * rz(10) * ry(8), 'jaw': rx(-1 - 2 * b), 'ear_l': ry(38), 'ear_r': ry(-38 + 14 * bump(t, .5, .56, .66)), 'snout': rx(3 * b), 'tail1': rx(-50) * rz(50), 'tail2': rz(35),
         'belly': size(.90 + .10 * b), 'mane1': rx(-6 + 3 * b), 'chain1': rx(-62), 'chain2': rx(-20)}
    return feet(merge(p, lids(1)), {'f': (.08, .06, 0), 'b': (.10, -.22, 0)})
def eat(t):
    c = wave(t, 0, 4); up = bump(t, .42, .62, .92); d = 1 - up
    p = {'body': rx(-6 * d) * move(0, 0, -.04 * d), 'chest': rx(-4 * d), 'neck': rx(-9 * d + 12 * up), 'head': rx(-8 * d + 14 * up) * ry(6 * wave(t, 0, 2)), 'jaw': rx(-11 + 9 * c), 'snout': rx(4 * c), 'ear_l': ry(8 * c), 'ear_r': ry(-8 * c), 'mane1': rx(6 * up)}
    p['coal'] = size(track(t, (.10, 0), (.30, 1), (.55, .9), (.70, 0))); return feet(merge(p, life(t)))
def work(t):
    i = bump(t, 0, .22, .42); o = bump(t, .38, .50, .72); s = bump(t, .68, .84, .95)
    p = {'body': move(0, .06 * i - .06 * o, -.02 * o) * rx(5 * i - 5 * o + 5 * s), 'neck': rx(12 * i - 14 * o), 'head': rx(10 * i - 8 * o), 'jaw': rx(-3 - 24 * o), 'ear_l': ry(-10 * i + 24 * o), 'ear_r': ry(10 * i - 24 * o), 'mane1': rx(-6 * i + 8 * o), 'stack': ry(5 * wave(t, 0, 2) * i),
         'breath': size(max(.55 * o * (1 + .15 * wave(t, 0, 9)), .001))}
    q = life(t); q['belly'] = size(1.03 + .11 * i); return feet(merge(p, q, puff('smoke1', t, .12, .50, .8)), {'fr': (0, -.10 * s, .20 * s)}, {'fr': rx(25 * s)})
def carried(t):
    k = wave(t, 0, 2); q = wave(t, .25, 2)
    p = merge({'body': rx(10), 'chest': rx(-8) * rz(5 * k), 'hips': rx(12) * rz(-7 * k), 'neck': rx(-10) * rz(12 * wave(t)), 'head': rx(-8) * rz(12 * wave(t, .1)) * ry(8 * k), 'jaw': rx(-14 + 8 * k), 'ear_l': ry(34 + 10 * k), 'ear_r': ry(-34 + 10 * k)}, life(t, 1.4))
    p = feet(p, {'fl': (.03, -.06 + .16 * k, .02 + .07 * q), 'fr': (.03, -.06 - .16 * k, .02 - .07 * q), 'bl': (.03, .12 - .16 * k, .02 - .07 * q), 'br': (.03, .12 + .16 * k, .02 + .07 * q)}, {'f': rx(-30), 'b': rx(-35)})
    p['root'] = move(0, 0, .42) * ry(8 * wave(t)); return p
def cheer(t):
    # sits up like a circus bear, waves both front hooves over its head and toots smoke from the chimney
    w = wave(t); h = .5 + .5 * wave(t, .25, 2); l = .5 + .5 * w; r = 1 - l
    p = merge({'body': rx(58 + 3 * wave(t, .1, 2)) * move(.04 * w, -.02, .045) * ry(5 * w), 'chest': rx(5), 'neck': rx(-24) * rz(8 * w), 'head': rx(-18 + 9 * h) * ry(13 * w), 'jaw': rx(-24 + 14 * h), 'ear_l': ry(28 * h), 'ear_r': ry(-28 * h), 'mane1': rx(8 * h), 'stack': rx(-26) * ry(6 * w)}, life(t, 1.6))
    for n, a, b in (('smoke1', .02, .48), ('smoke2', .52, .98)):
        k = clamp((t - a) / (b - a))
        if 0 < k < 1: p[n] = move(.05 * k, .62 * k, .30 * k) * size((.35 + 1.2 * k) * smooth((1 - k) * 4))
    p['tail1'] = p['tail1'] * rx(-62)
    return feet(p, {'fl': (.50, .08 - .06 * l, .78 + .42 * l), 'fr': (.50, .08 - .06 * r, .78 + .42 * r), 'b': (.16, -.58, .02)}, {'fl': rx(60) * ry(-40), 'fr': rx(60) * ry(40), 'b': rx(40)}, {'f': (.3, .3, -1), 'b': (.7, -.2, .8)})
def spawn(t):
    z = track(t, (0, 2.6), (.26, 0), (1, 0)) if t > .02 else 2.6; z = 2.6 * (1 - clamp(t / .26) ** 2); sq = bump(t, .25, .32, .52); sh = wave(t, 0, 9) * bump(t, .55, .68, .88); a = 1 - ramp(t, .22, .27)
    p = {'body': move(0, 0, -.19 * sq) * ry(9 * sh), 'chest': ry(5 * sh), 'neck': rx(16 * a - 16 * sq) * ry(-8 * sh), 'head': rx(10 * a - 8 * sq) * ry(-14 * sh) * rz(8 * sh), 'jaw': rx(-20 * a - 10 * sq - 8 * abs(sh)), 'ear_l': ry(-30 * a + 45 * sq + 30 * sh), 'ear_r': ry(30 * a - 45 * sq + 30 * sh),
         'mane1': rx(-14 * a) * ry(9 * sh), 'mane2': ry(-9 * sh), 'stack': ry(8 * sh), 'belly': size(1.03 + .08 * sq)}
    q = life(t); q.pop('belly'); p = feet(merge(p, q, puff('smoke1', t, .30, .66, 1.2), puff('smoke2', t, .62, .95)), {'f': (.03 * sq + .02 * a, -.10 * a, -.02 * a), 'b': (.03 * sq + .02 * a, .10 * a, -.02 * a)}, {'f': rx(20 * a), 'b': rx(-20 * a)})
    p['root'] = move(0, 0, z)
    if .24 < t < .60: p['ring'] = move(0, .5, -z) * size(track(t, (.24, .2), (.42, 1.25), (.60, 1.5)) * (1 - ramp(t, .45, .60)))
    return p

m.clip('idle', 2.8, idle); m.clip('walk', .86, walk, speed=.42 / (.6 * .86)); m.clip('run', .46, run, speed=.56 / (.42 * .46))
m.clip('attack_a', 1.0, gore); m.clip('attack_b', 1.7, charge); m.clip('special', 2.1, breath)
m.clip('hit', .45, hit); m.clip('death', 1.8, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 1.8, eat)
m.clip('work', 1.6, work); m.clip('carried', 1.1, carried); m.clip('cheer', 1.1, cheer); m.clip('spawn', 1.6, spawn)
m.attack('attack_a', 'Tusk gore', 'melee', .46, 1.7, '#ffb45a', effect='push', bone='head', at=(.34, -1.32, .97), about='Hooks low and throws the head up.')
m.attack('attack_b', 'Stamping charge', 'leap', 1.12, 4.5, '#ff6a1c', radius=1.4, effect='stun', bone='ring', at=(0, -.45, .03), about='Paws the ground, leaps in and slams both front hooves down.')
m.attack('special', 'Flame breath', 'cone', [.95, 1.15, 1.35, 1.55], 3.5, '#ff6a1c', damage='fire', radius=1.6, effect='burn', bone='breath', at=(0, -1.12, .50), about='Sweeps fire over everything in front.')
m.done()
