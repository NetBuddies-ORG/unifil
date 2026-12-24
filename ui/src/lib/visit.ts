// La visite de l'intérieur (docs/adr/0053-vue-3d.md) : où se tenir dans chaque pièce, à hauteur d'yeux, et par où passer
// à la suivante. Calcul pur, sur les volumes de `house.ts` : rien n'est enregistré, et l'utilisateur ne règle rien.
import type { OpeningView, Room as RoomName, WallView } from './core.gen';
import { endOf, heightOn, inside, passages, ramp, roomBox, type Box, type Floor, type House, type Link, type Prism, type Ramp, type XY } from './house';

/** Hauteur des yeux, en centimètres. */
export const EYE = 160;
/** Un endroit où se tenir. `look` : la direction la plus dégagée, en radians (0 vers la droite du plan, puis vers le bas). */
export interface Spot { room: number; x: number; y: number; look: number; /** Jusqu'où l'on voit, tout autour, dans l'ordre de `look`. */ rays: number[] }
/** Un passage vers un autre endroit. `door` : on passe par là ; absent, on y va tout droit. */
export interface Way { to: number; door?: XY }
export interface Visit { /** Ce qu'on ne traverse pas en marchant. */ blocks: XY[][]; /** Un mur coupe-t-il la ligne droite entre deux points ? */ sees: (a: XY, b: XY) => boolean; spots: Spot[]; /** Les passages de chaque endroit, dans le même ordre. */ ways: Way[][]; /** Les sols, y compris ceux des couloirs sans nom (`room` négatif). */ floors: Floor[] }

type Room = Pick<RoomName, 'id' | 'name' | 'x' | 'y'>;
const RAYS = 24, FAR = 700, REACH = 320, MOST = 4;

/** Où regarder en arrivant par une porte : devant soi si c'est dégagé, sinon au plus près, là où l'on voit quelque chose. */
export function heading(spot: Spot, ahead: number): number {
  let best = -1, look = spot.look;
  spot.rays.forEach((_, i) => {
    const a = (i * 2 * Math.PI) / spot.rays.length, near = [-2, -1, 0, 1, 2].map((j) => Math.min(400, spot.rays[(i + j + spot.rays.length) % spot.rays.length]));
    const score = near.reduce((s, v) => s + v, 0) * (1.6 + Math.cos(a - ahead));
    if (score > best) { best = score; look = a; }
  });
  return look;
}

/** Le bord le plus proche d'un contour convexe : à quelle distance (0 dedans), et de quel côté s'en écarter. */
function nearest(poly: XY[], x: number, y: number): { d: number; nx: number; ny: number } {
  let best = { d: Infinity, nx: 0, ny: 0 }, left = false, right = false;
  poly.forEach(([ax, ay], i) => {
    const [bx, by] = poly[(i + 1) % poly.length], dx = bx - ax, dy = by - ay, side = dx * (y - ay) - dy * (x - ax);
    if (side > 0) left = true; else if (side < 0) right = true;
    const k = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
    const ox = x - ax - k * dx, oy = y - ay - k * dy, d = Math.hypot(ox, oy);
    if (d < best.d) best = { d, nx: d ? ox / d : 0, ny: d ? oy / d : 0 };
  });
  return left && right ? best : { d: 0, nx: 0, ny: 0 };
}
const gap = (poly: XY[], x: number, y: number) => nearest(poly, x, y).d;

/** La place que prend un marcheur, de son centre à son épaule (cm). */
const BODY = 20;
/** Un pas, sans entrer dans rien : contre un mur, on glisse le long. Parti d'un endroit trop étroit, on en sort toujours. */
export function stride(blocks: XY[][], [x, y]: XY, dx: number, dy: number, wide = BODY): XY {
  const n = Math.max(1, Math.ceil(Math.hypot(dx, dy) / 8));
  const room = (px: number, py: number) => blocks.reduce((least, b) => Math.min(least, gap(b, px, py)), wide);
  let free = room(x, y);
  for (let i = 0; i < n; i++) {
    const body = Math.min(wide, Math.max(free, 1));
    let px = x + dx / n, py = y + dy / n;
    for (let pass = 0; pass < 4; pass++) for (const b of blocks) {
      const at = nearest(b, px, py);
      if (at.d > 0 && at.d < body) { px += at.nx * (body - at.d); py += at.ny * (body - at.d); }
    }
    const left = room(px, py);
    if (left < body - 0.5 && left < free + 0.01 && free > 0) break;
    x = px; y = py; free = left;
  }
  return [x, y];
}

