// Teaser rapide (environ 35 s, 128 BPM) : les vieux logiciels barrés, puis Unifil en accéléré, mots en impact sur le temps.
// Aucun concurrent n'est nommé (publicité comparative : docs/adr/0020-site-vitrine.md applique la même règle au site).
// Usage : node --experimental-websocket video/tools/rush.mjs [plan…]   (pnpm dev:web doit tourner)
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { sleep } from './browser.mjs';
import { aria, btn, btnEq, circuitHit, closePanels, halo, home, key, libItem, LOGO, openExample, run } from './app.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const TAKES = join(here, '..', 'out', 'rush-takes');
export const BPM = 128;
export const B = 60 / BPM;

/** Horloge en temps de la musique : `beat0` marque le début utile de la prise, `at(n)` attend le temps n. */
function clock(page) {
  page.mark('beat0');
  const t0 = Date.now();
  return (n) => sleep(Math.max(0, t0 + n * B * 1000 - Date.now()));
}
// Dépôt rapide : un geste franc, sans les pauses du teaser posé (environ 0,8 s).
const drop = async (page, ms = 260) => {
  const lib = await page.waitBox(libItem, 'bibliothèque');
  const c = await page.waitBox(circuitHit(), 'circuit A');
  await page.moveTo(lib.cx, lib.cy, Math.min(ms, 200));
  await page.down();
  await page.moveTo(lib.cx + 8, lib.cy + 4, 40);
  await page.moveTo(c.cx + 10, c.cy + 20, ms);
  await sleep(60);
  page.mark('sfx', { sound: 'drop' });
  await page.up();
  await sleep(120);
  await page.eval(`document.querySelector('aside.panel .close')?.click(); ${aria('Fermer')}?.click();`);
  await sleep(120);
};

