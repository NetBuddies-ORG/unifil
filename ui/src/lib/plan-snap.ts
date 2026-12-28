// Géométrie locale du plan de position : aimantation des murs (coins, jonctions en T, guides d'alignement),
// manipulation directe (redimensionnement, rotation, ouvertures, escaliers, cote à la volée), bornage de
// caméra, estimation de l'échelle d'impression et arcs visuels interrupteur ↔ lampe.
// Le cœur Rust reste la seule source de vérité une fois la commande appliquée.
import type { OpeningKind, PlanScene, StairShape, Stroke } from './types';

export const PLAN_MAX = 10_000;
export const PLAN_MIN_WALL = 10;
export const PLAN_GRID = 10;
/** Demi-pas de la grille (5 cm) pour déplacer et poser les éléments avec un demi-point de précision supplémentaire. */
export const PLAN_MOVE_GRID = 5;
export const DRAG_THRESHOLD_PX = 6;
/** Bornes en centimètres identiques à `crates/core-model/src/plan.rs`. */
export const FURNITURE_CM: readonly [number, number] = [20, 1_000];
export const ZONE_CM: readonly [number, number] = [20, 3_000];
export const IMAGE_CM: readonly [number, number] = [20, 3_000];
export const OPENING_CM: readonly [number, number] = [30, 600];
export const STAIR_WIDTH_CM: readonly [number, number] = [20, 300];
export const STAIR_SPIRAL_CM: readonly [number, number] = [50, 300];
export const STAIR_FLIGHT_CM: readonly [number, number] = [10, 1_000];
/** Volées d'un escalier qui tourne (en angle, marches tournantes) : dès 0 cm, il commence ou finit sur son virage. */
export const STAIR_TURN_FLIGHT_CM: readonly [number, number] = [0, 1_000];
/** Largeur et longueur d'un nouvel escalier droit (`plan::STAIR_CM` dans le cœur). */
export const DEFAULT_STAIR_CM: readonly [number, number] = [90, 300];
export const DEFAULT_ZONE_CM: readonly [number, number] = [200, 150];
const STEP_CM = 25;
/** Rayon d'aimantation d'un coin (point d'ancrage), en pixels d'écran. */
export const CORNER_REACH_PX = 18;

export type Point2D = { x: number; y: number };
export type WallSegment = { id: number; x1: number; y1: number; x2: number; y2: number; thickness_cm: number };
export type GuideLine = { x1: number; y1: number; x2: number; y2: number };
/** Écart entre deux murs parallèles, égal à un écart voisin (comme les « espacements égaux » de Figma). */
export type SpacingMark = GuideLine & { len: number };
export type WallSnap = {
  p: Point2D;
  /** Accroché à un coin existant (fermeture d'une pièce). */
  corner: boolean;
  /** Accroché à l'axe d'un mur existant (jonction en T). */
  onWall: boolean;
  /** Lignes guides temporaires : axe aligné sur un coin, ou face alignée sur la face d'un mur d'une autre épaisseur. */
  guides: GuideLine[];
  /** Écarts égaux entre murs parallèles (au moins deux marques quand il y en a). */
  spacing: SpacingMark[];
  /** Murs existants de même longueur que le mur en cours de tracé. */
  same: GuideLine[];
};

export type OpeningSlot = {
  wall: number;
  at: number;
  width: number;
  thick: number;
  ux: number;
  uy: number;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  /** Côté du mur où se trouve le pointeur (`1` à droite du tracé, `-1` à gauche) : oriente la pose d'une porte. */
  side?: 1 | -1;
  /** Longueur totale du mur porteur (cm), pour afficher les cotes jusqu'aux deux extrémités. */
  wallLen?: number;
};

export const clampPlan = (v: number) => Math.max(0, Math.min(PLAN_MAX, v));
export const gridPlan = (v: number) => clampPlan(Math.round(v / PLAN_GRID) * PLAN_GRID);
/** Aimante le déplacement d'un élément sur la demi-grille (5 cm), ou au centimètre en mode libre (Maj). */
export const movePlan = (v: number, free = false) =>
  clampPlan(free ? Math.round(v) : Math.round(v / PLAN_MOVE_GRID) * PLAN_MOVE_GRID);

/** Curseur CSS de redimensionnement orienté selon une direction en degrés horaires (0° = horizontal, 90° = vertical). */
export function resizeCursor(angleDeg: number): 'ew-resize' | 'nwse-resize' | 'ns-resize' | 'nesw-resize' {
  const a = ((angleDeg % 180) + 180) % 180;
  if (a < 22.5 || a >= 157.5) return 'ew-resize';
  if (a < 67.5) return 'nwse-resize';
  if (a < 112.5) return 'ns-resize';
  return 'nesw-resize';
}

/** Le mur le plus proche de `p` : projection (`along`, depuis le départ), distance et côté. */
export function nearestWall(p: Point2D, walls: readonly WallSegment[], skipCorner?: Point2D) {
  let best: { wall: WallSegment; ux: number; uy: number; len: number; along: number; d: number; side: number } | null = null;
  for (const wall of walls) {
    if (skipCorner && ((wall.x1 === skipCorner.x && wall.y1 === skipCorner.y) || (wall.x2 === skipCorner.x && wall.y2 === skipCorner.y))) {
      continue;
    }
    const dx = wall.x2 - wall.x1, dy = wall.y2 - wall.y1, len = Math.hypot(dx, dy);
    if (!len) continue;
    const ux = dx / len, uy = dy / len;
    const along = Math.max(0, Math.min(len, (p.x - wall.x1) * ux + (p.y - wall.y1) * uy));
    const rx = p.x - wall.x1 - ux * along, ry = p.y - wall.y1 - uy * along, d = Math.hypot(rx, ry);
    if (!best || d < best.d) best = { wall, ux, uy, len, along, d, side: rx * -uy + ry * ux < 0 ? -1 : 1 };
  }
  return best;
}

type Dir = 'h' | 'v' | 'o' | null;
const touches = (w: WallSegment, c?: Point2D | null) =>
  !!c && ((w.x1 === c.x && w.y1 === c.y) || (w.x2 === c.x && w.y2 === c.y));
