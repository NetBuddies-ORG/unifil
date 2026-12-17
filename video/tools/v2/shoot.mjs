// Teaser v2, captures : clips de l'application (curseur compris, aucun texte incrusté) et images fixes, avec la
// position des éléments que la scène de composition doit viser. Tout va dans video/out/v2/media/.
// Plan : docs/propositions/2026-12-16-teaser-v2.md. Usage : node --experimental-websocket video/tools/v2/shoot.mjs
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, sleep } from '../browser.mjs';
import { aria, btn, btnEq, circuitHit, closePanels, halo, home, key, label, libItem, openExample } from '../app.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const MEDIA = join(here, '..', '..', 'out', 'v2', 'media');
rmSync(MEDIA, { recursive: true, force: true });
mkdirSync(MEDIA, { recursive: true });
const S = 4 / 3; // pixels de l'image pour un pixel CSS
const boxes = {};
const px = (b) => b && { x: b.x * S, y: b.y * S, w: b.w * S, h: b.h * S };

const profile = mkdtempSync(join(tmpdir(), 'unifil-v2-'));
const page = await launch({ profile });
const still = async (name) => { await page.hideCursor(); await sleep(250); writeFileSync(join(MEDIA, name + '.png'), await page.shot()); console.log('image', name); };
const clip = async (name, act) => { await page.startRecording(join(MEDIA, name)); await sleep(120); await act(); const t = await page.stopRecording(); console.log('clip', name, t.frames.length, (t.end - t.frames[0].t).toFixed(1), 's'); };
const box = async (name, js) => { boxes[name] = px(await page.box(js)); if (!boxes[name]) console.warn('  pas de repère pour', name); };
const tab = (i) => page.eval(`document.querySelectorAll('.viewbar .seg button')[${i}].click()`);
const step = async (name) => { await page.eval(`${aria(name)}.click()`); await sleep(1500); await page.overlay(); };

const status = () => page.eval(`document.querySelector('footer.status .checks')?.textContent.trim() ?? ''`);
const pressZ = async (mod) => { for (const type of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, key: 'z', code: 'KeyZ', modifiers: mod, windowsVirtualKeyCode: 90 }); };
const undo = async (dirty) => { const before = await status(); await pressZ(4); await sleep(350); if ((await status()) === before && dirty) await pressZ(2); await sleep(250); };
// Un dépôt franc depuis la bibliothèque sur le circuit n (repère du schéma, de gauche à droite).
const fastDrop = async (n, ms = 380, mark = true) => {
  const lib = await page.waitBox(libItem, 'bibliothèque');
  const c = await page.waitBox(circuitL(n), `circuit ${n}`);
  await page.moveTo(lib.cx, lib.cy, mark ? 260 : 80);
  await page.down();
  await page.moveTo(lib.cx + 8, lib.cy + 4, 50);
  await page.moveTo(c.cx, c.cy + 30, ms);
  await sleep(mark ? 90 : 40);
  if (mark) page.mark('sfx', { sound: 'drop' });
  await page.up();
  await sleep(150);
  await page.eval(`document.querySelector('aside.panel .close')?.click(); ${aria('Fermer')}?.click();`);
  await sleep(150);
};
// Zone de dépôt du circuit portant la lettre L : la case dont le haut contient son repère.
const circuitL = (L) => `(() => { const lab = [...document.querySelectorAll('svg.screen text')].filter((e) => e.textContent.trim() === ${JSON.stringify(L)}).map((e) => e.getBoundingClientRect()); return [...document.querySelectorAll('svg.screen rect.hit[data-t="circuit"]')].find((h) => { const b = h.getBoundingClientRect(); return lab.some((r) => r.x >= b.x - 6 && r.x <= b.x + b.width * 0.5 && r.y >= b.y - 40 && r.y <= b.y + b.height * 0.5); }); })()`;
// Premier point du circuit n : la prise déposée prend le rang 1 (R1 dans « À placer »).
const newPoint = (n) => `(() => { const c = ${circuitL(n)}.getBoundingClientRect(); const l = [...document.querySelectorAll('svg.screen rect.hit[data-t="point"]')].filter((p) => { const b = p.getBoundingClientRect(); return b.x + b.width / 2 > c.x && b.x + b.width / 2 < c.right; }); l.sort((a, b) => a.getBoundingClientRect().y - b.getBoundingClientRect().y); return l[0]; })()`;
const leaf = (re, where = 'document') => `[...(${where}).querySelectorAll('*')].find((e) => !e.children.length && e.getClientRects().length && ${re}.test(e.textContent.trim()))`;
// Vue de travail du projet de démo : schéma à 63 %, centré sur les circuits de prises Q à W.
const demoView = async () => {
  await tab(0); await sleep(600);
  await page.eval(`document.querySelector('button[aria-label="Voir tout le schéma (Maj + 1)"]')?.click()`);
  await sleep(700);
  const b = await page.waitBox(circuitL(R), 'circuit R');
  await page.moveTo(b.cx, b.y + 30, 10);
  // Zoom lu sur l'indicateur « NN % » : on monte jusqu'à 50 % environ, quel que soit le point de départ.
  const zoom = () => page.eval(`(() => { const e = ${leaf('/^\\d+\\s*%$/')}; return e ? parseInt(e.textContent) : 0; })()`);
  for (let i = 0; i < 12 && (await zoom()) < 48; i++) { const c = await page.box(circuitL(R)); await page.moveTo(c.cx, c.y + 30, 10); await page.wheel(-30, 1, { zoom: true }); await sleep(160); }
  for (let i = 0; i < 12 && (await zoom()) > 60; i++) { const c = await page.box(circuitL(R)); await page.moveTo(c.cx, c.y + 30, 10); await page.wheel(30, 1, { zoom: true }); await sleep(160); }
  console.log('  zoom', await zoom());
  await sleep(500);
  // Glisser la vue (molette horizontale) jusqu'à mettre R vers x = 560.
  // Sens de la molette horizontale mesuré, pas supposé.
  await page.moveTo(900, 640, 10); // la molette agit sous le curseur : sur le schéma, pas sur la bibliothèque
  const x0 = (await page.box(circuitL(R))).x; await page.wheel(0, 1, { dx: 60 }); await sleep(120);
  const PAN = (await page.box(circuitL(R))).x < x0 ? 1 : -1;
  for (let i = 0; i < 40; i++) {
    const q = await page.box(circuitL(R));
    if (Math.abs(q.x - 560) < 30) break;
    await page.wheel(0, 1, { dx: Math.sign(q.x - 560) * Math.min(120, Math.abs(q.x - 560)) * PAN });
    await sleep(80);
  }
  await sleep(600);
  await page.overlay();
};
// Rangs des circuits sur le schéma de la démo (A = 0) : P, Q, R prises du rez-de-chaussée, U à W chambres.
const R = 'R', U = 'U', V = 'V', Wc = 'W', X = 'X';
const E = R, B2 = R;

