// Drives the web target (ui/dist, the core in WebAssembly) in a headless Chrome over the DevTools protocol and times
// what docs/03-architecture.md budgets: page start until the home screen is usable, opening the reference project,
// a click until the next paint, frame rate while panning, zooming and dragging, main-thread activity at rest.
//
//   pnpm build:web
//   node --experimental-websocket perf/web/bench-ui.mjs [--cpu 1,4] [--runs 10] [--out result.json]
//
// This measures Chromium (Blink, V8), not the desktop application (WKWebView, WebView2, WebKitGTK).
// `--cpu 4` slows the renderer's main thread four times (Emulation.setCPUThrottlingRate): an emulation of a slower
// processor, not a measurement on the reference machine.

import { createServer } from 'node:http';
import { readFileSync, existsSync, writeFileSync, statSync } from 'node:fs';
import { dirname, join, extname, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch, newPage } from './cdp.mjs';
import { stats } from './stats.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const dist = join(root, 'ui', 'dist');
const fixture = join(here, '..', 'fixtures', 'reference.unifil');

const arg = (name, fallback) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : fallback; };
const RATES = arg('--cpu', '1,4').split(',').map(Number);
const RUNS = Number(arg('--runs', '10'));
const CLICKS = Number(arg('--clicks', '20'));
const GESTURE_MS = Number(arg('--gesture-ms', '3000'));
const OUT = arg('--out', null);

// --- static server for ui/dist, on the loopback only
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.woff2': 'font/woff2', '.svg': 'image/svg+xml', '.ico': 'image/x-icon', '.png': 'image/png', '.json': 'application/json' };
if (!existsSync(join(dist, 'index.html'))) throw new Error('ui/dist absent : lancer pnpm build:web');
const server = createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '');
  let file = join(dist, path);
  if (!file.startsWith(dist) || !existsSync(file) || statSync(file).isDirectory()) file = join(dist, 'index.html');
  res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
  res.end(readFileSync(file));
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const URL_ = `http://127.0.0.1:${server.address().port}/`;

// --- instrumentation added to the page before its own scripts (the application's code is not changed)
const PROBE = `(() => {
  const P = window.__perf = { downs: [], events: [], loaf: [] };
  addEventListener('pointerdown', (e) => P.downs.push(e.timeStamp), { capture: true });
  // The file input of "Ouvrir…" is created on the fly: note when a file is chosen.
  const click = HTMLInputElement.prototype.click;
  HTMLInputElement.prototype.click = function () {
    if (this.type === 'file') this.addEventListener('change', () => { P.fileChosen = performance.now(); }, { capture: true });
    return click.call(this);
  };
  try { new PerformanceObserver((l) => { for (const e of l.getEntries()) P.events.push({ name: e.name, start: e.startTime, duration: e.duration }); }).observe({ type: 'event', durationThreshold: 16, buffered: true }); } catch {}
  try { new PerformanceObserver((l) => { for (const e of l.getEntries()) P.loaf.push({ start: e.startTime, duration: e.duration, blocking: e.blockingDuration }); }).observe({ type: 'long-animation-frame', buffered: true }); } catch {}
  /** After the next frame is produced: rAF, then a task (the frame has been committed by then). */
  P.afterPaint = () => new Promise((ok) => requestAnimationFrame(() => { const c = new MessageChannel(); c.port1.onmessage = () => ok(performance.now()); c.port2.postMessage(0); }));
  /** Resolves once pred() holds (checked at every DOM change), after the next paint, with the time. */
  P.until = (pred, timeout = 60000) => new Promise((ok, ko) => {
    if (pred()) return P.afterPaint().then(ok);
    const mo = new MutationObserver(() => { if (pred()) { mo.disconnect(); clearTimeout(t); P.afterPaint().then(ok); } });
    mo.observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
    const t = setTimeout(() => { mo.disconnect(); ko(new Error('délai dépassé')); }, timeout);
  });
  P.button = (text) => [...document.querySelectorAll('button')].find((b) => b.textContent.trim().startsWith(text));
  P.center = (el) => { const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; };
  /** Frame timestamps between start() and stop(). */
  P.frames = { on: false, t: [] };
  // DOM changes are counted too, to check that the gesture really moves the drawing.
  P.startFrames = () => {
    const run = (P.frames = { on: true, t: [], changes: 0 });
    run.mo = new MutationObserver((l) => { run.changes += l.length; });
    run.mo.observe(document.body, { subtree: true, attributes: true, childList: true });
    const f = (now) => { if (!run.on) return; run.t.push(now); requestAnimationFrame(f); };
    requestAnimationFrame(f);
  };
  P.stopFrames = () => { P.frames.on = false; P.frames.mo.disconnect(); return P.frames.t; };
})();`;

