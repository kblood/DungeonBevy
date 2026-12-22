// node viewer/test/test.mjs   Tests without a browser: 1. packed models move like the originals; 2. the whole page code runs with a dummy
// renderer: every creature, clip and attack, plus battles. It does not test how anything looks, nor the graphics card's programs.
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import assert from 'node:assert/strict'; import { fileURLToPath, pathToFileURL } from 'node:url';
import { creatures, esbuild, threePlugin } from '../build.mjs'; import { El } from './dom.mjs';
const here = path.dirname(fileURLToPath(import.meta.url)), src = path.join(here, '..', 'src'), tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'viewer-test-')), out = f => path.join(tmp, f);
const bundle = async (code, name, extra = []) => { await esbuild.build({ stdin: { contents: code, resolveDir: src }, bundle: true, outfile: out(name), format: 'esm', target: 'es2022', plugins: [threePlugin, ...extra], logLevel: 'warning' }); return import(pathToFileURL(out(name)).href); };
globalThis.self = globalThis; const { ready, missing } = creatures(); let failed = 0; process.on('exit', () => fs.rmSync(tmp, { recursive: true, force: true }));

// ---- 1. packed equals original
const lib = await bundle(`export * as THREE from 'three'; export { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'; export * from './unpack.js';`, 'lib.mjs');
const { THREE } = lib, load = buf => new Promise((ok, no) => new lib.GLTFLoader().parse(buf, '', ok, no)); let worst = 0, worstAt = '';
for (const c of ready) {
  const file = c.source, [a, b] = [await load(file.buffer.slice(file.byteOffset, file.byteOffset + file.length)), await load(lib.unpackGlb(lib.fromBase64(c.packed.toString('base64'))))];
  const parts = g => { const m = [], bones = []; g.scene.traverse(o => { if (o.isSkinnedMesh) m.push(o); if (o.isBone) bones.push(o); }); return { m, bones, mixer: new THREE.AnimationMixer(g.scene) }; }, A = parts(a), B = parts(b);
  assert.equal(A.m.length, B.m.length); assert.equal(A.bones.length, B.bones.length); assert.deepEqual(a.animations.map(x => x.name), b.animations.map(x => x.name)); let bad = 0, where = '';
  A.m.forEach((m, i) => { const n = B.m[i]; assert.ok(m.geometry.index.array.every((x, j) => x === n.geometry.index.array[j]), c.id + ' faces'); assert.deepEqual(m.geometry.attributes.skinIndex.array, n.geometry.attributes.skinIndex.array); assert.deepEqual(m.geometry.attributes.color.array, n.geometry.attributes.color.array); assert.equal(m.material.name, n.material.name); assert.ok(m.material.vertexColors); });
  const p = new THREE.Vector3(), q = new THREE.Vector3();
  a.animations.forEach((clip, ci) => {
    const other = b.animations[ci]; assert.ok(Math.abs(clip.duration - other.duration) < 1e-6, `${c.id} ${clip.name} length`); for (const x of [A, B]) x.mixer.stopAllAction(); A.mixer.clipAction(clip).play(); B.mixer.clipAction(other).play();
    for (let s = 0; s < 17; s++) {
      const t = clip.duration * s / 17; A.mixer.setTime(t); B.mixer.setTime(t); a.scene.updateMatrixWorld(true); b.scene.updateMatrixWorld(true);
      A.m.forEach((m, i) => { const n = B.m[i], count = m.geometry.attributes.position.count; for (let v = s % 7; v < count; v += 41) { m.getVertexPosition(v, p); n.getVertexPosition(v, q); const d = p.distanceTo(q); if (!(d <= bad)) { bad = d; where = `${clip.name} ${t.toFixed(2)}`; } } });
    }
  });
  if (!(bad < .002)) { failed++; console.log(`PACK ${c.id}: ${(bad * 1000).toFixed(2)} mm off in ${where}`); } if (bad > worst) { worst = bad; worstAt = `${c.id} ${where}`; }
}
console.log(`pack: ${ready.length} creatures, largest difference of a surface point ${(worst * 1000).toFixed(3)} mm (${worstAt})`);

