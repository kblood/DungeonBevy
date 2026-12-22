// Takes pictures of viewer/dist/index.html in real Chrome (muted). Normally on GitHub, see .github/workflows/viewer.yml:
//   PUPPETEER=<folder with node_modules/puppeteer-core> CHROME=<program> node viewer/test/shoot.mjs <out folder> [name,name]
import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath, pathToFileURL } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), puppeteer = createRequire(path.join(path.resolve(process.env.PUPPETEER || '.'), 'package.json'))('puppeteer-core');
const out = path.resolve(process.argv[2]), only = (process.argv[3] || '').split(',').filter(Boolean), page0 = path.join(here, '..', 'dist', 'index.html'); fs.mkdirSync(out, { recursive: true });
const WIDE = [1400, 860], PHONE = [390, 844], sleep = ms => new Promise(r => setTimeout(r, ms));
// when: a condition inside the page; time then stands still for the picture. wait: ms before the picture.
const cone = `viewer.fx.items.some(i => i.life === .6 && i.t > .28 && i.meshes.length === 1)`, flying = `viewer.fx.items.some(i => i.meshes.length === 2 && i.meshes[0].material.roughness === .7 && i.t / i.life > .45)`;
const SHOTS = [
  ['overview', 'oversigt', { wait: 1500 }], ['overview-card', 'oversigt', { wait: 900, run: `viewer.choose('goblin')` }],
  ['graveknight', 'en/graveknight/idle', { wait: 900 }], ['gloop', 'en/gloop/idle', { wait: 900 }], ['lionmarshal', 'en/lionmarshal/attack_a', { wait: 700 }],
  ['cinderhound', 'angreb/cinderhound/starscribe/special', { when: cone }], ['gravelback', 'angreb/gravelback/oathguard/attack_b', { when: flying }],
  ['starscribe', 'angreb/starscribe/goblin/attack_a', { when: `viewer.fx.items.length > 0`, wait: 90 }], ['dawnpriest', 'angreb/dawnpriest/goblin/special', { when: `viewer.fx.items.length > 0`, wait: 200 }],
  ['battle', 'slag', { wait: 6000, run: `viewer.state.teams = { dungeon: ['graveknight', 'gloop', 'goblin', 'cinderhound'], heroes: ['lionmarshal', 'starscribe', 'oathguard', 'dawnpriest'] }; viewer.show('angreb')` }],
  ['phone-overview', 'oversigt', { size: PHONE, wait: 1000 }], ['phone-single', 'en/graveknight/idle', { size: PHONE, wait: 700 }], ['phone-duel', 'angreb/cinderhound/starscribe/special', { size: PHONE, when: cone }],
  ['framed', 'oversigt', { framed: true, wait: 1500 }],
].filter(s => !only.length || only.includes(s[0]));
const browser = await puppeteer.launch({ executablePath: process.env.CHROME || 'google-chrome', headless: true, protocolTimeout: 180000, args: ['--mute-audio', ...(process.env.CHROME_ARGS || '--use-angle=d3d11').split(' '), '--ignore-gpu-blocklist', '--no-first-run'] });
try {
  const watch = p => { p.on('console', m => { if (['error', 'warn', 'warning'].includes(m.type())) console.log(`  ${m.type()}: ${m.text().slice(0, 400)}`); }); p.on('pageerror', e => console.log('  PAGE ERROR', String(e.stack || e).slice(0, 500))); p.on('requestfailed', r => console.log('  failed', r.url().slice(0, 120))); };
  const ready = async f => { await f.waitForFunction(() => { const l = document.getElementById('loading'); return window.viewer && l && (l.hidden || document.getElementById('loadbar').hidden); }, { timeout: 85000 }); };
  const page = await browser.newPage(); watch(page); let size = null, open = false;
  for (const [name, hash, o] of SHOTS) {
    const s = o.size || WIDE; if (s !== size) { size = s; await page.setViewport({ width: s[0], height: s[1], deviceScaleFactor: s === PHONE ? 2 : 1, isMobile: s === PHONE, hasTouch: s === PHONE }); if (s === PHONE) open = false; }
    let f = page; const t0 = Date.now();
    if (o.framed) { // as an artifact: sandboxed frame of its own origin, nothing may be fetched
      const inner = path.join(out, 'inner.html'), outer = path.join(out, 'outer.html'); fs.writeFileSync(inner, fs.readFileSync(page0, 'utf8').replace('<style>', `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:"><style>`));
      fs.writeFileSync(outer, '<body style="margin:0;background:#fff;padding:60px 100px"><iframe sandbox="allow-scripts" style="width:1100px;height:680px;border:0" src="inner.html"></iframe>'); await page.goto(pathToFileURL(outer).href); f = page.frames().find(x => /inner/.test(x.url())); await ready(f); open = false;
    } else if (!open) { await page.goto('about:blank'); await page.goto(pathToFileURL(page0).href + '#' + hash); await ready(page); open = true; console.log(`start ${Date.now() - t0} ms; ${await page.evaluate(() => { const g = viewer.renderer.getContext(), e = g.getExtension('WEBGL_debug_renderer_info'); return g.getParameter(e ? e.UNMASKED_RENDERER_WEBGL : g.RENDERER); })}`); }
    else await page.evaluate(h => { viewer.state.speed = 1; if (location.hash === '#' + h) viewer.show(viewer.state.view); else location.hash = h; }, hash);
    if (o.run) { await sleep(60); await f.evaluate(o.run); }
    if (o.when) await f.waitForFunction(`(${o.when}) && ${o.wait ? 'true' : '((viewer.state.speed = 0), true)'}`, { polling: 'raf', timeout: 40000 }).catch(e => console.log('  never came:', name));
    if (o.wait) await sleep(o.wait);
    const info = o.when ? '' : await f.evaluate(() => new Promise(ok => { let n = 0; const t = performance.now(), i = viewer.renderer.info.render; const go = () => { n++; const d = performance.now() - t; d > 700 ? ok(`${(n * 1000 / d).toFixed(0)} pictures/s, ${i.calls} calls, ${i.triangles} triangles`) : requestAnimationFrame(go); }; requestAnimationFrame(go); }));
    await f.evaluate(() => { viewer.state.speed = viewer.state.view === 'oversigt' ? 1 : 0; }); if (o.when) await sleep(120);
    await page.screenshot({ path: path.join(out, name + '.png') }); await f.evaluate(() => { viewer.state.speed = 1; }); console.log(name, `${Date.now() - t0} ms`, info);
  }
} finally { await browser.close(); }
