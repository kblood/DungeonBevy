// The page itself: loading, the three views, the panel and the camera.
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { CLIPS, SLOT, SIDE, KIND, DAMAGE, EFFECT, WHO, ORDER } from './text.js';
import { fromBase64, unpackGlb } from './unpack.js';
import { makeDef, Actor, LOOPS } from './actor.js';
import { Fx } from './fx.js';
import { Duel, Battle } from './combat.js';
import { Stage, makeBar } from './stage.js';
import { makeRenderer } from './gfx.js';

const $ = id => document.getElementById(id), KEYS = ['attack_a', 'attack_b', 'special'];
const h = (tag, props = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) { if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (v === true) e.setAttribute(k, ''); else if (v !== false && v != null) e.setAttribute(k, v); }
  e.append(...kids.flat().filter(k => k != null)); return e;
};
const metres = x => `${(Math.round(x * 10) / 10).toLocaleString('da-DK', { minimumFractionDigits: 1 })} m`;
const canvasOf = (w, hh) => { const c = document.createElement('canvas'); c.width = w; c.height = hh; return c; };
const calmQuery = window.matchMedia ? window.matchMedia('(prefers-reduced-motion: reduce)') : { matches: false };

let running = false;
function fail(e) {
  console.error(e); if (running) { const n = $('hint'); n.hidden = false; n.style.display = 'block'; n.textContent = `Fejl: ${e && e.message ? e.message : e}`; return; }
  const box = $('loading'); if (!box) return; box.hidden = false; $('loadbar').hidden = true;
  $('loadtext').textContent = `Siden kan ikke vise væsnerne. ${e && e.message ? e.message : e}`;
}
window.addEventListener('error', e => { if (e.error) fail(e.error); }); // messages without an error come from the browser itself
window.addEventListener('unhandledrejection', e => fail(e.reason));

// ---------------------------------------------------------------- start
const defs = new Map(); let ids = [];
const state = { view: 'oversigt', id: null, foe: {}, speed: 1, battle: false, repeat: false, everyone: false, teams: { dungeon: [], heroes: [] }, clip: 'idle' };
let renderer, stage, fx, camera, controls, view = null, last = 0, frameNo = 0, ratio = 1, slow = 0, tween = null, wide = 1, tall = 1;
const sideOf = id => defs.get(id).info.side || WHO[id]?.[0] || 'dungeon', other = side => (side === 'dungeon' ? 'heroes' : 'dungeon'), of = side => ids.filter(id => sideOf(id) === side);
const attackName = (id, key) => (WHO[id] ? WHO[id][4 + KEYS.indexOf(key)] : null) || SLOT[key];

async function start() {
  const canvas = $('canvas');
  try { renderer = makeRenderer(canvas); } catch (e) { throw new Error('Browseren mangler WebGL 2, som siden skal bruge til 3D.'); }
  renderer.toneMapping = THREE.ACESFilmicToneMapping; renderer.toneMappingExposure = 1.3; renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.PCFShadowMap; renderer.shadowMap.autoUpdate = false;
  stage = new Stage(renderer, canvasOf); fx = new Fx(stage.scene, stage.spark, canvasOf);
  camera = new THREE.PerspectiveCamera(36, 1, .1, 200); controls = new OrbitControls(camera, canvas); controls.enableDamping = !calmQuery.matches; controls.dampingFactor = .09; controls.maxPolarAngle = 1.54; controls.minDistance = .8; controls.addEventListener('start', () => { tween = null; if (view) view.touched = true; });
  const infos = JSON.parse($('infos').textContent), list = [...document.querySelectorAll('script[data-creature]')]; let n = 0, bad = [];
  for (const tag of list) {
    const id = tag.dataset.creature; $('loadtext').textContent = `Henter væsner: ${infos[id].name}`; $('loadbar').value = n++ / list.length;
    await new Promise(r => setTimeout(r, 0));
    try { defs.set(id, await makeDef(unpackGlb(fromBase64(tag.textContent)), infos[id])); } catch (e) { console.error(id, e); bad.push(infos[id].name); }
    tag.remove();
  }
  ids = [...defs.keys()].sort((a, b) => (ORDER.indexOf(a) + 100) % 100 - (ORDER.indexOf(b) + 100) % 100);
  if (!ids.length) throw new Error('Der er ingen væsner i filen.');
  if (bad.length) { $('hint').dataset.bad = `Kunne ikke læses: ${bad.join(', ')}`; }
  state.id = ids[0]; for (const s of ['dungeon', 'heroes']) { state.foe[s] = of(s)[0] || ids[0]; state.teams[s] = randomTeam(s); }
  readHash(); bindInput(); resize(); new ResizeObserver(resize).observe($('stage'));
  show(state.view); $('loading').hidden = true; running = true; requestAnimationFrame(frame);
}

