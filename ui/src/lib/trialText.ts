// Les nombres et les surcharges de l'essai (docs/adr/0052-essai-de-l-installation.md), tels qu'on les écrit : calcul pur,
// testé par `e2e/trial.test.mjs`. Les courants, les puissances et les seuils viennent du cœur (`View.trial`).
import type { Flow, Power } from './types';

const number = (n: number, digits: number, lang: string) => n.toLocaleString(lang === 'nl' ? 'nl-BE' : 'fr-BE', { maximumFractionDigits: digits });
/** Un courant du cœur, en dixièmes d'ampère : « 9,6 », « 16 ». */
export const amps = (x10: number, lang: string) => number(x10 / 10, 1, lang);
/** Une puissance : « 850 W », puis « 12,3 kW » dès 10 000 W, où l'écran du compteur n'a plus la place. */
export const watts = (w: number, lang: string) => (w < 10000 ? `${number(w, 0, lang)} W` : `${number(w / 1000, 1, lang)} kW`);

/** Une résistance d'isolement, arrondie : « 6,6 kΩ ». */
export const kohms = (ohm: number, lang: string) => `${number(ohm / 1000, 1, lang)}\u00a0kΩ`;
/** Ce qui a ouvert une protection, en clé de texte ; `n` : la fuite, en mA. */
export function openedBy(t: Pick<Power, 'tripped'>, id: number): { key: string; n: number } {
  const by = t.tripped.find((x) => x.id === id)?.by;
  return { key: `trial.by.${by?.t ?? 'hand'}`, n: by?.t === 'leak' ? by.ma : 0 };
}

/** Le conducteur le plus chargé d'un appareil, en dixièmes d'ampère. */
export const most = (f: Flow) => Math.max(0, ...f.lines.map((l) => l.amps_x10));
/** La part du calibre utilisée, de 0 à 1 ; 0 quand le calibre n'est pas connu. */
export const share = (f: Flow, x10 = most(f)) => (f.rating_a ? Math.min(1, x10 / 10 / f.rating_a) : 0);

/** Ce qui dépasse son calibre : l'arrivée d'abord (`id` 0), puis les appareils dans l'ordre du projet. */
export const strained = (t: Pick<Power, 'flows' | 'supply'>): Flow[] => [...(t.supply ? [t.supply] : []), ...t.flows].filter((f) => f.strain !== 'fine');
