"""Powderbeard: the sapper. A stout dwarf with a forked, singed beard, a powder keg across his back and a huge pickaxe.
One eyebrow is gone, his helmet has a patch: he has been too near to his own work before."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

COAT, TRIM, SKIN, BEARD, SOOT, LEATHER, STEEL, BRASS, WOOD, RED, WHITE = \
    '#2b62c4', '#f0b93a', '#e2a27c', '#e8641c', '#2b2126', '#6e4326', '#b4c0cd', '#d79a35', '#b98146', '#cf2f2b', '#f6efdf'

class Lean(Model):       # thrifty shapes: small things get few sides, spikes are plain cones, small boxes have sharp edges
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def ball(self, bone, at, r, color, seg=10, rings=7, **kw):
        x = max(r) if isinstance(r, tuple) else r; s, g = (5, 3) if x < .036 else (6, 4) if x < .062 else (7, 5) if x < .125 else (9, 6) if x < .2 else (12, 8)
        super().ball(bone, at, r, color, seg=min(seg, s), rings=min(rings, g), **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        x = max(max(r) if isinstance(r, (tuple, list)) else r for r in (radii if isinstance(radii, (tuple, list)) else [radii]))
        n = min(seg, 4 if x < .036 else 5 if x < .05 else 6 if x < .085 else 8 if x < .16 else 14); self.ends = n if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=n, **kw)
    def spike(self, bone, base, tip, r, color, seg=6, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = min(seg, 4 if r < .025 else 5)
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)


m = Lean('powderbeard', 'Powderbeard', height=1.25, side='hero', about='Digs his own way through walls and leaves kegs behind.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, 0, .34), (0, 0, .48), 'root')
m.bone('chest', (0, 0, .50), (0, 0, .76), 'hips')
m.bone('head', (0, -.01, .80), (0, -.02, 1.0), 'chest')
m.bone('goggles', (0, -.205, 1.125), (0, -.30, 1.125), 'head')
m.bone('brow', (0, -.21, 1.0), (0, -.27, 1.0), 'head')
m.bone('lids', (0, -.17, .965), (0, -.22, .965), 'head', hidden=True)
m.bone('beard', (0, -.16, .86), (0, -.29, .62), 'head')
m.bones_lr('braid', (.08, -.29, .60), (.11, -.31, .44), 'beard')
m.bones_lr('tip', (.11, -.31, .44), (.13, -.30, .27), 'braid')
m.bone('keg', (0, .37, .70), (0, .37, .85), 'chest')
m.bone('fuse', (.10, .37, .89), (.14, .40, 1.03), 'keg')
m.bone('satchel', (.30, .06, .46), (.33, .06, .30), 'hips')
m.bones_lr('arm', (.27, .0, .70), (.39, .01, .525), 'chest')
m.bones_lr('fore', (.39, .01, .525), (.41, -.08, .34), 'arm')
m.bones_lr('hand', (.41, -.08, .34), (.41, -.10, .26), 'fore')
m.bones_lr('leg', (.13, .0, .33), (.145, -.035, .20), 'hips')
m.bones_lr('shin', (.145, -.035, .20), (.145, .01, .07), 'leg')
m.bones_lr('foot', (.145, .01, .07), (.145, -.14, .05), 'shin')
PALM = Vector((.41, -.09, .305)); PALMR = Vector((-.41, -.09, .305))
m.bone('pick', PALMR, PALMR + Vector((0, 0, .3)), 'hand_r')
m.bone('bomb', PALM, PALM + Vector((0, 0, .1)), 'hand_l', hidden=True)
m.bone('mug', PALM, PALM + Vector((0, 0, .1)), 'hand_l', hidden=True)
m.bone('spark', (0, -.62, .60), (0, -.62, .7), 'root', hidden=True)
m.bone('blast', (0, -.62, .22), (0, -.62, .4), 'root', hidden=True)
m.bone('smoke', (0, 0, .1), (0, 0, .4), 'root', hidden=True)
m.bone('trail', (-.06, -.1, .66), (-.06, -.1, .9), 'root', hidden=True)


def ring(bone, at, R, r, color, axis='z', n=10, seg=5, **kw):
    at = Vector(at); f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
    m.tube([at + Vector(f(2 * pi * i / n)) * R for i in range(n + 1)], r, color, bone, seg=seg, cap=False, **kw)


def star(bone, at, r, color, rot=None, n=5, inner=.45, thick=.02, **kw):
    q = rot.q if rot else Quaternion(); k = lambda i: r * (1 if i % 2 == 0 else inner); N = 2 * n
    v = [(k(i) * sin(-pi * i / n), 0, k(i) * cos(pi * i / n)) for i in range(N)] + [(0, -thick / 2, 0), (0, thick / 2, 0)]
    m.raw([Vector(at) + q @ Vector(p) for p in v], [[(i + 1) % N, i, N] if False else [N, i, (i + 1) % N] for i in range(N)] + [[N + 1, (i + 1) % N, i] for i in range(N)], bone, color, **kw)


# ---- legs and boots
m.tube([(.12, .0, .36), (.145, -.03, .21), (.145, .0, .12)], [.115, .115, .10], '#5b3a2a', ['leg_l', 'shin_l'], mirror=True)
m.tube([(.145, .01, .20), (.145, .01, .15), (.145, .01, .05)], [.125, .11, .10], LEATHER, 'shin_l', seg=8, mirror=True)
m.ball('foot_l', (.15, -.06, .072), (.105, .17, .07), LEATHER, seg=10, rings=6, mirror=True)
m.ball('foot_l', (.15, -.16, .066), (.095, .085, .062), STEEL, seg=8, rings=5, metal=True, mirror=True)
m.box('foot_l', (.15, -.05, .014), (.20, .30, .028), SOOT, mirror=True)
# ---- coat: body, skirt with gold hem, belt
m.tube([(0, .0, .32), (0, -.01, .42), (0, -.01, .54), (0, 0, .65), (0, 0, .75), (0, 0, .84)], [(.25, .22), (.295, .265), (.305, .275), (.30, .25), (.235, .195), (.12, .12)], COAT,
       ['hips', 'chest'], seg=14)
m.lathe('hips', (0, 0, 0), [(.335, .215), (.34, .245), (.30, .42)], COAT, seg=14, squash=.92)
m.lathe('hips', (0, 0, 0), [(.340, .208), (.352, .214), (.345, .258)], TRIM, seg=14, squash=.92)
m.lathe('hips', (0, 0, 0), [(.318, .430), (.318, .488)], LEATHER, seg=14, squash=.92)
m.box('hips', (0, -.30, .46), (.13, .04, .10), BRASS, metal=True)
m.box('hips', (0, -.322, .46), (.07, .02, .05), SOOT)
m.tube([(0, -.285, .70), (0, -.30, .56), (0, -.30, .50)], [(.075, .02), (.07, .02), (.07, .02)], TRIM, 'chest', seg=6)     # front stripe
m.lathe('chest', (0, 0, .755), [(.22, 0), (.235, .03), (.20, .07), (.13, .08)], '#e9ddc6', seg=12, squash=.85)              # wool collar
for x in (-1, 1):       # straps of the keg
    m.tube([(x * .20, .20, .60), (x * .20, .10, .77), (x * .19, -.10, .78), (x * .17, -.255, .66), (x * .19, -.27, .50), (x * .27, -.05, .47)], [(.028, .014)] * 6, LEATHER, 'chest', seg=5)
# satchel with sticks, and little bombs on the belt at the other side
m.box('satchel', (.335, .05, .36), (.11, .19, .16), '#8a5a30'); m.box('satchel', (.345, .05, .42), (.12, .20, .05), LEATHER)
for i, y in enumerate((-.01, .05, .11)): m.tube([(.33, y, .40), (.33 + .01 * i, y, .52)], .024, RED, 'satchel', seg=6); m.spike('satchel', (.33, y, .52), (.345, y - .01, .56), .007, WHITE, seg=4)
for a in (200, 226):
    c = Vector((.36 * cos(math.radians(a)), .33 * sin(math.radians(a)), .40)); m.ball('hips', c, .058, SOOT, seg=8, rings=6); m.spike('hips', c + Vector((0, 0, .05)), c + Vector((0, 0, .10)), .014, BRASS, seg=5)

# ---- arms: puffed blue sleeves with gold cuffs, bare forearms, leather gloves
m.ball('arm_l', (.275, .0, .695), (.115, .115, .105), COAT, seg=10, rings=6, mirror=True)
m.tube([(.27, 0, .71), (.33, .005, .61), (.385, .01, .54)], [.10, .105, .095], COAT, 'arm_l', mirror=True)
m.tube([(.375, .012, .555), (.395, .0, .515)], [.105, .10], TRIM, 'arm_l', mirror=True)
m.tube([(.385, .01, .54), (.40, -.03, .45), (.41, -.07, .37)], [.07, .075, .065], SKIN, 'fore_l', mirror=True)
m.tube([(.405, -.05, .42), (.41, -.075, .355)], [.09, .075], LEATHER, 'fore_l', mirror=True)
m.ball('hand_l', (.41, -.09, .305), (.078, .085, .075), '#8a5a30', seg=8, rings=6, mirror=True)
for i in range(3): m.box('hand_l', (.415, -.148, .345 - i * .038), (.095, .05, .033), LEATHER, mirror=True)
m.ball('hand_l', (.345, -.115, .33), (.028, .045, .028), LEATHER, seg=6, rings=4, mirror=True)

# ---- head
m.ball('head', (0, -.03, .925), (.185, .18, .175), SKIN, seg=12, rings=8)
m.ball('head', (.095, -.165, .905), (.06, .045, .045), '#e58a6e', seg=8, rings=5, mirror=True)                               # cheeks
m.ball('head', (.185, -.01, .93), (.035, .05, .06), SKIN, seg=6, rings=5, mirror=True)
m.ball('head', (0, -.235, .915), (.062, .065, .055), '#d8705a', seg=8, rings=6)                                              # nose
m.ball('head', (.076, -.178, .980), (.054, .042, .054), '#fffaf0', seg=8, rings=6, mirror=True)
for x in (.066, -.066): m.ball('head', (x * 1.05, -.217, .977), (.024, .012, .030), '#23150f', seg=6, rings=4)
m.ball('lids', (.076, -.182, .980), (.060, .048, .060), '#cf8d68', seg=8, rings=6, mirror=True)
m.tube([(-.020, -.222, 1.012), (-.080, -.232, 1.046), (-.155, -.180, 1.020)], [.022, .033, .012], BEARD, 'brow', seg=6)      # the good brow
for x in (.05, .085, .11): m.spike('brow', (x, -.205, 1.026), (x + .014, -.232, 1.056), .012, SOOT, seg=4)                   # the burnt one
m.ball('head', (.12, -.168, .925), (.035, .025, .022), SOOT, seg=6, rings=4)                                                 # soot on the cheek
# beard: broad mass, two braids with rings, burnt tips
m.tube([(0, -.10, .885), (0, -.185, .845), (0, -.27, .74), (0, -.305, .62), (0, -.30, .53)], [(.17, .10), (.205, .105), (.205, .085), (.165, .07), (.10, .05)], BEARD, ['head', 'beard', 'beard'], seg=12, color2='#f58a34')
m.tube([(.06, -.262, .83), (.075, -.355, .72), (.075, -.375, .60)], [(.022, .012), (.03, .016), (.012, .01)], '#ff9a45', 'beard', seg=4, mirror=True)
m.tube([(.175, -.02, 1.0), (.18, -.05, .90), (.15, -.12, .82)], [.035, .055, .06], BEARD, 'head', seg=6, mirror=True)        # sideburns
m.tube([(.015, -.245, .872), (.085, -.270, .848), (.165, -.245, .862), (.225, -.205, .915)], [.036, .045, .032, .006], '#f58a34', 'head', seg=6, mirror=True)   # moustache
m.ball('head', (0, -.238, .832), (.05, .018, .018), '#5a1f1a', seg=8, rings=4)                                               # mouth
m.tube([(.07, -.30, .62), (.095, -.325, .54), (.11, -.32, .44)], [.075, .075, .055], BEARD, ['beard', 'braid_l'], seg=7, mirror=True)
m.tube([(.108, -.322, .475), (.112, -.32, .43)], [.068, .066], BRASS, 'braid_l', seg=8, metal=True, mirror=True)
m.tube([(.11, -.315, .44), (.125, -.32, .36), (.135, -.31, .29)], [.052, .062, .034], BEARD, 'tip_l', seg=7, mirror=True)
m.spike('tip_l', (.132, -.313, .31), (.15, -.30, .215), .042, SOOT, seg=7, mirror=True)
m.tube([(0, .125, 1.06), (0, .150, .95), (0, .165, .84)], [(.15, .05), (.155, .06), (.11, .035)], BEARD, 'head', seg=7)        # hair in the neck
# helmet: steel pot with a gold comb, brim, and a riveted patch
m.lathe('head', (0, -.015, 1.045), [(.240, 0), (.245, .015), (.205, .035), (.19, .10), (.135, .165), (.05, .195)], STEEL, seg=12, metal=True)
m.tube([(0, -.21, 1.10), (0, -.165, 1.18), (0, -.07, 1.245), (0, .05, 1.245), (0, .14, 1.18), (0, .185, 1.09)], [(.026, .02)] * 6, TRIM, 'head', seg=6)
m.box('head', (.125, .03, 1.175), (.09, .11, .03), RED, rot=ry(40))
m.tube([(-.20, .06, 1.115), (-.205, -.10, 1.115), (-.12, -.20, 1.125)], [(.012, .022)] * 3, LEATHER, 'head', seg=5); m.tube([(.20, .06, 1.115), (.205, -.10, 1.115), (.12, -.20, 1.125)], [(.012, .022)] * 3, LEATHER, 'head', seg=5)
# goggles
m.lathe('goggles', (.078, -.185, 1.125), [(.068, 0), (.074, .06), (.060, .068)], BRASS, seg=10, rot=rx(-90), metal=True, mirror=True)
m.ball('goggles', (.078, -.250, 1.125), (.056, .022, .056), '#59d8f0', seg=8, rings=4, glow=1.4, mirror=True)
m.box('goggles', (0, -.225, 1.125), (.05, .03, .03), LEATHER)


# ---- the keg across the back, and (in the special it rolls over his head)
def keg(b):
    c = (0, .37, .70); q = ry(90)
    m.lathe(b, c, [(.150, -.27), (.186, -.13), (.198, 0), (.186, .13), (.150, .27)], WOOD, seg=11, rot=q, jitter=0)
    for h in (-.20, -.075, .075, .20):
        r = .176 if abs(h) > .1 else .199; m.tube([(h - .022, .37, .70), (h + .022, .37, .70)], [r + .006 - .010 * (h > .1), r + .006 - .010 * (h < -.1)], '#596472', b, seg=11, cap=False, up=(0, 1, 0), metal=True)
    for s in (-1, 1):
        m.lathe(b, (s * .27, .37, .70), [(.137, .008 * s)], RED, seg=11, rot=q)
        star(b, (s * .287, .37, .70), .095, WHITE, rot=rz(90), n=4, inner=.35, thick=.03)
    m.lathe(b, (.10, .37, .875), [(.035, 0), (.030, .035)], SOOT, seg=6)
keg('keg')
m.tube([(.10, .37, .90), (.13, .38, .96), (.11, .41, 1.01), (.16, .43, 1.05)], .013, WHITE, 'fuse', seg=5)
ring('keg', (-.12, .40, .905), .055, .016, '#e8d9b0', axis='z', n=8)           # coil of cord

# ---- pickaxe: point to one side, adze to the other
g = PALMR; P = lambda y, z: (g.x, g.y + y, g.z + z)
m.tube([P(0, -.24), P(0, .2), P(0, .66)], [.026, .024, .030], WOOD, 'pick', seg=7)
m.tube([P(0, -.10), P(0, .12)], .031, RED, 'pick', seg=7); m.tube([P(0, -.26), P(0, -.21)], .036, BRASS, 'pick', seg=7, metal=True)
m.tube([P(-.40, .44), P(-.27, .545), P(-.10, .60), P(.06, .605)], [.006, .038, .055, .055], STEEL, 'pick', seg=6, metal=True)
m.tube([P(.05, .605), P(.20, .575), P(.33, .50)], [(.055, .05), (.065, .032), (.095, .008)], STEEL, 'pick', seg=6, metal=True)
m.box('pick', P(0, .605), (.12, .13, .13), BRASS, metal=True)

# ---- props
c = PALM + Vector((0, -.05, .09)); m.ball('bomb', c, .105, SOOT, seg=10, rings=7); m.lathe('bomb', c + Vector((0, 0, .085)), [(.04, 0), (.036, .04)], BRASS, seg=7, metal=True)
star('bomb', c + Vector((0, -.10, 0)), .05, WHITE, n=4, inner=.35)
m.tube([c + Vector((0, 0, .12)), c + Vector((.02, 0, .17)), c + Vector((.05, 0, .20))], .011, WHITE, 'bomb', seg=5)
star('bomb', c + Vector((.055, 0, .22)), .055, '#ffd24a', n=5, glow=5, thick=.05)
c = PALM + Vector((-.02, -.06, .02)); m.lathe('mug', c, [(.062, -.07), (.068, -.06), (.062, .07), (.05, .08)], WOOD, seg=9); m.ball('mug', c + Vector((0, 0, .085)), (.066, .066, .032), WHITE, seg=8, rings=4)
m.lathe('mug', c, [(.068, .02), (.070, .025), (.069, .045), (.064, .05)], BRASS, seg=9, metal=True)
star('spark', (0, -.62, .60), .10, '#ffd24a', n=6, glow=5, thick=.07); star('spark', (0, -.62, .60), .07, '#ff8a2a', rot=rz(90), n=5, glow=5, thick=.07)
for i in range(9):
    a = i * 2.399; e = (.2, .75, 1.25)[i % 3]; d = Vector((cos(a) * cos(e), sin(a) * cos(e), sin(e)))
    m.spike('blast', Vector((0, -.62, .22)) + d * .2, Vector((0, -.62, .22)) + d * (.62 + .1 * (i % 2)), .13, '#ffb02e' if i % 2 else '#ff6a1f', seg=5, glow=4)
m.ball('blast', (0, -.62, .24), .27, '#ffe48a', seg=8, rings=6, glow=5)
for i in range(7):
    a = i * 2 * pi / 7; m.ball('smoke', (.32 * cos(a), .32 * sin(a), .17 + .14 * (i % 3)), .19 + .04 * (i % 2), ('#8d8790', '#a59fa6', '#6f6972')[i % 3], seg=7, rings=4, jitter=.03)
A = lambda d, r: (-.06, -.1 - r * sin(math.radians(d)), .66 + r * cos(math.radians(d)))
m.tube([A(d, .86) for d in (-25, 0, 25, 50, 75, 100, 118)], [(.008, .01), (.012, .04), (.014, .075), (.016, .11), (.016, .13), (.014, .11), (.008, .03)], '#ffe9b0', 'trail', seg=6, glow=2)

# ---- animation: a state of named channels, keyed; hands are given in the chest's frame
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5)]
O = (0, 0, 0)
BASE = dict(rt=O, rr=O, hip=O, hr=O, ch=O, hd=O, rh=(-.42, -.18, .43), rw=(-10, -8, 38), lh=(.37, -.20, .47), lw=(20, 0, -20), grip=0, gs=.24, fl=O, fr=O, tl=0, tr=0,
            ll=(0, 0), lr=(0, 0), free=0, gog=0, lids=0, brow=0, kegs=1, fuse=0)
E = lambda a: rx(a[0]) * ry(a[1]) * rz(a[2])


def keys(t, *ks, base=BASE):
    out = dict(base)
    for c in {c for _, k in ks for c in k}:
        pts = [(T, k[c]) for T, k in ks if c in k]
        if pts[0][0] > 0: pts = [(0, base[c])] + pts
        if pts[-1][0] < 1: pts.append((1, base[c]))
        out[c] = track(t, *pts)
    return out


def build(s, o, gait=None):
    """s: the state now, o: the state a moment ago; beard, keg and satchel follow late."""
    p = {'root': move(*s['rt']) * E(s['rr']), 'hips': move(*s['hip']) * E(s['hr']), 'chest': E(s['ch']), 'head': E(s['hd'])}
    tilt = lambda q: q['rr'][0] + q['hr'][0] + q['ch'][0] + q['hd'][0]
    turn = lambda q: q['rr'][2] + q['hr'][2] + q['ch'][2] + q['hd'][2]
    dv = (s['hip'][2] + s['rt'][2]) - (o['hip'][2] + o['rt'][2]); a = tilt(s); late = a - tilt(o); side = turn(s) - turn(o)
    b = clamp((-.45 * min(a, 0) if s['free'] == 0 else 0) - .35 * late - 260 * dv, -5, 60); w = clamp(-.5 * side, -25, 25)
    p['beard'] = rx(max(.5 * b, -.95 * s['hd'][0])) * rz(w * .5) * ry(-w * .3); p['braid_l'] = p['braid_r'] = rx(.4 * b) * ry(-w * .5); p['tip_l'] = p['tip_r'] = rx(.35 * b) * ry(-w * .7)
    for _ in range(20):       # the beard lies on the floor, it does not go through
        if min(m.point(p, 'tip_l', (.15, -.30, .215)).z, m.point(p, 'tip_r', (-.15, -.30, .215)).z) > .05: break
        p['beard'] = rx(6) * p['beard']; p['braid_l'] = rx(6) * p['braid_l']; p['braid_r'] = rx(6) * p['braid_r']
    p['keg'] = rx(clamp(.15 * late, -8, 8)) * ry(clamp(w * .2, -6, 6)) * move(0, 0, clamp(-.5 * dv, -.03, .03)) * size(s['kegs'])
    p['fuse'] = rx(-late * .4) * ry(w); p['satchel'] = rx(-late * .3) * ry(clamp(200 * -dv, 0, 25))
    p['goggles'] = move(0, -.022 * s['gog'], -.145 * s['gog']) * rx(24 * (1 - s['gog'])); p['brow'] = move(0, 0, .02 * s['brow']) * ry(6 * s['brow'])
    if s['lids'] > .02: p['lids'] = size(s['lids'])
    if s['free'] > 0:
        for n, k in (('l', s['ll']), ('r', s['lr'])): p['leg_' + n], p['shin_' + n] = rx(k[0]), rx(k[1])
    elif gait: m.step(p, gait[0], LEGS, *gait[1:])
    else:
        for g_, f, tl in ((LEGS[0], s['fl'], s['tl']), (LEGS[1], s['fr'], s['tr'])): m.reach(p, g_['u'], g_['l'], m.bones[g_['l']][1] + Vector(f), last=g_['f'], last_pose=rx(tl))
    D = m.deltas(p, 'chest')['chest']; Q = D.to_quaternion()
    q = Q @ E(s['rw']).q; wr = m.bones['hand_r'][0]
    m.reach(p, 'arm_r', 'fore_r', D @ Vector(s['rh']) - q @ (PALMR - wr), (-.7, .6, -.5), last='hand_r', last_pose=Pose(q))
    ql = Q @ E(s['lw']).q; at = D @ Vector(s['lh'])
    if s['grip'] > 0: at = at.lerp(m.point(p, 'pick', PALMR + Vector((0, 0, s['gs']))), s['grip']); ql = ql.slerp(q @ rz(180).q, s['grip'])
    m.reach(p, 'arm_l', 'fore_l', at - ql @ (PALM - m.bones['hand_l'][0]), (.7, .6, -.5), last='hand_l', last_pose=Pose(ql))
    return p


def clip(name, secs, fn, gait=None, extra=None, speed=None):
    lag = .08 / secs; loop = name in LOOPS
    def f(t):
        p = build(fn(t), fn((t - lag) % 1 if loop else max(0, t - lag)), (t, *gait) if gait else None)
        return merge(p, extra(t)) if extra else p
    m.clip(name, secs, f, speed)


def add(s, **kw):
    s = dict(s)
    for k, v in kw.items(): s[k] = tuple(a + b for a, b in zip(s[k], v)) if isinstance(v, tuple) else s[k] + v
    return s


def idle(t):
    b = wave(t); return add(BASE, hip=(.012 * wave(t, .25), 0, -.008 + .006 * b), ch=(2.5 * b, 1.5 * wave(t, .25), 0), hd=(-2 * b, 0, 11 * wave(t, .1)), rh=(0, 0, .012 * b),
                            rw=(3 * b, 0, 0), lids=bump(t, .55, .59, .63) + bump(t, .66, .70, .74), brow=bump(t, .3, .45, .7))
def walk(t):
    return add(BASE, hip=(.02 * wave(t, .05), 0, -.022 + .016 * wave(t, .1, 2)), hr=(-7, 5 * wave(t), 7 * wave(t, .25)), ch=(1.5 * wave(t, 0, 2), -4 * wave(t), -11 * wave(t, .25)), hd=(5, 0, 5 * wave(t, .25)),
               rh=(.12, -.09, .20 + .012 * wave(t, .2, 2)), rw=(68, -4, -30), lh=(.03, .06 + .15 * wave(t, .25), -.05), lw=(-10, 0, 10))
def run(t):
    return add(BASE, hip=(0, 0, -.02 + .035 * wave(t, .1, 2)), hr=(-17, 5 * wave(t), 9 * wave(t, .25)), ch=(-4 + 3 * wave(t, 0, 2), -4 * wave(t), -14 * wave(t, .25)), hd=(16, 0, 6 * wave(t, .25)), rh=(-.02, -.06, .36 + .03 * wave(t, .2, 2)), rw=(6 + 7 * wave(t, .3, 2), -16, 22),
               lh=(.03, .02 + .22 * wave(t, .25), .02), lw=(20, 0, 10), brow=-1)

def swing(t):
    f = keys(t, (.13, dict(grip=1)), (.16, dict(ch=(-6, 0, 8), hd=(4, 0, -6))),
             (.34, dict(hip=(0, .06, -.02), hr=(8, 0, -8), ch=(20, 0, -14), hd=(-14, 0, 14), rh=(-.10, -.24, .96), rw=(26, -4, 0), gs=-.14, brow=1.2, fl=O)),
             (.40, dict(fl=(0, -.09, .07))), (.42, dict(hip=(0, -.02, .03), ch=(6, 0, -6), rw=(6, 0, 0), rh=(-.10, -.32, .90))),
             (.49, dict(hip=(0, -.12, -.075), hr=(-16, 0, 6), ch=(-38, 0, 8), hd=(26, 0, -6), rh=(-.10, -.33, .50), rw=(-24, 0, 0), gs=-.14, fl=(0, -.16, 0), brow=-1.5)),
             (.60, dict(hip=(0, -.12, -.09), hr=(-16, 0, 6), ch=(-40, 0, 8), rh=(-.10, -.33, .49), rw=(-25, 0, 0))),
             (.66, dict(hip=(0, -.06, -.09), ch=(-30, 0, 5), rw=(-28, 0, 0), hd=(20, 6, 0))), (.74, dict(hip=(0, .03, -.05), hr=(4, 0, 0), ch=(4, 0, -4), rh=(-.18, -.30, .60), rw=(-34, -8, 10), grip=1, gs=.0, fl=(0, -.16, 0))),
             (.84, dict(fl=(0, -.07, .05), grip=.4)), (.92, dict(grip=0, fl=O)))
    return f
def swing_fx(t): k = bump(t, .41, .50, .60); return {'trail': size(k) * rx(track(t, (.40, 25), (.50, -10), (.6, -22)))} if k > .02 else {}
clip('attack_a', 1.2, swing, extra=swing_fx)

def throw(t):
    return keys(t, (.14, dict(lh=(.36, .06, .40), ch=(0, 0, 14), hd=(-6, 0, 18), lw=(0, 0, 0))), (.30, dict(lh=(.12, -.36, .70), lw=(0, 0, 0), ch=(4, 0, -4), hd=(-4, 0, -14), brow=1.5)),
                (.38, dict(lh=(.12, -.36, .72), hd=(-8, 0, -14), ch=(4, 0, -2))),
                (.52, dict(lh=(.44, .17, .94), lw=(40, 0, 0), hip=(.02, .07, -.03), hr=(6, 0, 12), ch=(16, 0, 30), hd=(-8, 0, -36), rh=(-.38, -.30, .52), brow=-1, fr=O, fl=(0, -.03, .10))),
                (.60, dict(lh=(.24, -.33, .88), lw=(-30, 0, 0), hip=(0, -.10, -.03), hr=(-12, 0, -10), ch=(-18, 0, -28), hd=(18, 0, 26), rh=(-.44, .06, .48), fl=(0, -.17, 0))),
                (.72, dict(lh=(.02, -.34, .46), lw=(-60, 0, -20), hip=(0, -.10, -.06), ch=(-28, 0, -34), hr=(-12, 0, -10), fl=(0, -.17, 0))), (.86, dict(fl=(0, -.07, .05))), (.94, dict(fl=O)))
def throw_fx(t): return {'bomb': size(ramp(t, .10, .17)) * ry(3 * wave(t, 0, 9))} if .1 < t < .60 else {}
clip('attack_b', 1.25, throw, extra=throw_fx)

# powder keg: bows, the keg rolls over his head and lands upright; he lights it, turns away, ducks, boom
KEG = [(.17, (0, .37, .70, 0, 0)), (.25, (0, .02, 1.22, -90, 0)), (.33, (0, -.52, .62, -180, 60)), (.37, (0, -.62, .275, -180, 90)), (.405, (0, -.62, .36, -180, 96)), (.44, (0, -.62, .275, -180, 90))]
def kegtrick(t):
    return keys(t, (.10, dict(hip=(0, .03, -.05), hr=(6, 0, 0), ch=(12, 0, 0))), (.20, dict(hip=(0, .10, -.05), hr=(-30, 0, 0), ch=(-40, 0, 0), hd=(8, 0, 0), lh=(.36, .02, .42), rh=(-.42, -.10, .40), rw=(40, -10, 38))),
                (.27, dict(hip=(0, .10, -.06), hr=(-30, 0, 0), ch=(-38, 0, 0), hd=(22, 0, 0))), (.40, dict(hip=(0, 0, 0), hr=(0, 0, 0), ch=(-6, 0, 0), hd=(-4, 0, 0), rw=BASE['rw'], rh=BASE['rh'], lh=(.34, -.32, .66), brow=1.5)),
                (.48, dict(hip=(0, -.05, -.03), hr=(-12, 0, -4), ch=(-24, 0, -14), hd=(10, 0, 6), lh=(.12, -.37, .72), lw=(-20, 0, 0), gog=0)), (.53, dict(lh=(.12, -.37, .72), ch=(-24, 0, -14), hr=(-12, 0, -4))),
                (.63, dict(hip=(0, .14, -.10), hr=(-8, 0, 60), ch=(-22, 0, 34), hd=(-14, 0, 10), lh=(.25, -.14, .93), lw=(150, 0, 0), rh=(-.36, -.24, .52), rw=(14, -18, 0), gog=1, lids=1, fr=(.02, .10, 0), fl=(0, .13, 0), brow=-1)),
                (.70, dict(hip=(0, .14, -.11), hr=(-8, 0, 60), ch=(-24, 0, 34), hd=(-16, 0, 10), lh=(.25, -.14, .93), rh=(-.36, -.24, .52))),
                (.75, dict(hip=(0, .22, -.03), hr=(-22, 0, 50), ch=(-26, 0, 30), hd=(20, 0, 0), lh=(.42, -.18, .82), rh=(-.42, -.2, .62), fr=(.02, .10, 0), fl=(0, .13, .05))),
                (.86, dict(hip=(0, .10, -.03), hr=(0, 0, 10), ch=(4, 0, 0), hd=(-4, 14, -8), gog=.9, lids=.0, lh=(.40, -.22, .50), brow=2, fr=O, fl=O)), (.93, dict(hd=(-4, -14, 8), gog=0, hip=O)))
def kegtrick_s(t): s = kegtrick(t); s['kegs'] = 1 if t < .72 else .001 if t < .84 else track(t, (.84, .001), (.91, 1.15), (.96, 1)); return s
def keg_fx(t):
    out = {}
    if .52 < t < .72: out['spark'] = size(1 + .35 * wave(t, 0, 25)) * ry(900 * t)
    if t >= .705: out['blast'] = size(1.5 * bump(t, .70, .75, .86)); out['smoke'] = move(0, -.62, .1 + .5 * ramp(t, .74, 1)) * size(1.25 * bump(t, .72, .82, 1))
    return {k: v for k, v in out.items() if v.s.x > .01}
def keg_free(t):       # between .17 and .72 the keg goes its own way: its pose in the room, turned back into the chest's frame
    lag = .08 / 2.5; s = kegtrick_s(t); p = build(s, kegtrick_s(max(0, t - lag)))
    if .17 <= t < .72:
        x, y, z, a, b = track(t, *KEG); w = ramp(t, .6, .72); D = m.deltas(p, 'chest')['chest']; h = m.bones['keg'][0]
        p['keg'] = Pose(D.to_quaternion().inverted() @ (rx(a) * ry(b)).q, D.inverted() @ Vector((x, y, z + .05 * w)) - h) * size(1 + .10 * w * (1 + wave(t, 0, 30)))
    return merge(p, keg_fx(t))
m.clip('special', 2.5, keg_free)

clip('hit', .5, lambda t: keys(t, (.22, dict(hip=(0, .09, -.03), hr=(10, 0, -8), ch=(20, 0, -14), hd=(20, -12, -14), lh=(.42, -.30, .74), rh=(-.44, -.10, .60), rw=(16, -24, 38), lids=1, fl=(0, -.03, .05), brow=2)),
                               (.5, dict(hip=(0, .07, -.05), hr=(-4, 0, 0), ch=(-10, 0, -4), hd=(-6, 6, 0), fl=O, lids=.3))))

def death(t):
    s = keys(t, (.16, dict(hip=(0, .05, -.02), ch=(18, 0, 10), hd=(16, 10, 0), lh=(.40, -.30, .78), lids=.3, brow=2, rr=O, rt=O)), (.32, dict(hip=(0, 0, -.06), ch=(-6, 0, -8), hd=(-14, -10, 0), lh=(.34, -.24, .50), rr=(4, 0, 0), ll=(0, 0), lr=(0, 0))), (.42, dict(rr=(-36, 0, 3), rt=(0, .10, .06), ll=(4, -10), lr=(14, -24))),
             (.52, dict(rr=(-86, 0, 6), rt=(0, .38, .32), ch=(8, 0, 0), hd=(26, 0, 0), lh=(.42, -.10, .98), lw=(170, 0, 0), rh=(-.46, -.22, .72), rw=(0, -14, 90), ll=(-6, -6), lr=(10, -30), hip=O, lids=1)),
             (.60, dict(rr=(-80, 0, 7), rt=(0, .38, .37), ll=(-14, -40), lr=(-4, -50))), (.68, dict(rr=(-87, 0, 7), rt=(0, .38, .31), ch=(3, 0, 0), hd=(16, 0, 24), ll=(-4, -8), lr=(-2, -14))),
             (1, dict(rr=(-87, 0, 7), rt=(0, .38, .31), hip=O, ch=(3, 0, 0), hd=(16, 0, 24), lh=(.46, -.12, .96), lw=(170, 0, 0), rh=(-.46, -.22, .72), rw=(0, -14, 90), ll=(-4, -8), lr=(-2, -14), lids=1, brow=0)))
    s['free'] = 1 if t > .3 else 0; return s
clip('death', 1.5, death, extra=lambda t: {'keg': move(0, 0, 0) * rx(0) * ry(track(t, (.5, 0), (.6, 9), (.7, -5), (.8, 0), (1, 0)))})

def sleep(t):
    b = wave(t); return add(BASE, hip=(0, .10, -.155), hr=(12, 0, 0), ch=(4 + 2.5 * b, 0, 0), hd=(-30 + 4 * b, 6, 10), fl=(.07, -.17, .035), fr=(-.07, -.15, .035), tl=62, tr=52, rh=(-.02, .0, -.175), rw=(-98 - 2.5 * b, 0, 90), lh=(-.20, -.12, .03), gog=1, lids=1)
clip('sleep', 3.2, sleep)

def eat(t):
    k = keys(t, (.18, dict(lh=(.17, -.30, .76), lw=(-10, 0, 0))), (.30, dict(lh=(.08, -.31, .86), lw=(62, 0, -10), ch=(10, 0, 0), hd=(20, 0, 0), lids=1, brow=1)), (.62, dict(lh=(.08, -.31, .87), lw=(80, 0, -10), ch=(14, 0, 0), hd=(24, 0, 0), lids=1)),
             (.76, dict(lh=(.24, -.33, .62), lw=(0, 0, 0), ch=(-4, 0, 0), hd=(-8, 0, 0), lids=0, hip=(0, 0, -.03))), (.84, dict(hd=(6, 0, 12), hip=(0, 0, 0), ch=(5, 0, 0))), base=dict(BASE, lh=(.26, -.33, .60), lw=(0, 0, 0)))
    return add(k, hd=(1.5 * wave(t, 0, 6) * bump(t, .28, .45, .66), 0, 0))
clip('eat', 2.4, eat, extra=lambda t: {'mug': size(1)})

MINE = dict(BASE, hr=(-6, 0, 10), ch=(-22, 0, 22), hd=(16, 0, -20), rh=(-.02, -.36, .64), rw=(-62, -20, 0), grip=1, gs=-.15, fl=(.02, -.10, 0), fr=(-.03, .08, 0), hip=(0, -.05, -.04), brow=-1, gog=1)
def work(t):
    return keys(t, (.10, dict(rw=(-58, -20, 0), hd=(20, 0, -20))), (.55, dict(hip=(-.03, .05, -.01), hr=(6, 0, -12), ch=(12, 0, -26), hd=(-8, 0, 26), rh=(-.22, -.20, .92), rw=(24, -26, 0), brow=1)),
                (.68, dict(hip=(-.03, .05, -.02), hr=(6, 0, -14), ch=(14, 0, -30), hd=(-8, 0, 30), rh=(-.22, -.18, .95), rw=(34, -28, 0))), (.86, dict(hip=(0, -.06, -.05), hr=(-8, 0, 11), ch=(-26, 0, 24), hd=(18, 0, -22), rh=(-.02, -.36, .62), rw=(-66, -20, 0))), base=MINE)
clip('work', 1.05, work)

def carried(t):
    s, k = wave(t), wave(t, 0, 2); d = add(BASE, rt=(0, 0, .42), rr=(-10 + 4 * k, 8 * s, 6 * s), hd=(16, 0, 14 * s), ch=(-6, 0, 0), ll=(22 + 34 * k, -30 - 20 * k), lr=(22 - 34 * k, -30 + 20 * k), lh=(.08, -.10, .30 + .10 * k), rh=(0, -.06, .13 - .05 * k),
                                           rw=(-20 + 16 * k, -10, 0), brow=2 + 0 * s, free=1); d['lw'] = (140 + 25 * k, 0, 0); return d
clip('carried', 1.1, carried)

def cheer(t):       # a jig: hop from foot to foot and kick, the pick goes up and down
    a, h = wave(t), abs(wave(t)); l, r = max(a, 0), max(-a, 0)
    return add(BASE, hip=(-.035 * a, 0, -.03 + .10 * h), hr=(4, 7 * a, 10 * a), ch=(6, -9 * a, -12 * a), hd=(8, 10 * a, 0), fl=(.05 * l, -.24 * l, .02 + .20 * l) if l > .02 else (0, 0, max(0, .05 * h)), fr=(-.05 * r, -.24 * r, .02 + .20 * r) if r > .02 else (0, 0, max(0, .05 * h)),
               tl=45 * l, tr=45 * r, rh=(-.01, -.02, .52 + .08 * wave(t, .25, 2)), rw=(12, -12 + 14 * wave(t, .1), 0), lh=(.0, .06, .02), brow=1.5 * h)
clip('cheer', .95, cheer)

def spawn(t):       # walks out of his own explosion and pushes the goggles up
    s = keys(t, (0, dict(rt=(0, .55, .05), hip=(0, 0, -.12), hr=(-26, 0, 0), ch=(-34, 0, 0), hd=(0, 0, 0), gog=1, lh=(.30, -.30, .80), fl=O, fr=O, rh=(-.36, -.30, .62), rw=(14, -12, 0), lids=1)), (.16, dict(rt=(0, .42, .30), hip=(0, 0, 0), hr=(-14, 0, 0), ch=(-6, 0, 0), fl=(0, -.05, .05), fr=(0, .06, .1), lh=(.50, -.10, .86), rh=(-.5, -.1, .80), rw=(-10, -30, 0))),
             (.30, dict(rt=O, hip=(0, 0, -.13), hr=(-18, 0, 0), ch=(-20, 0, 0), hd=(20, 0, 0), fl=(.03, -.05, 0), fr=(-.03, .05, 0), lh=(.46, -.22, .46), rh=(-.42, -.22, .50), rw=(-20, -10, 20))), (.45, dict(hip=O, hr=O, ch=(4, 0, 0), hd=(0, 0, 0), gog=1, lids=0)),
             (.56, dict(lh=(.16, -.35, .86), lw=(90, 0, 0), hd=(-12, 0, 0), ch=(-4, 0, 0), gog=1)), (.68, dict(lh=(.16, -.30, .98), lw=(110, 0, 0), hd=(6, 0, 0), gog=-.05, brow=1.5)), (.80, dict(hd=(8, 0, 12), gog=0, brow=1.5)))
    return s
def spawn_feet(t): return spawn(t)
def spawn_fx(t): k = bump(t, 0, .12, .62) if t > .02 else .3; return {'smoke': move(0, .5 + .1 * t, .2 * t) * size(max(1.45 * k, .01)), **({'blast': move(0, 1.15, .05) * size(max(.9 * (1 - ramp(t, 0, .2)), .01))} if t < .2 else {})}
# feet are in model space, so they get the root's shift too
def spawn2(t): s = spawn(t); x = s['rt']; s['fl'] = tuple(a + b for a, b in zip(s['fl'], x)); s['fr'] = tuple(a + b for a, b in zip(s['fr'], x)); return s
clip('spawn', 1.6, spawn2, extra=spawn_fx)

clip('idle', 2.8, idle)
clip('walk', .74, walk, gait=(.25, .06, .6), speed=.25 / (.6 * .74))
clip('run', .44, run, gait=(.34, .09, .45), speed=.34 / (.45 * .44))

m.attack('attack_a', 'Pickaxe swing', 'melee', .59, 1.1, '#ffe9b0', about='Overhead, sticks in the floor for a moment.')
m.attack('attack_b', 'Thrown bomb', 'projectile', .75, 6, '#ffb02e', damage='fire', radius=1.0, effect='burn', bone='hand_l', at=tuple(PALM + Vector((0, -.05, .09))), about='A round iron bomb that bursts where it lands.')
m.attack('special', 'Powder keg', 'area', 1.80, .62, '#ff6a1f', damage='fire', radius=2.4, effect='push', bone='root', at=(0, -.62, .22), about='Rolls the keg off his back, lights it, ducks. Breaks walls.')
m.done()
