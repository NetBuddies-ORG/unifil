// Où se tenir pour photographier une pièce (annexe en images du dossier). Calcul pur, sur les volumes de `house.ts` :
// on garde la prise de vue qui montre le plus de meubles, de lampes, d'appareils et de fenêtres, sans rien de collé à l'œil.
import { CEILING, type Floor, type House, type Prism, type XY } from './house';

/** Les hauteurs d'œil essayées (cm) : assis, on voit une grande pièce ; debout, on voit le sol d'une petite. */
const EYES = [140, 175];
/** `look` : la direction, comme `Spot.look`. `shift` : l'image glissée vers le bas, l'œil restant à l'horizontale : les murs restent droits. */
export interface Photo { x: number; y: number; /** Hauteur de l'œil (cm). */ eye: number; look: number; fov: number; shift: number; /** La part de la pièce qu'on voit, de 0 à 1. */ seen: number }

type P3 = [number, number, number];
interface Subject { at: P3; weight: number; owner: Prism | null }

/** Le segment traverse-t-il ce volume ? Contour convexe, puis hauteurs. */
function crosses(p: Prism, [ax, ay, az]: P3, [bx, by, bz]: P3): boolean {
  let t0 = 0.001, t1 = 0.97, area = 0;
  p.poly.forEach(([x, y], i) => { const [u, v] = p.poly[(i + 1) % p.poly.length]; area += x * v - u * y; });
  const way = area > 0 ? 1 : -1;
  for (let i = 0; i < p.poly.length; i++) {
    const [x, y] = p.poly[i], [u, v] = p.poly[(i + 1) % p.poly.length], ex = (u - x) * way, ey = (v - y) * way;
    const from = ex * (ay - y) - ey * (ax - x), to = ex * (by - y) - ey * (bx - x);
    if (from < 0 && to < 0) return false;
    if (from < 0) t0 = Math.max(t0, from / (from - to)); else if (to < 0) t1 = Math.min(t1, from / (from - to));
    if (t0 >= t1) return false;
  }
  const low = Math.min(az + (bz - az) * t0, az + (bz - az) * t1), high = Math.max(az + (bz - az) * t0, az + (bz - az) * t1);
  return high > p.y0 && low < p.y1;
}
const inside = (rects: Floor['rects'], x: number, y: number) => rects.some(([x0, y0, x1, y1]) => x >= x0 && x <= x1 && y >= y0 && y <= y1);
function gap(poly: XY[], x: number, y: number): number {
  let least = Infinity, left = false, right = false;
  poly.forEach(([ax, ay], i) => {
    const [bx, by] = poly[(i + 1) % poly.length], dx = bx - ax, dy = by - ay, side = dx * (y - ay) - dy * (x - ax);
    if (side > 0) left = true; else if (side < 0) right = true;
    const k = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
    least = Math.min(least, Math.hypot(x - ax - k * dx, y - ay - k * dy));
  });
  return left && right ? least : 0;
}

