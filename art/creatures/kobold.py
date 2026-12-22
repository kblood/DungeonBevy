"""Kobold: the trap maker. A little rust-red lizard with a brass brow lamp, a tool belt, a spare snap trap on its back
and a spear forged from a broken one. Left-handed: the left hand works (sling, hammer, trap, snack), the right keeps the spear."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

RUST, DEEP, CREAM, PLUM = '#b84726', '#842d24', '#f0cc8e', '#4b2340'
LEATHER, HIDE, BRASS, IRON, OXIDE = '#54351f', '#7d5230', '#d9a441', '#7f838c', '#9a5a3a'
GLOVE = '#6b2530'                                                          # dark hands and feet
SCARF, MOSS, WOOD, BONE, AMBER = '#7f4ca6', '#6f7d3a', '#8a6238', '#f3e6c4', '#ffb23e'
m = Model('kobold', 'Kobold', height=1.1, side='dungeon', about='Builds and repairs traps. Curious, tidy and very proud of its spear.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('hips', (0, .10, .42), (0, .04, .54), 'root')
m.bone('chest', (0, .03, .55), (0, -.03, .72), 'hips')
m.bone('neck', (0, -.05, .73), (0, -.10, .82), 'chest')
m.bone('head', (0, -.10, .83), (0, -.13, 1.02), 'neck')
m.bone('jaw', (0, -.15, .85), (0, -.42, .82), 'head')
m.bone('lids', (0, -.235, .965), (0, -.235, 1.03), 'head')
m.bone('lamp', (.025, -.262, 1.07), (.025, -.32, 1.12), 'head')
m.bone('scarf', (.11, .0, .775), (.17, .14, .68), 'chest')
m.bone('pack', (0, .15, .69), (0, .25, .73), 'chest')
m.bone('tools', (.17, .07, .46), (.19, .07, .30), 'hips')
TAIL = [(0, .18, .43), (0, .33, .36), (0, .48, .29), (0, .63, .245), (0, .78, .24), (0, .93, .29)]
for i in range(5): m.bone(f'tail{i + 1}', TAIL[i], TAIL[i + 1], f'tail{i}' if i else 'hips')
m.bones_lr('arm', (.145, -.03, .68), (.26, .04, .54), 'chest')
m.bones_lr('fore', (.26, .04, .54), (.29, -.13, .43), 'arm')
m.bones_lr('hand', (.29, -.13, .43), (.30, -.20, .42), 'fore')
m.bones_lr('leg', (.10, .10, .42), (.15, -.06, .30), 'hips')
m.bones_lr('shin', (.15, -.06, .30), (.15, .10, .15), 'leg')
m.bones_lr('foot', (.15, .10, .15), (.15, -.06, .03), 'shin')
GR, GL = Vector((-.30, -.185, .42)), Vector((.30, -.185, .42))              # the grips in the rest pose
m.bone('spear', GR, GR + Vector((0, 0, .3)), 'hand_r')
m.bone('chain', (-.30, -.185, 1.12), (-.30, -.185, .95), 'spear')
m.bone('trail', (-.30, -.185, 1.30), (-.30, -.185, 1.6), 'spear', hidden=True)
m.bone('sling', GL, GL + Vector((0, 0, -.3)), 'hand_l', hidden=True)
m.bone('stone', GL + Vector((0, 0, -.34)), GL + Vector((0, 0, -.44)), 'sling', hidden=True)
m.bone('hammer', GL, GL + Vector((0, 0, .2)), 'hand_l', hidden=True)
m.bone('snack', GL + Vector((0, 0, .02)), GL + Vector((0, 0, .15)), 'hand_l', hidden=True)
TC = Vector((0, -.56, .035))                                               # the trap on the floor
m.bone('trap', TC, TC + Vector((0, 0, .15)), 'root', hidden=True)
m.bone('trapf', TC, TC + Vector((0, -.18, 0)), 'trap')
m.bone('trapb', TC, TC + Vector((0, .18, 0)), 'trap')
m.bone('teeth', (0, -.56, 0), (0, -.56, .3), 'root', hidden=True)
m.bone('spark', (0, -.56, .09), (0, -.56, .3), 'root', hidden=True)
m.bone('hatch', (0, 0, .0), (0, 0, .2), 'root', hidden=True)
m.bone('lid', (0, .32, .03), (0, -.3, .03), 'hatch')

# ---- small helpers for shapes
def bx(bone, lo, hi, color, **kw):                                         # plain box, 12 triangles
    (a, b, c), (d, e, f) = lo, hi
    m.raw([(a, b, c), (d, b, c), (d, e, c), (a, e, c), (a, b, f), (d, b, f), (d, e, f), (a, e, f)],
          [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
def tooth(bone, a, b, r, color=BONE, **kw): m.tube([a, b], [r, r * .1], color, bone, seg=3, **kw)
def trap(at, rot, s, base, front, back):
    """Snap trap: ring, two toothed jaws, spring ears, glowing plate. Lies flat and open; rot turns it."""
    f = lambda x, y, z: Vector(at) + rot.q @ (Vector((x, y, z)) * s)
    m.tube([f(.13 * cos(a), .13 * sin(a), -.012) for a in [i * 2 * pi / 7 for i in range(8)]], .017 * s, OXIDE, base, seg=3)
    m.tube([f(-.26, 0, -.005), f(-.18, 0, .012), f(.18, 0, .012), f(.26, 0, -.005)], [.03 * s, .026 * s, .026 * s, .03 * s], IRON, base, seg=4, flat=.55, metal=True)
    m.lathe(base, f(0, 0, .012), [(.062 * s, 0), (.062 * s, .016 * s), (.045 * s, .026 * s)], AMBER, seg=7, rot=rot, glow=2.5)
    for k, b in ((-1, front), (1, back)):
        an = [i * pi / 5 for i in range(6)]
        m.tube([f(.18 * cos(a), k * .18 * sin(a), .012) for a in an], .020 * s, IRON, b, seg=3, metal=True)
        for a in [(i + .5) * pi / 5 for i in range(5)]: tooth(b, f(.18 * cos(a), k * .18 * sin(a), .015), f(.165 * cos(a), k * .165 * sin(a), .095), .022 * s)

# ---- body
m.tube([(0, .15, .36), (0, .12, .42), (0, .085, .49), (0, .03, .59), (0, -.02, .69), (0, -.05, .77)], [.09, .145, .16, .155, .135, .085], RUST, ['hips', 'hips', 'chest'], seg=10, color2=DEEP)
m.ball('hips', (0, .0, .47), (.115, .10, .115), CREAM, seg=8, rings=5, rot=rx(-25))
m.tube([(0, .06, .545), (0, .01, .62), (0, -.025, .70), (0, -.045, .755)], [.168, .17, .152, .11], LEATHER, 'chest', seg=10)      # vest
m.ball('chest', (0, -.10, .63), (.095, .10, .13), CREAM, seg=8, rings=5, rot=rx(-20))
m.tube([(0, -.02, .72), (0, -.065, .81), (0, -.10, .90)], [.09, .08, .09], RUST, ['chest', 'neck', 'head'], seg=8)
# tail, bands, spines, and a brass nut it found somewhere
m.tube([(0, .10, .45)] + TAIL, [.12, .10, .078, .06, .046, .032, .008], DEEP, ['hips', 'tail1', 'tail2', 'tail3', 'tail4', 'tail5'], seg=8, color2=RUST)
for i, r in ((1, .083), (2, .065), (3, .051)):
    p, q = Vector(TAIL[i]), Vector(TAIL[i + 1]); m.tube([p.lerp(q, .35), p.lerp(q, .6)], [r, r * .94], PLUM, f'tail{i + 1}', seg=7)
m.tube([(0, .80, .245), (0, .845, .26)], .048, BRASS, 'tail5', seg=6, metal=True)
for b, y, z, h in (('hips', .23, .50, .10), ('tail1', .31, .43, .095), ('tail2', .45, .36, .08), ('tail3', .59, .30, .065), ('tail4', .72, .275, .05)):
    m.spike(b, (0, y, z - .03), (0, y + h * .75, z + h * .8), .036 * (h * 6 + .35), PLUM, seg=3)

# ---- head
m.ball('head', (0, -.14, .92), (.17, .17, .145), RUST, seg=10, rings=6, color2='#c95a2e')
m.tube([(0, -.18, .915), (0, -.31, .905), (0, -.42, .89), (0, -.475, .885)], [(.14, .095), (.105, .066), (.08, .05), (.045, .03)], RUST, 'head', seg=8, color2='#c95a2e')
m.tube([(0, -.15, .845), (0, -.30, .828), (0, -.41, .828), (0, -.45, .835)], [(.115, .05), (.09, .036), (.066, .028), (.03, .018)], CREAM, 'jaw', seg=8)
m.tube([(0, -.24, .862), (0, -.41, .858)], [(.05, .014), (.035, .01)], '#d86a7a', 'jaw', seg=5)                       # tongue
for x, y, l in ((.078, -.36, .05), (.066, -.42, .045), (.095, -.29, .035)): tooth('head', (x, y, .865), (x * 1.06, y - .005, .865 - l), .014, mirror=True)
tooth('jaw', (.058, -.395, .84), (.068, -.40, .905), .015)                                                            # the snaggle tooth
m.tube([(0, -.225, 1.035), (0, -.31, .985), (0, -.43, .948)], [(.03, .018), (.042, .02), (.012, .012)], PLUM, 'head', seg=4)
m.ball('head', (.03, -.462, .912), (.018, .02, .016), PLUM, seg=5, rings=3, mirror=True)
m.ball('head', (.108, -.235, .965), .062, '#eef27c', seg=8, rings=5, glow=1.3, mirror=True)
m.ball('head', (.136, -.283, .972), (.014, .014, .038), '#160a12', seg=6, rings=4, rot=rz(28), mirror=True)
m.lathe('lids', (.108, -.235, .965), [(.069, -.004), (.062, .032), (.038, .058), (.006, .07)], DEEP, seg=8, rot=rx(28), mirror=True)
for a, b in (((.14, -.10, .93), (.25, .03, .99)), ((.145, -.10, .88), (.235, .04, .89)), ((.12, -.10, .84), (.18, .02, .80))): m.spike('head', a, b, .038, PLUM, seg=3, mirror=True)
m.tube([(.09, -.06, 1.0), (.125, .0, 1.075), (.13, .075, 1.12)], [.042, .03, .005], BONE, 'head', seg=5)               # one good horn ...
m.tube([(-.09, -.06, 1.0), (-.122, -.005, 1.065)], [.042, .035], BONE, 'head', seg=5)                                  # ... and one capped stump
m.lathe('head', (-.118, -.012, 1.057), [(.043, 0), (.043, .025), (.02, .042)], BRASS, seg=6, rot=ry(-22) * rx(38), metal=True)
m.spike('head', (0, .0, .99), (0, .11, 1.05), .045, PLUM, seg=3)
m.lathe('head', (0, -.14, 1.005), [(.12, -.025), (.151, -.018), (.146, .014), (.11, .024)], LEATHER, seg=10, rot=rx(14))
AIM = rx(-52)
m.lathe('head', (.025, -.235, 1.05), [(.04, -.035), (.058, -.01), (.056, .02), (.078, .045), (.078, .058)], BRASS, seg=7, rot=AIM, metal=True)
m.lathe('lamp', (.025, -.235, 1.05), [(.064, .05), (.062, .072), (.044, .094), (.012, .104)], AMBER, seg=7, rot=AIM, glow=5)

# ---- clothes and gear
m.lathe('chest', (0, -.045, .765), [(.095, -.045), (.14, -.02), (.135, .015), (.095, .045)], SCARF, seg=10, rot=rx(-22))
m.plate('chest', [(-.10, .055), (0, -.10), (.10, .055)], .05, SCARF, at=(0, -.185, .70), rot=rx(-8))
m.ball('scarf', (.115, .0, .775), .038, SCARF, seg=6, rings=4)
m.tube([(.115, .01, .775), (.165, .08, .75), (.20, .17, .69)], [(.02, .016), (.04, .012), (.05, .008)], SCARF, 'scarf', seg=4)
m.tube([(.115, .01, .765), (.18, .05, .71), (.235, .10, .62)], [(.02, .016), (.034, .012), (.04, .008)], '#68398c', 'scarf', seg=4)
m.lathe('hips', (0, .088, .475), [(.14, -.03), (.176, -.024), (.176, .022), (.14, .03)], LEATHER, seg=10, rot=rx(-24))
m.box('hips', (0, -.075, .41), (.085, .03, .065), BRASS, rot=rx(-24), metal=True)
bx('tools', (.155, -.01, .34), (.225, .11, .45), MOSS); bx('tools', (.15, -.017, .435), (.236, .117, .475), HIDE); bx('tools', (.23, .035, .41), (.243, .065, .45), BRASS)
m.tube([(.185, .145, .47), (.195, .15, .31)], .014, IRON, 'tools', seg=5, metal=True); m.tube([(.17, .15, .29), (.195, .15, .315), (.225, .15, .285)], .017, IRON, 'tools', seg=4, metal=True)
m.tube([(-.185 + .02 * cos(a), .06 + .062 * sin(a), .42 + .062 * cos(a)) for a in [i * 2 * pi / 7 for i in range(8)]], .022, '#c9ad78', 'hips', seg=4)    # rope coil
bx('hips', (-.185, -.055, .36), (-.15, -.02, .48), WOOD); bx('hips', (-.192, -.06, .48), (-.143, -.015, .53), IRON, metal=True)          # chisel
m.tube([(.13, -.07, .72), (0, -.175, .64), (-.14, -.06, .55)], .02, HIDE, 'chest', seg=4)
trap((0, .175, .685), rx(68), .92, 'pack', 'pack', 'pack')
m.tube([(-.05, .1, .6), (0, .13, .685), (.05, .1, .77)], .02, HIDE, 'pack', seg=4)

# ---- limbs
m.tube([(.12, -.03, .69), (.20, .0, .62), (.26, .04, .54), (.28, -.05, .485), (.29, -.13, .43)], [.062, .056, .05, .05, .042], GLOVE, ['arm_l', 'fore_l'], seg=6, color2=RUST, mirror=True)
m.tube([(.268, -.015, .505), (.288, -.10, .447)], [.062, .056], HIDE, 'fore_l', seg=7); m.tube([(-.283, -.08, .462), (-.288, -.105, .445)], .058, BRASS, 'fore_r', seg=7, metal=True)
m.lathe('arm_r', (-.17, -.02, .705), [(.098, -.035), (.082, .015), (.03, .048), (.022, .085)], OXIDE, seg=7, rot=ry(-34), metal=True)   # pot lid as shoulder plate
m.ball('hand_l', (.297, -.158, .42), (.05, .045, .055), GLOVE, seg=6, rings=4, mirror=True)
for z in (.458, .42, .382): m.tube([(.342, -.165, z), (.342, -.235, z), (.262, -.235, z - .006)], [.022, .025, .005], GLOVE if z == .42 else '#7d2c32', 'hand_l', seg=4, mirror=True)
m.tube([(.26, -.15, .44), (.252, -.205, .47), (.285, -.235, .482)], [.022, .02, .005], GLOVE, 'hand_l', seg=4, mirror=True)
m.tube([(.085, .11, .45), (.135, .02, .37), (.15, -.06, .30)], [.105, .09, .058], RUST, 'leg_l', seg=7, mirror=True)
m.tube([(.15, -.07, .305), (.15, .02, .225), (.15, .10, .15)], [.055, .05, .038], GLOVE, 'shin_l', seg=6, color2=RUST, mirror=True)
m.tube([(-.15, -.02, .262), (-.15, .06, .187)], [.06, .052], BONE, 'shin_r', seg=7)                                   # bandage
m.tube([(.15, .115, .165), (.15, .05, .09), (.15, -.01, .04)], [.04, .038, .042], GLOVE, 'foot_l', seg=6, mirror=True)
for d in (-.045, 0, .045):
    m.tube([(.15 + d * .5, -.0, .034), (.15 + d, -.085 + abs(d) * .4, .032), (.15 + d * 1.2, -.12 + abs(d) * .4, .022)], [.03, .029, .018], '#7d2c32', 'foot_l', seg=4, mirror=True)
    tooth('foot_l', (.15 + d * 1.2, -.112 + abs(d) * .4, .028), (.15 + d * 1.35, -.17 + abs(d) * .4, .006), .017, mirror=True)

# ---- the spear: an ash pole, a broken snap trap and a lock on a chain
SX, SY = GR.x, GR.y
m.tube([(SX, SY, .0), (SX, SY, .55), (SX, SY, 1.14)], [.021, .023, .021], WOOD, 'spear', seg=6)
m.tube([(SX, SY, .36), (SX, SY, .50)], .028, SCARF, 'spear', seg=6)
m.lathe('spear', (SX, SY, 1.08), [(.03, 0), (.042, .02), (.042, .09), (.03, .11)], IRON, seg=6, metal=True)
m.tube([(SX + .135 * cos(a), SY, 1.31 + .135 * sin(a)) for a in [pi * (.93 + i * 1.14 / 6) for i in range(7)]], [.006, .02, .025, .028, .025, .02, .006], OXIDE, 'spear', seg=4, metal=True)
for i in range(4):
    a = pi * (1.17 + i * .22); tooth('spear', (SX + .13 * cos(a), SY, 1.31 + .13 * sin(a)), (SX + .06 * cos(a), SY, 1.335 + .05 * sin(a)), .02, IRON)
m.plate('spear', [(-.0, -.10), (.036, .03), (0, .17), (-.036, .03)], .035, '#c8ccd2', at=(SX, SY, 1.29), metal=True)
for i in range(3): w, d = ((.017, .007), (.007, .017))[i % 2]; bx('chain', (SX - w, SY - .045 - d, 1.06 - i * .042), (SX + w, SY - .045 + d, 1.11 - i * .042), IRON, metal=True)
bx('chain', (SX - .034, SY - .064, .92), (SX + .034, SY - .026, .982), BRASS, metal=True)

# ---- effect props
for x, y, l in ((0, 0, .42), (.07, 0, .26), (-.07, 0, .26)): m.tube([(SX + x, SY + y, 1.12 - l), (SX + x, SY + y, 1.40), (SX + x * .5, SY + y, 1.52)], [.003, .016, .003], '#ffd98a', 'trail', seg=4, glow=3)
for x in (-.012, .012): m.tube([(GL.x + x, GL.y, GL.z), (GL.x + x * 3.2, GL.y, GL.z - .20), (GL.x + x * 2.5, GL.y, GL.z - .33)], .013, '#c9ad78', 'sling', seg=3)
m.ball('sling', GL + Vector((0, 0, -.35)), (.066, .055, .03), LEATHER, seg=6, rings=3)
m.ball('stone', GL + Vector((0, 0, -.335)), .058, '#ff8a2e', seg=6, rings=4, jitter=.004, glow=4)
m.tube([GL + Vector((0, 0, -.07)), GL + Vector((0, 0, .20))], .019, WOOD, 'hammer', seg=5); bx('hammer', GL + Vector((-.04, -.095, .16)), GL + Vector((.04, .075, .245)), IRON, metal=True)
m.tube([GL + Vector((0, 0, -.05)), GL + Vector((0, 0, .06))], [.022, .028], CREAM, 'snack', seg=6)
m.lathe('snack', GL + Vector((0, 0, .05)), [(.075, 0), (.078, .018), (.05, .055), (.015, .07)], '#a65ad0', seg=8, glow=1.0)
trap(TC, Pose(), 1.15, 'trap', 'trapf', 'trapb')
for i in range(9):
    a = i * 2 * pi / 9; c, s = cos(a), sin(a)
    m.tube([(.62 * c, -.56 + .62 * s, -.02), (.62 * c, -.56 + .62 * s, .16), (.50 * c, -.56 + .50 * s, .30)], [.065, .055, .004], IRON, 'teeth', seg=3, metal=True)
m.tube([(.62 * cos(a), -.56 + .62 * sin(a), .02) for a in [i * 2 * pi / 12 for i in range(13)]], .024, AMBER, 'teeth', seg=3, glow=3)
for i in range(7):
    a = i * 2 * pi / 7 + .3; r = .12 + .05 * (i % 2); m.tube([(.03 * cos(a), -.56 + .03 * sin(a), .10), (r * cos(a), -.56 + r * sin(a), .16 + .06 * (i % 3))], [.012, .002], '#ffe08a', 'spark', seg=3, glow=5)
bx('hatch', (-.27, -.29, -.02), (.27, .29, .006), '#0d0a10')
for lo, hi in (((-.33, -.35, -.02), (.33, -.28, .05)), ((-.33, .28, -.02), (.33, .35, .05)), ((-.33, -.28, -.02), (-.26, .28, .05)), ((.26, -.28, -.02), (.33, .28, .05))): bx('hatch', lo, hi, OXIDE)
for i in range(4): bx('lid', (-.255 + i * .13, -.28, .018), (-.135 + i * .13, .30, .052), WOOD if i % 2 else '#74502c')
for y in (-.2, .16): bx('lid', (-.26, y, .05), (.26, y + .05, .062), IRON, metal=True)

# ---- pose helpers
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.12, -1, 0)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.12, -1, 0))]
OFF = {'_l': GL - m.bones['fore_l'][1], '_r': GR - m.bones['fore_r'][1]}
GR0, QR0 = Vector((-.35, -.23, .45)), ry(-7) * rx(-5)                       # spear at ease, its foot on the floor
GL0, QL0 = Vector((.235, -.27, .55)), rz(-22) * rx(12)                      # free hand held up before the chest

def V(v): return Vector(v)
def turn(p, b, q, keep=None):
    """Bone b gets this rotation in model space, whatever its parents do."""
    par = m.bones[b][2]; o = p.get(b, Pose()); p[b] = Pose(m.deltas(p, par)[par].to_quaternion().inverted() @ q.q, o.loc, o.s)
def put(p, b, at, q, s=1.0):
    """Bone b's head goes to a point in model space, with this rotation in model space."""
    par = m.bones[b][2]; d = m.deltas(p, par)[par]; p[b] = Pose(d.to_quaternion().inverted() @ q.q, (d.inverted() @ V(at)) - m.bones[b][0], (s, s, s))
