// Le niveau dessiné, mis en volumes pour la vue 3D (docs/adr/0053-vue-3d.md). Calcul pur, sans WebGL : il lit la même
// scène que le plan (`PlanScene`) et ne garde rien. Prototype : si la vue est retenue, ce calcul passe dans le cœur.
// La hauteur d'un point vient du cœur (habituelle, ou réglée dans sa fiche) ; celles des murs, des ouvertures et des
// meubles, d'ici, sont des hauteurs d'usage, dites « indicatives » à l'écran.
import type { FurnitureView, ItemView, OpeningView, PlanScene, Room as RoomName, Stair, StairView, WallView } from './core.gen';

/** Un point du plan, en centimètres : x vers la droite, y vers le bas de la feuille. */
export type XY = [number, number];
/** `front` : le vantail d'une porte posée sur un mur extérieur ; `leaf` : celui d'une cloison, ou d'un garage. */
export type Matter = 'wall' | 'glass' | 'leaf' | 'front' | 'stair' | 'tread' | 'rail' | 'furniture' | 'frame' | 'metal' | 'mirror';
/** Un volume droit : un contour convexe du plan, du bas `y0` au haut `y1` (cm). */
export interface Prism { poly: XY[]; y0: number; y1: number; matter: Matter; /** Ce que chaque coin monte en plus (cm), dessous et dessus : une pente. */ slope?: number[]; /** Le mur dont il fait partie : il s'efface avec lui. */ wall?: number }
/** Un point de l'installation : un modèle de `models3d.gen.json`, là où il se fixe, tourné vers (`nx`, `ny`). */
export interface Thing { id: number; model: string; x: number; y: number; height: number; nx: number; ny: number; count: number; label: string; name: string; /** Derrière une armoire ou une porte ouverte, sans que ce soit voulu. */ alert: boolean }
/** Un meuble, ou un morceau de meuble : un modèle posé au sol sur son centre, étiré à la taille du plan. */
/** Un modèle de meuble : `up` est la hauteur de son pied (cm), `sx`, `sy` et `sz` l'étirent en largeur, en hauteur et en profondeur. */
export interface Piece { model: string; x: number; y: number; angle: number; up: number; sx: number; sy: number; sz: number }
export type Flooring = 'wood' | 'tile' | 'concrete';
/** Le sol d'une pièce, en rectangles (cm), et son étendue. */
export interface Floor { room: number; flooring: Flooring; rects: [number, number, number, number][]; box: Box }
export interface Box { x0: number; y0: number; x1: number; y1: number }
export interface House { /** Par où l'on passe : calculé pour la visite seulement. */ passages?: Passages; /** Les trous du sol, en contours convexes : un escalier qui arrive du niveau du dessous. */ wells: XY[][]; /** Les ouvertures du plafond, au-dessus d'un escalier qui mène au niveau suivant. */ shafts: XY[][]; prisms: Prism[]; things: Thing[]; pieces: Piece[]; floors: Floor[]; box: { x0: number; y0: number; x1: number; y1: number } }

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
  washing_machine: 'washer', dryer: 'dryer',
  dishwasher: 'appliance', appliance: 'appliance', whirlpool: 'appliance',
  pump: 'pump', motor: 'motor', heat_pump: 'heat_pump', battery: 'battery',
  oven: 'oven', cooker: 'cooker', hob: 'hob', microwave: 'microwave', hood: 'hood',
  fridge: 'fridge', freezer: 'fridge',
  storage_heater: 'heater', storage_heater_fan: 'heater', heater: 'heater',
  boiler: 'tank', water_heater: 'tank',
  charger: 'charger',
  smoke_detector: 'ceiling_detector', gas_detector: 'ceiling_detector', fan: 'ceiling_detector',
  intercom: 'wall_box', video_intercom: 'wall_box', door_panel: 'wall_box', alarm_keypad: 'wall_box', bell: 'wall_box', buzzer: 'wall_box', horn: 'wall_box', siren: 'wall_box', clock: 'wall_box', master_clock: 'wall_box', speaker: 'wall_box', opening_contact: 'wall_box', door_strike: 'wall_box', valve: 'wall_box',
  doorbell_button: 'pushbutton', control_pushbutton: 'pushbutton',
  control_switch: 'switch', control_pull: 'switch', control_two_way: 'switch', control_intermediate: 'switch', control_bipolar: 'switch',
  control_double: 'switch_double',
  control_dimmer: 'dimmer', control_dimmer_bipolar: 'dimmer',
};

/** Petits et cachés derrière les appareils ou dans le tableau : la 3D ne les montre pas, le plan si. */
const UNSEEN = new Set(['kind.junction_box', 'kind.transformer', 'kind.bell_transformer']);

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
    piece(from, a - 6, 0, 8, 'frame', half + 1.2);
    piece(a, b, DOOR_TOP, CEILING);
    if (o.kind === 'window') piece(a, b, 0, SILL);
    // Le chambranle, des deux côtés du mur, et le châssis d'une fenêtre : ce qu'on regarde d'abord de l'intérieur.
    const foot = o.kind === 'window' ? SILL : 0, trim = half + 1.5;
    piece(a - 6, a, foot, DOOR_TOP + 6, 'frame', trim); piece(b, b + 6, foot, DOOR_TOP + 6, 'frame', trim); piece(a, b, DOOR_TOP, DOOR_TOP + 6, 'frame', trim);
    if (o.kind === 'window') piece(a - 6, b + 6, SILL - 4, SILL, 'frame', half + 4);
    if (o.kind === 'window' || o.kind === 'bay_window') {
      const n = Math.max(1, Math.round((b - a) / 90));
      piece(a, b, foot, foot + 6, 'frame', 3); piece(a, b, DOOR_TOP - 6, DOOR_TOP, 'frame', 3);
      for (let i = 0; i <= n; i++) { const at = a + ((b - a - 6) * i) / n; piece(at, at + 6, foot + 6, DOOR_TOP - 6, 'frame', 3); }
    }
    if (o.kind === 'window' || o.kind === 'bay_window') piece(a, b, o.kind === 'window' ? SILL : 0, DOOR_TOP, 'glass', 1);
    else if (o.kind === 'garage') piece(a, b, 0, DOOR_TOP, 'leaf', 2);
    // Le seuil : une porte extérieure se reconnaît aussi sans la couleur.
    else if (wall.kind === 'exterior') piece(a, b, 0, 2, 'metal', half + 6);
    if (o.kind === 'window') piece(a - 6, b + 6, 0, 8, 'frame', half + 1.2);
    from = b;
  }
  piece(from, len + half, 0, CEILING);
  piece(from + (from > 0 ? 6 : 0), len + half, 0, 8, 'frame', half + 1.2);
  return out;
}