// ---- 2. the page
globalThis.stageSize = [900, 700]; const doc = globalThis.document = new El('document'); doc.ownerDocument = doc; doc.createElement = t => new El(t); doc.createElementNS = (_, t) => new El(t);
const byId = {}; for (const [t, id] of [['div', 'loading'], ['p', 'loadtext'], ['progress', 'loadbar'], ['canvas', 'canvas'], ['section', 'stage'], ['div', 'labels'], ['div', 'banner'], ['div', 'card'], ['p', 'hint'], ['aside', 'panel'], ['script', 'infos']]) { byId[id] = new El(t); doc.append(byId[id]); }
doc.getElementById = id => byId[id]; byId.infos.textContent = JSON.stringify(Object.fromEntries(ready.map(c => [c.id, c.info]))); for (const v of ['oversigt', 'en', 'angreb']) { const b = new El('button'); b.dataset.view = v; doc.append(b); }
for (const c of ready) { const s = new El('script'); s.dataset.creature = c.id; s.textContent = c.packed.toString('base64'); doc.append(s); }
const listeners = {}; let frame = null, problem = null; globalThis.window = globalThis; globalThis.addEventListener = (t, f) => { listeners[t] = f; }; globalThis.location = { hash: '' }; globalThis.history = { replaceState(a, b, h) { location.hash = h; } }; globalThis.matchMedia = () => ({ matches: false }); globalThis.devicePixelRatio = 2;
globalThis.ResizeObserver = class { observe() {} }; globalThis.requestAnimationFrame = f => { frame = f; return 1; }; const err = console.error; console.error = (...a) => { problem = a; err(...a); };
const dummy = { name: 'dummy', setup(b) { b.onLoad({ filter: /[\\/]gfx\.js$/ }, () => ({ loader: 'js', contents: `export const makeRenderer = canvas => ({ shadowMap: {}, domElement: canvas, setPixelRatio() {}, setSize() {}, render(s, c) { s.updateMatrixWorld(); c.updateMatrixWorld(); globalThis.drawn++; s.traverse(o => { if (o.geometry && !o.geometry.attributes.position) throw new Error('no positions'); }); } }); export const makeEnvironment = () => null;` })); } }; globalThis.drawn = 0;
await bundle(`import './main.js';`, 'page.mjs', [dummy]); for (let i = 0; i < 4000 && !frame; i++) await new Promise(r => setTimeout(r, 5));
assert.ok(frame, 'the page did not start: ' + byId.loadtext.textContent); assert.equal(problem, null); assert.equal(byId.loading.hidden, true); const { viewer } = globalThis; let now = 100;
const go = (seconds, until) => { for (let t = 0; t < seconds; t += 1 / 30) { now += 1000 / 30; const f = frame; f(now); if (until && until()) return t; } return seconds; };
const sane = name => { viewer.stage.scene.updateMatrixWorld(true); viewer.stage.scene.traverse(o => { for (const e of o.matrixWorld.elements) if (!Number.isFinite(e)) throw new Error(`${name}: ${o.name || o.type} has no place`); }); };
const click = (sel, i = 0) => { const b = byId.panel.querySelectorAll(sel)[i]; assert.ok(b, sel); b.fire('click'); };
go(1); sane('hall'); const labels = byId.labels.kids; assert.equal(labels.length, viewer.defs.size); labels[2 % labels.length].fire('click'); go(3); assert.equal(byId.card.hidden, false);
{ const it = viewer.view.items[0], v = new THREE.Vector3(it.a.pos.x, it.a.def.mid, it.a.pos.z).project(viewer.camera), e = { clientX: (v.x + 1) / 2 * 900, clientY: (1 - v.y) / 2 * 700, pointerId: 1 }; byId.canvas.fire('pointermove', e); byId.canvas.fire('pointerdown', e); byId.canvas.fire('pointerup', e); console.log(`click on ${it.id} chose ${viewer.state.id}`); }
const inside = viewer.view.items.filter(i => { const v = new THREE.Vector3(i.a.pos.x, i.a.def.mid, i.a.pos.z).project(viewer.camera); return Math.abs(v.x) <= 1 && Math.abs(v.y) <= 1; }).length; assert.equal(inside, viewer.defs.size, 'not everyone is in the first picture');
const rows = []; for (const [id, d] of viewer.defs) {
  viewer.state.id = id; viewer.show('en'); for (const b of byId.panel.querySelectorAll('[data-clip]')) { b.fire('click'); go(.4); } go(4); sane(id);
  assert.ok(d.top > d.height * .5 && d.top < d.height * 1.9, `${id}: idle top ${d.top.toFixed(2)} but height ${d.height}`);
  viewer.show('angreb'); const duel = viewer.view.duel, seen = { hit: 0, death: 0 }, play = duel.b.play.bind(duel.b); duel.b.play = (n, o) => { if (n in seen) seen[n]++; return play(n, o); };
  const strikes = []; const s0 = duel.strike.bind(duel); duel.combat.rule.strike = (a, b, k, p, l) => { strikes.push(k.key); return s0(a, b, k, p, l); };
  viewer.view.run(['attack_a', 'attack_b', 'special']); go(.1); const t = go(45, () => !duel.busy); assert.ok(!duel.busy, `${id}: the show never ended`); sane(id);
  for (const [k, atk] of Object.entries(d.attacks)) if (!strikes.includes(k)) { failed++; console.log(`SHOW ${id}: ${k} (${atk.kind}, reach ${atk.reach}, radius ${atk.radius}) strikes nobody`); }
  for (const k of Object.values(d.attacks)) for (const h of k.hits) assert.ok(Number.isFinite(h)); const p = new THREE.Vector3(); for (const k of Object.values(d.attacks)) { if (k.bone && !duel.a.byName.has(k.bone)) { failed++; console.log(`BONE ${id}: ${k.key} names ${k.bone}, which is not there`); } duel.a.source(k, p); if (p.distanceTo(duel.a.pos) > 5 + d.height) console.log(`note ${id}: ${k.key} starts ${p.distanceTo(duel.a.pos).toFixed(1)} m away`); }
  rows.push(`${id.padEnd(13)} show ${t.toFixed(1).padStart(4)} s, top ${d.top.toFixed(2)} (height ${d.height}), radius ${d.radius.toFixed(2)}, wide ${d.wide.toFixed(2)}, gaps ${Object.keys(d.attacks).map(k => duel.gap(k).toFixed(1)).join(' ')}`);
}
console.log(rows.join('\n'));
viewer.state.battle = true; viewer.show('angreb'); const wins = [0, 0], long = [];
for (let i = 0; i < 12; i++) { const f = viewer.view.fight; const t = go(150, () => f.winner !== null); if (f.winner === null) { failed++; console.log('BATTLE did not end'); break; } wins[f.winner]++; long.push(Math.round(f.time)); sane('battle'); go(5.5); assert.notEqual(viewer.view.fight, f, 'battle did not start again'); byId.panel.querySelectorAll('button[aria-pressed]'); [...byId.panel.all()].find(e => e.textContent === 'Tilfældige hold').fire('click'); }
console.log(`battles: dungeon ${wins[0]}, heroes ${wins[1]}; seconds ${long.join(' ')}`);
for (const size of [[390, 420], [1900, 300], [300, 900]]) { globalThis.stageSize = size; for (const v of ['oversigt', 'en', 'angreb']) { viewer.show(v); go(.3); sane(v + size); } }
viewer.show('oversigt'); const kids = viewer.stage.scene.children.length; for (let i = 0; i < 5; i++) { viewer.show('en'); go(.1); viewer.state.battle = i % 2 > 0; viewer.show('angreb'); go(.6); viewer.show('oversigt'); } assert.equal(viewer.stage.scene.children.length, kids, 'something is left behind'); assert.equal(problem, null);
console.log(`page: ${drawn} pictures drawn by the dummy renderer; missing models: ${missing.length ? missing.join(', ') : 'none'}`); console.log(failed ? `${failed} FAILED` : 'all passed'); process.exit(failed ? 1 : 0);
