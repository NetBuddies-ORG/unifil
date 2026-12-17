// Construit le site vitrine dans site/dist/ (docs/adr/0020-site-vitrine.md). Aucune dépendance : Node seul.
//   node site/build.mjs                       page prête à relire en local
//   node site/build.mjs --app <adresse>       adresse de la version web pour le bouton « Essayer » (aperçu local)
//   node site/build.mjs --strict              échoue s'il reste un emplacement « à compléter » (avant toute mise en ligne)
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { page } from './src/page.mjs';

const root = dirname(fileURLToPath(import.meta.url));
const repo = join(root, '..');
const dist = join(root, 'dist');
const args = process.argv.slice(2);
const strict = args.includes('--strict');
const appArg = args.includes('--app') ? args[args.indexOf('--app') + 1] : '';

const content = JSON.parse(readFileSync(join(root, 'content', 'fr.json'), 'utf8'));
const site = { ...content.site, appUrl: appArg || content.site.appUrl };
const missing = new Set();

// --- Textes -------------------------------------------------------------------------------------------------------
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
// Espaces insécables du français : avant : ; ? ! » et après « ; « e-mail » ne se coupe pas à son trait d'union.
const typo = (s) => s.replace(/ ([:;?!»])/g, ' $1').replace(/« /g, '« ').replace(/e-mail/g, 'e‑mail');
/** Un texte du fichier de contenu, prêt pour le HTML. `{name}`, `{email}`… viennent de `site` ; une valeur absente
 * s'affiche « à compléter » (en évidence dans la page, en clair dans un attribut) et est signalée à la fin. */
function x(text, { plain = false } = {}) {
  return esc(typo(text)).replace(/\{(\w+)\}/g, (_, key) => {
    const value = site[key];
    if (value) return esc(value);
    missing.add(key);
    return plain ? esc(content.todo) : `<mark class="todo">${esc(content.todo)}</mark>`;
  });
}
const get = (path) => path.split('.').reduce((o, k) => o?.[k], content);
const t = (path, opts) => {
  const v = get(path);
  if (typeof v !== 'string') throw new Error(`texte absent : ${path}`);
  return x(v, opts);
};

// --- Images -------------------------------------------------------------------------------------------------------
/** Largeur et hauteur d'un fichier WebP (formats VP8, VP8L et VP8X). */
function webpSize(file) {
  const b = readFileSync(file);
  const kind = b.toString('ascii', 12, 16);
  if (kind === 'VP8 ') return { w: b.readUInt16LE(26) & 0x3fff, h: b.readUInt16LE(28) & 0x3fff };
  if (kind === 'VP8L') { const n = b.readUInt32LE(21); return { w: (n & 0x3fff) + 1, h: ((n >> 14) & 0x3fff) + 1 }; }
  if (kind === 'VP8X') return { w: b.readUIntLE(24, 3) + 1, h: b.readUIntLE(27, 3) + 1 };
  throw new Error(`image WebP illisible : ${file}`);
}
const shots = join(root, 'assets', 'shots');
const used = new Set();
/** Une capture de l'application : version 1x et 2x, dimensions écrites pour que la page ne saute pas au chargement.
 * `phone` : sous 700 px de large, la page montre à la place le gros plan `-m` pris par capture.mjs (une capture entière
 * serait illisible sur un téléphone). */
function img(name, alt, { sizes = '(min-width: 1180px) 1040px, 92vw', eager = false, phone = false } = {}) {
  const small = `${name}-1x.webp`, large = `${name}.webp`, close = `${name}-m.webp`;
  for (const f of phone ? [small, large, close] : [small, large]) { if (!existsSync(join(shots, f))) throw new Error(`capture absente : ${f} (pnpm site:shots)`); used.add(f); }
  const s = webpSize(join(shots, small)), l = webpSize(join(shots, large));
  const tag = `<img src="assets/shots/${small}" srcset="assets/shots/${small} ${s.w}w, assets/shots/${large} ${l.w}w" sizes="${sizes}" width="${s.w}" height="${s.h}" alt="${alt}"${eager ? ' fetchpriority="high"' : ' loading="lazy"'} decoding="async">`;
  if (!phone) return tag;
  const m = webpSize(join(shots, close));
  return `<picture><source media="(max-width: 699px)" srcset="assets/shots/${close}" width="${m.w}" height="${m.h}">${tag}</picture>`;
}