const wallLen = (w: WallSegment) => Math.round(Math.hypot(w.x2 - w.x1, w.y2 - w.y1));

/**
 * Murs parallèles à l'axe `axis` (« y » : murs horizontaux, repérés par leur y ; « x » : murs verticaux) qui
 * recouvrent l'intervalle `[lo, hi]` sur l'autre axe, à `pad` près. Renvoie leurs positions distinctes, triées.
 */
function parallelLines(walls: readonly WallSegment[], axis: 'x' | 'y', lo: number, hi: number, pad: number, skip?: Point2D) {
  const out = new Set<number>();
  for (const w of walls) {
    if (touches(w, skip)) continue;
    if (axis === 'y' ? w.y1 !== w.y2 || w.x1 === w.x2 : w.x1 !== w.x2 || w.y1 === w.y2) continue;
    const a = axis === 'y' ? Math.min(w.x1, w.x2) : Math.min(w.y1, w.y2);
    const b = axis === 'y' ? Math.max(w.x1, w.x2) : Math.max(w.y1, w.y2);
    if (a <= hi + pad && b >= lo - pad) out.add(axis === 'y' ? w.y1 : w.x1);
  }
  return [...out].sort((m, n) => m - n);
}

/** Positions à écarts égaux depuis les murs parallèles voisins de `v` : prolongement d'une série, ou milieu. */
function spacingCandidates(lines: readonly number[], v: number): { v: number; marks: [number, number][] }[] {
  const before = lines.filter((l) => l < v - 0.5).reverse();
  const after = lines.filter((l) => l > v + 0.5);
  const out: { v: number; marks: [number, number][] }[] = [];
  if (before.length >= 2) {
    const c = 2 * before[0] - before[1];
    out.push({ v: c, marks: [[before[1], before[0]], [before[0], c]] });
  }
  if (after.length >= 2) {
    const c = 2 * after[0] - after[1];
    out.push({ v: c, marks: [[c, after[0]], [after[0], after[1]]] });
  }
  if (before.length && after.length && (after[0] - before[0]) % 2 === 0) {
    const c = (before[0] + after[0]) / 2;
    out.push({ v: c, marks: [[before[0], c], [c, after[0]]] });
  }
  return out;
}

/** Valeurs où la face d'un mur d'épaisseur `thick` affleure la face d'un mur parallèle d'une autre épaisseur. */
function faceCandidates(walls: readonly WallSegment[], axis: 'x' | 'y', thick: number, skip?: Point2D) {
  const out: { v: number; face: number; wall: WallSegment }[] = [];
  if (!thick) return out;
  for (const w of walls) {
    if (touches(w, skip) || w.thickness_cm === thick) continue;
    if (axis === 'y' ? w.y1 !== w.y2 : w.x1 !== w.x2) continue;
    const at = axis === 'y' ? w.y1 : w.x1;
    for (const s of [-1, 1]) {
      const v = at + (s * (w.thickness_cm - thick)) / 2;
      if (Number.isInteger(v)) out.push({ v, face: at + (s * w.thickness_cm) / 2, wall: w });
    }
  }
  return out;
}

/**
 * Aimante un point de mur :
 * 1. sur un coin existant proche ;
 * 2. sur l'axe d'un mur existant (jonction en T), en privilégiant l'intersection H/V depuis `from` ;
 * 3. sur l'horizontale ou la verticale de `from`, puis, axe par axe, sur le repère le plus proche : axe d'un coin,
 *    face d'un mur d'une autre épaisseur (`thick` est l'épaisseur du mur tracé), écart égal entre murs parallèles ;
 *    à défaut sur la grille. Un mur H/V s'aimante aussi à la longueur d'un mur existant.
 * Hors coin et hors mode libre, le point retenu est ensuite annoté (guides, écarts égaux, même longueur).
 */