def arm(p, s, grip, q=Pose(), bend=None):
    k = 1 if s == '_l' else -1
    m.reach(p, 'arm' + s, 'fore' + s, V(grip) - q.q @ OFF[s], bend or (.7 * k, .9, -.25), last='hand' + s, last_pose=q)
def feet(p, l=(0, 0, 0), r=(0, 0, 0), tl=0, tr=0, out=.12):
    for g, d, a, k in zip(LEGS, (l, r), (tl, tr), (1, -1)): m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + V(d), (out * k, -1, 0), last=g['f'], last_pose=rx(a))
def tail(t, yaw=lambda t: 0, pitch=lambda t: 0, lag=.045):
    """Each joint repeats the one before it a little later."""
    return {f'tail{i + 1}': rz(yaw(t - lag * i)) * rx(pitch(t - lag * i)) for i in range(5)}
def pose(p, gr=GR0, qr=QR0, gl=GL0, ql=QL0, two=None, legs=True, swing=0):
    """Body first, then the feet, the spear hand, and the left hand (two: height on the pole that it holds)."""
    p = dict(p)
    if legs is True: feet(p)
    elif legs: feet(p, **legs)
    if gr is not None: arm(p, '_r', gr, qr)
    if two is not None:
        k = two if isinstance(two, tuple) else (two, 1)
        g = m.point(p, 'spear', (SX, SY, k[0])); arm(p, '_l', V(gl).lerp(g, k[1]), Pose(ql.q.slerp(qr.q, k[1])))
    elif gl is not None: arm(p, '_l', gl, ql)
    turn(p, 'chain', rx(swing)); return p
