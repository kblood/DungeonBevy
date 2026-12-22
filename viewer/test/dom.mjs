// A very small stand-in for the browser's page, enough to run main.js in Node.
export class El {
  constructor(tag) { this.tagName = tag.toUpperCase(); this.kids = []; this.attr = {}; this.on = {}; this.style = {}; this.hidden = false; this._t = ''; this.scrollTop = 0; this.clientHeight = 700; this.clientWidth = 900; this.ownerDocument = globalThis.document;
    this.dataset = new Proxy({}, { get: (_, k) => this.attr['data-' + String(k)], set: (_, k, v) => { this.attr['data-' + k] = String(v); return true; } });
    this.classList = { toggle: () => {} }; }
  get textContent() { return this._t + this.kids.map(k => (typeof k === 'string' ? k : k.textContent)).join(''); } set textContent(v) { this._t = String(v); this.kids = []; }
  setAttribute(k, v) { this.attr[k] = String(v); if (k === 'value') this.value = String(v); } getAttribute(k) { return this.attr[k]; }
  append(...k) { for (const x of k) { if (x instanceof El) x.parent = this; else if (typeof x !== 'string') throw new Error('append of ' + typeof x); this.kids.push(x); } }
  replaceChildren(...k) { this.kids = []; this._t = ''; this.append(...k); }
  remove() { if (this.parent) this.parent.kids = this.parent.kids.filter(k => k !== this); }
  addEventListener(t, f) { (this.on[t] ||= []).push(f); } removeEventListener(t, f) { this.on[t] = (this.on[t] || []).filter(x => x !== f); }
  fire(type, e = {}) { for (const f of this.on[type] || []) f({ type, target: this, preventDefault() {}, pointerId: 1, pointerType: 'mouse', button: 0, buttons: 0, ...e }); }
  getBoundingClientRect() { return { left: 0, top: 0, width: globalThis.stageSize[0], height: globalThis.stageSize[1] }; } getRootNode() { return globalThis.document; } setPointerCapture() {} releasePointerCapture() {}
  getContext() { const c = this; return new Proxy({}, { get: (t, k) => (k === 'canvas' ? c : k in t ? t[k] : k === 'measureText' ? s => ({ width: s.length * 20 }) : () => ({ addColorStop() {} })), set: (t, k, v) => { t[k] = v; return true; } }); }
  *all() { for (const k of this.kids) if (k instanceof El) { yield k; yield* k.all(); } }
  querySelectorAll(q) { const m = /^(\w*)\[([\w-]+)\]$/.exec(q); if (!m) throw new Error('selector ' + q); return [...this.all()].filter(e => (!m[1] || e.tagName === m[1].toUpperCase()) && m[2] in e.attr); }
}
