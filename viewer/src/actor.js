// Creatures: loading, measuring, and one living copy of a creature (Actor).
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { clone as cloneRig } from 'three/addons/utils/SkeletonUtils.js';

export const LOOPS = new Set(['idle', 'walk', 'run', 'sleep', 'eat', 'work', 'carried', 'cheer']);
export const FRIENDLY = new Set(['heal', 'shield', 'rally']);
const V = () => new THREE.Vector3(), _v = V(), _m = new THREE.Matrix4();

/** glb: ArrayBuffer, info: the creature's JSON. Gives the def that Actors are made from. */
export async function makeDef(glb, info) {
  const gltf = await new Promise((ok, no) => new GLTFLoader().parse(glb, '', ok, no));
  const def = { id: info.id, name: info.name, info, scene: gltf.scene, clips: {}, attacks: {}, height: info.height || 1 };
  for (const c of gltf.animations) def.clips[c.name] = c;
  gltf.scene.traverse(o => { if (o.isMesh) { o.castShadow = true; o.receiveShadow = true; o.frustumCulled = false; if (/^glow/.test(o.material.name)) o.castShadow = false; } });
  for (const [k, a] of Object.entries(info.attacks || {})) {
    if (!def.clips[k]) continue;
    const at = a.at || [0, 0, 0], hits = (Array.isArray(a.hit_at) ? a.hit_at : [a.hit_at || 0]).slice().sort((x, y) => x - y), long = def.clips[k].duration;
    def.attacks[k] = { ...a, key: k, hits: hits.map(h => Math.min(h, long * .98)), reach: a.reach || 0, radius: a.radius || 0, color: a.color || '#ffffff',
      rest: new THREE.Vector3(at[0], at[2], -at[1]), friendly: a.kind === 'self' || FRIENDLY.has(a.effect), long };
  }
  measure(def);
  return def;
}

/** Size of the creature as it stands in idle (hidden effect bones left out), and how far its leaps carry it by themselves. */
function measure(def) {
  const a = new Actor(def), box = new THREE.Box3();
  a.root.updateMatrixWorld(true);
  const visible = a.bones.map(b => { b.matrixWorld.decompose(_v, new THREE.Quaternion(), a._s); return Math.max(a._s.x, a._s.y, a._s.z) > .05; });
  a.model.traverse(o => {
    if (!o.isSkinnedMesh) return;
    const pos = o.geometry.attributes.position, si = o.geometry.attributes.skinIndex, sw = o.geometry.attributes.skinWeight;
    for (let i = 0; i < pos.count; i += 2) {
      let top = 0, bone = 0; for (let k = 0; k < 4; k++) { const w = sw.getComponent(i, k); if (w > top) { top = w; bone = si.getComponent(i, k); } }
      if (!visible[bone]) continue;
      _v.fromBufferAttribute(pos, i); o.applyBoneTransform(i, _v); box.expandByPoint(_v.applyMatrix4(o.matrixWorld));
    }
  });
  if (box.isEmpty()) box.set(new THREE.Vector3(-.4, 0, -.4), new THREE.Vector3(.4, def.height, .4));
  def.box = box; def.top = Math.max(box.max.y, .3); def.mid = (Math.max(box.min.y, 0) + def.top) / 2;
  const w = box.max.x - box.min.x, d = box.max.z - box.min.z;
  def.radius = Math.min(Math.max(.2, Math.min(w, d) / 2 * .85 + Math.abs(w - d) * .06), 1.6); def.wide = Math.max(w, d);
  const where = () => { a.root.updateMatrixWorld(true); const s = V(); let n = 0; a.bones.forEach((b, i) => { if (visible[i]) { s.add(_v.setFromMatrixPosition(b.matrixWorld)); n++; } }); return s.divideScalar(n || 1); };
  const from = where();
  for (const k of Object.values(def.attacks)) if (k.kind === 'leap') {
    a.play(k.key, { fade: 0 }); a.mixer.update(k.hits[0]); k.own = where().z - from.z; k.lift = 0;
    a.play(k.key, { fade: 0 }); a.mixer.update(k.hits[0] * .6); k.lift = where().y - from.y;
  }
  a.dispose();
}

