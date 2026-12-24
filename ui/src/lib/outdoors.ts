// Les abords du logement dans la vue 3D (docs/adr/0053-vue-3d.md) : un décor déduit des murs et des portes, jamais une
// donnée. Calcul pur, sans WebGL ni hasard : le même plan donne toujours le même jardin. Il n'invente aucun appareil.
import { inside, type Box, type Floor, type House, type XY } from './house';
import type { PlanScene } from './core.gen';

/** Une dalle ou une allée : `poly[0]`–`poly[1]` contre la maison, le reste au loin. `fade` : elle se perd dans la pelouse. */
export interface Paving { poly: XY[]; fade: boolean }
/** `height` en centimètres ; `turn` en radians ; `look` : l'espèce, d'une place à l'autre jamais la même. */
export interface Plant { kind: 'tree' | 'bush'; x: number; y: number; height: number; turn: number; look: number }
/** Du mobilier de jardin : un modèle de `models3d.gen.json`, posé au sol, son avant tourné vers `turn` (radians). */
export interface Decor { model: 'garden_table' | 'garden_chair' | 'planter' | 'mailbox'; x: number; y: number; turn: number }
export interface Hedge { x: number; y: number; length: number; /** Le long de x, sinon de y. */ flat: boolean }
export interface Outdoors { /** L'emprise : la maison et ce qui est posé dehors. */ box: Box; /** Ce qui est dedans, murs compris : pas de pelouse. */ indoors: Floor['rects']; gravel: XY[][]; paving: Paving[]; /** Des massifs de fleurs, plus bas que l'appui des fenêtres. */ beds: XY[][]; plants: Plant[]; decor: Decor[]; hedges: Hedge[] }

const plain = (name: string) => name.trim().toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
/** Le nom d'un niveau est libre : sans nom, c'est le rez-de-chaussée ; dans le doute, pas de jardin au pied d'un étage. */
export function onGround(name: string, levels: number): boolean {
  const n = plain(name);
  if (!n || /\brez\b|\brdc\b|r\+0|^0$|gelijkvloers|begane|erdgeschoss|^eg$|parterre|ground|garage/.test(n)) return true;
  return levels === 1 && !/etage|verdieping|obergeschoss|cave|sous-sol|kelder|keller|souterrain|grenier|comble|zolder|dach|appart|studio|flat|wohnung|[1-9]/.test(n);
}

/** Du mur au bord du jardin ; la hauteur d'une haie et son épaisseur (cm). */
export const YARD = 500, HEDGE = { height: 105, depth: 60 };
const STRIP = 45, HEDGE_AT = 420;
const ENTRY = /hall|entree|inkom|vestibule|eingang|flur|diele/, OPEN_AIR = /terras|jardin|\btuin|garten|cour\b|carport|abri|patio|exterieur|buiten|allee|oprit/;

/** La distance d'un point à un contour convexe ; 0 dedans. */
function apart([x, y]: XY, poly: XY[]): number {
  let far = Infinity, left = false, right = false;
  poly.forEach(([ax, ay], i) => {
    const [bx, by] = poly[(i + 1) % poly.length], dx = bx - ax, dy = by - ay, side = dx * (y - ay) - dy * (x - ax);
    if (side > 0) left = true; else if (side < 0) right = true;
    const k = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
    far = Math.min(far, Math.hypot(x - ax - k * dx, y - ay - k * dy));
  });
  return left && right ? far : 0;
}