/** Les vantaux, là où le plan les dessine : après les montants (`plan.rs`, `opening_view`). L'aspect suit le mur.
 *  Pendant la visite, une porte est ouverte en grand là où l'on passe, et fermée (`shut`) si elle donne dehors. */
function leaves(o: OpeningView, wall: WallView | undefined, visiting: boolean, shut: boolean): Prism[] {
  if (o.kind !== 'door' && o.kind !== 'double_door' && o.kind !== 'sliding_door') return [];
  // Le cœur donne les deux bords du trou (de simples traits), les deux montants, puis les vantaux.
  const boxes = o.lines.filter((l) => l.length === 5);
  // Les montants, à toute hauteur : sans eux, le jour passe entre le mur et le vantail fermé.
  const jambs = boxes.slice(0, 2).map((l): Prism => ({ poly: l.slice(0, 4) as XY[], y0: 0, y1: DOOR_TOP, matter: 'frame', wall: o.wall }));
  const matter: Matter = wall?.kind === 'exterior' ? 'front' : 'leaf', y0 = matter === 'front' ? 3 : 1;
  if (o.kind === 'sliding_door' && wall && visiting && shut) {
    const len = Math.hypot(wall.x2 - wall.x1, wall.y2 - wall.y1) || 1, ux = (wall.x2 - wall.x1) / len, uy = (wall.y2 - wall.y1) / len;
    const at = (d: number, side: number): XY => [wall.x1 + ux * d - uy * side, wall.y1 + uy * d + ux * side], end = o.at + o.width_cm;
    return [...jambs, { poly: [at(o.at, -2), at(end, -2), at(end, 2), at(o.at, 2)], y0, y1: DOOR_TOP - 2, matter, wall: o.wall }];
  }
  return jambs.concat(boxes.slice(2).flatMap((l): Prism[] => {
    let poly = l.slice(0, 4) as XY[];
    const panel = (): Prism => ({ poly, y0, y1: DOOR_TOP - 2, matter, wall: o.wall });
    if (o.kind === 'sliding_door' || !wall) return [panel()];
    const mid = (a: XY, b: XY): XY => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], long = (i: number) => Math.hypot(poly[(i + 1) % 4][0] - poly[i][0], poly[(i + 1) % 4][1] - poly[i][1]);
    const k = long(0) < long(1) ? 0 : 1, ends = [mid(poly[k], poly[k + 1]), mid(poly[k + 2], poly[(k + 3) % 4])];
    const wx = wall.x2 - wall.x1, wy = wall.y2 - wall.y1, off = ([x, y]: XY) => wx * (y - wall.y1) - wy * (x - wall.x1);
    let [free, hinge] = Math.abs(off(ends[0])) > Math.abs(off(ends[1])) ? ends : [ends[1], ends[0]];
    if (visiting) {
      const now = Math.atan2(free[1] - hinge[1], free[0] - hinge[0]), along = Math.atan2(wy, wx), side = Math.sign(off(free) - off(hinge)) || 1;
      const flat = Math.cos(now - along) >= 0 ? along : along + Math.PI, open = along + (side * Math.PI) / 2;
      const turn = (shut ? flat : open) - now, cos = Math.cos(turn), sin = Math.sin(turn);
      const spin = ([x, y]: XY): XY => [hinge[0] + (x - hinge[0]) * cos - (y - hinge[1]) * sin, hinge[1] + (x - hinge[0]) * sin + (y - hinge[1]) * cos];
      poly = poly.map(spin);
      free = spin(free);
      // Fermé, il mord de 2 cm sur le montant : dessiné ouvert à 30°, il s'arrête sinon juste avant.
      if (shut) { const ex = Math.cos(now + turn) * 2, ey = Math.sin(now + turn) * 2, near = ([x, y]: XY) => Math.hypot(x - free[0], y - free[1]) < 10; poly = poly.map((p): XY => (near(p) ? [p[0] + ex, p[1] + ey] : p)); }
    }
    // La poignée, des deux côtés, au bout qui s'écarte du mur.
    const len = Math.hypot(hinge[0] - free[0], hinge[1] - free[1]);
    if (len < 30) return [panel()];
    const ux = (hinge[0] - free[0]) / len, uy = (hinge[1] - free[1]) / len, at = (d: number, side: number): XY => [free[0] + ux * d - uy * side, free[1] + uy * d + ux * side];
    return [panel(), { poly: [at(5, -7), at(17, -7), at(17, 7), at(5, 7)], y0: 103, y1: 105.5, matter: 'metal', wall: o.wall }];
  }));
}

/** Une marche vue d'en haut : son bord avant est `poly[0]`–`poly[1]`. `up` : la part de la montée à chaque coin, `sides` : ses
 *  bords libres, d'avant en arrière. */
