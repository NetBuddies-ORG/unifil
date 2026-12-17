// Captures d'écran du site vitrine, prises sur la version web locale d'Unifil (pnpm dev:web, http://localhost:5173).
// Chaque écran du projet de démonstration (docs/adr/0036-projet-de-demonstration.md), ouvert depuis l'accueil, est
// photographié deux fois (2x et 1x) dans site/assets/shots/. Aucune dépendance : un navigateur déjà installé, piloté
// sans fenêtre dans un profil temporaire. Usage : pnpm site:shots
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch } from './cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, '..', 'assets', 'shots');
mkdirSync(out, { recursive: true });
const profile = mkdtempSync(join(tmpdir(), 'unifil-shots-'));
const APP = process.env.SITE_APP ?? 'http://localhost:5173/';

// Runs in the page: a second engine on the same browser storage opens the demonstration project (docs/adr/0036) and
// returns the first sheet of the schema as the core lays it out for print, with its symbol drawings: the site retraces
// it in SVG. Each pass then empties the storage (CLEAR), so the app starts from its home screen.
const SCENE = async () => {
  const m = await import('/src/lib/bridge.ts');
  const b = await m.createBridge();
  await b.init('2026-12-16');
  await b.send({ op: 'texts', texts: (await import('/src/lib/i18n.ts')).dictionary() });
  await b.newProject('2026-12-16', 'demonstration', 'example');
  const inst = (await b.send({ op: 'show', screen: 'dossier' })).view;
  return { pages: inst.pages, symbols: inst.symbols, sheets: inst.sheets.length };
};
// Resolves once the deletion is queued (`onblocked` while the app holds the base open): the next page load completes
// it. Two in a row without a load between them never settle.
const CLEAR = `(async () => { localStorage.clear(); sessionStorage.clear(); for (const d of await indexedDB.databases()) await new Promise((r) => { const q = indexedDB.deleteDatabase(d.name); q.onsuccess = q.onerror = q.onblocked = r; }); })()`;

