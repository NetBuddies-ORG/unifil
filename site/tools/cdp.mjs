// Client minimal du protocole DevTools de Chromium, sans dépendance : pilote un navigateur déjà installé, sans fenêtre,
// pour photographier l'application locale (capture.mjs) et vérifier le site (check.mjs). Node 24 : fetch et WebSocket intégrés.
import { spawn } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// Edge ou Chrome ; SITE_BROWSER donne un autre chemin.
const BROWSERS = [
  process.env.SITE_BROWSER,
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
  '/usr/bin/chromium',
  '/usr/bin/google-chrome',
].filter(Boolean);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function launch({ profile, width = 1440, height = 900, scale = 2 }) {
  const browser = BROWSERS.find((p) => existsSync(p));
  if (!browser) throw new Error('aucun navigateur Chromium trouvé : donner son chemin dans SITE_BROWSER');
  // Port 0 : le navigateur choisit un port libre et l'écrit dans son profil (`DevToolsActivePort`). On ne se branche
  // donc jamais sur un autre navigateur qui occuperait déjà un port convenu d'avance.
  const proc = spawn(browser, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, `--window-size=${width},${height}`,
    '--hide-scrollbars', '--no-first-run', '--no-default-browser-check', '--disable-extensions', 'about:blank'], { stdio: 'ignore' });
  // Quoi qu'il arrive (erreur, Ctrl+C), le navigateur sans fenêtre ne reste pas ouvert avec son port de débogage.
  const kill = () => { try { proc.kill(); } catch { /* déjà fermé */ } };
  process.once('exit', kill);
  process.once('SIGINT', () => { kill(); process.exit(130); });
  try {
    return await connect(proc, profile, width, height, scale, kill);
  } catch (e) {
    kill();
    throw e;
  }
}

async function connect(proc, profile, width, height, scale, kill) {
  let target = null;
  for (let i = 0; i < 80 && !target; i++) {
    await sleep(250);
    try {
      const port = Number(readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]);
      if (port) target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page');
    } catch { /* pas encore prêt */ }
  }
  if (!target) throw new Error('le navigateur n’a pas démarré');
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = () => rej(new Error('connexion au navigateur refusée')); });
  let next = 1; const waiting = new Map(); const listeners = [];
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && waiting.has(msg.id)) { const { res, rej } = waiting.get(msg.id); waiting.delete(msg.id); msg.error ? rej(new Error(msg.error.message)) : res(msg.result); }
    else for (const l of listeners) l(msg);
  };
  const send = (method, params = {}) => new Promise((res, rej) => { const id = next++; waiting.set(id, { res, rej }); ws.send(JSON.stringify({ id, method, params })); });
  const once = (method) => new Promise((res) => { const l = (msg) => { if (msg.method === method) { listeners.splice(listeners.indexOf(l), 1); res(msg.params); } }; listeners.push(l); });
  await send('Page.enable'); await send('Runtime.enable');
  const errors = [];
  listeners.push((msg) => { if (msg.method === 'Runtime.exceptionThrown') errors.push(msg.params.exceptionDetails.text + ' ' + (msg.params.exceptionDetails.exception?.description ?? '')); });
  const page = {
    errors,
    send,
    /** Reçoit chaque événement du navigateur (`{ method, params }`). */
    on: (listener) => listeners.push(listener),
    size: (w, h, s = scale, mobile = false) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: s, mobile }),
    media: (features) => send('Emulation.setEmulatedMedia', { features }),
    goto: async (url) => { const loaded = once('Page.loadEventFired'); await send('Page.navigate', { url }); await loaded; await sleep(600); },
    eval: async (expression) => {
      const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
      return r.result.value;
    },
    // Clique le premier élément visible dont le libellé (aria-label, title ou texte) est `text`, ou commence par lui.
    click: async (text, tag = 'button') => {
      const ok = await page.eval(`(() => { const want = ${JSON.stringify(text)}; const els = [...document.querySelectorAll(${JSON.stringify(tag)})].filter((e) => e.offsetParent !== null);
        const clean = (s) => (s || '').replace(/\\s+/g, ' ').trim().replace(/^\\d+\\s*/, '');
        const names = (e) => [e.getAttribute('aria-label'), e.getAttribute('title'), e.textContent].map(clean).filter(Boolean);
        const size = (e) => clean(e.textContent).length;
        const el = els.find((e) => names(e).includes(want)) || els.filter((e) => names(e).some((n) => n.startsWith(want))).sort((a, b) => size(a) - size(b))[0]; if (!el) return false; el.click(); return true; })()`);
      if (!ok) throw new Error('nothing to click: ' + text);
      await sleep(450);
    },
    mouse: async (type, x, y, extra = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...extra }),
    shot: async (clip, format = 'webp') => {
      const r = await send('Page.captureScreenshot', { format, ...(format === 'png' ? {} : { quality: 84 }), ...(clip ? { clip: { ...clip, scale: 1 } } : {}) });
      return Buffer.from(r.data, 'base64');
    },
    sleep,
    close: async () => { try { await send('Browser.close'); } catch { /* déjà fermé */ } kill(); },
  };
  await page.size(width, height);
  return page;
}