def lamp(t, n=3): return {'lamp': size(1 + .05 * wave(t, 0, n) + .03 * wave(t, .3, n * 2 + 1))}
def blink(t, *at): return rx(-80 * max([bump(t, a - .025, a, a + .035) for a in at] + [0]))

# ---- clips
def idle(t):
    b = wave(t); tilt = track(t, (0, 0), (.10, 0), (.16, 20), (.40, 20), (.46, -17), (.72, -17), (.80, 0), (1, 0)); look = track(t, (0, 0), (.10, 0), (.15, 13), (.40, 16), (.47, -16), (.72, -12), (.80, 0), (1, 0))
    p = merge({'hips': move(0, 0, -.007 + .007 * b) * rz(.12 * look), 'chest': rx(1.8 * b) * rz(.2 * look), 'neck': rz(.35 * look) * rx(4 * bump(t, .12, .3, .5)), 'head': ry(tilt) * rz(.6 * look) * rx(-1.5 * b),
               'lids': blink(t, .13, .44, .50, .9), 'jaw': rx(-7 * bump(t, .16, .3, .42)), 'tools': rx(2 * b), 'scarf': rx(3 * wave(t, -.1))}, lamp(t, 5), tail(t, lambda t: 7 * wave(t), lambda t: 2.5 * wave(t, .2)))
    fid = bump(t, .5, .56, .78) * wave(t, 0, 9)
    return pose(p, gl=GL0 + V((0, -.012 * b, .008 * b + .018 * fid)), swing=5 * wave(t, .1))

