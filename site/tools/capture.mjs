// Captures d'écran du site vitrine, prises sur la version web locale d'Unifil (pnpm dev:web, http://localhost:5173).
// Le projet d'exemple du cœur reçoit un rez-de-chaussée dessiné par les commandes du cœur, puis chaque écran est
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

// Runs in the page: a second engine on the same browser storage builds the document, then the app is reloaded.
const BUILD = async () => {
  const m = await import('/src/lib/bridge.ts');
  const b = await m.createBridge();
  await b.init('2026-11-12');
  await b.send({ op: 'texts', texts: (await import('/src/lib/i18n.ts')).dictionary() });
  const key = 'example';
  let view = (await b.newProject('2026-11-12', 'exemple', key)).reply.view;
  const errs = [];
  const F = view.document.floors[0].id;
  const ap = async (command) => { const r = await b.send({ op: 'apply', command }); if (!r.ok) errs.push([command.type, JSON.stringify(r.error)]); else view = r.view; return r; };
  const show = async () => { const r = await b.send({ op: 'show', screen: 'plan', floor: F }); view = r.view; return r.view.plans.find((p) => p.floor === F); };
  for (const [field, value] of [['responsible', 'Camille Martin'], ['quality', 'Installateur électricien']]) await ap({ type: 'set_meta', field, value });
  const W = (x1, y1, x2, y2, kind) => ap({ type: 'add_wall', floor: F, x1, y1, x2, y2, kind });
  await W(200, 200, 1300, 200, 'exterior'); await W(1300, 200, 1300, 1000, 'exterior'); await W(1300, 1000, 200, 1000, 'exterior'); await W(200, 1000, 200, 200, 'exterior');
  await W(800, 200, 800, 1000, 'partition'); await W(800, 560, 1300, 560, 'partition'); await W(1060, 560, 1060, 1000, 'partition');
  for (const [name, x, y] of [['Séjour', 500, 580], ['Cuisine', 1000, 430], ['Hall', 900, 780], ['Buanderie', 1180, 760]]) await ap({ type: 'add_room', floor: F, name, x, y });
  let plan = await show();
  const wallAt = (x, y) => { let best = null; for (const w of plan.walls) { const dx = w.x2 - w.x1, dy = w.y2 - w.y1, len = Math.hypot(dx, dy), ux = dx / len, uy = dy / len; const al = Math.max(0, Math.min(len, (x - w.x1) * ux + (y - w.y1) * uy)); const d = Math.hypot(x - w.x1 - ux * al, y - w.y1 - uy * al); if (!best || d < best.d) best = { w, al, d, ux, uy, side: (x - w.x1 - ux * al) * -uy + (y - w.y1 - uy * al) * ux < 0 ? -1 : 1 }; } return best; };
  const O = (kind, x, y) => { const n = wallAt(x, y); return ap({ type: 'add_opening', wall: n.w.id, kind, at: Math.round(n.al) }); };
  await O('door', 870, 1000); await O('window', 200, 520); await O('window', 420, 200); await O('window', 400, 1000); await O('window', 1000, 200);
  await O('door', 800, 640); await O('door', 840, 560); await O('door', 1060, 900); await O('window', 1300, 760);
  plan = await show();
  // Same rule as the Plan screen (`stick`): a wall-mounted symbol goes against the nearest wall, back to it.
  const stick = (x, y, mount) => { const n = mount ? wallAt(x, y) : null; if (!n || n.d > 50) return { x: Math.round(x / 10) * 10, y: Math.round(y / 10) * 10, angle: 0 }; const along = Math.round(n.al / 5) * 5, nx = -n.uy * n.side, ny = n.ux * n.side; const turn = Math.round((Math.atan2(-nx, ny) * 180) / Math.PI) + mount.turn; return { x: Math.round(n.w.x1 + n.ux * along + nx * (n.w.thickness_cm / 2 + mount.offset_cm)), y: Math.round(n.w.y1 + n.uy * along + ny * (n.w.thickness_cm / 2 + mount.offset_cm)), angle: ((turn % 360) + 360) % 360 }; };
  const P = async (label, t, x, y) => { const e = plan.to_place.find((q) => q.label === label && q.what.t === t); if (!e) { errs.push(['noentry', label + t]); return; } const s = stick(x, y, e.mount); await ap({ type: 'place', floor: F, what: e.what, x: s.x, y: s.y, angle: s.angle }); };
  const list = [
    ['', 'board', 1180, 572],
    ['D1', 'point', 500, 400], ['D1', 'control', 790, 740], ['D2', 'point', 330, 740], ['D2', 'point', 580, 740], ['D2', 'control', 790, 840],
    ['F1', 'point', 212, 330], ['F2', 'point', 212, 820], ['F3', 'point', 300, 212], ['F4', 'point', 660, 212], ['F5', 'point', 280, 988], ['F6', 'point', 640, 988], ['F7', 'point', 790, 320], ['F8', 'point', 790, 940],
    ['D3', 'point', 1000, 330], ['D3', 'control', 960, 550],
    ['G1', 'point', 870, 212], ['G2', 'point', 960, 212], ['G3', 'point', 1050, 212], ['G4', 'point', 1288, 430], ['G5', 'point', 1288, 510],
    ['H', 'point', 1150, 270], ['A', 'point', 1235, 270], ['B', 'point', 1150, 360], ['G6', 'point', 1235, 350], ['G7', 'point', 860, 490], ['G8', 'point', 1150, 450],
    ['D4', 'point', 900, 680], ['D4', 'point', 900, 870], ['D4', 'control', 975, 990], ['D5', 'point', 840, 1020], ['D5', 'control', 835, 990],
    ['I', 'point', 1250, 620], ['J', 'point', 1250, 700], ['M1', 'point', 1288, 860], ['M2', 'point', 1288, 940], ['M3', 'point', 1070, 640], ['C', 'point', 1400, 640],
  ];
  for (const [l, t, x, y] of list) await P(l, t, x, y);
  await ap({ type: 'add_furniture', floor: F, kind: 'sofa', x: 460, y: 900 });
  await ap({ type: 'add_furniture', floor: F, kind: 'table', x: 520, y: 400 });
  await ap({ type: 'add_stair', floor: F, x: 1005, y: 730 });
  await ap({ type: 'add_floor', name: 'Étage', after: F, walls_from: F });
  plan = await show();
  // The unifilaire as the core lays it out for print (first sheet), and its symbol drawings: source of the site's line animation.
  const inst = (await b.send({ op: 'show', screen: 'dossier' })).view;
  return { errs, key, remaining: plan.remaining, pages: inst.pages, symbols: inst.symbols, sheets: inst.sheets.length };
};

