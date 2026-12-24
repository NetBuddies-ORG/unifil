// La lumière du jour pendant la visite (docs/adr/0053-vue-3d.md) : elle n'entre que par les vitrages extérieurs, baisse en
// s'en éloignant et passe d'une pièce à l'autre par les portes ouvertes. Un aperçu, pas un calcul de facteur de jour.
// Calcul pur, sans WebGL, refait seulement quand le plan change.
import type { Prism, XY } from './house';
import { roomAt, type Ground } from './lighting';

/** Un vitrage qui donne dehors : ses deux bouts, la direction vers l'intérieur et sa surface (m²). */
export interface Pane { a: XY; b: XY; inward: XY; area: number }
export function panes(g: Ground, prisms: Prism[]): Pane[] {
  return prisms.flatMap((p): Pane[] => {
    if (p.matter !== 'glass') return [];
    const [a, b] = p.poly, long = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (long < 1) return [];
    const n: XY = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long], mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    const inside = (k: number) => roomAt(g, mid[0] + n[0] * k, mid[1] + n[1] * k) >= 0;
    // D'un côté une pièce, de l'autre rien : le reste, une cloison vitrée, ne donne pas de jour par lui-même.
    const side = inside(35) && !inside(-65) ? 1 : inside(-35) && !inside(65) ? -1 : 0;
    return side ? [{ a, b, inward: [n[0] * side, n[1] * side], area: (long * (p.y1 - p.y0)) / 1e4 }] : [];
  });
}

/** Rien n'arrête la lumière entre ces deux points ; les 40 premiers centimètres sont dans l'embrasure. */
function clear(g: Ground, ax: number, ay: number, bx: number, by: number): boolean {
  const dx = bx - ax, dy = by - ay, far = Math.sqrt(dx * dx + dy * dy), n = Math.ceil((far - 40) / g.cell), { cols, rows, wall } = g;
  // En cases, un pas d'une case à la fois : cette boucle tourne des millions de fois.
  const sx = dx / far, sy = dy / far;
  let x = (ax - g.x0 + sx * 40) / g.cell, y = (ay - g.y0 + sy * 40) / g.cell;
  for (let i = 0; i < n; i++, x += sx, y += sy) if (x < 0 || y < 0 || x >= cols || y >= rows || wall[(y | 0) * cols + (x | 0)]) return false;
  return true;
}

/** Les pièces qu'aucun mur ne sépare (limite plus large qu'une double porte) partagent leur lumière renvoyée. */
function shared(g: Ground): number[] {
  const width = new Map<string, number>(), of = g.areas.map((_, i) => i);
  const touch = (a: number, b: number) => { if (a && b && a !== b) { const key = Math.min(a, b) + ':' + Math.max(a, b); width.set(key, (width.get(key) ?? 0) + g.cell); } };
  g.room.forEach((v, i) => { if ((i + 1) % g.cols) touch(v, g.room[i + 1]); touch(v, g.room[i + g.cols] ?? 0); });
  for (const [key, w] of width) if (w > 190) { const [a, b] = key.split(':').map((v) => of[Number(v) - 1]); of.forEach((v, i) => { if (v === b) of[i] = a; }); }
  return of;
}

