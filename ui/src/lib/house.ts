// Le niveau dessiné, mis en volumes pour la vue 3D (docs/adr/0053-vue-3d.md). Calcul pur, sans WebGL : il lit la même
// scène que le plan (`PlanScene`) et ne garde rien. Prototype : si la vue est retenue, ce calcul passe dans le cœur.
// La hauteur d'un point vient du cœur (habituelle, ou réglée dans sa fiche) ; celles des murs, des ouvertures et des
// meubles, d'ici, sont des hauteurs d'usage, dites « indicatives » à l'écran.
import type { FurnitureView, ItemView, OpeningView, PlanScene, StairView, WallView } from './core.gen';

/** Un point du plan, en centimètres : x vers la droite, y vers le bas de la feuille. */
export type XY = [number, number];
export type Matter = 'wall' | 'glass' | 'leaf' | 'stair' | 'furniture';
/** Un volume droit : un contour convexe du plan, du bas `y0` au haut `y1` (cm). */
export interface Prism { poly: XY[]; y0: number; y1: number; matter: Matter; /** Le mur dont il fait partie : il s'efface avec lui. */ wall?: number }
/** Un point de l'installation : un modèle de `models3d.gen.json`, là où il se fixe, tourné vers (`nx`, `ny`). */
export interface Thing { id: number; model: string; x: number; y: number; height: number; nx: number; ny: number; count: number; label: string; name: string; /** Derrière une armoire ou une porte ouverte, sans que ce soit voulu. */ alert: boolean }
/** Un meuble, ou un morceau de meuble : un modèle posé au sol sur son centre, étiré à la taille du plan. */
export interface Piece { model: string; x: number; y: number; angle: number; sx: number; sz: number }
export type Flooring = 'wood' | 'tile' | 'concrete';
/** Le sol d'une pièce, en rectangles (cm), et son étendue. */
export interface Floor { room: number; flooring: Flooring; rects: [number, number, number, number][]; box: Box }
export interface Box { x0: number; y0: number; x1: number; y1: number }
export interface House { prisms: Prism[]; things: Thing[]; pieces: Piece[]; floors: Floor[]; box: { x0: number; y0: number; x1: number; y1: number } }

export const CEILING = 250;
const DOOR_TOP = 210;
const SILL = 90;
/** Écart entre deux prises d'un même socle. */
export const OUTLET_PITCH = 7.1;

/** Le modèle de chaque type de point ; un type absent devient un boîtier. Où il tient et à quelle hauteur : le cœur (`ItemView.stand`, `height`). */
const KINDS: Record<string, string> = {
  socket: 'socket',
  data_socket: 'data_socket', tv_socket: 'data_socket',
  light: 'light',
  spot: 'spot',
  fluorescent: 'tube', fluorescent_triple: 'tube', led_strip: 'tube',
  beacon: 'detector', alarm_detector: 'detector', camera: 'detector', control_detector: 'detector', control_detector_wide: 'detector', control_detector_narrow: 'detector',
  wall_light: 'wall_light', emergency_light: 'wall_light', emergency_block: 'wall_light', floodlight: 'wall_light', floodlight_narrow: 'wall_light', floodlight_wide: 'wall_light',
  washing_machine: 'washer', dryer: 'washer',
  dishwasher: 'appliance', appliance: 'appliance', pump: 'appliance', motor: 'appliance', heat_pump: 'appliance', battery: 'appliance', whirlpool: 'appliance',
  oven: 'oven', cooker: 'oven', hob: 'oven',
  fridge: 'fridge', freezer: 'fridge',
  storage_heater: 'heater', storage_heater_fan: 'heater', heater: 'heater',
  boiler: 'tank', water_heater: 'tank',
  hood: 'device', charger: 'device',
  smoke_detector: 'ceiling_detector', gas_detector: 'ceiling_detector', fan: 'ceiling_detector',
  intercom: 'wall_box', video_intercom: 'wall_box', door_panel: 'wall_box', alarm_keypad: 'wall_box', bell: 'wall_box', buzzer: 'wall_box', horn: 'wall_box', siren: 'wall_box', clock: 'wall_box', master_clock: 'wall_box', speaker: 'wall_box', junction_box: 'wall_box', opening_contact: 'wall_box', door_strike: 'wall_box', valve: 'wall_box',
  doorbell_button: 'pushbutton', control_pushbutton: 'pushbutton',
  control_switch: 'switch', control_pull: 'switch', control_two_way: 'switch', control_intermediate: 'switch', control_bipolar: 'switch',
  control_double: 'switch_double',
  control_dimmer: 'dimmer', control_dimmer_bipolar: 'dimmer',
};

