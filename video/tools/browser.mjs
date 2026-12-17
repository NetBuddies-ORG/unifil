// Pilote d'un Chrome sans fenêtre pour filmer la version web d'Unifil, sans dépendance.
// Repris de site/tools/cdp.mjs, avec en plus : un curseur dessiné dans la page (une capture sans fenêtre n'en a pas),
// des gestes de souris lissés, et l'enregistrement des images du compositeur (Page.startScreencast) avec leur heure.
// Node 20 : lancer avec --experimental-websocket.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const BROWSERS = [
  process.env.VIDEO_BROWSER,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
  '/usr/bin/chromium',
  '/usr/bin/google-chrome',
].filter(Boolean);
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Curseur et sous-titres injectés dans la page : rendus par le navigateur, avec la police de l'application.
const OVERLAY = `(() => {
  if (document.getElementById('vt-cursor')) return;
  const st = document.createElement('style');
  st.textContent = \`
    #vt-cursor { position: fixed; left: 0; top: 0; width: 26px; height: 26px; z-index: 2147483647; pointer-events: none;
      transform: translate(-100px, -100px); transition: none; filter: drop-shadow(0 2px 3px rgba(0,0,0,.35)); }
    #vt-cursor.down svg { transform: scale(.86); transform-origin: 3px 3px; }
    #vt-ring { position: fixed; left: 0; top: 0; width: 44px; height: 44px; margin: -22px 0 0 -22px; border-radius: 50%;
      border: 3px solid rgba(37, 99, 235, .55); z-index: 2147483646; pointer-events: none; opacity: 0; transform: scale(.4); }
    #vt-ring.on { animation: vt-ring .45s ease-out; }
    @keyframes vt-ring { from { opacity: 1; transform: scale(.4); } to { opacity: 0; transform: scale(1.3); } }
    #vt-cap { position: fixed; left: 56px; bottom: 56px; z-index: 2147483645; pointer-events: none; max-width: 70vw;
      font: 700 34px/1.2 Inter, system-ui, sans-serif; letter-spacing: -.01em; color: #fff;
      background: rgba(15, 23, 42, .86); padding: 16px 26px 18px; border-radius: 14px;
      box-shadow: 0 12px 40px rgba(15, 23, 42, .35); opacity: 0; transform: translateY(14px);
      transition: opacity .35s ease, transform .35s cubic-bezier(.2,.8,.2,1); }
    #vt-cap.on { opacity: 1; transform: none; }
    #vt-cap small { display: block; font-weight: 500; font-size: 20px; opacity: .75; margin-top: 4px; }
    #vt-card { position: fixed; inset: 0; z-index: 2147483644; pointer-events: none; display: grid; place-items: center;
      background: #0f172a; color: #fff; font-family: Inter, system-ui, sans-serif; opacity: 0; transition: opacity .5s ease; }
    #vt-card.on { opacity: 1; }
    #vt-card .in { text-align: center; }
    #vt-card .big { font-weight: 800; font-size: 76px; letter-spacing: -.03em; line-height: 1.05; }
    #vt-card .sub { font-weight: 500; font-size: 30px; opacity: .8; margin-top: 22px; }
    #vt-card .word { display: inline-block; opacity: 0; transform: translateY(18px); transition: opacity .45s ease, transform .45s cubic-bezier(.2,.8,.2,1); }
    #vt-card .word.on { opacity: 1; transform: none; }
    #vt-card .logo { display: flex; gap: 22px; align-items: center; justify-content: center; }
    #vt-card .logo svg path { stroke-dasharray: 900; stroke-dashoffset: 900; }
    #vt-card .logo.on svg path { stroke-dashoffset: 0; transition: stroke-dashoffset 1.6s cubic-bezier(.6,0,.2,1); }
    #vt-card .accent { color: #60a5fa; }
    /* Teaser rapide : mots en impact, éclair, lignes barrées. */
    #vt-punch { position: fixed; left: 60px; bottom: 64px; z-index: 2147483646; pointer-events: none; display: flex; flex-direction: column; align-items: flex-start; gap: 10px; }
    #vt-punch.center { left: 0; right: 0; bottom: 0; top: 0; justify-content: center; align-items: center; }
    #vt-punch b { font: 900 92px/1 Inter, system-ui, sans-serif; letter-spacing: -.035em; text-transform: uppercase; color: #0f172a;
      background: #facc15; padding: 10px 22px 14px; border-radius: 6px; box-shadow: 0 18px 50px rgba(15,23,42,.35);
      animation: vt-slam .22s cubic-bezier(.2,1.4,.4,1) both; }
    #vt-punch b.dark { background: #0f172a; color: #fff; }
    #vt-punch b.blue { background: #2563eb; color: #fff; }
    #vt-punch b.small { font-size: 52px; font-weight: 800; }
    @keyframes vt-slam { from { opacity: 0; transform: scale(1.7) rotate(-2deg); } to { opacity: 1; transform: none; } }
    #vt-flash { position: fixed; inset: 0; z-index: 2147483647; background: #fff; opacity: 0; pointer-events: none; }
    #vt-flash.on { animation: vt-flash .32s ease-out; }
    @keyframes vt-flash { from { opacity: .85; } to { opacity: 0; } }
    #vt-card .pain { font: 900 104px/1.12 Inter, system-ui, sans-serif; letter-spacing: -.03em; text-align: left; }
    #vt-card .pain div { position: relative; width: max-content; opacity: 0; transform: translateX(-30px); transition: opacity .18s, transform .22s cubic-bezier(.2,1.2,.4,1); color: #cbd5e1; }
    #vt-card .pain div.on { opacity: 1; transform: none; }
    #vt-card .pain div::after { content: ''; position: absolute; left: -8px; right: -8px; top: 54%; height: 8px; background: #ef4444; transform: scaleX(0); transform-origin: left; transition: transform .2s ease-out; }
    #vt-card .pain div.x { color: #64748b; }
    #vt-card .pain div.x::after { transform: scaleX(1); }
    #vt-card .slam { font: 900 190px/1 Inter, system-ui, sans-serif; letter-spacing: -.05em; animation: vt-slam .3s cubic-bezier(.2,1.4,.4,1) both; }
    #vt-card .yellow { color: #facc15; }
  \`;
  document.head.appendChild(st);
  const c = document.createElement('div');
  c.id = 'vt-cursor';
  c.innerHTML = '<svg width="26" height="26" viewBox="0 0 26 26"><path d="M3 2 L3 21 L8 16.5 L11.5 24 L15 22.5 L11.5 15 L18.5 15 Z" fill="#111" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>';
  document.body.appendChild(c);
  const r = document.createElement('div'); r.id = 'vt-ring'; document.body.appendChild(r);
  const cap = document.createElement('div'); cap.id = 'vt-cap'; document.body.appendChild(cap);
  const card = document.createElement('div'); card.id = 'vt-card'; document.body.appendChild(card);
  const punch = document.createElement('div'); punch.id = 'vt-punch'; document.body.appendChild(punch);
  const flash = document.createElement('div'); flash.id = 'vt-flash'; document.body.appendChild(flash);
  window.__vt = {
    move(x, y) { c.style.transform = 'translate(' + (x - 3) + 'px,' + (y - 2) + 'px)'; r.style.left = x + 'px'; r.style.top = y + 'px'; },
    down(on) { c.classList.toggle('down', on); if (on) { r.classList.remove('on'); void r.offsetWidth; r.classList.add('on'); } },
    hide() { c.style.transform = 'translate(-100px,-100px)'; },
    caption(text, sub) { if (!text) { cap.classList.remove('on'); return; } cap.innerHTML = ''; cap.append(text); if (sub) { const s = document.createElement('small'); s.textContent = sub; cap.append(s); } void cap.offsetWidth; cap.classList.add('on'); },
    card(html) { if (html === null) { card.classList.remove('on'); return; } card.innerHTML = html; void card.offsetWidth; card.classList.add('on'); },
    reveal(sel) { const e = card.querySelector(sel); if (e) e.classList.add('on'); },
    cross(sel) { const e = card.querySelector(sel); if (e) e.classList.add('x'); },
    /** Mots en impact : [texte, classe] par ligne ; null efface. */
    punch(lines, center) { punch.innerHTML = ''; punch.className = center ? 'center' : ''; if (!lines) return; for (const [t, c] of lines) { const b = document.createElement('b'); b.textContent = t; if (c) b.className = c; punch.appendChild(b); } },
    addPunch(t, c) { const b = document.createElement('b'); b.textContent = t; if (c) b.className = c; punch.appendChild(b); },
    flash() { flash.classList.remove('on'); void flash.offsetWidth; flash.classList.add('on'); },
  };
})()`;