function readHash() {
  const [v, a, b, k] = decodeURIComponent(location.hash.slice(1)).split('/');
  if (['oversigt', 'en', 'angreb', 'slag'].includes(v)) { state.view = v === 'slag' ? 'angreb' : v; state.battle = v === 'slag'; }
  if (defs.has(a)) { state.id = a; const s = other(sideOf(a)); if (v === 'angreb' && defs.has(b) && sideOf(b) === s) state.foe[s] = b; if (v === 'en' && defs.get(a).clips[b]) state.clip = b; }
  state.first = v === 'angreb' && KEYS.includes(k) ? k : null;
}
window.addEventListener('hashchange', () => { if (running) { readHash(); show(state.view); } }); // a link inside the page or a typed address
function writeHash() {
  const v = state.view, s = v === 'oversigt' ? 'oversigt' : v === 'en' ? `en/${state.id}` : state.battle ? 'slag' : `angreb/${state.id}/${foeId()}`;
  try { history.replaceState(null, '', '#' + s); } catch { /* not allowed in some frames */ }
}
const foeId = () => { const s = other(sideOf(state.id)); return defs.has(state.foe[s]) ? state.foe[s] : state.id; };
function randomTeam(side) { const pool = of(side).length ? of(side) : ids, bag = []; while (bag.length < 4) { const rest = pool.filter(i => !bag.includes(i)), from = rest.length ? rest : pool; bag.push(from[Math.floor(Math.random() * from.length)]); } return bag; }

// ---------------------------------------------------------------- camera
/** Puts the whole box in the picture, seen from direction dir (from the box towards the camera). */
function frameBox(box, dir, { instant = false, margin = 1.08, keep = false } = {}) {
  const centre = box.getCenter(new THREE.Vector3()), d = (keep ? new THREE.Vector3().subVectors(camera.position, controls.target) : new THREE.Vector3(...dir)).normalize();
  const right = new THREE.Vector3(0, 1, 0).cross(d).normalize(), up = new THREE.Vector3().crossVectors(d, right), tv = Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)), th = tv * camera.aspect; let far = 1; const c = new THREE.Vector3();
  for (let i = 0; i < 8; i++) { c.set(i & 1 ? box.max.x : box.min.x, i & 2 ? box.max.y : box.min.y, i & 4 ? box.max.z : box.min.z).sub(centre); far = Math.max(far, c.dot(d) + margin * Math.max(Math.abs(c.dot(right)) / th, Math.abs(c.dot(up)) / tv)); }
  const pos = centre.clone().addScaledVector(d, far); controls.maxDistance = Math.max(far * 2.2, 8); stage.fogFor(far);
  if (instant || calmQuery.matches) { tween = null; controls.target.copy(centre); camera.position.copy(pos); controls.update(); }
  else tween = { t: 0, p0: camera.position.clone(), p1: pos, c0: controls.target.clone(), c1: centre };
}
function moveCamera(dt) {
  if (!tween) return; tween.t = Math.min(1, tween.t + dt / .7); const k = tween.t * tween.t * (3 - 2 * tween.t);
  camera.position.lerpVectors(tween.p0, tween.p1, k); controls.target.lerpVectors(tween.c0, tween.c1, k); if (tween.t >= 1) tween = null;
}
function resize() {
  const r = $('stage').getBoundingClientRect(); wide = Math.max(1, r.width); tall = Math.max(1, r.height); camera.aspect = wide / tall; camera.updateProjectionMatrix(); setRatio();
  fx.signSize = 30 / tall * 2 * Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)); if (view && !view.touched && view.frame) view.frame(true);
}
function setRatio() {
  const cap = state.view === 'oversigt' ? 1.5 : 2; const q = Math.min(window.devicePixelRatio || 1, cap) * ratio; renderer.setPixelRatio(q); renderer.setSize(wide, tall, false); fx.dust.mat.uniforms.high.value = tall * q;
}