def walk(t):
    s, c = wave(t, .25), wave(t)
    p = merge({'hips': move(.018 * wave(t, .02), 0, -.028 + .016 * wave(t, .13, 2)) * rx(-9) * rz(-7 * s) * ry(-4 * c), 'chest': rz(13 * s) * rx(-3 + 2 * wave(t, .2, 2)) * ry(4 * c), 'neck': rx(6 - 3 * wave(t, .2, 2)) * rz(-4 * s),
               'head': rx(6 - 3 * wave(t, .1, 2)) * rz(-3 * s) * ry(5 * c), 'tools': rx(9 * wave(t, .3, 2)), 'scarf': rx(-8 + 7 * wave(t, .4, 2)), 'pack': rx(3 * wave(t, .4, 2))}, lamp(t, 2),
              tail(t, lambda t: 11 * wave(t, .25), lambda t: -3 + 3 * wave(t, .1, 2), .07))
    m.step(p, t, LEGS, .36, .085, .6)
    g = m.point(p, 'chest', (-.32, -.20, .50)); return pose(p, g + V((0, -.03 * s, 0)), ry(-9) * rx(-24 + 5 * wave(t, .35, 2)), m.point(p, 'chest', (.25, -.21, .53)) + V((0, .07 * s, .01 * c)), QL0, legs=False, swing=14 * wave(t, .3))

