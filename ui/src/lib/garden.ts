// Le dessin des abords (`outdoors.ts`) en Three.js. Sols, feuillages et ciel sont dessinés ici, sans image à charger ; seul
// le mobilier vient de Blender (`tools/models3d`). Un feuillage est fait de petites touffes de feuilles, tournées en tous
// sens autour d'un cœur sombre : la lumière y glisse comme sur une masse, le contour reste celui des feuilles.
import { BackSide, BoxGeometry, BufferGeometry, CanvasTexture, CircleGeometry, CylinderGeometry, DataTexture, Float32BufferAttribute, Group, IcosahedronGeometry, LinearFilter, LinearMipmapLinearFilter, Mesh, MeshBasicMaterial, RepeatWrapping, SphereGeometry, SRGBColorSpace, type MeshLambertMaterial, type Texture } from 'three';
import { cut, type XY } from './house';
import { HEDGE, YARD, type Decor, type Outdoors } from './outdoors';

const M = 0.01;
/** La hauteur de chaque couche (cm) : pelouse, bordures, gravier, terre, dalles ; le sol du logement est au-dessus. */
const LAWN = -3, EDGE = -2.6, GRAVEL = -2.2, SOIL = -1.8, PAVING = -1.4;
export type Look = 'grass' | 'lawn' | 'gravel' | 'paving' | 'edge' | 'soil' | 'leaves' | 'blooms' | 'inner' | 'trunk' | 'birch' | 'wood' | 'dark' | 'metal' | 'paint' | 'body';
type Vertex = [x: number, y: number, z: number, u: number, v: number, alpha: number];
type Three = [number, number, number];

/** Un tirage toujours pareil : le même jardin à chaque ouverture. */
function dice(seed: number) { return () => (seed = (seed * 16807) % 2147483647) / 2147483647; }
/** Chaque image ne se dessine qu'une fois (l'herbe seule prend plus de 100 ms) : la vue suivante la reprend. */
const sheets = new Map<string, HTMLCanvasElement>();
function sheet(name: string, size: number, draw: (g: CanvasRenderingContext2D, any: () => number) => void): HTMLCanvasElement {
  const known = sheets.get(name);
  if (known) return known;
  const c = document.createElement('canvas'), g = c.getContext('2d', { willReadFrequently: true });
  c.width = c.height = size;
  if (g) draw(g, dice(11));
  sheets.set(name, c);
  return c;
}
function tiled(name: string, size: number, draw: (g: CanvasRenderingContext2D, any: () => number) => void): CanvasTexture {
  const map = new CanvasTexture(sheet(name, size, draw));
  map.wrapS = map.wrapT = RepeatWrapping; map.colorSpace = SRGBColorSpace; map.anisotropy = 8;
  return map;
}
/** Dessine aussi ce qui dépasse d'un bord sur le bord opposé : l'image se répète sans raccord. */
function wrapped(size: number, x: number, y: number, r: number, draw: (x: number, y: number) => void) {
  for (const dx of [0, x < r ? size : x > size - r ? -size : 0]) for (const dy of [0, y < r ? size : y > size - r ? -size : 0]) draw(x + dx, y + dy);
}
const rgb = (r: number, g: number, b: number, k: number, a = 1) => `rgba(${Math.min(255, r * k) | 0}, ${Math.min(255, g * k) | 0}, ${Math.min(255, b * k) | 0}, ${a})`;