// ---------------------------------------------------------------- views
class HallView {
  constructor() {
    this.items = ids.map((id, i) => { const def = defs.get(id), a = new Actor(def); stage.scene.add(a.root); a.mixer.update((i * .73) % 2.4); return { id, a, label: h('button', { class: sideOf(id), 'aria-pressed': 'false', onclick: () => choose(id), ondblclick: () => go('en', id) }, def.name) }; });
    $('labels').append(...this.items.map(i => i.label)); this.sphere = new THREE.Sphere(); this.frustum = new THREE.Frustum(); this.m = new THREE.Matrix4(); this.v = new THREE.Vector3();
    const mark = this.mark = new THREE.Mesh(new THREE.RingGeometry(.9, 1, 48).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: 0xffb45e, transparent: true, opacity: .9, depthWrite: false })); mark.position.y = .03; mark.visible = false; stage.scene.add(mark);
    controls.enablePan = true; controls.minAzimuthAngle = -1.25; controls.maxAzimuthAngle = 1.25; this.frame(true); this.pick(null); $('hint').textContent = $('hint').dataset.bad || 'Klik på et væsen for at vælge det. Træk for at dreje.';
  }
  layout() {
    const asp = wide / tall, cols = asp > 1.05 ? 4 : asp > .62 ? 3 : 2, box = this.box = new THREE.Box3(); if (this.cols === cols) return; this.cols = cols;
    for (const side of ['dungeon', 'heroes']) {
      const s = side === 'dungeon' ? -1 : 1, list = this.items.filter(i => sideOf(i.id) === side).sort((p, q) => p.a.def.top - q.a.def.top); let z = 0, deep = 0;
      for (let r = 0; r < list.length; r += cols) {
        const row = list.slice(r, r + cols), size = i => Math.min(3.4, Math.max(.9, i.a.def.wide)), d = Math.max(...row.map(size)); z -= r ? (deep + d) / 2 + .55 : 0; deep = d; let x = .95 + ((r / cols) % 2) * .35;
        for (const i of row) { x += size(i) / 2; i.a.pos.set(s * x, 0, z); i.a.yaw = -s * .85; i.a.place(); x += size(i) / 2 + .4; }
      }
    }
    for (const i of this.items) { const r = i.a.def.wide / 2; box.expandByPoint(this.v.set(i.a.pos.x - r, 0, i.a.pos.z - r)); box.expandByPoint(this.v.set(i.a.pos.x + r, i.a.def.top, i.a.pos.z + r)); } this.size = box.clone();
  }
  frame(instant) { this.layout(); const b = this.size, c = b.getCenter(new THREE.Vector3()).setY(0); stage.use(0, { size: Math.max(b.max.x - b.min.x, b.max.z - b.min.z) * .62 + 1, back: b.min.z - 1.8, centre: c }); frameBox(b, [0, .62, 1], { instant, margin: 1.02 }); }
  pick(id) {
    this.id = id; for (const i of this.items) i.label.setAttribute('aria-pressed', String(i.id === id)); const it = this.items.find(i => i.id === id); this.mark.visible = !!it;
    if (it) { const r = it.a.def.radius * 1.25 + .15; this.mark.scale.set(r, 1, r); this.mark.position.x = it.a.pos.x; this.mark.position.z = it.a.pos.z; for (const o of this.items) if (o !== it && o.a.stateName !== 'idle') o.a.idle(); it.a.play('cheer', { fade: .2 }); it.until = 1.8; }
  }
  under(ray) { let best = null, near = Infinity; const b = new THREE.Box3(), p = new THREE.Vector3(); for (const i of this.items) { const r = Math.max(.35, i.a.def.wide * .42); b.min.set(i.a.pos.x - r, 0, i.a.pos.z - r); b.max.set(i.a.pos.x + r, i.a.def.top, i.a.pos.z + r); if (ray.intersectBox(b, p)) { const d = p.distanceTo(ray.origin); if (d < near) { near = d; best = i.id; } } } return best; }
  hover(id) { if (id === this.over) return; this.over = id; for (const i of this.items) i.label.classList.toggle('over', i.id === id); $('canvas').style.cursor = id ? 'pointer' : 'grab'; }
  update(dt) {
    camera.updateMatrixWorld(); this.frustum.setFromProjectionMatrix(this.m.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
    this.items.forEach((i, n) => {
      const { a } = i, d = a.def; this.sphere.center.set(a.pos.x, d.mid, a.pos.z); this.sphere.radius = Math.max(d.top, d.wide) * .6 + .3; const seen = this.frustum.intersectsSphere(this.sphere); a.root.visible = seen; i.debt = (i.debt || 0) + dt;
      if (i.until > 0 && (i.until -= dt) <= 0) a.idle(.3);
      if (seen) { const half = this.items.length > 12 && this.v.copy(camera.position).distanceTo(this.sphere.center) > 13; if (!half || (n + frameNo) % 2 === 0) { a.update(Math.min(i.debt, .1)); i.debt = 0; } } else i.debt = 0;
      this.v.set(a.pos.x, 0, a.pos.z + d.radius * .7).project(camera); const on = seen && this.v.z < 1; i.label.style.display = on ? '' : 'none'; if (on) i.label.style.transform = `translate(${((this.v.x * .5 + .5) * wide).toFixed(1)}px, ${((.5 - this.v.y * .5) * tall).toFixed(1)}px) translate(-50%, 2px)`;
    });
  }
  dispose() { for (const i of this.items) i.a.dispose(); $('labels').replaceChildren(); this.mark.removeFromParent(); this.mark.geometry.dispose(); this.mark.material.dispose(); $('canvas').style.cursor = ''; }
}