export function photo(...asked: Parameters<typeof photoSteps>): Photo | null {
  const work = photoSteps(...asked);
  for (;;) { const step = work.next(); if (step.done) return step.value; }
}
/** Le même calcul par petits pas de quelques millisecondes : l'écran reste libre entre deux. */
export function* photoSteps(house: Pick<House, 'prisms' | 'things' | 'wells'>, floor: Floor, aspect: number, isLamp: (name: string) => boolean): Generator<void, Photo | null> {
  const { x0, y0, x1, y1 } = floor.box, reach = 60;
  const near = house.prisms.filter((p) => p.matter !== 'frame' && p.matter !== 'metal' && p.matter !== 'rail' && p.matter !== 'mirror' && p.poly.some(([x, y]) => x > x0 - 900 && x < x1 + 900 && y > y0 - 900 && y < y1 + 900));
  // Un appareil est un volume lui aussi : un four à micro-ondes à 40 cm de l'œil remplit l'image.
  const body = new Map<number, Prism>();
  for (const t of house.things) if (t.height < 200 && !/socket|switch|control|button/.test(t.name)) {
    const r = 28, x = t.x + t.nx * (t.height ? 20 : 0), y = t.y + t.ny * (t.height ? 20 : 0);
    body.set(t.id, { poly: [[x - r, y - r], [x + r, y - r], [x + r, y + r], [x - r, y + r]], y0: t.height, y1: t.height + (t.height ? 45 : t.model === 'fridge' ? 180 : 85), matter: 'furniture' });
  }
  const solid = [...near.filter((p) => p.matter !== 'glass'), ...body.values()];
  const here = (x: number, y: number, far = 0) => floor.rects.some(([a, b, c, d]) => x >= a - far && x <= c + far && y >= b - far && y <= d + far);

  const subjects: Subject[] = [];
  for (const p of near) {
    const cx = p.poly.reduce((s, c) => s + c[0], 0) / p.poly.length, cy = p.poly.reduce((s, c) => s + c[1], 0) / p.poly.length;
    if (p.matter === 'furniture' && here(cx, cy, 10)) {
      let area = 0; p.poly.forEach(([x, y], i) => { const [u, v] = p.poly[(i + 1) % p.poly.length]; area += (x * v - u * y) / 2; });
      const weight = Math.sqrt(Math.abs(area)) * Math.min(1, (p.y1 - p.y0) / 40 + 0.2) / (p.poly.length + 1);
      for (const [x, y] of [[cx, cy], ...p.poly] as XY[]) subjects.push({ at: [cx + (x - cx) * 0.9, cy + (y - cy) * 0.9, p.y1], weight, owner: p });
    } else if (p.matter === 'glass' && here(cx, cy, reach)) for (const [x, y] of [p.poly[0], p.poly[1]]) subjects.push({ at: [cx + (x - cx) * 0.8, cy + (y - cy) * 0.8, 150], weight: 25, owner: p });
  }
  for (const t of house.things) if (here(t.x, t.y, 15)) {
    const big = !t.height && !isLamp(t.name);
    subjects.push({ at: [t.x + t.nx * 12, t.y + t.ny * 12, isLamp(t.name) && t.height >= CEILING ? CEILING - 30 : t.height + (big ? 60 : 0)], weight: isLamp(t.name) ? 60 : t.model === 'heater' ? 18 : big ? 60 : 14, owner: body.get(t.id) ?? null });
  }
  const total = subjects.reduce((s, x) => s + x.weight, 0) || 1, size = Math.hypot(x1 - x0, y1 - y0);

  const step = Math.max(14, Math.sqrt(floor.rects.reduce((s, [a, b, c, d]) => s + (c - a) * (d - b), 0) / 90));
  const spots: { x: number; y: number }[] = [];
  for (const margin of [32, 20, 8]) {
    for (let y = y0 + step / 3; y < y1; y += step) for (let x = x0 + step / 3; x < x1; x += step)
      if (inside(floor.rects, x, y) && !house.wells.some((p) => gap(p, x, y) < margin) && !solid.some((p) => p.y1 > 12 && p.y0 < 190 && gap(p.poly, x, y) < (p.matter === 'furniture' && p.y1 < 95 ? margin / 2 : margin))) spots.push({ x, y });
    if (spots.length) break;
  }

  let best: Photo | null = null, top = -Infinity;
  const TURNS = 32, COLS = 9;
  const covered = near.reduce((sum, p) => { const [[a, b], [c, d], [e, f]] = p.poly; return p.matter === 'furniture' && p.y0 < 40 && here((a + e) / 2, (b + f) / 2) ? sum + Math.hypot(c - a, d - b) * Math.hypot(e - c, f - d) : sum; }, 0);
  const small = size < 420 || covered > 0.32 * floor.rects.reduce((sum, [a, b, c, d]) => sum + (c - a) * (d - b), 0);
  const large = small ? near.filter((p) => p.matter === 'furniture' && p.y0 < 40 && p.y1 > 60 && Math.hypot(p.poly[0][0] - p.poly[2][0], p.poly[0][1] - p.poly[2][1]) > 250) : [];
  // Une petite pièce demande un grand angle ; ailleurs, il déforme.
  const lenses = small ? [60, 70, 80] : [50, 58, 66], shifts = small ? [0.25, 0.4, 0.55, 0.7] : [0.1, 0.25, 0.4];
  for (const { x, y } of spots) for (const z of small ? EYES : [EYES[0]]) {
    yield;
    const eye: P3 = [x, y, z];
    const visible = subjects.filter((s) => !solid.some((p) => p !== s.owner && crosses(p, eye, s.at)) && Math.hypot(s.at[0] - x, s.at[1] - y) > 40);
    // Jusqu'où l'on voit, à hauteur d'œil et un peu plus bas : ce qui est trop près bouche l'image.
    const free = (a: number, drop: number) => { const far = 700; let lo = far; for (const p of solid) { for (const d of [70, 130, 220, 380, 700]) if (d < lo && crosses(p, eye, [x + Math.cos(a) * d, y + Math.sin(a) * d, z - d * drop])) { lo = d; break; } } return lo; };
    const flat = Array.from({ length: TURNS * 2 }, (_, i) => free((i * Math.PI) / TURNS, 0)), low = Array.from({ length: TURNS * 2 }, (_, i) => free((i * Math.PI) / TURNS, 0.5));
    for (let i = 0; i < TURNS; i++) {
      const look = (i * 2 * Math.PI) / TURNS, c = Math.cos(look), s = Math.sin(look);
      for (const [k, fov] of lenses.entries()) {
        const T = Math.tan((fov * Math.PI) / 360), half = Math.atan(T * aspect);
        let depth = 0, shut = 0;
        for (let j = 0; j < COLS; j++) {
          const at = Math.round(((look + ((j - (COLS - 1) / 2) / ((COLS - 1) / 2)) * half * 0.9) / Math.PI) * TURNS), n = (at + TURNS * 4) % (TURNS * 2);
          depth += Math.min(flat[n], 500) / COLS; shut += ((flat[n] <= 70 ? 1 : flat[n] <= 130 ? 0.35 : 0) + (low[n] <= 70 ? 0.7 : low[n] <= 130 ? (small ? 0.1 : 0.4) : 0)) / COLS;
        }
        for (const shift of shifts) {
          let sum = 0;
          for (const q of visible) {
            const dx = q.at[0] - x, dy = q.at[1] - y, ahead = dx * c + dy * s;
            if (ahead < 30) continue;
            const u = (dy * c - dx * s) / ahead / T / aspect, v = (q.at[2] - z) / ahead / T + shift;
            // Un sujet coupé par le bord ne compte presque pas.
            const edge = Math.max(Math.abs(u), Math.abs(v));
            sum += q.weight * (edge < 0.86 ? 1 : edge < 1 ? 0.4 : 0);
          }
          // Un seul meuble qui remplit l'image cache la pièce.
          let bulk = 0;
          for (const p of large) {
            let l = 9, r = -9, lo = 9, hi = -9;
            for (const [px, py] of p.poly) for (const h of [p.y0, p.y1]) {
              const dx = px - x, dy = py - y, ahead = Math.max(15, dx * c + dy * s), u = (dy * c - dx * s) / ahead / T / aspect, v = (h - z) / ahead / T + shift;
              l = Math.min(l, u); r = Math.max(r, u); lo = Math.min(lo, v); hi = Math.max(hi, v);
            }
            bulk = Math.max(bulk, (Math.max(0, Math.min(1, r) - Math.max(-1, l)) * Math.max(0, Math.min(1, hi) - Math.max(-1, lo))) / 4);
          }
          const seen = sum / total, score = seen + 0.45 * Math.min(1, depth / Math.min(500, size)) - 0.9 * shut - 1.6 * Math.max(0, bulk - 0.25) - (small ? 0.03 : 0.07) * k;
          if (score > top) { top = score; best = { x, y, eye: z, look, fov, shift, seen }; }
        }
      }
    }
  }
  return best;
}
