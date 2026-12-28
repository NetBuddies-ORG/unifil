// Les zones serrées du plan, à l'écran seulement (docs/adr/0040-plan-a-l-echelle-du-papier.md, « Zones serrées ») :
// en approchant, les symboles et les textes grandissent moins vite que le plan ; vus de loin, les symboles voisins
// de même repère n'en gardent qu'un (« P3 ×5 »). La feuille du dossier garde les places et tailles du cœur.
// Calcul pur, testé par `ui/e2e/plan-marks.test.mjs`.

export type Box = [number, number, number, number];
export type MarkItem = {
  id: number;
  drawing: string;
  label: string;
  /** Centre du symbole dessiné, et sa largeur avant rotation, en côtés de symbole. */
  x: number; y: number; wide: number; angle: number;
  /** Centre du repère depuis le centre du symbole, à la place donnée par le cœur. */
  at: [number, number];
  /** Déplacé à la main : il reste où il est, et ne rejoint aucun groupe. */
  moved: boolean;
};
export type MarkWall = { x1: number; y1: number; x2: number; y2: number; thickness_cm: number };
export type Mark = { id: number; ids: number[]; text: string; x: number; y: number; lead: [number, number, number, number] | null };

/** Au-delà de ce zoom (1 = « Tout voir »), chaque symbole a son repère. */
export const APART = 1.9;
/** Deux symboles plus écartés que cela à l'écran ne se regroupent jamais, en pixels. */
const LINK_PX = 100;
/** Collés l'un à l'autre (en tailles de symbole), un appareil et sa prise partagent leur repère, même dessinés autrement. */
const BESIDE = 1;

/** Taille des symboles, des repères et des noms de pièces, par rapport à la feuille, au zoom `z` (1 = « Tout voir »). */
export const scales = (z: number) => {
  const n = Math.max(z, 1e-6);
  return {
    symbol: Math.max(0.4, 0.86 * Math.min(1, n ** -0.6)),
    label: Math.max(0.42, Math.min(1, n ** -0.6)),
    room: Math.max(0.3, Math.min(1, n ** -0.75)),
  };
};

export const textWidth = (text: string, size: number) => text.length * size * 0.6 + size * 0.15;

const overlap = (a: Box, b: Box) => Math.max(0, Math.min(a[2], b[2]) - Math.max(a[0], b[0])) * Math.max(0, Math.min(a[3], b[3]) - Math.max(a[1], b[1]));

/** Longueur du mur prise dans une boîte élargie de sa demi-épaisseur, multipliée par la place qu'il y prend. */
function onWall(b: Box, w: MarkWall): number {
  const half = w.thickness_cm / 2, dx = w.x2 - w.x1, dy = w.y2 - w.y1;
  let from = 0, to = 1;
  for (const [d, start, low, high] of [[dx, w.x1, b[0] - half, b[2] + half], [dy, w.y1, b[1] - half, b[3] + half]]) {
    if (Math.abs(d) < 1e-9) { if (start <= low || start >= high) return 0; continue; }
    const p = (low - start) / d, q = (high - start) / d;
    from = Math.max(from, Math.min(p, q)); to = Math.min(to, Math.max(p, q));
  }
  return to > from ? (to - from) * Math.hypot(dx, dy) * Math.min(w.thickness_cm, b[3] - b[1]) : 0;
}

type Spot = { x: number; y: number };
/** Un mur sépare-t-il ces deux points ? Deux prises dos à dos ne sont pas au même endroit de la maison. */
function parted(a: Spot, b: Spot, walls: MarkWall[]): boolean {
  const side = (px: number, py: number, qx: number, qy: number, rx: number, ry: number) => (qx - px) * (ry - py) - (qy - py) * (rx - px);
  return walls.some((w) => side(w.x1, w.y1, w.x2, w.y2, a.x, a.y) * side(w.x1, w.y1, w.x2, w.y2, b.x, b.y) < 0
    && side(a.x, a.y, b.x, b.y, w.x1, w.y1) * side(a.x, a.y, b.x, b.y, w.x2, w.y2) < 0);
}

const AROUND = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, 1], [1, -1], [-1, -1]];

/** Les repères du niveau : `zoom` est relatif à « Tout voir », `k` en pixels par centimètre ; `symbol` et `label` sont
 *  les tailles dessinées, en centimètres, et `names` les noms de pièces, que les repères évitent. */