def run(t):
    s, c = wave(t, .25), wave(t)
    p = merge({'hips': move(0, 0, -.045 + .03 * wave(t, .30, 2)) * rx(-24) * rz(-9 * s) * ry(-4 * c), 'chest': rz(16 * s) * rx(-10 + 4 * wave(t, .3, 2)), 'neck': rx(16 - 4 * wave(t, .2, 2)) * rz(-5 * s), 'head': rx(14 - 5 * wave(t, .1, 2)) * rz(-3 * s),
               'jaw': rx(-8 - 4 * wave(t, 0, 2)), 'tools': rx(-14 + 16 * wave(t, .3, 2)), 'scarf': rx(-28 + 14 * wave(t, .4, 2)) * rz(8 * c), 'pack': rx(5 * wave(t, .4, 2))}, lamp(t, 2),
              tail(t, lambda t: 13 * wave(t, .25), lambda t: 5 + 5 * wave(t, .1, 2), .08))
    m.step(p, t, LEGS, .46, .13, .42)
    g = m.point(p, 'chest', (-.30, -.10, .50)); return pose(p, g + V((0, -.05 * s, 0)), rz(5) * rx(-76 + 7 * wave(t, .3, 2)), m.point(p, 'chest', (.26, -.20, .54)) + V((0, .13 * s, -.03 * s)), rx(20), legs=False, swing=30 + 18 * wave(t, .3, 2))

def poke(t):                                                               # .9 s, both hands, a long lunge
    sw = track(t, (0, 0), (.28, -1), (.40, 1), (.56, .9), (.84, 0), (1, 0)); y = track(t, (0, 0), (.27, .10), (.40, -.17), (.56, -.15), (.86, .01), (1, 0))
    k = ramp(t, .04, .22) * (1 - ramp(t, .66, .92)); f = track(t, (0, 0), (.24, 0), (.37, -.24), (.66, -.24), (.84, 0), (1, 0)); up = .07 * bump(t, .24, .31, .38) + .06 * bump(t, .64, .74, .86)
    p = merge({'hips': move(0, y, -.07 * bump(t, .02, .27, .36) - .07 * bump(t, .32, .42, .86)) * rz(14 * sw) * rx(track(t, (0, 0), (.27, 7), (.40, -15), (.56, -12), (.9, 0))),
               'chest': rz(18 * sw) * rx(track(t, (0, 0), (.27, 8), (.41, -13), (.6, -9), (.9, 0))), 'neck': rz(-13 * sw), 'head': rz(-16 * sw) * rx(track(t, (0, 0), (.27, -10), (.41, 24), (.6, 16), (.92, 0))) * ry(-8 * bump(t, .05, .25, .38)),
               'jaw': rx(-20 * bump(t, .32, .42, .75)), 'lids': rx(-26 * bump(t, .05, .25, .8)), 'scarf': rx(-30 * bump(t, .32, .44, .8)), 'tools': rx(-22 * bump(t, .3, .42, .7) + 14 * bump(t, .5, .7, .95))}, lamp(t),
              tail(t, lambda t: track(t, (0, 0), (.25, 9), (.42, -13), (.62, 5), (.85, 0)), lambda t: track(t, (0, 0), (.25, 1.5), (.42, -9), (.65, 0), (.9, 0))))
    g = track(t, (0, tuple(GR0)), (.27, (-.27, .10, .57)), (.40, (-.20, -.50, .60)), (.55, (-.20, -.47, .58)), (.78, (-.30, -.18, .50)), (1, tuple(GR0)))
    q = blend({'a': QR0}, {'a': rz(track(t, (0, 0), (.27, 3), (.40, 9), (1, 4))) * rx(track(t, (0, -82), (.27, -86), (.40, -93), (.6, -88), (1, -88)))}, k)['a']
    if .30 < t < .56: p['trail'] = size(bump(t, .31, .40, .56))
    return pose(p, g, q, two=(.74, k), legs=dict(l=(0, f, up), r=(0, .05 * bump(t, .3, .42, .8), 0), tl=-14 * bump(t, .24, .31, .38), tr=0), swing=40 * bump(t, .3, .46, .7) - 26 * bump(t, .5, .7, .95))

def shot(t):                                                               # 1.2 s, two turns over the head, then the throw
    k = ramp(t, .06, .2) * (1 - ramp(t, .74, .95)); a = 720 * clamp((t - .14) / .48) ** 1.25; fol = ramp(t, .60, .72); tw = track(t, (0, 0), (.22, .7), (.50, 1), (.64, -1), (.74, -.9), (.96, 0), (1, 0))
    w = bump(t, .12, .4, .62); r = math.radians(a)
    p = merge({'hips': move(-.02 * k + .015 * w * sin(r), track(t, (0, 0), (.5, .05), (.64, -.08), (.95, 0)), -.03 * k) * rz(10 * tw) * rx(track(t, (0, 0), (.5, 7), (.64, -12), (.76, -10), (.96, 0))),
               'chest': rz(20 * tw) * rx(track(t, (0, 0), (.5, 7), (.64, -15), (.76, -12), (.96, 0))) * ry(-6 * w + 4 * w * sin(r)), 'neck': rz(-11 * tw), 'head': rz(-15 * tw) * ry(track(t, (0, 0), (.3, -14), (.56, -10), (.64, 6), (1, 0))) * rx(track(t, (0, 0), (.5, -8), (.64, 14), (.76, 12), (.96, 0))),
               'jaw': rx(-16 * bump(t, .56, .66, .9)), 'lids': rx(-34 * bump(t, .2, .5, .64)), 'scarf': rz(12 * w * sin(r)) * rx(-20 * bump(t, .58, .68, .9)), 'tools': rx(-14 * bump(t, .58, .68, .9))}, lamp(t),
              tail(t, lambda t: -8 * w * sin(r - 1) + track(t, (0, 0), (.5, -7), (.68, 11), (1, 0)), lambda t: track(t, (0, 0), (.45, 1), (.66, -8), (.9, 0))))
    gl = track(t, (0, tuple(GL0)), (.17, (.42, -.14, .90)), (.54, (.36, -.02, 1.02)), (.60, (.27, -.24, 1.05)), (.68, (.13, -.50, .66)), (.78, (.12, -.44, .52)), (1, tuple(GL0)))
    gl = V(gl) + V((sin(r), -cos(r), 0)) * .035 * w
    p = pose(p, GR0, QR0, gl, QL0, swing=6 * w * sin(r))
    if .05 < t < .95:
        s = ramp(t, .05, .12) * (1 - ramp(t, .84, .95)); ang = track(t, (0, 0), (.06, 10), (.17, 95), (.60, 100), (.68, 80), (.80, -25), (.90, 12), (1, 0)); p['sling'] = size(s); turn(p, 'sling', rz(a) * rx(ang))
        if t < .625: p['stone'] = size(1)
    return p