const W = 1280, H = 800;
const page = await launch({ profile, width: W, height: H });
if (process.env.SHOTS_TRACE) for (const k of ['eval', 'click', 'goto']) { const f = page[k]; page[k] = (...a) => { console.error(new Date().toISOString().slice(14, 22), k, String(a[0]).slice(0, 60)); return f(...a); }; }
const box = (js) => page.eval(`(() => { const e = ${js}; if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
const clickAt = async (b) => { const x = b.x + b.width / 2, y = b.y + b.height / 2; await page.mouse('mouseMoved', x, y); await page.mouse('mousePressed', x, y); await page.mouse('mouseReleased', x, y); await page.sleep(450); };
// Un cadre de `w` x `h` autour d'un rectangle, sans sortir de `area` (la partie de la fenêtre où se trouve le dessin) ;
// `ax`, `ay` : où placer le rectangle dans le cadre (0,5 = au milieu). `mark` : le rectangle dans ce cadre, en pour cent.
const around = (r, w, h, area, ax = 0.5, ay = 0.5) => {
  const x = Math.max(area.x, Math.min(area.x + area.width - w, r.x + r.width / 2 - w * ax)), y = Math.max(area.y, Math.min(area.y + area.height - h, r.y + r.height / 2 - h * ay));
  const pct = (v, of) => Math.round((v / of) * 1000) / 10;
  return { clip: { x, y, width: w, height: h }, mark: { x: pct(r.x - x, w), y: pct(r.y - y, h), w: pct(r.width, w), h: pct(r.height, h) } };
};
// Le projet de démonstration, toujours dans son état d'origine : l'accueil le rouvre tel que le cœur le fournit.
const reopen = async () => { await page.goto(APP); await page.sleep(900); await page.click("Ouvrir l'exemple"); await page.sleep(1800); };
// Fait glisser le schéma de `dx` pixels vers la gauche (molette horizontale, comme un pavé tactile).
const pan = async (dx, at = { x: W / 2, y: H / 2 }) => { for (let i = 0; i < Math.abs(dx) / 100; i++) { await page.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: at.x, y: at.y, deltaX: Math.sign(dx) * 100, deltaY: 0 }); await page.sleep(30); } await page.sleep(400); };
// La prise Q1 « Salon - prises » : la même sur le schéma, le plan et le dossier.
const socketOnSchema = `(() => { const t = [...document.querySelectorAll('svg.screen text')].find((e) => e.textContent.trim() === 'Salon - prises'); if (!t) return null; const a = t.getBoundingClientRect();
  const hits = [...document.querySelectorAll('svg.screen rect.hit[data-t=point]')].map((e) => [e, e.getBoundingClientRect()]).filter(([, r]) => r.width < 120 && r.width > 0);
  hits.sort(([, p], [, q]) => Math.hypot(p.x + p.width / 2 - a.x - 40, p.y + p.height / 2 - a.y + 30) - Math.hypot(q.x + q.width / 2 - a.x - 40, q.y + q.height / 2 - a.y + 30)); return hits[0]?.[0] ?? null; })()`;
const marks = {};

async function pass(scale) {
  const suffix = scale === 1 ? '-1x' : '';
  const save = async (name, clip) => { writeFileSync(join(out, name + suffix + '.webp'), await page.shot(clip)); console.log('saved', name + suffix); };
  // Gros plan pour téléphone (`-m`, en 2x seulement) : une capture entière y serait illisible, on montre le détail qui
  // compte. Le cadre se place d'après un élément de l'écran ; s'il a disparu, la capture s'arrête plutôt que de viser à côté.
  const near = async (name, js, clip) => {
    if (scale !== 2) return;
    const r = await box(js);
    if (!r) throw new Error('repère introuvable pour le gros plan : ' + name);
    writeFileSync(join(out, name + '-m.webp'), await page.shot(clip(r)));
    console.log('saved', name + '-m');
  };
  const leaf = (text) => `[...document.querySelectorAll('body *')].find((e) => !e.children.length && e.textContent.trim() === ${JSON.stringify(text)})`;
  await page.size(W, H, scale);
  // Les préférences de confort (bibliothèque repliée…) repartent de zéro : chaque passe photographie le même état.
  await page.eval(CLEAR);
  await reopen();
  await page.click('Installation');
  // La bibliothèque ouverte sur les prises, le schéma à 100 % sur les circuits de prises du rez-de-chaussée.
  await page.click('Revenir à 100 %');
  await page.sleep(500);
  {
    const r = await box(socketOnSchema);
    if (!r) throw new Error('prise Q1 introuvable sur le schéma');
    await pan(r.x - 560, { x: 900, y: 600 });
  }
  await save('installation-add');
  await near('installation-add', `document.querySelector('.item[data-kind]')`, (r) => ({ x: Math.max(0, r.x - 70), y: Math.max(56, r.y - 110), width: 440, height: 400 }));
  await reopen();
  await page.click('Installation');
  await page.click('Replier la bibliothèque');
  await page.click('Revenir à 100 %');
  await page.sleep(500);
  {
    const r = await box(socketOnSchema);
    if (!r) throw new Error('prise Q1 introuvable sur le schéma');
    await pan(r.x - 420, { x: 700, y: 600 });
  }
  await save('installation');
  await page.click('Projet');
  await save('project');
  // Le formulaire dans une fenêtre étroite : ses champs se resserrent, on lit l'adresse sans la couper.
  if (scale === 2) {
    const title = `[...document.querySelectorAll('h2, h3, h4, legend')].find((e) => /^L.installation$/.test(e.textContent.trim()))`;
    await page.size(480, H, scale);
    await page.sleep(400);
    await page.eval(`${title}?.scrollIntoView({ block: 'start' })`);
    await page.sleep(300);
    await near('project', title, (r) => ({ x: 0, y: r.y + 2, width: 480, height: 436 }));
    await page.size(W, H, scale);
    await page.sleep(400);
  }
  await page.click('Plan');
  await page.sleep(600);
  await save('plan');
  await near('plan', `[...document.querySelectorAll('svg text')].find((e) => e.textContent.trim() === 'Cuisine')`, (r) => ({ x: r.x + r.width / 2 - 215, y: r.y + r.height / 2 - 165, width: 440, height: 400 }));
  // La prise Q1 du salon, sur le plan puis sur le schéma : le site entoure la même prise des deux côtés. Un repère du
  // plan porte une bulle d'aide (<title>) avant son texte : seul son propre texte compte.
  const item = `[...document.querySelectorAll('svg text')].find((e) => [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join('').trim() === 'Q1')?.closest('g.item')?.querySelector('g.sy')`;
  const onPlan = await box(item);
  if (onPlan) {
    // Sans la colonne ni les barres : seulement le plan.
    const stage = await box(`[...document.querySelectorAll('svg text')].find((e) => [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join('').trim() === 'Q1')?.closest('svg')`);
    const v = around(onPlan, 600, 450, stage, 0.3, 0.3);
    marks.plan = v.mark;
    await save('view-plan', v.clip);
  } else throw new Error('prise Q1 introuvable sur le plan');
  await page.click('Dossier');
  await page.sleep(800);
  await save('dossier');
  // Le bas de la première feuille : les cases du responsable et de l'organisme.
  await page.eval(`document.querySelector('.pages .page')?.scrollIntoView({ block: 'end' })`);
  await page.sleep(300);
  await near('dossier', `document.querySelector('.pages .page')`, (r) => ({ x: r.x + r.width * 0.272 - 6, y: r.y + r.height - 432, width: 484, height: 440 }));
  // Le schéma à 100 %, dans une fenêtre assez large pour le montrer en entier.
  await page.size(2300, 1300, scale);
  await reopen();
  await page.click('Installation');
  await page.click('Replier la bibliothèque').catch(() => {});
  await page.click('Revenir à 100 %');
  await page.sleep(500);
  const hit = await box(socketOnSchema);
  if (hit) {
    // Plus de place au-dessus de la prise : on voit la lettre du circuit et son disjoncteur.
    const v = around(hit, 600, 450, { x: 0, y: 0, width: 2300, height: 1300 }, 0.5, 0.74);
    marks.schema = v.mark;
    await save('view-schema', v.clip);
  } else throw new Error('prise Q1 introuvable sur le schéma à 100 %');
  // La tête du schéma à 100 % : le compteur, le différentiel général et les premiers circuits.
  await near('installation', `[...document.querySelectorAll('svg.screen text')].find((e) => e.textContent.includes('400 V'))`, (r) => ({ x: Math.max(0, r.x - 24), y: Math.max(0, r.y - 76), width: 440, height: 400 }));
  await page.size(W, H, scale);
}

try {
  await page.goto(APP);
  await page.eval(CLEAR);
  await page.goto(APP);
  const built = await page.eval(`(${SCENE.toString()})()`);
  // Le schéma tel que le cœur le compose pour l'impression, et ses dessins de symboles : le site le retrace en SVG.
  writeFileSync(join(out, '..', 'scene.json'), JSON.stringify({ pages: built.pages, symbols: built.symbols }));
  await pass(2);
  await pass(1);
  writeFileSync(join(out, '..', 'marks.json'), JSON.stringify(marks, null, 2) + '\n');
  console.log('marks', JSON.stringify(marks), 'errors', JSON.stringify(page.errors.slice(0, 5)));
} finally {
  await page.close();
  // Le navigateur peut tenir son profil encore un instant : un dossier temporaire resté là n'est pas une erreur.
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 400 }); } catch { /* laissé au système */ }
}