export function marks(items: MarkItem[], walls: MarkWall[], names: Box[], at: { zoom: number; k: number; symbol: number; label: number }): Mark[] {
  const { symbol, label } = at, r = symbol / 2;
  const reach = at.zoom < APART ? Math.min(symbol * 2.8, LINK_PX / at.k) : 0;
  let groups: MarkItem[][] = [];
  for (const item of items) {
    if (!item.label) continue;
    const near = item.moved || !reach ? [] : groups.filter((g) => !g[0].moved && g[0].label === item.label && g.some((o) => {
      const d = Math.hypot(o.x - item.x, o.y - item.y);
      return d < reach && (o.drawing === item.drawing || d < symbol * BESIDE) && !parted(o, item, walls);
    }));
    groups = groups.filter((g) => !near.includes(g));
    groups.push([...near.flat(), item]);
  }
  // Deux semblables un peu écartés gardent chacun le leur : c'est plus clair, et presque aussi court.
  groups = groups.flatMap((g) => (g.length === 2 && Math.hypot(g[0].x - g[1].x, g[0].y - g[1].y) >= symbol * BESIDE ? g.map((i) => [i]) : [g]));
  // Ceux qu'on a posés à la main d'abord, puis les seuls, qui ont le moins de places possibles.
  const rank = (g: MarkItem[]) => (g[0].moved ? 0 : g.length);
  groups.sort((a, b) => rank(a) - rank(b));

  const symbols = items.map((i): Box => {
    const a = (i.angle * Math.PI) / 180, long = r * Math.max(1, i.wide);
    const w = Math.max(r, Math.abs(Math.cos(a)) * long), h = Math.max(r, Math.abs(Math.sin(a)) * long);
    return [i.x - w, i.y - h, i.x + w, i.y + h];
  });
  const taken: Box[] = [], out: Mark[] = [];
  for (const g of groups) {
    const text = g.length > 2 ? `${g[0].label} ×${g.length}` : g[0].label;
    const w = textWidth(text, label), h = label * 0.95, area = w * h;
    const box = (x: number, y: number): Box => [x - w / 2, y - h / 2, x + w / 2, y + h / 2];
    const cover = (b: Box) => symbols.reduce((n, s) => n + overlap(b, s), 0) * 2 + taken.reduce((n, s) => n + overlap(b, s), 0) * 5
      + names.reduce((n, s) => n + overlap(b, s), 0) + walls.reduce((n, s) => n + onWall(b, s), 0) * 1.5;
    const free = area * 0.02;
    let best: { cost: number; x: number; y: number; owner: MarkItem; far: boolean } | null = null;
    const attempt = (owner: MarkItem, x: number, y: number, extra: number, far: boolean) => {
      // De l'autre côté d'un mur, un repère se lirait comme celui de la pièce voisine.
      const c = cover(box(x, y)) + (!owner.moved && parted(owner, { x, y }, walls) ? area * 0.6 : 0);
      if (!best || c + extra * area < best.cost) best = { cost: c + extra * area, x, y, owner, far };
      return c <= free;
    };
    const mx = g.reduce((n, i) => n + i.x, 0) / g.length, my = g.reduce((n, i) => n + i.y, 0) / g.length;
    const members = [...g].sort((a, b) => Math.hypot(a.x - mx, a.y - my) - Math.hypot(b.x - mx, b.y - my));
    if (g[0].moved) attempt(g[0], g[0].x + g[0].at[0], g[0].y + g[0].at[1], 0, false);
    else place: {
      // La place du cœur d'abord, pour que l'écran ressemble à la feuille ; puis autour, puis plus loin avec un trait.
      if (g.length === 1 && attempt(g[0], g[0].x + g[0].at[0], g[0].y + g[0].at[1], 0, false)) break place;
      for (const [ring, gap] of [0, label * 1.1, label * 2.3].entries()) for (const [n, i] of members.entries()) for (const [ux, uy] of AROUND) {
        if (attempt(i, i.x + ux * (r + w / 2 + label * 0.1 + gap), i.y + uy * (r + h / 2 + label * 0.05 + gap), 0.1 * ring + 0.02 * Math.min(n, 4) + (ux && uy ? 0.04 : 0), ring > 0)) break place;
      }
    }
    if (!best) continue;
    const { x, y, owner, far } = best as { x: number; y: number; owner: MarkItem; far: boolean };
    taken.push(box(x, y));
    // Le trait s'arrête au bord du symbole et au bord du texte.
    const dx = x - owner.x, dy = y - owner.y;
    const cut = (hw: number, hh: number) => Math.min(dx ? hw / Math.abs(dx) : Infinity, dy ? hh / Math.abs(dy) : Infinity);
    const a = cut(r, r), z = 1 - cut(w / 2, h / 2);
    out.push({ id: owner.id, ids: g.map((i) => i.id), text, x, y, lead: far && z > a ? [owner.x + dx * a, owner.y + dy * a, owner.x + dx * z, owner.y + dy * z] : null });
  }
  return out;
}