const rect = (x0: number, y0: number, x1: number, y1: number): XY[] => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
/** Comme `placed_at` dans `plan.rs` : tourné de `angle` degrés dans le sens horaire, puis posé en (`x`, `y`). */
function placer(x: number, y: number, angle: number) {
  const a = (angle * Math.PI) / 180, cos = Math.cos(a), sin = Math.sin(a);
  return (poly: XY[]): XY[] => poly.map(([px, py]) => [x + px * cos - py * sin, y + px * sin + py * cos]);
}

function wallPrisms(wall: WallView, openings: OpeningView[]): Prism[] {
  const len = Math.hypot(wall.x2 - wall.x1, wall.y2 - wall.y1);
  if (len < 1) return [];
  const ux = (wall.x2 - wall.x1) / len, uy = (wall.y2 - wall.y1) / len, half = wall.thickness_cm / 2;
  const out: Prism[] = [];
  const piece = (a: number, b: number, y0: number, y1: number, matter: Matter = 'wall', h = half) => {
    if (b - a < 0.1 || y1 - y0 < 0.1) return;
    const at = (d: number, side: number): XY => [wall.x1 + ux * d - uy * side, wall.y1 + uy * d + ux * side];
    out.push({ poly: [at(a, -h), at(b, -h), at(b, h), at(a, h)], y0, y1, matter, wall: wall.id });
  };
  // Un demi-mur de plus à chaque bout, comme sur le plan : les angles se ferment.
  let from = -half;
  for (const o of openings.filter((o) => o.wall === wall.id).sort((a, b) => a.at - b.at)) {
    const a = Math.max(from, o.at), b = Math.min(len, o.at + o.width_cm);
    if (b <= a) continue;
    piece(from, a, 0, CEILING);
    piece(a, b, DOOR_TOP, CEILING);
    if (o.kind === 'window') piece(a, b, 0, SILL);
    if (o.kind === 'window' || o.kind === 'bay_window') piece(a, b, o.kind === 'window' ? SILL : 0, DOOR_TOP, 'glass', 1);
    else if (o.kind === 'garage') piece(a, b, 0, DOOR_TOP, 'leaf', 2);
    from = b;
  }
  piece(from, len + half, 0, CEILING);
  return out;
}

/** Les vantaux, là où le plan les dessine : après les deux montants (`plan.rs`, `opening_view`). */
const leaves = (o: OpeningView): Prism[] =>
  o.kind === 'door' || o.kind === 'double_door' || o.kind === 'sliding_door'
    ? o.lines.slice(2).filter((l) => l.length === 5).map((l) => ({ poly: l.slice(0, 4) as XY[], y0: 1, y1: DOOR_TOP - 2, matter: 'leaf' as const, wall: o.wall }))
    : [];

function stairPrisms(s: StairView): Prism[] {
  const put = placer(s.x, s.y, s.angle), w = s.width_cm;
  const steps: XY[][] = [];
  const count = (l: number) => (l > 0 ? Math.max(1, Math.round(l / STEP)) : 0);
  if (s.shape === 'straight') {
    const n = count(s.length_cm), d = s.length_cm / n;
    for (let i = 0; i < n; i++) steps.push(rect(-w / 2, s.length_cm / 2 - d * (i + 1), w / 2, s.length_cm / 2 - d * i));
  } else if (s.shape === 'spiral') {
    const r = w / 2, post = Math.max(6, w * 0.07), dir = s.mirror ? -1 : 1;
    const at = (radius: number, i: number): XY => { const a = ((90 + dir * i * 25) * Math.PI) / 180; return [radius * Math.cos(a), radius * Math.sin(a)]; };
    for (let i = 0; i < 12; i++) steps.push([at(post, i), at(r, i), at(r, i + 1), at(post, i + 1)]);
  } else {
    const l1 = s.length_cm, l2 = s.length2_cm, cw = w + l2, ch = l1 + w, sx = s.mirror ? -1 : 1;
    const local = (poly: XY[]): XY[] => poly.map(([x, y]) => [sx * (x - cw / 2), y - ch / 2]);
    const n1 = count(l1), n2 = count(l2), cut = w * (1 - Math.tan(Math.PI / 6));
    for (let i = 0; i < n1; i++) steps.push(local(rect(0, ch - (l1 / n1) * (i + 1), w, ch - (l1 / n1) * i)));
    if (s.shape === 'winder') steps.push(local([[w, w], [0, w], [0, cut]]), local([[w, w], [0, cut], [0, 0], [cut, 0]]), local([[w, w], [cut, 0], [w, 0]]));
    else steps.push(local(rect(0, 0, w, w)));
    for (let i = 0; i < n2; i++) steps.push(local(rect(w + (l2 / n2) * i, 0, w + (l2 / n2) * (i + 1), w)));
  }
  return steps.map((poly, i) => {
    const y1 = (CEILING * (i + 1)) / steps.length;
    return { poly: put(poly), y0: s.shape === 'spiral' ? y1 - 5 : 0, y1, matter: 'stair' };
  });
}
/** Giron d'une marche, comme `STEP_CM` dans `plan.rs`. */
const STEP = 25;

