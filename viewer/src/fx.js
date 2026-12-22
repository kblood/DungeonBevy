// Effects: particles, slashes, flying things, cones, rings, beams, auras and small signs. No picture files are used.
import * as THREE from 'three';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), rnd = (a = 1, b) => (b === undefined ? (Math.random() * 2 - 1) * a : a + Math.random() * (b - a));
const clamp01 = x => Math.min(1, Math.max(0, x)), _v = V(), _w = V(), UP = V(0, 1, 0), FRONT = V(0, 0, 1);
const smooth = k => { k = clamp01(k); return k * k * (3 - 2 * k); };

/** A colour that can be seen as light: the same tone, but never darker than this. */
export function bright(color, least = .52) {
  const c = new THREE.Color(color), h = {}; c.getHSL(h); return c.setHSL(h.h, Math.min(1, h.s * 1.15), Math.max(least, h.l));
}

const MAX = 900;
class Particles {
  constructor() {
    const g = this.geo = new THREE.BufferGeometry(); this.n = 0; this.p = [];
    this.pos = new Float32Array(MAX * 3); this.col = new Float32Array(MAX * 4); this.size = new Float32Array(MAX);
    g.setAttribute('position', new THREE.BufferAttribute(this.pos, 3).setUsage(THREE.DynamicDrawUsage));
    g.setAttribute('tint', new THREE.BufferAttribute(this.col, 4).setUsage(THREE.DynamicDrawUsage));
    g.setAttribute('size', new THREE.BufferAttribute(this.size, 1).setUsage(THREE.DynamicDrawUsage)); g.setDrawRange(0, 0);
    this.mat = new THREE.ShaderMaterial({
      uniforms: { high: { value: 600 } }, transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendEquation: THREE.AddEquation,
      blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor,
      // tint is already multiplied by its strength; its fourth number is how much it covers what is behind (0: pure light)
      vertexShader: `uniform float high; attribute vec4 tint; attribute float size; varying vec4 vTint;
        void main() { vTint = tint; vec4 p = modelViewMatrix * vec4(position, 1.0); gl_Position = projectionMatrix * p;
          gl_PointSize = clamp(size * high * projectionMatrix[1][1] * 0.5 / max(-p.z, 0.1), 1.0, 160.0); }`,
      fragmentShader: `varying vec4 vTint;
        void main() { float d = length(gl_PointCoord - 0.5) * 2.0; float a = 1.0 - smoothstep(0.15, 1.0, d); if (a <= 0.004) discard;
          gl_FragColor = vTint * a;
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }` });
    this.points = new THREE.Points(g, this.mat); this.points.frustumCulled = false; this.points.renderOrder = 5;
  }
  /** o: v speed, g gravity, drag, life, size, grow, color (THREE.Color), cover 0..1, to (Vector3 or function: flies there) */
  add(at, o) { if (this.p.length < MAX) this.p.push({ p: at.clone(), v: o.v || V(), g: o.g || 0, drag: o.drag || 0, t: 0, life: o.life || .6, size: o.size || .08, grow: o.grow || 0, color: o.color, cover: o.cover || 0, from: o.to ? at.clone() : null, to: o.to, force: o.force ?? 1 }); }
  update(dt) {
    const ps = this.p; let n = 0;
    for (const q of ps) {
      q.t += dt; if (q.t >= q.life) continue;
      const k = q.t / q.life;
      if (q.to) { _v.copy(typeof q.to === 'function' ? q.to() : q.to); const e = k * k; q.p.lerpVectors(q.from, _v, e); q.p.addScaledVector(q.v, Math.sin(Math.PI * k) * .3); }
      else { q.v.y += q.g * dt; if (q.drag) q.v.multiplyScalar(Math.max(0, 1 - q.drag * dt)); q.p.addScaledVector(q.v, dt); if (q.p.y < .02) { q.p.y = .02; q.v.y *= -.3; } }
      const a = Math.min(1, k * 12) * (1 - k * k) * q.force, i = n * 3, j = n * 4;
      this.pos[i] = q.p.x; this.pos[i + 1] = q.p.y; this.pos[i + 2] = q.p.z;
      this.col[j] = q.color.r * a; this.col[j + 1] = q.color.g * a; this.col[j + 2] = q.color.b * a; this.col[j + 3] = a * q.cover;
      this.size[n] = q.size * (1 + q.grow * k); ps[n++] = q;
    }
    ps.length = n; this.geo.setDrawRange(0, n);
    if (n || this.n) for (const k of ['position', 'tint', 'size']) this.geo.attributes[k].needsUpdate = true;
    this.n = n;
  }
}

