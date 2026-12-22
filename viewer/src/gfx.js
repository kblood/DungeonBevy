// The renderer sits alone here, so that the test can put a dummy in its place.
import * as THREE from 'three';
export const makeRenderer = canvas => new THREE.WebGLRenderer({ canvas, antialias: true, alpha: false, powerPreference: 'high-performance' });
export const makeEnvironment = (renderer, scene) => { const p = new THREE.PMREMGenerator(renderer), t = p.fromScene(scene, .06).texture; p.dispose(); return t; };