/** Ce qu'une pièce montre, au plus loin de son nom : au-delà, dans une pièce ouverte sur une autre, on n'y est plus. */
const ROOM_REACH = 280;
/** L'étendue d'une pièce, vue de son nom : le modèle n'a pas de contour, seuls les murs autour la disent. */
export function roomBox(room: { x: number; y: number }, walls: Pick<WallView, 'x1' | 'y1' | 'x2' | 'y2'>[]): House['box'] {
  const box = { x0: room.x, y0: room.y, x1: room.x, y1: room.y };
  for (let i = 0; i < 48; i++) {
    const a = (i * Math.PI) / 24, dx = Math.cos(a), dy = Math.sin(a);
    let far = ROOM_REACH;
    for (const w of walls) {
      const ex = w.x2 - w.x1, ey = w.y2 - w.y1, det = ex * dy - ey * dx;
      if (Math.abs(det) < 1e-6) continue;
      const rx = w.x1 - room.x, ry = w.y1 - room.y, t = (ex * ry - ey * rx) / det, u = (dx * ry - dy * rx) / det;
      if (t > 1 && u >= -0.01 && u <= 1.01) far = Math.min(far, t);
    }
    const x = room.x + dx * far, y = room.y + dy * far;
    box.x0 = Math.min(box.x0, x); box.x1 = Math.max(box.x1, x); box.y0 = Math.min(box.y0, y); box.y1 = Math.max(box.y1, y);
  }
  return box;
}

/** Un mur gêne quand il passe entre l'œil et ce qu'on regarde : les deux sont de part et d'autre de lui. */
export function between(wall: Pick<WallView, 'x1' | 'y1' | 'x2' | 'y2'>, eye: XY, target: XY): boolean {
  const len = Math.hypot(wall.x2 - wall.x1, wall.y2 - wall.y1);
  if (len < 1) return false;
  const side = ([x, y]: XY) => ((wall.x2 - wall.x1) * (y - wall.y1) - (wall.y2 - wall.y1) * (x - wall.x1)) / len;
  const a = side(eye), b = side(target);
  return a * b < 0 && Math.abs(a) > 30;
}

/** La taille de chaque modèle de meuble dans Blender : largeur, profondeur (cm). `house.test.mjs` la compare au modèle. */
export const SIZES: Record<string, [number, number]> = {
  bed_single: [90, 200], bed_double: [160, 200], sofa: [200, 90], table: [160, 90], chair: [40, 40], wardrobe: [60, 60],
  kitchen_unit: [60, 60], kitchen_sink: [60, 60], bathtub: [170, 75], shower: [90, 90], wc: [38, 65], washbasin: [60, 45], car: [180, 450],
};

