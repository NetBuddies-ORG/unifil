// Écrit `ui/src/lib/notices.gen.txt` : les logiciels tiers livrés avec Unifil, avec leur licence et leur copyright.
//
//   node tools/notices/notices.mjs           récrit le fichier
//   node tools/notices/notices.mjs --check   échoue s'il n'est plus à jour (lancé par `pnpm build:web`, donc par la CI)
//
// Un seul fichier pour les deux cibles : les crates du desktop (Windows, Linux, macOS) et du module WebAssembly, et les
// paquets npm de l'interface. Le résultat ne dépend ni du système ni de la date. Sans dépendance (AGENTS.md, règle 7).
import { execFile } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { NPM } from './shipped.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const OUT = join(root, 'ui/src/lib/notices.gen.txt');
const run = promisify(execFile);

/** Ce qui est livré, par cible : le paquet de départ et les systèmes des installeurs (`.github/workflows/release.yml`). */
const TARGETS = [
  ['unifil-desktop', 'x86_64-pc-windows-msvc'],
  ['unifil-desktop', 'x86_64-unknown-linux-gnu'],
  ['unifil-desktop', 'x86_64-apple-darwin'],
  ['unifil-desktop', 'aarch64-apple-darwin'],
  ['core-wasm', 'wasm32-unknown-unknown'],
];

/** Licences admises, de la préférée à la dernière : quand un paquet laisse le choix, la première de cette liste l'emporte. */
const ALLOWED = ['MIT', 'Apache-2.0', 'ISC', 'Zlib', 'BSD-3-Clause', 'BSD-2-Clause', 'Unicode-3.0', 'MPL-2.0', 'OFL-1.1'];

/** Paquets sans fichier de licence, dont le texte se trouve dans un paquet du même dépôt. */
const BORROW = { 'alloc-stdlib': 'alloc-no-stdlib', selectors: 'cssparser' };

const clean = (text) => text.replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n').replace(/[ \t]+$/gm, '').replace(/^\n+|\n+$/g, '');
const read = (file) => clean(readFileSync(file, 'utf8'));
const template = (name) => read(join(root, 'tools/notices', name));
const byName = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

/** « (MIT OR Apache-2.0) AND Unicode-3.0 » → les licences retenues : une par choix, toutes celles reliées par AND. */
function elect(expression, name) {
  const words = expression.replace(/\s*\/\s*/g, ' OR ').replace(/ WITH [\w.-]+/g, '-WITH-EXCEPTION').match(/\(|\)|[\w.+-]+/g) ?? [];
  let i = 0;
  const rank = (set) => Math.max(...set.map((l) => { const r = ALLOWED.indexOf(l); return r < 0 ? Infinity : r; }));
  const atom = () => {
    if (words[i] !== '(') return [words[i++]];
    i += 1;
    const inside = any();
    i += 1;
    return inside;
  };
  const all = () => { let set = atom(); while (words[i] === 'AND') { i += 1; set = [...new Set([...set, ...atom()])]; } return set; };
  const any = () => { let best = all(); while (words[i] === 'OR') { i += 1; const other = all(); if (rank(other) < rank(best)) best = other; } return best; };
  const chosen = any();
  if (i !== words.length || rank(chosen) === Infinity) throw new Error(`${name} : licence non prévue « ${expression} ». À examiner avant de l'ajouter à ALLOWED (tools/notices/notices.mjs).`);
  return chosen;
}

const HINTS = {
  MIT: /permission is hereby granted, free of charge/i,
  'Apache-2.0': /apache license/i,
  ISC: /permission to use, copy, modify, and\/or distribute/i,
  Zlib: /this software is provided 'as-is'/i,
  'BSD-3-Clause': /redistribution and use in source and binary forms/i,
  'BSD-2-Clause': /redistribution and use in source and binary forms/i,
  'Unicode-3.0': /unicode license v3/i,
  'MPL-2.0': /mozilla public license/i,
};

const licenceFiles = (dir) => readdirSync(dir, { withFileTypes: true })
  .filter((f) => f.isFile() && /^(licen[sc]e|copying|notice|copyright|unlicense)/i.test(f.name) && !/\.(spdx|html|rs)$/i.test(f.name))
  .map((f) => f.name).sort(byName).map((file) => ({ file, text: read(join(dir, file)) }));

/** Les textes à joindre pour un paquet : ses propres fichiers, sinon le texte type avec les auteurs qu'il déclare. */
function textsFor(p, dirs) {
  const own = licenceFiles(p.dir);
  const borrowed = own.length || !BORROW[p.name] ? [] : licenceFiles(dirs.get(BORROW[p.name]) ?? p.dir);
  const files = own.length ? own : borrowed;
  const texts = files.filter((f) => /^(notice|copyright)/i.test(f.file)).map((f) => f.text);
  for (const licence of p.elected) {
    const found = files.filter((f) => HINTS[licence]?.test(f.text) && !/^(notice|copyright)/i.test(f.file)).sort((a, b) => a.text.length - b.text.length)[0];
    if (found) texts.push(found.text);
    else if (licence === 'Apache-2.0') texts.push(template('Apache-2.0.txt'));
    else if (licence === 'MIT') texts.push(template('MIT.txt').replace('{holders}', p.authors.join(', ') || `The ${p.name} contributors`));
    else throw new Error(`${p.name} ${p.version} : aucun texte pour la licence ${licence}. Le compléter dans tools/notices/notices.mjs (BORROW).`);
  }
  return [...new Set(texts)];
}