// --- Dessins venus du cœur ----------------------------------------------------------------------------------------
const { pages, symbols } = JSON.parse(readFileSync(join(root, 'assets', 'scene.json'), 'utf8'));
// `scene.json` vient de notre cœur, mais c'est un fichier : il est relu comme une donnée avant d'entrer dans la page.
// Un dessin ne contient que des formes SVG et des attributs de tracé ; tout le reste arrête la construction.
const TAGS = new Set(['g', 'path', 'line', 'rect', 'circle', 'ellipse', 'polyline', 'polygon', 'text', 'tspan']);
const ATTRS = new Set(['d', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry', 'width', 'height', 'points', 'transform', 'class', 'fill', 'stroke',
  'stroke-width', 'stroke-linecap', 'stroke-linejoin', 'stroke-dasharray', 'text-anchor', 'font-size', 'font-weight', 'dominant-baseline', 'opacity', 'style']);
for (const [key, svg] of Object.entries(symbols)) {
  if (typeof svg !== 'string') throw new Error(`dessin illisible : ${key}`);
  for (const [tag, close, name, rest] of svg.matchAll(/<(\/?)([\w:-]*)([^<>]*)>/g)) {
    if (!TAGS.has(name)) throw new Error(`balise inattendue dans le dessin ${key} : ${tag}`);
    if (close) continue;
    const attrs = rest.replace(/\/\s*$/, '');
    for (const [, attr] of attrs.matchAll(/([\w:-]+)\s*=\s*"[^"]*"/g)) if (!ATTRS.has(attr)) throw new Error(`attribut inattendu dans le dessin ${key} : ${attr}`);
    if (attrs.replace(/[\w:-]+\s*=\s*"[^"]*"/g, '').trim()) throw new Error(`balise mal formée dans le dessin ${key} : ${tag}`);
  }
  if (/<(?![\/\w])|url\(|javascript:/i.test(svg)) throw new Error(`contenu inattendu dans le dessin ${key}`);
}
/** Un nombre de la scène : jamais un texte glissé à sa place. */
const num = (v) => { const n = Number(v); if (!Number.isFinite(n)) throw new Error(`nombre attendu dans scene.json : ${v}`); return Math.round(n * 10) / 10; };
const among = (v, list) => { if (!list.includes(v)) throw new Error(`valeur inattendue dans scene.json : ${v}`); return v; };
// Quelques dessins du cœur portent un `style="…"` (un bout de trait droit, par exemple). La politique de contenu de la
// page refuse les styles en ligne : chacun devient une classe, écrite dans la feuille de style construite.
const inlineStyles = new Map();
for (const key of Object.keys(symbols)) {
  symbols[key] = symbols[key].replace(/ style="([^"]*)"/g, (_, css) => {
    if (!/^[\w\s:;.,#%()-]*$/.test(css)) throw new Error(`style inattendu dans le dessin ${key} : ${css}`);
    if (!inlineStyles.has(css)) inlineStyles.set(css, `sy-${inlineStyles.size + 1}`);
    return ` data-sy="${inlineStyles.get(css)}"`;
  });
}
const marks = JSON.parse(readFileSync(join(root, 'assets', 'marks.json'), 'utf8'));
// Nom d'un dessin, comme `ui/src/lib/symbols.svelte.ts` : une prise porte son nombre de prises et ses options.
function drawing(kind, inline, perBox, opts) {
  if (kind !== 'socket') return symbols[kind] ?? symbols.appliance ?? '';
  const n = Math.max(1, Math.min(4, perBox)), o = inline ? opts : 'ec', variant = o === 'ec' ? '' : ':' + o;
  return symbols[inline ? `inline:socket/${n}${variant}` : n === 1 && !variant ? 'socket' : `socket/${n}${variant}`] ?? symbols.socket ?? '';
}
/** La première feuille du schéma d'exemple, retracée comme `ui/src/lib/Unifilaire.svelte` : mêmes traits, mêmes symboles.
 * `pathLength="1"` sur chaque trait permet de le faire apparaître en le traçant ; `data-d` porte son délai précalculé. */
const delaySteps = new Set();
function schema(alt) {
  const s = pages[0], n = num, width = Math.max(1, n(s.width));
  const stepOf = (x) => { const k = Math.max(0, Math.min(36, Math.round((Math.max(0, x) / width) * 36))); delaySteps.add(k); return k; };
  const defIndex = new Map(), defList = [];
  const symRef = (y) => {
    const svg = drawing(y.kind, y.inline, y.per_box, y.opts);
    let id = defIndex.get(svg);
    if (!id) { id = `ss-${defList.length}`; defIndex.set(svg, id); defList.push({ id, svg }); }
    return `#${id}`;
  };
  const body = [];
  for (const l of s.lines) if (l.class !== 'ghost') body.push(`<line class="${among(l.class, ['wire', 'bus', 'frame'])} draw" data-d="${stepOf(Math.min(n(l.x1), n(l.x2)))}" x1="${n(l.x1)}" y1="${n(l.y1)}" x2="${n(l.x2)}" y2="${n(l.y2)}" pathLength="1"/>`);
  for (const c of s.contacts) { const d = stepOf(n(c.x) - 9); body.push(`<path class="wire draw" data-d="${d}" d="M${n(c.x)} ${n(c.y)} V${n(c.y + 6)} M${n(c.x)} ${n(c.y + 30)} L${n(c.x - 9)} ${n(c.y + 8)}" pathLength="1"/><circle class="dot pop" data-d="${d}" cx="${n(c.x - 9)}" cy="${n(c.y + 8)}" r="2.6"/>`); }
  for (const m of s.masks) body.push(`<rect class="mask" x="${n(m.x)}" y="${n(m.y)}" width="${n(m.w)}" height="${n(m.h)}"/>`);
  for (const y of s.symbols) {
    const at = y.vertical ? `translate(${n(y.x)} ${n(y.y)}) rotate(-90) translate(-20 -26)` : `translate(${n(y.x)} ${n(y.y)}) scale(${n(y.scale)})`;
    body.push(`<g class="sy pop" data-d="${stepOf(n(y.x))}" transform="${at}"><use href="${symRef(y)}"/></g>`);
  }
  for (const w of s.texts) {
    if (w.page_ref) continue; // renvois de page : propres au dossier imprimé
    const at = w.vertical ? `translate(${n(w.x)} ${n(w.y)}) rotate(-90)` : `translate(${n(w.x)} ${n(w.y)})`;
    body.push(`<text class="pop${w.bold ? ' bold' : ''}" data-d="${stepOf(n(w.x))}" text-anchor="${among(w.anchor, ['start', 'middle', 'end'])}" transform="${at}">${esc(w.text)}</text>`);
  }
  const defs = defList.length ? `<defs class="sy">${defList.map((d) => `<g id="${d.id}">${d.svg}</g>`).join('')}</defs>` : '';
  return `<svg class="schema" viewBox="0 0 ${width} ${n(s.height)}" role="img" aria-label="${alt}">${defs}${body.join('')}</svg>`;
}
/** Un symbole du catalogue du cœur, dans sa case de 40 x 40 (décor : la page le masque aux lecteurs d'écran). */
const symbol = (kind) => `<svg class="sy" viewBox="0 0 40 40" aria-hidden="true" focusable="false">${symbols[kind] ?? symbols.socket ?? ''}</svg>`;
// Le logo est celui de l'application : un seul dessin, celui de src-tauri/icons/source/.
const icon = readFileSync(join(repo, 'src-tauri', 'icons', 'source', 'icon.svg'), 'utf8');
const logo = icon.replace(/ width="\d+" height="\d+"/, ' class="logo" aria-hidden="true" focusable="false"');

// --- Liens --------------------------------------------------------------------------------------------------------
if (!site.appUrl) missing.add('appUrl');
if (!site.email) missing.add('email');
// Avant une mise en ligne (`--strict`), le bouton « Essayer » doit mener à une adresse publique en https :
// une adresse locale enverrait chaque visiteur sur son propre ordinateur.
if (strict && site.appUrl) {
  let url = null;
  try { url = new URL(site.appUrl); } catch { /* pas une adresse */ }
  if (!url || url.protocol !== 'https:' || ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)) { console.error(`--strict : l'adresse de la version web doit être publique et en https (reçu : ${site.appUrl})`); process.exit(1); }
}
// « M'envoyer le lien » (téléphone) : la messagerie du visiteur s'ouvre sans destinataire, l'adresse de la version web
// déjà écrite ; il l'envoie à lui-même. Le site ne reçoit rien.
const fill = (text) => typo(text).replace(/\{(\w+)\}/g, (_, k) => site[k] || content.todo);
const phone = `mailto:?subject=${encodeURIComponent(fill(get('phoneMail.subject')))}&body=${encodeURIComponent(fill(get('phoneMail.body')))}`;
// Téléchargements : les installeurs attachés à la release `v<version>` du dépôt public, noms donnés par
// .github/workflows/release.yml (Tauri). Changer `site.version` à chaque version publiée.
if (!site.repo) missing.add('repo');
if (!site.version) missing.add('version');
const repoUrl = (site.repo || '#').replace(/\/$/, ''), v = site.version || '';
const asset = (file) => `${repoUrl}/releases/download/v${v}/${file}`;
const links = {
  app: esc(site.appUrl || '#'), phone: esc(phone), repo: esc(repoUrl), issues: esc(`${repoUrl}/issues`), releases: esc(`${repoUrl}/releases`),
  windows: esc(asset(`Unifil_${v}_x64-setup.exe`)), macos: esc(asset(`Unifil_${v}_universal.dmg`)), linux: esc(asset(`Unifil_${v}_amd64.deb`)),
};
if (strict && !/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+$/.test(repoUrl)) { console.error(`--strict : adresse du dépôt inattendue (${site.repo})`); process.exit(1); }

// --- Le film (docs/adr/0050-teaser-sur-le-site.md) -----------------------------------------------------------------
// Deux formats produits par tools/film.mjs ; `preload="none"` : rien n'est téléchargé avant que le visiteur appuie
// sur lecture. Le format vertical sert les écrans étroits (style.css), le 16:9 les autres.
const filmDir = join(root, 'assets', 'film');
const film = [['h', 'teaser', 1280, 720], ['v', 'teaser-v', 720, 1280]].map(([kind, name, w, h]) => {
  for (const ext of ['mp4', 'jpg']) if (!existsSync(join(filmDir, `${name}.${ext}`))) throw new Error(`film absent : assets/film/${name}.${ext} (node site/tools/film.mjs)`);
  return { kind, w, h, src: `assets/film/${name}.mp4`, poster: `assets/film/${name}.jpg`, files: [`${name}.mp4`, `${name}.jpg`] };
});

// --- Écriture -----------------------------------------------------------------------------------------------------
rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, 'assets', 'shots'), { recursive: true });
const html = page({ t, x, c: content, site, img, schema, symbol, logo, links, film });
writeFileSync(join(dist, 'index.html'), html);
// Où entourer la même prise sur chaque dessin : mesuré à la capture (assets/marks.json), écrit en règles de style
// parce que la politique de contenu de la page refuse les styles en ligne.
const centre = (m) => `left:${Math.round((m.x + m.w / 2) * 10) / 10}%;top:${Math.round((m.y + m.h / 2) * 10) / 10}%`;
const generated = `\n/* Généré par build.mjs depuis assets/marks.json et les dessins du cœur */\n.ring--schema{${centre(marks.schema)}}\n.ring--plan{${centre(marks.plan)}}\n`
  + [...inlineStyles].map(([css, name]) => `.sy [data-sy="${name}"]{${css}}\n`).join('')
  + [...delaySteps].sort((a, b) => a - b).map((k) => `.schema [data-d="${k}"]{--d:${(k * 0.05).toFixed(2)}s}\n`).join('');
