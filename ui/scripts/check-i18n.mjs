// Vérifie que chaque langue a exactement les clés du français, avec les mêmes paramètres `{…}`.
// Lancé avant chaque construction (`pnpm build:web`) : une fonction ajoutée en français seulement fait échouer la
// construction au lieu d'afficher du français au milieu du néerlandais. Sans dépendance : lecture du texte source.
import { globSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const lib = new URL('../src/lib/', import.meta.url);
const read = (name) => readFileSync(fileURLToPath(new URL(name, lib)), 'utf8');

/** Les entrées `'clé': 'texte',` d'un dictionnaire écrit une par ligne, comme dans `i18n.ts`. */
function entries(source, start) {
  const from = source.indexOf(start);
  if (from < 0) throw new Error(`dictionnaire introuvable : ${start}`);
  const body = source.slice(from, source.indexOf('\n};', from));
  const out = new Map();
  for (const m of body.matchAll(/^\s*'([^']+)':\s*'((?:[^'\\]|\\.)*)',?\s*$/gm)) {
    if (out.has(m[1])) throw new Error(`clé en double : ${m[1]}`);
    out.set(m[1], m[2]);
  }
  return out;
}

const params = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');

const fr = entries(read('i18n.ts'), 'const fr: Record<string, string> = {');
const langs = { nl: entries(read('i18n-nl.ts'), 'export const nl: Record<string, string> = {') };

let problems = 0;
for (const [lang, dict] of Object.entries(langs)) {
  const missing = [...fr.keys()].filter((k) => !dict.has(k));
  const extra = [...dict.keys()].filter((k) => !fr.has(k));
  const mismatched = [...dict.keys()].filter((k) => fr.has(k) && params(fr.get(k)) !== params(dict.get(k)));
  for (const [label, keys] of [['manquantes', missing], ['inconnues du français', extra], ['aux paramètres différents', mismatched]]) {
    if (!keys.length) continue;
    problems += keys.length;
    console.error(`${lang} : ${keys.length} clé(s) ${label} :\n  ${keys.slice(0, 40).join('\n  ')}${keys.length > 40 ? '\n  …' : ''}`);
  }
}
// Une clé écrite en toutes lettres dans l'interface, `t('clé')`, doit exister : sinon l'écran montre la clé.
const src = new URL('../src/', import.meta.url);
for (const file of globSync('**/*.{svelte,ts}', { cwd: fileURLToPath(src) })) {
  const unknown = new Set([...readFileSync(new URL(file.replaceAll('\\', '/'), src), 'utf8').matchAll(/\bt\('([^'`$]+)'\s*[,)]/g)].map((m) => m[1]).filter((k) => !fr.has(k)));
  if (!unknown.size) continue;
  problems += unknown.size;
  console.error(`${file} : clé(s) inconnue(s) : ${[...unknown].join(', ')}`);
}
if (problems) {
  console.error(`\nTraductions incomplètes (${problems}). Chaque texte ajouté en français doit l'être aussi dans ui/src/lib/i18n-nl.ts.`);
  process.exit(1);
}
console.log(`Traductions complètes : ${fr.size} clés, ${Object.keys(langs).join(', ')}.`);