async function crates() {
  const found = new Map();
  await Promise.all(TARGETS.map(async ([from, triple]) => {
    const { stdout } = await run('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', triple], { cwd: root, maxBuffer: 1 << 28 });
    const meta = JSON.parse(stdout);
    const packages = new Map(meta.packages.map((p) => [p.id, p]));
    const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
    const seen = new Set();
    // Seules les dépendances ordinaires : ni celles des tests, ni celles qui ne servent qu'à construire.
    const visit = (id) => {
      if (seen.has(id)) return;
      seen.add(id);
      for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) visit(d.pkg);
    };
    visit(meta.packages.find((p) => p.name === from && !p.source).id);
    for (const id of seen) {
      const p = packages.get(id);
      if (!p.source) continue;
      found.set(`${p.name} ${p.version}`, {
        name: p.name, version: p.version, licence: p.license ?? '', authors: p.authors.map((a) => a.replace(/\s*<[^>]*>/, '')),
        source: p.repository || `https://crates.io/crates/${p.name}`, dir: dirname(p.manifest_path),
      });
    }
  }));
  const list = [...found.values()].sort((a, b) => byName(a.name, b.name) || byName(a.version, b.version));
  const dirs = new Map(list.map((p) => [p.name, p.dir]));
  return list.map((p) => {
    p.elected = elect(p.licence, `${p.name} ${p.version}`);
    return { ...p, texts: textsFor(p, dirs) };
  });
}

function packages() {
  const modules = join(root, 'ui/node_modules');
  return NPM.map((name) => {
    // clsx n'est qu'une dépendance de svelte : pnpm la range à côté de lui.
    const dir = [join(modules, name), join(modules, '.pnpm/node_modules', name), join(root, 'node_modules/.pnpm/node_modules', name)].find(existsSync);
    if (!dir) throw new Error(`${name} : paquet introuvable, lancer pnpm install.`);
    const pkg = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'));
    const p = { name, version: pkg.version, licence: pkg.license, authors: [], source: String(pkg.repository?.url ?? pkg.repository ?? '').replace(/^git\+/, '').replace(/\.git$/, '').replace(/^(?=[\w-]+\/[\w.-]+$)/, 'https://github.com/'), dir };
    p.elected = elect(p.licence, name);
    let texts = name === '@fontsource-variable/inter' ? [read(join(root, 'ui/public/Inter-OFL.txt'))] : textsFor(p, new Map());
    // Vite joint les licences de tout ce qu'il contient ; seules quelques lignes de lui sont livrées.
    if (name === 'vite') texts = texts.map((s) => clean(s.split('# Licenses of bundled dependencies')[0]));
    // Les deux décodeurs d'images copiés par `ui/vite.config.ts`.
    if (name === 'pdfjs-dist') texts.push(...['JBIG2', 'OPENJPEG', 'PDFJS_JBIG2', 'PDFJS_OPENJPEG'].map((s) => read(join(dir, 'wasm', `LICENSE_${s}`))));
    return { ...p, texts };
  });
}

/** Unifil lui-même : son code laisse le choix, les deux textes sont donc donnés (docs/adr/0037-licence-code-source.md). */
const unifil = () => ({ name: 'Unifil', version: '', elected: ['MIT OR Apache-2.0'], source: 'https://github.com/NetBuddies-ORG/unifil', texts: [read(join(root, 'LICENSE-MIT')), read(join(root, 'LICENSE-APACHE'))] });

/** Livré sans passer par un gestionnaire de paquets. */
const others = () => [
  { name: 'Rust standard library', version: '', licence: 'MIT OR Apache-2.0', elected: ['MIT'], source: 'https://github.com/rust-lang/rust', texts: [template('MIT.txt').replace('{holders}', 'The Rust Project Contributors')] },
  { name: 'Microsoft Edge WebView2 Loader (Windows)', version: '', licence: 'BSD-3-Clause', elected: ['BSD-3-Clause'], source: 'https://www.nuget.org/packages/Microsoft.Web.WebView2', texts: [template('WebView2.txt')] },
  { name: 'GeoNames, Belgian postal codes', version: '', licence: 'CC-BY-4.0', elected: ['CC-BY-4.0'], source: 'https://www.geonames.org', texts: [template('GeoNames.txt')] },
];

const title = (p) => `${p.name}${p.version ? ` ${p.version}` : ''}`;

export async function render() {
  const all = [unifil(), ...packages(), ...others(), ...(await crates())];
  // Un même texte sert à plusieurs paquets : il est écrit une fois, sous la liste de tous ceux qu'il couvre.
  const groups = new Map();
  for (const p of all) for (const text of p.texts) {
    const key = text.replace(/\s+/g, ' ');
    if (!groups.has(key)) groups.set(key, { text, users: [] });
    groups.get(key).users.push(p);
  }
  const line = '='.repeat(80);
  const out = [
    'Unifil : licences et logiciels tiers / licenties en software van derden / licences and third-party software',
    '',
    ...all.map((p) => `${title(p)} — ${p.elected.join(' AND ')}\n  ${p.source}`),
  ];
  for (const { text, users } of groups.values()) out.push('', line, ...users.map(title), line, '', text);
  return `${out.join('\n')}\n`;
}

const text = await render();
if (process.argv.includes('--check')) {
  if (!existsSync(OUT) || readFileSync(OUT, 'utf8').replace(/\r\n/g, '\n') !== text) {
    const had = new Set(existsSync(OUT) ? readFileSync(OUT, 'utf8').split(/\r?\n/) : []);
    const now = text.split('\n').filter((l) => / — /.test(l) && !had.has(l));
    console.error(`Notices tierces périmées. Lancer « pnpm notices », puis relire le changement.${now.length ? `\nNouveau ou changé :\n${now.join('\n')}` : ''}`);
    process.exit(1);
  }
  console.log('Notices tierces à jour.');
} else {
  writeFileSync(OUT, text);
  console.log(`${OUT} : ${Math.round(text.length / 1024)} Ko.`);
}