writeFileSync(join(dist, 'style.css'), readFileSync(join(root, 'src', 'style.css'), 'utf8') + generated);
for (const f of ['site.js', 'boot.js']) copyFileSync(join(root, 'src', f), join(dist, f));
for (const f of used) copyFileSync(join(shots, f), join(dist, 'assets', 'shots', f));
writeFileSync(join(dist, 'assets', 'icon.svg'), icon);
mkdirSync(join(dist, 'assets', 'film'), { recursive: true });
for (const f of film.flatMap((v) => v.files)) copyFileSync(join(filmDir, f), join(dist, 'assets', 'film', f));
// Licences : celle d'Unifil (MIT ou Apache-2.0, à la racine du dépôt) et celle de la police, sur une page à part.
const interLicense = join(repo, 'ui', 'node_modules', '@fontsource-variable', 'inter', 'LICENSE');
const licence = `<!doctype html>
<html lang="${site.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<meta name="color-scheme" content="light dark">
<title>${t('licence.title', { plain: true })}</title>
<link rel="icon" href="assets/icon.svg" type="image/svg+xml">
<link rel="stylesheet" href="style.css">
</head>
<body class="licence">
<main>
<h1>${t('licence.heading')}</h1>
<p>${t('licence.intro')}</p>
<h2>${t('licence.mit')}</h2>
<pre>${esc(readFileSync(join(repo, 'LICENSE-MIT'), 'utf8'))}</pre>
<h2>${t('licence.apache')}</h2>
<pre>${esc(readFileSync(join(repo, 'LICENSE-APACHE'), 'utf8'))}</pre>
<h2>${t('licence.inter')}</h2>
<pre>${existsSync(interLicense) ? esc(readFileSync(interLicense, 'utf8')) : esc(content.todo)}</pre>
<p><a href="./">${t('licence.back')}</a></p>
</main>
</body>
</html>
`;
writeFileSync(join(dist, 'licence.html'), licence);
// Inter, la police de l'application, servie par le site lui-même (aucun appel à un autre serveur).
const font = join(repo, 'ui', 'node_modules', '@fontsource-variable', 'inter', 'files', 'inter-latin-wght-normal.woff2');
if (existsSync(font)) copyFileSync(font, join(dist, 'assets', 'inter.woff2'));
else console.warn('Police Inter absente (pnpm install) : la page utilisera la police du système.');

const weight = (dir) => readdirSync(dir, { withFileTypes: true }).reduce((sum, e) => sum + (e.isDirectory() ? weight(join(dir, e.name)) : readFileSync(join(dir, e.name)).length), 0);
const filmWeight = film.flatMap((v) => v.files).filter((f) => f.endsWith('.mp4')).reduce((sum, f) => sum + readFileSync(join(filmDir, f)).length, 0);
console.log(`site/dist : ${Math.round((weight(dist) - filmWeight) / 1024)} Ko hors films (${Math.round(filmWeight / 1024)} Ko, chargés au clic), dont ${Math.round(Buffer.byteLength(html) / 1024)} Ko de HTML et ${used.size} images.`);
const unused = readdirSync(shots).filter((f) => f.endsWith('.webp') && !used.has(f));
if (unused.length) console.log(`Captures non utilisées par la page : ${unused.join(', ')}`);
if (missing.size) {
  console.warn(`À compléter dans site/content/fr.json avant toute mise en ligne : ${[...missing].join(', ')}`);
  if (strict) process.exit(1);
}
