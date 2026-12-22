// Rooms and light: stone floor, walls with torches, one warm light with shadow, cool fill.
import * as THREE from 'three';
import { makeEnvironment } from './gfx.js';

const DARK = 0x0c0b11, WARM = 0xffb06a;
let seed = 7; const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);

function stoneTexture(canvas, rows, cols, brick) {
  const S = 512, c = canvas(S, S), x = c.getContext('2d'), rh = S / rows, cw = S / cols;
  x.fillStyle = '#1d1a1c'; x.fillRect(0, 0, S, S);
  for (let r = 0; r < rows; r++) for (let i = -1; i <= cols; i++) {
    const off = brick || r % 2 ? (r % 2) * cw / 2 : 0, l = 74 + ((r * 31 + ((i + cols) % cols) * 57) % 29), g = 3; // same tone on both edges, so that it repeats
    x.fillStyle = `rgb(${l + 6},${l + 1},${l - 1})`; x.beginPath(); x.rect(i * cw + off + g, r * rh + g, cw - 2 * g, rh - 2 * g); x.fill();
    x.fillStyle = 'rgba(255,240,220,.09)'; x.fillRect(i * cw + off + g, r * rh + g, cw - 2 * g, 4); x.fillStyle = 'rgba(0,0,0,.20)'; x.fillRect(i * cw + off + g, (r + 1) * rh - g - 5, cw - 2 * g, 5);
  }
  for (let i = 0; i < 2600; i++) { const a = rnd(); x.fillStyle = a > .5 ? `rgba(255,245,230,${.02 + rnd() * .05})` : `rgba(0,0,0,${.03 + rnd() * .10})`; const s = 1 + rnd() * 4; x.fillRect(rnd() * (S - s), rnd() * (S - s), s, s); }
  const t = new THREE.CanvasTexture(c); t.wrapS = t.wrapT = THREE.RepeatWrapping; t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 4; return t;
}