/** Flat strip with alpha from 0 at its tail to 1 at its head: r from..to, over `angle`, lying in the floor's plane, middle towards +Z. */
function arcGeometry(r0, r1, angle, seg = 24, fade = 'sweep') {
  const pos = [], col = [], idx = [];
  for (let i = 0; i <= seg; i++) {
    const k = i / seg, a = (k - .5) * angle, tip = fade === 'sweep' ? Math.sin(Math.PI * Math.min(1, k * .98 + .02)) : 1, inner = fade === 'sweep' ? r1 - (r1 - r0) * tip : r0;
    const al = fade === 'sweep' ? k * k : 1;
    for (const [r, m] of [[inner, .15], [r1, 1]]) { pos.push(Math.sin(a) * r, 0, Math.cos(a) * r); col.push(1, 1, 1, al * m); }
    if (i < seg) { const o = i * 2; idx.push(o, o + 1, o + 2, o + 1, o + 3, o + 2); }
  }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(col, 4)); g.setIndex(idx); return g;
}
/** Open cone: tip in the origin, opening towards +Z, length 1, radius 1 at its end; fades out towards the end. */
function coneGeometry() {
  const pos = [], col = [], idx = [], seg = 24;
  for (let i = 0; i <= seg; i++) { const a = i / seg * 2 * Math.PI; pos.push(0, 0, 0, Math.cos(a), Math.sin(a), 1); col.push(1, 1, 1, .8, 1, 1, 1, 0); if (i < seg) { const o = i * 2; idx.push(o, o + 1, o + 3); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(col, 4)); g.setIndex(idx); return g;
}

export class Fx {
  /** scene: where it is shown. light: a PointLight that is always there. canvas: function (w, h) that makes a canvas (or null in tests). */
  constructor(scene, light, canvas) {
    this.group = new THREE.Group(); scene.add(this.group); this.light = light; this.canvas = canvas; this.items = []; this.signs = new Map(); this.boost = 0; this.signSize = .035;
    this.dust = new Particles(); this.group.add(this.dust.points);
    this.g = { slash: arcGeometry(.55, 1, 2.3), ring: arcGeometry(.72, 1, 2 * Math.PI, 56, 'ring'), disc: new THREE.CircleGeometry(1, 40).rotateX(-Math.PI / 2), cone: coneGeometry(),
      beam: new THREE.CylinderGeometry(1, 1, 1, 12, 1, true).rotateX(Math.PI / 2).translate(0, 0, .5), rock: new THREE.IcosahedronGeometry(1, 0), ball: new THREE.SphereGeometry(1, 16, 10), shaft: new THREE.CylinderGeometry(.14, .14, 3.4, 6).rotateX(Math.PI / 2) };
  }
  glowMat(color, opacity = 1, normal = false) {
    return new THREE.MeshBasicMaterial({ color, transparent: true, opacity, side: THREE.DoubleSide, depthWrite: false, vertexColors: !normal, blending: THREE.AdditiveBlending, fog: false });
  }
  /** step(k, dt) runs every frame with k 0..1; end() when over. */
  run(life, step, end, ...meshes) { for (const m of meshes) { m.renderOrder = 4; this.group.add(m); } this.items.push({ t: 0, life, step, end, meshes }); step(0, 0); }
  mesh(geo, mat, shadow = false) { const m = new THREE.Mesh(geo, mat); m.castShadow = shadow; m.frustumCulled = false; return m; }
  shine(at, color, power = 12) { if (!this.light) return; this.light.position.copy(at); this.light.color.copy(bright(color)); this.boost = Math.max(this.boost, power); }
  update(dt) {
    const now = this.items; this.items = [];
    for (const i of now) {
      i.t += dt; const k = Math.min(1, i.t / i.life); i.step(k, dt);
      if (k >= 1) { this.drop(i); if (i.end) i.end(); } else this.items.push(i);
    }
    this.dust.update(dt); this.boost *= Math.max(0, 1 - dt * 5); if (this.light) this.light.intensity = this.boost < .05 ? 0 : this.boost;
  }
  drop(i) { for (const m of i.meshes) { m.removeFromParent(); if (m.material) m.material.dispose(); } }
  clear() { for (const i of this.items) this.drop(i); this.items = []; this.dust.p.length = 0; this.dust.update(0); this.boost = 0; if (this.light) this.light.intensity = 0; }

  // ---------- pieces
  burst(at, color, { n = 16, speed = 3, size = .09, life = .5, g = -6, cover = 0, up = 1.2, grow = 0 } = {}) {
    const c = cover ? new THREE.Color(color) : bright(color);
    for (let i = 0; i < n; i++) { const v = V(rnd(), rnd() * .6, rnd()).normalize().multiplyScalar(speed * rnd(.4, 1)); v.y += up; this.dust.add(at, { v, g, drag: 1.5, life: life * rnd(.6, 1.2), size: size * rnd(.6, 1.4), color: c, cover, grow }); }
  }
  flashAt(at, color, size = .5, life = .22) {
    const m = this.mesh(this.g.ball, this.glowMat(bright(color), .7, true)); m.position.copy(at);
    this.run(life, k => { m.scale.setScalar(size * (.3 + .8 * Math.sqrt(k))); m.material.opacity = .7 * (1 - k) ** 2; }, null, m);
  }
  hit(at, color, size = .4, physical = true) {
    this.flashAt(at, color, size); this.burst(at, color, { n: 14, speed: 3.6, size: .07, life: .4 });
    if (physical) this.burst(at, '#c9b89c', { n: 7, speed: 1.4, size: .16, life: .6, g: -1, cover: .5, grow: 1 });
    this.shine(at, color, 9);
  }
  slash(a, reach, color, index = 0) {
    const m = this.mesh(this.g.slash, this.glowMat(bright(color, .6), 1)), dir = index % 2 ? -1 : 1; a.middle(m.position); m.rotation.order = 'YXZ';
    this.run(.26, k => { const s = smooth(k * 1.3); m.scale.set(reach * dir, 1, reach); m.rotation.set(-.25, a.yaw + dir * (-.9 + 1.5 * s), dir * .3); m.material.opacity = Math.sin(Math.PI * Math.min(1, k + .12)) * .95; }, null, m);
  }
  /** Flies from a point to a creature (or place); calls arrive() there. */
  shot(from, goal, atk, scale, arrive) {
    const hard = atk.damage === 'physical', long = /arrow|bow|knife|bolt|quill|spear|dart|crossbow|spyd|iron/i.test(atk.label || '') && hard, col = bright(atk.color), r = Math.min(.32, Math.max(.07, scale));
    const body = this.mesh(long ? this.g.shaft : hard ? this.g.rock : this.g.ball, new THREE.MeshStandardMaterial({ color: atk.color, emissive: hard ? new THREE.Color(atk.color) : col, emissiveIntensity: hard ? .35 : 2.4, roughness: .7, flatShading: hard }), true);
    const halo = this.mesh(this.g.ball, this.glowMat(col, hard ? .12 : .32, true)), to = V(), last = from.clone(), pos = V(); body.scale.setScalar(long ? r * .9 : r); halo.scale.setScalar(r * 2.1);
    goal(to); const far = from.distanceTo(to), life = Math.min(1.1, Math.max(.14, far / (long ? 15 : hard ? 8.5 : 9.5))), lift = long ? far * .02 : hard ? far * .1 : 0; let left = 0;
    this.run(life, (k, dt) => {
      goal(to); pos.lerpVectors(from, to, k); pos.y += Math.sin(Math.PI * k) * lift; body.position.copy(pos); halo.position.copy(pos);
      if (long) { _w.subVectors(pos, last); if (_w.lengthSq() < 1e-8) _w.subVectors(to, from); body.quaternion.setFromUnitVectors(FRONT, _w.normalize()); } else { body.rotation.x += dt * 9; body.rotation.z += dt * 5; }
      left += dt * 70; while (left > 1) { left--; this.dust.add(_v.lerpVectors(last, pos, Math.random()).clone(), { v: V(rnd(.25), rnd(.25), rnd(.25)), life: .32, size: r * (hard ? .9 : 1.7), color: hard ? col.clone().multiplyScalar(.5) : col, cover: hard ? .25 : 0 }); }
      last.copy(pos); if (!hard) this.shine(pos, atk.color, 7);
    }, () => { this.hit(to.clone(), atk.color, r * 2.6, hard); arrive(); }, body, halo);
  }
  /** Breath, gust or spray: follows the creature's own movement while it lasts. */
  cone(a, atk, reach, spread, point) {
    const col = bright(atk.color), m = this.mesh(this.g.cone, this.glowMat(col, .4)), from = V(), dir = V(), solid = atk.damage === 'physical'; let left = 0;
    this.run(.6, (k, dt) => {
      a.source(atk, from); point(dir).sub(from); dir.y = Math.max(-.7, Math.min(.35, dir.y)); dir.normalize(); m.position.copy(from); m.quaternion.setFromUnitVectors(FRONT, dir);
      const l = reach * smooth(.25 + k * 1.6); m.scale.set(l * spread, l * spread, l); m.material.opacity = .4 * (1 - k * k);
      if (k < .8) left += dt * 190;
      while (left > 1) { left--; const v = dir.clone().multiplyScalar(reach / .5 * rnd(.7, 1.1)); v.x += rnd(spread * reach / .55); v.y += rnd(spread * reach / .8); v.z += rnd(spread * reach / .55); this.dust.add(from, { v, drag: .4, life: rnd(.35, .55), size: .12 * Math.max(.7, reach / 4), grow: 2.2, color: col, cover: solid ? .35 : 0, g: solid ? -2 : .6 }); }
      this.shine(_v.copy(from).addScaledVector(dir, l * .5), atk.color, 12 * (1 - k));
    }, null, m);
  }
  /** Ring that runs out over the floor. sky: things fall from above. */
  ring(at, radius, color, { sky = false, friendly = false, life = .75, solid = false } = {}) {
    const col = bright(color), ring = this.mesh(this.g.ring, this.glowMat(col, .95)), disc = this.mesh(this.g.disc, this.glowMat(col, .22, true)); ring.position.copy(at).setY(.05); disc.position.copy(at).setY(.035);
    this.run(life, k => { const s = radius * smooth(.15 + k * 1.25); ring.scale.set(s, 1, s); disc.scale.set(s, 1, s); ring.material.opacity = .95 * (1 - k * k); disc.material.opacity = .24 * (1 - k); }, null, ring, disc);
    const n = Math.round(Math.min(70, 22 + radius * 10));
    for (let i = 0; i < n; i++) {
      const a = Math.random() * 2 * Math.PI, r = Math.sqrt(Math.random()) * radius, p = V(at.x + Math.cos(a) * r, sky ? rnd(3, 5) : .06, at.z + Math.sin(a) * r);
      if (sky) this.dust.add(p, { v: V(0, -rnd(9, 14), 0), life: rnd(.3, .5), size: .11, color: col });
      else this.dust.add(p, { v: V(Math.cos(a) * (friendly ? 0 : 1.4), friendly ? rnd(.7, 1.8) : rnd(1, 3.2), Math.sin(a) * (friendly ? 0 : 1.4)), g: friendly ? 0 : -5, life: rnd(.45, .9), size: .1, color: col, cover: solid ? .5 : 0 });
    }
    this.shine(_v.copy(at).setY(.8), color, 14);
  }
  beam(a, atk, point, life, back) {
    const col = bright(atk.color, .6), inner = this.mesh(this.g.beam, this.glowMat(new THREE.Color(1, 1, 1).lerp(col, .35), .9, true)), outer = this.mesh(this.g.beam, this.glowMat(col, .4, true)), from = V(), to = V(), dir = V(); let left = 0, time = 0;
    this.run(life, (k, dt) => {
      time += dt; a.source(atk, from); point(to); dir.subVectors(to, from); const l = Math.max(.01, dir.length()), w = .035 * (1 + .25 * Math.sin(time * 40)) * Math.min(1, k * 8, (1 - k) * 6);
      for (const [m, s] of [[inner, 1], [outer, 2.8]]) { m.position.copy(from); m.quaternion.setFromUnitVectors(FRONT, dir.clone().divideScalar(l)); m.scale.set(w * s + .001, w * s + .001, l); }
      left += dt * 80; while (left > 1) { left--; if (back) this.dust.add(to, { to: () => from, v: V(rnd(), rnd(), rnd()), life: rnd(.35, .6), size: .11, color: col }); else this.dust.add(to, { v: V(rnd(1.6), rnd(.2, 2), rnd(1.6)), g: -3, life: .35, size: .08, color: col }); }
      this.shine(to, atk.color, 9);
    }, null, inner, outer);
  }
  aura(a, color, life = 1.1) {
    const col = bright(color), shell = this.mesh(this.g.ball, this.glowMat(col, .2, true)), ring = this.mesh(this.g.ring, this.glowMat(col, .9)), r = Math.max(a.def.radius * 1.35, a.def.wide * .55); let left = 0;
    this.run(life, (k, dt) => {
      const s = Math.sin(Math.PI * k); shell.position.copy(a.pos).setY(a.def.mid); shell.scale.set(r, a.def.top * .6, r); shell.material.opacity = .17 * s; ring.position.copy(a.pos).setY(.05 + a.def.top * smooth(k)); ring.scale.set(r, 1, r); ring.material.opacity = .85 * s;
      left += dt * 45; while (left > 1) { left--; const q = Math.random() * 6.283; this.dust.add(V(a.pos.x + Math.cos(q) * r, .08, a.pos.z + Math.sin(q) * r), { v: V(0, rnd(1, 2.4), 0), life: rnd(.5, .9), size: .09, color: col }); }
    }, null, shell, ring);
    this.shine(a.middle(V()), color, 9);
  }
  /** Small lasting traces of a status on a creature; called every frame. */
  status(a, effect, dt) {
    const E = { burn: ['#ff8a2a', 30, 1.6], poison: ['#86d94a', 14, .7], slow: ['#9cd4ff', 12, -.3], root: ['#a7c957', 12, .25], stun: ['#ffe07a', 14, 0], blind: ['#cfc6ff', 14, .1], fear: ['#b688ff', 12, .9], shield: ['#9fd8ff', 9, .5], rally: ['#ffd15c', 10, 1.2], heal: ['#8dffb0', 16, 1.1], drain: ['#ff7fd0', 14, 1] }[effect];
    if (!E || Math.random() > dt * E[1]) return;
    const q = Math.random() * 6.283, r = a.def.radius * (effect === 'stun' ? .8 : 1.05), y = effect === 'stun' || effect === 'blind' ? a.def.top * 1.04 : effect === 'root' ? .08 : a.def.top * Math.random();
    this.dust.add(V(a.pos.x + a.shift.x + Math.cos(q) * r, y + a.shift.y, a.pos.z + a.shift.z + Math.sin(q) * r), { v: effect === 'stun' ? V(-Math.sin(q) * 2, 0, Math.cos(q) * 2) : V(0, E[2], 0), life: .6, size: .1, color: bright(E[0]) });
  }
  /** Sign with a word above a creature: rises and fades. */
  sign(a, word, color, life = 1.9, row = 0) {
    const tex = this.signTexture(word, color); if (!tex) return;
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: tex, transparent: true, depthTest: false, depthWrite: false, sizeAttenuation: false, toneMapped: false, fog: false })); const h = this.signSize, w = h * tex.image.width / tex.image.height;
    this.run(life, k => { s.position.copy(a.pos).add(a.shift); s.position.y += a.def.top + .2 + .22 * smooth(k * 2.5); const g = Math.min(1, k * 9); s.scale.set(w * g, h * g, 1); s.material.opacity = Math.min(1, (1 - k) * 4); }, null, s);
    s.renderOrder = 9; s.center.set(.5, -row * 1.12);
  }
  signTexture(word, color) {
    const key = word + color; if (this.signs.has(key)) return this.signs.get(key);
    let c = this.canvas && this.canvas(8, 8); if (!c) return null;
    const font = '600 40px system-ui, "Segoe UI", sans-serif'; let x = c.getContext('2d'); x.font = font; const w = Math.ceil(x.measureText(word).width) + 62, h = 64;
    c.width = w; c.height = h; x = c.getContext('2d'); x.font = font; x.textBaseline = 'middle';
    x.fillStyle = 'rgba(14,11,16,.86)'; x.beginPath(); x.moveTo(32, 2); x.arcTo(w - 2, 2, w - 2, h - 2, 30); x.arcTo(w - 2, h - 2, 2, h - 2, 30); x.arcTo(2, h - 2, 2, 2, 30); x.arcTo(2, 2, w - 2, 2, 30); x.closePath(); x.fill();
    x.strokeStyle = color; x.lineWidth = 3; x.stroke(); x.fillStyle = color; x.beginPath(); x.arc(26, h / 2, 8, 0, 7); x.fill(); x.fillText(word, 42, h / 2 + 2);
    const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.generateMipmaps = false; t.minFilter = THREE.LinearFilter; this.signs.set(key, t); return t;
  }
}
