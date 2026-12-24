// L'éclairage pendant la visite (docs/adr/0053-vue-3d.md) : un aperçu d'ambiance, pas une étude. Calcul pur, sans WebGL.
// Ce qui est allumé vient du cœur (`View.trial`). Flux, teinte et faisceau sont, par type de lampe, des valeurs courantes
// du commerce : pas des valeurs du RGIE ; le projet ne garde qu'une teinte et une force choisies (`Point.tint`, `Point.strength`).
import type { LampStrength, LampTint } from './core.gen';
import { CEILING, type Floor, type Prism, type Thing } from './house';

export interface Lamp {
  id: number; /** D'où part la lumière, en centimètres. */ x: number; y: number; height: number;
  /** Où elle est dirigée (vecteur unitaire ; `down` vers le bas). */ aim: { x: number; y: number; down: number };
  lumens: number; kelvin: number; /** Ouverture du faisceau en degrés ; 0 : dans toutes les directions. */ beam: number;
  /** Un tube : la moitié de sa longueur, dans sa direction (cm). Absent : un point. */ line?: { x: number; y: number };
  /** Ce que laisse passer la lampe, sinon tout autour. */ shape?: Shape;
}
/** Le cosinus de l'angle avec la verticale où la lumière commence, puis où elle est entière : vers le bas, vers le haut.
 *  `inner` : le dedans de l'abat-jour, éclairé de partout, jusqu'à cette distance de l'ampoule (cm). */
export interface Shape { down: [number, number]; up?: [number, number]; inner?: number }
/** `drop`, `out` : de l'attache à l'ampoule dessinée, vers le bas et vers la pièce (cm) ; testé sur les modèles 3D. */
interface Make { lumens: number; kelvin: number; beam: number; drop: number; out?: number; half?: number; shape?: Shape }
/** L'abat-jour coupe la lumière à son bord, d'autant plus doucement que l'ampoule est grosse. */
const DOME: Shape = { down: [0.04, 0.56], inner: 20 };
/** Un cylindre ouvert en haut et en bas : deux cônes, qui dessinent leur courbe sur le mur. */
const BOTH: Shape = { down: [0.74, 0.93], up: [0.74, 0.93] };
/** Un tube nu sous sa réglette, qui lui cache presque tout le plafond. */
const UNDER: Shape = { down: [-0.25, 0.15] };
/** Un bloc de secours ne s'allume qu'en cas de panne de courant : il n'est pas ici. */
const MAKES: Record<string, Make> = {
  light: { lumens: 1000, kelvin: 2700, beam: 0, drop: 55, shape: DOME },
  wall_light: { lumens: 500, kelvin: 2700, beam: 0, drop: 0, out: 7.5, shape: BOTH },
  spot: { lumens: 450, kelvin: 3000, beam: 60, drop: 1 },
  fluorescent: { lumens: 2500, kelvin: 4000, beam: 0, drop: 5.4, half: 55, shape: UNDER },
  fluorescent_triple: { lumens: 5000, kelvin: 4000, beam: 0, drop: 5.4, half: 55, shape: UNDER },
  led_strip: { lumens: 900, kelvin: 3000, beam: 0, drop: 5.4, half: 55, shape: UNDER },
  floodlight: { lumens: 2000, kelvin: 4000, beam: 100, drop: 0, out: 12 },
  floodlight_narrow: { lumens: 2000, kelvin: 4000, beam: 35, drop: 0, out: 12 },
  floodlight_wide: { lumens: 2000, kelvin: 4000, beam: 130, drop: 0, out: 12 },
  emergency_light: { lumens: 150, kelvin: 4000, beam: 0, drop: 0, out: 7.5, shape: BOTH },
  beacon: { lumens: 80, kelvin: 3000, beam: 0, drop: 0, out: 5 },
};
export const isLamp = (name: string) => name.replace(/^kind\./, '') in MAKES;