export function snapWall(
  p: Point2D,
  corners: readonly Point2D[],
  walls: readonly WallSegment[],
  k: number,
  from: Point2D | null,
  free: boolean,
  skip?: Point2D,
  thick = 0,
): WallSnap {
  const reach = 12 / k;
  const bare = (q: Point2D, corner: boolean, onWall: boolean): WallSnap => ({ p: q, corner, onWall, guides: [], spacing: [], same: [] });
  // 1. Coin existant : le point d'ancrage attire de plus loin que le reste, pour repartir facilement d'un bout de mur.
  let bestCorner: Point2D | null = null, bestCornerDist = CORNER_REACH_PX / k;
  for (const c of corners) {
    if (skip && c.x === skip.x && c.y === skip.y) continue;
    const d = Math.hypot(c.x - p.x, c.y - p.y);
    if (d < bestCornerDist) { bestCornerDist = d; bestCorner = c; }
  }
  if (bestCorner) return bare(bestCorner, true, false);
  if (free) {
    return bare({ x: gridPlan(p.x), y: gridPlan(p.y) }, false, false);
  }

  let dir: Dir = null;
  if (from) {
    const dx = Math.abs(p.x - from.x), dy = Math.abs(p.y - from.y);
    dir = dy < dx * 0.14 ? 'h' : dx < dy * 0.14 ? 'v' : 'o';
  }

  // 2. Jonction en T sur un mur existant.
  if (from && (dir === 'h' || dir === 'v')) {
    let bestInter: Point2D | null = null, bestInterDist = reach;
    for (const wall of walls) {
      if (touches(wall, skip)) continue;
      let t = -1, qx = 0, qy = 0;
      if (dir === 'h' && Math.abs(wall.y2 - wall.y1) > 1e-6) {
        t = (from.y - wall.y1) / (wall.y2 - wall.y1);
        qx = wall.x1 + t * (wall.x2 - wall.x1);
        qy = from.y;
      } else if (dir === 'v' && Math.abs(wall.x2 - wall.x1) > 1e-6) {
        t = (from.x - wall.x1) / (wall.x2 - wall.x1);
        qx = from.x;
        qy = wall.y1 + t * (wall.y2 - wall.y1);
      }
      if (t > 0.001 && t < 0.999) {
        const q = { x: clampPlan(Math.round(qx)), y: clampPlan(Math.round(qy)) };
        if (Math.hypot(q.x - from.x, q.y - from.y) < PLAN_MIN_WALL) continue;
        const d = Math.hypot(q.x - p.x, q.y - p.y);
        if (d < bestInterDist) { bestInterDist = d; bestInter = q; }
      }
    }
    if (bestInter) return annotate(bare(bestInter, false, true), corners, walls, from, dir, thick, skip, reach);
  }
  const near = nearestWall(p, walls, skip);
  if (near && near.d < reach && near.along > 1 && near.along < near.len - 1) {
    const q = {
      x: clampPlan(Math.round(near.wall.x1 + near.ux * near.along)),
      y: clampPlan(Math.round(near.wall.y1 + near.uy * near.along)),
    };
    if (!from || Math.hypot(q.x - from.x, q.y - from.y) >= PLAN_MIN_WALL) {
      return annotate(bare(q, false, true), corners, walls, from, dir, thick, skip, reach);
    }
  }

  // 3. Horizontale ou verticale depuis `from`, puis repères d'alignement axe par axe, puis grille.
  let x = gridPlan(p.x), y = gridPlan(p.y);
  const lockX = dir === 'v', lockY = dir === 'h';
  if (lockX) x = from!.x;
  if (lockY) y = from!.y;

  const guideReach = 10 / k;
  const pick = (axis: 'x' | 'y'): number | null => {
    const v = axis === 'x' ? p.x : p.y;
    const offers: number[] = [];
    for (const c of corners) {
      if (skip && c.x === skip.x && c.y === skip.y) continue;
      if (from && c.x === from.x && c.y === from.y) continue;
      offers.push(axis === 'x' ? c.x : c.y);
    }
    // Faces et écarts égaux ne valent que pour un mur parallèle : vertical pour x, horizontal pour y.
    if (dir === null || (axis === 'x' ? dir === 'v' : dir === 'h')) {
      for (const f of faceCandidates(walls, axis, thick, skip)) offers.push(f.v);
      const other = axis === 'x' ? p.y : p.x;
      for (const c of spacingCandidates(parallelLines(walls, axis, other, other, reach, skip), v)) offers.push(c.v);
    }
    // Le premier repère trouvé l'emporte à distance égale : coin, puis face, puis écart.
    let best: number | null = null, bestD = guideReach;
    for (const c of offers) {
      const d = Math.abs(v - c);
      if (d < bestD - 1e-9) { bestD = d; best = c; }
    }
    return best;
  };
  const ax = lockX ? null : pick('x');
  const ay = lockY ? null : pick('y');
  if (ax !== null) x = ax;
  if (ay !== null) y = ay;

  // Même longueur qu'un mur existant, sur l'axe libre d'un mur horizontal ou vertical.
  if (from && (lockX || lockY) && (lockX ? ay : ax) === null) {
    const cur = lockX ? p.y - from.y : p.x - from.x;
    const sign = cur < 0 ? -1 : 1;
    let best: number | null = null, bestD = guideReach;
    for (const w of walls) {
      if (touches(w, skip)) continue;
      const len = wallLen(w);
      const d = Math.abs(Math.abs(cur) - len);
      if (len >= PLAN_MIN_WALL && d < bestD) { bestD = d; best = len; }
    }
    if (best !== null) {
      const end = clampPlan((lockX ? from.y : from.x) + sign * best);
      if (lockX) y = end; else x = end;
    }
  }

  return annotate(bare({ x, y }, false, false), corners, walls, from, dir, thick, skip, reach);
}

/** Ajoute à un point déjà aimanté les repères qu'il respecte exactement : guides, écarts égaux, même longueur. */
function annotate(
  s: WallSnap,
  corners: readonly Point2D[],
  walls: readonly WallSegment[],
  from: Point2D | null,
  dir: Dir,
  thick: number,
  skip: Point2D | undefined,
  reach: number,
): WallSnap {
  const { x, y } = s.p;
  // Axe aligné : le coin le plus proche sur la même verticale, puis sur la même horizontale.
  let gx: Point2D | null = null, gy: Point2D | null = null;
  for (const c of corners) {
    if ((skip && c.x === skip.x && c.y === skip.y) || (from && c.x === from.x && c.y === from.y)) continue;
    if (c.x === x && c.y !== y && (!gx || Math.abs(c.y - y) < Math.abs(gx.y - y))) gx = c;
    if (c.y === y && c.x !== x && (!gy || Math.abs(c.x - x) < Math.abs(gy.x - x))) gy = c;
  }
  if (gx) s.guides.push({ x1: gx.x, y1: gx.y, x2: x, y2: y });
  if (gy) s.guides.push({ x1: gy.x, y1: gy.y, x2: x, y2: y });

  // Face alignée : la face du mur tracé prolonge celle d'un mur parallèle d'une autre épaisseur.
  for (const axis of ['x', 'y'] as const) {
    if (!(dir === null || (axis === 'x' ? dir === 'v' : dir === 'h'))) continue;
    const v = axis === 'x' ? x : y;
    const other = axis === 'x' ? y : x;
    let best: { face: number; at: number } | null = null;
    for (const f of faceCandidates(walls, axis, thick, skip)) {
      if (f.v !== v) continue;
      const a = axis === 'x' ? f.wall.y1 : f.wall.x1, b = axis === 'x' ? f.wall.y2 : f.wall.x2;
      const at = Math.abs(a - other) < Math.abs(b - other) ? a : b;
      if (!best || Math.abs(at - other) < Math.abs(best.at - other)) best = { face: f.face, at };
    }
    if (best) {
      const end = axis === 'x' ? y : x;
      s.guides.push(axis === 'x'
        ? { x1: best.face, y1: best.at, x2: best.face, y2: end }
        : { x1: best.at, y1: best.face, x2: end, y2: best.face });
    }
  }

  // Écarts égaux entre murs parallèles, mesurés au droit du point (ou du mur en cours).
  for (const axis of ['x', 'y'] as const) {
    if (!(dir === null || (axis === 'x' ? dir === 'v' : dir === 'h'))) continue;
    const v = axis === 'x' ? x : y;
    const other = axis === 'x' ? y : x;
    const lo = from ? Math.min(other, axis === 'x' ? from.y : from.x) : other;
    const hi = from ? Math.max(other, axis === 'x' ? from.y : from.x) : other;
    const hit = spacingCandidates(parallelLines(walls, axis, lo, hi, reach, skip), v).find((c) => c.v === v);
    if (hit) {
      for (const [a, b] of hit.marks) {
        s.spacing.push(axis === 'x'
          ? { x1: a, y1: other, x2: b, y2: other, len: b - a }
          : { x1: other, y1: a, x2: other, y2: b, len: b - a });
      }
    }
  }

  // Même longueur qu'un mur existant : le plus proche du point.
  if (from) {
    const len = Math.round(Math.hypot(x - from.x, y - from.y));
    let best: WallSegment | null = null, bestD = Infinity;
    for (const w of walls) {
      if (touches(w, skip) || wallLen(w) !== len || len < PLAN_MIN_WALL) continue;
      const d = Math.hypot((w.x1 + w.x2) / 2 - x, (w.y1 + w.y2) / 2 - y);
      if (d < bestD) { bestD = d; best = w; }
    }
    if (best) s.same.push({ x1: best.x1, y1: best.y1, x2: best.x2, y2: best.y2 }, { x1: from.x, y1: from.y, x2: x, y2: y });
  }
  return s;
}