/** `null` : les murs ne ferment pas la maison, on ne sait pas où est dehors. */
export function outdoors(plan: Pick<PlanScene, 'walls' | 'openings' | 'rooms'>, built: Pick<House, 'prisms' | 'things' | 'floors'>): Outdoors | null {
  const { walls } = plan;
  if (walls.length < 3) return null;
  // Ni les vantaux ni leur position : ils changent pendant la visite, le jardin non.
  const solid = built.prisms.filter((p) => p.matter === 'furniture' || p.matter === 'stair' || (p.matter === 'wall' && p.y0 === 0));
  const box: Box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const [x, y] of [...solid.flatMap((p) => p.poly), ...built.things.map((t): XY => [t.x, t.y])]) {
    box.x0 = Math.min(box.x0, x); box.x1 = Math.max(box.x1, x); box.y0 = Math.min(box.y0, y); box.y1 = Math.max(box.y1, y);
  }

  // Dehors : ce qu'on atteint depuis le coin de la feuille sans traverser un mur ni une ouverture.
  const cell = Math.max(5, Math.max(box.x1 - box.x0, box.y1 - box.y0) / 400), left = box.x0 - 4 * cell, top = box.y0 - 4 * cell;
  const cols = Math.ceil((box.x1 - left) / cell) + 4, rows = Math.ceil((box.y1 - top) / cell) + 4, FREE = 0, WALL = 1, OUT = 2;
  const grid = new Uint8Array(cols * rows);
  for (const w of walls) {
    const reach = Math.max(w.thickness_cm / 2, cell * 0.75), dx = w.x2 - w.x1, dy = w.y2 - w.y1, len2 = dx * dx + dy * dy || 1;
    const span = (a: number, b: number, from: number, n: number) => [Math.max(0, Math.floor((Math.min(a, b) - reach - from) / cell)), Math.min(n - 1, Math.ceil((Math.max(a, b) + reach - from) / cell))];
    const [c0, c1] = span(w.x1, w.x2, left, cols), [r0, r1] = span(w.y1, w.y2, top, rows);
    for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) {
      const x = left + (c + 0.5) * cell - w.x1, y = top + (r + 0.5) * cell - w.y1, k = Math.min(1, Math.max(0, (x * dx + y * dy) / len2));
      if (Math.hypot(x - k * dx, y - k * dy) <= reach) grid[r * cols + c] = WALL;
    }
  }
  const queue = [0];
  grid[0] = OUT;
  for (let q = 0; q < queue.length; q++) {
    const at = queue[q], c = at % cols;
    for (const to of [c > 0 ? at - 1 : -1, c < cols - 1 ? at + 1 : -1, at - cols, at + cols]) {
      if (to >= 0 && to < grid.length && grid[to] === FREE) { grid[to] = OUT; queue.push(to); }
    }
  }
  const outside = ([x, y]: XY) => { const c = Math.floor((x - left) / cell), r = Math.floor((y - top) / cell); return c < 0 || r < 0 || c >= cols || r >= rows || grid[r * cols + c] === OUT; };
  if (!grid.includes(FREE) || plan.rooms.some((r) => outside([r.x, r.y]) && !OPEN_AIR.test(plain(r.name)))) return null;

  // Une case de plus, sous les murs : pas d'herbe au ras d'une pièce.
  const free = (c: number, r: number) => c >= 0 && r >= 0 && c < cols && r < rows && grid[r * cols + c] === FREE;
  const indoors: Floor['rects'] = [];
  let above = new Map<string, Floor['rects'][number]>();
  for (let r = 0; r < rows; r++) {
    const here = new Map<string, Floor['rects'][number]>(), own = (c: number) => free(c, r) || (grid[r * cols + c] === WALL && (free(c - 1, r) || free(c + 1, r) || free(c, r - 1) || free(c, r + 1)));
    for (let c = 0; c < cols; c++) {
      const from = c;
      while (c < cols && own(c)) c++;
      if (c === from) continue;
      const key = from + ':' + c, y1 = top + (r + 1) * cell;
      let part = above.get(key);
      if (part) part[3] = y1;
      else { part = [left + from * cell, y1 - cell, left + c * cell, y1]; indoors.push(part); }
      here.set(key, part);
    }
    above = here;
  }

  // Les ouvertures qui donnent dehors : leur milieu, sur la face du mur, et la direction du jardin.
  const doors = plan.openings.flatMap((o) => {
    const w = walls.find((w) => w.id === o.wall), len = w ? Math.hypot(w.x2 - w.x1, w.y2 - w.y1) : 0;
    if (!w || len < 1) return [];
    const ux = (w.x2 - w.x1) / len, uy = (w.y2 - w.y1) / len, d = o.at + o.width_cm / 2, half = w.thickness_cm / 2;
    const side = (k: number): XY => [w.x1 + ux * d - uy * k, w.y1 + uy * d + ux * k], a = outside(side(half + 25)), b = outside(side(-half - 25));
    if (a === b) return [];
    const s = a ? 1 : -1, [x, y] = side(half * s), back = side(-(half + 25) * s), floor = built.floors.find((f) => inside(f.rects, back));
    return [{ kind: o.kind, x, y, nx: -uy * s, ny: ux * s, half: o.width_cm / 2, behind: plan.rooms.find((r) => r.id === floor?.room)?.name ?? '' }];
  });
  type Door = (typeof doors)[number];
  /** Un point devant une porte : `out` cm vers le jardin, `along` cm sur le côté. */
  const front = (d: Door, out: number, along: number): XY => [d.x + d.nx * out - d.ny * along, d.y + d.ny * out + d.nx * along];
  /** Jusqu'où aller tout droit : au bord du jardin (`whole`), ou devant le premier mur. */
  const clear = (d: Door, half: number) => {
    for (let out = 15; ; out += 10) {
      const [x, y] = front(d, out, 0);
      if (x < box.x0 - YARD || x > box.x1 + YARD || y < box.y0 - YARD || y > box.y1 + YARD) return { out, whole: true };
      if (![-half, 0, half].every((k) => outside(front(d, out, k)))) return { out: out - 15, whole: false };
    }
  };
  const paving: Paving[] = [], access: Door[] = [];
  const decor: Decor[] = [];
  const lay = (d: Door, half: number, from: number, to: number, fade = false, left = -half, right = half) => paving.push({ poly: [front(d, from, left), front(d, from, right), front(d, to, right), front(d, to, left)], fade });
  const put = (model: Decor['model'], d: Door, out: number, along: number, turn = 0) => { const [x, y] = front(d, out, along); decor.push({ model, x, y, turn: Math.atan2(d.nx, d.ny) + turn }); };
  /** Ce qui est posé dans le jardin ; ce qui tient au mur ne gêne pas une terrasse. */
  const standing = built.things.filter((t) => solid.every((o) => o.matter !== 'wall' || apart([t.x, t.y], o.poly) > 45));
  /** Une terrasse meublée, à côté du passage : la porte et sa vue restent libres. */
  const terrace = (d: Door, deep: number): boolean => {
    const near = d.half + 55, wide = near + 240;
    for (const s of [1, -1]) {
      let open = deep >= 280;
      for (let out = 20; out <= deep && open; out += 25) for (let k = -near; k <= wide && open; k += 25) {
        const p = front(d, out, k * s);
        open = outside(p) && solid.every((o) => apart(p, o.poly) >= 15) && standing.every((t) => Math.hypot(t.x - p[0], t.y - p[1]) >= 45);
      }
      if (!open) continue;
      lay(d, 0, -2, deep, false, s > 0 ? -near : -wide, s > 0 ? wide : near);
      const at = s * (near + 115);
      put('garden_table', d, 165, at);
      for (const k of [-40, 40]) { put('garden_chair', d, 100, at + k); put('garden_chair', d, 230, at + k, Math.PI); }
      put('planter', d, deep - 32, s * (wide - 32)); put('planter', d, deep - 32, -s * (near - 32));
      return true;
    }
    return false;
  };
  const walk = doors.filter((d) => d.kind === 'door' || d.kind === 'double_door'), entry = walk.find((d) => ENTRY.test(plain(d.behind))) ?? walk[0];
  for (const d of doors) {
    if (d.kind === 'window') continue;
    const garage = d.kind === 'garage', way = clear(d, d.half);
    if (way.out < 40) continue;
    if (garage) { lay(d, d.half + 10, -2, way.out, way.whole); if (way.whole) access.push(d); continue; }
    const patio = d.kind === 'bay_window' || d.kind === 'sliding_door';
    // Une seule terrasse a des meubles.
    if (patio && !decor.length && terrace(d, Math.min(way.out, 310))) continue;
    const slab = Math.min(way.out, patio ? 250 : 130);
    lay(d, d.half + 30, -2, slab);
    // Une seule allée, celle de l'entrée : les autres portes donnent sur le jardin.
    if (d === entry && way.whole) { access.push(d); lay(d, Math.min(60, d.half), slab, way.out, true); }
  }

  const gravel = walls.flatMap((w): XY[][] => {
    const len = Math.hypot(w.x2 - w.x1, w.y2 - w.y1);
    if (len < 1) return [];
    const ux = (w.x2 - w.x1) / len, uy = (w.y2 - w.y1) / len, half = w.thickness_cm / 2, side = half + STRIP;
    const at = (d: number, k: number): XY => [w.x1 + ux * d - uy * k, w.y1 + uy * d + ux * k];
    // Un mur entre deux pièces n'en a pas.
    let open = false;
    for (let d = 0; d <= len && !open; d += 20) open = outside(at(d, half + 15)) || outside(at(d, -half - 15));
    return open ? [[at(-side, -side), at(len + side, -side), at(len + side, side), at(-side, side)]] : [];
  });

  /** Rien à moins de `r` cm : ni mur, ni meuble, ni appareil, ni dalle. */
  const room = (p: XY, r: number) => outside(p) && built.things.every((t) => Math.hypot(t.x - p[0], t.y - p[1]) >= r + 30) && decor.every((t) => Math.hypot(t.x - p[0], t.y - p[1]) >= r + 30) && paving.every((s) => apart(p, s.poly) >= r) && solid.every((s) => apart(p, s.poly) >= r);
  /** Devant une ouverture, jusqu'à `depth` : on garde la vue et le passage. */
  const seen = ([x, y]: XY, margin: number, depth: number) => doors.some((d) => { const dx = x - d.x, dy = y - d.y, out = dx * d.nx + dy * d.ny; return out > -10 && out < depth && Math.abs(dy * d.nx - dx * d.ny) < d.half + margin; });

  // La boîte aux lettres, au bout de l'allée de l'entrée.
  const way = access.find((d) => d === entry);
  if (way) {
    const out = clear(way, way.half).out - 190, side = Math.min(60, way.half) + 45;
    for (const s of [1, -1]) if (room(front(way, out, side * s), 25)) { put('mailbox', way, out, side * s); break; }
  }
  // Des massifs sous les fenêtres, là où rien n'est accroché ni posé.
  const beds: XY[][] = [];
  for (const d of doors) {
    if (d.kind !== 'window') continue;
    const n = Math.max(1, Math.round((2 * d.half + 60) / 25)), each = (2 * d.half + 60) / n, start = -d.half - 30;
    const good = (i: number) => [20, 55].every((out) => { const p = front(d, out, start + (i + 0.5) * each); return outside(p) && built.things.every((t) => Math.hypot(t.x - p[0], t.y - p[1]) >= 45) && paving.every((s) => apart(p, s.poly) >= 25) && solid.every((o) => apart(p, o.poly) >= 15); });
    let best = [0, 0];
    for (let i = 0; i < n; i++) { const from = i; while (i < n && good(i)) i++; if (i - from > best[1] - best[0]) best = [from, i]; }
    const [a, b] = best.map((i) => start + i * each);
    if (b - a >= 90) beds.push([front(d, 6, a), front(d, 6, b), front(d, 62, b), front(d, 62, a)]);
  }

  const plants: Plant[] = [], mx = (box.x0 + box.x1) / 2, my = (box.y0 + box.y1) / 2, off = 265;
  const spots: XY[] = [[box.x1 + off, box.y0 - off], [box.x0 - off, box.y1 + off], [box.x0 - off, box.y0 - off], [box.x1 + off, box.y1 + off], [box.x0 - off, my], [box.x1 + off, my], [mx, box.y0 - off], [mx, box.y1 + off]];
  spots.forEach((p, i) => {
    if (plants.length < 5 && room(p, 130) && !seen(p, 140, 700) && plants.every((o) => Math.hypot(o.x - p[0], o.y - p[1]) > 450)) plants.push({ kind: 'tree', x: p[0], y: p[1], height: 340 + ((i * 37) % 4) * 30, turn: i * 2.1, look: plants.length % 3 });
  });
  const bushes: Plant[] = [];
  for (const w of walls) {
    const len = Math.hypot(w.x2 - w.x1, w.y2 - w.y1), ux = (w.x2 - w.x1) / (len || 1), uy = (w.y2 - w.y1) / (len || 1);
    for (const s of [1, -1]) for (let d = 70; d <= len - 70; d += 120) {
      const k = (w.thickness_cm / 2 + 42) * s, p: XY = [w.x1 + ux * d - uy * k, w.y1 + uy * d + ux * k], i = bushes.length;
      if (room(p, 36) && !seen(p, 60, 150) && bushes.every((o) => Math.hypot(o.x - p[0], o.y - p[1]) > 90)) bushes.push({ kind: 'bush', x: p[0], y: p[1], height: 52 + ((i * 29) % 3) * 9, turn: i * 1.7, look: i % 3 });
    }
  }
  // Une douzaine au plus, réparties tout autour.
  for (let i = 0; i < bushes.length; i += Math.max(1, bushes.length / 12)) plants.push(bushes[Math.floor(i)]);

  // Une haie au bord du jardin, sauf du côté par où l'on arrive.
  const hedges: Hedge[] = [];
  for (const [nx, ny] of [[0, -1], [1, 0], [0, 1], [-1, 0]]) {
    if (access.some((d) => d.nx * nx + d.ny * ny > 0.7)) continue;
    const flat = nx === 0, from = (flat ? box.x0 : box.y0) - HEDGE_AT, to = (flat ? box.x1 : box.y1) + HEDGE_AT;
    const line = flat ? (ny < 0 ? box.y0 : box.y1) + ny * HEDGE_AT : (nx < 0 ? box.x0 : box.x1) + nx * HEDGE_AT;
    const n = Math.floor((to - from) / 60), each = (to - from) / n;
    for (let i = 0; i < n; i++) {
      const first = i;
      while (i < n && room(flat ? [from + (i + 0.5) * each, line] : [line, from + (i + 0.5) * each], 65)) i++;
      const mid = from + ((first + i) / 2) * each;
      if (i - first >= 3) hedges.push({ x: flat ? mid : line, y: flat ? line : mid, length: (i - first) * each, flat });
    }
  }
  return { box, indoors, gravel, paving, beds, plants, decor, hedges };
}