const KELVIN: Record<LampTint, number> = { warm: 2700, neutral: 4000, cold: 6500 };
/** Le double ou la moitié : ce qu'il faut pour que l'œil voie nettement la différence. */
const STRENGTH: Record<LampStrength, number> = { weak: 0.5, strong: 2 };
/** La teinte habituelle d'un type de lampe, celle qu'on montre tant que rien n'est choisi. */
export const usualTint = (kind: string): LampTint => ((MAKES[kind]?.kelvin ?? 2700) < 3500 ? 'warm' : 'neutral');

export function lamp(t: Thing, choice: { tint?: LampTint | null; strength?: LampStrength | null } = {}): Lamp | null {
  const m = MAKES[t.name.replace(/^kind\./, '')];
  if (!m) return null;
  const top = t.height >= CEILING, out = top ? 0 : m.out ?? 0, tilt = 0.6;
  return {
    id: t.id, x: t.x + t.nx * out, y: t.y + t.ny * out, height: Math.max(5, Math.min(CEILING, t.height) - m.drop),
    aim: top ? { x: 0, y: 0, down: 1 } : { x: t.nx * Math.cos(tilt), y: t.ny * Math.cos(tilt), down: Math.sin(tilt) },
    lumens: m.lumens * (choice.strength ? STRENGTH[choice.strength] : 1), kelvin: choice.tint ? KELVIN[choice.tint] : m.kelvin, beam: m.beam,
    ...(m.half && { line: { x: t.ny * m.half, y: -t.nx * m.half } }), ...(m.shape && { shape: m.shape }),
  };
}
/** Intensité dans l'axe, en candelas : tout le flux passe par ce que la lampe laisse ouvert. */
export function candela(l: Pick<Lamp, 'lumens' | 'beam' | 'shape'>): number {
  // Un faisceau est plein au centre et s'éteint en douceur jusqu'à son bord : la moitié du cône en moyenne.
  if (l.beam) return l.lumens / (Math.PI * (1 - Math.cos((l.beam * Math.PI) / 360)));
  const part = (edge?: [number, number]) => (edge ? 1 - (edge[0] + edge[1]) / 2 : 0);
  return l.lumens / (2 * Math.PI * (l.shape ? part(l.shape.down) + part(l.shape.up) : 2));
}
const smooth = (a: number, b: number, v: number) => { const k = Math.min(1, Math.max(0, (v - a) / (b - a))); return k * k * (3 - 2 * k); };
/** La part de la lumière qui part dans cette direction (vecteur unitaire), de 0 à 1. */
export function toward(l: Pick<Lamp, 'beam' | 'aim' | 'shape'>, x: number, y: number, down: number): number {
  if (l.beam) return smooth(Math.cos((l.beam * Math.PI) / 360), 1, x * l.aim.x + y * l.aim.y + down * l.aim.down);
  return l.shape ? Math.min(1, smooth(...l.shape.down, down) + (l.shape.up ? smooth(...l.shape.up, -down) : 0)) : 1;
}
/** Un variateur au milieu de sa course laisse passer moins de la moitié du flux. */
export const flux = (percent: number) => (percent / 100) ** 1.5;

/** La teinte d'une lampe, telle qu'un œil déjà habitué à la pièce la voit : bien plus près du blanc que sur une photo. Linéaire, luminance 1. */
export function tint(kelvin: number): [number, number, number] {
  const k = kelvin / 100, near = (v: number) => (Math.min(255, Math.max(0, v)) / 255 + 2) / 3;
  const raw = [k <= 66 ? 255 : 329.7 * (k - 60) ** -0.1332, k <= 66 ? 99.47 * Math.log(k) - 161.12 : 288.12 * (k - 60) ** -0.0755, k >= 66 ? 255 : 138.52 * Math.log(k - 10) - 305.04];
  const [r, g, b] = raw.map((v) => near(v) ** 2.2), light = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return [r / light, g / light, b / light];
}