const DOOR_ANGLE = Math.PI / 6;

/** Traits d'aperçu d'une ouverture sur son emplacement (mêmes proportions que `plan::opening_view` du cœur). */
export function openingPreviewLines(slot: OpeningSlot, kind: OpeningKind, flip = 0): { solid: Stroke[]; dashed: Stroke[] } {
  const { ux, uy, width, thick } = slot;
  const nx = -uy, ny = ux, half = thick / 2;
  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
  const pt = (along: number, across: number): [number, number] => [
    slot.x1 + ux * along + nx * across,
    slot.y1 + uy * along + ny * across,
  ];
  const rectAt = (a0: number, a1: number, c0: number, c1: number): Stroke => [
    pt(a0, c0), pt(a1, c0), pt(a1, c1), pt(a0, c1), pt(a0, c0),
  ];
  const solid: Stroke[] = [
    [pt(0, -half), pt(0, half)],
    [pt(width, -half), pt(width, half)],
  ];
  const dashed: Stroke[] = [];
  const addLeaf = (hinge: number, dir: number, side: number, leaf: number) => {
    const lt = clamp(leaf * 0.06, 3, 5);
    const sin = Math.sin(DOOR_ANGLE), cos = Math.cos(DOOR_ANGLE);
    const ta = -dir * lt * sin, tc = side * lt * cos;
    const p0 = pt(hinge, side * half);
    const p1 = pt(hinge + dir * leaf * cos, side * (half + leaf * sin));
    const p2 = pt(hinge + dir * leaf * cos + ta, side * (half + leaf * sin) + tc);
    const p3 = pt(hinge + ta, side * half + tc);
    solid.push([p0, p1, p2, p3, p0]);
    const arc: Stroke = [];
    for (let i = 0; i <= 10; i++) {
      const a = (i / 10) * DOOR_ANGLE;
      arc.push(pt(hinge + dir * leaf * Math.cos(a), side * (half + leaf * Math.sin(a))));
    }
    dashed.push(arc);
  };
  if (kind === 'window') {
    solid.push([pt(0, -half), pt(width, -half)], [pt(0, half), pt(width, half)]);
    const frame = Math.min(clamp(width * 0.05, 3, 5), width * 0.25);
    const fh = clamp(half * 0.45, 2.2, 4.5);
    const gg = clamp(fh * 0.38, 1, 2);
    solid.push(rectAt(0, frame, -fh, fh), rectAt(width - frame, width, -fh, fh));
    solid.push([pt(frame, -gg), pt(width - frame, -gg)], [pt(frame, gg), pt(width - frame, gg)]);
  } else if (kind === 'bay_window') {
    solid.push([pt(0, -half), pt(width, -half)], [pt(0, half), pt(width, half)]);
    const frame = Math.min(clamp(width * 0.03, 3, 5), width * 0.2);
    const ro = clamp(half * 0.55, 3, 6);
    const gap = clamp(ro * 0.12, 0.4, 0.8);
    const inner0 = frame, inner1 = width - frame, mid = (inner0 + inner1) / 2;
    const ov = clamp((inner1 - inner0) * 0.03, 2, 5);
    const s = (flip & 1) === 0 ? 1 : -1;
    solid.push(rectAt(0, inner0, -ro, ro), rectAt(inner1, width, -ro, ro));
    solid.push(rectAt(inner0, mid + ov, -s * ro, -s * gap), rectAt(mid - ov, inner1, s * gap, s * ro));
  } else if (kind === 'garage') {
    const side = (flip & 2) === 0 ? 1 : -1;
    const depth = clamp(width * 0.8, 60, 220);
    solid.push([pt(0, 0), pt(width, 0)]);
    const a = side * half, b = side * (half + depth);
    dashed.push([pt(0, a), pt(0, b), pt(width, b), pt(width, a)]);
  } else if (kind === 'double_door') {
    const side = (flip & 2) === 0 ? 1 : -1;
    const frame = Math.min(clamp(width * 0.05, 2.5, 4.5), width * 0.2);
    const jambH = Math.min(half * 2, 12);
    const ja = side * (half - jambH), jb = side * half;
    solid.push(rectAt(0, frame, ja, jb), rectAt(width - frame, width, ja, jb));
    const leaf = Math.max((width - 2 * frame) / 2, width * 0.25);
    addLeaf(frame, 1, side, leaf);
    addLeaf(width - frame, -1, side, leaf);
  } else if (kind === 'sliding_door') {
    const frame = Math.min(clamp(width * 0.05, 2.5, 4.5), width * 0.2);
    const jh = Math.min(half, 5);
    const inner0 = frame, inner1 = width - frame, inner = Math.max(inner1 - inner0, 1);
    const leaf = inner * 0.62, lh = Math.min(2, half * 0.45);
    solid.push(rectAt(0, inner0, -jh, jh), rectAt(inner1, width, -jh, jh));
    const openLen = inner - leaf;
    const arrow = clamp(openLen * 0.35, 2.5, 5);
    const ah = Math.min(arrow * 0.7, half * 0.7);
    if ((flip & 1) === 0) {
      const end = inner0 + leaf;
      solid.push(rectAt(inner0, end, -lh, lh));
      dashed.push([pt(end, 0), pt(inner1, 0)]);
      const tip = end + openLen * 0.28;
      solid.push([pt(tip + arrow, -ah), pt(tip, 0), pt(tip + arrow, ah)]);
    } else {
      const start = inner1 - leaf;
      solid.push(rectAt(start, inner1, -lh, lh));
      dashed.push([pt(inner0, 0), pt(start, 0)]);
      const tip = start - openLen * 0.28;
      solid.push([pt(tip - arrow, -ah), pt(tip, 0), pt(tip - arrow, ah)]);
    }
  } else {
    const side = (flip & 2) === 0 ? 1 : -1;
    const frame = Math.min(clamp(width * 0.05, 2.5, 4.5), width * 0.2);
    const jambH = Math.min(half * 2, 12);
    const ja = side * (half - jambH), jb = side * half;
    solid.push(rectAt(0, frame, ja, jb), rectAt(width - frame, width, ja, jb));
    const leaf = Math.max(width - 2 * frame, width * 0.5);
    const far = (flip & 1) !== 0;
    addLeaf(far ? width - frame : frame, far ? -1 : 1, side, leaf);
  }
  return { solid, dashed };
}

