// What an attack does: plays the clip, starts the effect at hit_at and tells who is struck. Used by the attack show and by the battle.
import * as THREE from 'three';
import { EFFECT } from './text.js';

const V = () => new THREE.Vector3(), _a = V(), _b = V();
const smooth = k => { k = Math.min(1, Math.max(0, k)); return k * k * (3 - 2 * k); };
export const flat = (a, b) => Math.hypot(a.pos.x - b.pos.x, a.pos.z - b.pos.z);
export const angleTo = (a, p) => Math.atan2(p.x - a.pos.x, p.z - a.pos.z);

/** How far apart the two should stand for this attack (between their middles). most: upper limit for long shots. */
export function gapFor(a, atk, b, most = 5.5) {
  const touch = a.def.radius + b.def.radius, r = b.def.radius;
  if (atk.friendly) return Math.max(touch + .8, 2.4);
  switch (atk.kind) {
    case 'melee': return Math.max(touch * .92, Math.min(atk.reach * .85 + r * .7, most));
    case 'cone': return Math.max(touch, Math.min((atk.reach || atk.radius || 3) * .65 + r * .5, most));
    case 'area': return aroundSelf(atk) ? Math.max(touch, Math.min((atk.radius || atk.reach || 2) * .7 + r * .5, most)) : Math.max(touch + .5, Math.min(atk.reach * .8, most));
    case 'leap': return Math.max(touch + .8, Math.min((atk.reach || 3) * .9 + r, most));
    default: return Math.max(touch + .8, Math.min((atk.reach || 5) * .85, most));
  }
}
/** An area attack is around the attacker, unless it reaches further than it is wide: then it lands on the target. */
export const aroundSelf = atk => !(atk.reach > (atk.radius || atk.reach) * 1.5);
/** Longest distance at which it can still be used in the battle. */
export function rangeOf(a, atk, b) { return gapFor(a, atk, b, 8) * (atk.kind === 'melee' ? 1.06 : 1.12); }