def snare(t):                                                              # 1.9 s: off the back, slammed down, armed, hop, SNAP
    down = bump(t, .30, .42, .56); hop = bump(t, .52, .575, .645); back = ramp(t, .52, .64) * (1 - ramp(t, .84, .94)); s = ramp(t, .84, .89) * (1 - ramp(t, .89, .94)); laugh = bump(t, .68, .76, .88) * wave(t, 0, 14)
    rear = bump(t, 0, .13, .27); lift = bump(t, .16, .29, .40)
    p = merge({'hips': move(0, -.09 * down + .17 * back, -.17 * down + .10 * hop - .06 * bump(t, .62, .67, .76) + .03 * lift + .012 * laugh) * rx(-26 * down + 6 * lift + 6 * bump(t, .6, .66, .8)) * rz(12 * rear),
               'chest': rx(-32 * down + 12 * lift + 8 * bump(t, .6, .67, .8) + 5 * laugh) * rz(20 * rear), 'neck': rz(16 * rear) * rx(12 * down), 'head': rz(24 * rear) * rx(22 * down - 8 * bump(t, .6, .67, .74) + 9 * laugh) * ry(16 * bump(t, .7, .78, .9)),
               'jaw': rx(-22 * bump(t, .60, .68, .9) - 8 * laugh), 'lids': rx(-55 * bump(t, .60, .65, .70) - 30 * bump(t, .7, .78, .9)), 'tools': rx(-20 * down + 18 * hop), 'scarf': rx(14 * down - 26 * hop)}, lamp(t),
              tail(t, lambda t: 9 * bump(t, 0, .14, .3) + 9 * bump(t, .66, .76, .9) * wave(t, 0, 7), lambda t: 6 * bump(t, .15, .3, .42) - 5 * bump(t, .32, .44, .56) - 13 * bump(t, .52, .62, .78)))
    pk = m.point(p, 'chest', (.15, .15, .74)); g = track(t, (0, tuple(GL0)), (.12, tuple(pk)), (.18, tuple(pk)), (.29, (.17, -.22, 1.05)), (.40, (.05, -.44, .11)), (.50, (.05, -.44, .13)), (.60, (.27, -.10, .74)), (.72, (.26, -.14, .72)), (.84, (.24, -.2, .6)), (1, tuple(GL0)))
    f = (0, .17 * back, .13 * hop + .06 * s)
    p = pose(p, V(GR0) + V((-.02 * down, .17 * back + .03 * down, .13 * hop + .05 * s)), QR0, g, QL0, legs=dict(l=f, r=(0, .17 * back, .11 * hop + .06 * bump(t, .87, .91, .96)), out=.12 + .5 * down), swing=24 * hop - 14 * bump(t, .6, .7, .85))
    p['pack'] = size((1 - ramp(t, .16, .19)) + ramp(t, .92, 1))
    if .16 < t < .93:
        c = m.point(p, 'hand_l', (.30, -.20, .36)); u = ramp(t, .35, .41); at = c.lerp(TC, u); q = rx(track(t, (.16, 70), (.29, 60), (.41, 0))); z = -.12 * ramp(t, .84, .93)
        put(p, 'trap', at + V((0, 0, z)), q, max(.001, lerp(.8, 1, u) * ramp(t, .15, .18) * (1 - ramp(t, .85, .93))))
        shut = track(t, (0, 80), (.41, 80), (.45, -6), (.48, 0), (.615, 0), (.64, 88), (.67, 76), (.70, 84), (1, 84)); p['trapf'], p['trapb'] = rx(shut), rx(-shut)
    if .60 < t < .9: k = ramp(t, .60, .645) * (1 - ramp(t, .78, .89)); p['teeth'] = size(max(.001, .55 + .45 * k)) * move(0, 0, -.34 * (1 - k)) if k > .02 else size(.001)
    if .61 < t < .75: p['spark'] = size(1.6 * bump(t, .61, .65, .75))
    return p

def hit(t):
    k = track(t, (0, 0), (.2, 1), (.5, .55), (1, 0)); r = track(t, (0, 0), (.25, 0), (.5, -.25), (1, 0))
    p = merge({'hips': move(0, .10 * k, -.05 * k) * rx(14 * k) * rz(-10 * k), 'chest': rx(18 * k + 12 * r) * rz(-16 * k), 'neck': rx(-14 * k), 'head': rx(track(t, (0, 0), (.12, -16), (.32, 26), (.6, -6), (1, 0))) * rz(20 * k) * ry(-16 * k), 'jaw': rx(-26 * k), 'lids': rx(-75 * bump(t, 0, .2, .7)),
               'scarf': rx(24 * k), 'tools': rx(24 * k)}, lamp(t, 2), tail(t, lambda t: 9 * bump(t, 0, .3, .9), lambda t: -11 * bump(t, 0, .3, .9), .06))
    return pose(p, GR0 + V((-.03, .07, .03)) * k, ry(-7 - 12 * k) * rx(-5 + 12 * k), GL0 + V((.10, -.02, .24)) * k, rx(40 * k) * QL0, legs=dict(r=(0, .10 * k, .02 * bump(t, 0, .15, .3))), swing=-24 * k)

LIE = {'hips': rx(4), 'chest': rx(-10) * ry(6), 'neck': rx(-8), 'head': rx(14) * ry(-5) * rz(10), 'jaw': rx(-20), 'lids': rx(-82), 'arm_l': rz(-30) * rx(72), 'fore_l': rz(-12) * rx(-26), 'hand_l': rx(-10), 'arm_r': rx(50) * ry(-38), 'fore_r': rx(-20) * ry(-30), 'hand_r': rx(-30),
       'leg_l': rx(4), 'shin_l': rx(16), 'foot_l': rx(-30), 'leg_r': rx(-26) * ry(-20), 'shin_r': rx(26) * ry(-8), 'foot_r': rx(-34), 'tail1': rz(-17) * rx(4), 'tail2': rz(-14), 'tail3': rz(9), 'tail4': rz(14) * rx(-6), 'tail5': rz(12) * rx(-10), 'lamp': size(.35), 'scarf': rx(8), 'tools': rx(8)}