interface Step { poly: XY[]; up: number[]; sides: XY[][]; /** Son bord arrière. */ back: XY[] }
const TREAD = 4, NOSE = 2.5, RAIL = 90;
type Flight = Pick<Stair, 'x' | 'y' | 'width_cm' | 'length_cm' | 'length2_cm' | 'angle' | 'shape' | 'mirror'>;
/** Les marches, de la première à la dernière, autour du centre de l'escalier et sans son angle. */
function stairSteps(s: Flight): Step[] {
  const w = s.width_cm, spiral = s.shape === 'spiral', steps: Step[] = [];
  const count = (l: number) => (l > 0 ? Math.max(1, Math.round(l / STEP)) : 0);
  const flight = (a: XY, b: XY, c: XY, d: XY): Step => ({ poly: [a, b, c, d], up: [0, 0, 1, 1], sides: [[a, d], [b, c]], back: [c, d] });
  if (s.shape === 'straight') {
    const n = count(s.length_cm), d = s.length_cm / n;
    for (let i = 0; i < n; i++) { const y = s.length_cm / 2 - d * i; steps.push(flight([-w / 2, y], [w / 2, y], [w / 2, y - d], [-w / 2, y - d])); }
  } else if (spiral) {
    const r = w / 2, post = Math.max(6, w * 0.07), dir = s.mirror ? -1 : 1;
    const at = (radius: number, i: number): XY => { const a = ((90 + dir * i * 25) * Math.PI) / 180; return [radius * Math.cos(a), radius * Math.sin(a)]; };
    for (let i = 0; i < 12; i++) steps.push({ poly: [at(post, i), at(r, i), at(r, i + 1), at(post, i + 1)], up: [0, 0, 1, 1], sides: [[at(r, i), at(r, i + 1)]], back: [at(r, i + 1), at(post, i + 1)] });
  } else {
    const l1 = s.length_cm, l2 = s.length2_cm, cw = w + l2, ch = l1 + w, sx = s.mirror ? -1 : 1;
    const p = (x: number, y: number): XY => [sx * (x - cw / 2), y - ch / 2];
    const n1 = count(l1), n2 = count(l2), cut = w * (1 - Math.tan(Math.PI / 6));
    for (let i = 0; i < n1; i++) { const y = ch - (l1 / n1) * i, z = y - l1 / n1; steps.push(flight(p(0, y), p(w, y), p(w, z), p(0, z))); }
    if (s.shape === 'winder') steps.push(
      { poly: [p(w, w), p(0, w), p(0, cut)], up: [0.5, 0, 1], sides: [[p(0, w), p(0, cut)]], back: [p(w, w), p(0, cut)] },
      { poly: [p(w, w), p(0, cut), p(0, 0), p(cut, 0)], up: [0.5, 0, 0.5, 1], sides: [[p(0, cut), p(0, 0), p(cut, 0)]], back: [p(w, w), p(cut, 0)] },
      { poly: [p(w, w), p(cut, 0), p(w, 0)], up: [0.5, 0, 1], sides: [[p(cut, 0), p(w, 0)]], back: [p(w, w), p(w, 0)] });
    else steps.push({ poly: [p(0, w), p(w, w), p(w, 0), p(0, 0)], up: [0, 0, 0, 0], sides: [[p(0, w), p(0, 0), p(w, 0)]], back: [p(w, w), p(w, 0)] });
    for (let i = 0; i < n2; i++) { const x = w + (l2 / n2) * i, z = x + l2 / n2; steps.push(flight(p(x, 0), p(x, w), p(z, w), p(z, 0))); }
  }
  return steps;
}

const within = (poly: XY[], [x, y]: XY) => {
  let left = false, right = false;
  poly.forEach(([ax, ay], i) => { const [bx, by] = poly[(i + 1) % poly.length], side = (bx - ax) * (y - ay) - (by - ay) * (x - ax); if (side > 1e-6) left = true; else if (side < -1e-6) right = true; });
  return !(left && right);
};
const treads = (s: Flight): XY[][] => { const put = placer(s.x, s.y, s.angle); return stairSteps(s).map((p) => put(p.poly)); };
const middle = (poly: XY[]): XY => [poly.reduce((t, c) => t + c[0], 0) / poly.length, poly.reduce((t, c) => t + c[1], 0) / poly.length];
/** Deux escaliers de deux niveaux, au même endroit de la feuille. */
function stacked(a: Flight, b: Flight): boolean {
  const p = treads(a), q = treads(b);
  return p.some((x) => q.some((y) => within(y, middle(x)) || within(x, middle(y))));
}
/** Les escaliers d'un niveau qui arrivent de celui du dessous, au lieu de monter au suivant. Le plan ne le dit pas : on le
 *  déduit. Au dernier niveau, rien n'est plus haut. Ailleurs, l'escalier du dessous est au même endroit, et aucun au-dessus. */
export function fromBelow(levels: { id: number; stairs: (Flight & { id: number })[] }[], level: number): Set<number> {
  const i = levels.findIndex((f) => f.id === level);
  if (i < 1) return new Set();
  const over = (s: Flight, others: Flight[]) => others.some((o) => stacked(s, o));
  return new Set(levels[i].stairs.filter((s) => i === levels.length - 1 || (over(s, levels[i - 1].stairs) && !over(s, levels[i + 1].stairs))).map((s) => s.id));
}

type Level = { id: number; stairs: (Flight & { id: number })[] };
/** Où mène un escalier : le niveau `to`, et l'escalier `mate` qui y est dessiné (`null` : aucun). `hidden` : la volée qui
 *  descend sous un escalier qui monte ; elle n'est pas dessinée. */