const results = { chrome: null, url: URL_, runs: RUNS, rates: {} };

async function page(browser, rate) {
  const p = await newPage(browser);
  await p.send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await p.send('Emulation.setCPUThrottlingRate', { rate });
  await p.send('Page.addScriptToEvaluateOnNewDocument', { source: PROBE });
  await p.send('Performance.enable');
  return p;
}

async function mouse(p, type, x, y, extra = {}) {
  await p.send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' && !extra.buttons ? 'none' : 'left', clickCount: type === 'mouseMoved' ? 0 : 1, ...extra });
}
async function click(p, x, y) {
  await mouse(p, 'mousePressed', x, y);
  await mouse(p, 'mouseReleased', x, y);
}
async function clickButton(p, text) {
  const c = await p.evaluate(`(() => { const b = __perf.button(${JSON.stringify(text)}); return b && __perf.center(b); })()`);
  if (!c) throw new Error(`bouton « ${text} » introuvable`);
  await click(p, c.x, c.y);
}

/** Navigation start until the home screen shows its buttons and has painted. */
async function startup(p) {
  const loaded = p.once('Page.loadEventFired');
  await p.send('Page.navigate', { url: URL_ });
  await loaded;
  const usable = await p.evaluate(`__perf.until(() => !!__perf.button('Ouvrir'))`);
  const nav = await p.evaluate(`(() => { const n = performance.getEntriesByType('navigation')[0]; const fcp = performance.getEntriesByName('first-contentful-paint')[0]; return { dcl: n.domContentLoadedEventEnd, load: n.loadEventEnd, fcp: fcp ? fcp.startTime : null }; })()`);
  return { usable, ...nav };
}

/** "Ouvrir…", the reference file chosen, until the diagram shows its 400 points. */
async function open(p) {
  await p.send('Page.setInterceptFileChooserDialog', { enabled: true });
  const chooser = p.once('Page.fileChooserOpened');
  const done = p.evaluate(`__perf.until(() => document.querySelectorAll('svg.screen g.sy').length >= 400 && !!document.querySelector('nav.steps'))`);
  await clickButton(p, 'Ouvrir');
  const { backendNodeId } = await chooser;
  await p.send('DOM.setFileInputFiles', { files: [fixture], backendNodeId });
  const end = await done;
  const chosen = await p.evaluate('__perf.fileChosen');
  const symbols = await p.evaluate(`document.querySelectorAll('svg.screen g.sy').length`);
  await p.send('Page.setInterceptFileChooserDialog', { enabled: false });
  return { ms: end - chosen, symbols };
}

/** A choice that sends a command: the laying of the selected circuit, alternating; choice until next paint. */
async function clicks(p) {
  // Select the first circuit of the diagram; its panel shows the laying list, with the laying's icon beside it.
  const hit = await p.evaluate(`(() => { const h = document.querySelector('svg.screen rect.hit[data-t="circuit"]'); return h && __perf.center(h); })()`);
  if (!hit) throw new Error('aucun circuit à l’écran');
  const LAYING = `document.querySelector('aside.panel .withicon select')`;
  const select = [];
  for (let i = 0; i < 3; i++) {
    const done = p.evaluate(`__perf.until(() => !!${LAYING}).then((t) => t - __perf.downs.at(-1))`);
    await click(p, hit.x, hit.y);
    select.push(await done);
  }
  // The laying is a native <select>: its list cannot be driven with the mouse over the DevTools protocol. The value is
  // set and `change` sent, as when an option is picked; timed from that event until the paint where the icon beside
  // the list, drawn from the document the core sent back, shows the new laying.
  const out = [];
  for (let i = 0; i < CLICKS; i++) {
    const value = i % 2 === 0 ? 'surface' : 'embedded';
    out.push(await p.evaluate(`(() => {
      const s = ${LAYING};
      if (!s) throw new Error('liste « Pose du câble » introuvable');
      const icon = () => document.querySelector('aside.panel .withicon svg')?.innerHTML;
      const before = icon();
      s.value = ${JSON.stringify(value)};
      const t0 = performance.now();
      s.dispatchEvent(new Event('change', { bubbles: true }));
      return __perf.until(() => { const now = icon(); return now !== undefined && now !== before; }).then((t) => t - t0);
    })()`));
    await sleep(100);
  }
  return { select, command: out };
}

