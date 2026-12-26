// Ce que l'étape Projet propose pendant la frappe (docs/adr/0056-localites-belges.md). Calcul pur, testé par
// `ui/e2e/suggest.test.mjs`. Rien n'est écrit sans que la personne le choisisse.

/** `text` va dans la case ; `also` l'explique à côté (l'autre nom d'une ville). */
export interface Suggestion { text: string; also?: string }
/** `sure` : la première est ce que la personne est en train d'écrire, Entrée la prend. */
export interface Offer { list: Suggestion[]; sure: boolean }

/** `localities.gen.json` : code postal → « nom » ou « nom~autre nom ». */
export type Localities = Record<string, string[]>;

export const MOST = 6;
export const NOTHING: Offer = { list: [], sure: false };

/** Sans accents, ni majuscules, ni traits d'union : « St-Gérard » et « saint gerard » se valent. */
export const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^\p{L}\d]+/gu, ' ').trim().replace(/\bste\b/g, 'sainte').replace(/\bst\b/g, 'saint');

const isBelgium = (country: string) => ['', 'belgique', 'belgie', 'belgien', 'belgium', 'be'].includes(plain(country));

/** Les localités pour « 50 », « 5000 », « 5000 Na » ou « Anvers ». Un code ou un pays étranger ne propose rien. */
export function offerPlace(all: Localities, line: string, lang: 'fr' | 'nl', country = ''): Offer {
  const [, digits, rest] = /^\s*(\d*)(.*)$/s.exec(line)!;
  const word = plain(rest);
  if (!isBelgium(country) || digits.length > 4 || (!digits && word.length < 2) || (digits && digits.length < 2)) return NOTHING;
  if (digits && rest && !/^\s/.test(rest)) return NOTHING;
  const found: { rank: number; text: string; also?: string }[] = [];
  for (const [code, names] of Object.entries(all)) {
    if (!code.startsWith(digits)) continue;
    for (const entry of names) {
      const [own, other] = entry.split('~');
      const spellings = [own, other].filter(Boolean).map(plain);
      const rank = !word ? 0 : spellings.includes(word) ? 0 : spellings.some((s) => s.startsWith(word)) ? 1 : spellings.some((s) => s.includes(` ${word}`)) ? 2 : 3;
      if (rank === 3) continue;
      // Les communes de Bruxelles ont deux noms officiels : celui de la langue choisie.
      const swap = lang === 'nl' && other && +code < 1300;
      found.push({ rank, text: `${code} ${swap ? other : own}`, also: swap ? own : other });
    }
  }
  found.sort((a, b) => a.rank - b.rank);
  const list = found.slice(0, MOST).map(({ text, also }) => (also ? { text, also } : { text }));
  if (list.length === 1 && plain(list[0].text) === plain(line)) return NOTHING;
  return { list, sure: found.length === 1 || (!!word && found[0]?.rank < 2) };
}

/** Des valeurs déjà connues qui commencent par ce qui est écrit, au début ou à un autre mot ; toutes si rien n'est écrit et
 * que `empty` le permet. */
export function offerKnown(values: string[], typed: string, empty = false): Offer {
  const word = plain(typed);
  if (!word && !empty) return NOTHING;
  const seen = new Set([word]);
  const list: Suggestion[] = [];
  for (const value of values) {
    const key = plain(value);
    if (!key || seen.has(key) || !(key.startsWith(word) || key.includes(` ${word}`))) continue;
    seen.add(key);
    list.push({ text: value.trim() });
    if (list.length === MOST) break;
  }
  return { list, sure: false };
}

/** « Rue du 11 Novembre 5 bte 3, 5000 Namur » → « Rue du 11 Novembre ». Vide si l'adresse n'a pas de rue. */
export function streetOf(address: string): string {
  const line = address.split(',')[0].trim();
  if (/^\d{4}(\s|$)/.test(line)) return '';
  return line.replace(/\s+\d+\s*[a-z]?(\s*(bte|boîte|boite|bus|b|\/|-)\s*\w*)?$/i, '').trim();
}

/** Le numéro qui suit celui du dernier projet : « 2026-009 » → « 2026-010 ». Sans chiffre à la fin, rien. */
export function nextNumber(last: string): string {
  const m = /^(.*?)(\d{1,9})$/.exec(last.trim());
  return m ? m[1] + String(+m[2] + 1).padStart(m[2].length, '0') : '';
}
