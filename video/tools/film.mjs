// Tournage du teaser : joue chaque plan du scénario (docs/propositions/2026-12-16-video-teaser.md) dans la version
// web locale et enregistre les images de chaque prise dans video/out/takes/<plan>/.
// Usage : node --experimental-websocket video/tools/film.mjs [plan…]   (pnpm dev:web doit tourner)
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { sleep } from './browser.mjs';
import { aria, btn, btnEq, circuitHit, closePanels, halo, home, key, label, libItem, LOGO, openExample, run } from './app.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const TAKES = join(here, '..', 'out', 'takes');
const only = process.argv.slice(2);

// Chaque plan : `setup` hors caméra, puis `shoot` filmé. Les plans s'enchaînent dans un même navigateur.
const SHOTS = {
  async open(page) {
    await home(page);
    await page.hideCursor();
    await page.eval(`window.__vt.card(${JSON.stringify(`<div class="in"><div class="logo">${LOGO}</div><div class="big" style="margin-top:34px">Unifil</div><div class="sub"><span class="word w1">Schéma unifilaire.</span> <span class="word w2">Plan de position.</span> <span class="word w3">Dossier RGIE.</span></div></div>`)})`);
    await sleep(300);
    return async () => {
      await sleep(400); await page.eval(`window.__vt.reveal('.logo')`);
      await sleep(900); await page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.w1')`);
      await sleep(550); await page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.w2')`);
      await sleep(550); await page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.w3')`);
      await sleep(1500);
    };
  },
  async home(page) {
    await home(page);
    await page.moveTo(900, 600, 10);
    return async () => {
      await page.caption('Le dossier du contrôle, sans y passer vos soirées.');
      await sleep(700);
      await page.moveTo(560, 330, 800);
      await sleep(500);
      await page.click(btn('Nouveau projet'), { ms: 450 });
      await sleep(500);
      await page.caption(null);
      await page.click(aria('Installation'), { ms: 700 });
      await sleep(600);
    };
  },
  async board(page) {
    // Suite du plan précédent : même projet, étape Installation, « Le tableau est prêt ».
    return async () => {
      await page.caption('Le tableau est déjà prêt.', 'Différentiels en place, terre reliée.');
      await page.moveTo(1150, 650, 800);
      await sleep(1600);
      await page.click(`document.querySelector('.emptyactions button.primary')`, { ms: 700 });
      await sleep(1000);
      await page.caption(null);
      await closePanels(page);
      await sleep(400);
    };
  },
  async drag(page) {
    return async () => {
      await page.caption('Glissez. Déposez. C’est câblé.');
      for (let i = 0; i < 3; i++) {
        const lib = await page.waitBox(libItem, 'bibliothèque');
        const c = await page.waitBox(circuitHit(), 'circuit A');
        await page.drag(lib.cx, lib.cy, c.cx + 10, c.cy + 20, { ms: i === 0 ? 1100 : 750 });
        await sleep(i === 0 ? 700 : 350);
        // Fiche refermée avant le geste suivant : laissée ouverte, la page s'est figée 100 s (16 décembre 2026).
        await closePanels(page);
        if (i === 0) await page.caption('Le schéma se range et se numérote tout seul.');
      }
      await sleep(700);
      await closePanels(page);
    };
  },
  async rgie(page) {
    // Hors caméra : cinq prises de plus, le circuit A en a alors huit.
    for (let i = 0; i < 5; i++) {
      const lib = await page.waitBox(libItem);
      const c = await page.waitBox(circuitHit());
      await page.drag(lib.cx, lib.cy, c.cx, c.cy, { ms: 60 });
      await closePanels(page);
    }
    await page.eval(`document.querySelector('button[aria-label="Voir tout le schéma (Maj + 1)"]')?.click()`);
    await sleep(800);
    return async () => {
      await page.caption('Le RGIE relu pendant que vous dessinez.');
      const lib = await page.waitBox(libItem);
      const c = await page.waitBox(circuitHit());
      await page.drag(lib.cx, lib.cy, c.cx, c.cy, { ms: 900 });
      await sleep(400);
      await closePanels(page);
      await page.mark('sfx', { sound: 'alert' });
      await sleep(700);
      await page.click(`document.querySelector('footer.status .checks')`, { ms: 800 });
      await sleep(700);
      await page.caption('Le RGIE relu pendant que vous dessinez.', 'Chaque remarque cite son article.');
      const ref = await page.waitBox(`document.querySelector('.drawer .finding-go')`, 'remarque');
      await page.moveTo(ref.x + 200, ref.y + ref.h - 18, 900);
      await sleep(2600);
    };
  },
  async list(page) {
    await openExample(page);
    await page.eval(`document.querySelectorAll('.viewbar .seg button')[1].click()`);
    await sleep(900);
    await page.moveTo(700, 500, 10);
    return async () => {
      await page.caption('La liste des circuits ? Déjà faite.');
      await sleep(500);
      await page.moveTo(800, 520, 500);
      await page.wheel(40, 30, { gap: 40 });
      await sleep(1200);
    };
  },
  async din(page) {
    return async () => {
      await page.click(`document.querySelectorAll('.viewbar .seg button')[2]`, { ms: 600 });
      await page.caption('La vue tableau, module par module.');
      await sleep(700);
      await page.moveTo(520, 300, 1400);
      await sleep(1800);
    };
  },
  async layers(page) {
    await page.eval(`${aria('Plan')}.click()`);
    await sleep(1800);
    await page.overlay();
    return async () => {
      await page.caption('Le plan de position. Couche par couche.');
      await sleep(700);
      for (const f of ['Éclairage', 'Prises', 'Appareils', 'Tout']) {
        await page.click(btnEq(f), { ms: 450, sound: 'tick' });
        await sleep(f === 'Tout' ? 500 : 750);
      }
      await page.click(btn('Calque'), { ms: 600, sound: 'tick' });
      await page.caption('Niveau par niveau, l’étage en filigrane.');
      await sleep(1800);
      await page.click(btn('Calque'), { ms: 400, sound: 'tick' });
      await sleep(300);
    };
  },
  async place(page) {
    return async () => {
      await page.caption('Déplacez un point : son repère suit.');
      await page.moveTo(1000, 480, 700);
      await page.wheel(-40, 3, { zoom: true, gap: 120 });
      await sleep(700);
      const s = await page.waitBox(halo('Q2'), 'lampe Q2');
      await page.drag(s.cx, s.cy, s.cx + 70, s.cy + 75, { ms: 1100 });
      await sleep(600);
      await key(page, 'Escape');
      await sleep(400);
      await page.caption('Chaque repère se place à la main, autour de l’objet.');
      const l = await page.waitBox(label('D1'), 'repère D1');
      await page.drag(l.cx, l.cy, l.cx + 34, l.cy - 44, { ms: 900 });
      await sleep(500);
      await key(page, 'Escape');
      await sleep(1200);
    };
  },
  async dossier(page) {
    await page.eval(`${aria('Dossier')}.click()`);
    await sleep(2500);
    await page.overlay();
    return async () => {
      await page.caption('Votre dossier, réglé au détail.', 'Papier, tableau DIN, éclairage à part, étiquettes.');
      await sleep(600);
      await page.click(`[...document.querySelectorAll('label')].find((l) => l.textContent.includes('Vue tableau DIN'))`, { ms: 800, sound: 'tick' });
      await sleep(900);
      await page.click(`[...document.querySelectorAll('label')].find((l) => l.textContent.includes('Éclairage à part'))`, { ms: 700, sound: 'tick' });
      await sleep(900);
      // Les feuilles ajoutées par les deux cases : on les fait venir à l'écran.
      const sheet = (text) => `[...document.querySelectorAll('.pages .page')].find((p) => p.textContent.includes(${JSON.stringify(text)}))`;
      await page.moveTo(950, 560, 700);
      await page.eval(`${sheet('Tableau DIN')}?.scrollIntoView({ behavior: 'smooth', block: 'start' })`);
      await sleep(1800);
      await page.eval(`${sheet('Prises et appareils')}?.scrollIntoView({ behavior: 'smooth', block: 'start' })`);
      await sleep(1800);
    };
  },
  async pdf(page) {
    // Le PDF est vraiment produit par l'application (téléchargé par le navigateur), puis sa première page est montrée.
    const downloads = join(here, '..', 'out', 'downloads');
    rmSync(downloads, { recursive: true, force: true });
    mkdirSync(downloads, { recursive: true });
    await page.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads });
    return async () => {
      await page.caption('Prêt pour le contrôle.', 'Le PDF, tel qu’il sort d’Unifil.');
      await page.click(btn('Enregistrer le PDF'), { ms: 900 });
      let pdf = null;
      for (let i = 0; i < 80 && !pdf; i++) { await sleep(100); pdf = readdirSync(downloads).find((f) => f.endsWith('.pdf')); }
      if (!pdf) throw new Error('le PDF n’a pas été enregistré');
      const png = join(downloads, 'page1.png');
      execFileSync('sips', ['-s', 'format', 'png', '-Z', '2400', join(downloads, pdf), '--out', png], { stdio: 'ignore' });
      const data = readFileSync(png).toString('base64');
      await page.hideCursor();
      await page.mark('sfx', { sound: 'success' });
      await page.eval(`(() => {
        const d = document.createElement('div');
        d.style.cssText = 'position:fixed;inset:0;z-index:2147483640;background:rgba(15,23,42,0);display:grid;place-items:center;transition:background .5s ease;pointer-events:none';
        const im = new Image(); im.src = 'data:image/png;base64,${data}';
        im.style.cssText = 'width:80vw;box-shadow:0 30px 80px rgba(0,0,0,.45);border-radius:4px;background:#fff;opacity:0;transform:translateY(40px) scale(.94);transform-origin:76% 90%;transition:opacity .5s ease, transform .7s cubic-bezier(.2,.8,.2,1)';
        d.appendChild(im); document.body.appendChild(d); window.__vtPdf = im;
        requestAnimationFrame(() => requestAnimationFrame(() => { d.style.background = 'rgba(15,23,42,.72)'; im.style.opacity = 1; im.style.transform = 'none'; }));
      })()`);
      await sleep(1600);
      await page.eval(`(() => { const im = window.__vtPdf; im.style.transition = 'transform 2.6s cubic-bezier(.4,0,.2,1)'; im.style.transform = 'scale(1.75)'; })()`);
      await sleep(3000);
    };
  },
  async end(page) {
    await page.hideCursor();
    await page.caption(null);
    await page.eval(`window.__vt.card(${JSON.stringify(`<div class="in"><div class="logo on">${LOGO}</div><div class="big" style="margin-top:30px"><span class="word e1">Gratuit.</span> <span class="word e2">Sans compte.</span></div><div class="sub" style="margin-top:26px"><span class="word e3">Windows · macOS · Linux · Web</span></div><div class="sub accent" style="margin-top:40px;font-weight:700;font-size:40px"><span class="word e4">Unifil</span></div></div>`)})`);
    return async () => {
      await sleep(700); await page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.e1')`);
      await sleep(600); await page.mark('sfx', { sound: 'tick' }); await page.eval(`window.__vt.reveal('.e2')`);
      await sleep(700); await page.eval(`window.__vt.reveal('.e3')`);
      await sleep(800); await page.mark('sfx', { sound: 'final' }); await page.eval(`window.__vt.reveal('.e4')`);
      await sleep(2600);
    };
  },
};

await run(SHOTS, TAKES, only);
