// Vérifie le site construit (site/dist) dans un vrai navigateur, sans fenêtre : il doit être servi en local
// (python -m http.server 4175 --directory site/dist, ou l'entrée « site » de .claude/launch.json).
//   node site/tools/check.mjs [dossier-des-captures]
// Trois largeurs (1280, 768, 360 px). Échoue si : une erreur de console, une requête vers un autre hôte, un défilement horizontal, un texte sous 15 px,
// un bouton sous 44 px de haut, une image sans texte alternatif, ou un dessin resté caché après le défilement.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { launch } from './cdp.mjs';

const URL_ = process.env.SITE_URL ?? 'http://127.0.0.1:4175/';
const shotsDir = process.argv[2];
if (shotsDir) mkdirSync(shotsDir, { recursive: true });
const profile = mkdtempSync(join(tmpdir(), 'unifil-site-'));
const page = await launch({ profile, width: 1280, height: 800, scale: 1 });
const problems = [];
const origin = new URL(URL_).origin;
await page.send('Network.enable');
await page.send('Log.enable');
page.on((m) => {
  if (m.method === 'Network.requestWillBeSent' && !m.params.request.url.startsWith('data:') && new URL(m.params.request.url).origin !== origin) problems.push('requête vers un autre hôte : ' + m.params.request.url);
  if (m.method === 'Network.loadingFailed' && !m.params.canceled) problems.push('ressource en échec : ' + m.params.errorText);
  if (m.method === 'Network.responseReceived' && m.params.response.status >= 400) problems.push(`${m.params.response.status} : ${m.params.response.url}`);
  if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') problems.push('console : ' + m.params.entry.text);
  if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') problems.push('console.error : ' + m.params.args.map((a) => a.value).join(' '));
});

// Mesures prises dans la page : tout ce qui se lit ou se clique.
const AUDIT = () => {
  const out = [];
  const seen = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden'; };
  if (document.documentElement.scrollWidth > innerWidth + 1) out.push(`défilement horizontal : ${document.documentElement.scrollWidth} px pour ${innerWidth} px`);
  for (const e of document.querySelectorAll('main *, header *, footer *')) {
    if (e.closest('svg') || !seen(e)) continue;
    const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    if (own && e.closest('[aria-hidden="true"]') === null && parseFloat(getComputedStyle(e).fontSize) < 15) out.push(`texte sous 15 px : « ${e.textContent.trim().slice(0, 40)} »`);
  }
  for (const e of document.querySelectorAll('a.button, button, summary, header nav a')) if (seen(e) && e.getBoundingClientRect().height < 44) out.push(`cible sous 44 px : « ${e.textContent.trim().slice(0, 40)} » (${Math.round(e.getBoundingClientRect().height)} px)`);
  for (const e of document.querySelectorAll('img')) if (!e.alt) out.push('image sans texte alternatif : ' + e.src);
  for (const e of document.querySelectorAll('img')) if (seen(e) && e.complete && !e.naturalWidth) out.push('image non chargée : ' + e.src);
  if (document.querySelectorAll('h1').length !== 1) out.push('la page doit avoir un seul h1');
  return out;
};
const HIDDEN = () => [...document.querySelectorAll('[data-reveal]:not(.in), .node:not(.on)')].map((e) => e.className || e.tagName);

