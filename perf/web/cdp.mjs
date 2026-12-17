// Minimal Chrome DevTools Protocol client: launches an installed Chrome (or Chromium) headless and talks to it over
// its WebSocket. No dependency: Node's WebSocket (`node --experimental-websocket` on Node 20, built in from Node 22).

import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const CANDIDATES = [
  process.env.CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
  // Google Chrome before Chromium: on Ubuntu, `/usr/bin/chromium*` can be the snap launcher, whose confinement
  // keeps it from writing `DevToolsActivePort` in our temporary profile (GitHub runner image of 14 December 2026).
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
].filter(Boolean);

export async function launch({ width = 1280, height = 800 } = {}) {
  const bin = CANDIDATES.find((p) => existsSync(p));
  if (!bin) throw new Error('aucun Chrome ou Chromium installé (variable CHROME pour le désigner)');
  const profile = mkdtempSync(join(tmpdir(), 'unifil-perf-chrome-'));
  // Ubuntu 24.04 (GitHub runners) blocks Chrome's sandbox through AppArmor: Chrome exits before opening its port.
  // Only on Linux CI, where the page is our own build.
  const ciLinux = process.platform === 'linux' && !!process.env.CI;
  const proc = spawn(bin, [
    ...(ciLinux ? ['--no-sandbox', '--disable-dev-shm-usage'] : []),
    '--headless=new',
    '--remote-debugging-port=0',
    `--user-data-dir=${profile}`,
    `--window-size=${width},${height}`,
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    '--disable-background-networking',
    '--disable-component-update',
    '--disable-sync',
    '--metrics-recording-only',
    'about:blank',
  ], { stdio: 'ignore' });
  const portFile = join(profile, 'DevToolsActivePort');
  for (let i = 0; i < 400 && !existsSync(portFile); i++) await sleep(50);
  if (!existsSync(portFile)) {
    proc.kill();
    throw new Error(`${bin} did not open its DevTools port within 20 s`);
  }
  const [port, path] = readFileSync(portFile, 'utf8').trim().split('\n');
  const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
  const conn = await connect(`ws://127.0.0.1:${port}${path}`);
  return {
    bin,
    version: version.Browser,
    conn,
    async close() {
      try { await conn.send('Browser.close'); } catch { /* already gone */ }
      proc.kill();
      await sleep(300);
      rmSync(profile, { recursive: true, force: true });
    },
  };
}

async function connect(url) {
  const ws = new WebSocket(url);
  await new Promise((ok, ko) => { ws.onopen = ok; ws.onerror = ko; });
  let id = 0;
  const pending = new Map();
  const listeners = new Set();
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id !== undefined && pending.has(msg.id)) {
      const { ok, ko, method } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) ko(new Error(`${method}: ${msg.error.message}`)); else ok(msg.result);
    } else {
      for (const l of listeners) l(msg);
    }
  };
  const send = (method, params = {}, sessionId) => new Promise((ok, ko) => {
    const n = ++id;
    pending.set(n, { ok, ko, method });
    ws.send(JSON.stringify({ id: n, method, params, sessionId }));
  });
  return {
    send,
    on: (f) => { listeners.add(f); return () => listeners.delete(f); },
    /** Waits for one event of `method` on `sessionId`. */
    once: (method, sessionId, timeout = 30_000) => new Promise((ok, ko) => {
      const t = setTimeout(() => { off(); ko(new Error(`attente de ${method} dépassée`)); }, timeout);
      const off = (() => { const f = (m) => { if (m.method === method && (!sessionId || m.sessionId === sessionId)) { clearTimeout(t); off(); ok(m.params); } }; listeners.add(f); return () => listeners.delete(f); })();
    }),
  };
}

/** A page in a fresh browser context (empty storage and cache). */
export async function newPage(browser) {
  const { conn } = browser;
  const { browserContextId } = await conn.send('Target.createBrowserContext', { disposeOnDetach: true });
  const { targetId } = await conn.send('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await conn.send('Target.attachToTarget', { targetId, flatten: true });
  const send = (method, params) => conn.send(method, params, sessionId);
  await send('Page.enable');
  await send('Runtime.enable');
  const evaluate = async (expression) => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return {
    sessionId,
    send,
    evaluate,
    once: (method, timeout) => conn.once(method, sessionId, timeout),
    on: (f) => conn.on((m) => { if (m.sessionId === sessionId) f(m); }),
    async close() {
      await conn.send('Target.closeTarget', { targetId });
      await conn.send('Target.disposeBrowserContext', { browserContextId }).catch(() => {});
    },
  };
}