/** Tourne un point local de `angle` degrés (sens horaire) puis le place autour de `(cx, cy)`. */
export function localToWorld(cx: number, cy: number, angle: number, px: number, py: number): [number, number] {
  const rad = (angle * Math.PI) / 180;
  const sin = Math.sin(rad), cos = Math.cos(rad);
  return [cx + px * cos - py * sin, cy + px * sin + py * cos];
}

/** Les 4 coins (TL, TR, BR, BL) d'un rectangle centré sur `(cx, cy)`, tourné de `angle` degrés horaires. */
export function rectCorners(cx: number, cy: number, w: number, h: number, angle: number): Stroke {
  const hw = w / 2, hh = h / 2;
  return [
    localToWorld(cx, cy, angle, -hw, -hh),
    localToWorld(cx, cy, angle, hw, -hh),
    localToWorld(cx, cy, angle, hw, hh),
    localToWorld(cx, cy, angle, -hw, hh),
  ];
}

/** Position de la poignée de rotation déportée au-dessus du bord haut local d'un élément. */
export function rotateHandlePos(cx: number, cy: number, halfHeight: number, angle: number, extraCm: number): { stem: Point2D; handle: Point2D } {
  const s = localToWorld(cx, cy, angle, 0, -halfHeight);
  const h = localToWorld(cx, cy, angle, 0, -(halfHeight + extraCm));
  return { stem: { x: s[0], y: s[1] }, handle: { x: h[0], y: h[1] } };
}

/** Angle entier `0..359` (sens horaire, 0° vers le haut) depuis `(cx, cy)` vers `pointer`. Aimanté tous les 15° hors mode libre. */
export function angleFromCenter(cx: number, cy: number, pointer: Point2D, free: boolean): number {
  const deg = (Math.atan2(pointer.x - cx, -(pointer.y - cy)) * 180) / Math.PI;
  const step = free ? 1 : 15;
  const snapped = Math.round(deg / step) * step;
  return ((snapped % 360) + 360) % 360;
}

const CORNER_SIGNS: readonly (readonly [number, number])[] = [[-1, -1], [1, -1], [1, 1], [-1, 1]];

/**
 * Redimensionne un rectangle centré tourné en tirant l'un de ses 4 coins (0=TL, 1=TR, 2=BR, 3=BL),
 * en gardant le coin opposé fixe.
 */
export function resizeRectCorner(
  orig: { x: number; y: number; w: number; h: number; angle: number },
  corner: 0 | 1 | 2 | 3,
  pointer: Point2D,
  bounds: { minW: number; maxW: number; minH: number; maxH: number },
  keepAspect: boolean,
  free: boolean,
): { x: number; y: number; w: number; h: number } {
  const [sx, sy] = CORNER_SIGNS[corner];
  const rad = (orig.angle * Math.PI) / 180;
  const ux = Math.cos(rad), uy = Math.sin(rad);
  const vx = -uy, vy = ux;
  const [ax, ay] = localToWorld(orig.x, orig.y, orig.angle, -sx * orig.w / 2, -sy * orig.h / 2);
  const rx = pointer.x - ax, ry = pointer.y - ay;
  const rawW = (rx * ux + ry * uy) * sx;
  const rawH = (rx * vx + ry * vy) * sy;
  const step = free ? 1 : 5;
  const snap = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, Math.round(v / step) * step));
  let w: number, h: number;
  if (keepAspect && orig.w > 0 && orig.h > 0) {
    const aspect = orig.h / orig.w;
    const minW = Math.max(bounds.minW, Math.ceil(bounds.minH / aspect));
    const maxW = Math.min(bounds.maxW, Math.floor(bounds.maxH / aspect));
    const cand = Math.max(rawW, rawH / aspect);
    w = snap(cand, minW, Math.max(minW, maxW));
    h = Math.max(bounds.minH, Math.min(bounds.maxH, Math.round(w * aspect)));
  } else {
    w = snap(rawW, bounds.minW, bounds.maxW);
    h = snap(rawH, bounds.minH, bounds.maxH);
  }
  const nx = clampPlan(Math.round(ax + (sx * w / 2) * ux + (sy * h / 2) * vx));
  const ny = clampPlan(Math.round(ay + (sx * w / 2) * uy + (sy * h / 2) * vy));
  return { x: nx, y: ny, w, h };
}