/** Les modèles d'un meuble : une rangée d'éléments de 60 cm pour une cuisine ou une armoire, des chaises autour d'une table. */
function furniturePieces(f: FurnitureView): Piece[] {
  const put = placer(f.x, f.y, f.angle);
  const piece = (model: string, x: number, y: number, w: number, d: number, turn = 0): Piece => {
    const [[px, py]] = put([[x, y]]);
    return { model, x: px, y: py, angle: f.angle + turn, sx: w / SIZES[model][0], sz: d / SIZES[model][1] };
  };
  const w = f.width_cm, d = f.depth_cm;
  if (f.kind === 'wardrobe' || f.kind === 'kitchen_unit' || f.kind === 'sink') {
    const n = Math.max(1, Math.round(w / 60)), each = w / n, model = f.kind === 'wardrobe' ? 'wardrobe' : 'kitchen_unit';
    return Array.from({ length: n }, (_, i) => piece(f.kind === 'sink' && i === n >> 1 ? 'kitchen_sink' : model, -w / 2 + each * (i + 0.5), 0, each, d));
  }
  if (f.kind === 'table') {
    const chair = Math.min(30, d * 0.2), n = Math.max(1, Math.floor((w - 20) / 60)), deep = Math.min(40, d * 0.27);
    const out = [piece('table', 0, 0, w - 20, d - 2 * chair)];
    for (let i = 0; i < n; i++) {
      const x = -(w - 20) / 2 + ((w - 20) * (i + 0.5)) / n, y = (d - deep) / 2, cw = Math.min(40, w / 3);
      out.push(piece('chair', x, -y, cw, deep), piece('chair', x, y, cw, deep, 180));
    }
    return out;
  }
  return SIZES[f.kind] ? [piece(f.kind, 0, 0, w, d)] : [];
}

/** Le sol d'après le nom de la pièce, en français, néerlandais ou allemand : un décor, jamais une donnée. */
export function flooring(name: string): Flooring {
  const n = name.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  if (/garage|cave|kelder|keller|atelier|werkplaats|werkstatt|remise|grenier|zolder|dachboden|technique|technische|terras|cour\b/.test(n)) return 'concrete';
  if (/cuisine|keuken|kuche|bain|bad|douche|dusche|\bwc\b|toilet|buanderie|wasplaats|waschkuche|hall|entree|inkom|vestiaire/.test(n)) return 'tile';
  return 'wood';
}

/** Le sol de chaque pièce : la place entre les murs, partagée au plus près des noms quand deux pièces communiquent. Une
 *  pièce que rien ne ferme n'en a pas. Un quadrillage suffit : ses bords restent sous les murs. */
