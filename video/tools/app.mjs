// Aides communes aux tournages (film.mjs, rush.mjs) : sélecteurs de l'interface, ouverture des projets, boucle de prise.
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { launch, sleep } from './browser.mjs';

export const APP = process.env.VIDEO_APP ?? 'http://localhost:5173/';
export const btn = (t) => `[...document.querySelectorAll('button')].find((b) => b.offsetParent && b.textContent.replace(/\\s+/g, ' ').trim().includes(${JSON.stringify(t)}))`;
export const btnEq = (t) => `[...document.querySelectorAll('button')].find((b) => b.offsetParent && b.textContent.replace(/\\s+/g, ' ').trim() === ${JSON.stringify(t)})`;
export const aria = (t) => `document.querySelector('button[aria-label=${JSON.stringify(t)}]')`;
export const labels = (t) => `[...document.querySelectorAll('svg g.item text.label')].filter((e) => e.lastChild?.textContent.trim() === ${JSON.stringify(t)})`;
export const halo = (t, pick = 'max') => `(() => { const l = ${labels(t)}.map((e) => e.closest('g.item').querySelector('rect.halo')); l.sort((a, b) => a.getBoundingClientRect().x - b.getBoundingClientRect().x); return ${pick === 'max' ? 'l.at(-1)' : 'l[0]'}; })()`;
export const label = (t, pick = 'max') => `(() => { const l = ${labels(t)}; l.sort((a, b) => a.getBoundingClientRect().x - b.getBoundingClientRect().x); return ${pick === 'max' ? 'l.at(-1)' : 'l[0]'}; })()`;
export const LOGO = '<svg width="120" height="120" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#fff"/><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" fill="none" stroke="#0f172a" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><circle cx="9.4" cy="10.3" r="2.6" fill="#0f172a"/></svg>';

export async function home(page) {
  await page.goto(APP);
  await page.waitBox(btn('Nouveau projet'), 'accueil', 15000);
  await sleep(800);
  await page.overlay();
}
export async function closePanels(page) {
  await page.eval(`document.querySelector('aside.panel .close')?.click(); ${aria('Fermer')}?.click();`);
  await sleep(350);
}
export async function openExample(page) {
  // Le navigateur garde le projet des plans précédents : l'accueil changerait. On repart d'un stockage vide.
  await page.eval(`(async () => { localStorage.clear(); sessionStorage.clear(); for (const d of await indexedDB.databases()) await new Promise((r) => { const q = indexedDB.deleteDatabase(d.name); q.onsuccess = q.onerror = q.onblocked = r; }); })()`);
  await home(page);
  await page.eval(`${btn("Ouvrir l'exemple")}.click()`);
  await page.waitBox(aria('Plan'), 'exemple ouvert', 15000);
  await sleep(1200);
  await page.overlay();
}
export async function key(page, k, code = k) {
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: k === 'Escape' ? 27 : 0 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: k === 'Escape' ? 27 : 0 });
}
export const libItem = `document.querySelector('.item[data-kind]')`;
export const circuitHit = (n = 0) => `document.querySelectorAll('svg.screen rect.hit[data-t="circuit"]')[${n}]`;


/** Joue chaque plan (`setup` hors caméra, puis la prise) et enregistre les prises dans `takes/<plan>/`. */
export async function run(shots, takes, only = []) {
  const profile = mkdtempSync(join(tmpdir(), 'unifil-film-'));
  const page = await launch({ profile });
  try {
    for (const [name, setup] of Object.entries(shots)) {
      const shoot = await setup(page);
      if (only.length && !only.includes(name)) { await shoot(); continue; }
      await page.startRecording(join(takes, name));
      await sleep(150);
      await shoot();
      const take = await page.stopRecording();
      console.log(name, take.frames.length, 'images', (take.end - take.frames[0].t).toFixed(1), 's');
    }
    if (page.errors.length) console.error('erreurs de la page', page.errors.slice(0, 5));
  } finally {
    await page.close();
    try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); } catch { /* laissé */ }
  }
}