def death(t):                                                              # reels, the knees go, falls on its left side; the lamp dies last
    a = track(t, (0, 0), (.10, 1), (.24, -.5), (.36, .3), (1, .3)); k = ramp(t, .30, .56); drop = ramp(t, .16, .40)
    st = {'hips': move(0, .05 * a, -.03 * abs(a) - .15 * drop) * rx(12 * a) * ry(10 * drop), 'chest': rx(14 * a - 8 * drop) * rz(12 * a), 'neck': ry(8 * a), 'head': rx(16 * a) * ry(-22 * a), 'jaw': rx(-22), 'lids': rx(-30 - 45 * drop), **tail(t, lambda t: 14 * wave(t, 0, 2))}
    st = pose(st, GR0, QR0, GL0 + V((.05, .03, .15 * (1 - drop))), QL0, legs=dict(out=.12 + .4 * drop))
    p = blend(st, LIE, k); f = track(t, (0, 0), (.30, 0), (.56, 90), (.64, 81), (.73, 90), (1, 90))
    p['root'] = ry(f) * move(-.34 * k, 0, .23 * k + .02 * bump(t, .55, .64, .73)); p['head'] = p['head'] * ry(-14 * bump(t, .55, .64, .74)); p['chain'] = Pose()
    fl = 1 - ramp(t, .62, .95); p['lamp'] = size(.35 + .65 * fl * (.75 + .25 * wave(t, 0, 9)))
    s = ramp(t, .24, .62) ** 1.6; bounce = .05 * bump(t, .60, .67, .74); q = Pose((ry(-7) * rx(-5)).q.slerp((rz(-16) * rx(-90) * rz(20)).q, s))
    put(p, 'spear', V(GR0).lerp(V((-.40, .02, .045)), s) + V((0, 0, bounce)), q); p['chain'] = rx(-35 * s) * ry(20 * s); return p

def sleep(t):                                                              # curled round its tail, chin on the floor
    b = wave(t); tw = bump(t, .55, .6, .66)
    p = {'hips': move(-.02, .04, -.245 + .004 * b) * rx(-32) * ry(3), 'chest': rx(-40 - 1.5 * b) * rz(14) * size(1 + .02 * b), 'neck': rx(-22) * rz(12), 'head': rx(92 + 1.5 * b) * rz(14) * ry(8), 'jaw': rx(3 - 4 * max(b, 0)), 'lids': rx(-84), 'lamp': size(.55 + .10 * b),
         'tail1': rx(30) * rz(-28), 'tail2': rz(-46) * rx(4), 'tail3': rz(-46), 'tail4': rz(-42), 'tail5': rz(-30 - 16 * tw) * rx(-14 * tw), 'scarf': rx(20), 'tools': rx(30)}
    p = pose(p, None, None, (.22, -.50, .075), rz(-40) * rx(20), legs=dict(l=(.10, -.10, -.015), r=(-.10, -.10, -.015), out=1.1))
    arm(p, '_r', (-.24, -.46, .075), rz(35) * rx(20)); put(p, 'spear', (-.48, -.10, .045), rz(-5) * rx(-90) * rz(20)); p['chain'] = rx(-30); return p

def eat(t):                                                                # a glowing cave mushroom, bite by bite, bliss
    k = track(t, (0, 0), (.16, 1), (.34, 1), (.50, 0), (1, 0)); ch = bump(t, .30, .36, .96) * wave(t, 0, 7); bite = bump(t, .10, .17, .24) + bump(t, .22, .28, .35); bl = bump(t, .40, .55, .92)
    p = merge({'hips': move(0, 0, -.03 * k), 'chest': rx(-8 * k + 4 * bl), 'neck': rx(-20 * k + 6 * bl), 'head': rz(-12 * k) * rx(-2 * k + 6 * bite + 10 * bl + 2 * ch) * ry(14 * bl * wave(t, 0, 2) + 5 * k), 'jaw': rx(-24 * bite - 7 * max(ch, 0)), 'lids': rx(-80 * bl), 'scarf': rx(3 * ch)}, lamp(t, 4), tail(t, lambda t: 12 * wave(t, 0, 2), lambda t: -4 + 3 * wave(t)))
    p = pose(p, gl=V(GL0).lerp(m.point(p, 'head', (.075, -.37, .775)), k) + V((0, 0, .02 * bite)), ql=rz(-22 + 10 * k) * rx(12)); p['snack'] = size(1); return p

def work(t):                                                               # a snap trap on the floor, a hammer, and critical looks
    up = track(t, (0, .0), (.10, .12), (.36, 1), (.44, 1), (.54, 0), (.60, .10), (.68, 0), (1, 0)); hitk = bump(t, .50, .55, .78); insp = bump(t, .62, .82, 1.0)
    p = merge({'hips': move(0, -.05, -.15 + .035 * up) * rx(-20 + 5 * up), 'chest': rx(-24 + 12 * up - 4 * hitk) * rz(16 * up - 4), 'neck': rx(10) * rz(-6 * up), 'head': rx(4 - 8 * up + 10 * hitk) * ry(20 * insp - 6 * up) * rz(-6 * up), 'jaw': rx(-12 * up), 'lids': rx(-10 - 60 * bump(t, .47, .54, .62)), 'tools': rx(-10 + 8 * up - 16 * hitk), 'scarf': rx(8 - 10 * hitk)},
              lamp(t, 3), tail(t, lambda t: 10 * wave(t), lambda t: -4 + 5 * bump(t, .3, .45, .7)))
    g = V((.05, -.40, .16)).lerp(V((.27, -.12, .72)), up) + V((0, -.06, .06)) * sin(pi * up); p = pose(p, (-.38, -.27, .44), QR0, g, rz(4) * rx(-88 + 112 * up), legs=dict(l=(.03, .02, 0), r=(-.03, .02, 0), out=.5), swing=8 * hitk)
    p['hammer'] = size(1); p['trap'] = move(0, 0, .012 * bump(t, .52, .57, .66)) * rz(3 * bump(t, .52, .57, .7)); j = 26 + 8 * bump(t, .52, .56, .7) * wave(t, 0, 9); p['trapf'], p['trapb'] = rx(j * .2), rx(-j)
    if .5 < t < .74: p['spark'] = size(1.2 * bump(t, .51, .56, .74))
    return p