export class Combat {
  /** rule.foes(a), rule.friends(a): living creatures. rule.strike(attacker, victim, atk, part): what being hit means. */
  constructor(fx, rule) { this.fx = fx; this.rule = rule; this.casts = []; }
  clear() { this.casts = []; }
  casting(a) { return this.casts.some(c => c.a === a); }
  stop(a) { this.casts = this.casts.filter(c => c.a !== a); }
  cast(a, key, target, { done = null, travel = true } = {}) {
    const atk = a.def.attacks[key]; if (!atk) { if (done) done(); return null; }
    a.face(target.pos); const act = a.play(key, { loop: false, fade: .1 }), c = { a, atk, act, target, next: 0, done, from: null };
    if (atk.kind === 'leap' && travel) {
      const need = flat(a, target) - (a.def.radius + target.def.radius) * .8 - (atk.own || 0);
      c.from = a.pos.clone(); c.dir = V().subVectors(target.pos, a.pos).setY(0).normalize(); c.need = Math.max(0, need); c.hop = (atk.lift || 0) < .15 * a.def.height ? .45 * a.def.height : 0;
    }
    this.casts.push(c); return c;
  }
  update() {
    const over = [];
    for (const c of this.casts.slice()) {
      if (!this.casts.includes(c)) continue;
      const t = c.a.cur === c.act ? c.act.time : Infinity, h = c.atk.hits;
      if (c.a.cur !== c.act) { over.push(c); continue; }                       // something else took over (struck, stunned)
      if (c.from) { const k = (t - h[0] * .4) / (h[0] * .6 || .01), s = smooth(k); c.a.pos.copy(c.from).addScaledVector(c.dir, c.need * s); c.a.shift.y = c.hop * Math.sin(Math.PI * Math.min(1, Math.max(0, k))); }
      while (c.next < h.length && t >= h[c.next]) this.fire(c, c.next++);
      if (c.next >= h.length && (!c.act.isRunning() || t >= c.atk.long - .02)) over.push(c);
    }
    for (const c of over) { if (!this.casts.includes(c)) continue; this.casts = this.casts.filter(x => x !== c); c.a.shift.y = 0; if (c.a.cur === c.act) c.a.idle(); if (c.done) c.done(); }
  }
  fire(c, i) {
    const { a, atk, target } = c, fx = this.fx, last = i === atk.hits.length - 1, part = atk.hits.length, goal = out => target.middle(out), h2 = atk.hits[i + 1] || 0;
    const strike = (who) => { for (const b of who) this.rule.strike(a, b, atk, part, last); };
    const later = (time, f) => fx.run(time, () => {}, f), inside = (at, r) => this.rule.foes(a).filter(b => Math.hypot(b.pos.x - at.x, b.pos.z - at.z) <= r + b.def.radius);
    if (atk.friendly) {
      const wide = atk.radius || atk.reach;
      if (atk.kind === 'area' || (atk.kind !== 'self' && wide > 1)) fx.ring(a.pos, Math.max(wide, a.def.radius * 1.5), atk.color, { friendly: true, life: 1 });
      if (atk.kind === 'cone') fx.cone(a, atk, atk.reach || 3, .4, goal);
      fx.aura(a, atk.color);
      const near = atk.kind === 'self' && !(atk.radius > 0) ? [a] : this.rule.friends(a).filter(b => b === a || flat(a, b) <= Math.max(wide, 1.5) + b.def.radius);
      return strike(near);
    }
    switch (atk.kind) {
      case 'projectile': {
        a.source(atk, _a); fx.flashAt(_a, atk.color, .22, .15);
        return fx.shot(_a.clone(), goal, atk, atk.radius > 0 ? .11 + atk.radius * .13 : .07 + a.def.height * .035, () => {
          if (atk.radius > .4) { fx.ring(target.pos, atk.radius, atk.color, { solid: atk.damage === 'physical' }); strike(inside(target.pos, atk.radius)); } else strike([target]);
        });
      }
      case 'cone': {
        const reach = Math.max(atk.reach || atk.radius || 3, 1), spread = Math.min(.75, Math.max(.28, atk.radius ? atk.radius / reach : .42)); fx.cone(a, atk, reach, spread, goal);
        const yaw = a.yaw; return later(.2, () => strike(this.rule.foes(a).filter(b => { if (b === target && flat(a, b) <= reach + b.def.radius + .3) return true; let d = Math.abs(angleTo(a, b.pos) - yaw) % 6.283; if (d > Math.PI) d = 6.283 - d; return flat(a, b) <= reach + b.def.radius && d < Math.atan(spread) + .15; })));
      }
      case 'area': {
        const self = aroundSelf(atk), r = Math.max(.8, atk.radius || atk.reach || 2), at = (self ? a : target).pos.clone();
        fx.ring(at, r, atk.color, { sky: !self, solid: atk.damage === 'physical' }); return later(self ? .16 : .3, () => { const who = inside(at, r); if (!self) fx.hit(_b.copy(at).setY(.4).clone(), atk.color, .6); strike(who); });
      }
      case 'beam': {
        fx.beam(a, atk, goal, last ? .7 : h2 - atk.hits[i] + .1, atk.effect === 'drain'); return later(.14, () => { strike([target]); if (atk.effect === 'drain' && last) fx.sign(a, EFFECT.heal[0], EFFECT.heal[1]); });
      }
      case 'leap': {
        const at = V().subVectors(target.pos, a.pos).setY(0).normalize().multiplyScalar(a.def.radius).add(a.pos); fx.ring(at, Math.max(1, atk.radius || 1.1), atk.color, { solid: true, life: .55 }); fx.hit(target.middle(V()), atk.color, .55);
        return strike(atk.radius > .4 ? [...new Set([target, ...inside(target.pos, atk.radius)])] : [target]);
      }
      default: {
        const far = flat(a, target); fx.slash(a, Math.min(Math.max(atk.reach || 1, a.def.radius + .3), Math.max(far, a.def.radius + .3)) * 1.02, atk.color, i);
        const who = atk.radius > .4 ? [...new Set([target, ...inside(target.pos, atk.radius)])] : [target];
        for (const b of who) { b.middle(_b); _a.subVectors(a.pos, b.pos).setY(0).normalize(); _b.addScaledVector(_a, b.def.radius * .7); fx.hit(_b.clone(), atk.color, .3); }
        return strike(who);
      }
    }
  }
}