export interface Link { stair: number; dir: 'up' | 'down'; to: number; mate: number | null; hidden: boolean }
/** Les escaliers du niveau `i` et du suivant qui n'en font qu'un : au même endroit ou, à défaut, les seuls qui restent. */
function pairs(levels: Level[], i: number): [number, number][] {
  if (i < 0 || i + 1 >= levels.length) return [];
  const highs = levels[i + 1].stairs, out: [number, number][] = [];
  for (const s of levels[i].stairs) { const t = highs.find((t) => !out.some((p) => p[1] === t.id) && stacked(s, t)); if (t) out.push([s.id, t.id]); }
  const down = fromBelow(levels, levels[i].id), up = fromBelow(levels, levels[i + 1].id);
  const low = levels[i].stairs.filter((s) => !down.has(s.id) && !out.some((p) => p[0] === s.id)), high = highs.filter((t) => up.has(t.id) && !out.some((p) => p[1] === t.id));
  if (low.length === 1 && high.length === 1) out.push([low[0].id, high[0].id]);
  return out;
}
export function links(levels: Level[], level: number): Link[] {
  const i = levels.findIndex((f) => f.id === level);
  if (i < 0) return [];
  const below = fromBelow(levels, level), under = pairs(levels, i - 1), over = pairs(levels, i);
  return levels[i].stairs.flatMap((s): Link[] => {
    const foot = under.find((p) => p[1] === s.id)?.[0] ?? null;
    if (below.has(s.id)) return [{ stair: s.id, dir: 'down', to: levels[i - 1].id, mate: foot, hidden: false }];
    const out: Link[] = levels[i + 1] ? [{ stair: s.id, dir: 'up', to: levels[i + 1].id, mate: over.find((p) => p[0] === s.id)?.[1] ?? null, hidden: false }] : [];
    if (foot !== null) out.push({ stair: s.id, dir: 'down', to: levels[i - 1].id, mate: foot, hidden: true });
    return out;
  });
}