/** De l'herbe tondue : des brins fins, et des bandes à peine plus claires. Une image couvre 2,40 m. */
const grassMap = () => tiled('grass', 1024, (g, any) => {
  g.fillStyle = '#b3c69a'; g.fillRect(0, 0, 1024, 1024);
  g.lineCap = 'round';
  for (let i = 0; i < 26000; i++) {
    const x = any() * 1024, y = any() * 1024, a = any() * 6.3, l = 5 + any() * 9, k = 0.86 + any() * 0.3;
    g.strokeStyle = rgb(178, 199, 150, k, 0.55); g.lineWidth = 1 + any() * 1.4;
    wrapped(1024, x, y, 16, (u, v) => { g.beginPath(); g.moveTo(u, v); g.lineTo(u + Math.cos(a) * l, v + Math.sin(a) * l); g.stroke(); });
  }
  g.fillStyle = 'rgba(236, 244, 214, .13)'; g.fillRect(0, 0, 512, 1024);
});
const gravelMap = () => tiled('gravel', 512, (g, any) => {
  g.fillStyle = '#bdb7aa'; g.fillRect(0, 0, 512, 512);
  for (let i = 0; i < 5200; i++) {
    const x = any() * 512, y = any() * 512, r = 3 + any() * 4.5, a = any() * 3, k = 0.86 + any() * 0.2;
    wrapped(512, x, y, 9, (u, v) => { g.fillStyle = 'rgba(90, 84, 74, .28)'; g.beginPath(); g.ellipse(u + 1, v + 1.4, r, r * 0.72, a, 0, 7); g.fill(); g.fillStyle = rgb(226, 221, 210, k); g.beginPath(); g.ellipse(u, v, r, r * 0.72, a, 0, 7); g.fill(); });
  }
});
/** De grandes dalles de 60 cm, posées en quinconce ; chacune a sa nuance. L'image couvre 1,20 m. */
const slabMap = () => tiled('slab', 512, (g, any) => {
  for (const [x, y, w] of [[0, 0, 256], [256, 0, 256], [-128, 256, 256], [128, 256, 256], [384, 256, 256]]) { g.fillStyle = rgb(206, 202, 194, x === 384 || x === -128 ? 1.015 : 0.97 + any() * 0.06); g.fillRect(x, y, w, 256); }
  const px = g.getImageData(0, 0, 512, 512);
  for (let k = 0; k < px.data.length; k += 4) { const grain = (any() - 0.5) * 11; for (let j = 0; j < 3; j++) px.data[k + j] += grain; }
  g.putImageData(px, 0, 0);
  g.fillStyle = 'rgba(112, 106, 95, .62)';
  for (const y of [0, 256]) g.fillRect(0, y, 512, 4);
  for (const x of [0, 256]) g.fillRect(x, 0, 4, 256);
  for (const x of [128, 384]) g.fillRect(x, 256, 4, 256);
});
const soilMap = () => tiled('soil', 256, (g, any) => {
  g.fillStyle = '#85786a'; g.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 1500; i++) { const x = any() * 256, y = any() * 256, r = 1.5 + any() * 4, a = any() * 3; g.fillStyle = rgb(136, 122, 106, 0.7 + any() * 0.55); wrapped(256, x, y, 7, (u, v) => { g.beginPath(); g.ellipse(u, v, r, r * 0.45, a, 0, 7); g.fill(); }); }
});
/** Une image à trous. Sous les trous, la couleur moyenne : sans elle, un bord noir apparaît en s'éloignant. */
function cutout(c: HTMLCanvasElement, r: number, g: number, b: number): DataTexture {
  const n = c.width, data = new Uint8Array(c.getContext('2d')?.getImageData(0, 0, n, n).data ?? new Uint8Array(n * n * 4));
  for (let k = 0; k < data.length; k += 4) if (data[k + 3] < 8) { data[k] = r; data[k + 1] = g; data[k + 2] = b; }
  const map = new DataTexture(data, n, n);
  map.colorSpace = SRGBColorSpace; map.generateMipmaps = true; map.minFilter = LinearMipmapLinearFilter; map.magFilter = LinearFilter; map.anisotropy = 4; map.needsUpdate = true;
  return map;
}
function leaf(g: CanvasRenderingContext2D, x: number, y: number, a: number, l: number, k: number) {
  g.save(); g.translate(x, y); g.rotate(a);
  g.fillStyle = rgb(160, 186, 126, k);
  g.beginPath(); g.moveTo(-l, 0); g.quadraticCurveTo(0, -l * 0.62, l, 0); g.quadraticCurveTo(0, l * 0.62, -l, 0); g.fill();
  g.strokeStyle = rgb(196, 214, 164, k, 0.5); g.lineWidth = 1.2; g.beginPath(); g.moveTo(-l, 0); g.lineTo(l * 0.8, 0); g.stroke();
  g.restore();
}
const leafMap = () => cutout(sheet('leaf', 256, (g, any) => {
  for (let i = 0; i < 64; i++) { const a = any() * 6.3, far = Math.sqrt(any()) * 104; leaf(g, 128 + Math.cos(a) * far, 128 + Math.sin(a) * far, a + (any() - 0.5) * 2, 15 + any() * 9, 0.84 + (i / 64) * 0.22 + any() * 0.06); }
}), 142, 168, 112);
/** Des fleurs à cinq pétales, blanches : chaque touffe leur donne sa couleur. */
const bloomMap = () => cutout(sheet('bloom', 128, (g, any) => {
  for (let i = 0; i < 9; i++) {
    const a = i * 2.4, far = Math.sqrt((i + 0.3) / 9) * 46, x = 64 + Math.cos(a) * far, y = 64 + Math.sin(a) * far, r = 6 + any() * 3;
    for (let p = 0; p < 5; p++) { const t = p * 1.257 + i; g.fillStyle = rgb(255, 255, 255, 0.88 + any() * 0.12); g.beginPath(); g.arc(x + Math.cos(t) * r * 0.85, y + Math.sin(t) * r * 0.85, r * 0.68, 0, 7); g.fill(); }
    g.fillStyle = '#f0dc9a'; g.beginPath(); g.arc(x, y, r * 0.42, 0, 7); g.fill();
  }
}), 250, 248, 244);
/** Dessine d'avance les images du jardin, une par une, en rendant la main entre deux. */
export async function warm() {
  for (const map of [grassMap, gravelMap, slabMap, soilMap, leafMap, bloomMap]) { await new Promise((done) => setTimeout(done)); map(); }
}

