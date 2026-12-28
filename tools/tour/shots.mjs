// Les images de la visite guidée (`ui/src/lib/Tour.svelte`) : les vrais écrans d'Unifil, photographiés sur la maison de
// démonstration, en français et en néerlandais, avec la place de ce que chaque arrêt montre.
//
//   pnpm build:web && pnpm tour:shots
//
// À relancer quand un écran de la visite change. Écrit `ui/src/lib/tour/*.webp` et `ui/src/lib/tour/spots.gen.json`,
// à relire avant de les garder. Rien n'est téléchargé : le site construit est servi sur cette machine, ouvert dans un
// Chrome déjà installé (variable CHROME pour le désigner).
import { createServer } from 'node:http';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { extname, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { launch, newPage } from '../../perf/web/cdp.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const dist = resolve(root, 'ui/dist'), out = resolve(root, 'ui/src/lib/tour');
const W = 1440, H = 810, SCALE = 1.5, QUALITY = 72;

/** Les pièces de la maison, pour les images néerlandaises seulement : la démonstration elle-même est en français. */
const DUTCH = [
  ['Salle à manger', 'Eetkamer'], ['Salle de bain', 'Badkamer'], ['Salle de jeux', 'Speelkamer'], ['Salle de jeu', 'Speelkamer'], ['Chambre', 'Slaapkamer'], ['chambre', 'slaapkamer'], ['Buanderie', 'Wasplaats'],
  ['Bureau', 'Bureau'], ['Cuisine', 'Keuken'], ['cuisine', 'keuken'], ['Escalier', 'Trap'], ['escalier', 'trap'], ['Couloir', 'Gang'], ['Hall', 'Inkomhal'], ['Salon', 'Woonkamer'], ['salon', 'woonkamer'], ['salle à manger', 'eetkamer'], ['salle de bain', 'badkamer'], ['salle de jeux', 'speelkamer'],
  ['Éclairage et prises extérieurs', 'Verlichting en stopcontacten buiten'], ['Extérieur et garage', 'Buiten en garage'], ['Extérieur', 'Buiten'], ['Chauffage', 'Verwarming'], ['Chauffe-eau', 'Boiler'], ['éclairage', 'verlichting'], ['Prises', 'Stopcontacten'], ['prises', 'stopcontacten'], ['murs', 'wanden'], ['lampes', 'lampen'],
  ['Lave-linge', 'Wasmachine'], ['Lave-vaisselle', 'Vaatwasser'], ['Séchoir', 'Droogkast'], ['Congélateur', 'Diepvriezer'], ['Frigo américain, raccord d\'eau', 'Koelkast met wateraansluiting'], ['Frigo', 'Koelkast'], ['Four', 'Oven'], ['Taque électrique', 'Kookplaat'], ['Micro-ondes', 'Microgolfoven'], ['Hotte', 'Dampkap'],
  ['Bain à remous', 'Bubbelbad'], ['bain à remous', 'bubbelbad'], ['Mixte', 'Gemengd'], ['(évolutive)', ''], ['1er étage', '1e verdieping'], ['Étage', 'Verdieping'], ['RDC', 'Gelijkvloers'], ['SDB', 'Badkamer'], ['SDJ', 'Speelkamer'], [' et ', ' en '], ['Ruban LED', 'Ledstrip'], ['chevet', 'nachttafel'],
];
const META = {
  fr: { street: "Rue de l'Exemple", house: '14', postcode: '5000', city: 'Namur', country: 'Belgique', client: 'M. Exemple', responsible: 'Atelier Fictif SRL', quality: 'Installateur', vat: 'BE 0000.000.000', responsible_street: 'Rue du Bureau', responsible_house: '2', responsible_postcode: '5000', responsible_city: 'Namur', responsible_country: 'Belgique', number: '2026-018' },
  nl: { street: 'Voorbeeldstraat', house: '14', postcode: '9000', city: 'Gent', country: 'België', client: 'Dhr. Voorbeeld', responsible: 'Atelier Fictief bv', quality: 'Installateur', vat: 'BE 0000.000.000', responsible_street: 'Kantoorstraat', responsible_house: '2', responsible_postcode: '9000', responsible_city: 'Gent', responsible_country: 'België', number: '2026-018' },
};

const demo = JSON.parse(await readFile(resolve(root, 'ui/src/lib/demo/demo.unifil'), 'utf8'));
/** Le fichier photographié. `faults` : trois calibres trop forts, pour montrer la vérification au travail. */
function project(lang, faults) {
  const file = structuredClone(demo), doc = file.document;
  Object.assign(doc.meta, META[lang]);
  if (lang === 'nl') {
    const walk = (o) => { for (const [k, v] of Object.entries(o)) { if (v && typeof v === 'object') walk(v); else if ((k === 'name' || k === 'note') && typeof v === 'string') o[k] = DUTCH.reduce((s, [a, b]) => s.replaceAll(a, b), v).trim(); } };
    walk(doc);
  }
  if (faults) for (const c of doc.circuits.filter((c) => c.breaker_a === 16).slice(0, 3)) c.breaker_a = 32;
  return JSON.stringify(file);
}

const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.webp': 'image/webp', '.woff2': 'font/woff2' };
const server = createServer(async (q, r) => {
  const p = new URL(q.url, 'http://x').pathname, f = extname(p) ? resolve(dist, '.' + p) : resolve(dist, 'index.html');
  try { const b = await readFile(f); r.writeHead(200, { 'content-type': mime[extname(f)] ?? 'application/octet-stream' }).end(b); } catch { r.writeHead(404).end(); }
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const url = `http://127.0.0.1:${server.address().port}/`;
await mkdir(out, { recursive: true });

async function photograph(lang) {
  const browser = await launch({ width: W, height: H }), page = await newPage(browser);
  const waitFor = async (what, name, ms = 60_000) => { for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await page.evaluate(what)) return; throw new Error(`${lang} : ${name} n'est jamais apparu`); };
  const click = async (selector, i = 0) => { if (!await page.evaluate(`(() => { const e = document.querySelectorAll(${JSON.stringify(selector)})[${i}]; e?.click(); return !!e; })()`)) throw new Error(`${lang} : ${selector} est introuvable`); };
  const spots = {};
  /** Une image, et la place de chaque arrêt en pour cent : gauche, haut, largeur, hauteur. */
  const shot = async (name, places) => {
    // Où vit le projet dépend de la cible (navigateur ou fichier) : les images servent aux deux et ne le disent pas.
    await page.evaluate(`(() => { document.activeElement?.blur(); if (document.getElementById('hush')) return; const s = document.createElement('style'); s.id = 'hush'; s.textContent = '.fstate, .toast, button.save { visibility: hidden !important; } * { caret-color: transparent !important; }'; document.head.append(s); })()`);
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
    await sleep(900);
    for (const [stop, selector] of Object.entries(places)) {
      const r = await page.evaluate(`(() => { const all = [...document.querySelectorAll(${JSON.stringify(selector)})].map((e) => e.getBoundingClientRect()).filter((r) => r.width); if (!all.length) return null; const l = Math.min(...all.map((r) => r.left)), t = Math.min(...all.map((r) => r.top)); return [l, t, Math.max(...all.map((r) => r.right)) - l, Math.max(...all.map((r) => r.bottom)) - t]; })()`);
      if (!r) throw new Error(`${lang} : ${selector} est introuvable`);
      // Un formulaire n'a pas de bord : le cadre lui laisse de l'air.
      if (stop === 'project') { r[0] -= 20; r[1] -= 8; r[2] += 40; r[3] += 20; }
      spots[stop] = r.map((v, i) => Math.round((v / (i % 2 ? H : W)) * 1000) / 10);
    }
    const { data } = await page.send('Page.captureScreenshot', { format: 'webp', quality: QUALITY });
    await writeFile(resolve(out, `${name}-${lang}.webp`), Buffer.from(data, 'base64'));
  };
  const open = async (faults) => {
    await page.send('Page.navigate', { url });
    await waitFor('!!document.querySelector(".home") && !document.querySelector(".splash")', "l'accueil");
    await page.evaluate(`(() => { const d = new DataTransfer(); d.items.add(new File([${JSON.stringify(project(lang, faults))}], 'visite.unifil')); window.dispatchEvent(new DragEvent('drop', { dataTransfer: d, bubbles: true, cancelable: true })); })()`);
    await waitFor('document.querySelectorAll("svg.screen rect.hit[data-t=point]").length > 10', 'le schéma');
    await sleep(700);
  };
  const step = (n) => click('.steps button', n);
  try {
    await page.send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: SCALE, mobile: false });
    await page.send('Page.navigate', { url });
    await waitFor('!!document.querySelector(".home")', "l'accueil");
    await page.evaluate(`localStorage.setItem('unifil-language', '${lang}')`);

    await open(true);
    await click('footer.status button[data-checks]');
    await waitFor('document.querySelectorAll("aside.panel .item").length > 1', 'la vérification');
    await shot('check', { check: 'aside.panel' });

    await open(false);
    await shot('schema', { library: 'aside.lib', schema: 'main .work' });
    await click('.viewbar .seg button', 2);
    await waitFor('!!document.querySelector(".viewbar .seg button:nth-of-type(3).on")', 'le tableau');
    // Tout le coffret dans l'image : des rangées larges, comme sur un tableau de cette taille.
    await page.evaluate(`(() => { const s = document.querySelector('[data-width]'); s.value = '24'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(500);
    await page.evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: '1', code: 'Digit1', shiftKey: true, bubbles: true }))`);
    await shot('board', { board: 'main .work' });
    await step(0);
    await waitFor('!!document.querySelector(".form .sec")', "l'étape Projet");
    await shot('project', { project: '.form .sec' });
    await step(2);
    await waitFor('document.querySelectorAll(".modeseg button").length === 3', "l'étape Plan");
    await sleep(800);
    await shot('plan', { plan: '.stage' });
    await click('.modeseg button', 2);
    await waitFor('!!document.querySelector(".house.within canvas") && !document.querySelector(".housewait")', 'la visite en 3D');
    await sleep(2500);
    await shot('visit', { visit: '.houseview' });
    await step(3);
    await waitFor('!!document.querySelector("aside.toc") && document.querySelectorAll(".work svg.page").length > 0', "l'étape Dossier");
    await sleep(1500);
    await shot('dossier', { dossier: '.work' });
  } catch (e) {
    await writeFile(resolve(root, `target/tour-${lang}.png`), Buffer.from((await page.send('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
    throw e;
  } finally { try { await browser.close(); } catch { /* le profil temporaire de Chrome, encore tenu par Windows */ } }
  return spots;
}

try {
  const [fr, nl] = await Promise.all([photograph('fr'), photograph('nl')]);
  await writeFile(resolve(out, 'spots.gen.json'), `${JSON.stringify({ fr, nl }, null, 1).replace(/\[\s+([^\]]+?)\s+\]/g, (_, v) => `[${v.replace(/\s+/g, ' ')}]`)}\n`);
  console.log('Images et places écrites dans ui/src/lib/tour. À relire avant de les garder.');
} finally { server.close(); }