/** Un escalier à prendre, vu du niveau où l'on est : par où l'on y entre, et ce qui arrête le marcheur sur les marches. */
export interface Climb { link: Link; ramp: Ramp; /** Où se tenir avant de le prendre ou après en être sorti. */ start: XY; /** Vers l'escalier (radians). */ facing: number; /** Devant sa première marche, d'ici. */ mouth: XY[]; blocks: XY[][]; /** La place d'un marcheur sur ses marches. */ wide: number }
/** On change de niveau quand les yeux arrivent au plafond en montant, un peu plus bas en descendant : jamais d'aller-retour au même endroit. */
export const CROSS = { up: 85, down: 70 };
export function climb(link: Link, stair: Parameters<typeof ramp>[0], tour: Visit): Climb {
  const r = ramp(stair), { line, at, out } = endOf(r, link.dir === 'up' ? 'foot' : 'top');
  const free = (p: XY) => tour.blocks.every((b) => gap(b, p[0], p[1]) >= 18) && tour.sees(at, p);
  const ahead = (d: number): XY => [at[0] + out[0] * d, at[1] + out[1] * d];
  const near = tour.spots.length ? tour.spots.reduce((a, b) => (Math.hypot(b.x - at[0], b.y - at[1]) < Math.hypot(a.x - at[0], a.y - at[1]) ? b : a)) : null;
  const start = [45, 60, 35, 75, 25].map(ahead).find(free) ?? (near ? [near.x, near.y] : ahead(45));
  const [a, b] = line, own = (p: XY[]) => heightOn(r, [p.reduce((s, c) => s + c[0], 0) / p.length, p.reduce((s, c) => s + c[1], 0) / p.length]) !== null;
  return {
    link, ramp: r, start, facing: Math.atan2(-out[1], -out[0]), wide: Math.max(3, Math.min(BODY, r.width / 2 - 4)),
    mouth: [a, b, [b[0] + out[0] * 35, b[1] + out[1] * 35], [a[0] + out[0] * 35, a[1] + out[1] * 35]],
    // Ses propres marches ne l'arrêtent plus ; ses côtés, si.
    blocks: [...tour.blocks.filter((p) => !own(p)), ...r.sides],
  };
}
/** Est-on devant l'escalier, en allant vers lui ? */
export const entering = (c: Climb, x: number, y: number, vx: number, vy: number) => !c.link.hidden && gap(c.mouth, x, y) === 0 && vx * Math.cos(c.facing) + vy * Math.sin(c.facing) > 1;

/** Jusqu'où porte le regard depuis un point, dans une direction, avant le premier de ces contours. */
function sight(polys: XY[][], x: number, y: number, dx: number, dy: number, far: number): number {
  for (const poly of polys) for (let i = 0; i < poly.length; i++) {
    const [ax, ay] = poly[i], [bx, by] = poly[(i + 1) % poly.length], ex = bx - ax, ey = by - ay, det = ex * dy - ey * dx;
    if (Math.abs(det) < 1e-9) continue;
    const rx = ax - x, ry = ay - y, t = (ex * ry - ey * rx) / det, u = (dx * ry - dy * rx) / det;
    if (t > 0.01 && t < far && u >= 0 && u <= 1) far = t;
  }
  return far;
}

/** Les places d'une pièce, espacées de `step` : celles de son sol ou, si rien ne la ferme, autour de son nom. */
function places(rects: Floor['rects'], step: number): XY[] {
  const x0 = Math.min(...rects.map((r) => r[0])), y0 = Math.min(...rects.map((r) => r[1]));
  const x1 = Math.max(...rects.map((r) => r[2])), y1 = Math.max(...rects.map((r) => r[3])), out: XY[] = [];
  for (let y = y0 + step / 2; y < y1; y += step) for (let x = x0 + step / 2; x < x1; x += step) if (inside(rects, [x, y])) out.push([x, y]);
  return out;
}