def carried(t):                                                            # held by the scruff
    s, k, k2 = wave(t), wave(t, 0, 2), wave(t, .25, 2)
    p = merge({'root': move(0, 0, .34 + .015 * k) * ry(8 * s) * rz(7 * wave(t, .2)), 'hips': rx(12 + 5 * k) * ry(-10 * wave(t, -.12)), 'chest': rx(4 + 3 * k2) * ry(-5 * wave(t, -.08)), 'neck': rx(-8), 'head': rx(4 + 5 * k) * rz(20 * wave(t, .1)) * ry(10 * s), 'jaw': rx(-18 - 8 * k), 'lids': rx(10),
               'leg_l': rx(-22 + 34 * k), 'shin_l': rx(26 - 26 * k2), 'foot_l': rx(-26 + 16 * k), 'leg_r': rx(-22 - 34 * k), 'shin_r': rx(26 + 26 * k2), 'foot_r': rx(-26 - 16 * k), 'scarf': rx(10 * k), 'tools': rx(16 * k2)}, lamp(t, 2), tail(t, lambda t: 17 * wave(t, 0, 2), lambda t: 8 + 7 * wave(t, .2), .07))
    return pose(p, m.point(p, 'chest', (-.38, -.20, .62)) + V((0, .05 * k, .05 * k2)), ry(-16 + 10 * s) * rx(-20 + 12 * k), m.point(p, 'chest', (.40, -.20, .82)) + V((.03 * k2, .06 * k2, .09 * k)), ry(20) * rx(50), legs=False, swing=20 * k2)

def cheer(t):                                                              # hops from foot to foot while the tail turns like a propeller
    h = abs(wave(t)); s = wave(t); a = 2 * pi * 2 * t; j = .13 * h
    p = {'hips': move(.03 * s, 0, j - .035 * (1 - h)) * ry(-9 * s) * rx(-4), 'chest': ry(13 * s) * rx(8), 'neck': rx(6) * ry(6 * s), 'head': rx(10 + 6 * wave(t, .1, 2)) * ry(16 * s), 'jaw': rx(-24 - 6 * wave(t, 0, 2)), 'lids': rx(-50), 'tools': rx(20 * wave(t, .1, 2)), 'scarf': rx(-20 + 16 * wave(t, .1, 2)), 'pack': rx(4 * wave(t, .1, 2)),
         'tail1': rx(-16 - 16 * cos(a)) * rz(20 * sin(a)), **{f'tail{i}': rx(-15 * cos(a - .5 * i)) * rz(17 * sin(a - .5 * i)) for i in range(2, 6)}, **lamp(t)}
    return pose(p, m.point(p, 'chest', (-.43, -.17, .86)) + V((0, 0, .05 * wave(t, .1, 2))), ry(-14 + 10 * s) * rx(-10), m.point(p, 'chest', (.46, -.13, .90)) + V((.03 * wave(t, 0, 4), 0, .04 * wave(t, .35, 2))), ry(18 + 20 * wave(t, 0, 4)) * rx(20),
                legs=dict(l=(.03, -.10 * max(s, 0), j + .10 * max(s, 0)), r=(-.03, -.10 * max(-s, 0), j + .10 * max(-s, 0)), tl=22 * max(s, 0), tr=22 * max(-s, 0)), swing=26 * wave(t, .2, 2))

def spawn(t):                                                              # out of its own floor hatch, which shuts under its feet
    z = track(t, (0, -1.75), (.10, -1.75), (.36, .36), (.42, .36), (.54, .05), (.60, .05), (.92, .05), (1, 0)); air = bump(t, .2, .38, .54); sq = bump(t, .51, .58, .72); look = bump(t, .66, .72, .80) - bump(t, .78, .84, .93)
    p = merge({'root': move(0, 0, z), 'hips': move(0, 0, -.13 * sq) * rx(-10 * sq + 4 * air), 'chest': rx(-14 * sq + 8 * air), 'neck': rz(14 * look), 'head': rx(14 * sq - 8 * bump(t, .54, .62, .7) + 10 * air) * rz(26 * look) * ry(12 * look), 'jaw': rx(-20 * air), 'lids': blink(t, .6, .76), 'tools': rx(24 * air), 'scarf': rx(34 * air - 10 * sq)}, lamp(t),
              tail(t, lambda t: 10 * bump(t, .6, .75, .95) * wave(t, 0, 4), lambda t: 12 * bump(t, .1, .36, .5) - 12 * bump(t, .48, .58, .75)))
    o = V((0, 0, z)); fd = V((0, 0, -.10 * air + z)); p = pose(p, GR0 + o + V((.05 * air, 0, .22 * air)), QR0, GL0 + o + V((.07, .06, .32)) * air, rx(40 * air) * QL0, legs=dict(l=fd, r=fd + V((0, .06 * air, 0)), tl=-24 * air, tr=-30 * air, out=.12 + .5 * sq), swing=-20 * air + 16 * sq)
    p['hatch'] = move(0, 0, -z - .05 * ramp(t, .90, 1)) * size(max(.001, 1.12 * ramp(t, -.05, .06) * (1 - ramp(t, .90, .99)))); p['lid'] = rx(track(t, (0, 0), (.10, 6), (.13, 0), (.24, 118), (.30, 108), (.40, 112), (.50, 0), (1, 0))); return p

m.clip('idle', 3.6, idle)
m.clip('walk', .66, walk, speed=.36 / (.6 * .66)); m.clip('run', .42, run, speed=.46 / (.42 * .42))
m.clip('attack_a', .9, poke); m.clip('attack_b', 1.25, shot); m.clip('special', 1.9, snare)
m.clip('hit', .45, hit); m.clip('death', 1.5, death); m.clip('sleep', 3.4, sleep); m.clip('eat', 2.6, eat)
m.clip('work', 1.1, work); m.clip('carried', 1.2, carried); m.clip('cheer', 1.0, cheer); m.clip('spawn', 1.7, spawn)
m.attack('attack_a', 'Spear poke', 'melee', .36, 1.5, '#ffd98a', about='A two-handed lunge; long reach for something so small.')
m.attack('attack_b', 'Sling shot', 'projectile', .775, 8, '#ff8a2e', bone='hand_l', at=tuple(GL), about='Two turns overhead, then an ember-hot slag stone.')
m.attack('special', 'Snap trap', 'area', 1.216, .6, '#ffb23e', radius=1.1, effect='root', about='Slams the trap from its back on the floor and hops clear; iron teeth hold whoever stands there.')
m.done()