class SingleView {
  constructor() { const def = this.def = defs.get(state.id); this.a = new Actor(def); stage.scene.add(this.a.root); this.a.update(0); controls.enablePan = false; controls.minAzimuthAngle = -Infinity; controls.maxAzimuthAngle = Infinity; this.frame(true); this.play(def.clips[state.clip] ? state.clip : 'idle'); $('hint').textContent = 'Træk for at dreje. Rul eller knib for at zoome.'; }
  frame(instant) { const b = this.def.box.clone(), r = Math.max(1.25, this.def.wide * .75 + .45); stage.use(1, { radius: r, size: Math.max(r * 1.35, this.def.top * 1.1), centre: new THREE.Vector3(0, this.def.top * .3, 0) }); b.min.y = 0; b.max.y += .12 * this.def.top; b.expandByVector(new THREE.Vector3(this.def.top * .1, 0, this.def.top * .1)); frameBox(b, [.42, .3, 1], { instant, margin: 1.2 }); }
  play(name) {
    this.name = name; state.clip = name; const loop = LOOPS.has(name), a = this.a; this.rest = 0;
    a.play(name, { fade: .18, again: true, done: loop ? null : () => { this.rest = name === 'death' ? 1.6 : .5; } });
    for (const b of document.querySelectorAll('[data-clip]')) b.setAttribute('aria-pressed', String(b.dataset.clip === name));
  }
  update(dt) {
    if (this.rest > 0 && (this.rest -= dt) <= 0) this.play(state.repeat ? this.name : 'idle');
    this.a.update(dt); if (this.name === 'walk' || this.name === 'run') stage.roll((this.def.info.clips?.[this.name]?.speed || 1) * dt);
  }
  dispose() { this.a.dispose(); }
}