const SHOTS = {
  async pain(page) {
    await home(page);
    await page.hideCursor();
    await page.eval(`window.__vt.card(${JSON.stringify('<div class="in"><div class="pain"><div class="l1">Licence à renouveler.</div><div class="l2">Activation en ligne.</div><div class="l3">Un seul PC.</div><div class="l4">Des heures de clics.</div></div></div>')})`);
    await sleep(400);
    return async () => {
      const at = clock(page);
      for (let i = 1; i <= 4; i++) { await at((i - 1) * 2); page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.l${i}')`); }
      await at(8);
      for (let i = 1; i <= 4; i++) { page.mark('sfx', { sound: 'scratch' }); await page.eval(`window.__vt.cross('.l${i}')`); await sleep(110); }
      await at(10);
      await page.eval(`window.__vt.card(${JSON.stringify('<div class="in"><div class="slam">Assez.</div></div>')})`);
      page.mark('sfx', { sound: 'hit' });
      await at(12.2);
    };
  },
  async slam(page) {
    return async () => {
      const at = clock(page);
      await page.flash();
      await page.eval(`window.__vt.card(${JSON.stringify(`<div class="in"><div class="logo on">${LOGO}</div><div class="slam yellow" style="margin-top:26px">Unifil</div></div>`)})`);
      await at(4.2);
    };
  },
  async drag(page) {
    // Hors caméra : nouveau projet, un circuit, la fiche refermée.
    await page.eval(`window.__vt.card(null)`);
    await page.eval(`${btn('Nouveau projet')}.click()`);
    await sleep(1200);
    await page.eval(`${aria('Installation')}.click()`);
    await sleep(900);
    await page.eval(`document.querySelector('.emptyactions button.primary')?.click()`);
    await sleep(700);
    await closePanels(page);
    await page.overlay();
    await page.moveTo(200, 200, 10);
    return async () => {
      const at = clock(page);
      const words = [['Glisse.', ''], ['Dépose.', ''], ['Câblé.', 'blue']];
      for (let i = 0; i < 3; i++) {
        await drop(page, 240);
        await at(i * 2 + 1.5);
        await page.addPunch(...words[i]);
      }
      await at(8.3);
      await page.punch(null);
    };
  },
  async rgie(page) {
    for (let i = 0; i < 5; i++) await drop(page, 50);
    await page.eval(`document.querySelector('button[aria-label="Voir tout le schéma (Maj + 1)"]')?.click()`);
    await sleep(700);
    return async () => {
      const at = clock(page);
      await drop(page, 240);
      page.mark('sfx', { sound: 'alert' });
      await page.click(`document.querySelector('footer.status .checks')`, { ms: 260, sound: null });
      await at(2.5);
      await page.punch([['RGIE', 'blue'], ['vérifié en direct.', '']]);
      await at(6.3);
      await page.punch(null);
    };
  },
  async list(page) {
    await openExample(page);
    await page.eval(`document.querySelectorAll('.viewbar .seg button')[1].click()`);
    await sleep(800);
    await page.moveTo(900, 500, 10);
    return async () => {
      const at = clock(page);
      await page.punch([['Liste des circuits', 'dark'], ['automatique.', '']]);
      await page.wheel(90, 20, { gap: 40 });
      await at(4.3);
      await page.punch(null);
    };
  },
  async din(page) {
    await page.eval(`document.querySelectorAll('.viewbar .seg button')[2].click()`);
    await sleep(900);
    await page.moveTo(1100, 400, 10);
    return async () => {
      const at = clock(page);
      await page.punch([['Tableau DIN', 'dark'], ['automatique.', '']]);
      await page.moveTo(520, 300, 1200);
      await at(4.3);
      await page.punch(null);
    };
  },
  async layers(page) {
    await page.eval(`${aria('Plan')}.click()`);
    await sleep(1800);
    await page.overlay();
    await page.moveTo(1100, 400, 10);
    return async () => {
      const at = clock(page);
      const fam = [['Éclairage', 'Éclairage.'], ['Prises', 'Prises.'], ['Appareils', 'Appareils.']];
      for (let i = 0; i < 3; i++) {
        await at(i * 2);
        await page.click(btnEq(fam[i][0]), { ms: 220, sound: null });
        await page.punch([['Couche par couche', 'dark'], [fam[i][1], '']], { sound: 'hit' });
      }
      await at(6.3);
      await page.eval(`${btnEq('Tout')}.click()`);
      await page.punch(null);
    };
  },
  async place(page) {
    await page.moveTo(1000, 480, 10);
    await page.wheel(-40, 3, { zoom: true, gap: 120 });
    await sleep(700);
    return async () => {
      const at = clock(page);
      const s = await page.waitBox(halo('Q2'), 'lampe Q2');
      await page.drag(s.cx, s.cy, s.cx + 70, s.cy + 75, { ms: 500 });
      await page.punch([['Tout bouge', ''], ['d’un geste.', 'blue']]);
      await key(page, 'Escape');
      await at(6.3);
      await page.punch(null);
    };
  },
  async dossier(page) {
    await page.eval(`${aria('Dossier')}.click()`);
    await sleep(2500);
    await page.overlay();
    await page.moveTo(900, 300, 10);
    return async () => {
      const at = clock(page);
      const box = (t) => `[...document.querySelectorAll('label')].find((l) => l.textContent.includes(${JSON.stringify(t)}))`;
      await page.click(box('Vue tableau DIN'), { ms: 250, sound: 'tick' });
      await page.click(box('Éclairage à part'), { ms: 250, sound: 'tick' });
      await page.punch([['Votre dossier.', 'dark'], ['Vos réglages.', '']]);
      const sheet = (text) => `[...document.querySelectorAll('.pages .page')].find((p) => p.textContent.includes(${JSON.stringify(text)}))`;
      await page.eval(`${sheet('Tableau DIN')}?.scrollIntoView({ behavior: 'smooth', block: 'start' })`);
      await at(3);
      await page.eval(`${sheet('Prises et appareils')}?.scrollIntoView({ behavior: 'smooth', block: 'start' })`);
      await at(6.3);
      await page.punch(null);
    };
  },
  async pdf(page) {
    const downloads = join(here, '..', 'out', 'downloads');
    rmSync(downloads, { recursive: true, force: true });
    mkdirSync(downloads, { recursive: true });
    await page.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads });
    return async () => {
      await page.click(btn('Enregistrer le PDF'), { ms: 350 });
      let pdf = null;
      for (let i = 0; i < 80 && !pdf; i++) { await sleep(100); pdf = readdirSync(downloads).find((f) => f.endsWith('.pdf')); }
      if (!pdf) throw new Error('le PDF n’a pas été enregistré');
      const png = join(downloads, 'page1.png');
      execFileSync('sips', ['-s', 'format', 'png', '-Z', '2400', join(downloads, pdf), '--out', png], { stdio: 'ignore' });
      const data = readFileSync(png).toString('base64');
      await page.hideCursor();
      const at = clock(page);
      await page.eval(`(() => {
        const d = document.createElement('div');
        d.style.cssText = 'position:fixed;inset:0;z-index:2147483640;background:rgba(15,23,42,.8);display:grid;place-items:center;pointer-events:none';
        const im = new Image(); im.src = 'data:image/png;base64,${data}';
        im.style.cssText = 'width:80vw;box-shadow:0 30px 80px rgba(0,0,0,.5);border-radius:4px;background:#fff;animation:vt-slam .3s cubic-bezier(.2,1.4,.4,1) both;transform-origin:50% 50%';
        d.appendChild(im); document.body.appendChild(d); window.__vtPdf = im;
        setTimeout(() => { im.style.animation = 'none'; im.style.transition = 'transform 2.6s cubic-bezier(.4,0,.2,1)'; im.style.transformOrigin = '76% 90%'; im.style.transform = 'scale(1.6)'; }, 450);
      })()`);
      page.mark('sfx', { sound: 'impact' });
      await at(1);
      await page.punch([['Prêt pour', 'dark'], ['le contrôle.', '']]);
      await at(6.3);
    };
  },
  async end(page) {
    await page.punch(null);
    await page.hideCursor();
    await page.eval(`window.__vt.card(${JSON.stringify('<div class="in"><div class="slam s1" style="font-size:150px"></div></div>')})`);
    return async () => {
      const at = clock(page);
      const big = (t, color = '') => page.eval(`window.__vt.card(${JSON.stringify(`<div class="in"><div class="slam ${color}" style="font-size:150px">${t}</div></div>`)})`);
      await big('Gratuit.'); page.mark('sfx', { sound: 'hit' });
      await at(2); await big('Sans compte.'); page.mark('sfx', { sound: 'hit' });
      await at(4); await big('Sans abonnement.'); page.mark('sfx', { sound: 'hit' });
      await at(6);
      await page.flash();
      await page.eval(`window.__vt.card(${JSON.stringify(`<div class="in"><div class="logo on">${LOGO}</div><div class="slam" style="font-size:110px;margin-top:26px">Passez à <span class="yellow">Unifil</span>.</div><div class="sub" style="font-size:34px;margin-top:28px">Windows · macOS · Linux · Web</div></div>`)})`);
      await at(12.5);
    };
  },
};

if (import.meta.url === `file://${process.argv[1]}`) await run(SHOTS, TAKES, process.argv.slice(2));