export class Stage {
  constructor(renderer, canvas) {
    const s = this.scene = new THREE.Scene(); s.background = new THREE.Color(DARK); s.fog = new THREE.Fog(DARK, 20, 60); this.time = 0; this.flames = []; this.torches = [[], [], []];
    const env = new THREE.Scene(), dome = new THREE.Mesh(new THREE.SphereGeometry(10, 16, 8), new THREE.MeshBasicMaterial({ color: 0x141722, side: THREE.BackSide })); env.add(dome);
    for (const [x, y, z, w, col, k] of [[-6, 4, 3, 3, 0xff9a4a, 9], [6, 5, -2, 4, 0x6f8fd8, 2.2], [0, 8, 0, 5, 0xb9b0c8, .9]]) { const m = new THREE.Mesh(new THREE.BoxGeometry(w, w, w), new THREE.MeshBasicMaterial({ color: new THREE.Color(col).multiplyScalar(k) })); m.position.set(x, y, z); env.add(m); }
    s.environment = makeEnvironment(renderer, env); s.environmentIntensity = .45;
    s.add(new THREE.HemisphereLight(0x8fa4dc, 0x3a2c26, 1.05));
    const key = this.key = new THREE.DirectionalLight(0xffcf9c, 2.7); key.castShadow = true; key.shadow.mapSize.set(2048, 2048); key.shadow.radius = 3; key.shadow.bias = -.0004; key.shadow.normalBias = .025; s.add(key, key.target);
    const rim = this.rim = new THREE.DirectionalLight(0x7d9cff, 1.15); rim.position.set(6, 5, -7); s.add(rim, rim.target);
    this.lamps = [0, 1].map(() => { const l = new THREE.PointLight(WARM, 20, 16, 1.8); s.add(l); return l; });
    this.spark = new THREE.PointLight(0xffffff, 0, 9, 1.8); s.add(this.spark);

    const floorTex = stoneTexture(canvas, 6, 4, false), wallTex = stoneTexture(canvas, 8, 4, true), tiled = (t, a, b) => { const c = t.clone(); c.repeat.set(a, b); c.needsUpdate = true; return c; };
    const mat = (t, color = 0xffffff) => new THREE.MeshStandardMaterial({ map: t, bumpMap: t, bumpScale: 1.5, roughness: .93, color });
    this.wood = new THREE.MeshStandardMaterial({ color: 0x3a2a20, roughness: .9 }); this.iron = new THREE.MeshStandardMaterial({ color: 0x3b3a42, roughness: .5, metalness: .6 });
    this.fire = [0xff7a1c, 0xffd98a].map((c, i) => new THREE.MeshBasicMaterial({ color: new THREE.Color(c).multiplyScalar(i ? 2.4 : 1.7), fog: false }));
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(90, 90).rotateX(-Math.PI / 2), mat(tiled(floorTex, 22, 22))); floor.receiveShadow = true;
    const wallMat = mat(tiled(wallTex, 12, 1.5), 0xb9b4c0), pillarMat = mat(tiled(wallTex, 1, 1.6), 0xc9c3cc);
    // sets: 0 hall, 1 single, 2 fight
    this.sets = [0, 1, 2].map(() => { const g = new THREE.Group(); g.visible = false; s.add(g); return g; }); this.floor = floor; s.add(floor);
    for (const n of [0, 2]) {
      const g = this.sets[n], tall = n ? 5 : 7, wide = 46, wall = new THREE.Mesh(new THREE.PlaneGeometry(wide, tall), wallMat); wall.position.y = tall / 2; wall.receiveShadow = true; g.add(wall);
      const geo = new THREE.BoxGeometry(1, tall, .9), foot = new THREE.BoxGeometry(1.35, .5, 1.25), count = 9, a = new THREE.InstancedMesh(geo, pillarMat, count), b = new THREE.InstancedMesh(foot, pillarMat, count), m = new THREE.Matrix4();
      for (let i = 0; i < count; i++) { const x = (i - 4) * 5; a.setMatrixAt(i, m.makeTranslation(x, tall / 2, .3)); b.setMatrixAt(i, m.makeTranslation(x, .25, .35)); }
      a.receiveShadow = b.receiveShadow = true; g.add(a, b);
      for (const x of [-12.5, -7.5, -2.5, 2.5, 7.5, 12.5]) { const t = this.torch(false); t.position.set(x, 2.1, .12); g.add(t); if (Math.abs(x) === 7.5 || (n === 2 && Math.abs(x) === 2.5)) this.torches[n].push(t); }
      if (n === 2) this.torches[2] = this.torches[2].filter(t => Math.abs(t.position.x) === 2.5);
    }
    const one = this.sets[1]; this.beltTex = tiled(floorTex, 1, 1); this.belt = new THREE.Mesh(new THREE.CircleGeometry(1, 56).rotateX(-Math.PI / 2), mat(this.beltTex, 0xfff4e6)); this.belt.position.y = .012; this.belt.receiveShadow = true;
    this.rim2 = new THREE.Mesh(new THREE.TorusGeometry(1, .035, 8, 72).rotateX(Math.PI / 2), this.iron); this.rim2.receiveShadow = true; one.add(this.belt, this.rim2);
    for (const k of [0, 1]) { const t = this.torch(true); one.add(t); this.torches[1].push(t); if (k) t.scale.setScalar(.8); }
  }
  torch(standing) {
    const g = new THREE.Group(), put = (geo, mat, x, y, z, rx = 0) => { const m = new THREE.Mesh(geo, mat); m.position.set(x, y, z); m.rotation.x = rx; g.add(m); return m; }; let y = .3, z = .22;
    if (standing) { y = 1.75; z = 0; put(new THREE.CylinderGeometry(.03, .045, 1.6, 8), this.iron, 0, .8, 0); put(new THREE.CylinderGeometry(.2, .26, .06, 10), this.iron, 0, .03, 0); put(new THREE.CylinderGeometry(.17, .08, .16, 10), this.iron, 0, 1.62, 0); }
    else { put(new THREE.CylinderGeometry(.045, .03, .55, 7), this.wood, 0, 0, .13, .38); put(new THREE.CylinderGeometry(.09, .06, .12, 8), this.iron, 0, .24, .2, .38); }
    const f = new THREE.Group(); f.position.set(0, y, z); g.add(f); const shape = [[0, 0], [.09, .05], [.115, .13], [.08, .25], [.03, .38], [0, .46]].map(p => new THREE.Vector2(...p));
    const outer = new THREE.Mesh(new THREE.LatheGeometry(shape, 9), this.fire[0]), inner = new THREE.Mesh(outer.geometry, this.fire[1]); inner.scale.set(.55, .62, .55); inner.position.set(0, .01, .055); f.add(outer, inner); f.phase = this.flames.length * 1.7; this.flames.push(f); g.flame = f; return g;
  }
  /** n: which set. o.size: radius of the lit area; o.back: z of the wall; o.radius: of the stone in the single view. */
  use(n, { size = 6, back = -6, radius = 2, centre = new THREE.Vector3() } = {}) {
    this.n = n; this.sets.forEach((g, i) => { g.visible = i === n; }); if (n !== 1) this.sets[n].position.z = back;
    else {
      this.belt.scale.set(radius, 1, radius); this.rim2.scale.set(radius, 1, radius); this.beltTex.repeat.set(radius / 1.5, radius / 1.5); this.beltSpan = 2 * radius; const [a, b] = this.torches[1]; a.position.set(-radius * .95 - .25, 0, -radius * .55); b.position.set(radius * .95 + .25, 0, -radius * .75);
    }
    const c = this.key.shadow.camera; c.left = c.bottom = -size; c.right = c.top = size; c.near = .5; c.far = size * 4 + 12; c.updateProjectionMatrix();
    const dir = n === 1 ? new THREE.Vector3(-.62, .95, .72) : new THREE.Vector3(-.5, 1.15, .75); this.key.target.position.copy(centre); this.key.position.copy(centre).addScaledVector(dir.normalize(), size * 1.6 + 5); this.key.target.updateMatrixWorld();
    this.key.shadow.radius = n === 1 ? 4 : 2.5; this.scene.updateMatrixWorld(true);
    this.lamps.forEach((l, i) => { this.torches[n][i].flame.getWorldPosition(l.position); l.position.y += .3; l.position.z += n === 1 ? .1 : .5; l.distance = n === 1 ? 14 : 18; });
  }
  fogFor(distance) { this.scene.fog.near = distance * 1.15 + 3; this.scene.fog.far = distance * 2.3 + 20; }
  /** Moves the round stone under a creature that walks towards +Z. */
  roll(metres) { this.beltTex.offset.y = (this.beltTex.offset.y - metres * this.beltTex.repeat.y / (this.beltSpan || 2)) % 1; }
  update(dt) {
    this.time += dt; const t = this.time;
    for (const f of this.flames) { const p = t * 7 + f.phase; f.scale.set(1 + .07 * Math.sin(p * 1.3), 1 + .16 * Math.sin(p) + .07 * Math.sin(p * 2.7), 1 + .07 * Math.cos(p * 1.1)); f.rotation.z = .07 * Math.sin(p * .7); }
    this.lamps.forEach((l, i) => { l.intensity = (this.n === 1 ? 17 : 34) * (1 + .07 * Math.sin(t * 9 + i * 4) + .05 * Math.sin(t * 23 + i)); });
  }
}

const barMat = color => new THREE.SpriteMaterial({ color, depthTest: false, depthWrite: false, toneMapped: false, fog: false, transparent: true });
/** Life bar above a fighter. */
export function makeBar(side) {
  const group = new THREE.Group(), back = new THREE.Sprite(barMat(0x120d12)), fill = new THREE.Sprite(barMat(side ? 0x6fb4ff : 0xff7a4d)); group.add(back, fill); back.renderOrder = 7; fill.renderOrder = 8; const W = .95;
  back.scale.set(W + .07, .15, 1);
  return { group, set(a, k, shield) { k = Math.max(.001, Math.min(1, k)); group.position.set(a.pos.x + a.shift.x, a.def.top + a.shift.y + .22, a.pos.z + a.shift.z); fill.scale.set(W * k, .085, 1); fill.center.set(.5 / k, .5); back.material.color.setHex(shield ? 0x9fd8ff : 0x120d12); }, dispose() { group.removeFromParent(); back.material.dispose(); fill.material.dispose(); } };
}