class DuelView {
  constructor() {
    controls.enablePan = false; controls.minAzimuthAngle = -Infinity; controls.maxAzimuthAngle = Infinity; this.duel = new Duel(stage.scene, fx, { attacker: defs.get(state.id), target: defs.get(foeId()), make: d => new Actor(d, { own: true }), say: (k, gap) => this.say(k, gap) });
    this.gap = 3.2; if (calmQuery.matches) this.gap = Math.max(...KEYS.map(k => this.duel.gap(k))); this.frame(true); $('hint').textContent = 'Træk for at dreje. Rul eller knib for at zoome.'; $('banner').textContent = '';
  }
  frame(instant) {
    const { a, b } = this.duel, t = Math.max(a.def.top, b.def.top), g = this.gap / 2, box = new THREE.Box3(new THREE.Vector3(-g - a.def.wide * .5, 0, -.6), new THREE.Vector3(g + b.def.wide * .5, t + .75, .6));
    stage.use(2, { size: Math.max(6, this.gap * .7 + 3), back: -4.6 }); frameBox(box, [.12, .3, 1], { instant, margin: 1.1, keep: this.touched });
  }
  say(key, gap) { $('banner').textContent = attackName(state.id, key); press(key); if (!calmQuery.matches && !this.touched && Math.abs(gap - this.gap) > .25) { this.gap = gap; this.frame(false); } }
  run(keys) { this.duel.start(keys, () => { press(null); $('banner').textContent = ''; if (state.everyone && keys.length > 1) this.next = true; }); }
  update(dt) {
    this.duel.update(dt);
    if (this.next) { this.next = false; const all = ids, id = all[(all.indexOf(state.id) + 1) % all.length]; state.id = id; show('angreb'); view.run(KEYS); }
  }
  dispose() { this.duel.dispose(); $('banner').textContent = ''; }
}
const press = key => { for (const b of document.querySelectorAll('[data-attack]')) b.setAttribute('aria-pressed', String(b.dataset.attack === key)); };

class BattleView {
  constructor() { controls.enablePan = false; controls.minAzimuthAngle = -Infinity; controls.maxAzimuthAngle = Infinity; this.begin(); this.frame(true); $('hint').textContent = 'Træk for at dreje. Rul eller knib for at zoome.'; }
  begin() {
    if (this.fight) this.fight.dispose(); this.wait = 0; $('banner').textContent = '';
    this.fight = new Battle(stage.scene, fx, { left: state.teams.dungeon.map(i => defs.get(i)), right: state.teams.heroes.map(i => defs.get(i)), make: d => new Actor(d, { own: true }), bar: makeBar, over: w => { this.wait = 5; $('banner').textContent = w ? 'Heltene vinder' : 'Fangekælderen vinder'; } });
  }
  frame(instant) { stage.use(2, { size: 9.5, back: -7.2 }); frameBox(new THREE.Box3(new THREE.Vector3(-6, 0, -3.4), new THREE.Vector3(6, 2.6, 3.6)), [0, .55, 1], { instant, margin: 1.02 }); }
  update(dt) { this.fight.update(dt); if (this.wait > 0 && (this.wait -= dt) <= 0) this.begin(); }
  dispose() { this.fight.dispose(); $('banner').textContent = ''; }
}