/** Le niveau vu d'en haut, en cases : à quelle pièce chacune appartient (0 : aucune), les murs exclus. */
export interface Ground { cols: number; rows: number; x0: number; y0: number; cell: number; room: Int32Array; wall: Uint8Array; /** Sol et surface totale de chaque pièce, en m². */ areas: { room: number; floor: number; all: number; box: Floor['box'] }[] }
const CELL = 10;
export function ground(floors: Floor[], prisms: Prism[]): Ground {
  const boxes = floors.map((f) => f.box), least = (k: 'x0' | 'y0') => boxes.reduce((m, b) => Math.min(m, b[k]), Infinity), most = (k: 'x1' | 'y1') => boxes.reduce((m, b) => Math.max(m, b[k]), -Infinity);
  if (!boxes.length) return { cols: 1, rows: 1, x0: 0, y0: 0, cell: CELL, room: new Int32Array(1), wall: new Uint8Array(1), areas: [] };
  const w = most('x1') - least('x0') + 60, h = most('y1') - least('y0') + 60, cell = Math.max(CELL, Math.max(w, h) / 320);
  const x0 = least('x0') - 30, y0 = least('y0') - 30, cols = Math.ceil(w / cell), rows = Math.ceil(h / cell);
  const room = new Int32Array(cols * rows), wall = new Uint8Array(cols * rows);
  const cells = (a: number, b: number, from: number, n: number) => [Math.max(0, Math.ceil((a - from) / cell - 0.5)), Math.min(n - 1, Math.floor((b - from) / cell - 0.5))];
  floors.forEach((f, i) => { for (const [a, b, c, d] of f.rects) {
    const [c0, c1] = cells(a, c, x0, cols), [r0, r1] = cells(b, d, y0, rows);
    for (let r = r0; r <= r1; r++) room.fill(i + 1, r * cols + c0, r * cols + c1 + 1);
  } });
  // Ce qui monte du sol dans un mur : une porte y laisse un trou, une fenêtre non.
  for (const p of prisms) if (p.matter === 'wall' && p.y0 === 0) {
    const xs = p.poly.map((q) => q[0]), ys = p.poly.map((q) => q[1]);
    const [c0, c1] = cells(Math.min(...xs), Math.max(...xs), x0, cols), [r0, r1] = cells(Math.min(...ys), Math.max(...ys), y0, rows);
    for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) {
      const x = x0 + (c + 0.5) * cell, y = y0 + (r + 0.5) * cell;
      let left = false, right = false;
      p.poly.forEach(([ax, ay], i) => { const [bx, by] = p.poly[(i + 1) % p.poly.length], side = (bx - ax) * (y - ay) - (by - ay) * (x - ax); if (side > 0) left = true; else if (side < 0) right = true; });
      if (!(left && right)) { wall[r * cols + c] = 1; room[r * cols + c] = 0; }
    }
  }
  // Le seuil d'une porte prend la pièce d'à côté : la lumière y passe.
  for (let pass = 0; pass < 3; pass++) {
    const from = room.slice();
    for (let i = 0; i < room.length; i++) if (!room[i] && !wall[i]) room[i] = near(from, i, cols);
  }
  const areas = floors.map((f) => {
    const floor = f.rects.reduce((s, [a, b, c, d]) => s + (c - a) * (d - b), 0) / 1e4, side = (f.box.x1 - f.box.x0 + f.box.y1 - f.box.y0) / 50;
    return { room: f.room, box: f.box, floor: Math.max(0.5, floor), all: Math.max(1, 2 * floor + side * (CEILING / 100)) };
  });
  return { cols, rows, x0, y0, cell, room, wall, areas };
}
function near(of: Int32Array, i: number, cols: number): number {
  const c = i % cols;
  return (c > 0 && of[i - 1]) || (c < cols - 1 && of[i + 1]) || (i >= cols && of[i - cols]) || (i + cols < of.length && of[i + cols]) || 0;
}
/** La pièce (sa place dans `areas`, ou -1) où se trouve un point du plan. */
export function roomAt(g: Ground, x: number, y: number): number {
  const c = Math.floor((x - g.x0) / g.cell), r = Math.floor((y - g.y0) / g.cell);
  return c < 0 || r < 0 || c >= g.cols || r >= g.rows ? -1 : g.room[r * g.cols + c] - 1;
}