export async function launch({ profile, width = 1440, height = 810, scale = 4 / 3 }) {
  const browser = BROWSERS.find((p) => existsSync(p));
  if (!browser) throw new Error('aucun navigateur Chromium trouvé : donner son chemin dans VIDEO_BROWSER');
  const proc = spawn(browser, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, `--window-size=${width},${height}`,
    '--hide-scrollbars', '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--force-color-profile=srgb', 'about:blank'], { stdio: 'ignore' });
  const kill = () => { try { proc.kill(); } catch { /* déjà fermé */ } };
  process.once('exit', kill);
  process.once('SIGINT', () => { kill(); process.exit(130); });
  try { return await connect(profile, width, height, scale, kill); } catch (e) { kill(); throw e; }
}

async function connect(profile, width, height, scale, kill) {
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

  let pos = { x: width / 2, y: height / 2 };
  let buttons = 0;
  // Journal des événements (clics, dépôts, sous-titres) avec leur heure dans la prise : le montage y cale les bruitages.
  let rec = null;
  const mark = (kind, data = {}) => { if (rec) rec.events.push({ t: (Date.now() - rec.start) / 1000, kind, ...data }); };

  const page = {
    errors, send, width, height, mark,
    on: (listener) => listeners.push(listener),
    size: (w, h, s = scale) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: s, mobile: false }),
    goto: async (url) => { const loaded = once('Page.loadEventFired'); await send('Page.navigate', { url }); await loaded; await sleep(600); },
    eval: async (expression) => {
      const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
      return r.result.value;
    },
    overlay: () => page.eval(OVERLAY),
    /** Rectangle d'un élément trouvé par une expression JS, ou null. */
    box: (js) => page.eval(`(() => { const e = ${js}; if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, cx: r.x + r.width / 2, cy: r.y + r.height / 2 }; })()`),
    waitBox: async (js, what, timeout = 8000) => {
      const end = Date.now() + timeout;
      for (;;) { const b = await page.box(js); if (b && b.w > 0) return b; if (Date.now() > end) throw new Error('introuvable : ' + (what ?? js)); await sleep(120); }
    },
    raw: (type, x, y, extra = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: buttons ? 'left' : 'none', buttons, ...extra }),
    /** Déplacement lissé du curseur (ease-in-out), à environ 60 positions par seconde. */
    moveTo: async (x, y, ms = 650) => {
      const from = { ...pos }; const steps = Math.max(2, Math.round(ms / 16)); const t0 = Date.now();
      for (let i = 1; i <= steps; i++) {
        const k = i / steps; const e = k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2;
        // Une légère courbe : un geste humain n'est pas une droite.
        const bend = Math.sin(Math.PI * k) * Math.min(40, Math.hypot(x - from.x, y - from.y) * 0.08);
        const dx = x - from.x, dy = y - from.y, len = Math.hypot(dx, dy) || 1;
        const px = from.x + dx * e - (dy / len) * bend, py = from.y + dy * e + (dx / len) * bend;
        pos = { x: px, y: py };
        await page.raw('mouseMoved', px, py);
        await page.eval(`window.__vt?.move(${px}, ${py})`);
        const wait = t0 + i * 16 - Date.now(); if (wait > 0) await sleep(wait);
      }
      pos = { x, y };
    },
    down: async () => { buttons = 1; await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: pos.x, y: pos.y, button: 'left', buttons: 1, clickCount: 1 }); await page.eval('window.__vt?.down(true)'); },
    up: async () => { buttons = 0; await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pos.x, y: pos.y, button: 'left', buttons: 0, clickCount: 1 }); await page.eval('window.__vt?.down(false)'); },
    clickAt: async (x, y, { ms = 600, sound = 'click', modifiers = 0 } = {}) => {
      await page.moveTo(x, y, ms); await sleep(120);
      mark('sfx', { sound });
      buttons = 1; await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1, modifiers }); await page.eval('window.__vt?.down(true)');
      await sleep(70);
      buttons = 0; await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', buttons: 0, clickCount: 1, modifiers }); await page.eval('window.__vt?.down(false)');
      await sleep(180);
    },
    click: async (js, opts = {}) => { const b = await page.waitBox(js, opts.what); await page.clickAt(b.cx + (opts.dx ?? 0), b.cy + (opts.dy ?? 0), opts); return b; },
    /** Glisser-déposer lissé : appui, petit décollage, trajet, pause, dépôt. */
    drag: async (x1, y1, x2, y2, { ms = 1100, sound = 'drop', modifiers = 0 } = {}) => {
      await page.moveTo(x1, y1, 550); await sleep(150);
      buttons = 1; await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: x1, y: y1, button: 'left', buttons: 1, clickCount: 1, modifiers }); await page.eval('window.__vt?.down(true)');
      await sleep(120);
      await page.moveTo(x1 + 6, y1 + 4, 120);
      await page.moveTo(x2, y2, ms);
      await sleep(260);
      mark('sfx', { sound });
      buttons = 0; await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x2, y: y2, button: 'left', buttons: 0, clickCount: 1, modifiers }); await page.eval('window.__vt?.down(false)');
      await sleep(250);
    },
    /** Molette au curseur ; `zoom` ajoute Ctrl (le zoom du plan et du schéma). */
    wheel: async (dy, steps = 8, { zoom = false, dx = 0, gap = 30 } = {}) => { for (let i = 0; i < steps; i++) { await send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: pos.x, y: pos.y, deltaX: dx, deltaY: dy, modifiers: zoom ? 2 : 0 }); await sleep(gap); } },
    punch: async (lines, { center = false, sound = 'hit' } = {}) => { if (lines && sound) mark('sfx', { sound }); await page.eval(`window.__vt?.punch(${JSON.stringify(lines)}, ${center})`); },
    addPunch: async (text, cls = '', sound = 'hit') => { if (sound) mark('sfx', { sound }); await page.eval(`window.__vt?.addPunch(${JSON.stringify(text)}, ${JSON.stringify(cls)})`); },
    flash: async () => { mark('sfx', { sound: 'impact' }); await page.eval('window.__vt?.flash()'); },
    caption: async (text, sub) => { mark('caption', { text }); await page.eval(`window.__vt?.caption(${JSON.stringify(text)}, ${JSON.stringify(sub ?? '')})`); },
    hideCursor: () => page.eval('window.__vt?.hide()'),
    shot: async () => Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).data, 'base64'),

    /** Commence une prise : chaque image du compositeur va dans `dir`, avec son heure. */
    startRecording: async (dir) => {
      rmSync(dir, { recursive: true, force: true });
      mkdirSync(dir, { recursive: true });
      rec = { dir, frames: [], events: [], start: Date.now(), n: 0 };
      const r = rec;
      r.listener = async (msg) => {
        if (msg.method !== 'Page.screencastFrame' || rec !== r) return;
        const { data, metadata, sessionId } = msg.params;
        send('Page.screencastFrameAck', { sessionId }).catch(() => {});
        const file = `f${String(r.n++).padStart(6, '0')}.jpg`;
        writeFileSync(join(dir, file), Buffer.from(data, 'base64'));
        r.frames.push({ file, t: metadata.timestamp });
      };
      listeners.push(r.listener);
      await send('Page.startScreencast', { format: 'jpeg', quality: 92, maxWidth: Math.round(width * scale), maxHeight: Math.round(height * scale), everyNthFrame: 1 });
      r.wall0 = Date.now() / 1000;
    },
    stopRecording: async () => {
      const r = rec; if (!r) return null;
      await sleep(200);
      await send('Page.stopScreencast');
      await sleep(150);
      listeners.splice(listeners.indexOf(r.listener), 1);
      rec = null;
      // Heure des événements ramenée sur l'horloge des images.
      const out = { frames: r.frames, events: r.events.map((e) => ({ ...e, t: e.t + r.start / 1000 })), end: Date.now() / 1000 };
      writeFileSync(join(r.dir, 'take.json'), JSON.stringify(out, null, 1));
      return out;
    },
    sleep,
    close: async () => { try { await send('Browser.close'); } catch { /* déjà fermé */ } kill(); },
  };
  await page.size(width, height);
  return page;
}
