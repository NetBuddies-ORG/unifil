import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch, newPage } from '../../perf/web/cdp.mjs';

if (typeof globalThis.WebSocket === 'undefined') {
  const { spawnSync } = await import('node:child_process');
  const child = spawnSync(process.execPath, ['--experimental-websocket', fileURLToPath(import.meta.url)], { stdio: 'inherit' });
  if (child.error) throw child.error;
  process.exit(child.status ?? 1);
}

const dist = resolve(fileURLToPath(new URL('../dist', import.meta.url)));
const mime = {
  '.css': 'text/css; charset=utf-8',
  '.html': 'text/html; charset=utf-8',
  '.ico': 'image/x-icon',
  '.jpeg': 'image/jpeg',
  '.jpg': 'image/jpeg',
  '.js': 'text/javascript; charset=utf-8',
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
    const body = await readFile(file === dist ? resolve(dist, 'index.html') : file);
    res.writeHead(200, { 'content-type': file === dist ? mime['.html'] : mime[extname(file)] ?? 'application/octet-stream' }).end(body);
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
    } else if (event.method === 'Runtime.consoleAPICalled' && event.params.type === 'error') {
      consoleErrors.push(event.params.args.map((arg) => arg.value ?? arg.description ?? '').join(' '));
    }
  });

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

  const navigation = await page.send('Page.navigate', { url: `http://127.0.0.1:${port}/` });
  if (navigation.errorText || navigation.isDownload) throw new Error(`Could not load the web app: ${JSON.stringify(navigation)}`);
  await waitFor('!!document.querySelector(".projects .topbar")', 'the Projects home');

  await click(`(() => { const b = [...document.querySelectorAll('button')].find((x) => x.textContent.replace(/\\s+/g, ' ').trim().includes('Nouveau projet')); if (!b || b.disabled) return false; b.click(); return true; })()`, 'new project');
  await waitFor('!!document.querySelector("button[aria-label=\\"Installation\\"]")', 'the installation step');
  await waitFor('document.querySelector(".steps.ready .thumb")?.getBoundingClientRect().width > 0', 'the project step highlight');
  await click(`(() => { const b = document.querySelector('button[aria-label="Installation"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'Installation');
  await waitFor('!!document.querySelector(".emptyactions button.primary")', 'the empty installation prompt');

  await click(`(() => { const b = document.querySelector('.emptyactions button.primary'); if (!b) return false; b.click(); return true; })()`, 'add a circuit');
  await waitFor('!document.querySelector(".emptyactions")', 'the first circuit');
  await waitFor('!!document.querySelector("button[aria-label=\\"Annuler\\"]:not(:disabled)")', 'undo becoming available');

  await click(`(() => { const b = document.querySelector('button[aria-label="Zoomer"]'); if (!b) return false; for (let i = 0; i < 16; i++) b.click(); return true; })()`, 'zooming in');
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

  await click(`(() => { const b = document.querySelector('button[aria-label="Dézoomer"]'); if (!b) return false; for (let i = 0; i < 80; i++) b.click(); return true; })()`, 'zooming out to the limit');
  await sleep(300);
  const zoomAtLimit = await page.evaluate('Number(document.querySelector(".zoom button:nth-child(2)")?.textContent.replace(/\\D/g, ""))');
  if (!(zoomAtLimit > 0)) throw new Error(`Zoom has no positive lower bound: ${zoomAtLimit}`);
  await click(`(() => { const b = document.querySelector('button[aria-label="Dézoomer"]'); if (!b) return false; for (let i = 0; i < 5; i++) b.click(); return true; })()`, 'checking the zoom lower bound');
  await sleep(300);
  const zoomAfterExtraSteps = await page.evaluate('Number(document.querySelector(".zoom button:nth-child(2)")?.textContent.replace(/\\D/g, ""))');
  if (zoomAfterExtraSteps !== zoomAtLimit) throw new Error(`Zoom lower bound moved: ${zoomAtLimit} → ${zoomAfterExtraSteps}`);

  await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'undo');
  await waitFor('!!document.querySelector(".emptyactions")', 'undoing the circuit');
  await click(`(() => { const b = document.querySelector('button[aria-label="Dossier"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, 'Dossier');
  await waitFor('document.querySelectorAll(".wrap .pages svg.page").length > 0', 'the dossier pages');

  if (consoleErrors.length) throw new Error(`Browser console errors:\n${consoleErrors.join('\n')}`);
  console.log('Journey passed: new project → add circuit → adaptive zoom and minimap → undo → dossier pages.');
} finally {
  await page?.close();
  await browser.close();
  await new Promise((ok) => server.close(ok));
}