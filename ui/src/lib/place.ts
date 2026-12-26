// « Code postal et localité » : une seule case à l'écran, deux champs dans le document. Calcul pur, testé par
// `ui/e2e/place.test.mjs`.

export interface Place { postcode: string; city: string }

export const placeLine = ({ postcode, city }: Place) => [postcode, city].filter(Boolean).join(' ');

/** Le premier mot est le code postal s'il porte un chiffre (« 5000 Namur », « L-1234 Luxembourg ») ; sinon tout est la
 * localité. Aucun mot n'est perdu. */
export function readPlace(line: string): Place {
  const words = line.trim().split(/\s+/).filter(Boolean);
  const postcode = /\d/.test(words[0] ?? '') ? words.shift()! : '';
  return { postcode, city: words.join(' ') };
}