export function looks(paint: (color: string, extra?: object) => MeshLambertMaterial): Record<Look, MeshLambertMaterial> {
  const grass = grassMap();
  // `faded` : une matière dont chaque coin dit combien elle se voit ; elle se perd dans ce qui l'entoure.
  const faded = { transparent: true, vertexColors: true, depthWrite: false }, leafy = { vertexColors: true, alphaTest: 0.42 };
  return {
    grass: paint('#ffffff', { map: grass, ...faded }), lawn: paint('#ffffff', { map: grass, ...faded }), gravel: paint('#ffffff', { map: gravelMap() }), paving: paint('#ffffff', { map: slabMap(), ...faded }), edge: paint('#a39d92'), soil: paint('#ffffff', { map: soilMap() }),
    leaves: paint('#ffffff', { map: leafMap(), ...leafy }), blooms: paint('#ffffff', { map: bloomMap(), ...leafy }), inner: paint('#7f9b68'), trunk: paint('#8a7460'), birch: paint('#d9d4c8'),
    wood: paint('#b08a62'), dark: paint('#33383d'), metal: paint('#9aa1a9'), paint: paint('#50606b'), body: paint('#c9c5bc'),
  };
}

function surface(list: Vertex[], material: MeshLambertMaterial, order: number): Mesh {
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(list.flatMap(([x, y, z]) => [x * M, y * M, z * M]), 3));
  g.setAttribute('normal', new Float32BufferAttribute(list.flatMap(() => [0, 1, 0]), 3));
  g.setAttribute('uv', new Float32BufferAttribute(list.flatMap((p) => [p[3], p[4]]), 2));
  g.setAttribute('color', new Float32BufferAttribute(list.flatMap((p) => [1, 1, 1, p[5]]), 4));
  const mesh = new Mesh(g, material);
  mesh.receiveShadow = true;
  mesh.renderOrder = order;
  return mesh;
}
/** Deux triangles vus d'en haut, quel que soit le sens des coins. */
function quad(p: Vertex[]): Vertex[] {
  const [a, b, c, d] = p, up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) > 0;
  return up ? [a, b, c, a, c, d] : [a, c, b, a, d, c];
}
/** Le même contour, agrandi de `by` cm : la bordure qui dépasse dessous. */
function wider(poly: XY[], by: number): XY[] {
  const cx = poly.reduce((t, p) => t + p[0], 0) / poly.length, cy = poly.reduce((t, p) => t + p[1], 0) / poly.length;
  const [a, b, , d] = poly, unit = (p: XY, q: XY): XY => { const l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1; return [(q[0] - p[0]) / l, (q[1] - p[1]) / l]; }, u = unit(a, b), v = unit(a, d);
  return poly.map(([x, y]): XY => { const s = Math.sign((x - cx) * u[0] + (y - cy) * u[1]) * by, t = Math.sign((x - cx) * v[0] + (y - cy) * v[1]) * by; return [x + u[0] * s + v[0] * t, y + u[1] * s + v[1] * t]; });
}