/** Frames produced while a gesture runs: one input event every 16 ms for GESTURE_MS. */
async function gesture(p, name, step) {
  await p.evaluate('__perf.loaf.length = 0, __perf.startFrames()');
  const t0 = performance.now();
  let i = 0;
  while (performance.now() - t0 < GESTURE_MS) {
    const s = performance.now();
    await step(i++);
    const wait = 16 - (performance.now() - s);
    if (wait > 0) await sleep(wait);
  }
  const t = await p.evaluate('__perf.stopFrames()');
  const loaf = await p.evaluate('__perf.loaf.slice()');
  const changes = await p.evaluate('__perf.frames.changes');
  const gaps = t.slice(1).map((x, k) => x - t[k]);
  const span = t.at(-1) - t[0];
  return {
    name,
    events: i,
    frames: t.length,
    fps: ((t.length - 1) / span) * 1000,
    gap: stats(gaps),
    over33: gaps.filter((g) => g > 1000 / 30).length,
    over20: gaps.filter((g) => g > 20).length,
    worstFps: 1000 / Math.max(...gaps),
    longFrames: loaf.length,
    domChanges: changes,
  };
}

async function idle(p, seconds = 10) {
  const metric = async () => Object.fromEntries((await p.send('Performance.getMetrics')).metrics.map((m) => [m.name, m.value]));
  const a = await metric();
  await sleep(seconds * 1000);
  const b = await metric();
  const d = (k) => b[k] - a[k];
  return { seconds, taskSeconds: d('TaskDuration'), scriptSeconds: d('ScriptDuration'), layouts: d('LayoutCount'), styles: d('RecalcStyleCount'), heapMB: b.JSHeapUsedSize / 1048576 };
}