/** Redimensionne une ouverture en tirant son début (`start`) ou sa fin (`end`) le long de son mur. */
export function resizeOpeningEnd(
  wall: WallSegment,
  orig: { at: number; width_cm: number },
  side: 'start' | 'end',
  pointer: Point2D,
  free: boolean,
): OpeningSlot | null {
  const dx = wall.x2 - wall.x1, dy = wall.y2 - wall.y1, len = Math.hypot(dx, dy);
  const wallLen = Math.round(len);
  if (wallLen < OPENING_CM[0] || len <= 0) return null;
  const ux = dx / len, uy = dy / len;
  const step = free ? 1 : 5;
  const proj = (pointer.x - wall.x1) * ux + (pointer.y - wall.y1) * uy;
  const snapped = Math.max(0, Math.min(wallLen, Math.round(proj / step) * step));
  const maxW = Math.min(OPENING_CM[1], wallLen);
  let at: number, width: number;
  if (side === 'end') {
    at = Math.max(0, Math.min(wallLen - OPENING_CM[0], orig.at));
    width = Math.max(OPENING_CM[0], Math.min(Math.min(maxW, wallLen - at), snapped - at));
  } else {
    const far = Math.max(OPENING_CM[0], Math.min(wallLen, orig.at + orig.width_cm));
    width = Math.max(OPENING_CM[0], Math.min(Math.min(maxW, far), far - snapped));
    at = far - width;
  }
  return {
    wall: wall.id,
    at,
    width,
    thick: wall.thickness_cm,
    ux,
    uy,
    x1: wall.x1 + ux * at,
    y1: wall.y1 + uy * at,
    x2: wall.x1 + ux * (at + width),
    y2: wall.y1 + uy * (at + width),
    wallLen,
  };
}

/** Traits d'aperçu d'un escalier droit par défaut, centré sur `(x, y)` (mêmes proportions que `plan::straight_stair`). */
export function straightStairPreview(x: number, y: number, w = DEFAULT_STAIR_CM[0], l = DEFAULT_STAIR_CM[1]): { outline: Stroke; lines: Stroke[] } {
  return stairPreview({ x, y, width_cm: w, length_cm: l, length2_cm: 0, angle: 0, shape: 'straight', mirror: false });
}

/** Traits d'aperçu d'un escalier (droit, en angle, à marches tournantes ou colimaçon), identiques à `plan::stair_view`. */
export function stairPreview(s: {
  x: number;
  y: number;
  width_cm: number;
  length_cm: number;
  length2_cm: number;
  angle: number;
  shape: StairShape;
  mirror: boolean;
}): { outline: Stroke; lines: Stroke[] } {
  const at = ([px, py]: [number, number]) => localToWorld(s.x, s.y, s.angle, px, py);
  const head = (tip: [number, number], dx: number, dy: number, sz: number): Stroke => {
    const nx = -dy, ny = dx;
    return [
      [tip[0] - dx * sz + nx * sz, tip[1] - dy * sz + ny * sz],
      tip,
      [tip[0] - dx * sz - nx * sz, tip[1] - dy * sz - ny * sz],
    ];
  };
  let localOutline: Stroke;
  let localLines: Stroke[];
  if (s.shape === 'quarter' || s.shape === 'winder') {
    const w = s.width_cm, l1 = s.length_cm, l2 = s.length2_cm;
    const cw = w + l2, ch = l1 + w;
    const sx = s.mirror ? -1 : 1;
    const pt = (x: number, y: number): [number, number] => [sx * (x - cw / 2), y - ch / 2];
    // Une volée de 0 cm n'a ni marche ni coin : seuls les vrais coins restent (`plan::quarter_stair`).
    localOutline = l1 > 0 && l2 > 0 ? [pt(0, 0), pt(cw, 0), pt(cw, w), pt(w, w), pt(w, ch), pt(0, ch)]
      : l1 > 0 ? [pt(0, 0), pt(w, 0), pt(w, ch), pt(0, ch)]
      : [pt(0, 0), pt(cw, 0), pt(cw, w), pt(0, w)];
    localLines = [[...localOutline, localOutline[0]]];
    const stepsOf = (l: number) => (l > 0 ? Math.max(1, Math.round(l / STEP_CM)) : 0);
    const steps1 = stepsOf(l1), step1 = steps1 ? l1 / steps1 : 0;
    for (let i = 0; i < steps1; i++) localLines.push([pt(0, w + step1 * i), pt(w, w + step1 * i)]);
    const steps2 = stepsOf(l2), step2 = steps2 ? l2 / steps2 : 0;
    for (let i = 0; i < steps2; i++) localLines.push([pt(w + step2 * i, 0), pt(w + step2 * i, w)]);
    if (s.shape === 'winder') {
      // Trois marches tournantes en éventail depuis le coin intérieur, 30° chacune (`plan::quarter_stair`).
      const cut = w * (1 - Math.tan(Math.PI / 6));
      localLines.push([pt(w, w), pt(0, cut)], [pt(w, w), pt(cut, 0)]);
    }
    const endPt = pt(cw - step2 / 2, w / 2);
    localLines.push([pt(w / 2, ch - step1 / 2), pt(w / 2, w / 2), endPt]);
    localLines.push(head(endPt, sx, 0, Math.min(w / 4, 15)));
  } else if (s.shape === 'spiral') {
    const d = s.width_cm, r = d / 2, post = Math.max(6, d * 0.07);
    const dir = s.mirror ? -1 : 1;
    const polar = (rad: number, deg: number): [number, number] => {
      const a = ((90 + dir * deg) * Math.PI) / 180;
      return [rad * Math.cos(a), rad * Math.sin(a)];
    };
    localOutline = Array.from({ length: 32 }, (_, i) => polar(r, (i * 360) / 32));
    const postRing: Stroke = Array.from({ length: 17 }, (_, i) => polar(post, (i * 360) / 16));
    localLines = [[...localOutline, localOutline[0]], postRing];
    for (let i = 0; i <= 12; i++) {
      const deg = (i * 300) / 12;
      localLines.push([polar(post, deg), polar(r, deg)]);
    }
  } else {
    const hw = s.width_cm / 2, hl = s.length_cm / 2;
    localOutline = [[-hw, -hl], [hw, -hl], [hw, hl], [-hw, hl]];
    localLines = [[...localOutline, localOutline[0]]];
    const steps = Math.max(1, Math.round(s.length_cm / STEP_CM)), step = s.length_cm / steps;
    for (let i = 1; i < steps; i++) {
      const sy = -hl + step * i;
      localLines.push([[-hw, sy], [hw, sy]]);
    }
    // D'une seule marche, la flèche traverse toute la volée (`plan::straight_stair`).
    const inset = steps > 1 ? step / 2 : 0;
    const top = -hl + inset;
    localLines.push([[0, hl - inset], [0, top]]);
    localLines.push(head([0, top], 0, -1, Math.min(hw / 2, 15)));
  }
  return {
    outline: localOutline.map(at),
    lines: localLines.map((l) => l.map(at)),
  };
}