/** La pièce de chaque case (sa place dans `areas`, plus 1), jusque sous les murs : là s'arrête une lampe sans ombre. */
export function owners(g: Ground): Int32Array {
  let of = g.room;
  for (let pass = 0; pass < 2; pass++) { const from = of; of = from.map((v, i) => v || near(from, i, g.cols)); }
  return of;
}

/** L'œil s'habitue à chaque pièce : ce qu'il garde de la lumière de ses lampes. Une lampe de plus, ou un variateur monté,
 *  éclaire toujours davantage, mais une petite pièce très éclairée ne devient jamais toute blanche. */
export function adapt(g: Ground, lit: { lamp: Lamp; level: number }[]): number[] {
  const lm = g.areas.map(() => 0);
  for (const { lamp: l, level } of lit) { const at = roomAt(g, l.x, l.y); if (at >= 0) lm[at] += l.lumens * flux(level); }
  return lm.map((v, i) => 1 / Math.sqrt(1 + v / g.areas[i].floor / 70));
}

/** Les pièces ouvertes l'une sur l'autre : plus large qu'une double porte, leur limite n'arrête pas la lumière. */
const known = new WeakMap<Ground, number[][]>();
export function opened(g: Ground): number[][] {
  const was = known.get(g);
  if (was) return was;
  const edges = new Map<string, number>();
  const touch = (a: number, b: number) => { if (a && b && a !== b) { const key = Math.min(a, b) + ':' + Math.max(a, b); edges.set(key, (edges.get(key) ?? 0) + g.cell); } };
  g.room.forEach((v, i) => { if ((i + 1) % g.cols) touch(v, g.room[i + 1]); touch(v, g.room[i + g.cols] ?? 0); });
  const out: number[][] = g.areas.map(() => []);
  for (const [key, width] of edges) if (width > 190) { const [a, b] = key.split(':').map(Number); out[a - 1].push(b - 1); out[b - 1].push(a - 1); }
  known.set(g, out);
  return out;
}

/** Part de la lumière que murs, sol et meubles renvoient, en moyenne. */
const BACK = 0.45;
/** À cette distance d'une lampe (cm), ce que renvoie le sol qu'elle éclaire a baissé de moitié. */
const SPREAD = 160;
/** La lumière renvoyée dans chaque case, en lux (rouge, vert, bleu) : moitié égale dans la pièce, moitié plus forte
 *  autour de chaque lampe ; elle déborde un peu par les portes. `direct` faux : la lampe n'est pas dessinée comme une source, sa lumière s'ajoute ici, étalée au sol. */
