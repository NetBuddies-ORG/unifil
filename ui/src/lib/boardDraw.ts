// Les cotes du coffret dessiné par `BoardView.svelte` : un module (17,5 mm) fait 34 unités, un appareil 85 mm, son nez
// visible 45 mm. Calcul pur, testé par `e2e/board.test.mjs`. Quels appareils, dans quel ordre, sur quelle rangée et
// alimentés par quoi : le cœur le dit (`View.boards`, docs/adr/0035-vue-tableau.md).
import type { BoardFace, BoardSlot, Target } from './types';

/** Module, hauteur d'un appareil, pas des rangées, marges du coffret, haut et hauteur du nez, place du compteur. */
export const M = 34, H = 165, PITCH = 228, PX = 62, TOP = 58, NOSE = 39, NH = 87, MX = 190;
/** Milieu des goulottes verticales, à gauche et à droite (depuis le bord droit). */
const DUCT = 27;

export const boxWidth = (f: Pick<BoardFace, 'row_modules'>) => PX * 2 + f.row_modules * M;
export const boxHeight = (f: Pick<BoardFace, 'rows'>) => TOP + f.rows * PITCH + 30;
export const slotX = (s: Pick<BoardSlot, 'start'>) => PX + s.start * M;
export const rowY = (row: number) => TOP + row * PITCH;

/** L'abscisse des bornes d'un appareil, une par pôle, à partir de son bord gauche. */
export const terminals = (s: Pick<BoardSlot, 'poles' | 'modules'>) => Array.from({ length: s.poles }, (_, i) => ((i + 0.5) * s.modules * M) / s.poles);

export type Conductor = 'n' | 'l1' | 'l2' | 'l3';
/** Les conducteurs d'un appareil, de gauche à droite. Le projet ne dit pas sur quelle phase est un circuit monophasé : son
 * fil de phase est toujours brun, et aucune répartition n'est affirmée. */
export function conductors(poles: number, neutral: boolean): Conductor[] {
  const phases: Conductor[] = ['l1', 'l2', 'l3'];
  if (poles <= 1) return ['l1'];
  return neutral && poles !== 3 ? ['n', ...phases.slice(0, poles - 1)] : phases.slice(0, poles);
}

const protects = (s: BoardSlot) => s.kind === 'breaker' || s.kind === 'rcbo' || s.kind === 'feed';

export interface Comb { x1: number; x2: number; y: number; teeth: number[]; poles: number }
/** Les peignes : un par suite de disjoncteurs d'un même différentiel sur une rangée. */
export function combs(f: Pick<BoardFace, 'slots'>): Comb[] {
  const runs = new Map<string, BoardSlot[]>();
  for (const s of f.slots) {
    if (!protects(s)) continue;
    const key = `${s.row}:${s.holder}`;
    runs.set(key, [...(runs.get(key) ?? []), s]);
  }
  return [...runs.values()].map((run) => {
    const last = run[run.length - 1];
    return {
      x1: slotX(run[0]), x2: slotX(last) + last.modules * M, y: rowY(run[0].row),
      teeth: run.flatMap((s) => terminals(s).map((t) => slotX(s) + t)), poles: Math.max(...run.map((s) => s.poles)),
    };
  });
}

/** Ce que le courant traverse pour arriver à ce qui est choisi, depuis l'arrivée du tableau ; vide si rien ne s'y prête. */
export function chain(f: Pick<BoardFace, 'slots'>, target: Target | null, circuit: number | null): BoardSlot[] {
  if (!target) return [];
  let s = f.slots.find((o) => (circuit !== null ? protects(o) && o.target.id === circuit : o.target.t === target.t && o.target.id === target.id));
  const out: BoardSlot[] = [];
  while (s && !out.includes(s)) {
    out.unshift(s);
    const holder: number = s.holder;
    s = f.slots.find((o) => o.kind === 'differential' && o.target.id === holder);
  }
  return out;
}

/** Le chemin du courant, par les goulottes comme dans un vrai coffret : il descend à gauche, traverse chaque appareil de
 * haut en bas, revient à gauche, et le câble d'un circuit ressort à droite. */
export function route(f: BoardFace, through: BoardSlot[]): string {
  if (!through.length) return '';
  let d = `M${DUCT} 28`;
  through.forEach((s, i) => {
    const x = slotX(s) + (s.modules * M) / 2, y = rowY(s.row), last = i === through.length - 1;
    d += ` V${y - (s.row ? 15 : 38)} H${x} V${y + H + (last && protects(s) ? 36 : 48)}`;
    if (!last) d += ` H${DUCT}`;
    else if (protects(s)) d += ` H${boxWidth(f) - DUCT} V28`;
  });
  return d;
}

/** Largeur d'un disjoncteur neuf, celle que le cœur donne à un circuit monophasé (`breaker_modules`). */
export const NEW = 2;
/** La place libre « Ajouter un circuit » : après le dernier appareil, sinon au début de la rangée libre suivante, sinon
 * le premier trou assez large. */
export function freePlace(f: Pick<BoardFace, 'slots' | 'spare'>): { row: number; start: number } | null {
  const last = Math.max(0, ...f.slots.map((s) => s.row));
  const wide = f.spare.filter((s) => s.modules >= NEW);
  return wide.find((s) => s.row >= last) ?? wide[0] ?? null;
}

/** Ce qui protégera le circuit ajouté : le différentiel choisi ou celui du circuit choisi, sinon le dernier du tableau ;
 * un sous-tableau sans différentiel le prend sur son arrivée. */
export function holderFor(f: Pick<BoardFace, 'board' | 'slots'>, target: Target | null, circuit: number | null): number {
  const differentials = f.slots.filter((s) => s.kind === 'differential');
  if (target?.t === 'differential' && differentials.some((s) => s.target.id === target.id)) return target.id;
  const own = circuit === null ? undefined : f.slots.find((s) => protects(s) && s.target.id === circuit);
  return own?.holder ?? differentials.at(-1)?.target.id ?? f.board;
}