export type QuarterStairHandle = 'flight1' | 'flight2' | 'inner' | 'outer';

/** Positions des poignées d'un escalier en angle (bouts des 2 volées, coin intérieur de largeur et coin extérieur du palier). */
export function quarterStairHandles(s: {
  x: number; y: number; width_cm: number; length_cm: number; length2_cm: number; angle: number; mirror: boolean;
}): { flight1: Point2D; flight2: Point2D; inner: Point2D; outer: Point2D } {
  const cw = s.width_cm + s.length2_cm, ch = s.length_cm + s.width_cm;
  const sx = s.mirror ? -1 : 1;
  const f1 = localToWorld(s.x, s.y, s.angle, sx * (s.width_cm / 2 - cw / 2), ch / 2);
  const f2 = localToWorld(s.x, s.y, s.angle, sx * (cw / 2), s.width_cm / 2 - ch / 2);
  const inn = localToWorld(s.x, s.y, s.angle, sx * (s.width_cm - cw / 2), s.width_cm - ch / 2);
  const out = localToWorld(s.x, s.y, s.angle, sx * (-cw / 2), -ch / 2);
  return {
    flight1: { x: f1[0], y: f1[1] },
    flight2: { x: f2[0], y: f2[1] },
    inner: { x: inn[0], y: inn[1] },
    outer: { x: out[0], y: out[1] },
  };
}

/**
 * Redimensionne un escalier en angle droit (palier ou marches tournantes) :
 * - `flight1` / `flight2` : allonge la 1re ou la 2e volée en gardant le palier fixe ;
 * - `inner` (coin rentrant) : ajuste la largeur des volées et du palier en gardant le coin extérieur fixe et
 *   l'enveloppe extérieure intacte tant que les deux volées restent >= 0 cm ;
 * - `outer` (coin extérieur du palier) : étire les deux volées depuis le palier en gardant leurs extrémités fixes.
 */
export function resizeQuarterStair(
  orig: { x: number; y: number; width_cm: number; length_cm: number; length2_cm: number; angle: number; mirror: boolean },
  handle: QuarterStairHandle,
  pointer: Point2D,
  free: boolean,
): { x: number; y: number; width_cm: number; length_cm: number; length2_cm: number } {
  const cw = orig.width_cm + orig.length2_cm, ch = orig.length_cm + orig.width_cm;
  const sx = orig.mirror ? -1 : 1;
  const rad = (orig.angle * Math.PI) / 180;
  const ux = Math.cos(rad), uy = Math.sin(rad);
  const vx = -uy, vy = ux;
  const step = free ? 1 : 5;
  const snapRange = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, Math.round(v / step) * step));
  const clampFlight = (v: number) => snapRange(v, STAIR_TURN_FLIGHT_CM[0], STAIR_TURN_FLIGHT_CM[1]);
  if (handle === 'flight1') {
    const [topX, topY] = localToWorld(orig.x, orig.y, orig.angle, 0, -ch / 2);
    const totalY = (pointer.x - topX) * vx + (pointer.y - topY) * vy;
    const length_cm = clampFlight(totalY - orig.width_cm);
    const delta = (length_cm - orig.length_cm) / 2;
    return {
      x: clampPlan(Math.round(orig.x + delta * vx)),
      y: clampPlan(Math.round(orig.y + delta * vy)),
      width_cm: orig.width_cm,
      length_cm,
      length2_cm: orig.length2_cm,
    };
  }
  if (handle === 'flight2') {
    const [backX, backY] = localToWorld(orig.x, orig.y, orig.angle, -sx * cw / 2, 0);
    const totalX = ((pointer.x - backX) * ux + (pointer.y - backY) * uy) * sx;
    const length2_cm = clampFlight(totalX - orig.width_cm);
    const delta = (sx * (length2_cm - orig.length2_cm)) / 2;
    return {
      x: clampPlan(Math.round(orig.x + delta * ux)),
      y: clampPlan(Math.round(orig.y + delta * uy)),
      width_cm: orig.width_cm,
      length_cm: orig.length_cm,
      length2_cm,
    };
  }
  if (handle === 'inner') {
    const [ox, oy] = localToWorld(orig.x, orig.y, orig.angle, -sx * cw / 2, -ch / 2);
    const rx = ((pointer.x - ox) * ux + (pointer.y - oy) * uy) * sx;
    const ry = (pointer.x - ox) * vx + (pointer.y - oy) * vy;
    const width_cm = snapRange((rx + ry) / 2, STAIR_WIDTH_CM[0], STAIR_WIDTH_CM[1]);
    const length_cm = Math.max(STAIR_TURN_FLIGHT_CM[0], Math.min(STAIR_TURN_FLIGHT_CM[1], ch - width_cm));
    const length2_cm = Math.max(STAIR_TURN_FLIGHT_CM[0], Math.min(STAIR_TURN_FLIGHT_CM[1], cw - width_cm));
    const ncw = width_cm + length2_cm, nch = width_cm + length_cm;
    return {
      x: clampPlan(Math.round(ox + (sx * ncw / 2) * ux + (nch / 2) * vx)),
      y: clampPlan(Math.round(oy + (sx * ncw / 2) * uy + (nch / 2) * vy)),
      width_cm,
      length_cm,
      length2_cm,
    };
  }
  // `outer` : garde les deux extrémités des volées (x = cw et y = ch) fixes pendant qu'on tire le coin du palier.
  const [fx, fy] = localToWorld(orig.x, orig.y, orig.angle, sx * cw / 2, ch / 2);
  const totalX = ((fx - pointer.x) * ux + (fy - pointer.y) * uy) * sx;
  const totalY = (fx - pointer.x) * vx + (fy - pointer.y) * vy;
  const length2_cm = clampFlight(totalX - orig.width_cm);
  const length_cm = clampFlight(totalY - orig.width_cm);
  const ncw = orig.width_cm + length2_cm, nch = orig.width_cm + length_cm;
  return {
    x: clampPlan(Math.round(fx - (sx * ncw / 2) * ux - (nch / 2) * vx)),
    y: clampPlan(Math.round(fy - (sx * ncw / 2) * uy - (nch / 2) * vy)),
    width_cm: orig.width_cm,
    length_cm,
    length2_cm,
  };
}