const W = 1280, H = 800;
const page = await launch({ profile, width: W, height: H });
const box = (js) => page.eval(`(() => { const e = ${js}; if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
const clickAt = async (b) => { const x = b.x + b.width / 2, y = b.y + b.height / 2; await page.mouse('mouseMoved', x, y); await page.mouse('mousePressed', x, y); await page.mouse('mouseReleased', x, y); await page.sleep(450); };
// Un cadre de `w` x `h` autour d'un rectangle, sans sortir de `area` (la partie de la fenêtre où se trouve le dessin) ;
// `ax`, `ay` : où placer le rectangle dans le cadre (0,5 = au milieu). `mark` : le rectangle dans ce cadre, en pour cent.
const around = (r, w, h, area, ax = 0.5, ay = 0.5) => {
  const x = Math.max(area.x, Math.min(area.x + area.width - w, r.x + r.width / 2 - w * ax)), y = Math.max(area.y, Math.min(area.y + area.height - h, r.y + r.height / 2 - h * ay));
  const pct = (v, of) => Math.round((v / of) * 1000) / 10;
  return { clip: { x, y, width: w, height: h }, mark: { x: pct(r.x - x, w), y: pct(r.y - y, h), w: pct(r.width, w), h: pct(r.height, h) } };
};
const reopen = async () => { await page.goto(APP); await page.click("Rue de l'Exemple", '*'); await page.sleep(700); };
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
  await page.eval(`Object.keys(localStorage).filter((k) => k !== 'unifil-web-document').forEach((k) => localStorage.removeItem(k))`);
  await reopen();
  await page.click('Installation');
  await page.click('Ajouter au circuit F');
  await save('installation-add');
  await near('installation-add', leaf('Ajouter au circuit F'), (r) => ({ x: Math.min(W - 440, r.x - 82), y: H - 400, width: 440, height: 400 }));
  await reopen();
  await page.click('Installation');
  await page.click('Replier la bibliothèque');
  await page.click('Tout voir');
  await page.sleep(500);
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
  // La prise F3 du séjour, choisie sur le plan puis sur le schéma : le site entoure la même prise des deux côtés.
  const item = `[...document.querySelectorAll('svg text')].find((e) => e.textContent.trim() === 'F3')?.closest('g.item')?.querySelector('g.sy')`;
  const onPlan = await box(item);
  if (onPlan) {
    // Sans la colonne ni les barres : seulement le plan.
    const stage = await box(`[...document.querySelectorAll('svg text')].find((e) => e.textContent.trim() === 'F3')?.closest('svg')`);
    const v = around(onPlan, 600, 450, stage, 0.3, 0.3);
    marks.plan = v.mark;
    await save('view-plan', v.clip);
  }
  await page.click('Dossier');
  await page.sleep(800);
  await save('dossier');
  // Le bas de la première feuille : les cases du responsable et de l'organisme, avec la mention de l'offre gratuite.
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
  const hit = await box(`[...document.querySelectorAll('svg.screen rect.hit[data-t=point]')].find((e) => e.dataset.id === '26')`);
  if (hit) {
    // Plus de place au-dessus de la prise : on voit la lettre du circuit et son disjoncteur.
    const v = around(hit, 600, 450, { x: 0, y: 0, width: 2300, height: 1300 }, 0.5, 0.74);
    marks.schema = v.mark;
    await save('view-schema', v.clip);
  }
  // La tête du schéma à 100 % : le compteur, le différentiel général et les premiers circuits.
  await near('installation', `[...document.querySelectorAll('svg.screen text')].find((e) => e.textContent.includes('400 V'))`, (r) => ({ x: Math.max(0, r.x - 24), y: Math.max(0, r.y - 76), width: 440, height: 400 }));
  await page.size(W, H, scale);
}

try {
  await page.goto(APP);
  const built = await page.eval(`(${BUILD.toString()})()`);
  if (built.errs.length) throw new Error('le cœur a refusé : ' + JSON.stringify(built.errs));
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
