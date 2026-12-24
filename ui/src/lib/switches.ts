// Ce qu'on peut actionner depuis un symbole du plan pendant la visite (docs/adr/0053-vue-3d.md). Calcul pur : l'état vient
// du cœur (`View.trial`), et chaque ligne donne le `Part` à lui renvoyer.
import type { Branch, ItemView, Part, Power, View } from './types';

export interface Row {
  key: string; part: Part; on: boolean;
  /** Clé du nom, et le numéro de la sortie d'un double allumage. */ name: string; output?: number;
  /** Un bouton-poussoir : on appuie, il ne reste pas enfoncé. */ push?: boolean;
  /** Un variateur : son point et son niveau, en pour cent. */ dimmer?: { point: number; percent: number };
}
type Doc = View['document'];

const branchOf = (doc: Doc, has: (b: Branch) => boolean): Branch | undefined => {
  for (const c of doc.circuits) for (const b of c.branches) if (has(b)) return b;
};

/** Les lignes d'une commande. `end` : lequel de ses contacts ce symbole-ci actionne (va-et-vient et intermédiaires). */
function control(trial: Power, point: number, kind: string, end = 0): Row[] {
  const flipped = trial.controls.find((c) => c.point === point)?.flipped;
  if (!flipped) return [];
  const row = (way: number, on: boolean, more: Partial<Row> = {}): Row => ({ key: `p${point}`, part: { t: 'way', point, way }, on, name: 'kind.' + kind, ...more });
  if (kind === 'control_two_way') return [row(Math.min(end, flipped.length - 1), flipped.filter(Boolean).length % 2 === 1)];
  if (kind === 'control_double') return flipped.map((on, i) => row(i, on, { key: `p${point}:${i}`, output: i + 1 }));
  const at = trial.dimmers.find((d) => d.point === point);
  return [row(0, flipped[0], { ...(at ? { dimmer: at } : {}), ...(kind === 'control_pushbutton' ? { push: true } : {}) })];
}
function device(trial: Power, b: Branch): Row[] {
  const on = trial.devices.find((d) => d.branch === b.id)?.on;
  return on === undefined || !b.device ? [] : [{ key: `d${b.id}`, part: { t: 'device', branch: b.id }, on, name: 'kind.device_' + b.device, push: b.device === 'teleswitch' || b.device === 'timer' }];
}

/** Ce que ce symbole actionne ; pour une lampe, tout ce qui commande sa dérivation. Vide : rien à actionner. */
export function rows(item: ItemView, doc: Doc, trial: Power, lamp: boolean): Row[] {
  const what = item.what;
  if (what.t === 'button') { const b = branchOf(doc, (x) => x.id === what.branch); return b ? device(trial, b) : []; }
  if (what.t === 'board') return [];
  const b = branchOf(doc, (x) => x.items.some((p) => p.id === what.point)), point = b?.items.find((p) => p.id === what.point);
  if (!b || !point) return [];
  if (what.t === 'intermediate' || trial.controls.some((c) => c.point === what.point)) {
    // Le premier symbole posé est le premier bout de la chaîne, le second l'autre bout, d'un niveau à l'autre s'il le faut.
    const same = doc.floors.flatMap((f) => f.placements).filter((p) => p.what.t === what.t && 'point' in p.what && p.what.point === what.point).findIndex((p) => p.id === item.id);
    return control(trial, point.id, point.kind, what.t === 'intermediate' ? Math.max(0, same) + 1 : same > 0 ? Infinity : 0);
  }
  return lamp ? [...device(trial, b), ...b.items.flatMap((p) => control(trial, p.id, p.kind))] : [];
}
/** Sans doublon : les deux bouts d'un va-et-vient, ou une lampe et son interrupteur, font une seule ligne. */
export const once = (list: Row[]): Row[] => list.filter((r, i) => list.findIndex((o) => o.key === r.key) === i);