/** Redimensionne le diamètre d'un escalier en colimaçon depuis son bord. */
export function resizeSpiralStair(orig: { x: number; y: number }, pointer: Point2D, free: boolean): number {
  const step = free ? 1 : 5;
  const d = Math.hypot(pointer.x - orig.x, pointer.y - orig.y) * 2;
  return Math.max(STAIR_SPIRAL_CM[0], Math.min(STAIR_SPIRAL_CM[1], Math.round(d / step) * step));
}

/** Extrémité d'un mur partant de `from` dans la direction de `toward` à la longueur exacte `lengthCm`. */
export function wallEndAtLength(from: Point2D, toward: Point2D, lengthCm: number): Point2D | null {
  if (!Number.isFinite(lengthCm) || lengthCm < PLAN_MIN_WALL) return null;
  const dx = toward.x - from.x, dy = toward.y - from.y, dist = Math.hypot(dx, dy);
  if (dist < 1e-3) return null;
  const x = Math.round(from.x + (dx / dist) * lengthCm);
  const y = Math.round(from.y + (dy / dist) * lengthCm);
  if (x < 0 || x > PLAN_MAX || y < 0 || y > PLAN_MAX) return null;
  if (Math.hypot(x - from.x, y - from.y) < PLAN_MIN_WALL) return null;
  return { x, y };
}

/** `w` : largeur de la zone quand une vue est gardée, pour la rendre au même centre dans une zone plus large ou plus étroite. */
export type PlanCamera = { x: number; y: number; k: number; w?: number };
export type PlanBox = { x: number; y: number; w: number; h: number };

/** Zoom minimal autorisé sur le plan, pour toujours garder l'installation lisible. */
export function planMinZoom(bounds: PlanBox, roomW: number, viewH: number): number {
  const fit = Math.min(roomW / Math.max(1, bounds.w), viewH / Math.max(1, bounds.h));
  return Math.max(0.04, Math.min(0.4, fit * 0.55));
}

/** Accélération douce du zoom quand on est très dézoomé (même principe que `camera.ts`). */
export function planZoomSpeed(k: number, minK: number): number {
  const ref = Math.max(minK + 0.05, 0.8);
  const distance = Math.max(0, Math.min(1, (ref - k) / (ref - minK)));
  return 1 + 1.2 * distance;
}

/**
 * Borne la caméra du plan pour qu'on ne puisse jamais perdre le dessin dans le vide de 100 m × 100 m,
 * tout en gardant `extraCm` (5 m par défaut) de marge autour du bâtiment pour tracer de nouvelles pièces.
 */
export function clampPlanCamera(
  cam: PlanCamera,
  bounds: PlanBox,
  roomW: number,
  viewH: number,
  marginPx = 80,
  extraCm = 500,
): PlanCamera {
  if (roomW <= 0 || viewH <= 0 || cam.k <= 0) return cam;
  const minX = Math.max(0, bounds.x - extraCm);
  const maxX = Math.min(PLAN_MAX, bounds.x + bounds.w + extraCm);
  const minY = Math.max(0, bounds.y - extraCm);
  const maxY = Math.min(PLAN_MAX, bounds.y + bounds.h + extraCm);
  const visW = roomW / cam.k;
  const visH = viewH / cam.k;
  const clampAxis = (pos: number, lo: number, hi: number, vis: number) => {
    const m = Math.min(marginPx / cam.k, vis * 0.45);
    const cMin = lo - vis + m;
    const cMax = hi - m;
    if (cMin > cMax) return (lo + hi - vis) / 2;
    return Math.max(cMin, Math.min(cMax, pos));
  };
  return {
    k: cam.k,
    x: clampAxis(cam.x, minX, maxX, visW),
    y: clampAxis(cam.y, minY, maxY, visH),
  };
}

/** Arc de Bézier quadratique léger entre une commande et un point lumineux (jamais imprimé). */
export function controlArcPath(a: Point2D, b: Point2D): string {
  const dx = b.x - a.x, dy = b.y - a.y, d = Math.hypot(dx, dy);
  if (d < 1) return '';
  let nx = -dy / d, ny = dx / d;
  // Préférer un arc bombé vers le haut quand les points sont presque horizontaux.
  if (ny > 0.25 || (Math.abs(ny) <= 0.25 && nx < 0)) { nx = -nx; ny = -ny; }
  const bend = Math.min(48, Math.max(14, d * 0.16));
  const cx = (a.x + b.x) / 2 + nx * bend;
  const cy = (a.y + b.y) / 2 + ny * bend;
  return `M${a.x.toFixed(1)} ${a.y.toFixed(1)} Q${cx.toFixed(1)} ${cy.toFixed(1)} ${b.x.toFixed(1)} ${b.y.toFixed(1)}`;
}

/** Borne le coin haut gauche d'une bulle flottante dans la zone visible `[margin, view - box - margin]`. */
export function clampOverlay(
  x: number,
  y: number,
  boxW: number,
  boxH: number,
  viewW: number,
  viewH: number,
  margin = 12,
): Point2D {
  const maxX = Math.max(margin, viewW - boxW - margin);
  const maxY = Math.max(margin, viewH - boxH - margin);
  return {
    x: Math.max(margin, Math.min(maxX, x)),
    y: Math.max(margin, Math.min(maxY, y)),
  };
}