/** Des touffes de feuilles, toutes dans un seul maillage. */
class Tufts {
  p: number[] = []; n: number[] = []; uv: number[] = []; c: number[] = [];
  /** Une touffe au point `at`, tournée vers `out`, éclairée comme la masse qui la porte ; `color` la teinte. */
  add(at: Three, out: Three, size: number, color: Three, any: () => number) {
    const lean = (v: number) => v + (any() - 0.5) * 1.5, f = unit([lean(out[0]), lean(out[1]), lean(out[2])]);
    const side = unit(Math.abs(f[1]) > 0.9 ? [f[1], -f[0], 0] : [f[2], 0, -f[0]]), top: Three = [f[1] * side[2] - f[2] * side[1], f[2] * side[0] - f[0] * side[2], f[0] * side[1] - f[1] * side[0]];
    const a = any() * 6.3, cos = (Math.cos(a) * size) / 2, sin = (Math.sin(a) * size) / 2, k = unit([out[0], out[1] + 0.35, out[2]]);
    const corner = (u: number, v: number) => { const s = u * cos - v * sin, t = u * sin + v * cos; return [0, 1, 2].map((i) => at[i] + side[i] * s + top[i] * t); };
    const q = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)], w = [[0, 0], [1, 0], [1, 1], [0, 1]];
    // Les deux faces sont dessinées avec la même lumière : une matière à double face assombrirait l'envers.
    for (const i of [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]) { this.p.push(...q[i]); this.n.push(...k); this.uv.push(...w[i]); this.c.push(...color); }
  }
  geometry(): BufferGeometry {
    const g = new BufferGeometry();
    g.setAttribute('position', new Float32BufferAttribute(this.p, 3)); g.setAttribute('normal', new Float32BufferAttribute(this.n, 3));
    g.setAttribute('uv', new Float32BufferAttribute(this.uv, 2)); g.setAttribute('color', new Float32BufferAttribute(this.c, 3));
    return g;
  }
}
function unit(v: Three): Three { const l = Math.hypot(...v) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }

/** Une plante d'un mètre : ses masses de feuillage (centre, rayon), son tronc, ses teintes. */
interface Species { lobes: [number, number, number, number][]; tufts: number; size: number; tint: Three; trunk?: 'trunk' | 'birch'; stems?: [Three, Three, number][]; /** Une part de fleurs, et leurs couleurs. */ blooms?: { share: number; colors: Three[] } }
const TREES: Species[] = [
  // Un feuillu rond et large.
  { lobes: [[0, 0.68, 0, 0.25], [0.18, 0.6, 0.05, 0.18], [-0.17, 0.6, 0.08, 0.18], [0.02, 0.58, -0.19, 0.17], [-0.04, 0.57, 0.19, 0.16], [0.09, 0.82, -0.04, 0.16]], tufts: 420, size: 0.115, tint: [0.92, 1, 0.84], trunk: 'trunk', stems: [[[0, 0, 0], [0.01, 0.42, 0], 0.03], [[0, 0.34, 0], [0.15, 0.56, 0.04], 0.015], [[0, 0.36, 0], [-0.14, 0.57, 0.06], 0.015], [[0, 0.36, 0], [0.02, 0.58, -0.15], 0.014]] },
  // Un bouleau : élancé, clair, au tronc pâle.
  { lobes: [[0, 0.5, 0, 0.13], [0.05, 0.62, 0.03, 0.14], [-0.05, 0.7, -0.03, 0.14], [0.02, 0.82, 0.01, 0.11], [0, 0.92, 0, 0.07], [-0.07, 0.47, 0.06, 0.1], [0.08, 0.45, -0.06, 0.1]], tufts: 300, size: 0.095, tint: [1.08, 1.06, 0.78], trunk: 'birch', stems: [[[0, 0, 0], [0.01, 0.7, 0], 0.018], [[0, 0.38, 0], [0.09, 0.52, -0.05], 0.008], [[0, 0.4, 0], [-0.08, 0.54, 0.05], 0.008]] },
  // Un arbre à fleurs, bas et étalé.
  { lobes: [[0.05, 0.7, 0, 0.21], [0.22, 0.62, 0.06, 0.16], [-0.2, 0.64, 0.05, 0.18], [0, 0.62, -0.2, 0.17], [0.02, 0.63, 0.21, 0.16], [-0.08, 0.8, -0.03, 0.14]], tufts: 400, size: 0.1, tint: [0.98, 0.98, 0.9], trunk: 'trunk', stems: [[[0, 0, 0], [0.02, 0.36, 0], 0.026], [[0.01, 0.32, 0], [0.19, 0.58, 0.05], 0.014], [[0.01, 0.32, 0], [-0.17, 0.6, 0.04], 0.014], [[0.01, 0.33, 0], [0, 0.6, -0.17], 0.013]], blooms: { share: 0.5, colors: [[0.98, 0.84, 0.86], [1, 0.92, 0.92], [0.95, 0.76, 0.8]] } },
];
const BUSHES: Species[] = [
  { lobes: [[0, 0.46, 0, 0.42], [0.25, 0.36, 0.1, 0.3], [-0.24, 0.38, -0.06, 0.31]], tufts: 110, size: 0.3, tint: [0.86, 0.98, 0.84] },
  { lobes: [[0, 0.44, 0, 0.44], [0.2, 0.34, -0.2, 0.3], [-0.2, 0.34, 0.2, 0.3]], tufts: 110, size: 0.28, tint: [0.92, 0.98, 0.88], blooms: { share: 0.34, colors: [[0.8, 0.8, 0.95], [0.9, 0.86, 0.98], [0.98, 0.95, 0.98]] } },
  { lobes: [[0, 0.5, 0, 0.4], [0.16, 0.34, 0.2, 0.3], [-0.2, 0.32, -0.14, 0.3]], tufts: 110, size: 0.28, tint: [1.06, 1.06, 0.8] },
];