// ---------------------------------------------------------------- one against one
const CONTROL = new Set(['slow', 'root', 'stun', 'blind', 'fear', 'pull', 'push']);
/** The attack show. Runs its steps as a generator, so that every pause also follows the speed slider. */
export class Duel {
  constructor(scene, fx, { attacker, target, make, say = () => {} }) {
    this.fx = fx; this.say = say; this.a = make(attacker); this.b = make(target); scene.add(this.a.root, this.b.root); this.script = null; this.status = []; this.push = null; this.busy = false;
    this.a.pos.set(-1.6, 0, 0); this.b.pos.set(1.6, 0, 0); this.a.yaw = Math.PI / 2; this.b.yaw = -Math.PI / 2; this.home = 1.6;
    this.combat = new Combat(fx, { foes: x => [x === this.a ? this.b : this.a], friends: x => [x], strike: (a, b, atk, part, last) => this.strike(a, b, atk, part, last) });
    this.update(0);
  }
  gap(key) { const k = this.a.def.attacks[key]; return k ? gapFor(this.a, k, this.b) : 3; }
  strike(a, b, atk, part, last) {
    if (atk.friendly) { b.flash(); }
    else if (atk.key === 'special' && last && !CONTROL.has(atk.effect)) { if (!this.dead) { this.dead = true; b.flash(); b.play('death', { fade: .08 }); } }
    else if (!this.dead) { b.flash(); b.play('hit', { fade: .05, again: true, done: () => b.idle() }); }
    if (atk.effect && last && EFFECT[atk.effect]) {
      this.fx.sign(b, EFFECT[atk.effect][0], EFFECT[atk.effect][1]); this.status = this.status.filter(s => s.a !== b); this.status.push({ a: b, effect: atk.effect, left: 2 });
      const way = { pull: -1, push: 1, fear: 1 }[atk.effect], room = flat(a, b) - (a.def.radius + b.def.radius);
      if (way && !atk.friendly) this.push = { t: 0, life: 1.7, size: way < 0 ? -Math.max(0, Math.min(1.8, room)) : 1.1, dir: V().subVectors(b.pos, a.pos).setY(0).normalize() };
    }
  }
  /** key: one attack; or a list of them. done: called when all is over. */
  start(keys, done) { keys = [].concat(keys).filter(k => this.a.def.attacks[k]); this.combat.clear(); this.fx.clear(); this.push = null; this.status = []; this.b.shift.set(0, 0, 0);
    this.script = this.play(keys, done); this.busy = true;
  }
  *wait(s) { while (s > 0) s -= yield; }
  *rise() {
    if (!this.dead) return; yield* this.wait(1.7); let up = false; this.dead = false; this.b.play('spawn', { fade: .2, done: () => { up = true; this.b.idle(); } }); let most = 4; while (!up && most > 0) most -= yield;
  }
  *play(keys, done) {
    const { a, b } = this; if (this.dead) { this.dead = false; b.idle(); } a.shift.set(0, 0, 0);
    for (const key of keys) {
      const half = this.gap(key) / 2, from = [a.pos.x, b.pos.x], way = Math.abs(from[0] + half) + .001; this.say(key, half * 2);
      a.yaw = Math.PI / 2; b.yaw = -Math.PI / 2; a.pos.z = b.pos.z = 0;
      if (way > .06) {
        const walk = (x, forward) => { const c = x.def.info.clips?.walk, own = c?.speed || 1; x.play('walk', { speed: (forward ? 1 : -1) * Math.min(2.2, Math.max(.8, way / .5 / own)) }); };
        const near = half < -from[0]; walk(a, near); if (Math.abs(from[1] - half) > .06) walk(b, near); let t = 0;
        while (t < .5) { t += yield; const k = smooth(t / .5); a.pos.x = from[0] + (-half - from[0]) * k; b.pos.x = from[1] + (half - from[1]) * k; }
        a.idle(); b.idle();
      }
      a.pos.x = -half; b.pos.x = half; yield* this.wait(.16);
      let over = false; this.combat.cast(a, key, b, { done: () => { over = true; } }); while (!over) yield;
      if (this.a.def.attacks[key].kind === 'leap') { yield* this.wait(.35); const x = a.pos.x; if (Math.abs(x + half) > .1) { a.play('walk', { speed: -1.6 }); let t = 0; while (t < .5) { t += yield; a.pos.x = x + (-half - x) * smooth(t / .5); } a.idle(); } }
      yield* this.wait(.55); yield* this.rise(); yield* this.wait(.25);
    }
    this.busy = false; if (done) done();
  }
  update(dt) {
    if (this.script && this.script.next(dt).done && !this.busy) this.script = null;
    this.combat.update();
    const p = this.push; if (p) { p.t += dt; const k = Math.min(1, p.t / p.life), s = k < .2 ? smooth(k / .2) : k > .65 ? smooth((1 - k) / .35) : 1; this.b.shift.copy(p.dir).multiplyScalar(p.size * s); if (k >= 1) { this.b.shift.set(0, 0, 0); this.push = null; } }
    for (const s of this.status) { s.left -= dt; this.fx.status(s.a, s.effect, dt); } this.status = this.status.filter(s => s.left > 0);
    this.a.update(dt); this.b.update(dt);
  }
  dispose() { this.combat.clear(); this.fx.clear(); this.a.dispose(); this.b.dispose(); }
}