export function bounce(g: Ground, lit: { lamp: Lamp; level: number; direct: boolean }[]): Float32Array {
  const sums = g.areas.map(() => [0, 0, 0]), eye = adapt(g, lit), local: { at: number; lamp: Lamp; lux: number }[] = [];
  for (const { lamp: l, level, direct } of lit) {
    const at = roomAt(g, l.x, l.y);
    if (at < 0) continue;
    const { floor, all } = g.areas[at], lm = l.lumens * flux(level) * eye[at], back = (BACK * lm) / (all * (1 - BACK)), lux = back / 2;
    local.push({ at, lamp: l, lux: back / 2 + (direct ? 0 : (0.5 * lm) / floor) });
    tint(l.kelvin).forEach((v, k) => { sums[at][k] += v * lux; });
  }
  const n = g.room.length;
  let now = new Float32Array(n * 3), next = new Float32Array(n * 3);
  if (sums.every((s) => !s[0])) return now;
  const open = opened(g);
  for (let i = 0; i < n; i++) if (g.room[i]) {
    const own = g.room[i] - 1, x = g.x0 + ((i % g.cols) + 0.5) * g.cell, y = g.y0 + (Math.floor(i / g.cols) + 0.5) * g.cell;
    let all = 1, [r, v, b] = sums[own];
    for (const o of open[own]) {
      const { x0, y0, x1, y1 } = g.areas[o].box, k = Math.exp(-Math.hypot(Math.max(x0 - x, 0, x - x1), Math.max(y0 - y, 0, y - y1)) / 250);
      r += sums[o][0] * k; v += sums[o][1] * k; b += sums[o][2] * k; all += k;
    }
    now[i * 3] = r / all; now[i * 3 + 1] = v / all; now[i * 3 + 2] = b / all;
  }
  const share = new Float32Array(n);
  for (const { at, lamp: l, lux } of local) {
    const color = tint(l.kelvin), lx = l.line?.x ?? 0, ly = l.line?.y ?? 0, long = lx * lx + ly * ly;
    let sum = 0, many = 0;
    for (let i = 0; i < n; i++) if (g.room[i] - 1 === at || (g.room[i] && open[at].includes(g.room[i] - 1))) {
      const x = g.x0 + ((i % g.cols) + 0.5) * g.cell - l.x, y = g.y0 + (Math.floor(i / g.cols) + 0.5) * g.cell - l.y;
      const k = long ? Math.min(1, Math.max(-1, (x * lx + y * ly) / long)) : 0;
      share[i] = 1 / (1 + ((x - lx * k) ** 2 + (y - ly * k) ** 2) / SPREAD ** 2);
      if (g.room[i] - 1 === at) { sum += share[i]; many++; }
    } else share[i] = 0;
    // La même lumière en tout dans la pièce : seule sa place change.
    for (let i = 0; i < n; i++) if (share[i]) for (let k = 0; k < 3; k++) now[i * 3 + k] += (color[k] * lux * share[i] * many) / sum;
  }
  const around = [-1, 1, -g.cols, g.cols];
  const pass = (open: (i: number) => boolean, wanted: (i: number) => boolean) => {
    for (let i = 0; i < n; i++) {
      if (!wanted(i)) { for (let k = 0; k < 3; k++) next[i * 3 + k] = now[i * 3 + k]; continue; }
      const c = i % g.cols;
      let r = 0, v = 0, b = 0, many = 0;
      if (open(i)) { r = now[i * 3]; v = now[i * 3 + 1]; b = now[i * 3 + 2]; many = 1; }
      for (const d of around) {
        const j = i + d;
        if (j < 0 || j >= n || (d === -1 && c === 0) || (d === 1 && c === g.cols - 1) || !open(j)) continue;
        r += now[j * 3]; v += now[j * 3 + 1]; b += now[j * 3 + 2]; many++;
      }
      if (many) { next[i * 3] = r / many; next[i * 3 + 1] = v / many; next[i * 3 + 2] = b / many; }
    }
    [now, next] = [next, now];
  };
  const free = (i: number) => g.room[i] > 0;
  for (let k = 0; k < 40; k++) pass(free, free);
  // Sous un mur, la valeur de la pièce la plus proche : rien ne s'assombrit à son pied.
  const done = Uint8Array.from(g.room, (v) => (v ? 1 : 0));
  for (let k = 0; k < 2; k++) { const was = done.slice(); pass((i) => was[i] === 1, (i) => !was[i]); for (let i = 0; i < n; i++) if (!was[i] && around.some((d) => was[i + d])) done[i] = 1; }
  return now;
}

/** Les lampes dessinées comme de vraies sources, avec leurs ombres : celles de la pièce où l'on est, de celles qu'aucun mur n'en sépare, puis les plus proches. */
export function pick(lit: Lamp[], g: Ground, eye: { x: number; y: number }, most: { beam: number; round: number }): Lamp[] {
  const here = roomAt(g, eye.x, eye.y), open = here >= 0 ? opened(g)[here] : [];
  const far = (l: Lamp) => { const at = roomAt(g, l.x, l.y); return Math.hypot(l.x - eye.x, l.y - eye.y) + (here >= 0 && at === here ? 0 : open.includes(at) ? 1e4 : 2e4); };
  const by = [...lit].sort((a, b) => far(a) - far(b));
  return [...by.filter((l) => l.beam).slice(0, most.beam), ...by.filter((l) => !l.beam).slice(0, most.round)];
}