/** L'endroit de la visite dont dépend un marcheur : le plus proche dans la pièce où il est, sinon le plus proche de tous. */
export function nearSpot({ spots, floors }: Visit, x: number, y: number): number {
  const here = floors.find((f) => inside(f.rects, [x, y]))?.room, far = (s: Spot) => Math.hypot(s.x - x, s.y - y) + (here === undefined || s.room === here ? 0 : 1e6);
  return spots.reduce((best, s, i) => (far(s) < far(spots[best]) ? i : best), 0);
}

export function visit(house: Pick<House, 'prisms' | 'things' | 'floors' | 'passages' | 'wells'>, plan: { rooms: Room[]; walls: WallView[]; openings: OpeningView[] }): Visit {
  const { rooms, walls } = plan;
  if (!rooms.length) return { blocks: [], sees: () => true, spots: [], ways: [], floors: house.floors };
  // Ce qui barre le passage, et ce qui barre la vue. Un linteau, au-dessus de la tête, ne fait ni l'un ni l'autre.
  const trim = (p: Prism) => p.matter === 'frame' || p.matter === 'metal' || p.matter === 'rail' || p.matter === 'mirror';
  const solid = house.prisms.filter((p) => !trim(p) && p.y0 < 180 && p.y1 > 7).map((p) => p.poly).concat(house.wells);
  // Un appareil (60 cm de côté) masque vite toute l'image : on s'en tient plus loin que d'un mur.
  for (const t of house.things) if (t.height === 0) solid.push([[t.x - 60, t.y - 60], [t.x + 60, t.y - 60], [t.x + 60, t.y + 60], [t.x - 60, t.y + 60]]);
  const tall = (p: Prism) => !trim(p) && p.y0 < EYE && p.y1 > EYE;
  const screen = house.prisms.filter(tall).map((p) => p.poly);
  // Une porte ne cache pas la pièce où elle mène : on l'ouvre.
  const masonry = house.prisms.filter((p) => tall(p) && (p.matter === 'wall' || p.matter === 'glass')).map((p) => p.poly);
  const sees = ([ax, ay]: XY, [bx, by]: XY, walls = masonry) => { const d = Math.hypot(bx - ax, by - ay); return d < 1 || sight(walls, ax, ay, (bx - ax) / d, (by - ay) / d, d) >= d - 0.5; };

  const { floors: all, halls, doors } = house.passages ?? passages(plan, house.floors);

  // En marchant, on passe d'une pièce à l'autre ; une porte qui donne dehors reste fermée, comme celle du garage (`y0` à 0).
  const blocks = [
    // On ne descend pas à l'autre niveau : la cage d'escalier arrête le marcheur.
    ...house.wells,
    ...house.prisms.filter((p) => !trim(p) && ((p.matter !== 'leaf' && p.matter !== 'front') || p.y0 === 0) && p.y0 < 150 && p.y1 > 15).map((p) => p.poly),
    ...house.things.filter((t) => t.height === 0).map((t): XY[] => [[t.x - 28, t.y - 28], [t.x + 28, t.y - 28], [t.x + 28, t.y + 28], [t.x - 28, t.y + 28]]),
    ...doors.filter((d) => d.shut).map((d): XY[] => {
      const [[ax, ay], [bx, by]] = d.line, l = Math.hypot(bx - ax, by - ay) || 1, nx = (-(by - ay) / l) * 2, ny = ((bx - ax) / l) * 2;
      return [[ax - nx, ay - ny], [bx - nx, by - ny], [bx + nx, by + ny], [ax + nx, ay + ny]];
    }),
  ];

  const spots: Spot[] = [];
  for (const room of [...rooms, ...halls]) {
    const floor = all.find((f) => f.room === room.id);
    let rects = floor?.rects;
    if (!rects) { const b: Box = roomBox(room, walls); rects = [[b.x0, b.y0, b.x1 + 1, b.y1 + 1]]; }
    const area = rects.reduce((sum, [x0, y0, x1, y1]) => sum + (x1 - x0) * (y1 - y0), 0);
    let free = places(rects, Math.max(12, Math.sqrt(area / 500)));
    if (!floor) { const near = free.filter((p) => sees([room.x, room.y], p)); if (near.length) free = near; }
    if (!free.length) free = [[room.x, room.y]];
    const cells = free.map(([x, y]) => ({ x, y, room: solid.reduce((least, poly) => Math.min(least, gap(poly, x, y)), 200) }));
    const widest = cells.reduce((a, b) => Math.max(a, b.room), 0), enough = Math.min(45, widest * 0.7);
    const wide = cells.filter((c) => c.room >= enough), skip = Math.ceil(wide.length / 120);
    // Dans un espace ouvert, on regarde d'abord la pièce demandée, pas la voisine.
    const own = (x: number, y: number, dx: number, dy: number, far: number) => { let d = 0; while (d < far && inside(rects!, [x + dx * (d + 30), y + dy * (d + 30)])) d += 30; return Math.min(d, far); };
    const good = wide.filter((_, i) => i % skip === 0).map((c) => {
      const rays = Array.from({ length: RAYS }, (_, i) => { const dx = Math.cos((i * 2 * Math.PI) / RAYS), dy = Math.sin((i * 2 * Math.PI) / RAYS); return own(c.x, c.y, dx, dy, sight(screen, c.x, c.y, dx, dy, FAR)); });
      let view = 0, look = 0;
      // Cinq rayons de 15° : à peu près ce que montre l'écran.
      for (let i = 0; i < RAYS; i++) { let sum = 0; for (let j = -2; j <= 2; j++) sum += rays[(i + j + RAYS) % RAYS]; if (sum > view) { view = sum; look = (i * 2 * Math.PI) / RAYS; } }
      return { ...c, view, look, rays };
    });
    // La première place voit le plus de la pièce ; les suivantes, au plus loin des autres, seulement dans une grande.
    const kept = [good.reduce((a, b) => (b.view > a.view ? b : a))];
    const away = (c: XY) => kept.reduce((least, k) => Math.min(least, Math.hypot(k.x - c[0], k.y - c[1])), Infinity);
    while (kept.length < MOST) {
      const next = good.reduce((a, b) => (away([b.x, b.y]) > away([a.x, a.y]) ? b : a));
      if (away([next.x, next.y]) < REACH) break;
      kept.push(next);
    }
    for (const k of kept) spots.push({ room: room.id, x: k.x, y: k.y, look: k.look, rays: k.rays });
  }

  const ways: Way[][] = spots.map(() => []);
  const of = (room: number) => spots.flatMap((s, i) => (s.room === room ? [i] : []));
  const closest = (list: number[], [x, y]: XY) => list.reduce((a, b) => (Math.hypot(spots[b].x - x, spots[b].y - y) < Math.hypot(spots[a].x - x, spots[a].y - y) ? b : a));
  const joined = new Set<string>();
  for (const { at, sides } of doors) {
    const ends = sides.map((s) => all.find((f) => inside(f.rects, s))?.room);
    if (ends[0] === undefined || ends[1] === undefined || ends[0] === ends[1]) continue;
    joined.add(ends[0] + ':' + ends[1]).add(ends[1] + ':' + ends[0]);
    for (const k of [0, 1]) {
      const here = of(ends[k]!), to = closest(of(ends[1 - k]!), at), seen = here.filter((i) => sees([spots[i].x, spots[i].y], sides[k]));
      for (const i of seen.length ? seen : [closest(here, at)]) ways[i].push({ to, door: at });
    }
  }
  // Sans porte entre deux pièces : un espace ouvert. À travers une porte, on passe par elle.
  const shut = [...masonry, ...doors.map((d) => d.line)];
  spots.forEach((a, i) => spots.forEach((b, j) => {
    if (i === j || joined.has(a.room + ':' + b.room)) return;
    if (a.room === b.room || (Math.hypot(a.x - b.x, a.y - b.y) < FAR && sees([a.x, a.y], [b.x, b.y], shut))) ways[i].push({ to: j });
  }));
  return { blocks, sees, spots, ways, floors: all };
}