// ---------------------------------------------------------------- four against four
const WAIT = { attack_a: .5, attack_b: 3.2, special: 8 }, POWER = { attack_a: 13, attack_b: 15, special: 24 };
export class Battle {
  constructor(scene, fx, { left, right, make, bar, over = () => {} }) {
    this.fx = fx; this.over = over; this.time = 0; this.winner = null; this.all = [];
    [left, right].forEach((team, side) => team.forEach((def, i) => {
      const a = make(def), n = team.length; a.pos.set((side ? 1 : -1) * (3.4 + (i % 2) * 1.3), 0, (i - (n - 1) / 2) * 2.1); a.yaw = side ? -Math.PI / 2 : Math.PI / 2; scene.add(a.root);
      const f = { a, side, max: 70 + 62 * Math.min(3.4, def.height), ready: { attack_a: Math.random() * .4, attack_b: 1 + Math.random() * 2, special: 3 + Math.random() * 4 }, has: {}, shieldHp: 0, pause: 0, dead: false, foe: null, push: V(), hitWait: 0 };
      f.hp = f.max; f.bar = bar ? bar(side) : null; if (f.bar) scene.add(f.bar.group); a.fighter = f; a.play('spawn', { fade: 0, done: () => a.idle() }); f.pause = Math.min(1.2, def.clips.spawn ? def.clips.spawn.duration : .4); this.all.push(f);
    }));
    const living = side => this.all.filter(f => !f.dead && f.side === side).map(f => f.a);
    this.combat = new Combat(fx, { foes: a => living(1 - a.fighter.side), friends: a => living(a.fighter.side), strike: (a, b, atk, part, last) => this.strike(a.fighter, b.fighter, atk, part, last) });
  }
  strike(f, g, atk, part, last) {
    if (g.dead) return;
    if (atk.friendly) { if (last) this.give(f, g, atk.effect || (atk.kind === 'self' ? 'shield' : 'heal')); return; }
    if (f.has.blind > 0 && Math.random() < .6) { this.fx.sign(g.a, 'Forbi', '#c8c2d0', .8); return; }
    this.hurt(g, POWER[atk.key] / part * (.85 + Math.random() * .3) * (.8 + .22 * Math.min(3.2, f.a.def.height)) * (f.has.rally > 0 ? 1.35 : 1) * (1 + Math.max(0, this.time - 30) / 25), f);
    if (atk.effect === 'drain') this.heal(f, 12); if (atk.effect && last && !g.dead) this.give(f, g, atk.effect);
  }
  heal(f, n) { if (!f.dead) f.hp = Math.min(f.max, f.hp + n); }
  give(f, g, effect) {
    if (!EFFECT[effect]) return; const again = g.has[effect] > 0; if (!again) this.fx.sign(g.a, EFFECT[effect][0], EFFECT[effect][1], 1.4);
    const away = V().subVectors(g.a.pos, f.a.pos).setY(0).normalize();
    if (effect === 'heal') { this.heal(g, 34); g.has.heal = .8; } else if (effect === 'shield') { g.shieldHp = 38; g.has.shield = 5; }
    else if (effect === 'pull') g.push.copy(away).multiplyScalar(-Math.max(0, Math.min(3, flat(f.a, g.a) - f.a.def.radius - g.a.def.radius)) * 4);
    else if (effect === 'push') g.push.copy(away).multiplyScalar(6); else if (effect === 'drain') g.has.drain = .8;
    else { if (effect === 'stun' && g.calm > this.time) return; g.has[effect] = { slow: 3, root: 2.2, stun: 1.5, blind: 3, poison: 4, burn: 3, fear: 1.7, rally: 6 }[effect]; if (effect === 'stun') g.calm = this.time + 4; if (effect === 'stun' || effect === 'fear') { this.combat.stop(g.a); g.a.shift.y = 0; g.a.idle(); } }
  }
  hurt(g, n, by) {
    if (g.dead) return; if (g.shieldHp > 0 && g.has.shield > 0) { const s = Math.min(g.shieldHp, n); g.shieldHp -= s; n -= s; }
    g.hp -= n;
    if (g.hp <= 0) { g.hp = 0; g.dead = true; g.has = {}; this.combat.stop(g.a); g.a.shift.y = 0; g.a.flash(); g.a.play('death', { fade: .1 }); if (g.bar) g.bar.group.visible = false; this.check(); return; }
    if (by) { g.a.flash(); if (g.hitWait <= 0 && !this.combat.casting(g.a)) { g.hitWait = 1.6; g.pause = Math.max(g.pause, .25); g.a.play('hit', { fade: .06, done: () => g.a.idle() }); } }
  }
  check() {
    for (const side of [0, 1]) if (this.winner === null && this.all.every(f => f.dead || f.side !== side)) {
      this.winner = 1 - side; this.combat.clear(); for (const f of this.all) if (!f.dead) { f.a.shift.y = 0; f.a.play('cheer', { fade: .3 }); f.has = {}; } this.over(this.winner);
    }
  }
  walk(f, yaw, dt, hurry) {
    const { a } = f, clips = a.def.info.clips || {}, name = hurry && a.def.clips.run ? 'run' : 'walk', own = clips[name]?.speed || (name === 'run' ? 2.4 : 1.1);
    const v = Math.min(3.6, Math.max(name === 'run' ? 2.2 : 1.2, own)) * (f.has.slow > 0 ? .45 : 1); a.play(name, { speed: Math.min(2.2, v / own) }); a.turn(yaw, dt); a.pos.x += Math.sin(a.yaw) * v * dt; a.pos.z += Math.cos(a.yaw) * v * dt;
  }
  think(f, dt) {
    const { a } = f, h = f.has; if (h.stun > 0) return; if (this.combat.casting(a)) { return; }
    const foes = this.all.filter(g => !g.dead && g.side !== f.side); if (!foes.length) return;
    if (h.fear > 0) { const near = foes.reduce((x, g) => (flat(a, g.a) < flat(a, x.a) ? g : x)); return h.root > 0 ? a.idle() : this.walk(f, angleTo(a, near.a.pos) + Math.PI, dt, true); }
    if (f.pause > 0) return;
    f.look = (f.look || 0) - dt; if (!f.foe || f.foe.dead || f.look <= 0) { f.look = 1; const cost = g => flat(a, g.a) + (g === f.foe ? -1 : 0); f.foe = foes.reduce((x, g) => (cost(g) < cost(x) ? g : x)); }
    const g = f.foe, d = flat(a, g.a), hurtFriend = this.all.some(x => !x.dead && x.side === f.side && x.hp < x.max * .75); let far = 0;
    for (const key of ['special', 'attack_b', 'attack_a']) {
      const atk = a.def.attacks[key]; if (!atk || f.ready[key] > 0) continue;
      if (atk.friendly) { if (atk.effect === 'heal' ? hurtFriend : d < 5) return this.use(f, key, g); continue; }
      const r = rangeOf(a, atk, g.a); if (d <= r) return this.use(f, key, g); far = Math.max(far, r);
    }
    const base = a.def.attacks.attack_a || Object.values(a.def.attacks).find(k => !k.friendly), want = far || (base ? rangeOf(a, base, g.a) : 2);
    if (d > want * .97 && !(h.root > 0)) this.walk(f, angleTo(a, g.a.pos), dt, d > want + 1.4); else { if (['walk', 'run'].includes(a.stateName)) a.idle(); a.turn(angleTo(a, g.a.pos), dt); }
  }
  use(f, key, g) { f.ready[key] = WAIT[key] * (.85 + Math.random() * .4) + f.a.def.attacks[key].long; f.pause = 0; this.combat.cast(f.a, key, g.a, { done: () => { f.pause = Math.max(f.pause, .18); } }); }
  update(dt) {
    this.time += dt;
    for (const f of this.all) {
      const { a } = f; if (!f.dead && this.winner === null) {
        for (const k in f.ready) f.ready[k] -= dt; f.pause -= dt; f.hitWait -= dt;
        if (f.has.poison > 0) this.hurt(f, 5 * dt); if (f.has.burn > 0) this.hurt(f, 8 * dt);
        if (!f.dead) this.think(f, dt);
      }
      for (const k in f.has) if (f.has[k] > 0) { f.has[k] -= dt; this.fx.status(a, k, dt * .7); }
      a.pos.addScaledVector(f.push, dt); f.push.multiplyScalar(Math.max(0, 1 - dt * 6));
    }
    this.combat.update();
    const live = this.all.filter(f => !f.dead);
    for (let i = 0; i < live.length; i++) for (let j = i + 1; j < live.length; j++) {
      const p = live[i].a, q = live[j].a, dx = q.pos.x - p.pos.x, dz = q.pos.z - p.pos.z, d = Math.hypot(dx, dz) || .01, least = (p.def.radius + q.def.radius) * .85;
      if (d < least) { const m = Math.min(.5, 9 * dt) * (least - d), mp = p.def.height, mq = q.def.height, x = dx / d || .1, z = dz / d || .1; p.pos.x -= x * m * mq / (mp + mq); p.pos.z -= z * m * mq / (mp + mq); q.pos.x += x * m * mp / (mp + mq); q.pos.z += z * m * mp / (mp + mq); }
    }
    for (const f of this.all) { f.a.pos.x = Math.max(-7.5, Math.min(7.5, f.a.pos.x)); f.a.pos.z = Math.max(-5, Math.min(5, f.a.pos.z)); f.a.update(dt); if (f.bar && !f.dead) f.bar.set(f.a, f.hp / f.max, f.has.shield > 0 && f.shieldHp > 0); }
  }
  dispose() { this.combat.clear(); this.fx.clear(); for (const f of this.all) { f.a.dispose(); if (f.bar) f.bar.dispose(); } this.all = []; }
}
