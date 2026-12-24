// Les modèles 3D, écrits par `tools/models3d/export.py` sous une forme compacte et relus ici. Rien n'est arrondi : le
// dessin est exactement celui de Blender (`docs/adr/0053-vue-3d.md`).

/** `p` : les coins, en dixièmes de millimètre ; `n` : leurs normales, en centièmes ; `i` : trois coins par triangle. */
export interface Part { p: number[]; n: number[]; i: number[] }
/** Quatre suites de nombres : les places, la place de chaque coin, sa normale, les triangles. */
export type Packed = Record<string, Record<string, string[]>>;

/** Les 45 premiers signes finissent un nombre, les 45 suivants annoncent une suite. Le même alphabet est dans `export.py`. */
const DIGITS = ' !#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}';
const VALUE = new Map([...DIGITS].map((c, i) => [c, i]));

function numbers(text: string): number[] {
  const out: number[] = [];
  let value = 0, unit = 1;
  for (const c of text) {
    const v = VALUE.get(c)!;
    value += (v % 45) * unit;
    if (v >= 45) { unit *= 45; continue; }
    out.push(value % 2 ? -(value + 1) / 2 : value / 2);
    value = 0; unit = 1;
  }
  return out;
}

/** Des numéros qui apparaissent presque dans l'ordre : chacun est noté par son écart au prochain numéro neuf (0). */
function ranks(text: string): number[] {
  let next = 0;
  return numbers(text).map((gap) => (gap ? next - gap : next++));
}

/** Les trois axes l'un après l'autre, chaque nombre noté par son écart au précédent. */
function axes(text: string): number[] {
  const out = numbers(text), count = out.length / 3;
  for (let k = 0; k < out.length; k++) if (k % count) out[k] += out[k - 1];
  return out;
}

function part([places, corners, normals, triangles]: string[]): Part {
  const at = axes(places), turned = axes(normals), count = at.length / 3, index = ranks(corners), p: number[] = [], n: number[] = [];
  index.forEach((place, corner) => {
    for (let axis = 0; axis < 3; axis++) { p.push(at[axis * count + place]); n.push(turned[axis * index.length + corner]); }
  });
  return { p, n, i: ranks(triangles) };
}

export function unpack(models: Packed): Record<string, Record<string, Part>> {
  return Object.fromEntries(Object.entries(models).map(([name, parts]) => [name, Object.fromEntries(Object.entries(parts).map(([skin, packed]) => [skin, part(packed)]))]));
}
