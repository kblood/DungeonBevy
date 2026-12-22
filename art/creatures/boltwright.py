"""Boltwright: the engineer. A gnome woman with white puff buns in a red wind-up walker with headlamp eyes and a toothy
bumper. Heavy crossbow on its right, net launcher on its left. One lamp is a smaller spare; a spanner lives in her hair."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

RED, CREAM, STEEL, IRON, BRASS, WOOD, COAT, SCARF, SKIN, HAIR, DARK, GLOVE = \
    '#d4362c', '#f4e6c4', '#aebac8', '#5d6878', '#dda03c', '#a86f3c', '#1c9a86', '#ffcf3a', '#a5683f', '#f3f0f4', '#241a22', '#6b4227'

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


m = Lean('boltwright', 'Boltwright', height=2.0, side='hero', about='Drives a clockwork walker and takes traps to pieces.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hull', (0, .02, .84), (0, .02, 1.10), 'root')
m.bone('waist', (0, .06, 1.14), (0, .05, 1.38), 'hull')
m.bone('head', (0, .04, 1.42), (0, .02, 1.68), 'waist')
m.bones_lr('bun', (.14, .07, 1.71), (.24, .11, 1.83), 'head')
m.bones_lr('ear', (.17, .03, 1.57), (.32, .07, 1.63), 'head')
m.bone('lens', (.15, -.10, 1.66), (.08, -.20, 1.60), 'head')
m.bone('lids', (0, -.13, 1.60), (0, -.18, 1.60), 'head', hidden=True)
m.bone('scarf', (-.07, .15, 1.40), (-.10, .30, 1.36), 'waist')
m.bone('scarf2', (-.10, .30, 1.36), (-.12, .47, 1.30), 'scarf')
m.bones_lr('arm', (.15, .05, 1.36), (.25, .07, 1.24), 'waist')
m.bones_lr('fore', (.25, .07, 1.24), (.21, -.10, 1.26), 'arm')
m.bones_lr('hand', (.21, -.10, 1.26), (.21, -.17, 1.27), 'fore')
m.bones_lr('lever', (.20, -.22, 1.12), (.20, -.22, 1.32), 'hull')
m.bones_lr('thigh', (.24, .02, .86), (.31, .24, .54), 'hull')
m.bones_lr('shank', (.31, .24, .54), (.31, -.02, .12), 'thigh')
m.bones_lr('foot', (.31, -.02, .12), (.31, -.24, .04), 'shank')
m.bone('bow', (-.47, .08, 1.08), (-.56, .08, 1.14), 'hull')
m.bone('limb_l', (-.53, -.62, 1.16), (-.20, -.50, 1.18), 'bow'); m.bone('limb_r', (-.59, -.62, 1.16), (-.92, -.50, 1.18), 'bow')
m.bone('string', (-.56, -.08, 1.20), (-.56, -.02, 1.20), 'bow')
m.bone('bolt', (-.56, -.40, 1.23), (-.56, -.70, 1.23), 'bow')
m.bone('launch', (.47, .08, 1.08), (.56, .08, 1.14), 'hull')
m.bone('net', (.57, -.46, 1.12), (.57, -.60, 1.12), 'launch')
m.bone('puff', (.57, -.55, 1.12), (.57, -.70, 1.12), 'launch', hidden=True)
m.bone('key', (0, .42, 1.0), (0, .62, 1.0), 'hull')
m.bone('smoke', (.24, .36, 1.50), (.24, .40, 1.65), 'hull', hidden=True)
m.bone('flag', (-.26, .33, 1.86), (-.26, .56, 1.86), 'hull')
m.bone('shut', (0, -.36, 1.0), (0, -.46, 1.0), 'hull', hidden=True)
m.bone('ring', (-.31, -.36, .03), (-.31, -.36, .2), 'root', hidden=True)
m.bone('snack', (.21, -.14, 1.33), (.21, -.14, 1.42), 'hand_l', hidden=True)
m.bone('wrench', (-.21, -.14, 1.27), (-.21, -.14, 1.45), 'hand_r', hidden=True)
PALM = Vector((.21, -.14, 1.265)); GRIP = Vector((.20, -.22, 1.33)); GNOME = 1.2


def torus(bone, at, R, r, color, axis='z', n=12, seg=4, **kw):
    at = Vector(at); f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
    m.tube([at + Vector(f(2 * pi * i / n)) * R for i in range(n + 1)], r, color, bone, seg=seg, cap=False, **kw)


# ---- hull: a red pot with a cream band, brass rim and an open top
m.lathe('hull', (0, .02, 0), [(.20, .70), (.30, .765), (.385, .89), (.412, 1.02), (.385, 1.17)], RED, seg=14)
m.lathe('hull', (0, .02, 0), [(.400, .905), (.420, .958), (.404, .966)], CREAM, seg=14)
m.lathe('hull', (0, .02, 0), [(.17, .66), (.265, .70), (.25, .76)], IRON, seg=12, metal=True)
torus('hull', (0, .02, 1.175), .385, .034, BRASS, n=12, seg=4, metal=True)
m.lathe('hull', (0, .02, 0), [(.36, 1.178)], DARK, seg=14)
for i in range(10):
    a = 2 * pi * (i + .5) / 10; m.ball('hull', (.408 * cos(a), .02 + .408 * sin(a), 1.09), .022, BRASS, seg=4, rings=2, metal=True)
m.tube([(-.30, .29, 1.10), (-.20, .36, 1.32), (0, .385, 1.40), (.20, .36, 1.32), (.30, .29, 1.10)], [(.05, .03)] * 5, RED, 'hull', seg=6)      # seat back
m.box('hull', (0, .355, 1.27), (.32, .05, .22), '#7a4a2a')
m.box('hull', (.30, -.235, .985), (.13, .025, .10), STEEL, rot=rz(48) * rx(4), metal=True)                                                     # riveted patch
# face: two unlike lamps, bumper with teeth
for x, z, r in ((-.155, 1.045, .098), (.16, 1.035, .070)):
    y = -.345
    m.lathe('hull', (x, y, z), [(r * .8, -.02), (r * 1.16, .075), (r * .95, .095)], BRASS, seg=10, rot=rx(-90) * rz(0), metal=True)
    m.ball('hull', (x, y - .088, z), (r * .92, .032, r * .92), '#ffe27a', seg=8, rings=4, glow=3)
    m.ball('shut', (x, y - .090, z), (r * 1.06, .046, r * 1.06), '#9c2a24', seg=8, rings=3)
m.box('hull', (0, -.345, .835), (.34, .08, .10), DARK, rot=rx(-22))
m.tube([(-.31, -.18, .80), (-.20, -.37, .785), (0, -.435, .775), (.20, -.37, .785), (.31, -.18, .80)], [.036, .045, .05, .045, .036], STEEL, 'hull', seg=6, metal=True)
for i in range(5): m.spike('hull', ((i - 2) * .07, -.415 + .02 * abs(i - 2), .80), ((i - 2) * .072, -.42 + .02 * abs(i - 2), .885), .036, CREAM, seg=4)
# wind-up key, exhaust, pennant
m.tube([(0, .38, 1.0), (0, .60, 1.0)], .032, BRASS, 'key', seg=7, metal=True)
torus('key', (.13, .60, 1.0), .095, .030, BRASS, axis='y', n=7, metal=True); torus('key', (-.13, .60, 1.0), .095, .030, BRASS, axis='y', n=8, metal=True); m.ball('key', (0, .60, 1.0), .055, STEEL, seg=8, rings=5, metal=True)
m.tube([(.22, .34, .95), (.26, .43, 1.05), (.25, .40, 1.25), (.24, .36, 1.46)], [.045, .045, .042, .055], IRON, 'hull', seg=7, metal=True)
m.lathe('hull', (.24, .355, 1.44), [(.062, 0), (.062, .045)], BRASS, seg=8, metal=True); m.ball('hull', (.24, .357, 1.487), (.046, .046, .008), DARK, seg=7, rings=4)
m.tube([(-.26, .32, 1.05), (-.26, .33, 2.02)], [.014, .010], IRON, 'hull', seg=5, metal=True); m.ball('hull', (-.26, .33, 2.03), .026, BRASS, seg=6, rings=5, metal=True)
fl = lambda x, z: {'flag': 1.0}
m.plate('flag', [(0, -.12), (.17, -.09), (.36, -.13), (.29, 0), (.36, .13), (.17, .09), (0, .12)], .03, '#2f6fd6', at=(-.26, .335, 1.87), rot=rz(90))
m.plate('flag', [(0, -.045), (.16, -.03), (.27, 0), (.16, .03), (0, .045)], .05, SCARF, at=(-.26, .335, 1.87), rot=rz(90))

# ---- legs: bird knees, pistons, three-toed feet
m.ball('hull', (.25, .02, .86), (.10, .12, .12), IRON, seg=7, rings=4, metal=True, mirror=True)
m.tube([(.26, .0, .90), (.29, .11, .73), (.31, .22, .56)], [.115, .118, .075], RED, 'thigh_l', seg=8, mirror=True)
m.tube([(.352, .02, .88), (.40, .12, .72), (.382, .22, .57)], [(.035, .03)] * 3, CREAM, 'thigh_l', seg=5, mirror=True)
m.tube([(.235, .24, .54), (.385, .24, .54)], .078, BRASS, 'thigh_l', seg=9, metal=True, mirror=True)
m.tube([(.31, .24, .54), (.31, -.01, .13)], [.055, .048], STEEL, 'shank_l', seg=7, metal=True, mirror=True)
m.tube([(.31, .165, .40), (.31, .07, .25)], [.078, .072], RED, 'shank_l', seg=7, mirror=True)
m.tube([(.375, .22, .50), (.375, .03, .20)], .020, BRASS, 'shank_l', seg=5, metal=True, mirror=True)
m.tube([(.25, -.02, .12), (.37, -.02, .12)], .068, IRON, 'foot_l', seg=8, metal=True, mirror=True)
for dx, dy in ((-.13, -.27), (0, -.32), (.13, -.27), (0, .20)):
    m.tube([(.31, -.02, .11), (.31 + dx * .6, -.02 + dy * .6, .075), (.31 + dx, -.02 + dy, .035)], [(.05, .05), (.055, .04), (.045, .034)], IRON, 'foot_l', seg=4, metal=True, mirror=True)
    m.box('foot_l', (.31 + dx * 1.02, -.02 + dy * 1.02, .034), (.10, .12, .066), BRASS, rot=rz(math.degrees(math.atan2(dx, -dy))), metal=True, mirror=True)

# ---- the heavy crossbow (its right side)
m.tube([(-.34, .08, 1.06), (-.56, .08, 1.10)], .055, IRON, 'hull', seg=7, metal=True)
m.box('bow', (-.56, -.18, 1.13), (.115, .92, .11), WOOD); m.box('bow', (-.56, -.18, 1.192), (.05, .90, .02), STEEL, metal=True)
m.box('bow', (-.56, .24, 1.12), (.14, .16, .20), '#7a4a2a'); m.box('bow', (-.56, -.60, 1.14), (.16, .10, .16), RED); m.box('bow', (-.56, -.05, 1.13), (.135, .07, .13), BRASS, metal=True)
torus('bow', (-.655, .16, 1.13), .075, .015, BRASS, axis='x', n=6, seg=4, metal=True)
for n, s in (('limb_l', 1), ('limb_r', -1)):
    q = lambda d, y, z: (-.56 + s * d, y, z)
    m.tube([q(.03, -.62, 1.16), q(.17, -.635, 1.165), q(.30, -.58, 1.175), q(.385, -.48, 1.185)], [(.030, .055), (.028, .052), (.022, .042), (.014, .028)], STEEL, n, seg=6, up=(0, 1, 0), metal=True)
    m.tube([q(.30, -.58, 1.175), q(.40, -.46, 1.187)], [(.030, .048), (.022, .036)], SCARF, n, seg=6, up=(0, 1, 0))
m.tube([(-.175, -.48, 1.195), (-.56, -.08, 1.205), (-.945, -.48, 1.195)], .010, HAIR, ['limb_l', 'string', 'limb_r'], seg=4, blendness=.1)
m.tube([(-.56, -.08, 1.232), (-.56, -.78, 1.232)], .021, '#d9b27a', 'bolt', seg=6); m.spike('bolt', (-.56, -.76, 1.232), (-.56, -.95, 1.232), .052, STEEL, seg=4, metal=True)
for a in (0, 120, 240):
    d = Vector((sin(math.radians(a)), 0, cos(math.radians(a)))); c = Vector((-.56, 0, 1.232)); m.plate('bolt', [(0, 0), (.0, .05), (-.13, .05), (-.17, 0)], .014, SCARF, at=c + Vector((0, -.27, 0)), rot=ry(a) * rz(-90))
# ---- the net launcher (its left side)
m.tube([(.34, .08, 1.06), (.56, .08, 1.10)], .055, IRON, 'hull', seg=7, metal=True)
m.tube([(.57, .28, 1.12), (.57, .22, 1.12), (.57, -.22, 1.12), (.57, -.33, 1.12), (.57, -.46, 1.12)], [.07, .115, .105, .115, .185], '#2f6fd6', 'launch', seg=10)
for y, r in ((.17, .125), (-.20, .116)): m.tube([(.57, y + .025, 1.12), (.57, y - .025, 1.12)], r, BRASS, 'launch', seg=10, metal=True)
torus('launch', (.57, -.46, 1.12), .178, .022, BRASS, axis='y', n=8, metal=True)
m.lathe('launch', (.57, .10, 1.22), [(.06, 0), (.065, .03), (.065, .12), (.03, .15)], IRON, seg=8, metal=True)
m.ball('net', (.57, -.46, 1.12), (.145, .125, .145), '#b9a47c', seg=7, rings=4)
for ax in 'xz': torus('net', (.57, -.465, 1.12), .142, .017, HAIR, axis=ax, n=8, seg=3)
for x, z in ((.10, .10), (-.10, .10), (.10, -.10), (-.10, -.10)): m.ball('net', (.57 + x, -.53, 1.12 + z), .034, IRON, seg=4, rings=2, metal=True)
for i in range(5):
    a = i * pi / 2.5; m.ball('puff', (.57 + .16 * cos(a), -.66 - .08 * (i % 2), 1.12 + .16 * sin(a)), .14, ('#e8e2dc', '#c9c2c4')[i % 2], seg=5, rings=4, jitter=.02)

# ---- the gnome
m.tube([(0, .06, 1.12), (0, .06, 1.22), (0, .055, 1.32), (0, .05, 1.41), (0, .045, 1.46)], [(.145, .12), (.165, .14), (.165, .13), (.12, .10), (.06, .06)], COAT, 'waist', seg=10)
m.tube([(0, -.085, 1.20), (0, -.088, 1.33)], [(.085, .015), (.06, .015)], GLOVE, 'waist', seg=6)                                # apron bib
m.tube([(-.10, -.055, 1.21), (.10, -.055, 1.21)], .020, CREAM, 'waist', seg=5)
m.lathe('waist', (0, .045, 1.385), [(.13, 0), (.155, .035), (.10, .085)], SCARF, seg=10)
m.tube([(-.05, .15, 1.415), (-.09, .28, 1.38), (-.11, .39, 1.34), (-.12, .50, 1.29)], [(.045, .022), (.055, .016), (.065, .014), (.075, .010)], SCARF, ['scarf', 'scarf2'], seg=6)
m.tube([(-.118, .455, 1.312), (-.121, .51, 1.284)], [(.078, .018), (.084, .015)], RED, 'scarf2', seg=6)
m.tube([(.145, .05, 1.37), (.21, .065, 1.29), (.25, .07, 1.24), (.24, .0, 1.245), (.215, -.08, 1.258)], [.062, .062, .058, .055, .048], COAT, ['arm_l', 'fore_l'], seg=7, mirror=True)
m.tube([(.222, -.055, 1.254), (.211, -.10, 1.26)], [.062, .066], CREAM, 'fore_l', seg=7, mirror=True)
m.ball('hand_l', (.21, -.14, 1.265), (.052, .058, .055), GLOVE, seg=8, rings=5, mirror=True)
m.tube([(.20, -.22, 1.14), (.20, -.22, 1.31)], .014, STEEL, 'lever_l', seg=5, metal=True, mirror=True); m.ball('lever_l', (.20, -.22, 1.335), .032, '#ff5a3c', seg=5, rings=3, mirror=True)
# head
m.ball('head', (0, .0, 1.585), (.175, .165, .155), SKIN, seg=12, rings=8)
m.ball('head', (0, -.055, 1.505), (.115, .10, .065), SKIN, seg=9, rings=6)
m.spike('ear_l', (.155, .02, 1.565), (.37, .075, 1.655), .058, SKIN, seg=6, flat=.45, mirror=True); m.spike('ear_l', (.185, -.004, 1.57), (.33, .045, 1.635), .032, '#b5714c', seg=5, flat=.4, mirror=True)
torus('ear_r', (-.31, .055, 1.60), .028, .008, BRASS, axis='y', n=7, seg=4, metal=True)
m.ball('head', (0, -.185, 1.565), (.036, .055, .034), '#a5613c', seg=8, rings=5)
m.ball('head', (.068, -.143, 1.612), (.046, .036, .048), '#fffaf0', seg=8, rings=6, mirror=True)
for x in (.060, -.060): m.ball('head', (x, -.176, 1.614), (.025, .012, .030), '#1d120e', seg=6, rings=4)
m.ball('lids', (.068, -.146, 1.612), (.051, .042, .053), '#84502f', seg=8, rings=6, mirror=True)
m.tube([(.025, -.165, 1.668), (.07, -.165, 1.688), (.12, -.13, 1.675)], [.013, .017, .008], HAIR, 'head', seg=5, mirror=True)
m.tube([(-.065, -.138, 1.522), (-.03, -.158, 1.503), (.02, -.160, 1.500), (.085, -.135, 1.535)], [(.006, .008), (.018, .010), (.022, .010), (.008, .008)], '#3a1714', 'head', seg=6, up=(0, 0, 1))
m.tube([(-.045, -.155, 1.520), (0, -.168, 1.510), (.055, -.152, 1.523)], [(.007, .006), (.011, .006), (.007, .006)], HAIR, 'head', seg=5, up=(0, 0, 1))      # crooked grin
# hair: cap, fringe curls, two big buns, spanner and pencil
m.ball('head', (0, .055, 1.645), (.186, .160, .145), HAIR, seg=11, rings=7, jitter=.008)
for x, y, z, r in ((-.115, -.07, 1.725, .058), (-.02, -.10, 1.75, .062), (.085, -.08, 1.735, .058), (.165, .0, 1.66, .05), (-.165, .0, 1.66, .05), (0, .15, 1.55, .11)):
    m.ball('head', (x, y, z), r, HAIR, seg=5, rings=4, jitter=.008)
m.ball('bun_l', (.225, .10, 1.775), (.122, .116, .116), HAIR, seg=8, rings=6, jitter=.016, mirror=True)
m.tube([(.125, .07, 1.72), (.165, .08, 1.745)], [.075, .078], COAT, 'bun_l', seg=8, mirror=True)
m.tube([(.12, .0, 1.92), (.36, .16, 1.65)], [(.018, .012)] * 2, STEEL, 'bun_l', seg=5, metal=True)
m.tube([(.075, -.02, 1.945), (.095, -.01, 1.955), (.12, .0, 1.92), (.115, .0, 1.89), (.09, -.02, 1.89)], [.014, .02, .024, .02, .014], STEEL, 'bun_l', seg=5, metal=True)
m.tube([(-.13, -.06, 1.86), (-.35, .22, 1.70)], .013, SCARF, 'bun_r', seg=5); m.spike('bun_r', (-.13, -.06, 1.86), (-.11, -.085, 1.874), .013, DARK, seg=5)
# magnifier on an arm before her left eye
m.tube([(.165, -.02, 1.68), (.155, -.13, 1.69), (.085, -.21, 1.655)], .011, BRASS, 'lens', seg=5, metal=True)
torus('lens', (.070, -.215, 1.612), .050, .014, BRASS, axis='y', n=8, seg=3, metal=True); m.ball('lens', (.070, -.212, 1.612), (.045, .010, .045), '#8dffb0', seg=9, rings=4, glow=1.1); m.ball('lens', (.066, -.224, 1.612), (.022, .006, .026), DARK, seg=6, rings=4)

# ---- props
for i, (x, y, z, r) in enumerate(((0, 0, .06, .07), (.05, .06, .20, .10), (-.02, .13, .35, .13))): m.ball('smoke', (.24 + x, .36 + y, 1.50 + z), r, ('#8f8a92', '#a8a3a8', '#c2bdc0')[i], seg=5, rings=4, jitter=.015)
torus('ring', (-.31, -.36, .06), .62, [(.09, .035)] * 12, '#ffd98a', n=11, seg=4, glow=2)
for i in range(5):
    a = 2 * pi * i / 5; m.ball('ring', (-.31 + .50 * cos(a), -.36 + .50 * sin(a), .07), .09 + .03 * (i % 3), ('#8b7a6a', '#a59483')[i % 2], seg=5, rings=4, jitter=.02)
m.ball('snack', (.21, -.14, 1.345), (.060, .060, .056), '#d92f3a', seg=8, rings=6); m.spike('snack', (.21, -.14, 1.39), (.225, -.14, 1.44), .008, GLOVE, seg=4); m.plate('snack', [(0, 0), (.05, .01), (.07, .04), (.02, .03)], .012, '#59b04a', at=(.215, -.14, 1.40))
m.tube([(-.21, -.14, 1.22), (-.21, -.14, 1.47)], [(.022, .013)] * 2, STEEL, 'wrench', seg=5, metal=True); m.tube([(-.265, -.14, 1.53), (-.255, -.14, 1.485), (-.21, -.14, 1.465), (-.165, -.14, 1.485), (-.155, -.14, 1.53)], [.016, .026, .030, .026, .016], STEEL, 'wrench', seg=6, metal=True)

# ---- animation: named channels, keyed. Hands sit on the levers unless lf / rf take them away (targets in the waist's frame)
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0, bend=(0, 1, 0)), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5, bend=(0, 1, 0))]
O = (0, 0, 0)
BASE = dict(rt=O, rr=O, hip=(0, 0, -.03), hr=O, w=O, hd=O, up=0, lh=(.30, -.16, 1.42), rh=(-.30, -.16, 1.42), lq=O, rq=O, lf=0, rf=0, vl=0, vr=0, bw=O, bm=O, pull=1, bolt=1, nt=O, nm=O, net=1, key=0,
            fl=O, fr=O, tl=0, tr=0, bl=(0, 1, 0), br=(0, 1, 0), free=0, ll=(0, 0), lr=(0, 0), lids=0, shut=0, lens=0)
E = lambda a: rx(a[0]) * ry(a[1]) * rz(a[2])


def keys(t, *ks, base=BASE):
    out = dict(base)
    for c in {c for _, k in ks for c in k}:
        pts = [(T, k[c]) for T, k in ks if c in k]
        if pts[0][0] > 0: pts = [(0, base[c])] + pts
        if pts[-1][0] < 1: pts.append((1, base[c]))
        out[c] = track(t, *pts)
    return out


def add(s, **kw):
    s = dict(s)
    for k, v in kw.items(): s[k] = tuple(a + b for a, b in zip(s[k], v)) if isinstance(v, tuple) else s[k] + v
    return s


def build(s, o, gait=None):
    """The hull moves; the gnome, her hair, scarf, ears and the pennant come late (o: the state a moment ago)."""
    tilt = lambda q: q['rr'][0] + q['hr'][0] + q['w'][0]; roll = lambda q: q['rr'][1] + q['hr'][1] + q['w'][1]; turn = lambda q: q['rr'][2] + q['hr'][2] + q['w'][2]
    dx, dy, dz = tilt(s) - tilt(o), roll(s) - roll(o), turn(s) - turn(o); dv = clamp(s['hip'][2] + s['rt'][2] - o['hip'][2] - o['rt'][2], -.12, .12)
    p = {'root': move(*s['rt']) * E(s['rr']), 'hull': move(*s['hip']) * E(s['hr']), 'waist': E(s['w']) * size(GNOME) * move(0, 0, s['up'] - .25 * dv) * rx(-.25 * dx) * ry(-.3 * dy),
         'head': rx(9) * E(s['hd']) * rx(clamp(-.35 * dx, -10, 10)) * move(0, 0, clamp(-.12 * dv, -.01, .02))}
    b = clamp(-190 * dv, -16, 22)
    for n, k in (('_l', 1), ('_r', -1)): p['bun' + n] = ry(-k * b * .8 - .5 * dy) * rx(-.6 * dx) * rz(-.3 * dz); p['ear' + n] = ry(-k * b * 1.3 - .4 * dy) * rz(-.5 * dz)
    p['scarf'] = rx(clamp(b * 1.3 + .4 * dx, -20, 40) - .9 * min(tilt(s), 0)) * rz(clamp(-.6 * dz, -30, 30)); p['scarf2'] = rx(clamp(b * 1.5, -25, 40) - .4 * min(tilt(s), 0)) * rz(clamp(-.9 * dz, -35, 35))
    p['flag'] = rz(clamp(-1.1 * dz, -45, 45)) * rx(clamp(-b, -22, 22))
    p['lens'] = rx(70 * s['lens']); p['key'] = ry(s['key'])
    if s['lids'] > .02: p['lids'] = size(s['lids'])
    if s['shut'] > .02: p['shut'] = size(s['shut'])
    p['bow'] = E(s['bw']) * move(*s['bm']); f = 1 - s['pull']; p['limb_l'], p['limb_r'], p['string'] = rz(-13 * f), rz(13 * f), move(0, -.50 * f, 0); p['bolt'] = size(max(s['bolt'], .001)) * move(0, .15 * (1 - clamp(s['bolt'])), 0)
    p['launch'] = E(s['nt']) * move(*s['nm']); p['net'] = size(max(s['net'], .001)); p['lever_l'], p['lever_r'] = rx(s['vl']), rx(s['vr'])
    if s['free']:
        for n, k in (('l', s['ll']), ('r', s['lr'])): p['thigh_' + n], p['shank_' + n] = rx(k[0]), rx(k[1])
    elif gait: m.step(p, gait[0], LEGS, *gait[1:])
    else:
        for g, fo, tl, bd in ((LEGS[0], s['fl'], s['tl'], s['bl']), (LEGS[1], s['fr'], s['tr'], s['br'])): m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + Vector(fo), bd, last=g['f'], last_pose=rx(tl))
    D = m.deltas(p, 'waist')['waist']; Q = D.to_quaternion()
    for n, k, h, q, fr in (('l', 1, 'lh', 'lq', 'lf'), ('r', -1, 'rh', 'rq', 'rf')):
        flip = lambda v: Vector((v[0] * k, v[1], v[2])); qq = Q @ E(s[q]).q
        at = m.point(p, 'lever_' + n, flip(GRIP)).lerp(D @ Vector(s[h]), s[fr])
        m.reach(p, 'arm_' + n, 'fore_' + n, at - qq @ (flip(PALM) - m.bones['hand_' + n][0]) * GNOME, (.8 * k, .5, -.5), last='hand_' + n, last_pose=Pose(qq))
    return p


def clip(name, secs, fn, gait=None, extra=None, speed=None):
    lag = .09 / secs; loop = name in LOOPS
    def f(t):
        p = build(fn(t), fn((t - lag) % 1 if loop else max(0, t - lag)), (t, *gait) if gait else None)
        return merge(p, extra(t)) if extra else p
    m.clip(name, secs, f, speed)
def chuff(t, n=2, k=1.0):       # puffs that leave the exhaust
    u = (t * n) % 1; return {'smoke': size(max(k * bump(u, 0, .35, 1), .001)) * move(0, .10 * u, .16 * u)}


def idle(t):
    b = wave(t); j = .003 * wave(t, 0, 12)
    return add(BASE, hip=(0, 0, .010 * b + j), hr=(1.5 * b, 1.2 * wave(t, .25), 0), w=(-2 * b, 2 * wave(t, .3), 5 * wave(t, .1)), hd=(-3 + 3 * wave(t, .1), 4 * wave(t, .2), 16 * wave(t, .05)), key=360 * t, vl=5 * wave(t, .2), vr=-5 * wave(t, .2),
               bw=(1.5 * wave(t, .4), 0, 2 * wave(t, .1)), nt=(1.5 * wave(t, .7), 0, 2 * wave(t, .3)), lids=bump(t, .60, .635, .67), lens=0)
def walk(t):       # rolls from leg to leg like a hen; the head pecks forward at every step
    return add(BASE, hip=(.055 * wave(t, .05), -.02 * wave(t, .1, 2), -.055 + .032 * wave(t, .10, 2)), hr=(-3 + 3 * wave(t, .35, 2), 6 * wave(t, .03), 6 * wave(t, .25)), w=(3 * wave(t, .1, 2), -8 * wave(t), -6 * wave(t, .25)), hd=(-3 * wave(t, .2, 2), 5 * wave(t), 0), key=720 * t,
               vl=20 * wave(t, .25), vr=-20 * wave(t, .25), bw=(4 * wave(t, .3, 2), 0, 0), nt=(4 * wave(t, .4, 2), 0, 0))
def run(t):
    return add(BASE, hip=(.03 * wave(t, .05), 0, -.06 + .055 * wave(t, .10, 2)), hr=(-13 + 4 * wave(t, .35, 2), 5 * wave(t, .03), 8 * wave(t, .25)), w=(8 + 5 * wave(t, .1, 2), -6 * wave(t), -6 * wave(t, .25)), hd=(2 - 4 * wave(t, .2, 2), 4 * wave(t), 0), up=.02, key=1080 * t,
               vl=-28, vr=-28, bw=(6 + 6 * wave(t, .3, 2), 0, 0), nt=(6 + 6 * wave(t, .4, 2), 0, 0))
clip('idle', 3.0, idle, extra=lambda t: chuff(t, 1, .6))
clip('walk', .92, walk, gait=(.56, .15, .6), speed=.56 / (.6 * .92), extra=lambda t: chuff(t, 2, .8))
clip('run', .56, run, gait=(.74, .20, .45), speed=.74 / (.45 * .56), extra=lambda t: chuff(t, 2, 1.1))

def shoot(t):
    s = keys(t, (.10, dict(hip=(0, 0, -.02), w=(0, 0, 4))), (.24, dict(hip=(.02, .02, -.12), hr=(3, 0, 8), w=(-14, -12, -10), hd=(2, -12, 4), vr=-24, bw=(-2, 0, -8), fl=(0, 0, 0), lens=0, lids=0)), (.33, dict(hip=(.02, .03, -.13), hr=(4, 0, 8), w=(-15, -12, -10), hd=(2, -12, 4), vr=-26, bw=(0, 0, -8), pull=1, bolt=1)),
             (.355, dict(pull=0, bolt=.001, vr=34)), (.42, dict(hip=(.04, .14, -.05), hr=(17, 5, -4), w=(-4, 6, 6), hd=(-14, 8, 0), bw=(22, 0, 2), bm=(0, .13, 0), lids=1)),
             (.55, dict(hip=(0, -.03, -.09), hr=(-6, 0, 2), w=(6, 0, 0), hd=(6, 0, 0), bw=(-6, 0, 0), bm=O, vr=20, pull=0, lids=0)), (.62, dict(hr=(0, 0, 0), bw=(16, 0, 0), vr=-20, pull=0, hip=(0, 0, -.03), hd=(0, -10, -26), w=(0, -4, -10))),
             (.70, dict(vr=26, pull=.45)), (.76, dict(vr=-20, pull=.45)), (.84, dict(vr=26, pull=1, bw=(16, 0, 0), bolt=.001, hd=(0, -10, -26))), (.90, dict(bolt=1.12)), (.94, dict(bolt=1, vr=0)))
    s['key'] = 720 * t; return s
clip('attack_a', 1.6, shoot, extra=lambda t: chuff(clamp((t - .36) / .5), 1, 1.2) if .36 < t < .86 else {})

def stomp(t):
    s = keys(t, (.12, dict(hip=(.03, .02, -.14), hr=(-4, 3, 0), w=(-6, 0, 0))), (.34, dict(hip=(.17, .08, .05), hr=(17, 12, 10), w=(8, -8, 0), hd=(-10, -6, 0), fr=(.04, -.26, .46), tr=24, vl=34, vr=34, up=.02, bw=(10, 0, 0), nt=(10, 0, 0), br=(0, 1, 0))),
             (.42, dict(hip=(.17, .09, .06), hr=(19, 13, 11), fr=(.04, -.28, .50), tr=26, w=(9, -9, 0))), (.50, dict(hip=(-.05, -.16, -.17), hr=(-15, -7, -8), w=(-8, 4, 0), hd=(8, 0, 0), fr=(0, -.34, 0), tr=0, vl=-34, vr=-34, bw=(-10, 0, 0), nt=(-10, 0, 0), lids=1, up=-.02)),
             (.57, dict(hip=(-.05, -.15, -.10), hr=(-9, -4, -6), w=(10, 0, 0), up=.085, hd=(12, 0, 0), bw=(8, 0, 0), nt=(8, 0, 0))), (.66, dict(hip=(-.04, -.13, -.13), hr=(-9, -3, -4), up=0, w=(-3, 0, 0), hd=(-4, 0, 0), fr=(0, -.34, 0), lids=0, vl=0, vr=0, bw=(-3, 0, 0), nt=(-3, 0, 0))),
             (.78, dict(fr=(0, -.17, .10), hip=(.05, -.02, -.05), hr=(2, 3, 0))), (.88, dict(fr=O, hip=(0, 0, -.06), hr=O)))
    s['key'] = 720 * t; return s
def stomp_fx(t):
    k = track(t, (.49, .15), (.66, 1.45), (.80, 1.7), (1, 1.7)); z = 1 - ramp(t, .66, .82)
    return {**({'ring': move(0, 0, -.12 * (1 - z)) * size(k, k, max(k * z, .001))} if .48 < t < .82 else {}), **(chuff(clamp((t - .30) / .4), 1, 1.4) if .3 < t < .7 else {})}
clip('attack_b', 1.35, stomp, extra=stomp_fx)

def netshot(t):       # like a mortar: sits back on its heels, launcher up, both feet leave the floor with the kick
    s = keys(t, (.16, dict(lf=1, lh=(.36, -.02, 1.36), lq=(0, 60, 0), w=(0, 16, 14), hd=(0, 6, 24), vr=0)), (.24, dict(lf=1, lh=(.40, .02, 1.30), nt=(0, 0, 0), w=(-4, 22, 16), hd=(-8, 6, 24), hip=(0, .02, -.08))),
             (.30, dict(nt=(12, 0, 4), lh=(.38, .02, 1.40))), (.40, dict(hip=(0, .10, -.26), hr=(13, 0, -8), w=(-6, -4, 8), hd=(-6, 0, 4), nt=(16, 0, 4), lf=0, vl=-28, net=1.0, bw=(6, 0, 0), vr=0)), (.47, dict(hip=(0, .11, -.29), hr=(14, 0, -8), nt=(16, 0, 4), vl=-28, net=1.22, w=(-7, -4, 8))),
             (.50, dict(net=.001, vl=34)), (.57, dict(hip=(0, .30, .04), hr=(24, -8, 8), w=(-14, 0, -4), hd=(-12, 0, 0), nt=(34, 0, 8), nm=(0, .16, 0), fl=(0, .14, .10), fr=(0, .12, .06), tl=-14, tr=-10, lids=1, bw=(16, 0, 0))),
             (.68, dict(hip=(0, .17, -.17), hr=(-7, 0, 0), w=(8, 0, 0), hd=(8, 0, 0), nt=(-5, 0, 0), nm=O, fl=(0, .20, 0), fr=(0, .20, 0), tl=0, tr=0, lids=0, vl=0, bw=(-4, 0, 0))), (.78, dict(net=.001, fl=(0, .10, .07), fr=(0, .20, 0), hr=O, w=O, hd=(0, 0, 10))), (.86, dict(fl=O, fr=(0, .10, .07), net=1.15)), (.94, dict(fr=O, net=1)))
    s['key'] = 720 * t; return s
def net_fx(t):
    k = bump(t, .485, .56, .76); return {**({'puff': size(max(1.5 * k, .001)) * move(0, -.25 * ramp(t, .49, .75), 0)} if k > .01 else {}), **(chuff(clamp((t - .5) / .4), 1, 1.4) if .5 < t < .9 else {})}
clip('special', 1.8, netshot, extra=net_fx)

clip('hit', .55, lambda t: keys(t, (.24, dict(hip=(.03, .12, -.06), hr=(15, 7, -10), w=(10, 6, -8), hd=(14, 8, -14), lf=1, rf=1, lh=(.34, -.14, 1.56), rh=(-.36, -.10, 1.50), lids=1, bw=(12, 0, 0), nt=(14, 0, 0), fl=(0, .05, .07), up=.03)),
                                (.52, dict(hip=(-.02, -.02, -.08), hr=(-6, -4, 3), w=(-10, -3, 0), hd=(-6, 0, 0), lf=.3, rf=.3, bw=(-5, 0, 0), nt=(-5, 0, 0), fl=O, up=0, lids=.4))))

def death(t):       # sways, the knees give way, the pot drops and tips; she slumps over the rim and the lamps shut
    s = keys(t, (.14, dict(hip=(.08, .03, -.02), hr=(6, 13, 0), w=(6, 8, 0), hd=(6, 12, 0), fr=(.05, 0, .10), lf=1, rf=1, lh=(.36, -.10, 1.52), rh=(-.36, -.10, 1.55), key=300)), (.30, dict(hip=(-.10, 0, -.05), hr=(2, -15, 0), w=(0, -12, 0), hd=(0, -14, 0), fr=O, fl=(-.02, 0, .12), rh=(-.36, -.14, 1.40), lh=(.30, -.10, 1.60), key=700)),
             (.40, dict(hip=(0, 0, -.10), hr=(4, 0, 0), fl=(.12, -.10, 0), fr=(-.10, -.12, 0), shut=0, lids=.3, bl=(.2, 1, 0), br=(-.2, 1, 0), bw=(0, 0, 0), nt=(0, 0, 0), up=0)),
             (.54, dict(hip=(.03, -.05, -.60), hr=(-8, 10, 0), w=(8, 0, 0), hd=(14, 0, 0), up=.07, fl=(.34, -.22, 0), fr=(-.30, -.28, 0), tl=0, tr=0, bl=(.9, .5, .7), br=(-.9, .5, .7), bw=(20, 0, 0), nt=(16, 0, 0), lh=(.36, -.06, 1.60), rh=(-.36, -.06, 1.60))),
             (.62, dict(hip=(.03, -.05, -.53), hr=(-10, 12, 0), bw=(-10, -6, 0), nt=(-14, 6, 0), up=0, w=(-10, 6, 0), hd=(-10, 0, 0))),
             (.72, dict(hip=(.03, -.06, -.60), hr=(-13, 14, 0), bw=(-14, -14, -6), nt=(-10, 4, 6), w=(-31, -12, 0), hd=(-20, -8, 14), shut=1, lids=1, key=900, lh=(.20, -.24, 1.32), rh=(-.18, -.22, 1.30))),
             (1, dict(hip=(.03, -.06, -.60), hr=(-13, 14, 0), bw=(-14, -14, -6), nt=(-10, 4, 6), w=(-27, -12, 0), hd=(-14, -8, 14), shut=1, lids=1, key=930, lh=(.20, -.24, 1.30), rh=(-.18, -.22, 1.28), lf=1, rf=1, up=0, fl=(.34, -.22, 0), fr=(-.30, -.28, 0), tl=0, tr=0, bl=(.9, .5, .7), br=(-.9, .5, .7))))
    return s
clip('death', 1.9, death, extra=lambda t: chuff(clamp((t - .5) / .5), 1, 1.8) if .5 < t < .99 else {})

def sleep(t):       # the walker folds up like a hen, lamps shut; she snores against the seat back
    b = wave(t); return add(BASE, hip=(0, .06, -.565 + .010 * b), hr=(2 + b, 0, 0), w=(9 + 3 * b, 0, 0), hd=(14 - 3 * b, 12, 10), lf=1, rf=1, lh=(-.25, -.03, -.17), rh=(.25, -.03, -.13), lids=1, shut=1, bw=(-7, 0, 0), nt=(-7, 0, 0), lens=1, bl=(.15, 0, .3), br=(-.15, 0, .3))
clip('sleep', 3.4, sleep, extra=lambda t: chuff(t, 1, .7))

def eat(t):
    k = keys(t, (.20, dict(lh=(.015, -.215, 1.435), hd=(-6, 0, 6))), (.32, dict(hd=(-10, 0, 6), lh=(.015, -.205, 1.44))), (.44, dict(lh=(.26, -.22, 1.42), hd=(4, 0, 14))), base=dict(BASE, lf=1, lh=(.27, -.21, 1.40), lq=(0, -10, 0)))
    c = ramp(t, .32, .4) * (1 - ramp(t, .85, .98)); return add(k, hip=(0, 0, -.05 + .008 * wave(t, 0, 4)), hd=(4 * c * wave(t, 0, 6), 3 * c * wave(t, 0, 3), 0), w=(0, 0, 6), vr=6 * wave(t), key=360 * t)
clip('eat', 2.2, eat, extra=lambda t: {'snack': size(1)})

def work(t):       # the walker kneels; she leans out and ratchets the crossbow with a wrench
    b = wave(t); return add(BASE, hip=(0, .02, -.30 + .008 * wave(t, 0, 2)), hr=(-3, -4, 0), w=(-8 + 3 * b, -27, -16 + 9 * b), hd=(-2, -4, -14 - 5 * b), up=.03, rf=1, rh=(-.06, .02 + .10 * b, -.03 + .03 * b), rq=(-20 + 38 * b, -50, 0), bw=(2 * wave(t, .2), 0, 1.5 * b), lids=0, vl=-10, key=360 * t, fl=(.03, 0, 0), fr=(-.03, 0, 0), lens=0)
clip('work', .9, work, extra=lambda t: {'wrench': size(1), **chuff(t, 1, .6)})

def carried(t):
    s, k = wave(t), wave(t, 0, 2); return add(BASE, rt=(0, 0, .42), rr=(5 + 3 * k, 8 * s, 7 * s), free=1, ll=(8 + 24 * k, -10 - 24 * k), lr=(8 - 24 * k, -10 + 24 * k), w=(0, -8 * s, 0), hd=(12, -8 * s, 10 * s), lf=1, rf=1, lh=(.04, .03, .20 + .05 * k), rh=(-.04, .03, .20 - .05 * k),
                                           bw=(-8 + 7 * k, 0, 0), nt=(-8 - 7 * k, 0, 0), key=1080 * t)
clip('carried', 1.1, carried, extra=lambda t: chuff(t, 2, 1.1))

def cheer(t):       # the hen dance
    a, h = wave(t), abs(wave(t)); l, r = max(a, 0), max(-a, 0)
    return add(BASE, hip=(-.09 * a, 0, -.16 + .15 * h), hr=(4 * wave(t, .1, 2), -12 * a, 12 * a), w=(6, 10 * a, -8 * a), hd=(6, 10 * a, 0), fl=(.03 * l, -.10 * l, .24 * l), fr=(-.03 * r, -.10 * r, .24 * r), tl=16 * l, tr=16 * r, lf=1, rf=1, up=.03 + .04 * h,
               lh=(.02 + .05 * a, .10, .24), rh=(-.02 + .05 * a, .10, .24), bw=(26 * l - 8, 0, 0), nt=(26 * r - 8, 0, 0), key=720 * t)
clip('cheer', 1.0, cheer, extra=lambda t: chuff(t, 2, 1.2))

def spawn(t):       # hops in from behind, lands deep, shakes itself, pushes the lens down
    z = track(t, (0, .10), (.14, .62), (.20, .60), (.32, 0), (1, 0)); y = lerp(1.0, 0, clamp(t / .32)); air = 1 - ramp(t, .27, .32)
    s = keys(t, (0, dict(hip=(0, 0, -.30), hr=(-6, 0, 0), w=(-10, 0, 0), lens=1)), (.14, dict(hip=(0, 0, .02), hr=(10, 0, 0), w=(-4, 0, 0), bw=(-14, 0, 0), nt=(-14, 0, 0), hd=(8, 0, 0), up=.05)), (.30, dict(hip=(0, 0, 0), hr=(-4, 0, 0), up=.08, bw=(12, 0, 0), nt=(12, 0, 0))), (.38, dict(hip=(0, -.02, -.36), hr=(-13, 0, 0), w=(-10, 0, 0), hd=(8, 0, 0), up=-.03, lids=1, bw=(-14, 0, 0), nt=(-14, 0, 0))),
             (.50, dict(hip=(0, 0, .04), hr=(5, 0, 0), w=(4, 0, 0), up=.03, bw=(6, 0, 0), nt=(6, 0, 0), lids=0, hd=(0, 0, 0))), (.58, dict(hip=(0, 0, -.05), hr=(0, 7, 9), lf=0, lens=1, up=0)), (.65, dict(hr=(0, -7, -9), lf=1, lh=(.19, -.17, 1.64))), (.72, dict(hr=(0, 5, 6), lh=(.13, -.23, 1.64), lf=1, lens=.9)), (.80, dict(hr=O, lens=0, lh=(.14, -.26, 1.60), lf=1, hd=(-4, 0, -8))), (.90, dict(lf=0, hd=(0, 0, 8))))
    s['rt'] = (0, y, z); tuck = .20 * bump(t, 0, .16, .30); s['fl'] = (0, y - .5 * tuck, z + tuck); s['fr'] = (0, y + .3 * tuck, z + tuck * .8); s['tl'] = s['tr'] = -26 * air * ramp(t, 0, .12); s['key'] = 1440 * t; return s
def spawn_fx(t):
    k = track(t, (.31, .2), (.46, 1.5), (.62, 1.8), (1, 1.8)); z = 1 - ramp(t, .44, .62)
    return {**({'ring': move(.31, .36, -.12 * (1 - z)) * size(k, k, max(k * z, .001))} if .30 < t < .62 else {}), **chuff(t, 3, 1.0 * (1 - ramp(t, .8, 1)))}
clip('spawn', 1.7, spawn, extra=spawn_fx)

m.attack('attack_a', 'Heavy crossbow', 'projectile', .56, 9, '#ffcf3a', bone='bow', at=(-.56, -.85, 1.23), about='One big bolt, then she winds it back with the lever.')
m.attack('attack_b', 'Machine stomp', 'area', .67, .5, '#ffd98a', radius=1.3, effect='push', bone='root', at=(-.31, -.36, .03), about='The right foot comes down hard.')
m.attack('special', 'Net shot', 'projectile', .90, 7, '#f3f0f4', damage='none', radius=1.0, effect='root', bone='launch', at=(.57, -.55, 1.12), about='A weighted net holds what it hits.')
m.done()
