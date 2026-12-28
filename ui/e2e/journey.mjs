import { createServer } from 'node:http';
import { mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { extname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch, newPage } from '../../perf/web/cdp.mjs';
import { projectJourney, projectsJourney, templatesJourney, trashJourney } from './home.mjs';
import { trialJourney } from './trial.mjs';
import { houseJourney } from './house.mjs';
import { overlaysAtTextSize, planPointerAtTextSize, pointerAtTextSize } from './large-text.mjs';

if (typeof globalThis.WebSocket === 'undefined') {
  const { spawnSync } = await import('node:child_process');
  const child = spawnSync(process.execPath, ['--experimental-websocket', fileURLToPath(import.meta.url)], { stdio: 'inherit' });
  if (child.error) throw child.error;
  process.exit(child.status ?? 1);
}

/** A two-page PDF written by hand: page 1 portrait (300 × 400 pt) with a grey square, page 2 landscape (400 × 200 pt)
 *  covered by a JPEG 2000 picture (`jpx`). */
function twoPagePdf(jpx) {
  const page1 = '0.5 g 50 50 200 200 re f';
  const page2 = 'q 400 0 0 200 0 0 cm /Im1 Do Q';
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >>',
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Resources << >> /Contents 4 0 R >>',
    `<< /Length ${page1.length} >>\nstream\n${page1}\nendstream`,
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 200] /Resources << /XObject << /Im1 7 0 R >> >> /Contents 6 0 R >>',
    `<< /Length ${page2.length} >>\nstream\n${page2}\nendstream`,
    null,
  ];
  const parts = [Buffer.from('%PDF-1.5\n')];
  const offsets = [];
  let size = parts[0].length;
  const push = (b) => { parts.push(b); size += b.length; };
  objects.forEach((body, i) => {
    offsets.push(size);
    if (body) { push(Buffer.from(`${i + 1} 0 obj\n${body}\nendobj\n`)); return; }
    push(Buffer.from(`${i + 1} 0 obj\n<< /Type /XObject /Subtype /Image /Width 64 /Height 64 /Filter /JPXDecode /Length ${jpx.length} >>\nstream\n`));
    push(jpx);
    push(Buffer.from('\nendstream\nendobj\n'));
  });
  const xref = size;
  push(Buffer.from(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.map((o) => `${String(o).padStart(10, '0')} 00000 n \n`).join('')}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`));
  return Buffer.concat(parts);
}

const dist = resolve(fileURLToPath(new URL('../dist', import.meta.url)));
const mime = {
  '.css': 'text/css; charset=utf-8',
  '.html': 'text/html; charset=utf-8',
  '.ico': 'image/x-icon',
  '.jpeg': 'image/jpeg',
  '.jpg': 'image/jpeg',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.webp': 'image/webp',
};

const server = createServer(async (req, res) => {
  const pathname = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
  if (pathname === '/favicon.ico') { res.writeHead(204).end(); return; }
  const file = resolve(dist, `.${decodeURIComponent(pathname)}`);
  if (file !== dist && !file.startsWith(`${dist}${sep}`)) { res.writeHead(400).end(); return; }
  try {
    // A path route (`/installation/liste`) has no file: the app itself, as the hosting serves it.
    const page = file === dist || !extname(file);
    const body = await readFile(page ? resolve(dist, 'index.html') : file);
    res.writeHead(200, { 'content-type': page ? mime['.html'] : mime[extname(file)] ?? 'application/octet-stream' }).end(body);
  } catch {
    res.writeHead(404).end('Not found');
  }
});

const browser = await launch({ width: 1280, height: 900 });
let page;
try {
  await new Promise((ok, fail) => server.listen(0, '127.0.0.1', (error) => error ? fail(error) : ok()));
  const { port } = server.address();
  page = await newPage(browser);
  const consoleErrors = [];
  page.on((event) => {
    if (event.method === 'Runtime.exceptionThrown') {
      consoleErrors.push(event.params.exceptionDetails.exception?.description ?? event.params.exceptionDetails.text);
    } else if (event.method === 'Log.entryAdded' && /Content Security Policy/i.test(event.params.entry.text)) {
      consoleErrors.push(event.params.entry.text);
    } else if (event.method === 'Runtime.consoleAPICalled' && event.params.type === 'error') {
      consoleErrors.push(event.params.args.map((arg) => arg.value ?? arg.description ?? '').join(' '));
    }
  });

  await page.send('Log.enable');

  const waitFor = async (condition, name, timeout = 20_000) => {
    const until = Date.now() + timeout;
    while (Date.now() < until) {
      if (await page.evaluate(condition)) return;
      await sleep(100);
    }
    const state = await page.evaluate('({ href: location.href, ready: document.readyState, title: document.title, body: document.body.innerText.slice(0, 500) })');
    throw new Error(`Timed out waiting for ${name}: ${JSON.stringify(state)}; console: ${consoleErrors.join(' | ')}`);
  };
  const click = async (expression, name) => {
    const clicked = await page.evaluate(expression);
    if (!clicked) throw new Error(`Could not click ${name}`);
  };

  const pressKey = async (key, code, windowsVirtualKeyCode, text) => {
    await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key, code, windowsVirtualKeyCode, text });
    await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key, code, windowsVirtualKeyCode });
  };
  const pressSpace = () => pressKey(' ', 'Space', 32, ' ');
  // Focus given without a click, as Tab does.
  const focusByKeyboard = async (selector) => {
    const ok = await page.evaluate(`(() => { const b = document.querySelector(${JSON.stringify(selector)}); b?.focus(); return !!b && document.activeElement === b; })()`);
    if (!ok) throw new Error(`No keyboard focus on ${selector}`);
  };

  const navigation = await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/` });
  if (navigation.errorText || navigation.isDownload) throw new Error(`Could not load the web app: ${JSON.stringify(navigation)}`);
  await waitFor('document.querySelectorAll(".projects .hello .ways > button").length === 3 && !document.querySelector(".projects .topbar")', 'the first visit, with three ways to start');
  await click(`(() => { document.querySelector('.hello [data-starts]').click(); return true; })()`, 'opening or importing a file');
  await waitFor('document.querySelectorAll(".menu [role=menuitem]").length === 2', 'a Unifil file, or another software');
  await click(`(() => { document.querySelector('.scrim').click(); return true; })()`, 'closing it');

  // Home board: the example's visit starts by itself; its small pause button freezes it in place, then resumes it.
  const visitStop = 'document.querySelector(".board .cap")?.textContent ?? ""';
  const visitButton = (label) => `document.querySelector(".board .corner .pause")?.getAttribute("aria-label") === ${JSON.stringify(label)}`;
  const toggleVisit = `(() => { const b = document.querySelector('.board .corner .pause'); if (!b) return false; b.click(); return true; })()`;
  await waitFor(`${visitButton("Mettre l'aperçu en pause")} && !!document.querySelector(".board .swap.touring")`, 'the example visit playing, with its pause button');
  await click(toggleVisit, 'pause the visit');
  await waitFor(visitButton("Reprendre l'aperçu"), 'the pause button turned into resume');
  const pausedOn = await page.evaluate(visitStop);
  await sleep(3600);
  if (await page.evaluate(visitStop) !== pausedOn) throw new Error('The paused visit moved on to another stop');
  await click(toggleVisit, 'resume the visit');
  await waitFor(`${visitButton("Mettre l'aperçu en pause")} && (${visitStop}) !== ${JSON.stringify(pausedOn)}`, 'the resumed visit on its next stop');

  await click(`(() => { const b = [...document.querySelectorAll('button')].find((x) => x.textContent.replace(/\\s+/g, ' ').trim().includes('Nouveau projet')); if (!b || b.disabled) return false; b.click(); return true; })()`, 'new project');
  await waitFor('!!document.querySelector("button[aria-label=\\"Installation\\"]")', 'the installation step');
  await waitFor('document.querySelector(".steps.ready .thumb")?.getBoundingClientRect().width > 0', 'the project step highlight');
  // No dot beside a step's name; where the names are hidden, the same neutral dot for every other step.
  const dots = await page.evaluate(`(() => {
    const app = document.querySelector('#app'), shown = () => [...document.querySelectorAll('.steps button')].map((b) => { const s = getComputedStyle(b.querySelector('.node')); return s.display === 'none' ? '' : s.backgroundColor + s.borderColor; });
    const wide = shown(); app.style.width = '700px'; const narrow = shown(); app.style.width = '';
    return { wide, narrow };
  })()`);
  if (dots.wide.some(Boolean) || dots.narrow[0] || !dots.narrow[1] || new Set(dots.narrow.slice(1)).size !== 1) throw new Error(`Step dots: ${JSON.stringify(dots)}`);
  // The way on stays on screen at the top of the long form and at its end, and never lies over the fields.
  const nextShown = `(() => { const r = document.querySelector('.end button.primary')?.getBoundingClientRect(), s = document.querySelector('.page .scroll')?.getBoundingClientRect(); return !!r && !!s && r.height > 0 && r.top >= s.bottom && r.bottom <= innerHeight; })()`;
  await waitFor(`document.querySelector('.page .scroll').scrollTop === 0 && ${nextShown}`, 'the Continue button at the top of the project form');
  await page.evaluate("(() => { const s = document.querySelector('.page .scroll'); s.scrollTop = s.scrollHeight; })()");
  await waitFor(`document.querySelector('.page .scroll').scrollTop >= 0 && ${nextShown}`, 'the Continue button at the end of the project form');
  await projectJourney({ page, waitFor, click });
  await click(`(() => { const b = document.querySelector('.end button.primary'); if (!b) return false; b.click(); return true; })()`, "Continuer vers l'installation");
  await waitFor('!!document.querySelector(".first button.primary")', 'the empty installation prompt');

  await click(`(() => { const b = document.querySelector('.first button.primary'); if (!b) return false; b.click(); return true; })()`, 'add a circuit');
  await waitFor('!document.querySelector(".first")', 'the first circuit');
  // One panel at a time: adding shows the menu alone, a click on the drawing shows the settings alone.
  const menuAlone = '!!document.querySelector(".pop") && !document.querySelector("aside.panel")';
  const panelAlone = '!!document.querySelector("aside.panel") && !document.querySelector(".pop")';
  await waitFor(menuAlone, 'the add menu of the first circuit, without its settings');
  await sleep(300);
  if (!(await page.evaluate(menuAlone))) throw new Error('The settings opened beside the add menu of the first circuit');
  await click(`(() => { const b = document.querySelector('.pop .tiles button'); if (!b) return false; b.click(); return true; })()`, 'add from the menu');
  await waitFor('!!document.querySelector("svg.screen rect.hit[data-t=point]")', 'the element added from the menu');
  await sleep(300);
  if (!(await page.evaluate(menuAlone))) throw new Error('The add menu closed, or the settings opened beside it, after an add');
  await click(`(() => { const b = document.querySelector('.pop .pophead button'); if (!b) return false; b.click(); return true; })()`, 'close the add menu');
  await waitFor('!document.querySelector(".pop") && !document.querySelector("aside.panel")', 'nothing over the drawing once the menu is closed');
  await click(`(() => { const h = document.querySelector('svg.screen rect.hit[data-t=point]'); if (!h) return false; h.dispatchEvent(new MouseEvent('click', { bubbles: true })); return true; })()`, 'the element just added');
  await waitFor(panelAlone, 'the settings of a clicked element, alone');
  if (await page.evaluate(`document.querySelector('aside.panel').textContent.includes('Rien à signaler')`)) throw new Error('The settings still say there is nothing to report');
  await click(`(() => { const b = document.querySelector('aside.panel .close'); if (!b) return false; b.click(); return true; })()`, 'close the settings');
  await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undo the added element');
  await waitFor('!document.querySelector("svg.screen rect.hit[data-t=point]")', 'the first circuit empty again');
  await waitFor('!!document.querySelector("button[aria-label=\\"Annuler\\"]:not(:disabled)")', 'undo becoming available');
  // Every family of the library shows its short name, whole, and is announced with it.
  const families = await page.evaluate(`[...document.querySelectorAll('aside.lib .fam')].map((b) => {
    const n = b.querySelector('.famname'), plain = (s) => s.normalize('NFD').replace(/[\\u0300-\\u036f]/g, '').toLowerCase();
    return { name: n?.textContent, ok: !!n?.textContent && !n.textContent.includes('.') && n.getBoundingClientRect().width <= b.clientWidth && plain(b.getAttribute('aria-label')).includes(plain(n.textContent)) };
  })`);
  if (families.length !== 11 || families.some((f) => !f.ok)) throw new Error(`Library families: ${JSON.stringify(families)}`);

  // 200 % text on a 1024 px screen (512 px), at the step with the longest name: the file status and its longest alert are read whole.
  const status = await page.evaluate(`(() => {
    const app = document.querySelector('#app'), bar = document.querySelector('.bar'), file = bar.querySelector('.file'), state = file.querySelector('.fstate'), text = state.querySelector('span'), was = text.textContent;
    const whole = () => { const r = text.getBoundingClientRect(), b = bar.getBoundingClientRect(); return text.scrollHeight <= text.clientHeight + 1 && text.scrollWidth <= text.clientWidth + 1 && r.top >= b.top && r.bottom <= b.bottom && bar.scrollWidth <= bar.clientWidth + 1; };
    app.style.width = '512px';
    const usual = whole();
    file.classList.add('alert'); state.classList.add('failed'); text.textContent = 'Non gardé : téléchargez le fichier';
    const alert = whole();
    file.classList.remove('alert'); state.classList.remove('failed'); text.textContent = was; app.style.width = '';
    return { was, badges: bar.querySelectorAll('.badge').length, usual, alert };
  })()`);
  if (!status.usual || !status.alert) throw new Error(`File status cut in the narrow bar: ${JSON.stringify(status)}`);

  // Space presses a button reached from the keyboard; after a mouse click it still moves the view, and the button stays quiet.
  const zoomIn = 'button[aria-label="Zoomer"]';
  await page.evaluate(`(() => { window.__zoomClicks = 0; document.querySelector('${zoomIn}').addEventListener('click', () => { window.__zoomClicks += 1; }); })()`);
  await focusByKeyboard(zoomIn);
  await pressSpace();
  if (await page.evaluate('window.__zoomClicks') !== 1) throw new Error('Space did not press the focused button of the diagram');
  await page.evaluate('document.activeElement?.blur()');
  const zoomAt = await page.evaluate(`(() => { const r = document.querySelector('${zoomIn}').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...zoomAt, button: 'left', clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...zoomAt, button: 'left', clickCount: 1 });
  await pressSpace();
  if (await page.evaluate('window.__zoomClicks') !== 2) throw new Error('Space pressed again a button clicked with the mouse, instead of moving the view');

  await click(`(() => { const b = document.querySelector('button[aria-label="Zoomer"]'); if (!b) return false; for (let i = 0; i < 16; i++) b.click(); return true; })()`, 'zooming in');
  // The "add" menu, still open, can lie over the minimap: a click there would add an element instead.
  await pressKey('Escape', 'Escape', 27);
  await waitFor('!document.querySelector(".popsearch")', 'the add menu closed');
  await waitFor('!!document.querySelector(".minimap svg .visible")', 'the minimap');
  await sleep(300);
  const minimapHasViewport = await page.evaluate('(() => { const r = document.querySelector(".minimap svg .visible"); return !!r && Number(r.getAttribute("width")) > 0 && Number(r.getAttribute("height")) > 0; })()');
  if (!minimapHasViewport) throw new Error('The minimap has no visible-area rectangle');
  const beforeMinimapClick = await page.evaluate('(() => { const svg = document.querySelector(".minimap svg"); const rect = svg.getBoundingClientRect(); const area = svg.querySelector(".visible"); return { x: rect.left + rect.width * 0.8, y: rect.top + rect.height * 0.8, areaX: Number(area.getAttribute("x")), areaY: Number(area.getAttribute("y")) }; })()');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: beforeMinimapClick.x, y: beforeMinimapClick.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: beforeMinimapClick.x, y: beforeMinimapClick.y, button: 'left', clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: beforeMinimapClick.x, y: beforeMinimapClick.y, button: 'left', clickCount: 1 });
  await sleep(300);
  const afterMinimapClick = await page.evaluate('(() => { const area = document.querySelector(".minimap svg .visible"); return { x: Number(area.getAttribute("x")), y: Number(area.getAttribute("y")) }; })()');
  if (Math.abs(afterMinimapClick.x - beforeMinimapClick.areaX) + Math.abs(afterMinimapClick.y - beforeMinimapClick.areaY) < 1) {
    throw new Error('Clicking the minimap did not move the visible-area rectangle');
  }

  // The minimap stays on screen while the view is moved (wheel, then middle-button drag) and its rectangle follows the gesture.
  // The gesture starts on bare ground (`ground`), wherever the open panels leave some: over the "add" popover, which
  // floats above the canvas, the wheel would not reach the view.
  const minimapWhileMoving = async (surface, ground, moving, name) => {
    const at = await page.evaluate(`(() => {
      const r = document.querySelector(${JSON.stringify(surface)}).getBoundingClientRect();
      for (let y = r.top + 24; y < r.bottom - 80; y += 16) for (let x = r.left + 24; x < r.right - 80; x += 16) {
        if (document.elementFromPoint(x, y)?.matches(${JSON.stringify(ground)})) return { x, y };
      }
      return null;
    })()`);
    if (!at) throw new Error(`${name}: no bare ground to move the view from`);
    const sample = () => page.evaluate(`(() => {
      const mini = document.querySelector(${JSON.stringify(`${surface} .minimap`)}), area = mini?.querySelector('.visible');
      return { shown: !!area && !mini.classList.contains('hidden'), moving: ${moving}, area: area ? ['x', 'y', 'width', 'height'].map((a) => area.getAttribute(a)).join(' ') : '' };
    })()`);
    const check = (seen, gesture) => {
      const live = seen.filter((s) => s.moving);
      if (!live.length) throw new Error(`${name}: the ${gesture} did not move the view`);
      if (seen.some((s) => !s.shown)) throw new Error(`${name}: the minimap went away during the ${gesture}`);
      if (new Set(live.map((s) => s.area)).size < 2) throw new Error(`${name}: the minimap rectangle did not follow the ${gesture}`);
    };
    const wheel = [];
    for (let i = 0; i < 8; i++) {
      await page.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: at.x, y: at.y, deltaX: -12, deltaY: -12 });
      await sleep(30);
      wheel.push(await sample());
    }
    check(wheel, 'wheel');
    await sleep(300);
    const drag = [];
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
    await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: at.x, y: at.y, button: 'middle', buttons: 4, clickCount: 1 });
    for (let i = 1; i <= 6; i++) {
      await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x + i * 10, y: at.y + i * 10, button: 'middle', buttons: 4 });
      await sleep(30);
      drag.push(await sample());
    }
    await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: at.x + 60, y: at.y + 60, button: 'middle', clickCount: 1 });
    check(drag, 'drag');
    await sleep(300);
    if (!(await sample()).shown) throw new Error(`${name}: the minimap did not stay after the view moved`);
  };
  await minimapWhileMoving('section.canvas', 'section.canvas, section.canvas .sheet, section.canvas svg.screen', `!!document.querySelector('.sheet.gesturing')`, 'Installation minimap');

  await click(`(() => { const b = document.querySelector('button[aria-label="Dézoomer"]'); if (!b) return false; for (let i = 0; i < 80; i++) b.click(); return true; })()`, 'zooming out to the limit');
  await sleep(300);
  const zoomAtLimit = await page.evaluate('Number(document.querySelector(".zoom button:nth-child(2)")?.textContent.replace(/\\D/g, ""))');
  if (!(zoomAtLimit > 0)) throw new Error(`Zoom has no positive lower bound: ${zoomAtLimit}`);
  await click(`(() => { const b = document.querySelector('button[aria-label="Dézoomer"]'); if (!b) return false; for (let i = 0; i < 5; i++) b.click(); return true; })()`, 'checking the zoom lower bound');
  await sleep(300);
  const zoomAfterExtraSteps = await page.evaluate('Number(document.querySelector(".zoom button:nth-child(2)")?.textContent.replace(/\\D/g, ""))');
  if (zoomAfterExtraSteps !== zoomAtLimit) throw new Error(`Zoom lower bound moved: ${zoomAtLimit} → ${zoomAfterExtraSteps}`);

  await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undo');
  await waitFor('!!document.querySelector(".first")', 'undoing the circuit');

  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[1]; if (!b) return false; b.click(); return true; })()`, 'Circuit list tab');
  await waitFor('!document.querySelector("aside.lib")', 'leaving schema for list');
  // The empty list adds the first circuit in place, ready to be named; undoing brings the empty list back.
  await waitFor('document.querySelectorAll(".listwrap .none .acts button").length === 2', 'the empty circuit list and its two actions');
  await click(`(() => { const b = document.querySelector('.listwrap .none button.primary'); if (!b) return false; b.click(); return true; })()`, 'first circuit from the list');
  await waitFor('document.querySelectorAll(".listwrap tr.row.on").length === 1 && document.activeElement === document.querySelector(".listwrap tr.row input")', 'the first circuit in the list, its name focused');
  if (await page.evaluate('location.pathname !== "/installation/liste" || !!document.querySelector("aside.panel, .pop")')) throw new Error('Adding from the empty list left it or opened a panel');
  await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undoing the circuit added from the list');
  await waitFor('!!document.querySelector(".listwrap .none")', 'the empty circuit list again');
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[2]; if (!b) return false; b.click(); return true; })()`, 'Board tab');
  await waitFor('!!document.querySelector(".boards")', 'the board view');
  // La place libre : deux circuits à la suite, au clavier, sans fiche ni perte du focus ; deux annulations les retirent.
  const adds = (n) => `document.querySelectorAll('.boards .slot.breaker').length === ${n} && document.activeElement?.matches('.boards [data-add]') && !document.querySelector('aside.panel')`;
  await waitFor('document.querySelectorAll(".boards [data-add]").length === 1', 'the free place');
  await focusByKeyboard('.boards [data-add]');
  const enter = async () => { for (const type of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 }); };
  await enter();
  await waitFor(adds(1), 'the first breaker, added from the free place');
  await enter();
  await waitFor(`${adds(2)} && /Circuit \\w ajouté/.test(document.querySelector('.boards [role="status"]').textContent)`, 'the second breaker, announced');
  for (const left of [1, 0]) {
    await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undoing a breaker');
    await waitFor(`document.querySelectorAll('.boards .slot.breaker').length === ${left}`, 'the breaker gone');
  }
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[0]; if (!b) return false; b.click(); return true; })()`, 'back to Schema tab');
  await waitFor('!!document.querySelector("aside.lib") && !!document.querySelector(".canvas")', 'returning to schema');
  const layout = await page.evaluate(`(() => {
    const main = document.querySelector('main');
    const lib = document.querySelector('aside.lib')?.getBoundingClientRect();
    const work = document.querySelector('.work')?.getBoundingClientRect();
    return {
      withlib: !!main?.classList.contains('withlib'),
      wide: !!document.querySelector('.work')?.classList.contains('wide'),
      libTop: lib?.top ?? -1,
      libRight: lib?.right ?? -1,
      workTop: work?.top ?? -1,
      workLeft: work?.left ?? -1,
    };
  })()`);
  if (!layout.withlib || layout.wide || Math.abs(layout.libTop - layout.workTop) > 1 || layout.workLeft < layout.libRight) {
    throw new Error(`Broken schema layout after returning from Board tab: ${JSON.stringify(layout)}`);
  }

  // RGIE findings: nothing to open on a new project; then a panel on the right, one finding unfolded at a time, with its
  // solution, a link to the official article page, and a way to fix it.
  if (await page.evaluate('!!document.querySelector("footer.status .checks:not(.ai)")')) throw new Error('The empty installation already speaks of its verification');
  await click(`(() => { const b = document.querySelector('.first button.primary'); if (!b) return false; b.click(); return true; })()`, 'add circuit for findings check');
  await waitFor('!document.querySelector(".first")', 'circuit for findings check');
  const openChecks = (name) => click(`(() => { const b = document.querySelector('footer.status button[data-checks]'); if (!b) return false; b.click(); return true; })()`, name);
  await openChecks('open the verification');
  await waitFor('document.querySelectorAll("aside.panel .item").length > 1 && !document.querySelector(".pop") && document.activeElement?.matches("aside.panel .head[aria-expanded=true]")', 'the verification alone, its first finding focused');
  const checkPanel = await page.evaluate(`(() => {
    return { open: document.querySelectorAll('aside.panel .item .more').length, panels: document.querySelectorAll('aside.panel').length, solution: document.querySelector('aside.panel .more p')?.textContent.trim() ?? '', href: document.querySelector('aside.panel .more a')?.getAttribute('href') ?? '' };
  })()`);
  if (checkPanel.open !== 1 || checkPanel.panels !== 1 || !checkPanel.solution || !checkPanel.href.startsWith('https://economie.fgov.be/') || !checkPanel.href.includes('#page=')) {
    throw new Error(`Verification panel: ${JSON.stringify(checkPanel)}`);
  }
  // The number of the file is typed right there; the next finding unfolds, one undo brings it back.
  const numberItem = '[...document.querySelectorAll("aside.panel .item")].find((x) => x.textContent.includes("numéro du dossier"))';
  await click(`(() => { const b = ${numberItem}?.querySelector('.head'); if (!b) return false; b.click(); return true; })()`, 'the missing number');
  await waitFor('!!document.querySelector("aside.panel .more form input")', 'the number field');
  await page.evaluate(`(() => { const i = document.querySelector('aside.panel form input'); i.value = 'D-1'; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await waitFor('document.querySelector("aside.panel form button").disabled === false', 'the number ready to save');
  await click(`(() => { document.querySelector('aside.panel form button').click(); return true; })()`, 'saving the number');
  await waitFor(`!${numberItem} && document.querySelectorAll("aside.panel .item .more").length === 1 && !!document.querySelector(".toast button")`, 'the number fixed, the next finding unfolded');
  await click(`(() => { document.querySelector('.toast button').click(); return true; })()`, 'undoing the number');
  await waitFor(`!!${numberItem}`, 'the missing number back');
  await click(`(() => { document.querySelector('aside.panel .close').click(); return true; })()`, 'closing the verification');
  await waitFor('!document.querySelector("aside.panel") && document.activeElement?.matches("footer.status [data-checks]")', 'the verification closed, without settings in its place');

  // Earth bar direct click: clicking the earthing switch / earth symbol opens the Earth panel directly and updates R.
  await click(`(() => { const h = document.querySelector('svg.screen rect.hit[data-t="earth"]'); if (!h) return false; h.dispatchEvent(new MouseEvent('click', { bubbles: true })); return true; })()`, 'click earth switch on schema');
  await waitFor('document.querySelector("aside.panel h2")?.textContent.trim() === "Prise de terre" && document.activeElement?.matches("aside.panel input")', 'Earth panel open with focused input');
  await page.evaluate(`(() => {
    const inp = document.querySelector('aside.panel input');
    inp.value = '42,5';
    inp.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await waitFor('[...document.querySelectorAll("svg.screen text")].some((el) => el.textContent === "R = 42,5 Ω")', 'earth resistance rendered on schema');
  await click(`(() => { const b = document.querySelector('aside.panel .close'); if (!b) return false; b.click(); return true; })()`, 'close Earth panel');
  await waitFor('!document.querySelector("aside.panel")', 'Earth panel closed');
  await openChecks('reopen the verification for the earth finding');
  const earthItem = '[...document.querySelectorAll("aside.panel .item")].find((x) => x.querySelector(".what").textContent.includes("42,5 Ω"))';
  await waitFor(`!!${earthItem}`, 'earth_above_30_ohm finding listed');
  await click(`(() => { ${earthItem}.querySelector('.head').click(); return true; })()`, 'unfolding the earth finding');
  await waitFor(`!!${earthItem}.querySelector('.more .acts button')`, 'the way to the earth settings');
  await click(`(() => { ${earthItem}.querySelector('.more .acts button').click(); return true; })()`, 'opening the earth settings');
  await waitFor('document.querySelector("aside.panel h2")?.textContent.trim() === "Prise de terre"', 'earth finding selects earth');
  await page.evaluate(`(() => {
    const inp = document.querySelector('aside.panel input');
    inp.value = '18,4';
    inp.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await waitFor('[...document.querySelectorAll("svg.screen text")].some((el) => el.textContent === "R = 18,4 Ω")', 'updated earth resistance rendered on schema');
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[2]; if (!b) return false; b.click(); return true; })()`, 'Board view for earth terminal bar');
  await click(`(() => { const b = document.querySelector('[data-cover]'); if (!b || document.querySelector('.boards .earthbar')) return false; b.click(); return true; })()`, 'taking the cover off');
  await waitFor('document.querySelector(".boards .earthbar text")?.textContent.includes("R = 18,4 Ω")', 'Board view earth terminal shows resistance');
  await click(`(() => { const b = document.querySelector('aside.panel .close'); if (!b) return false; b.click(); return true; })()`, 'close Earth panel in Board view');
  await click(`(() => { const g = document.querySelector('.boards .earthbar'); if (!g) return false; g.dispatchEvent(new MouseEvent('click', { bubbles: true })); return true; })()`, 'click earth terminal bar in Board view');
  await waitFor('document.querySelector("aside.panel h2")?.textContent.trim() === "Prise de terre"', 'Earth panel opened from Board view');
  // Capot retiré : le chemin d'un circuit part de l'arrivée ; remis, l'intérieur et le bornier s'effacent.
  await click(`(() => { const g = document.querySelector('.boards .slot.breaker'); if (!g) return false; g.dispatchEvent(new MouseEvent('click', { bubbles: true })); return true; })()`, 'a breaker with the cover off');
  await waitFor('document.querySelectorAll("[data-route] path").length === 2 && document.querySelectorAll(".boards .tag.on").length === 1', 'the way of the current of the circuit');
  await click(`(() => { const b = document.querySelector('[data-cover]'); if (!b) return false; b.click(); return true; })()`, 'putting the cover back');
  await waitFor('!document.querySelector("[data-route], .boards .earthbar")', 'the inside hidden behind the cover');
  // La largeur des rangées change le coffret et la place libre annoncée en bas ; une annulation la rend.
  const room = await page.evaluate('document.querySelector("[data-room]").textContent');
  await page.evaluate(`(() => { const s = document.querySelector('[data-width]'); s.value = '24'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await waitFor(`document.querySelector('[data-room]').textContent !== ${JSON.stringify(room)}`, 'the room left after wider rows');
  await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undoing the width');
  await waitFor(`document.querySelector('[data-width]').value === '13' && document.querySelector('[data-room]').textContent === ${JSON.stringify(room)}`, 'the width back');

  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[1]; if (!b) return false; b.click(); return true; })()`, 'Circuit list for quick fix');
  await waitFor('!!document.querySelector("table select[data-c=\\"1\\"]")', 'circuit breaker select in list');
  await page.evaluate(`(() => {
    const sel = document.querySelector('table select[data-c="1"]');
    sel.value = '25';
    sel.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  // The letter carries a mark, the cell at fault is coloured and says why; the mark opens the verification on this circuit.
  await waitFor('!!document.querySelector("tr.row .flag") && document.querySelector("tr.row .cell.bad")?.title.includes("25 A")', 'breaker_too_high shown on its cell');
  await click(`(() => { document.querySelector('tr.row .flag').click(); return true; })()`, 'the mark of the circuit');
  await waitFor('document.querySelector("aside.panel .item.on .change")?.textContent === "25 A → 20 A" && !!document.querySelector("aside.panel .item.on a")', 'the verification on this circuit, with old and new value');
  await click(`(() => { const b = document.querySelector('aside.panel .item.on .acts .primary'); if (!b || !b.textContent.includes('20 A')) return false; b.click(); return true; })()`, 'apply quick fix');
  await waitFor('!document.querySelector("tr.row .cell.bad") && document.querySelector("table select[data-c=\\"1\\"]")?.value === "20" && document.activeElement?.matches("aside.panel .head[aria-expanded=true]")', 'quick fix resolving breaker_too_high, the next finding focused');
  await click(`(() => { document.querySelector('aside.panel .close').click(); return true; })()`, 'closing the verification from the list');
  await waitFor('!document.querySelector("aside.panel")', 'the list alone again');
  // What the cell shows follows the list laid over it. With the settings open there is less room: the appliances give way, nothing scrolls sideways.
  const listShape = '({ shown: document.querySelector("tr.row .cell .shown").textContent, heads: document.querySelectorAll(".listwrap thead th").length, over: document.querySelector(".listwrap").scrollWidth - document.querySelector(".listwrap").clientWidth })';
  await waitFor(`${listShape}.heads === 8`, 'all the columns once the panel is closed');
  const listWide = await page.evaluate(listShape);
  if (listWide.shown !== '20 A' || listWide.heads !== 8 || listWide.over > 0) throw new Error(`Circuit list: ${JSON.stringify(listWide)}`);
  await click(`(() => { const b = document.querySelector('tr.row td.more button'); if (!b) return false; b.click(); return true; })()`, 'all the settings of a circuit');
  await waitFor(`!!document.querySelector("aside.panel") && (({ heads, over }) => heads === 7 && over <= 0)(${listShape})`, 'the list making room for the settings');
  await click(`(() => { const b = document.querySelector('aside.panel button[aria-label="Fermer les réglages"]'); if (!b) return false; b.click(); return true; })()`, 'closing the settings');
  await waitFor(`!document.querySelector("aside.panel") && ${listShape}.heads === 8`, 'the full list again');

  // Position plan UX (Lot 1): icon rail, circuit grouping, active mode pill, previews, glass card, drag threshold, undo toast, help bubble, level menu.
  await click(`(() => { const b = document.querySelector('button[aria-label="Plan"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'Plan step');
  await waitFor('!!document.querySelector(".wrap aside.list .rail .fam") && document.querySelectorAll(".wrap .empty button").length === 3', 'Plan empty screen with 3 actions and icon rail');

  const planLayout = await page.evaluate(`(() => {
    const list = document.querySelector('.wrap aside.list')?.getBoundingClientRect();
    const work = document.querySelector('.wrap .work')?.getBoundingClientRect();
    return {
      families: document.querySelectorAll('.wrap aside.list .rail .fam').length,
      hasFloorBtn: !!document.querySelector('.wrap .bar .floorbtn'),
      hasViewBtn: !!document.querySelector('.wrap .bar .viewbtn'),
      folded: list && document.querySelector('.wrap aside.list').classList.contains('folded'),
      sideBySide: !!list && !!work && Math.abs(list.top - work.top) <= 1 && work.left >= list.right,
    };
  })()`);
  // An empty level: the column is folded, and « Affichage » has nothing to show yet.
  if (planLayout.families !== 4 || !planLayout.hasFloorBtn || planLayout.hasViewBtn || !planLayout.folded || !planLayout.sideBySide) {
    throw new Error(`Unexpected Plan layout: ${JSON.stringify(planLayout)}`);
  }

  // An architect's PDF as background (docs/adr/0018-fond-de-plan.md): two pages, the second landscape and drawn
  // with a JPEG 2000 picture, which pdf.js decodes with its JavaScript decoder from `pdfjs/` under the page's CSP.
  const pdfPath = join(await mkdtemp(join(tmpdir(), 'unifil-e2e-')), 'plan.pdf');
  await writeFile(pdfPath, twoPagePdf(await readFile(new URL('./fixtures/red-square.jp2', import.meta.url))));
  const chooseBackground = async () => {
    const { root } = await page.send('DOM.getDocument', { depth: 0 });
    const { nodeId } = await page.send('DOM.querySelector', { nodeId: root.nodeId, selector: '.wrap input.file[accept*="pdf"]' });
    if (!nodeId) throw new Error('No background file input on the Plan');
    await page.send('DOM.setFileInputFiles', { nodeId, files: [pdfPath] });
  };
  const pagePanel = '[...document.querySelectorAll(".wrap form.panel")].find((f) => f.querySelector("input[type=number]"))';
  await chooseBackground();
  await waitFor(`${pagePanel}?.textContent.includes("Page du PDF à importer (1 à 2)")`, 'the PDF page choice, 1 to 2');
  await click(`(() => { const b = [...(${pagePanel})?.querySelectorAll('button') ?? []].find((x) => x.textContent.trim() === 'Annuler'); if (!b) return false; b.click(); return true; })()`, 'cancel the PDF');
  await waitFor(`!(${pagePanel})`, 'the PDF page choice closed');
  await sleep(300);
  if (await page.evaluate('!!document.querySelector(".wrap .stage svg image.bg")')) throw new Error('A cancelled PDF still put a background');
  await chooseBackground();
  await waitFor(`!!(${pagePanel})`, 'the PDF page choice again');
  await click(`(() => { const f = ${pagePanel}; const i = f?.querySelector('input[type=number]'); if (!i) return false;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, '2'); i.dispatchEvent(new Event('input', { bubbles: true }));
    const b = [...f.querySelectorAll('button')].find((x) => x.textContent.trim() === 'Importer cette page'); if (!b) return false; b.click(); return true; })()`, 'import page 2 of the PDF');
  await waitFor('document.querySelector(".wrap .stage svg image.bg")?.getAttribute("href")?.startsWith("data:image/jpeg")', 'the PDF page as background', 30_000);
  const pdfBackground = await page.evaluate(`(async () => {
    const el = document.querySelector('.wrap .stage svg image.bg');
    const img = new Image();
    img.src = el.getAttribute('href');
    await img.decode();
    const c = document.createElement('canvas');
    c.width = img.naturalWidth; c.height = img.naturalHeight;
    const ctx = c.getContext('2d');
    ctx.drawImage(img, 0, 0);
    const [r, g, b] = ctx.getImageData(c.width >> 1, c.height >> 1, 1, 1).data;
    return { w: img.naturalWidth, h: img.naturalHeight, r, g, b, scaling: !!document.querySelector('.wrap .bar .viewbtn.on') };
  })()`);
  // Page 2 is 400 × 200 pt: twice as wide as high. Its middle is the red JPEG 2000 square, not blank paper.
  if (Math.abs(pdfBackground.w / pdfBackground.h - 2) > 0.02 || pdfBackground.r < 150 || pdfBackground.g > 90 || pdfBackground.b > 90 || !pdfBackground.scaling) {
    throw new Error(`Unexpected PDF background (page 2, red middle, scaling tool on): ${JSON.stringify(pdfBackground)}`);
  }
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await click(`(() => { const b = document.querySelector('.wrap .bar .viewbtn'); if (!b) return false; b.click(); return true; })()`, 'view menu');
  await click(`(() => { const b = [...document.querySelectorAll('.wrap .barmenu button')].find((x) => x.textContent.trim() === 'Retirer le fond'); if (!b) return false; b.click(); return true; })()`, 'remove the background');
  await waitFor('!document.querySelector(".wrap .stage svg image.bg") && document.querySelectorAll(".wrap .empty button").length === 3', 'the background removed');

  // Group by circuit in "À placer"
  await click(`(() => { const b = document.querySelector('.wrap aside.list .rail .fam'); if (!b) return false; b.click(); return true; })()`, 'À placer rail tab');
  await waitFor('document.querySelectorAll(".wrap aside.list .rows .ghead").length > 0', 'circuit group header in À placer');

  // Start wall tool from empty state -> active mode pill appears
  await click(`(() => { const b = document.querySelector('.wrap .empty button.primary'); if (!b) return false; b.click(); return true; })()`, 'start wall from empty state');
  await waitFor('!!document.querySelector(".wrap .modepill")', 'active mode pill for wall tool');

  const stageRect = await page.evaluate('(() => { const r = document.querySelector(".wrap .stage").getBoundingClientRect(); return { left: r.left, top: r.top, width: r.width, height: r.height }; })()');
  const p1 = { x: stageRect.left + stageRect.width * 0.25, y: stageRect.top + stageRect.height * 0.45 };
  const p2 = { x: stageRect.left + stageRect.width * 0.6, y: stageRect.top + stageRect.height * 0.45 };
  const mid = { x: (p1.x + p2.x) / 2, y: p1.y };
  const clickAt = async (pt) => {
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: pt.x, y: pt.y });
    await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: pt.x, y: pt.y, button: 'left', clickCount: 1 });
    await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pt.x, y: pt.y, button: 'left', clickCount: 1 });
  };
  await clickAt(p1);
  await clickAt(p2);
  await waitFor('document.querySelectorAll(".wrap .stage svg line.wall").length === 1', 'first wall drawn');

  // Door ghost preview with leaf + arc on hover, then place door
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .row')].find((x) => x.querySelector('.what')?.textContent.trim() === 'Porte'); if (!b) return false; b.click(); return true; })()`, 'Door tool');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: mid.x, y: mid.y });
  await waitFor('!!document.querySelector(".wrap .stage svg .opening.ghost .slotline")', 'door ghost preview with leaf');
  await clickAt(mid);
  await waitFor('document.querySelectorAll(".wrap .stage svg g.opening:not(.ghost)").length === 1', 'door placed on wall');

  // Stair ghost preview
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .row')].find((x) => x.querySelector('.what')?.textContent.trim() === 'Escalier'); if (!b) return false; b.click(); return true; })()`, 'Stair tool');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: mid.x, y: mid.y + 120 });
  await waitFor('!!document.querySelector(".wrap .stage svg .stair.ghost")', 'stair ghost preview');

  // Room preset chip (no keyboard needed)
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .row')].find((x) => x.querySelector('.what')?.textContent.trim() === 'Nom de pièce'); if (!b) return false; b.click(); return true; })()`, 'Room name tool');
  await clickAt({ x: mid.x, y: mid.y + 110 });
  await waitFor('document.querySelectorAll(".wrap .naming .roomchips button").length >= 8', 'room preset chips');
  await click(`(() => { const b = [...document.querySelectorAll('.wrap .naming .roomchips button')].find((x) => x.textContent.trim() === 'Cuisine'); if (!b) return false; b.click(); return true; })()`, 'Cuisine room chip');
  await waitFor('document.querySelector(".wrap .stage svg text.room")?.textContent === "Cuisine"', 'room label added from chip');

  // Furniture ghost preview
  await click(`(() => { const b = document.querySelector('.wrap aside.list .rail .fam:nth-child(4)'); if (!b) return false; b.click(); return true; })()`, 'Meubles et zones rail tab');
  await waitFor('document.querySelectorAll(".wrap aside.list .rows .row").length > 5', 'furniture list');
  await click(`(() => { const b = document.querySelector('.wrap aside.list .rows .row'); if (!b) return false; b.click(); return true; })()`, 'first furniture item');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: mid.x - 80, y: mid.y + 110 });
  await waitFor('!!document.querySelector(".wrap .stage svg .furniture.ghost")', 'furniture ghost preview');

  // The grid shows only while drawing.
  await waitFor('document.querySelectorAll(".wrap .stage svg .gridrect.on").length === 2', 'grid shown while a tool is active');
  // Exit mode via pill button
  await click(`(() => { const b = document.querySelector('.wrap .modepill button'); if (!b) return false; b.click(); return true; })()`, 'Terminer in mode pill');
  await waitFor('!document.querySelector(".wrap .modepill") && !document.querySelector(".wrap .stage svg .gridrect.on")', 'mode pill dismissed, grid gone');

  // Drag threshold check + glass card + undo toast on room label
  const roomPt = await page.evaluate('(() => { const r = document.querySelector(".wrap .stage svg text.room").getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, sx: Number(document.querySelector(".wrap .stage svg text.room").getAttribute("x")) }; })()');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: roomPt.x, y: roomPt.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: roomPt.x, y: roomPt.y, button: 'left', clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: roomPt.x + 3, y: roomPt.y + 2 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: roomPt.x + 3, y: roomPt.y + 2, button: 'left', clickCount: 1 });
  await waitFor('!!document.querySelector(".wrap aside.card .close") && !!document.querySelector(".wrap .selbar .danger") && !document.querySelector(".wrap aside.card .danger")', 'settings card with close button, actions only in the mini-bar');
  const roomAfterSmallDrag = await page.evaluate('Number(document.querySelector(".wrap .stage svg text.room").getAttribute("x"))');
  if (roomAfterSmallDrag !== roomPt.sx) throw new Error(`3 px jitter moved room: ${roomPt.sx} → ${roomAfterSmallDrag}`);

  await click(`(() => { const b = document.querySelector('.wrap .selbar .danger'); if (!b) return false; b.click(); return true; })()`, 'remove room label');
  // No message after a removal (15 December 2026): the project bar's undo button brings it back.
  await waitFor('!document.querySelector(".wrap .stage svg text.room") && !document.querySelector(".wrap .toast")', 'room removed without a message');
  await click(`(() => { const b = document.querySelector('header button.undo'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undo from the project bar');
  await waitFor('document.querySelector(".wrap .stage svg text.room")?.textContent === "Cuisine"', 'room restored by undo');

  // Help bubble and level menu
  await click(`(() => { const b = document.querySelector('.wrap footer.status .help'); if (!b) return false; b.click(); return true; })()`, 'Plan help button');
  await waitFor('document.querySelectorAll(".wrap footer.status .bubble li").length >= 10', 'Plan help bubble with Lot 2 shortcuts');
  await click(`(() => { const b = document.querySelector('.wrap .bar .floorbtn'); if (!b) return false; b.click(); return true; })()`, 'level list');
  await click(`(() => { const b = document.querySelector('.wrap .bar .barmenu [data-edit]'); if (!b) return false; b.click(); return true; })()`, 'renaming the level');
  await waitFor('document.activeElement?.matches(".floorrow.edit input") && !document.querySelector(".wrap .barmenu [data-remove]")', 'the name of the level in its line, the only level without removal');
  // Escape closes the line, then the menu, and gives the focus back each time.
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await waitFor('!document.querySelector(".wrap .floorrow.edit") && document.activeElement?.matches(".floorpick")', 'the line closed by Escape');
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await waitFor('!document.querySelector(".wrap .barmenu") && document.activeElement?.classList.contains("floorbtn")', 'level list closed by Escape');

  // Position plan UX (Lot 2): draw zone by drag, resize/rotate handles + contextual mini-bar,
  // symbol card circuit summary + note edit, circuit highlight, print scale + sheet preview, plan minimap, ghost floor layer.
  await click(`(() => { const b = document.querySelector('.wrap aside.list .rail .fam:nth-child(4)'); if (!b) return false; b.click(); return true; })()`, 'Meubles et zones rail tab for zone');
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .row')].find((x) => x.querySelector('.what')?.textContent.includes('zone')); if (!b) return false; b.click(); return true; })()`, 'Zone draw tool');
  await waitFor('!!document.querySelector(".wrap .modepill") && document.querySelectorAll(".wrap aside.list .toolswatches button").length === 5', 'zone draw mode with color swatches');
  const z1 = { x: stageRect.left + stageRect.width * 0.22, y: stageRect.top + stageRect.height * 0.62 };
  const z2 = { x: stageRect.left + stageRect.width * 0.42, y: stageRect.top + stageRect.height * 0.78 };
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: z1.x, y: z1.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: z1.x, y: z1.y, button: 'left', clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: z2.x, y: z2.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: z2.x, y: z2.y, button: 'left', clickCount: 1 });
  await waitFor('document.querySelectorAll(".wrap .stage svg polygon.zone").length === 1 && document.querySelectorAll(".wrap .stage svg .handle.corner").length === 4 && !!document.querySelector(".wrap .stage svg .handle.rot") && !!document.querySelector(".wrap .selbar") && !document.querySelector(".wrap .stage svg .gridrect.on")', 'zone drawn by drag with resize/rotate handles and contextual mini-bar');

  // Resize the zone by dragging its bottom-right corner handle
  const brBefore = await page.evaluate(`(() => {
    const h = document.querySelectorAll('.wrap .stage svg .handle.corner')[2];
    const r = h.getBoundingClientRect();
    const wInput = document.querySelector('.wrap aside.card .pair input');
    return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: wInput?.value ?? '' };
  })()`);
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: brBefore.x, y: brBefore.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: brBefore.x, y: brBefore.y, button: 'left', clickCount: 1 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: brBefore.x + 50, y: brBefore.y + 30 });
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: brBefore.x + 50, y: brBefore.y + 30, button: 'left', clickCount: 1 });
  await waitFor(`document.querySelector('.wrap aside.card .pair input')?.value !== ${JSON.stringify(brBefore.w)}`, 'zone width updated by corner handle drag');

  // Add a socket and a light (+ its switch) directly on the Plan via "Ajouter un point"
  await click(`(() => { const b = document.querySelector('.wrap aside.list .rail .fam:nth-child(2)'); if (!b) return false; b.click(); return true; })()`, 'Ajouter un point rail tab');
  await waitFor('document.querySelectorAll(".wrap aside.list .rows button.row").length > 5', 'point kinds list in Plan');
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .rows button.row')].find((x) => x.querySelector('.what')?.textContent.trim() === 'Prise'); if (!b) return false; b.click(); return true; })()`, 'choose Prise in Plan');
  await clickAt({ x: mid.x + 90, y: mid.y + 80 });
  await waitFor('document.querySelectorAll(".wrap .stage svg g.item").length === 1', 'socket added on plan');
  await click(`(() => { const b = [...document.querySelectorAll('.wrap aside.list .rows button.row')].find((x) => x.querySelector('.what')?.textContent.trim() === 'Point lumineux'); if (!b) return false; b.click(); return true; })()`, 'choose Point lumineux in Plan');
  await clickAt({ x: mid.x + 150, y: mid.y + 150 });
  await waitFor('document.querySelectorAll(".wrap .stage svg g.item").length === 2', 'light added on plan (switch armed next)');
  await clickAt({ x: mid.x + 150, y: mid.y + 40 });
  await waitFor('document.querySelectorAll(".wrap .stage svg g.item").length === 3', 'switch placed on plan');
  // Placing a symbol never folds the column under the pointer.
  await waitFor('!document.querySelector(".wrap aside.list.folded")', 'column still open after placing');
  await click(`(() => { const b = document.querySelector('.wrap .modepill button'); if (!b) return false; b.click(); return true; })()`, 'exit add-point mode');
  await waitFor('!document.querySelector(".wrap .modepill")', 'add-point mode pill dismissed');
  // Let any auto-pan animation settle when the card opens on the newly added light
  await sleep(320);

  // Selecting the placed switch shows its circuit summary, note field, rotation handle, mini-bar AND switch↔light control arc
  const switchPt = await page.evaluate(`(() => {
    const items = [...document.querySelectorAll('.wrap .stage svg g.item')];
    const r = items[items.length - 1].querySelector('.halo').getBoundingClientRect();
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
  })()`);
  await clickAt(switchPt);
  await waitFor('!!document.querySelector(".wrap aside.card .circuitbox .cbmeta") && !!document.querySelector(".wrap .stage svg .handle.rot") && !!document.querySelector(".wrap .selbar") && document.querySelectorAll(".wrap .stage svg path.carc").length >= 1', 'symbol card with circuit summary, rotation handle, mini-bar and switch↔light arc');

  // Edit note directly from Plan card: it stays on the point (the list shows it), never written on the plan (ADR 0040)
  await page.evaluate(`(() => {
    const inp = document.querySelector('.wrap aside.card input[placeholder*=lave]');
    inp.value = 'Entrée';
    inp.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await waitFor('document.querySelector(".wrap aside.card input[placeholder*=lave]")?.value === "Entrée" && !document.querySelector(".wrap .stage svg text.notetext") && ![...document.querySelectorAll(".wrap .stage svg text")].some((t) => t.textContent === "Entrée")', 'note edited from Plan card, kept off the plan');

  // Highlight circuit via eye button in card
  await click(`(() => { const b = document.querySelector('.wrap aside.card .circuitbox .eyebtn'); if (!b) return false; b.click(); return true; })()`, 'highlight circuit from card');
  await waitFor('!!document.querySelector(".wrap .modepill.hlpill") && document.querySelectorAll(".wrap .stage svg g.item.hl").length >= 3', 'circuit highlight pill and highlighted items');
  await click(`(() => { const b = document.querySelector('.wrap .modepill.hlpill button'); if (!b) return false; b.click(); return true; })()`, 'clear circuit highlight');
  await waitFor('!document.querySelector(".wrap .modepill.hlpill")', 'circuit highlight cleared');

  // A Plan button reached from the keyboard keeps its keys: Space presses it, Delete spares the chosen symbol.
  await focusByKeyboard('.wrap footer.status .help');
  await pressSpace();
  await waitFor('!!document.querySelector(".wrap footer.status .bubble")', 'Plan help opened with Space');
  await pressSpace();
  await waitFor('!document.querySelector(".wrap footer.status .bubble")', 'Plan help closed with Space');
  await pressKey('Delete', 'Delete', 46);
  await sleep(200);
  if (await page.evaluate('document.querySelectorAll(".wrap .stage svg g.item").length') !== 3) throw new Error('Delete on a focused button removed the chosen symbol');
  await page.evaluate('document.activeElement?.blur()');

  // Print scale button and sheet preview rectangle: the frame is shown by default, the sheet menu hides and shows it.
  await waitFor('!!document.querySelector(".wrap footer.status .scalebtn")', 'print scale indicator in Plan status bar');
  await waitFor('!!document.querySelector(".wrap .stage svg rect.sheetframe")', 'print sheet preview frame on canvas by default');
  await click(`(() => { const b = document.querySelector('.wrap footer.status .scalebtn'); if (!b) return false; b.click(); return true; })()`, 'sheet menu');
  await click(`(() => { const b = document.querySelector('.wrap footer.status .sheetshow'); if (!b) return false; b.click(); return true; })()`, 'hide sheet preview');
  await waitFor('!document.querySelector(".wrap .stage svg rect.sheetframe")', 'print sheet preview frame hidden');
  await click(`(() => { const b = document.querySelector('.wrap footer.status .sheetshow'); if (!b) return false; b.click(); return true; })()`, 'show sheet preview again');
  await waitFor('!!document.querySelector(".wrap .stage svg rect.sheetframe")', 'print sheet preview frame back on canvas');


  // Plan minimap appears when zoomed in
  await click(`(() => { const b = document.querySelector('.wrap footer.status .zoom button[aria-label="Zoomer"]'); if (!b) return false; for (let i = 0; i < 8; i++) b.click(); return true; })()`, 'zoom in on Plan for minimap');
  await waitFor('!!document.querySelector(".wrap .stage .minimap svg .visible")', 'Plan minimap visible when zoomed in');
  await sleep(300);
  await minimapWhileMoving('.wrap .stage', '.wrap .stage > svg', `!!document.querySelector('.wrap .stage svg g.world')?.style.transform`, 'Plan minimap');
  await click(`(() => { const b = document.querySelector('.wrap footer.status .zoom button:last-child'); if (!b) return false; b.click(); return true; })()`, 'fit Plan');

  // Add second floor and toggle ghost floor overlay
  await click(`(() => { const b = document.querySelector('.wrap .bar .floorbtn'); if (!b) return false; b.click(); return true; })()`, 'level list again');
  await click(`(() => { const b = document.querySelector('.wrap .bar .addfloor'); if (!b) return false; b.click(); return true; })()`, 'open add floor panel');
  await waitFor('!!document.querySelector(".wrap .panel button.primary")', 'add floor form');
  await click(`(() => { const b = document.querySelector('.wrap .panel button.primary'); if (!b) return false; b.click(); return true; })()`, 'create second floor');
  await waitFor('document.querySelector(".wrap .bar .floorbtn")?.textContent.trim() === "Étage"', 'second floor shown');
  // Page Down goes one level down, Page Up back up.
  for (const [k, code, name] of [['PageDown', 34, 'Rez-de-chaussée'], ['PageUp', 33, 'Étage']]) {
    await page.evaluate('document.activeElement?.blur()');
    await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code: k, windowsVirtualKeyCode: code });
    await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code: k, windowsVirtualKeyCode: code });
    await waitFor(`document.querySelector(".wrap .bar .floorbtn")?.textContent.trim() === "${name}"`, `${k} shows ${name}`);
    // The column folds by itself on a drawn level with nothing left to place; its named rail stays.
    await waitFor(`(() => { const l = document.querySelector('.wrap aside.list'); const drawn = !!document.querySelector('.wrap .stage svg line.wall, .wrap .stage svg g.item'); return l.classList.contains('folded') === (drawn && !l.querySelector('.rail .badge')) && l.querySelectorAll('.rail .famname').length === 4; })()`, `column on ${name}`);
  }
  await click(`(() => { const b = document.querySelector('.wrap .bar .floorbtn'); if (!b) return false; b.click(); return true; })()`, 'level list with two levels');
  await waitFor('[...document.querySelectorAll(".wrap .bar .floorpick .floorname")].map((x) => x.textContent).join() === "Étage,Rez-de-chaussée"', 'levels listed from top to bottom');
  // Renaming and removing happen in the line of the level; a level that holds something asks first, and comes back.
  const names = '[...document.querySelectorAll(".wrap .bar .floorpick .floorname")].map((x) => x.textContent).join()';
  await click(`(() => { const b = document.querySelector('.wrap .barmenu [data-edit]'); if (!b) return false; b.click(); return true; })()`, 'renaming the upper level');
  await waitFor('document.activeElement?.matches(".floorrow.edit input")', 'its name, ready to type');
  await page.send('Input.insertText', { text: 'Combles' });
  await click(`(() => { const b = document.querySelector('.wrap .floorrow.edit [type=submit]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'its new name');
  await waitFor(`${names} === "Combles,Rez-de-chaussée"`, 'the level renamed, the list still open');
  await click(`(() => { const b = document.querySelectorAll('.wrap .barmenu [data-remove]')[1]; if (!b) return false; b.click(); return true; })()`, 'removing the ground floor');
  await waitFor(`!!document.querySelector('.wrap .floorrow.ask') && ${names} === "Combles"`, 'what goes away, said first');
  await click(`(() => { const b = document.querySelector('.wrap .floorrow.ask .do'); if (!b) return false; b.click(); return true; })()`, 'yes, remove it');
  await waitFor('!document.querySelector(".wrap .barmenu") && document.querySelector(".wrap .toast")?.textContent.includes("supprimé") && !!document.querySelector(".wrap .toast button")', 'the level removed, with « Annuler »');
  await click(`(() => { const b = document.querySelector('.wrap .toast button'); if (!b) return false; b.click(); return true; })()`, 'bringing it back');
  await click(`(() => { const b = document.querySelector('.wrap .bar .floorbtn'); if (!b) return false; b.click(); return true; })()`, 'the list after undoing');
  await waitFor(`${names} === "Combles,Rez-de-chaussée"`, 'the level back in its place');
  await click(`(() => { const b = document.querySelector('.wrap .bar .viewbtn'); if (!b) return false; b.click(); return true; })()`, 'view menu for the other level');
  await click(`(() => { const s = document.querySelector('.wrap .bar .ghostpick'); if (!s || s.options.length !== 2) return false; s.value = s.options[1].value; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`, 'enable ghost floor layer');
  await waitFor('document.querySelectorAll(".wrap .stage svg g.ghostfloor line.gwall").length >= 1', 'ghost floor walls visible under upstairs level');

  await click(`(() => { const b = document.querySelector('button[aria-label="Dossier"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'Dossier');
  await waitFor('document.querySelectorAll(".wrap .pages svg.page").length > 0', 'the dossier pages');
  await waitFor('location.pathname === "/dossier"', 'dossier path route');

  // Le contenu du dossier (docs/04-ux.md, « Écran Dossier ») : une partie facultative s'ajoute et se montre, une ligne mène à sa
  // feuille, le compte suit le défilement, les étiquettes sortent seules.
  const read = `Number(document.querySelector('.wrap .foot .count').textContent.match(/\\d+/)[0])`;
  const firstSheets = await page.evaluate('document.querySelectorAll(".pages svg.page").length');
  await click(`(() => { document.querySelector('[data-switch=labels]').click(); return true; })()`, 'the board and its labels');
  await waitFor(`document.querySelectorAll('.pages svg.page').length > ${firstSheets} && ${read} > ${firstSheets} && !!document.querySelector('.toc .here [data-part=boards]')`, 'the board sheet, shown at once');
  await page.evaluate(`window.__pdf = []; window.__blob = URL.createObjectURL; URL.createObjectURL = (b) => { b.text().then((t) => window.__pdf.push(t)); return window.__blob.call(URL, b); }`);
  await click(`(() => { const b = document.querySelector('.toc .only'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'the labels alone');
  await waitFor('window.__pdf.length === 1', 'the PDF of the labels');
  const alone = await page.evaluate(`[window.__pdf[0].startsWith('%PDF-1.4'), window.__pdf[0].match(/\\/Count (\\d+)/)[1]].join()`);
  if (alone !== 'true,1') throw new Error(`the labels alone: ${alone}`);
  await page.evaluate('URL.createObjectURL = window.__blob');
  await click(`(() => { document.querySelector('.toc [data-part=list]').click(); return true; })()`, 'the list of circuits');
  await waitFor(`!!document.querySelector('.toc .here [data-part=list]') && ${read} > 1`, 'the list of circuits, and its page number');
  await click(`(() => { document.querySelector('.toc [data-part=diagram]').click(); return true; })()`, 'back to the diagram');
  await waitFor(`${read} === 1`, 'the first page');
  await click(`(() => { document.querySelector('[data-switch=labels]').click(); return true; })()`, 'the board left out');
  await waitFor(`document.querySelectorAll('.pages svg.page').length === ${firstSheets}`, 'the dossier without the board');

  // Images 3D à la fin du dossier (docs/adr/0054-images-3d-dans-le-dossier.md) : décochées au départ, dessinées à la demande.
  const picturesBox = `document.querySelector('[data-switch=pictures]')`;
  await waitFor(`!!${picturesBox}`, 'the 3D pictures switch');
  if (await page.evaluate(`${picturesBox}.disabled`)) {
    console.log('3D pictures not checked: this browser has no WebGL 2.');
  } else {
    const sheets = await page.evaluate('document.querySelectorAll(".pages svg.page").length');
    if (await page.evaluate(`${picturesBox}.getAttribute('aria-checked') === 'true'`)) throw new Error('the 3D pictures are asked for from the start');
    await click(`(() => { ${picturesBox}.click(); return true; })()`, 'ask for the 3D pictures');
    // Le toast annonce le travail et reste là quand on change d'étape.
    await waitFor(`!!document.querySelector('.album progress')`, 'the progress of the 3D pictures');
    await click(`(() => { document.querySelectorAll('nav.steps button')[1].click(); return true; })()`, 'leave the dossier meanwhile');
    await waitFor(`!!document.querySelector('.album') && !document.querySelector('.pages')`, 'the progress on another step');
    // Par « Précédent » : la suite du parcours compte sur l'historique.
    await page.evaluate('history.back()');
    await waitFor(`document.querySelectorAll('.pages svg.page').length > ${sheets} && !!document.querySelector('.pages svg.page:last-child image')`, 'the 3D pictures at the end of the dossier');
    if (await page.evaluate(`document.querySelector('.pages svg.page:last-child').textContent.includes('Signature')`)) throw new Error('a 3D picture page asks for a signature');
    await click(`(() => { ${picturesBox}.click(); return true; })()`, 'leave the 3D pictures out');
    await waitFor(`document.querySelectorAll('.pages svg.page').length === ${sheets}`, 'the dossier as before');
  }

  // Lot B — Path routes, Back/Forward, view memory across steps/levels, reload and forged-route fallback.
  await page.evaluate('history.back()');
  await waitFor('location.pathname === "/plan" && location.search.startsWith("?niveau=") && !!document.querySelector(".wrap .stage svg")', 'Back returns to Plan with floor query');
  const planPath = await page.evaluate('location.pathname + location.search');
  // Zoom in on Plan (2nd floor) and remember its exact viewBox, then verify floor-to-floor memory too.
  await click(`(() => { const b = document.querySelector('.wrap footer.status .zoom button[aria-label="Zoomer"]'); if (!b) return false; for (let i = 0; i < 4; i++) b.click(); return true; })()`, 'zoom in on Plan before leaving');
  await sleep(150);
  const planVb = await page.evaluate('document.querySelector(".wrap .stage svg").getAttribute("viewBox")');

  // Go to Installation (Schema), clear selection so Plan returns to the last visited floor, zoom in and remember transform.
  await click(`(() => { const b = [...document.querySelectorAll('nav.steps button')].find((x) => x.textContent.trim().startsWith('Installation')); if (!b) return false; b.click(); return true; })()`, 'Installation step');
  await waitFor('!!document.querySelector(".viewbar .seg button")', 'Installation view switcher');
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[0]; if (!b) return false; b.click(); return true; })()`, 'Schema view');
  await waitFor('location.pathname === "/installation" && !!document.querySelector("section.canvas .sheet")', 'Schema path route');
  await page.evaluate(`document.querySelector('aside.panel .close')?.click()`);
  await click(`(() => { const b = document.querySelector('footer.status .zoom button[aria-label="Zoomer"]'); if (!b) return false; for (let i = 0; i < 3; i++) b.click(); return true; })()`, 'zoom in on Schema');
  await sleep(320);
  const schemaTf = await page.evaluate('document.querySelector("section.canvas .sheet").style.transform');

  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[1]; if (!b) return false; b.click(); return true; })()`, 'List view for route');
  await waitFor('location.pathname === "/installation/liste" && !!document.querySelector("table")', 'List path route');
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[2]; if (!b) return false; b.click(); return true; })()`, 'Board view for route');
  await waitFor('location.pathname === "/installation/tableau" && !!document.querySelector(".boards")', 'Board path route');

  // Return to Plan: restores the last visited floor and its exact remembered camera!
  await click(`(() => { const b = [...document.querySelectorAll('nav.steps button')].find((x) => x.textContent.trim().startsWith('Plan')); if (!b) return false; b.click(); return true; })()`, 'Plan step to verify remembered camera');
  await waitFor(`location.pathname + location.search === ${JSON.stringify(planPath)} && !!document.querySelector(".wrap .stage svg")`, 'Plan restored on same floor');
  await sleep(200);
  const planVbBack = await page.evaluate('document.querySelector(".wrap .stage svg").getAttribute("viewBox")');
  if (planVbBack.split(' ').some((v, i) => Math.abs(v - planVb.split(' ')[i]) > 0.01)) throw new Error(`Plan camera not preserved: ${planVb} → ${planVbBack}`);

  // Browser Back walks through Board → List → Schema, and Schema restores its remembered camera!
  await page.evaluate('history.back()');
  await waitFor('location.pathname === "/installation/tableau" && !!document.querySelector(".boards")', 'Back to Board');
  await page.evaluate('history.back()');
  await waitFor('location.pathname === "/installation/liste" && !!document.querySelector("table")', 'Back to List');
  await page.evaluate('history.back()');
  await waitFor('location.pathname === "/installation" && !!document.querySelector("section.canvas .sheet")', 'Back to Schema');
  const schemaTfBack = await page.evaluate('document.querySelector("section.canvas .sheet").style.transform');
  if (schemaTfBack !== schemaTf) throw new Error(`Schema camera not preserved: ${schemaTf} → ${schemaTfBack}`);

  // Browser Forward moves back to List, and a full page reload reopens directly on List.
  await page.evaluate('history.forward()');
  await waitFor('location.pathname === "/installation/liste" && !!document.querySelector("table")', 'Forward to List');
  await page.send('Page.reload');
  await waitFor('location.pathname === "/installation/liste" && !!document.querySelector("table") && !document.querySelector(".splash")', 'reload restores current route');

  // Unknown or forged path falls back safely to Home without error.
  await page.evaluate(`history.pushState(null, '', '/inconnu/../../etc/passwd'); dispatchEvent(new PopStateEvent('popstate'))`);
  await waitFor('location.pathname === "/" && !!document.querySelector(".home")', 'forged path redirects cleanly to Home');

  // Several projects on the web (docs/adr/0046-plusieurs-projets-sur-le-web.md): the first one is a row; a second
  // one starts without replacing it, and both are still there after a reload. List or cards, the choice is kept.
  const cards = 'document.querySelectorAll(".projects .collection.cards .card").length';
  const projectRows = 'document.querySelectorAll(".projects .collection:not(.cards) .row").length';
  await waitFor(`${projectRows} === 1`, 'the first project as a row');
  await click(`(() => { const b = document.querySelector('.projects .topbar button.primary'); if (!b) return false; b.click(); return true; })()`, 'second new project');
  await click(`(() => { const b = document.querySelector('button[aria-label="Installation"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'Installation of the second project');
  await waitFor('!!document.querySelector(".viewbar .seg button")', 'the second project Installation');
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[0]; if (!b) return false; b.click(); return true; })()`, 'Schema view of the second project');
  await waitFor('!!document.querySelector(".first button.primary")', 'the second project starting empty');
  // The assistant is there from the start, alone: nothing to verify yet, so no tabs.
  await click(`(() => { const b = document.querySelector('[data-ai-toggle]'); if (!b) return false; b.click(); return true; })()`, 'the assistant on an empty project');
  await waitFor('!!document.querySelector("aside.panel #ai-question") && !document.querySelector("aside.panel .tabs")', 'the assistant without tabs');
  await click(`(() => { document.querySelector('aside.panel .close').click(); return true; })()`, 'closing the assistant');
  await waitFor('!document.querySelector("aside.panel") && !!document.activeElement?.matches("[data-ai-toggle]")', 'the assistant closed, focus on its button');
  await click(`(() => { const b = document.querySelector('.first button.primary'); if (!b) return false; b.click(); return true; })()`, 'add a circuit to the second project');
  await waitFor('!document.querySelector(".first")', 'the second project circuit');
  await sleep(900); // the browser keeps a change 400 ms after it
  await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/` });
  await waitFor(`${projectRows} === 2 && !document.querySelector(".splash")`, 'both projects kept after a reload');
  await click(`(() => { const b = document.querySelectorAll('.projects .layout button')[1]; if (!b) return false; b.click(); return true; })()`, 'cards layout');
  await waitFor(`${cards} === 2`, 'both projects as cards');
  await page.send('Page.reload');
  await waitFor(`${cards} === 2 && !document.querySelector(".splash")`, 'the cards layout kept after a reload');
  await click(`(() => { const b = document.querySelectorAll('.projects .layout button')[0]; if (!b) return false; b.click(); return true; })()`, 'back to the list');

  // Several elements chosen together (Ctrl + click, Cmd + click on macOS), on the example project (never kept): both are
  // marked and listed, dragging one takes both in one step, one undo puts them back, Delete removes both.
  // « Apprendre » : chaque étape et chaque mot se montre sur une vraie feuille de l'exemple, sans toucher au projet.
  await click(`(() => { const b = [...document.querySelectorAll('.home nav button')].find((x) => x.textContent.trim() === 'Apprendre'); if (!b) return false; b.click(); return true; })()`, 'Learning section');
  await waitFor('!!document.querySelector(".looks svg[data-sheet=diagram] text")', 'the example diagram in the learning section');
  const looks = `[...document.querySelectorAll('.looks > svg')].map((s) => s.dataset.sheet + (s.querySelector('.mark') ? '+' : '')).join(' ')`;
  // Le cadre est dans la partie visible de sa feuille, une fois la vue arrivée.
  const framed = `[...document.querySelectorAll('.looks > svg')].every((s) => { const m = s.querySelector('.mark'); if (!m) return true; const a = m.getBoundingClientRect(), b = s.getBoundingClientRect(); return a.width > 20 && a.left >= b.left - 1 && a.top >= b.top - 1 && a.right <= b.right + 1 && a.bottom <= b.bottom + 1; })`;
  const learned = [await page.evaluate(looks)];
  for (let i = 0; i < 7; i++) {
    await click('(() => { const b = document.querySelectorAll(".moves button")[1]; if (!b || b.disabled) return false; b.click(); return true; })()', 'the next step');
    await waitFor(framed, 'the frame of a step in view');
    learned.push(await page.evaluate(looks));
  }
  if (learned.join(', ') !== 'diagram, diagram+, plan, diagram+ plan+, diagram+, diagram+, diagram+, boards') failures.push('Learning steps show the wrong sheets: ' + learned.join(', '));
  if (await page.evaluate('document.querySelectorAll(".said .words li").length !== 6 || !document.querySelectorAll(".moves button")[1].disabled')) failures.push('The learning steps do not end on the check of the board');
  await click('(() => { const b = document.querySelectorAll(".home [role=tab]")[1]; b.click(); return !!b; })()', 'the words');
  await click('(() => { const b = document.querySelector("[data-key=unifilaire]"); b?.focus(); return !!b; })()', 'the first word');
  for (let i = 0; i < 7; i++) await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'ArrowDown', code: 'ArrowDown' });
  await waitFor(`document.activeElement?.dataset.key === 'differential' && document.querySelector('.words h2').textContent === 'Différentiel' && ${framed}`, 'the arrow keys through the words');
  // « RGIE » : toutes les règles par thème, un thème, une recherche sans accent qui repart de toutes les règles ; puis les
  // nouveautés, le règlement d'abord.
  await click(`(() => { const b = [...document.querySelectorAll('.home nav button')].find((x) => x.textContent.trim().startsWith('RGIE')); if (!b) return false; b.click(); return true; })()`, 'RGIE section');
  await waitFor('!!document.querySelector("[data-key], article")', 'the RGIE section open');
  await click('(() => { const b = document.querySelectorAll(".home [role=tab]")[0]; b.click(); return !!b; })()', 'the rules');
  const ruleRows = 'document.querySelectorAll(".rules li").length';
  await waitFor(`${ruleRows} > 20 && document.querySelectorAll('.rules section').length === 7`, 'the rules by theme');
  const ruleCount = await page.evaluate(`[${ruleRows}, ...[...document.querySelectorAll('[data-key] .count')].map((e) => Number(e.textContent))]`);
  if (ruleCount[0] !== ruleCount[1] || ruleCount.slice(2).reduce((a, b) => a + b, 0) !== ruleCount[0]) failures.push('The themes do not hold every rule once: ' + ruleCount.join(', '));
  await click('(() => { const b = document.querySelector("[data-key=bathroom]"); b?.click(); return !!b; })()', 'a theme');
  await waitFor('document.querySelectorAll(".rules section").length === 1', 'one theme alone');
  await page.evaluate('document.querySelector(".home input[type=search]").focus()');
  await page.send('Input.insertText', { text: 'eclairage' });
  await waitFor(`${ruleRows} > 0 && document.querySelector('[data-key=all]').getAttribute('aria-current') === 'true' && [...document.querySelectorAll('.rules li')].every((l) => l.textContent.toLowerCase().includes('éclairage'))`, 'the search through every rule');
  await click('(() => { const b = document.querySelectorAll(".home [role=tab]")[1]; b.click(); return !!b; })()', 'the news');
  await waitFor(`document.querySelector('article h2')?.textContent === 'Plus de scellé sur les différentiels' && document.querySelector('article a')?.href.startsWith('https://www.ejustice.just.fgov.be/')`, 'the latest change of the regulation');
  await click(`(() => { const b = [...document.querySelectorAll('.home nav button, .home aside button')].find((x) => x.textContent.trim() === 'Modèles'); if (!b) return false; b.click(); return true; })()`, 'Templates section');
  await click(`(() => { const b = [...document.querySelectorAll('button, [role=button]')].find((x) => x.textContent.includes("Projet d'exemple")); if (!b) return false; b.click(); return true; })()`, 'the example project');
  await click(`(() => { const b = document.querySelector('[data-use]'); if (!b) return false; b.click(); return true; })()`, 'opening the example');
  await waitFor('location.pathname === "/installation" && document.querySelectorAll("svg.screen rect.hit[data-t=point]").length > 10', 'the example diagram');
  // A large diagram opens at a readable size on the meter; "Tout voir" shows it to its last circuit.
  const schemaZoom = 'Number(document.querySelector("footer.status .zoom button:nth-child(2)")?.textContent.replace(/\\D/g, ""))';
  const inCanvas = (selector) => `(() => { const el = [...document.querySelectorAll(${JSON.stringify(selector)})].pop(), a = document.querySelector('section.canvas').getBoundingClientRect(), r = el?.getBoundingClientRect(); return !!r && r.left >= a.left && r.top >= a.top && r.right <= a.right && r.bottom <= a.bottom; })()`;
  await waitFor(`${schemaZoom} === 75 && ${inCanvas('svg.screen rect.hit[data-t=meter]')}`, 'the example open at a readable size on its meter');
  await click(`(() => { const b = document.querySelector('footer.status .zoom button:last-child'); if (!b) return false; b.click(); return true; })()`, 'Tout voir');
  await waitFor(`(() => { const a = document.querySelector('section.canvas').getBoundingClientRect(); return [...document.querySelectorAll('svg.screen rect.hit')].every((h) => { const r = h.getBoundingClientRect(); return r.left >= a.left && r.top >= a.top && r.right <= a.right && r.bottom <= a.bottom; }); })()`, 'the whole example on screen');
  await click(`(() => { const b = document.querySelector('footer.status .zoom button:nth-child(2)'); if (!b) return false; b.click(); return true; })()`, 'back to 100 %');
  await sleep(600);
  const pair = await page.evaluate(`(() => {
    const area = document.querySelector('section.canvas').getBoundingClientRect();
    const hits = [...document.querySelectorAll('svg.screen rect.hit[data-t="point"]')].map((h) => { const r = h.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })
      .filter((p) => p.x > area.left + 40 && p.x < area.left + area.width - 400 && p.y > area.top + 60 && p.y < area.bottom - 120);
    const a = hits[0], bs = a ? hits.filter((p) => Math.abs(p.x - a.x) > 60) : [];
    return a && bs.length ? { a, bs } : null;
  })()`);
  if (!pair) throw new Error('No two elements of different circuits on screen in the example');
  const pickMod = process.platform === 'darwin' ? 4 : 2; // Meta on macOS, Ctrl elsewhere
  const press = async (pt, modifiers = 0) => {
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: pt.x, y: pt.y, modifiers });
    await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: pt.x, y: pt.y, button: 'left', clickCount: 1, modifiers });
    await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pt.x, y: pt.y, button: 'left', clickCount: 1, modifiers });
  };
  const rows = 'JSON.stringify([...document.querySelectorAll("aside.panel .r.nav .val")].map((x) => x.textContent.trim()))';
  // Two elements on different branches: an element and the box before it share one (the example's heaters), so the
  // next candidate is tried after Escape.
  let before = null;
  for (const b of pair.bs.slice(0, 6)) {
    await press(pair.a);
    await press(b, pickMod);
    await waitFor('document.querySelector("aside.panel h2")?.textContent.trim() === "2 éléments choisis" && document.querySelectorAll("svg.screen rect.selbox").length === 2', 'two elements chosen together');
    const r = await page.evaluate(rows);
    if (JSON.parse(r)[0] !== JSON.parse(r)[1]) { before = r; pair.b = b; break; }
    await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
    await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
    await sleep(200);
  }
  if (!before) throw new Error('No two chosen elements on different branches in the example');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: pair.a.x, y: pair.a.y });
  await page.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: pair.a.x, y: pair.a.y, button: 'left', clickCount: 1 });
  for (let k = 1; k <= 12; k++) {
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: pair.a.x + (pair.b.x - pair.a.x) * k / 12, y: pair.a.y + (pair.b.y - pair.a.y) * k / 12, button: 'left', buttons: 1 });
    await sleep(30);
  }
  await waitFor('[...document.querySelectorAll("div.card[aria-hidden]")].some((x) => / éléments/.test(x.textContent))', 'the drag card naming the lot');
  await page.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pair.b.x, y: pair.b.y, button: 'left', clickCount: 1 });
  await waitFor(`document.body.innerText.includes("éléments déplacés ensemble") && (() => { const r = ${rows}; const v = JSON.parse(r); return v.length === 2 && v[0] === v[1]; })()`, 'both elements moved onto one branch');
  await click(`(() => { const b = [...document.querySelectorAll('.toast button')].find((x) => x.textContent.trim() === 'Annuler'); if (!b) return false; b.click(); return true; })()`, 'undo the move of the lot');
  await waitFor(`${rows} === ${JSON.stringify(before)}`, 'one undo putting both back');
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Delete', code: 'Delete', windowsVirtualKeyCode: 46 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Delete', code: 'Delete', windowsVirtualKeyCode: 46 });
  // No message after a deletion (15 December 2026): both elements are simply gone from the diagram.
  await waitFor(`document.querySelectorAll("svg.screen rect.selbox").length === 0 && !document.querySelector(".toast")`, 'Delete removing both');

  // Breakers and sections corrected together: what will change is listed, one undo puts everything back.
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[1]; if (!b) return false; b.click(); return true; })()`, 'the circuit list of the example');
  await waitFor('document.querySelectorAll("tr.row").length > 5', 'the circuits of the example');
  const ratings = 'JSON.stringify([...document.querySelectorAll("tr.row")].map((x) => [x.querySelector("select[data-c=\\"1\\"]").value, x.querySelector("select[data-c=\\"2\\"]").value]))';
  for (const name of ['Four', 'Chauffe-eau']) {
    await click(`(() => { const s = [...document.querySelectorAll('tr.row')].find((x) => x.querySelector('input').value === '${name}')?.querySelector('select[data-c="2"]'); if (!s) return false; s.value = '15'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`, `${name} on 1.5 mm²`);
    await waitFor(`!![...document.querySelectorAll('tr.row')].find((x) => x.querySelector('input').value === '${name}')?.querySelector('.cell.bad')`, `${name} at fault`);
  }
  const wrong = await page.evaluate(ratings);
  await openChecks('the verification of the example');
  // The oven has a socket: its section alone goes back up. The boiler has none: its breaker goes down.
  await waitFor('[...document.querySelectorAll("aside.panel .all li")].map((x) => x.textContent).join() === "B1,5 mm² → 2,5 mm²,C20 A → 16 A"', 'what the grouped correction will change');
  await click(`(() => { document.querySelector('aside.panel .all button').click(); return true; })()`, 'applying the corrections together');
  await waitFor('!document.querySelector("tr.row .cell.bad") && !document.querySelector("aside.panel .all") && !!document.querySelector(".toast button")', 'everything corrected at once');
  await click(`(() => { document.querySelector('.toast button').click(); return true; })()`, 'undoing the grouped correction');
  await waitFor(`${ratings} === ${JSON.stringify(wrong)}`, 'one undo putting every rating back');

  // From a finding to the user's AI and back: the question is ready, the answer is read, ticked and applied in one step.
  await waitFor('!!document.querySelector("aside.panel .item.on")', 'the findings back after the undo');
  await click(`(() => { const b = [...document.querySelectorAll('aside.panel .item.on .acts button')].find((x) => x.textContent.trim() === 'Demander à mon IA'); if (!b) return false; b.click(); return true; })()`, 'asking the AI about a finding');
  await waitFor('/^Circuit [BC] : /.test(document.querySelector("#ai-question")?.value ?? "") && document.querySelectorAll("aside.panel").length === 1 && !!document.activeElement?.matches(".tabs [aria-pressed=true]")', 'the question about this circuit, focus on the tab');
  const aiAnswer = 'Voici.\n```unifil\n{"unifil": 1, "changes": [{"why": "Des prises.", "before": {"section_x10": 15}, "command": {"type": "set_section", "circuit": 10, "section_x10": 25}}]}\n```';
  await page.evaluate(`(() => { const a = document.querySelector('#ai-answer'); a.value = ${JSON.stringify(aiAnswer)}; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  const aiButton = (label) => `(() => { const b = [...document.querySelectorAll('aside.panel button')].find((x) => x.textContent.trim() === '${label}'); if (!b || b.disabled) return false; b.click(); return true; })()`;
  await waitFor(aiButton('Lire la réponse'), 'reading the answer');
  await waitFor('document.querySelectorAll("aside.panel .changes input:checked").length === 1', 'one change ready and ticked');
  if (await page.evaluate(`${ratings} !== ${JSON.stringify(wrong)}`)) throw new Error('Reading the answer changed the project');
  await click(aiButton('Vérification'), 'back to the verification');
  await waitFor('!!document.querySelector("aside.panel .item.on")', 'the verification tab');
  await click(aiButton('Assistant IA'), 'the assistant tab again');
  await waitFor('document.querySelectorAll("aside.panel .changes input:checked").length === 1', 'the review kept between the tabs');
  await click(aiButton('Appliquer 1 changement(s)'), 'applying the change');
  await waitFor('!!document.querySelector("aside.panel .done") && document.querySelectorAll("tr.row .cell.bad").length === 1', 'the oven corrected, the boiler still at fault');
  await click(`(() => { document.querySelector('aside.panel .close').click(); return true; })()`, 'closing the assistant');
  await waitFor('!document.querySelector("aside.panel")', 'no settings opened in its place');
  // The view is remembered: back to the diagram for what follows.
  await click(`(() => { const b = document.querySelectorAll('.viewbar .seg button')[0]; if (!b) return false; b.click(); return true; })()`, 'back to the diagram');
  await waitFor('location.pathname === "/installation"', 'the diagram remembered');

  await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/` });
  const settingsButton = '[...document.querySelectorAll("button")].find((x) => x.textContent.trim() === "Réglages")';
  await waitFor(`!!${settingsButton}`, 'the home sections');
  await click(`(() => { ${settingsButton}.click(); return true; })()`, 'Réglages');
  // Mes informations s'enregistrent toutes seules : après une pause, et aussi en quittant la page au milieu de la frappe.
  const saved = 'JSON.parse(localStorage.getItem("unifil-profile") ?? "{}")';
  await waitFor('document.querySelectorAll(".row .value").length === 8', 'the settings on one page');
  await page.evaluate('document.querySelector(".row .value").focus()');
  await page.send('Input.insertText', { text: 'Atelier Essai' });
  await waitFor(`${saved}.responsible === 'Atelier Essai' && /Enregistré/.test(document.querySelector('.home [role=status]').textContent)`, 'the name saved by itself');
  await page.evaluate('document.querySelectorAll(".row .value")[5].focus()');
  await page.send('Input.insertText', { text: '5000 Nam' });
  await waitFor('/5000 Namur/.test(document.querySelector("[role=listbox]:not([hidden])")?.textContent)', 'the localities offered');
  await click('(() => { history.back(); return true; })()', 'leaving in the middle of a word');
  await waitFor(`${saved}.postcode === '5000' && ${saved}.city === 'Nam'`, 'what was being typed, kept');
  await page.evaluate('localStorage.removeItem("unifil-profile")');
  if (!(await page.evaluate('location.pathname === "/"'))) throw new Error('Back did not leave the settings');

  // « À propos » : la responsabilité, la vie privée, et la licence de chaque logiciel tiers.
  await click('(() => { const b = [...document.querySelectorAll(".home nav button")].find((x) => x.textContent.trim() === "À propos"); if (!b) return false; b.click(); return true; })()', 'À propos');
  await waitFor('location.pathname === "/accueil/a-propos" && /Il ne remplace ni/.test(document.querySelector(".about dl")?.textContent) && /Cloudflare/.test(document.querySelector(".about dl").textContent)', 'the liability and privacy texts');
  await focusByKeyboard('[data-licences]');
  await pressSpace();
  await waitFor('document.querySelectorAll("[data-title]").length > 300 && document.activeElement?.matches(".back")', 'every software, with the focus on the way back');
  await click('(() => { const b = [...document.querySelectorAll("[data-title]")].find((x) => x.textContent === "@fontsource-variable/inter"); b?.click(); return !!b; })()', 'one software');
  await waitFor('/SIL OPEN FONT LICENSE/.test(document.querySelector("pre")?.textContent) && document.activeElement?.matches(".back")', 'its licence');
  await pressSpace();
  await waitFor('document.activeElement?.dataset.title?.startsWith("@fontsource-variable/inter")', 'back to the list, on the same software');
  await click('(() => { document.querySelector(".back").click(); return true; })()', 'back to À propos');
  await waitFor('document.activeElement?.matches("[data-licences]")', 'the focus back on the link');

  // The start-up animation fits in the 850 ms its screen already lasts; the text of a slow start alone comes later.
  await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/` });
  await waitFor('document.querySelectorAll(".splash .light").length === 5 && !document.querySelector(".splash.leaving")', 'the start-up screen');
  const last = await page.evaluate('Math.max(...document.getAnimations().filter((a) => a.effect.target?.closest(".splash") && !a.effect.target.matches(".status")).map((a) => a.effect.getComputedTiming().endTime))');
  if (!(last > 0 && last <= 850)) throw new Error('The start-up animation lasts ' + last + ' ms');

  // A diagram that grows never shrinks below a readable size, and the circuit just added stays on screen.
  await waitFor(`!!${settingsButton} && !document.querySelector(".splash")`, 'the home page again');
  await click(`(() => { const b = [...document.querySelectorAll('button')].find((x) => x.textContent.replace(/\\s+/g, ' ').trim().includes('Nouveau projet')); if (!b || b.disabled) return false; b.click(); return true; })()`, 'another new project');
  await waitFor('!!document.querySelector(".end button.primary")', 'its project step');
  await click(`(() => { const b = document.querySelector('.end button.primary'); if (!b) return false; b.click(); return true; })()`, 'its installation');
  await waitFor('!!document.querySelector(".first button.primary")', 'its empty installation');
  await click(`(() => { const b = document.querySelector('.first button.primary'); if (!b) return false; b.click(); return true; })()`, 'its first circuit');
  const circuits = '[...new Set([...document.querySelectorAll("svg.screen rect.hit[data-t=circuit]")].map((h) => h.dataset.id))].length';
  await waitFor(`${circuits} === 1`, 'its first circuit drawn');
  for (let n = 2; n <= 16; n += 1) {
    await page.evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'd', code: 'KeyD', ${process.platform === 'darwin' ? 'metaKey' : 'ctrlKey'}: true, bubbles: true, cancelable: true }))`);
    await waitFor(`${circuits} === ${n}`, `circuit ${n}`);
    await sleep(300);
    const zoom = await page.evaluate(schemaZoom), seen = await page.evaluate(inCanvas('svg.screen rect.selbox'));
    if (zoom < 75 || !seen) throw new Error(`After circuit ${n}: zoom ${zoom} %, new circuit ${seen ? '' : 'not '}on screen`);
  }

  await projectsJourney({ page, waitFor, click, url: `http://127.0.0.1:${port}/` });
  await trashJourney({ page, waitFor, click, url: `http://127.0.0.1:${port}/` });
  await templatesJourney({ page, waitFor, click, url: `http://127.0.0.1:${port}/` });

  // Trying out the installation, on the board of the example project.
  await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/accueil/modeles` });
  await waitFor('!!document.querySelector("[data-use]")', 'the templates');
  await click('(() => { document.querySelector("[data-use]").click(); return true; })()', 'the example project');
  await waitFor('document.querySelectorAll("svg.screen rect.hit").length > 2', 'its diagram');
  await click('(() => { document.querySelectorAll(".viewbar .seg button")[2].click(); return true; })()', 'its board');
  await waitFor('!!document.querySelector("[data-board]")', 'its board drawn');
  await sleep(700);
  await trialJourney({ page, waitFor, click });

  // The crowded places of its plan: neighbours that are the same share a label, which opens them.
  await click('(() => { document.querySelectorAll("nav.steps button")[2].click(); return true; })()', 'its plan');
  await waitFor('!!document.querySelector(".modeseg") && !!document.querySelector(".wrap .stage svg")', 'its plan drawn');
  const touch = (selector) => page.evaluate(`(() => { const e = document.querySelector(${JSON.stringify(selector)}), r = e?.getBoundingClientRect(); return r && { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`)
    .then(async (p) => { if (!p) throw new Error(`Nothing to press: ${selector}`); for (const type of ['mousePressed', 'mouseReleased']) await page.send('Input.dispatchMouseEvent', { type, ...p, button: 'left', clickCount: 1 }); });
  const planLabels = 'document.querySelectorAll(".stage text.label").length';
  await click(`(() => { document.querySelector('.wrap .zoom button:last-child').click(); return true; })()`, 'the whole plan');
  await waitFor('[...document.querySelectorAll(".stage text.label.many")].some((e) => / ×[3-9]/.test(e.lastChild.textContent))', 'one label for a row of lamps');
  await sleep(300);
  const fewer = await page.evaluate(planLabels);
  await touch('.stage text.label.many');
  await waitFor(`!document.querySelector('.stage text.label.many') && ${planLabels} > ${fewer}`, 'each lamp with its label close up');
  await waitFor('parseInt(document.querySelector(".wrap .zoom output").textContent, 10) >= 190', 'the group opened');

  // A room name goes there and opens its card; the same click again shows the whole level.
  await click(`(() => { document.querySelector('.wrap .zoom button:last-child').click(); return true; })()`, 'the whole plan again');
  await sleep(300);
  await touch('.stage text.room');
  await waitFor('!!document.querySelector(".wrap aside.card input") && parseInt(document.querySelector(".wrap .zoom output").textContent, 10) >= 190', 'close to the room, with its card');
  await sleep(300);
  await touch('.stage text.room.on');
  await waitFor('parseInt(document.querySelector(".wrap .zoom output").textContent, 10) <= 100', 'the whole level after a second click');
  await click('(() => { document.querySelector(".wrap aside.card .close").click(); return true; })()', 'the card closed');

  // The same house in volume, then from inside.
  await houseJourney({ page, waitFor, click });

  // With enlarged text, the mouse still aims at what is under it (diagram, board, plan), and what opens over the page
  // (project menu, guided tour) stays in its place.
  for (const size of [100, 200]) for (const check of [pointerAtTextSize, planPointerAtTextSize, overlaysAtTextSize]) {
    const wrong = await check({ page, waitFor, click, url: `http://127.0.0.1:${port}/`, size });
    if (wrong.length) throw new Error(`Enlarged text puts things out of place:\n${wrong.join('\n')}`);
  }

  if (consoleErrors.length) throw new Error(`Browser console errors:\n${consoleErrors.join('\n')}`);
  console.log('Journey passed: new project → add circuit → adaptive zoom and minimap → undo → plan UX → dossier pages → path routes & view memory.');
} finally {
  await page?.close();
  await browser.close();
  await new Promise((ok) => server.close(ok));
}
