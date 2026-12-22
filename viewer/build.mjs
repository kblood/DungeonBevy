#!/usr/bin/env node
// Builds viewer/dist/index.html: one file with everything inside. Run any time:  node viewer/build.mjs [--csp] [--labels]
//   --csp     adds a strict content policy to the page itself (nothing may be fetched)
//   --labels  prints the English attack names of the JSON files beside the Danish ones of src/text.js
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath, pathToFileURL } from 'node:url';
import { packGlb, repairGlb } from './pack.mjs';

const here = path.dirname(fileURLToPath(import.meta.url)), root = path.resolve(here, '..'), dev = path.resolve(root, '..'), models = path.join(root, 'assets', 'creatures');
/** An installed package in a neighbouring project (only read). */
export function installed(name, test) {
  const found = [path.join(root, 'node_modules', name), ...fs.readdirSync(dev).map(d => path.join(dev, d, 'node_modules', name))].filter(p => fs.existsSync(path.join(p, 'package.json')) && fs.existsSync(path.join(p, test)))
    .map(p => ({ p, v: JSON.parse(fs.readFileSync(path.join(p, 'package.json'), 'utf8')).version })).sort((a, b) => b.v.localeCompare(a.v, 'en', { numeric: true }));
  if (!found.length) throw new Error(`${name} was not found in any node_modules under ${dev}`); return found[0];
}
export const three = installed('three', 'examples/jsm/loaders/GLTFLoader.js'), esbuildAt = installed('esbuild', 'lib/main.js');
export const esbuild = (m => m.default || m)(await import(pathToFileURL(path.join(esbuildAt.p, 'lib', 'main.js')).href));
export const threePlugin = { name: 'three', setup(b) { b.onResolve({ filter: /^three($|\/)/ }, a => ({ path: a.path === 'three' ? path.join(three.p, 'build', 'three.module.js') : path.join(three.p, 'examples', 'jsm', a.path.replace(/^three\/addons\//, '')) })); } };

export function creatures() {
  // the side comes from the roster's headings, since the JSON files do not all spell it alike
  const order = new Map(), missing = [], ready = []; let side = 'dungeon';
  for (const line of fs.readFileSync(path.join(root, 'docs', 'ROSTER.md'), 'utf8').split(/\r?\n/)) { if (/^#/.test(line)) side = /hero/i.test(line) && !/creatures/i.test(line) ? 'heroes' : 'dungeon'; const m = /^\| *([a-z][a-z0-9_]*) *\|/.exec(line); if (m && m[1] !== 'id') order.set(m[1], side); }
  for (const [id, side] of order) {
    const glb = path.join(models, id + '.glb'), json = path.join(models, id + '.json'); if (!fs.existsSync(glb) || !fs.existsSync(json)) { missing.push(id); continue; }
    try { const { glb: source, flips, handles } = repairGlb(fs.readFileSync(glb)); ready.push({ id, source, flips, handles, info: { ...JSON.parse(fs.readFileSync(json, 'utf8')), side }, ...packGlb(source) }); } catch (e) { missing.push(`${id} (${e.message})`); }
  }
  return { ready, missing };
}

async function main() {
  const { ready, missing } = creatures(), src = path.join(here, 'src'), read = f => fs.readFileSync(path.join(src, f), 'utf8'); if (!ready.length) throw new Error('no creatures found');
  const out = await esbuild.build({ entryPoints: [path.join(src, 'main.js')], bundle: true, minify: true, write: false, format: 'iife', target: 'es2021', legalComments: 'none', charset: 'utf8', plugins: [threePlugin], logLevel: 'warning' });
  const code = out.outputFiles[0].text.replace(/<\/script/gi, '<\\/script').replace(/<!--/g, '<\\!--');
  const infos = JSON.stringify(Object.fromEntries(ready.map(c => [c.id, c.info]))).replace(/</g, '\\u003c');
  const data = `<script type="application/json" id="infos">${infos}</script>\n` + ready.map(c => `<script type="text/plain" data-creature="${c.id}">${c.packed.toString('base64')}</script>`).join('\n');
  const licence = `<!--\nUses three.js ${three.v} (https://threejs.org) and, inside it, fflate (Copyright (c) 2023 Arjun Barrett), both under the MIT licence:\n\n${fs.readFileSync(path.join(three.p, 'LICENSE'), 'utf8').replace(/--/g, '-').trim()}\n-->`;
  const csp = process.argv.includes('--csp') ? `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:">` : '';
  const parts = { '<!--CSP-->': csp, '<!--LICENCES-->': licence, '/*STYLE*/': read('style.css'), '<!--DATA-->': data, '/*CODE*/': code }; let html = read('index.html');
  for (const [k, v] of Object.entries(parts)) html = html.replace(k, () => v);
  const dist = path.join(here, 'dist'); fs.mkdirSync(dist, { recursive: true }); fs.writeFileSync(path.join(dist, 'index.html'), html);
  const kb = n => `${Math.round(n / 1024)} KB`; for (const c of ready) console.log(`${c.id.padEnd(14)} ${kb(c.stats.from).padStart(8)} -> ${kb(c.stats.to).padStart(7)}${c.flips ? `   ${c.flips} rotation keys and ${c.handles} handles with a flipped sign put right` : ''}`);
  if (process.argv.includes('--labels')) { const t = await import(pathToFileURL(path.join(src, 'text.js')).href); for (const c of ready) console.log(c.id, ['attack_a', 'attack_b', 'special'].map((k, i) => `${c.info.attacks[k]?.label ?? '-'} = ${t.WHO[c.id]?.[4 + i] ?? '?'}`).join(' | ')); }
  console.log(`three ${three.v}, code ${kb(code.length)}; ${ready.length} creatures; page ${(Buffer.byteLength(html) / 1048576).toFixed(2)} MiB`); if (missing.length) console.log(`skipped: ${missing.join(', ')}`);
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