/** Un escalier où marcher : ses marches, du pied au sommet, leurs bords avant et arrière, et ses côtés, à ne pas franchir. */
export interface Ramp { width: number; steps: XY[][]; fronts: XY[][]; backs: XY[][]; sides: XY[][] }
export function ramp(s: Flight): Ramp {
  const put = placer(s.x, s.y, s.angle), steps = stairSteps(s);
  return {
    width: s.shape === 'spiral' ? s.width_cm / 2 - Math.max(6, s.width_cm * 0.07) : s.width_cm,
    steps: steps.map((p) => put(p.poly)), fronts: steps.map((p) => put(p.poly.slice(0, 2))), backs: steps.map((p) => put(p.back)),
    sides: steps.flatMap(({ poly, sides, back }) => {
      // Le poteau du colimaçon ferme aussi le bord intérieur ; un virage tourne autour d'un seul point.
      const inner: XY[][] = s.shape === 'spiral' ? [[poly[0], back[1]]] : [];
      return [...sides, ...inner].flatMap((side) => side.slice(1).map((q, k) => put(strip([side[k], q], middle(poly), 0, 4))));
    }),
  };
}
const away = ([a, b]: XY[], [x, y]: XY) => Math.abs((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / (Math.hypot(b[0] - a[0], b[1] - a[1]) || 1);
/** La hauteur au-dessus du pied, en cm, continue d'une marche à l'autre ; `null` à côté de l'escalier. */
export function heightOn(r: Ramp, at: XY): number | null {
  const i = r.steps.findIndex((p) => within(p, at));
  if (i < 0) return null;
  const a = away(r.fronts[i], at), b = away(r.backs[i], at);
  return (CEILING * (i + a / (a + b || 1))) / r.steps.length;
}
/** Le milieu de l'escalier à cette hauteur, et le cap de la montée (radians). */
export function onRamp(r: Ramp, height: number): { at: XY; heading: number } {
  const n = r.steps.length, k = Math.min(n - 1e-6, Math.max(0, (height / CEILING) * n)), i = Math.floor(k), a = middle(r.fronts[i]), b = middle(r.backs[i]);
  return { at: [a[0] + (b[0] - a[0]) * (k - i), a[1] + (b[1] - a[1]) * (k - i)], heading: Math.atan2(b[1] - a[1], b[0] - a[0]) };
}
/** Un bout de l'escalier : son bord, et la direction (unité) qui s'en éloigne. */
export function endOf(r: Ramp, end: 'foot' | 'top'): { line: XY[]; at: XY; out: XY } {
  const line = end === 'foot' ? r.fronts[0] : r.backs[r.backs.length - 1], at = middle(line), inner = middle(end === 'foot' ? r.steps[0] : r.steps[r.steps.length - 1]);
  const len = Math.hypot(line[1][0] - line[0][0], line[1][1] - line[0][1]) || 1, n: XY = [-(line[1][1] - line[0][1]) / len, (line[1][0] - line[0][0]) / len];
  const k = n[0] * (inner[0] - at[0]) + n[1] * (inner[1] - at[1]) > 0 ? -1 : 1;
  return { line, at, out: [n[0] * k, n[1] * k] };
}
/** Une bande le long d'un bord, de `d0` à `d1` et, du côté opposé à `from`, de `e0` à `e1`. */
function strip([a, b]: XY[], from: XY, e0: number, e1: number, d0 = 0, d1 = Math.hypot(b[0] - a[0], b[1] - a[1])): XY[] {
  const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, ux = (b[0] - a[0]) / len, uy = (b[1] - a[1]) / len, turn = (from[0] - a[0]) * -uy + (from[1] - a[1]) * ux > 0 ? -1 : 1;
  return [[d0, e0], [d1, e0], [d1, e1], [d0, e1]].map(([d, e]): XY => [a[0] + ux * d - uy * turn * e, a[1] + uy * d + ux * turn * e]);
}

/** Des rectangles de sol, moins les trous. Un bord en biais se découpe en bandes de 3 cm. */
export function cut(rects: Floor['rects'], wells: XY[][]): Floor['rects'] {
  if (!wells.length) return rects;
  const all = wells.flat(), biased = wells.some((p) => p.some(([x, y], i) => { const [u, v] = p[(i + 1) % p.length]; return Math.abs(u - x) > 0.01 && Math.abs(v - y) > 0.01; }));
  const lines = (k: 0 | 1, from: number, to: number) => {
    const at = all.map((p) => p[k]), low = Math.min(...at), high = Math.max(...at);
    if (biased) for (let v = low + 3; v < high; v += 3) at.push(v);
    return [from, ...at.filter((v) => v > from + 0.01 && v < to - 0.01).sort((a, b) => a - b), to].filter((v, i, list) => !i || v - list[i - 1] > 0.001);
  };
  const least = (k: 0 | 1) => Math.min(...all.map((p) => p[k])), most = (k: 0 | 1) => Math.max(...all.map((p) => p[k]));
  const x0 = least(0), x1 = most(0), y0 = least(1), y1 = most(1);
  return rects.flatMap((r): Floor['rects'] => {
    if (r[2] <= x0 || r[0] >= x1 || r[3] <= y0 || r[1] >= y1) return [r];
    const xs = lines(0, r[0], r[2]), ys = lines(1, r[1], r[3]), out: Floor['rects'] = [];
    for (let j = 1; j < ys.length; j++) {
      let last: Floor['rects'][number] | null = null;
      for (let i = 1; i < xs.length; i++) {
        const at: XY = [(xs[i - 1] + xs[i]) / 2, (ys[j - 1] + ys[j]) / 2];
        if (wells.some((p) => within(p, at))) last = null;
        else if (last) last[2] = xs[i];
        else out.push((last = [xs[i - 1], ys[j - 1], xs[i], ys[j]]));
      }
    }
    return out;
  });
}

/** Des marches en bois sur une paillasse en pente, et un garde-corps là où aucun mur ne ferme le côté. `down` : l'escalier
 *  arrive du dessous ; ses marches descendent dans un trou du sol, entouré d'un garde-corps sauf là où l'on arrive. */
function stairPrisms(s: StairView, walls: Pick<WallView, 'x1' | 'y1' | 'x2' | 'y2' | 'thickness_cm'>[], down = false): Prism[] {
  const put = placer(s.x, s.y, s.angle), w = s.width_cm, spiral = s.shape === 'spiral', steps = stairSteps(s);
  const rise = CEILING / steps.length, thick = Math.max(14, rise + 1), out: Prism[] = [];
  /** Un côté est fermé quand un mur le longe. */
  const closed = ([x, y]: XY) => walls.some((m) => {
    const dx = m.x2 - m.x1, dy = m.y2 - m.y1, k = Math.min(1, Math.max(0, ((x - m.x1) * dx + (y - m.y1) * dy) / (dx * dx + dy * dy || 1)));
    return Math.hypot(x - m.x1 - k * dx, y - m.y1 - k * dy) < m.thickness_cm / 2 + 15;
  });
  steps.forEach(({ poly, up, sides }, i) => {
    const top = (CEILING * (i + 1)) / steps.length, low = top - rise, mid: XY = [poly.reduce((t, c) => t + c[0], 0) / poly.length, poly.reduce((t, c) => t + c[1], 0) / poly.length];
    // Le nez de la marche dépasse un peu de la contremarche.
    const [a, b] = poly, long = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, n: XY = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    const away = (n[0] * (a[0] - mid[0]) + n[1] * (a[1] - mid[1]) > 0 ? 1 : -1) * NOSE, nose = ([x, y]: XY): XY => [x + n[0] * away, y + n[1] * away];
    out.push({ poly: put([nose(a), nose(b), ...poly.slice(2)]), y0: top - TREAD, y1: top, matter: 'tread' });
    if (!spiral) {
      const slope = up.map((k) => k * rise), body = put(poly);
      out.push({ poly: body, y0: Math.max(0, low - TREAD), y1: top - TREAD, matter: 'stair' }, { poly: body, y0: low - TREAD - thick, y1: low - TREAD, slope, matter: 'stair' });
    }
    if (!down) for (const side of sides) {
      const lengths = side.slice(1).map((c, k) => Math.hypot(c[0] - side[k][0], c[1] - side[k][1])), whole = lengths.reduce((t, v) => t + v, 0), flat = up.every((k) => !k);
      let from = 0;
      side.slice(1).forEach((q, k) => {
        const o = side[k], len = lengths[k], at = (from / whole), to = (from + len) / whole;
        from += len;
        if (len < 1 || closed(put([[(o[0] + q[0]) / 2, (o[1] + q[1]) / 2]])[0])) return;
        // En retrait de 4 cm, sur la marche.
        const ux = (q[0] - o[0]) / len, uy = (q[1] - o[1]) / len, turn = (mid[0] - o[0]) * -uy + (mid[1] - o[1]) * ux > 0 ? 1 : -1, nx = -uy * turn, ny = ux * turn;
        const bar = (d0: number, d1: number, h: number): XY[] => put([[d0, 4 - h], [d1, 4 - h], [d1, 4 + h], [d0, 4 + h]].map(([d, e]): XY => [o[0] + ux * d + nx * e, o[1] + uy * d + ny * e]));
        const lift = flat ? 0 : rise, high = (d: number) => top + RAIL + lift * (at + (to - at) * (d / len));
        // La main courante continue à l'étage, qu'on ne voit pas d'ici : elle s'arrête au plafond.
        if (high(0) >= CEILING) return;
        const end = Math.min(len, high(len) > CEILING ? (len * (CEILING - high(0))) / (high(len) - high(0)) : len), climb = high(end) - high(0);
        out.push({ poly: bar(0, end, 2), y0: high(0) - 4, y1: high(0), slope: [0, climb, climb, 0], matter: 'rail' });
        const many = Math.max(1, Math.round(len / 12.5));
        for (let j = 0; j < many; j++) { const d = ((j + 0.5) * len) / many; if (d < end) out.push({ poly: bar(d - 0.7, d + 0.7, 0.7), y0: top, y1: high(d) - 3, matter: 'rail' }); }
      });
    }
  });
  if (spiral) { const r = Math.max(6, w * 0.07); out.push({ poly: put(Array.from({ length: 16 }, (_, i): XY => [r * Math.cos((i * Math.PI) / 8), r * Math.sin((i * Math.PI) / 8)])), y0: 0, y1: CEILING, matter: 'rail' }); }
  if (!down) return out;
  for (const p of out) { p.y0 -= CEILING; p.y1 -= CEILING; }

  const band = (...at: Parameters<typeof strip>) => put(strip(...at));
  const foot: XY[] = [steps[0].poly[0], steps[0].poly[1]], start = middle(steps[0].poly);
  const edges = [{ line: foot, from: start }, ...steps.flatMap(({ poly, sides }) => sides.flatMap((side) => side.slice(1).map((q, k) => ({ line: [side[k], q], from: middle(poly) }))))];
  edges.forEach(({ line, from }, i) => {
    const len = Math.hypot(line[1][0] - line[0][0], line[1][1] - line[0][1]);
    if (len < 1) return;
    // La cage, sous le sol ; au pied de l'escalier, elle s'ouvre sur le niveau du dessous.
    out.push({ poly: band(line, from, 0, 4), y0: i ? -CEILING : -SLAB, y1: 0, matter: 'wall' });
    if (closed(put([middle(line)])[0])) return;
    out.push({ poly: band(line, from, 3, 7), y0: RAIL - 4, y1: RAIL, matter: 'rail' });
    const many = Math.max(1, Math.round(len / 12.5));
    for (let j = 0; j < many; j++) { const d = ((j + 0.5) * len) / many; out.push({ poly: band(line, from, 4.3, 5.7, d - 0.7, d + 0.7), y0: 0, y1: RAIL - 3, matter: 'rail' }); }
  });
  // Un bout de palier en bas : l'autre niveau n'est pas dessiné, mais on voit que l'escalier y mène.
  const wide = Math.hypot(foot[1][0] - foot[0][0], foot[1][1] - foot[0][1]);
  for (const [e0, e1, d0, d1, y0, y1] of [[0, 100, 0, wide, -CEILING - 4, -CEILING], [4, 100, 0, wide, -SLAB, -2], [100, 104, -4, wide + 4, -CEILING, -2], [0, 100, -4, 0, -CEILING, -2], [0, 100, wide, wide + 4, -CEILING, -2]]) out.push({ poly: band(foot, start, e0, e1, d0, d1), y0, y1, matter: 'wall' });
  return out;
}
/** La cage au-dessus du plafond ouvert, pendant la visite : fermée, pour ne pas voir le ciel ni laisser entrer le soleil. */
function shaftPrisms(s: Flight): Prism[] {
  const r = ramp(s), foot = endOf(r, 'foot'), top = endOf(r, 'top'), end = (e: typeof foot) => strip(e.line, [e.at[0] - e.out[0], e.at[1] - e.out[1]], 0, 4), high = 2 * CEILING;
  return [...r.sides, end(foot), end(top)].map((poly): Prism => ({ poly, y0: CEILING, y1: high, matter: 'wall' })).concat(r.steps.map((poly) => ({ poly, y0: high, y1: high + 4, matter: 'wall' })));
}
/** L'épaisseur du sol, vue dans la cage d'escalier. */
const SLAB = 25;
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
  bed_single: [90, 200], bed_double: [160, 200], sofa: [200, 90], tv_unit: [160, 40], tv: [125, 10], table: [160, 90], chair: [40, 40], wardrobe: [60, 60],
  kitchen_unit: [60, 60], kitchen_sink: [60, 60], bathtub: [170, 75], shower: [90, 90], wc: [38, 65], washbasin: [60, 45], car: [180, 450],
};

/** Le bas et le haut d'une télé : un écran 16/9 autour de sa hauteur, jamais sous le sol ni au-dessus du plafond. */
function screen(f: FurnitureView): [number, number] {
  const tall = (f.width_cm * 9) / 16, bottom = Math.max(0, Math.min(CEILING - tall, (f.height?.cm ?? 110) - tall / 2));
  return [bottom, bottom + tall];
}

/** Les modèles d'un meuble : une rangée d'éléments de 60 cm pour une cuisine ou une armoire, des chaises autour d'une table. */
function furniturePieces(f: FurnitureView): Piece[] {
  const put = placer(f.x, f.y, f.angle);
  const piece = (model: string, x: number, y: number, w: number, d: number, turn = 0): Piece => {
    const [[px, py]] = put([[x, y]]);
    return { model, x: px, y: py, angle: f.angle + turn, up: 0, sx: w / SIZES[model][0], sy: 1, sz: d / SIZES[model][1] };
  };
  const w = f.width_cm, d = f.depth_cm;
  if (f.kind === 'wardrobe' || f.kind === 'kitchen_unit' || f.kind === 'sink') {
    const n = Math.max(1, Math.round(w / 60)), each = w / n, model = f.kind === 'wardrobe' ? 'wardrobe' : 'kitchen_unit';
    return Array.from({ length: n }, (_, i) => piece(f.kind === 'sink' && i === n >> 1 ? 'kitchen_sink' : model, -w / 2 + each * (i + 0.5), 0, each, d));
  }
  if (f.kind === 'tv') return [{ ...piece('tv', 0, 0, w, d), up: screen(f)[0], sy: w / SIZES.tv[0] }];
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
    case 'tv_unit': add(-w, -d, w, d, 0, 50); break;
    case 'tv': add(-w, -d, w, d, ...screen(f)); break;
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

/** Du centre d'un appareil posé au sol à son dos. */
const FLOOR_BACK = 31;

export function thing(item: ItemView): Thing {
  const kind = item.name.replace(/^kind\./, '');
  const model = item.what.t === 'board' ? 'board' : KINDS[kind] ?? 'device', fix = item.stand;
  const height = fix === 'ceiling' ? CEILING : item.height?.cm ?? 0;
  const a = (item.angle * Math.PI) / 180;
  // Loin de tout mur, l'objet reste où il est sur le plan, tourné comme son symbole.
  const free = { x: item.x, y: item.y, nx: -Math.sin(a), ny: Math.cos(a) };
  const at = item.face ?? free;
  // Un appareil posé au sol est centré sur son modèle : son dos touche le mur.
  const back = fix === 'floor' && at !== free ? FLOOR_BACK : 0;
  // « socket/2x3 » : trois socles de deux prises (`symbols::row_name`) ; « socket/2 » : un seul.
  const row = /^socket\/(\d+)(?:x(\d+))?/.exec(item.drawing);
  return {
    id: item.id, model, x: at.x + at.nx * back, y: at.y + at.ny * back, height, nx: at.nx, ny: at.ny,
    count: model === 'socket' && row ? Number(row[1]) * Number(row[2] ?? 1) : 1, label: item.label, name: item.name, alert: !!item.hidden && !item.hidden.accepted,
  };
}

/** Une hotte posée près d'une taque ou d'une cuisinière est accrochée juste au-dessus, sur le même mur : sur le plan, les
 *  deux symboles ne peuvent pas se superposer. Trop loin, elle reste où elle est. */
const HOOD_REACH = 90;
function overHob(t: Thing, all: Thing[]): Thing {
  if (t.model !== 'hood') return t;
  const gap = (o: Thing) => Math.hypot(o.x - t.x, o.y - t.y);
  const hob = all.filter((o) => (o.model === 'hob' || o.model === 'cooker') && gap(o) <= HOOD_REACH).sort((a, b) => gap(a) - gap(b))[0];
  return hob ? { ...t, x: hob.x - hob.nx * FLOOR_BACK, y: hob.y - hob.ny * FLOOR_BACK, nx: hob.nx, ny: hob.ny } : t;
}

/** Une salle de bain ou des toilettes, d'après le nom de la pièce, en français, néerlandais ou allemand. */
export function washroom(name: string): boolean {
  const n = name.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  return /\bbain|\bbad(?!m)|douche|dusch|salle d.eau|\bsdb\b|\bw\.?c\b|toilet|sanitair/.test(n);
}

/** Le miroir d'un lavabo (cm) : au-dessus du robinet, sous une applique à sa hauteur habituelle. */
const MIRROR = { bottom: 105, top: 168, reach: 15 };
/** Ce qu'un objet mural couvre autour de son point de fixation : demi-largeur, vers le bas, vers le haut (cm). */
const COVERS: Record<string, [number, number, number]> = {
  socket: [6, 6, 6], data_socket: [6, 6, 6], switch: [6, 6, 6], switch_double: [6, 6, 6], dimmer: [6, 6, 6], pushbutton: [6, 6, 6], detector: [6, 6, 6], wall_box: [6, 8, 8],
  wall_light: [4, 9, 9], tube: [60, 7, 0], heater: [40, 25, 25], tank: [25, 52, 45], board: [20, 30, 30], charger: [11, 38, 17], hood: [30, 3, 68], microwave: [30, 17, 14],
};
/** Un miroir au-dessus de chaque lavabo d'une salle de bain ou de toilettes, sur le mur où il s'adosse. Un décor : rien
 *  n'est enregistré. Une ouverture, ou un appareil à cette place, passe avant lui. */
function mirrors(plan: Pick<PlanScene, 'walls' | 'openings' | 'furniture' | 'rooms'>, areas: Floor[], things: Thing[]): Prism[] {
  const rooms = new Set(plan.rooms.filter((r) => washroom(r.name)).map((r) => r.id));
  return plan.furniture.filter((f) => f.kind === 'washbasin').flatMap((f): Prism[] => {
    if (!areas.some((a) => rooms.has(a.room) && inside(a.rects, [f.x, f.y]))) return [];
    // `n` : du mur vers la pièce ; `along` : le long du mur, mesuré depuis le milieu du lavabo.
    const [n, along] = placer(0, 0, f.angle)([[0, 1], [1, 0]]), half = f.width_cm / 2;
    const off = (x: number, y: number) => (x - f.x) * n[0] + (y - f.y) * n[1] + f.depth_cm / 2;
    const slide = (x: number, y: number) => (x - f.x) * along[0] + (y - f.y) * along[1];
    const near = plan.walls.flatMap((w) => {
      const a = slide(w.x1, w.y1), b = slide(w.x2, w.y2), face = off(w.x1, w.y1) + w.thickness_cm / 2;
      if (Math.abs(b - a) < 1 || Math.abs(off(w.x2, w.y2) - off(w.x1, w.y1)) > 0.03 * Math.abs(b - a) || Math.abs(face) > MIRROR.reach) return [];
      return [{ w, a, b, face, from: Math.min(a, b), to: Math.max(a, b) }];
    });
    const back = near.filter((m) => m.from <= 0 && m.to >= 0).sort((p, q) => Math.abs(p.face) - Math.abs(q.face))[0];
    if (!back) return [];
    // Un mur tracé en plusieurs morceaux dans le même plan n'en fait qu'un.
    const flush = near.filter((m) => Math.abs(m.face - back.face) < 1);
    if (![-half, half].every((s) => flush.some((m) => m.from - 1 <= s && m.to + 1 >= s))) return [];
    const open = flush.some(({ w, a, b }) => plan.openings.some((o) => {
      if (o.wall !== w.id) return false;
      const turn = Math.sign(b - a), p = a + turn * o.at, q = p + turn * o.width_cm;
      // Le chambranle déborde de 6 cm.
      return Math.min(p, q) - 6 < half && Math.max(p, q) + 6 > -half;
    }));
    const taken = things.some((t) => {
      const [side, below, above] = COVERS[t.model] ?? [15, 20, 20];
      return Math.abs(off(t.x, t.y) - back.face) < 3 && t.nx * n[0] + t.ny * n[1] > 0.5 && Math.abs(slide(t.x, t.y)) < half + side + ((t.count - 1) / 2) * OUTLET_PITCH
        && t.height - below < MIRROR.top && t.height + above > MIRROR.bottom;
    });
    if (open || taken) return [];
    const at = (s: number, d: number): XY => { const k = back.face - f.depth_cm / 2 + d; return [f.x + along[0] * s + n[0] * k, f.y + along[1] * s + n[1] * k]; };
    const pane = (edge: number, deep: number, matter: Matter): Prism => ({
      poly: [at(-half + edge, 0), at(half - edge, 0), at(half - edge, deep), at(-half + edge, deep)], y0: MIRROR.bottom + edge, y1: MIRROR.top - edge, matter, wall: back.w.id,
    });
    return [pane(0, 1.6, 'metal'), pane(1.2, 2.2, 'mirror')];
  });
}

/** Une porte et ce qu'elle relie : son milieu, ses deux bouts et un point de chaque côté. `shut` : elle donne dehors. */
export interface Doorway { id: number; at: XY; line: [XY, XY]; sides: [XY, XY]; shut: boolean }
/** Les sols, couloirs sans nom compris (`room` négatif), ces couloirs, et les portes. */
export interface Passages { floors: Floor[]; halls: Pick<RoomName, 'id' | 'name' | 'x' | 'y'>[]; doors: Doorway[] }
export const inside = (rects: Floor['rects'], [x, y]: XY) => rects.some(([x0, y0, x1, y1]) => x >= x0 && x <= x1 && y >= y0 && y <= y1);

/** Où mène chaque porte. La même réponse sert à la dessiner, ouverte ou fermée, et à laisser passer (`visit.ts`). */
export function passages(plan: { rooms: Passages['halls']; walls: WallView[]; openings: OpeningView[] }, known: Floor[]): Passages {
  const { rooms, walls } = plan;
  const doors = plan.openings.filter((o) => o.kind !== 'window' && o.kind !== 'bay_window').flatMap((o) => {
    const w = walls.find((w) => w.id === o.wall), len = w ? Math.hypot(w.x2 - w.x1, w.y2 - w.y1) : 0;
    if (!w || len < 1) return [];
    const ux = (w.x2 - w.x1) / len, uy = (w.y2 - w.y1) / len, d = o.at + o.width_cm / 2, off = w.thickness_cm / 2 + 25;
    const at: XY = [w.x1 + ux * d, w.y1 + uy * d];
    const half = o.width_cm / 2, end = (k: number): XY => [at[0] + ux * half * k, at[1] + uy * half * k], side = (s: number): XY => [at[0] - uy * off * s, at[1] + ux * off * s];
    return [{ id: o.id, at, line: [end(-1), end(1)] as [XY, XY], sides: [side(1), side(-1)] as [XY, XY], outer: w.kind === 'exterior' }];
  });
  // Un couloir sans nom relie souvent les pièces : on y passe aussi. Dehors, `floors` ne rend rien.
  let all = known;
  const halls: Passages['halls'] = [];
  if (rooms.length) for (const [x, y] of doors.flatMap((d) => d.sides)) {
    if (halls.length >= 12 || all.some((f) => inside(f.rects, [x, y]))) continue;
    const more = floors([...rooms, ...halls, { id: -1 - halls.length, name: '', x, y }], walls);
    if (more.length > all.length) { all = more; halls.push({ id: -1 - halls.length, name: '', x, y }); }
  }
  // Dedans d'un seul côté : elle donne dehors. Aucun sol connu (murs qui ne ferment pas) : le type du mur le dit.
  return { floors: all, halls, doors: doors.map(({ outer, ...d }) => {
    const known = d.sides.filter((p) => all.some((f) => inside(f.rects, p))).length;
    return { ...d, shut: known === 1 || (known === 0 && outer) };
  }) };
}

export function house(plan: Pick<PlanScene, 'walls' | 'openings' | 'stairs' | 'furniture' | 'items' | 'rooms'>, visiting = false, /** Les escaliers qui arrivent du niveau du dessous (`fromBelow`). */ below: ReadonlySet<number> = new Set(), /** Ceux qui mènent au niveau suivant (`links`) : pendant la visite, le plafond s'ouvre au-dessus. */ open: ReadonlySet<number> = new Set()): House {
  const areas = floors(plan.rooms, plan.walls), way = visiting ? passages(plan, areas) : undefined;
  const shut = new Set(way?.doors.filter((d) => d.shut).map((d) => d.id));
  const wells = plan.stairs.filter((s) => below.has(s.id)).flatMap(treads);
  const through = plan.stairs.filter((s) => visiting && open.has(s.id)), shafts = through.flatMap(treads);
  const prisms = [
    ...through.flatMap(shaftPrisms),
    ...plan.walls.flatMap((w) => wallPrisms(w, plan.openings)),
    ...plan.openings.flatMap((o) => leaves(o, plan.walls.find((w) => w.id === o.wall), visiting, shut.has(o.id))),
    ...plan.stairs.flatMap((s) => stairPrisms(s, plan.walls, below.has(s.id))),
    ...plan.furniture.flatMap(furniturePrisms),
  ];
  // Le moteur d'un bain à remous est sous la baignoire : un boîtier au sol, pas un appareil posé dedans.
  const baths = plan.furniture.filter((f) => f.kind === 'bathtub').map((f) => {
    const back = placer(0, 0, -f.angle);
    return (t: Thing) => { const [[x, y]] = back([[t.x - f.x, t.y - f.y]]); return Math.abs(x) <= f.width_cm / 2 && Math.abs(y) <= f.depth_cm / 2; };
  });
  const things = plan.items.filter((i) => !UNSEEN.has(i.name)).map(thing).map((t) => (['appliance', 'pump', 'motor'].includes(t.model) && baths.some((inside) => inside(t)) ? { ...t, model: 'device', height: 0 } : t)).map((t, _, all) => overHob(t, all));
  prisms.push(...mirrors(plan, areas, things));
  // Ce qui est sous le sol ne compte pas dans l'étendue du niveau.
  const xy = [...prisms.filter((p) => p.y1 > 0).flatMap((p) => p.poly), ...wells.flat(), ...things.map((t): XY => [t.x, t.y])];
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const [x, y] of xy) { box.x0 = Math.min(box.x0, x); box.x1 = Math.max(box.x1, x); box.y0 = Math.min(box.y0, y); box.y1 = Math.max(box.y1, y); }
  return { ...(way && { passages: way }), wells, shafts, prisms, things, pieces: plan.furniture.flatMap(furniturePieces), floors: areas, box: xy.length ? box : { x0: 0, y0: 0, x1: 0, y1: 0 } };
}
