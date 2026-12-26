// Le dessin d'attente de la vue 3D (docs/adr/0053-vue-3d.md) : les mêmes volumes, vus du même endroit, en polygones à
// plat. Calcul pur, sans Three.js, pour s'afficher pendant qu'il se charge ; la vraie vue prend ensuite sa place.
import { CEILING, cut, fromBelow, house, type Matter } from './house';
import type { PlanScene, View } from './types';

/** D'où la vue 3D regarde un niveau à l'ouverture : angle de l'objectif et direction (`House3d.svelte` s'en sert aussi). */
export const FOV = 38;
export const WHOLE = { phi: 0.72, theta: 0.45, near: 0.9 };

type V3 = [number, number, number];
/** `shade` : la face reçoit moins de lumière. */
export interface Face { points: string; matter: Matter | 'top' | 'floor'; shade: boolean }

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** Le niveau dans une image de `w` sur `h` : le sol, puis les volumes, du plus loin au plus près. */
export function waiting(plan: PlanScene, levels: View['document']['floors'], w: number, h: number): { ground: Face[]; volumes: Face[] } {
  const built = house(plan, false, fromBelow(levels, plan.floor)), { x0, y0, x1, y1 } = built.box;
  if (!(w > 0 && h > 0)) return { ground: [], volumes: [] };
  // La caméra de `frameBox`, en centimètres.
  const radius = Math.max(150, Math.hypot(x1 - x0, y1 - y0, CEILING) / 2);
  const half = (FOV * Math.PI) / 360, wide = Math.atan((Math.tan(half) * w) / h);
  const far = (radius / Math.sin(Math.min(half, wide))) * WHOLE.near;
  const sp = Math.sin(WHOLE.phi), cp = Math.cos(WHOLE.phi), st = Math.sin(WHOLE.theta), ct = Math.cos(WHOLE.theta);
  const back: V3 = [sp * st, cp, sp * ct], right: V3 = [ct, 0, -st], up: V3 = [-cp * st, sp, -cp * ct];
  const eye: V3 = [(x0 + x1) / 2 + back[0] * far, 100 + back[1] * far, (y0 + y1) / 2 + back[2] * far];
  const zoom = h / 2 / Math.tan(half);
  const project = (p: V3) => {
    const v: V3 = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]], depth = Math.max(1, -dot(v, back));
    return `${(w / 2 + (dot(v, right) * zoom) / depth).toFixed(1)},${(h / 2 - (dot(v, up) * zoom) / depth).toFixed(1)}`;
  };
  const flat = (points: V3[]) => points.map(project).join(' ');
  const ground = built.floors.flatMap((f) => cut(f.rects, built.wells)).map(([a, b, c, d]): Face => ({ points: flat([[a, 0, b], [c, 0, b], [c, 0, d], [a, 0, d]]), matter: 'floor', shade: false }));
  const volumes: (Face & { far: number })[] = [];
  const add = (points: V3[], matter: Face['matter'], shade: boolean) => {
    const mid = [0, 1, 2].map((i) => points.reduce((n, p) => n + p[i], 0) / points.length - eye[i]);
    volumes.push({ points: flat(points), matter, shade, far: Math.hypot(...mid) });
  };
  for (const p of built.prisms) {
    if (p.y1 <= 0) continue;
    const n = p.poly.length, low = p.poly.map((_, i) => p.y0 + (p.slope?.[i] ?? 0)), high = p.poly.map((_, i) => p.y1 + (p.slope?.[i] ?? 0));
    const cx = p.poly.reduce((s, c) => s + c[0], 0) / n, cy = p.poly.reduce((s, c) => s + c[1], 0) / n;
    p.poly.forEach(([ax, ay], i) => {
      const j = (i + 1) % n, [bx, by] = p.poly[j];
      let nx = by - ay, ny = ax - bx;
      if (nx * (ax - cx) + ny * (ay - cy) < 0) { nx = -nx; ny = -ny; }
      // Seules les faces tournées vers l'œil se voient.
      if (nx * (eye[0] - ax) + ny * (eye[2] - ay) <= 0) return;
      add([[ax, low[i], ay], [bx, low[j], by], [bx, high[j], by], [ax, high[i], ay]], p.matter, Math.abs(nx) > Math.abs(ny));
    });
    add(p.poly.map(([x, y], i): V3 => [x, high[i], y]), p.matter === 'wall' && p.y1 >= CEILING ? 'top' : p.matter, false);
  }
  return { ground, volumes: volumes.sort((a, b) => b.far - a.far).map(({ points, matter, shade }) => ({ points, matter, shade })) };
}