const still = [{ name: 'prefers-reduced-motion', value: 'reduce' }];
const views = [
  { name: 'ordinateur', w: 1280, h: 800, media: [...still, { name: 'prefers-color-scheme', value: 'light' }] },
  { name: 'sombre', w: 1280, h: 800, media: [...still, { name: 'prefers-color-scheme', value: 'dark' }] },
  { name: 'tablette', w: 768, h: 1024, media: [...still, { name: 'prefers-color-scheme', value: 'light' }] },
  { name: 'telephone', w: 360, h: 740, media: [...still, { name: 'prefers-color-scheme', value: 'light' }], mobile: true },
];
try {
  for (const v of views) {
    await page.size(v.w, v.h, 1, !!v.mobile);
    await page.media(v.media);
    await page.goto(URL_);
    // Les images sous la fenêtre ne se chargent qu'à l'approche : on parcourt la page, puis on attend qu'elles soient là.
    await page.eval(`(async () => { for (const i of document.images) i.loading = 'eager'; const late = new Promise((r) => setTimeout(r, 8000)); await Promise.race([late, Promise.all([...document.images].map((i) => i.complete ? null : new Promise((r) => { i.onload = i.onerror = r; })))]); })()`);
    for (const p of await page.eval(`(${AUDIT.toString()})()`)) problems.push(`${v.name} : ${p}`);
    // Sans mouvement, tout doit être dans son état final sans défiler.
    for (const h of await page.eval(`(${HIDDEN.toString()})()`)) problems.push(`${v.name} : resté caché sans mouvement : ${h}`);
    if (shotsDir) {
      const height = await page.eval('document.documentElement.scrollHeight');
      const slice = v.mobile ? 1500 : 1300;
      for (let y = 0, i = 1; y < height; y += slice, i++) {
        const r = await page.send('Page.captureScreenshot', { format: 'webp', quality: 80, captureBeyondViewport: true, clip: { x: 0, y, width: v.w, height: Math.min(slice, height - y), scale: 1 } });
        writeFileSync(join(shotsDir, `${v.name}-${String(i).padStart(2, '0')}.webp`), Buffer.from(r.data, 'base64'));
      }
    }
  }
  // Avec le mouvement, sur les deux mises en page (fil en marge, puis barre sous l'en-tête) : on fait défiler toute la
  // page, puis plus rien ne doit rester replié.
  for (const v of [{ name: 'mouvement', w: 1280, h: 800 }, { name: 'mouvement au téléphone', w: 360, h: 740, mobile: true }]) {
    await page.size(v.w, v.h, 1, !!v.mobile);
    await page.media([{ name: 'prefers-reduced-motion', value: 'no-preference' }, { name: 'prefers-color-scheme', value: 'light' }]);
    await page.goto(URL_);
    const before = (await page.eval(`(${HIDDEN.toString()})()`)).length;
    if (!before) problems.push(`${v.name} : rien n’était replié au départ (le fil devrait attendre le défilement)`);
    await page.eval(`(async () => { document.documentElement.style.scrollBehavior = 'auto'; for (let y = 0; y <= document.documentElement.scrollHeight; y += 300) { scrollTo(0, y); await new Promise((r) => setTimeout(r, 60)); } })()`);
    await page.sleep(400);
    for (const h of await page.eval(`(${HIDDEN.toString()})()`)) problems.push(`${v.name} : resté caché après le défilement : ${h}`);
    // Le fil qui relie les deux cercles doit être tracé, que les dessins soient côte à côte ou l'un sous l'autre.
    if (!(await page.eval(`(document.querySelector('.views__link path')?.getAttribute('d') || '').length > 10`))) problems.push(`${v.name} : le fil entre les deux dessins n’est pas tracé`);
    // Les bascules : chaque bouton d'étape montre son écran, et un seul.
    const steps = await page.eval(`(async () => { const seen = []; for (const b of document.querySelectorAll('[data-step]')) { b.click(); await new Promise((r) => setTimeout(r, 500)); seen.push([...document.querySelectorAll('[data-panel]')].filter((p) => p.offsetParent !== null).map((p) => p.dataset.panel).join(',')); } return seen.join(' '); })()`);
    if (steps && steps !== '0 1 2 3') problems.push(`${v.name} : étapes, écrans affichés après chaque clic = ${steps}`);
  }
  for (const e of page.errors) problems.push('exception : ' + e);
} finally {
  await page.close();
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 400 }); } catch { /* laissé au système */ }
}
if (problems.length) { console.error([...new Set(problems)].join('\n')); process.exit(1); }
console.log('Site vérifié : aucune erreur de console, aucune requête extérieure, lisible à 360, 768 et 1280 px, clair et sombre.');