// ---------------------------------------------------------------- panel
function picker(value, onpick, list = null) {
  const s = h('select', { 'aria-label': 'Vælg væsen', onchange: e => onpick(e.target.value) });
  for (const side of ['dungeon', 'heroes']) { const l = (list || ids).filter(i => sideOf(i) === side); if (l.length) s.append(h('optgroup', { label: SIDE[side] }, l.map(i => h('option', { value: i }, defs.get(i).name)))); }
  s.value = value; return s;
}
function pickRow() { const step = n => () => pick(ids[(ids.indexOf(state.id) + n + ids.length) % ids.length]); return h('div', { class: 'pick' }, h('button', { onclick: step(-1), 'aria-label': 'Forrige væsen' }, '‹'), picker(state.id, pick), h('button', { onclick: step(1), 'aria-label': 'Næste væsen' }, '›')); }
function slider() {
  const out = h('output', {}, ''), show = v => { out.textContent = `${v.toLocaleString('da-DK', { maximumFractionDigits: 2 })}×`; }; show(state.speed);
  const i = h('input', { type: 'range', min: '0.1', max: '2', step: '0.05', value: state.speed, oninput: e => { state.speed = Number(e.target.value); show(state.speed); } }); return h('label', { class: 'slide' }, 'Fart', i, out);
}
const check = (text, on, set) => { const i = h('input', { type: 'checkbox', onchange: e => set(e.target.checked) }); i.checked = on; return h('label', { class: 'check' }, i, text); };
function facts(def, key) {
  const k = def.attacks[key], bits = [KIND[k.kind] || k.kind]; if (k.reach) bits.push(`rækker ${metres(k.reach)}`); if (k.radius) bits.push(`radius ${metres(k.radius)}`);
  if (k.kind !== 'self' && k.damage && !k.friendly && DAMAGE[k.damage]) bits.push(`skade: ${DAMAGE[k.damage]}`); if (k.effect && EFFECT[k.effect]) bits.push(`virkning: ${EFFECT[k.effect][0].toLowerCase()}`); return bits.join(', ');
}
const dot = color => { const d = h('span', { class: 'dot' }); d.style.background = color; return d; };
function panel() {
  const p = $('panel'), def = defs.get(state.id), who = WHO[state.id] || [], side = sideOf(state.id); p.hidden = state.view === 'oversigt'; p.scrollTop = 0;
  if (state.view === 'en') p.replaceChildren(pickRow(), h('h2', {}, def.name), h('p', { class: `side ${side}` }, SIDE[side]), who[2] ? h('p', {}, who[2]) : '',
    h('dl', {}, ...[['Rolle', who[1]], ['Højde', metres(def.height)], [side === 'dungeon' ? 'Kan lide' : 'Vane', who[3]]].filter(r => r[1]).flatMap(([a, b]) => [h('dt', {}, a), h('dd', {}, b)])),
    h('h3', {}, 'Bevægelser'), h('div', { class: 'clips' }, CLIPS.filter(([k]) => def.clips[k]).map(([k, t]) => h('button', { 'data-clip': k, 'aria-pressed': 'false', onclick: () => view.play(k) }, t))), slider(), check('Gentag bevægelsen', state.repeat, v => { state.repeat = v; }),
    h('h3', {}, 'Angreb'), h('ul', { class: 'attacks' }, KEYS.filter(k => def.attacks[k]).map(k => h('li', {}, dot(def.attacks[k].color), h('b', {}, attackName(state.id, k)), h('small', {}, `${SLOT[k]}. ${facts(def, k)}`)))), h('button', { class: 'main', onclick: () => go('angreb') }, 'Se angrebene mod en modstander'));
  else if (state.view === 'angreb') {
    const mode = h('div', { class: 'row' }, h('button', { 'aria-pressed': String(!state.battle), onclick: () => { state.battle = false; show('angreb'); } }, 'En mod en'), h('button', { 'aria-pressed': String(state.battle), onclick: () => { state.battle = true; show('angreb'); } }, 'Slag')); mode.style.margin = '0 0 14px';
    if (!state.battle) p.replaceChildren(mode, h('label', { class: 'field' }, h('span', {}, 'Angriber'), picker(state.id, pick)), h('label', { class: 'field' }, h('span', {}, 'Modstander'), picker(foeId(), id => { state.foe[sideOf(id)] = id; show('angreb'); }, of(other(side)).length ? of(other(side)) : ids)),
      h('h3', {}, 'Angreb'), ...KEYS.filter(k => def.attacks[k]).map(k => h('button', { class: 'attackbtn', 'data-attack': k, 'aria-pressed': 'false', onclick: () => view.run([k]) }, dot(def.attacks[k].color), attackName(state.id, k), h('small', {}, facts(def, k)))),
      h('div', { class: 'row' }, h('button', { class: 'main', onclick: () => view.run(KEYS) }, 'Kør alle angreb')), check('Fortsæt med næste væsen', state.everyone, v => { state.everyone = v; }), slider());
    else p.replaceChildren(mode, h('p', {}, 'Fire mod fire. De kæmper selv, til den ene side er faldet. Så begynder slaget igen.'), h('div', { class: 'teams' }, ['dungeon', 'heroes'].map(s => h('h3', { class: `side ${s}` }, SIDE[s])), [0, 1, 2, 3].flatMap(n => ['dungeon', 'heroes'].map(s => picker(state.teams[s][n], id => { state.teams[s][n] = id; view.begin(); }, of(s).length ? of(s) : ids)))),
      h('div', { class: 'row' }, h('button', { class: 'main', onclick: () => view.begin() }, 'Start forfra'), h('button', { onclick: () => { for (const s of ['dungeon', 'heroes']) state.teams[s] = randomTeam(s); panel(); view.begin(); } }, 'Tilfældige hold')), slider());
  }
}
function choose(id) {
  state.id = id; view.pick(id); const def = defs.get(id), who = WHO[id] || [], card = $('card'); card.hidden = false; $('hint').hidden = true;
  card.replaceChildren(h('div', {}, h('h2', {}, def.name), h('p', {}, `${who[1] || SIDE[sideOf(id)]}. ${metres(def.height)} høj.`)), h('div', { class: 'row' }, h('button', { class: 'main', onclick: () => go('en') }, 'Se tæt på'), h('button', { onclick: () => { state.battle = false; go('angreb'); } }, 'Se angreb')));
}
function pick(id) { if (!defs.has(id)) return; state.id = id; show(state.view); }
function go(v, id) { if (id) state.id = id; show(v); }
function show(v) {
  if (view) view.dispose(); view = null; fx.clear(); tween = null; state.view = v; $('card').hidden = true; $('hint').hidden = false; $('panel').hidden = v === 'oversigt';
  for (const b of document.querySelectorAll('[data-view]')) b.setAttribute('aria-pressed', String(b.dataset.view === v));
  panel(); resize(); view = v === 'oversigt' ? new HallView() : v === 'en' ? new SingleView() : state.battle ? new BattleView() : new DuelView(); writeHash();
  if (state.first && view.run) view.run([state.first]); state.first = null;
}