/** Du sombre dedans et dessous, du clair au sommet : c'est ce qui donne du volume à un feuillage. */
function shape(s: Species, seed: number, share: number): { leaves: BufferGeometry; blooms?: BufferGeometry; core: BufferGeometry[]; stems: BufferGeometry[] } {
  const any = dice(seed), leaves = new Tufts(), blooms = new Tufts(), low = Math.min(...s.lobes.map((l) => l[1] - l[3])), high = Math.max(...s.lobes.map((l) => l[1] + l[3])), all = s.lobes.reduce((t, l) => t + l[3] ** 2, 0);
  for (let i = 0, many = s.tufts * share; i < many; i++) {
    let pick = any() * all, k = 0;
    while ((pick -= s.lobes[k][3] ** 2) > 0 && k < s.lobes.length - 1) k++;
    const [x, y, z, r] = s.lobes[k], up = any() * 2 - 1, a = any() * 6.3, flat = Math.sqrt(1 - up * up), out: Three = [Math.cos(a) * flat, up, Math.sin(a) * flat], far = r * (0.8 + any() * 0.26);
    const at: Three = [x + out[0] * far, Math.max(0.04, y + out[1] * far), z + out[2] * far];
    if (s.lobes.some(([lx, ly, lz, lr], j) => j !== k && Math.hypot(at[0] - lx, at[1] - ly, at[2] - lz) < lr * 0.8)) continue;
    const light = (0.74 + 0.3 * ((at[1] - low) / (high - low))) * (0.9 + any() * 0.2), flower = s.blooms && up > -0.3 && any() < s.blooms.share;
    leaves.add(at, out, (s.size * (0.85 + any() * 0.4)) / Math.sqrt(share), [s.tint[0] * light, s.tint[1] * light, s.tint[2] * light], any);
    if (flower) { const c = s.blooms!.colors[Math.floor(any() * s.blooms!.colors.length)], g = 0.8 + 0.2 * light; blooms.add([at[0] + out[0] * s.size * 0.25, at[1] + out[1] * s.size * 0.25, at[2] + out[2] * s.size * 0.25], out, s.size * 0.85, [c[0] * g, c[1] * g, c[2] * g], any); }
  }
  const core = s.lobes.map(([x, y, z, r]) => new IcosahedronGeometry(r * 0.8, 2).translate(x, y, z));
  const stems = (s.stems ?? []).map(([a, b, r]) => {
    const v: Three = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], long = Math.hypot(...v), g = new CylinderGeometry(r * 0.62, r, long, 8, 1, true).translate(0, long / 2, 0);
    return g.rotateX(Math.acos(v[1] / long)).rotateY(Math.atan2(v[0], v[2])).translate(...a);
  });
  return { leaves: leaves.geometry(), ...(blooms.p.length && { blooms: blooms.geometry() }), core, stems };
}