const REACH = 1500;
/** La clarté qui fait la moitié du plein jour, une fois l'œil habitué : au-dessous, une pièce paraît sombre. */
const HALF = 0.045;
/** Par case : la clarté (0 : noir, 1 : contre la vitre) puis la direction d'où elle vient, sur le plan ; courte quand elle vient de partout. */
export function daylight(g: Ground, prisms: Prism[]): Float32Array {
  const n = g.room.length, direct = new Float32Array(n * 3), all = panes(g, prisms);
  for (const p of all) {
    const long = Math.hypot(p.b[0] - p.a[0], p.b[1] - p.a[1]), many = Math.min(5, Math.max(2, Math.round(long / 60))), part = p.area / many;
    for (let s = 0; s < many; s++) {
      const k = (s + 0.5) / many, x = p.a[0] + (p.b[0] - p.a[0]) * k, y = p.a[1] + (p.b[1] - p.a[1]) * k;
      for (let i = 0; i < n; i++) if (g.room[i]) {
        const px = g.x0 + ((i % g.cols) + 0.5) * g.cell, py = g.y0 + (Math.floor(i / g.cols) + 0.5) * g.cell;
        const dx = px - x, dy = py - y, front = dx * p.inward[0] + dy * p.inward[1];
        if (front <= 0) continue;
        const far = Math.sqrt(dx * dx + dy * dy);
        if (far > REACH) continue;
        // Un vitrage vu sous un angle, à cette distance : la part du ciel qu'il montre.
        const m2 = (far / 100) ** 2, v = (part * (front / far)) / (Math.PI * m2 + p.area);
        if (v < 2e-4 || !clear(g, x, y, px, py)) continue;
        direct[i * 3] += v; direct[i * 3 + 1] -= (v * dx) / far; direct[i * 3 + 2] -= (v * dy) / far;
      }
    }
  }
  const around = (i: number) => { const c = i % g.cols, out: number[] = []; if (c) out.push(i - 1); if (c < g.cols - 1) out.push(i + 1); if (i >= g.cols) out.push(i - g.cols); if (i + g.cols < n) out.push(i + g.cols); return out; };
  // Les voisines d'une case, dans une pièce, une fois pour toutes ; -1 : aucune.
  const cells: number[] = [], sides = new Int32Array(n * 4).fill(-1);
  for (let i = 0; i < n; i++) if (g.room[i]) { cells.push(i); around(i).forEach((j, k) => { if (g.room[j]) sides[i * 4 + k] = j; }); }
  const smooth = (from: Float32Array, to: Float32Array) => {
    for (const i of cells) { let v = from[i], m = 1; for (let k = i * 4; k < i * 4 + 4; k++) { const j = sides[k]; if (j >= 0) { v += from[j]; m++; } } to[i] = v / m; }
  };
  let now = new Float32Array(n), next = new Float32Array(n);
  const spread = (passes: number) => { for (let pass = 0; pass < passes; pass++) { smooth(now, next); [now, next] = [next, now]; } };
  // Un vitrage n'est vu que de quelques points : sans ce lissage, leurs limites d'ombre font des stries sur les murs.
  for (let k = 0; k < 3; k++) { for (const i of cells) now[i] = direct[i * 3 + k]; spread(8); for (const i of cells) direct[i * 3 + k] = now[i]; }
  // Ce que sol et murs renvoient : égal dans une pièce, puis étalé, donc un peu de jour passe les portes.
  const group = shared(g), sum = g.areas.map(() => 0), count = g.areas.map(() => 0);
  for (let i = 0; i < n; i++) if (g.room[i]) { const at = group[g.room[i] - 1]; sum[at] += direct[i * 3]; count[at]++; }
  for (let i = 0; i < n; i++) if (g.room[i]) { const at = group[g.room[i] - 1]; now[i] = (0.7 * sum[at]) / Math.max(1, count[at]); }
  spread(60);
  const out = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) if (g.room[i]) {
    const v = direct[i * 3] + now[i];
    if (v > 0) { out[i * 3] = v / (v + HALF); out[i * 3 + 1] = direct[i * 3 + 1] / v; out[i * 3 + 2] = direct[i * 3 + 2] / v; }
  }
  // Sous un mur, la plus sombre des pièces voisines : la clarté de l'une ne perce jamais dans les coins de l'autre.
  const done = Uint8Array.from(g.room, (v) => (v ? 1 : 0));
  for (let pass = 0; pass < 2; pass++) {
    const was = done.slice();
    for (let i = 0; i < n; i++) if (!was[i]) { const from = around(i).filter((j) => was[j]); if (from.length) { done[i] = 1; const j = from.reduce((a, b) => (out[b * 3] < out[a * 3] ? b : a)); for (let k = 0; k < 3; k++) out[i * 3 + k] = out[j * 3 + k]; } }
  }
  return out;
}