try {
  // ——— Projet de démonstration : une prise de plus sur le circuit E, et ses quatre vues ———
  await home(page);
  await openExample(page);
  await demoView();
  await page.moveTo(300, 260, 10);
  await clip('hook', async () => { await sleep(300); await fastDrop(E, 560); await sleep(500); });
  await box('circuit', circuitL(E));
  await box('q_schema', newPoint(E));
  await still('q-schema');
  await tab(1); await sleep(900);
  await page.eval(`(() => { const e = ${leaf('/^R$/')}; (e?.closest('tr') ?? e)?.scrollIntoView({ block: 'center' }); })()`);
  await sleep(500);
  await box('q_list', `(() => { const e = ${leaf('/^R$/')}; return e?.closest('tr') ?? e?.parentElement; })()`);
  await still('q-list');
  await step('Plan');
  await sleep(600);
  await box('q_plan', leaf('/^R\\d+$/', `document.querySelector('aside') ?? document`));
  await still('q-plan');
  await step('Dossier');
  await sleep(1400);
  // Repère « R » du circuit sur sa feuille : la lettre à la hauteur de « Q » ou de « S ».
  await page.eval(`(() => { for (const p of document.querySelectorAll('.pages .page')) { const t = [...p.querySelectorAll('svg text')]; const n = t.find((e) => ['Q', 'S'].includes(e.textContent.trim())); const r = n && t.find((e) => e.textContent.trim() === 'R' && Math.abs(e.getBoundingClientRect().y - n.getBoundingClientRect().y) < 3); if (r) { p.scrollIntoView({ block: 'center' }); window.__r = r; return true; } } })()`);
  await sleep(700);
  await box('q_dossier', `window.__r`);
  await still('q-dossier');

  // ——— Rafale : une prise par circuit, que le montage cale chacune sur un temps ———
  await step('Installation');
  await demoView();
  await page.moveTo(300, 260, 10);
  await clip('drag', async () => { for (const n of [U, V, Wc, X]) await fastDrop(n, 330); await sleep(300); });

  // ——— RGIE : le circuit R rempli hors caméra jusqu'à la limite, la 9e prise à l'image ———
  await demoView();
  for (let i = 0; i < 12; i++) { await fastDrop(B2, 300, false); await sleep(200); if (process.env.DBG) writeFileSync(join(process.env.DBG, `prep-${i}.png`), await page.shot()); if (/corriger/.test(await status())) { await undo(true); break; } }
  console.log('  état avant la prise de trop :', await status());
  await demoView();
  await page.moveTo(300, 260, 10);
  await clip('rgie', async () => {
    await fastDrop(B2, 460);
    page.mark('sfx', { sound: 'alert' });
    await sleep(250);
    await page.click(`document.querySelector('footer.status .checks')`, { ms: 420, sound: null });
    await sleep(500);
    const finding = `[...document.querySelectorAll('.drawer .finding-go')].find((e) => /le maximum est 8/.test(e.textContent))`;
    boxes.rgieRef = px(await page.box(finding));
    boxes.rgieText = await page.eval(`${finding}?.textContent.trim().slice(0, 60)`);
    await sleep(900);
    page.mark('undo');
    await undo(true);
    page.mark('sfx', { sound: 'resolve' });
    await sleep(1400);
  });
  console.log('  état après annuler :', await status());


  // ——— Projet d'exemple : schéma entier, liste, tableau, plan ———
  await openExample(page);
  await still('all');
  await tab(1); await sleep(900); await page.overlay();
  await page.moveTo(900, 520, 10);
  await clip('list', async () => { await page.wheel(70, 40, { gap: 40 }); await sleep(300); });
  await tab(2); await sleep(900);
  await still('din');
  await step('Plan');
  for (const f of ['Éclairage', 'Prises', 'Appareils']) { await page.eval(`${btnEq(f)}.click()`); await sleep(600); await still('plan-' + f.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase()); }
  await page.eval(`${btnEq('Tout')}.click()`); await sleep(500);
  await still('plan-tout');
  await page.eval(`${btn('Calque')}.click()`); await sleep(700);
  await still('plan-calque');
  await page.eval(`${btn('Calque')}.click()`); await sleep(500);
  await page.overlay();
  await page.moveTo(1000, 480, 10);
  await page.wheel(-40, 3, { zoom: true, gap: 120 });
  await sleep(700);
  await clip('place', async () => {
    const s = await page.waitBox(halo('Q2'), 'lampe Q2');
    await page.drag(s.cx, s.cy, s.cx + 70, s.cy + 75, { ms: 700 });
    await key(page, 'Escape');
    await sleep(250);
    const l = await page.waitBox(label('D1'), 'repère D1');
    await page.drag(l.cx, l.cy, l.cx + 34, l.cy - 44, { ms: 600 });
    await key(page, 'Escape');
    await sleep(500);
  });

  // ——— Dossier : les feuilles une à une, puis le vrai PDF ———
  await step('Dossier');
  await sleep(1200);
  for (const t of ['Vue tableau DIN', 'Éclairage à part']) await page.eval(`[...document.querySelectorAll('label')].find((l) => l.textContent.includes(${JSON.stringify(t)})).click()`);
  await sleep(1800);
  await page.hideCursor();
  const n = await page.eval(`document.querySelectorAll('.pages .page').length`);
  for (let i = 0; i < n; i++) {
    const r = await page.eval(`(() => { const p = document.querySelectorAll('.pages .page')[${i}]; p.scrollIntoView({ block: 'center' }); const b = p.getBoundingClientRect(); return { x: b.x, y: b.y, width: b.width, height: b.height }; })()`);
    await sleep(250);
    const shot = await page.send('Page.captureScreenshot', { format: 'png', clip: { ...r, scale: 1 } });
    writeFileSync(join(MEDIA, `sheet-${String(i + 1).padStart(2, '0')}.png`), Buffer.from(shot.data, 'base64'));
  }
  boxes.sheets = n;
  console.log('feuilles', n);
  const downloads = join(MEDIA, 'pdf');
  mkdirSync(downloads, { recursive: true });
  await page.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads });
  await page.eval(`${btn('Enregistrer le PDF')}.click()`);
  let pdf = null;
  for (let i = 0; i < 100 && !pdf; i++) { await sleep(100); pdf = readdirSync(downloads).find((f) => f.endsWith('.pdf')); }
  if (!pdf) throw new Error('le PDF n’a pas été enregistré');
  execFileSync('sips', ['-s', 'format', 'png', '-Z', '2600', join(downloads, pdf), '--out', join(MEDIA, 'pdf-page1.png')], { stdio: 'ignore' });

  // ——— Accueil : « Ouvrir l'exemple » ———
  await page.eval(`(async () => { localStorage.clear(); sessionStorage.clear(); for (const d of await indexedDB.databases()) await new Promise((r) => { const q = indexedDB.deleteDatabase(d.name); q.onsuccess = q.onerror = q.onblocked = r; }); })()`);
  await home(page);
  await page.moveTo(1100, 620, 10);
  await clip('home', async () => {
    await sleep(200);
    await page.click(btn("Ouvrir l'exemple"), { ms: 800 });
    await sleep(1600);
  });
  writeFileSync(join(MEDIA, 'boxes.json'), JSON.stringify(boxes, null, 1));
  console.log(JSON.stringify(boxes));
  if (page.errors.length) console.error('erreurs de la page', page.errors.slice(0, 5));
} finally {
  await page.close();
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); } catch { /* laissé */ }
}