export function floors(rooms: { id: number; name: string; x: number; y: number }[], walls: Pick<WallView, 'x1' | 'y1' | 'x2' | 'y2' | 'thickness_cm'>[]): Floor[] {
  if (!rooms.length || walls.length < 3) return [];
  const xs = walls.flatMap((w) => [w.x1, w.x2]), ys = walls.flatMap((w) => [w.y1, w.y2]);
  const least = (v: number[]) => v.reduce((a, b) => Math.min(a, b)), most = (v: number[]) => v.reduce((a, b) => Math.max(a, b));
  const span = Math.max(most(xs) - least(xs), most(ys) - least(ys)), cell = Math.max(5, span / 400), edge = 40;
  const left = least(xs) - edge, top = least(ys) - edge;
  const cols = Math.ceil((most(xs) + edge - left) / cell), rows = Math.ceil((most(ys) + edge - top) / cell);
  const FREE = 0, WALL = -1, OUT = -2;
  const grid = new Int32Array(cols * rows);
  for (const w of walls) {
    const reach = Math.max(w.thickness_cm / 2, cell * 0.75), dx = w.x2 - w.x1, dy = w.y2 - w.y1, len2 = dx * dx + dy * dy || 1;
    const c0 = Math.max(0, Math.floor((Math.min(w.x1, w.x2) - reach - left) / cell)), c1 = Math.min(cols - 1, Math.ceil((Math.max(w.x1, w.x2) + reach - left) / cell));
    const r0 = Math.max(0, Math.floor((Math.min(w.y1, w.y2) - reach - top) / cell)), r1 = Math.min(rows - 1, Math.ceil((Math.max(w.y1, w.y2) + reach - top) / cell));
    for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) {
      const x = left + (c + 0.5) * cell - w.x1, y = top + (r + 0.5) * cell - w.y1, k = Math.min(1, Math.max(0, (x * dx + y * dy) / len2));
      if (Math.hypot(x - k * dx, y - k * dy) <= reach) grid[r * cols + c] = WALL;
    }
  }
  /** Remplit de proche en proche, tous les départs à la fois. */
  const spread = (queue: number[]) => {
    for (let q = 0; q < queue.length; q++) {
      const at = queue[q], c = at % cols, mark = grid[at];
      for (const to of [c > 0 ? at - 1 : -1, c < cols - 1 ? at + 1 : -1, at - cols, at + cols]) {
        if (to >= 0 && to < grid.length && grid[to] === FREE) { grid[to] = mark; queue.push(to); }
      }
    }
  };
  grid[0] = OUT;
  spread([0]);
  const starts: number[] = [];
  rooms.forEach((room, i) => {
    const c = Math.floor((room.x - left) / cell), r = Math.floor((room.y - top) / cell), at = r * cols + c;
    if (c >= 0 && r >= 0 && c < cols && r < rows && grid[at] === FREE) { grid[at] = i + 1; starts.push(at); }
  });
  spread(starts);
  // Rien ne dit où s'arrête la cuisine dans une pièce ouverte : tout l'espace d'un seul tenant a le même sol.
  const kinds = rooms.map((room) => flooring(room.name)), space = rooms.map((_, i) => i);
  const root = (i: number): number => (space[i] === i ? i : (space[i] = root(space[i])));
  for (let i = 0; i < grid.length; i++) for (const j of [i % cols < cols - 1 ? i + 1 : i, i + cols]) {
    if (grid[i] > 0 && grid[j] > 0 && grid[i] !== grid[j]) space[root(grid[i] - 1)] = root(grid[j] - 1);
  }
  const floorOf = (i: number): Flooring => (rooms.every((_, j) => root(j) !== root(i) || kinds[j] === kinds[i]) ? kinds[i] : 'wood');
  // Une case de plus, sous les murs : pas de jour entre le sol et le mur.
  const own = (c: number, r: number) => (c >= 0 && r >= 0 && c < cols && r < rows ? Math.max(0, grid[r * cols + c]) : 0);
  const at = (c: number, r: number) => own(c, r) || (grid[r * cols + c] === WALL ? own(c - 1, r) || own(c + 1, r) || own(c, r - 1) || own(c, r + 1) : 0);
  const out = rooms.map((room, i): Floor => ({ room: room.id, flooring: floorOf(i), rects: [], box: { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity } }));
  let above = new Map<string, Floor['rects'][number]>();
  for (let r = 0; r < rows; r++) {
    const here = new Map<string, Floor['rects'][number]>(), y0 = top + r * cell;
    for (let c = 0; c < cols;) {
      const mark = at(c, r), from = c;
      do c++; while (c < cols && at(c, r) === mark);
      if (!mark) continue;
      const key = mark + ':' + from + ':' + c, floor = out[mark - 1];
      let part = above.get(key);
      if (part) part[3] = y0 + cell;
      else { part = [left + from * cell, y0, left + c * cell, y0 + cell]; floor.rects.push(part); }
      here.set(key, part);
      const b = floor.box;
      b.x0 = Math.min(b.x0, part[0]); b.x1 = Math.max(b.x1, part[2]); b.y0 = Math.min(b.y0, y0); b.y1 = Math.max(b.y1, y0 + cell);
    }
    above = here;
  }
  return out.filter((f) => f.rects.length);
}