export interface Garden { soil: Group; /** Ce qui se dresse : `userData.height` en mètres ; `userData.tall` : assez haut pour cacher la maison. */ plants: Group; /** Le ciel et l'horizon, pendant la visite. */ sky: Group }
/** `model` donne les formes d'un meuble de Blender, par matière ; `share` : la part des feuilles à dessiner, moindre sans carte graphique. */
export function garden(o: Outdoors, look: Record<Look, MeshLambertMaterial>, inHouse: boolean, wells: XY[][], model: (name: Decor['model']) => [string, BufferGeometry][], share = 1): Garden {
  const soil = new Group(), plants = new Group(), sky = new Group(), { x0, y0, x1, y1 } = o.box, any = dice(29);
  // Vu d'en haut, la pelouse se perd dans la page ; pendant la visite, dans la brume de l'horizon.
  const lawn: Vertex[] = [], at = (x: number, z: number, alpha: number): Vertex => [x, LAWN, z, x / 240, z / 240, alpha];
  const middle = inHouse ? 1500 : 0;
  // `wells` : les trous du sol ; l'herbe passerait au travers.
  for (const [a, b, c, d] of cut([[x0 - middle, y0 - middle, x1 + middle, y1 + middle]], wells)) lawn.push(...quad([at(a, b, 1), at(c, b, 1), at(c, d, 1), at(a, d, 1)]));
  {
    const ring = (out: number, r: number, alpha: number) => [[x1 + out - r, y1 + out - r, 0], [x0 - out + r, y1 + out - r, 1], [x0 - out + r, y0 - out + r, 2], [x1 + out - r, y0 - out + r, 3]].flatMap(([cx, cy, q]) => Array.from({ length: 9 }, (_, i) => { const a = (q + i / 8) * (Math.PI / 2); return at(cx + r * Math.cos(a), cy + r * Math.sin(a), alpha); }));
    const [near, mid, far] = inHouse ? [ring(2500, 1000, 1), ring(5000, 4000, 0.5), ring(9000, 8000, 0)] : [ring(YARD, 250, 1), ring(YARD + 130, 380, 0.45), ring(YARD + 300, 550, 0)];
    const corners = [at(x1 + middle, y1 + middle, 1), at(x0 - middle, y1 + middle, 1), at(x0 - middle, y0 - middle, 1), at(x1 + middle, y0 - middle, 1)], n = near.length;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n, from = corners[Math.floor(i / 9)], to = corners[Math.floor(j / 9)];
      lawn.push(...(from === to ? [from, near[j], near[i]] : quad([from, to, near[j], near[i]])), ...quad([near[i], near[j], mid[j], mid[i]]), ...quad([mid[i], mid[j], far[j], far[i]]));
    }
  }
  soil.add(surface(lawn, inHouse ? look.grass : look.lawn, 1));
  const flat = (polys: XY[][], y: number, scale: number, material: MeshLambertMaterial) => { if (polys.length) soil.add(surface(polys.flatMap((p) => quad(p.map(([x, z]): Vertex => [x, y, z, x / scale, z / scale, 1]))), material, 0)); };
  flat([...o.gravel, ...o.paving.filter((p) => !p.fade).map((p) => p.poly)].map((p) => wider(p, 5)), EDGE, 100, look.edge);
  flat(o.gravel, GRAVEL, 110, look.gravel);
  flat(o.beds, SOIL, 80, look.soil);
  const slabs = o.paving.flatMap(({ poly: [a, b, c, d], fade }) => {
    const wide = Math.hypot(b[0] - a[0], b[1] - a[1]), long = Math.hypot(d[0] - a[0], d[1] - a[1]), end = Math.max(0.3, 1 - 220 / long);
    const line = (k: number, alpha: number): [Vertex, Vertex] => [[a[0] + (d[0] - a[0]) * k, PAVING, a[1] + (d[1] - a[1]) * k, 0, (long * k) / 120, alpha], [b[0] + (c[0] - b[0]) * k, PAVING, b[1] + (c[1] - b[1]) * k, wide / 120, (long * k) / 120, alpha]];
    const between = ([p, q]: [Vertex, Vertex], [r, s]: [Vertex, Vertex]) => quad([p, q, s, r]);
    return fade ? [...between(line(0, 1), line(end, 1)), ...between(line(end, 1), line(1, 0))] : between(line(0, 1), line(1, 1));
  });
  if (slabs.length) soil.add(surface(slabs, look.paving, 2));

  const add = (x: number, z: number, height: number, meshes: Mesh[], turn = 0, tall = false, base = LAWN) => {
    const g = new Group();
    g.position.set(x * M, base * M, z * M); g.rotation.y = turn; g.userData = { height: height * M, tall };
    for (const m of meshes) { m.castShadow = m.receiveShadow = true; g.add(m); }
    plants.add(g);
  };
  // Les plantes d'une même espèce ont la même forme : seules la taille et l'orientation changent.
  const known = new Map<string, ReturnType<typeof shape>>();
  const grow = (kind: 'tree' | 'bush', which: number, height: number): Mesh[] => {
    const list = kind === 'tree' ? TREES : BUSHES, i = which % list.length, key = kind + i, s = list[i], g = known.get(key) ?? known.set(key, shape(s, 101 + i * 7, share)).get(key)!;
    const out = [new Mesh(g.leaves, look.leaves), ...g.core.map((c) => new Mesh(c, look.inner)), ...g.stems.map((c) => new Mesh(c, look[s.trunk ?? 'trunk'])), ...(g.blooms ? [new Mesh(g.blooms, look.blooms)] : [])];
    for (const m of out) m.scale.setScalar(height * M);
    return out;
  };
  // Un rond de terre au pied de chaque arbre ; il s'efface avec lui.
  const ring = new CircleGeometry(44 * M, 24).rotateX(-Math.PI / 2).translate(0, (SOIL - LAWN) * M, 0);
  for (const p of o.plants) add(p.x, p.y, p.height, [...grow(p.kind, p.look, p.height), ...(p.kind === 'tree' ? [new Mesh(ring, look.soil)] : [])], p.turn, p.kind === 'tree');
  for (const d of o.decor) {
    const meshes = model(d.model).map(([skin, g]) => new Mesh(g, look[skin as Look] ?? look.body));
    add(d.x, d.y, d.model === 'mailbox' ? 130 : 90, meshes, d.turn, false, d.model === 'mailbox' ? LAWN : PAVING);
    if (d.model === 'planter') add(d.x, d.y, 80, grow('bush', d.x + d.y > x0 + y0 + (x1 - x0 + y1 - y0) / 2 ? 1 : 2, 52), 1, false, 38);
  }

  // Les massifs : des touffes basses et leurs fleurs, d'une couleur par groupe.
  if (o.beds.length) {
    const green = new Tufts(), bloom = new Tufts(), colors: Three[] = [[0.84, 0.8, 0.96], [0.99, 0.97, 0.93], [0.97, 0.8, 0.82], [0.99, 0.9, 0.66]];
    o.beds.forEach(([a, b, , d], which) => {
      const long = Math.hypot(b[0] - a[0], b[1] - a[1]), deep = Math.hypot(d[0] - a[0], d[1] - a[1]), n = Math.round(long / 24);
      for (let i = 0; i < n; i++) for (let row = 0; row < 2; row++) {
        const u = (i + 0.5 + (any() - 0.5) * 0.4 + row * 0.2) / (n + 0.2), v = (14 + row * 26 + (any() - 0.5) * 6) / deep, tall = (row ? 17 : 27) + any() * 7;
        const x = a[0] + (b[0] - a[0]) * u + (d[0] - a[0]) * v, z = a[1] + (b[1] - a[1]) * u + (d[1] - a[1]) * v, color = colors[(Math.floor(i / 3) + row + which) % colors.length];
        for (let k = 0; k < 7; k++) { const t = any() * 6.3, out: Three = [Math.cos(t) * 0.8, 0.5, Math.sin(t) * 0.8], l = 0.66 + any() * 0.3; green.add([(x + out[0] * 8) * M, (SOIL + 5 + any() * tall * 0.6) * M, (z + out[2] * 8) * M], out, 0.2, [l * 0.95, l, l * 0.88], any); }
        for (let k = 0; k < 4; k++) { const t = k * 1.6 + any(), l = 0.9 + any() * 0.12; bloom.add([(x + Math.cos(t) * 7) * M, (SOIL + tall - any() * 5) * M, (z + Math.sin(t) * 7) * M], [Math.cos(t) * 0.5, 0.9, Math.sin(t) * 0.5], 0.15, [color[0] * l, color[1] * l, color[2] * l], any); }
      }
    });
    add(0, 0, 35, [new Mesh(green.geometry(), look.leaves), new Mesh(bloom.geometry(), look.blooms)], 0, false, 0);
  }

  // Une haie taillée : un bloc sombre, couvert de touffes plus serrées sur le dessus et les arêtes.
  for (const h of o.hedges) {
    const w = (h.flat ? h.length : HEDGE.depth) * M, d = (h.flat ? HEDGE.depth : h.length) * M, tall = HEDGE.height * M, tufts = new Tufts(), long = h.length * M, thick = HEDGE.depth * M;
    for (let i = 0, many = long * 95 * share; i < many; i++) {
      const along = (any() - 0.5) * long, roll = any() * (2 * tall + thick), top = roll < thick * 1.25, side = any() < 0.5 ? -1 : 1, bump = 0.03 * Math.sin(along * 2.3) + 0.025 * Math.sin(along * 5.1 + 1);
      const across = top ? (any() - 0.5) * thick * 1.04 : (side * thick) / 2, y = top ? tall + bump : any() * tall, light = (0.76 + 0.22 * (y / tall)) * (0.92 + any() * 0.16);
      const out: Three = top ? [0, 1, 0] : [h.flat ? 0 : side, 0.15, h.flat ? side : 0];
      tufts.add(h.flat ? [along, y, across] : [across, y, along], out, (0.24 + any() * 0.09) / Math.sqrt(share), [light * 0.88, light, light * 0.84], any);
    }
    for (const end of [-1, 1]) for (let i = 0; i < 26 * share; i++) { const y = any() * tall, k = (any() - 0.5) * thick, l = 0.76 + 0.22 * (y / tall), e = (end * long) / 2; tufts.add(h.flat ? [e, y, k] : [k, y, e], h.flat ? [end, 0.1, 0] : [0, 0.1, end], 0.26, [l * 0.88, l, l * 0.84], any); }
    const core = new Mesh(new BoxGeometry(w - 0.06, tall - 0.04, d - 0.06), look.inner);
    core.position.y = tall / 2 - 0.02;
    add(h.x, h.y, HEDGE.height, [core, new Mesh(tufts.geometry(), look.leaves)], 0, true);
  }

  if (inHouse) {
    // Le ciel, pâle à l'horizon ; devant lui, des arbres au loin, dans la brume. Ni l'un ni l'autre ne reçoit de lumière.
    const dome = new SphereGeometry(180, 32, 24), p = dome.getAttribute('position'), c: number[] = [], low = [0.8, 0.87, 0.89], high = [0.42, 0.62, 0.84];
    for (let i = 0; i < p.count; i++) { const k = Math.min(1, Math.max(0, p.getY(i) / 180)) ** 0.6; c.push(...low.map((v, j) => v + (high[j] - v) * k)); }
    dome.setAttribute('color', new Float32BufferAttribute(c, 3));
    const far = tiled('far', 1024, (g, any) => {
      g.clearRect(0, 0, 1024, 1024);
      for (const [color, base, size] of [['#c3d3cf', 560, 120], ['#aec3b4', 700, 110]] as const) {
        g.fillStyle = color; g.fillRect(0, base + 60, 1024, 1024);
        for (let i = 0; i < 70; i++) { const x = (i / 70) * 1024 + any() * 12, r = size * (0.35 + any() * 0.5), y = base + 90 + any() * 40; wrapped(1024, x, 512, r, (u) => { g.beginPath(); g.ellipse(u, y, r * 0.8, r, 0, 0, 7); g.fill(); }); }
      }
    });
    far.repeat.set(6, 1);
    const band = new Mesh(new CylinderGeometry(120, 120, 15, 48, 1, true), new MeshBasicMaterial({ map: far, transparent: true, depthWrite: false, side: BackSide })), ball = new Mesh(dome, new MeshBasicMaterial({ vertexColors: true, depthWrite: false, side: BackSide }));
    ball.renderOrder = -3; band.renderOrder = -2; band.position.y = 5.5;
    sky.position.set(((x0 + x1) / 2) * M, 0, ((y0 + y1) / 2) * M);
    sky.add(ball, band);
  }
  return { soil, plants, sky };
}
/** Rend à la carte graphique ce que `garden` a créé ; les matières de `looks` et les meubles servent encore. */
export function uproot({ soil, plants, sky }: Garden, kept: Set<BufferGeometry>) {
  const own = new Set<{ dispose(): void }>();
  for (const g of [soil, plants, sky]) {
    g.traverse((m) => { if (!(m instanceof Mesh)) return; if (!kept.has(m.geometry)) own.add(m.geometry); if (m.material instanceof MeshBasicMaterial) { own.add(m.material); if (m.material.map) own.add(m.material.map as Texture); } });
    g.clear();
  }
  for (const x of own) x.dispose();
}