export class Actor {
  constructor(def, { own = false } = {}) {
    this.def = def; this.root = new THREE.Group(); this.model = cloneRig(def.scene); this.root.add(this.model);
    this.pos = this.root.position; this.shift = V(); this.yaw = 0; this.speed = 1; this.glow = 0; this.mats = []; this._s = V(); this.stateName = '';
    // one skeleton for all parts of the model: the bones are then sent to the graphics card only once
    const shared = new Map(), sources = []; def.scene.traverse(o => { if (o.isSkinnedMesh) sources.push(o); });
    let n = 0; this.skeleton = null;
    this.model.traverse(o => {
      if (!o.isSkinnedMesh) return;
      const src = sources[n++].skeleton;
      if (shared.has(src)) { o.skeleton.dispose(); o.bind(shared.get(src), o.bindMatrix); } else shared.set(src, o.skeleton);
      this.skeleton ||= o.skeleton;
      if (own) { o.material = o.material.clone(); if (!/^glow/.test(o.material.name)) this.mats.push(o.material); }
    });
    this.own = own; this.shared = shared; this.bones = this.skeleton ? this.skeleton.bones : [];
    this.byName = new Map(this.bones.map((b, i) => [b.userData.name || b.name, i]));
    this.mixer = new THREE.AnimationMixer(this.model); this.acts = {}; this.cur = null; this.done = null;
    this.mixer.addEventListener('finished', e => { if (e.action === this.cur && this.done) { const f = this.done; this.done = null; f(); } });
    this.play('idle', { fade: 0 });
  }
  /** Starts a clip. Loops are not started again if they already run. done: called when a clip that plays once is over. */
  play(name, { loop = LOOPS.has(name), fade = .15, speed = 1, done = null, again = false } = {}) {
    const clip = this.def.clips[name] || this.def.clips.idle; if (!clip) { this.done = null; if (done) done(); return null; }
    const act = this.acts[name] ||= this.mixer.clipAction(clip), old = this.cur; this.stateName = name; this.done = done;
    if (old === act && loop && act.loop === THREE.LoopRepeat && act.isRunning() && !again) { act.timeScale = speed; return act; }
    act.reset(); act.setLoop(loop ? THREE.LoopRepeat : THREE.LoopOnce, Infinity); act.clampWhenFinished = true; act.timeScale = speed; act.setEffectiveWeight(1); act.play();
    if (old && old !== act) { if (fade > 0) { old.fadeOut(fade); act.fadeIn(fade); } else for (const o of Object.values(this.acts)) if (o !== act) o.stop(); }
    this.cur = act; if (fade === 0) this.mixer.update(0);
    return act;
  }
  idle(fade = .2) { return this.play('idle', { fade }); }
  get time() { return this.cur ? this.cur.time : 0; }
  face(p) { const x = p.x - this.pos.x, z = p.z - this.pos.z; if (x * x + z * z > 1e-6) this.yaw = Math.atan2(x, z); }
  /** Turns smoothly towards yaw (radians, 0 looks along +Z). */
  turn(yaw, dt, rate = 9) { let d = (yaw - this.yaw) % (2 * Math.PI); if (d > Math.PI) d -= 2 * Math.PI; if (d < -Math.PI) d += 2 * Math.PI; this.yaw += d * Math.min(1, dt * rate); }
  update(dt) {
    this.mixer.update(dt * this.speed); this.place();
    if (this.glow > 0 || this.lit) { this.glow = Math.max(0, this.glow - dt * 4.5); this.lit = this.glow > 0; for (const m of this.mats) m.emissive.setRGB(this.glow * .9, this.glow * .7, this.glow * .55); }
  }
  /** shift: extra movement on top of the place it stands (leaps, pushes). */
  place() { this.root.rotation.y = this.yaw; this.model.position.copy(this.shift).applyAxisAngle(THREE.Object3D.DEFAULT_UP, -this.yaw); }
  /** Where the attack comes from right now: the rest point, carried along by its bone. World space. */
  source(atk, out) {
    this.place(); this.root.updateMatrixWorld(true); const i = atk.bone ? this.byName.get(atk.bone) : undefined;
    if (i !== undefined) return out.copy(atk.rest).applyMatrix4(_m.multiplyMatrices(this.bones[i].matrixWorld, this.skeleton.boneInverses[i]));
    out.copy(atk.rest); if (out.lengthSq() < 1e-6) out.set(0, this.def.mid * 1.15, this.def.radius * .8);
    return out.applyMatrix4(this.model.matrixWorld);
  }
  middle(out) { return out.copy(this.pos).add(this.shift).setY(this.shift.y + this.def.mid); }
  flash() { this.glow = 1; }
  dispose() {
    this.mixer.stopAllAction(); this.mixer.uncacheRoot(this.model); this.root.removeFromParent(); for (const s of this.shared.values()) s.dispose();
    if (this.own) this.model.traverse(o => { if (o.isMesh) o.material.dispose(); });
  }
}