/** Ce qu'un meuble cache, en quelques volumes, plus vite calculé que sur son modèle ; son dos (tête de lit, dossier, réservoir) est en y négatif, comme sur le plan. */
function furniturePrisms(f: FurnitureView): Prism[] {
  const w = f.width_cm / 2, d = f.depth_cm / 2, put = placer(f.x, f.y, f.angle);
  const parts: [XY[], number, number][] = [];
  const add = (x0: number, y0: number, x1: number, y1: number, bottom: number, top: number) => parts.push([rect(x0, y0, x1, y1), bottom, top]);
  switch (f.kind) {
    case 'bed_single': case 'bed_double': add(-w, -d, w, d, 0, 48); add(-w, -d, w, -d + 5, 48, 95); break;
    case 'sofa': { const back = Math.min(25, d * 0.56), arm = Math.min(20, w * 0.24); add(-w, -d, w, d, 0, 42); add(-w, -d, w, -d + back, 42, 80); add(-w, -d + back, -w + arm, d, 42, 60); add(w - arm, -d + back, w, d, 42, 60); break; }
    case 'table': {
      const chair = Math.min(30, d * 0.4), x = w - 10, y = d - chair, n = Math.max(1, Math.floor((2 * w - 20) / 60)), cw = Math.min(40, (2 * w) / 3) / 2;
      add(-x, -y, x, y, 71, 75);
      for (const [a, b] of [[-x, -y], [x - 5, -y], [-x, y - 5], [x - 5, y - 5]]) add(a, b, a + 5, b + 5, 0, 71);
      for (let i = 0; i < n; i++) { const c = -x + (2 * x * (i + 0.5)) / n; add(c - cw, -d, c + cw, -d + chair - 4, 0, 45); add(c - cw, d - chair + 4, c + cw, d, 0, 45); }
      break;
    }
    case 'wardrobe': add(-w, -d, w, d, 0, 200); break;
    case 'kitchen_unit': case 'sink': add(-w, -d, w, d - 3, 0, 86); add(-w, -d, w, d, 86, 90); break;
    case 'bathtub': add(-w, -d, w, d, 0, 40); add(-w, -d, w, -d + 7, 40, 55); add(-w, d - 7, w, d, 40, 55); add(-w, -d + 7, -w + 7, d - 7, 40, 55); add(w - 7, -d + 7, w, d - 7, 40, 55); break;
    case 'shower': add(-w, -d, w, d, 0, 6); break;
    case 'wc': { const tank = Math.min(20, d * 0.56); add(-w, -d, w, -d + tank, 0, 80); add(-w + 2, -d + tank, w - 2, d, 0, 40); break; }
    case 'washbasin': add(-w, -d, w, d, 72, 86); break;
    case 'car': add(-w, -d, w, d, 25, 80); add(-w + 10, -d + d * 0.6, w - 10, d - d * 0.4, 80, 145); break;
    default: add(-w, -d, w, d, 0, 80);
  }
  return parts.map(([poly, y0, y1]) => ({ poly: put(poly), y0, y1, matter: 'furniture' }));
}

function thing(item: ItemView): Thing {
  const kind = item.name.replace(/^kind\./, '');
  const model = item.what.t === 'board' ? 'board' : KINDS[kind] ?? 'device', fix = item.stand;
  const height = fix === 'ceiling' ? CEILING : item.height?.cm ?? 0;
  const a = (item.angle * Math.PI) / 180;
  // Loin de tout mur, l'objet reste où il est sur le plan, tourné comme son symbole.
  const free = { x: item.x, y: item.y, nx: -Math.sin(a), ny: Math.cos(a) };
  const at = item.face ?? free;
  // Un appareil posé au sol est centré sur son modèle : son dos touche le mur.
  const back = fix === 'floor' && at !== free ? 31 : 0;
  // « socket/2x3 » : trois socles de deux prises (`symbols::row_name`) ; « socket/2 » : un seul.
  const row = /^socket\/(\d+)(?:x(\d+))?/.exec(item.drawing);
  return {
    id: item.id, model, x: at.x + at.nx * back, y: at.y + at.ny * back, height, nx: at.nx, ny: at.ny,
    count: model === 'socket' && row ? Number(row[1]) * Number(row[2] ?? 1) : 1, label: item.label, name: item.name, alert: !!item.hidden && !item.hidden.accepted,
  };
}

export function house(plan: Pick<PlanScene, 'walls' | 'openings' | 'stairs' | 'furniture' | 'items' | 'rooms'>): House {
  const prisms = [
    ...plan.walls.flatMap((w) => wallPrisms(w, plan.openings)),
    ...plan.openings.flatMap(leaves),
    ...plan.stairs.flatMap(stairPrisms),
    ...plan.furniture.flatMap(furniturePrisms),
  ];
  const things = plan.items.map(thing);
  const xy = [...prisms.flatMap((p) => p.poly), ...things.map((t): XY => [t.x, t.y])];
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const [x, y] of xy) { box.x0 = Math.min(box.x0, x); box.x1 = Math.max(box.x1, x); box.y0 = Math.min(box.y0, y); box.y1 = Math.max(box.y1, y); }
  return { prisms, things, pieces: plan.furniture.flatMap(furniturePieces), floors: floors(plan.rooms, plan.walls), box: xy.length ? box : { x0: 0, y0: 0, x1: 0, y1: 0 } };
}