// ---------------------------------------------------------------- input and the loop
function bindInput() {
  for (const b of document.querySelectorAll('[data-view]')) b.addEventListener('click', () => show(b.dataset.view));
  const c = $('canvas'), ray = new THREE.Raycaster(), p = new THREE.Vector2(); let down = null;
  const at = e => { const r = c.getBoundingClientRect(); p.set((e.clientX - r.left) / r.width * 2 - 1, 1 - (e.clientY - r.top) / r.height * 2); ray.setFromCamera(p, camera); return view.under ? view.under(ray.ray) : null; };
  c.addEventListener('pointerdown', e => { down = down ? null : { x: e.clientX, y: e.clientY, t: performance.now() }; });
  c.addEventListener('pointerup', e => { const d = down; down = null; if (d && view.under && Math.hypot(e.clientX - d.x, e.clientY - d.y) < 8 && performance.now() - d.t < 600) { const id = at(e); if (id) choose(id); } });
  c.addEventListener('pointercancel', () => { down = null; }); c.addEventListener('dblclick', e => { const id = at(e); if (id) go('en', id); });
  c.addEventListener('pointermove', e => { if (e.pointerType === 'mouse' && !e.buttons && view.hover) view.hover(at(e)); });
  c.addEventListener('wheel', () => { tween = null; view.touched = true; }, { passive: true });
  c.addEventListener('keydown', e => { const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (n && state.view === 'en') { e.preventDefault(); pick(ids[(ids.indexOf(state.id) + n + ids.length) % ids.length]); } });
  c.addEventListener('webglcontextlost', e => { e.preventDefault(); running = false; fail('Grafikken blev afbrudt. Hent siden igen.'); });
}
function frame(now) {
  requestAnimationFrame(frame); const gone = now - last; if (gone < 12) return; last = now; frameNo++; const real = Math.min(.05, gone / 1000), dt = real * (state.view === 'oversigt' ? 1 : state.speed);
  // too slow for a while: draw fewer pixels
  if (gone < 400) { slow = slow * .97 + gone * .03; if (slow > 34 && ratio > .55 && frameNo % 90 === 0) { ratio *= .8; slow = 20; setRatio(); } }
  view.update(dt); fx.update(dt); stage.update(real); moveCamera(real); controls.update();
  renderer.shadowMap.needsUpdate = state.view !== 'oversigt' || frameNo % 2 === 0; renderer.render(stage.scene, camera);
}
window.viewer = { state, defs, show, choose, get view() { return view; }, get renderer() { return renderer; }, get camera() { return camera; }, get stage() { return stage; }, get fx() { return fx; } };
start().catch(fail);