const browser = await launch();
results.chrome = browser.version;
console.log(`${browser.version} (headless), ${URL_}, fixture ${fixture}`);
try {
  for (const rate of RATES) {
    const r = (results.rates[rate] = { startup: [], open: [], clicks: null, gestures: [], idle: null });
    console.log(`\n=== processeur ralenti x${rate} (émulation Chrome) ===`);
    for (let i = 0; i < RUNS; i++) {
      const p = await page(browser, rate);
      r.startup.push(await startup(p));
      r.open.push(await open(p));
      if (i === RUNS - 1) {
        // The last run goes on: clicks, gestures, rest.
        r.clicks = await clicks(p);
        await p.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
        await p.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
        await sleep(300);
        const area = await p.evaluate(`(() => { const s = document.querySelector('section.canvas').getBoundingClientRect(); for (let y = s.top + 20; y < s.bottom; y += 10) for (let x = s.left + 20; x < s.right - 20; x += 10) { const el = document.elementFromPoint(x, y); if (el && el.closest('section.canvas') && !el.closest('[data-t], .empty, .toast, .remind, button')) return { x, y, w: s.width, h: s.height, left: s.left, top: s.top }; } return null; })()`);
        const mid = { x: area.left + area.w / 2, y: area.top + area.h / 2 };
        r.gestures.push(await gesture(p, 'Installation · déplacer la vue (glisser sur le fond)', async (i) => {
          if (i === 0) await mouse(p, 'mousePressed', area.x, area.y);
          const a = (i / 60) * Math.PI * 2;
          await mouse(p, 'mouseMoved', area.x + 150 * Math.sin(a), area.y + 100 * (1 - Math.cos(a)), { buttons: 1 });
        }));
        await mouse(p, 'mouseReleased', area.x, area.y);
        r.gestures.push(await gesture(p, 'Installation · zoom (Ctrl + molette)', async (i) => {
          const dir = Math.floor(i / 45) % 2 === 0 ? -1 : 1;
          await p.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: mid.x, y: mid.y, deltaX: 0, deltaY: dir * 40, modifiers: 2 });
        }));
        r.gestures.push(await gesture(p, 'Installation · défiler (molette)', async (i) => {
          const dir = Math.floor(i / 30) % 2 === 0 ? 1 : -1;
          await p.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: mid.x, y: mid.y, deltaX: dir * 20, deltaY: dir * 20 });
        }));
        const point = await p.evaluate(`(() => { const hs = [...document.querySelectorAll('svg.screen rect.hit[data-t="point"]')]; for (const h of hs) { const c = __perf.center(h); if (c.x > 0 && c.y > 0 && c.x < innerWidth && c.y < innerHeight && document.elementFromPoint(c.x, c.y) === h) return c; } return null; })()`);
        if (!point) console.log('installation : aucun point visible pour le glisser');
        if (point) {
          r.gestures.push(await gesture(p, 'Installation · glisser un point', async (i) => {
            if (i === 0) await mouse(p, 'mousePressed', point.x, point.y);
            const a = (i / 60) * Math.PI * 2;
            await mouse(p, 'mouseMoved', point.x + 120 * Math.sin(a), point.y + 80 * (1 - Math.cos(a)), { buttons: 1 });
          }));
          await p.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
          await mouse(p, 'mouseReleased', point.x, point.y);
          await sleep(500);
        }
        // Plan step: level 1 of the reference project (Cave, the densest floor with 194 symbols).
        const planTab = await p.evaluate(`(() => { const b = [...document.querySelectorAll('nav.steps button')].find((x) => x.textContent.trim() === 'Plan'); return b && __perf.center(b); })()`);
        if (!planTab) throw new Error('bouton « Plan » introuvable dans nav.steps');
        await click(p, planTab.x, planTab.y);
        await p.evaluate(`__perf.until(() => document.querySelectorAll('.stage g.item').length > 100)`);
        await sleep(200);
        const items = await p.evaluate(`document.querySelectorAll('.stage g.item').length`);
        const stage = await p.evaluate(`(() => { const r = document.querySelector('.stage').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
        const item = await p.evaluate(`(() => { for (const g of document.querySelectorAll('.stage g.item')) { const c = __perf.center(g); const top = document.elementFromPoint(c.x, c.y); if (c.x > 100 && c.y > 100 && c.x < innerWidth - 100 && c.y < innerHeight - 100 && top && g.contains(top)) return c; } return null; })()`);
        if (!item) console.log('plan : aucun symbole trouvé pour le glisser', await p.evaluate(`JSON.stringify([...document.querySelectorAll('.stage g.item')].slice(0, 3).map((g) => __perf.center(g)))`), await p.evaluate('innerWidth + "x" + innerHeight'));
        if (item) {
          r.gestures.push(await gesture(p, `Plan (${items} symboles) · glisser un symbole`, async (i) => {
            if (i === 0) await mouse(p, 'mousePressed', item.x, item.y);
            const a = (i / 60) * Math.PI * 2;
            await mouse(p, 'mouseMoved', item.x + 120 * Math.sin(a), item.y + 80 * (1 - Math.cos(a)), { buttons: 1 });
          }));
          // Released where it was taken: the command at release is timed like a click.
          const done = p.evaluate(`__perf.afterPaint()`);
          const t = performance.now();
          await mouse(p, 'mouseReleased', item.x, item.y);
          await done;
          r.dropMs = performance.now() - t;
        }
        r.gestures.push(await gesture(p, `Plan (${items} symboles) · zoom (Ctrl + molette)`, async (i) => {
          const dir = Math.floor(i / 45) % 2 === 0 ? -1 : 1;
          await p.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: stage.x, y: stage.y, deltaX: 0, deltaY: dir * 8, modifiers: 2 });
        }));
        r.gestures.push(await gesture(p, `Plan (${items} symboles) · défiler (molette)`, async (i) => {
          const dir = Math.floor(i / 30) % 2 === 0 ? 1 : -1;
          await p.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: stage.x, y: stage.y, deltaX: dir * 20, deltaY: dir * 20 });
        }));
        await sleep(1000);
        r.idle = await idle(p, 10);
      }
      await p.close();
    }
    const s = (xs) => stats(xs);
    console.log('démarrage → accueil utilisable', s(r.startup.map((x) => x.usable)));
    console.log('  premier rendu (FCP)          ', s(r.startup.map((x) => x.fcp).filter((x) => x !== null)));
    console.log('ouverture (fichier choisi → 400 points affichés)', s(r.open.map((x) => x.ms)), `symboles : ${r.open[0].symbols}`);
    console.log('clic sur un circuit → panneau affiché', s(r.clicks.select));
    console.log('choix « pose du câble » (change) → affichage mis à jour', s(r.clicks.command));
    for (const g of r.gestures) console.log(`${g.name} : ${g.fps.toFixed(1)} i/s, pire ${g.worstFps.toFixed(1)} i/s, intervalles ${JSON.stringify(g.gap)}, >33 ms : ${g.over33}/${g.frames - 1}, images longues (LoAF ≥ 50 ms) : ${g.longFrames}, changements du DOM : ${g.domChanges}, événements : ${g.events}`);
    if (r.dropMs) console.log(`plan : relâcher un symbole → image suivante : ${r.dropMs.toFixed(1)} ms (vu de l'extérieur)`);
    console.log('repos 10 s :', JSON.stringify(r.idle));
  }
} finally {
  if (OUT) writeFileSync(OUT, JSON.stringify(results, null, 2));
  await browser.close();
  server.close();
}
