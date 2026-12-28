// The pointer on the diagram when the text is enlarged (docs/adr/0051-contraste-eleve-et-texte-a-200.md): the web text
// size is a CSS zoom, so window pixels (pointer, `getBoundingClientRect`) and layout pixels (the view) differ.
// Called by `journey.mjs`; everything is measured on screen, in window pixels.
import { setTimeout as sleep } from 'node:timers/promises';

/** Returns what is wrong at `size` % on the example project, as readable lines; empty when all is right. */
export async function pointerAtTextSize({ page, waitFor, click, url, size }) {
  const wrong = [];
  const near = (name, got, want, by) => {
    const off = Math.hypot(got.x - want.x, got.y - want.y);
    if (!(off <= by)) wrong.push(`${size} %: ${name} is ${Math.round(off)} px off (at most ${by})`);
  };
  const mouse = (type, p, more = {}) => page.send('Input.dispatchMouseEvent', { type, x: p.x, y: p.y, ...more });
  const drag = async (from, to, held = async () => {}) => {
    await mouse('mouseMoved', from);
    await mouse('mousePressed', from, { button: 'left', buttons: 1, clickCount: 1 });
    for (let i = 1; i <= 12; i++) {
      await mouse('mouseMoved', { x: from.x + (to.x - from.x) * i / 12, y: from.y + (to.y - from.y) * i / 12 }, { button: 'left', buttons: 1 });
      await sleep(20);
    }
    await sleep(250);
    await held();
    await mouse('mouseReleased', to, { button: 'left', clickCount: 1 });
    await sleep(500);
  };

  // Large enough at 200 % for the library to stay open beside several circuits.
  await page.send('Emulation.setDeviceMetricsOverride', { width: 2200, height: 1300, deviceScaleFactor: 1, mobile: false });
  await page.evaluate(`localStorage.setItem('unifil-text-size', '${size}')`);
  await page.send('Page.navigate', { url });
  await waitFor(`!!document.querySelector('.home') && !document.querySelector('.splash') && (Number(document.documentElement.style.zoom) || 1) === ${size / 100}`, `the home page at ${size} %`);
  await click(`(() => { const b = [...document.querySelectorAll('.home nav button, .home aside button')].find((x) => x.textContent.trim() === 'Modèles'); if (!b) return false; b.click(); return true; })()`, 'Templates section');
  await click(`(() => { const b = [...document.querySelectorAll('button, [role=button]')].find((x) => x.textContent.includes("Projet d'exemple")); if (!b) return false; b.click(); return true; })()`, 'the example project');
  await click(`(() => { const b = document.querySelector('[data-use]'); if (!b) return false; b.click(); return true; })()`, 'opening the example');
  // The view left last time (list, board) is remembered.
  const schema = `[...document.querySelectorAll('main .work button[aria-pressed]')].find((x) => x.textContent.trim() === 'Schéma')`;
  await waitFor(`!!${schema}`, 'the installation step');
  await click(`(() => { ${schema}.click(); return true; })()`, 'the diagram view');
  await waitFor('document.querySelectorAll("svg.screen rect.hit[data-t=point]").length > 10', 'the example diagram');
  await sleep(600);

  const drawing = () => page.evaluate(`(() => { const r = document.querySelector('svg.screen').getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width }; })()`);
  // Bare ground near the middle of the diagram: neither an element nor a button.
  const ground = await page.evaluate(`(() => {
    const r = document.querySelector('section.canvas').getBoundingClientRect(), all = [];
    for (let y = r.top + 100; y < r.bottom - 160; y += 12) for (let x = r.left + 100; x < r.right - 200; x += 12) {
      if (document.elementFromPoint(x, y)?.matches('section.canvas, section.canvas .sheet, svg.screen')) all.push({ x, y, d: Math.hypot(x - r.left - r.width * .6, y - r.top - r.height * .6) });
    }
    return all.sort((a, b) => a.d - b.d)[0] ?? null;
  })()`);
  if (!ground) throw new Error(`${size} %: no bare ground on the diagram`);

  // Ctrl + wheel: the point of the drawing under the pointer stays under it.
  const was = await drawing();
  for (let i = 0; i < 4; i++) { await mouse('mouseWheel', ground, { deltaX: 0, deltaY: -60, modifiers: 2 }); await sleep(30); }
  await sleep(300);
  const zoomed = await drawing(), grown = zoomed.w / was.w;
  if (!(grown > 1.2)) wrong.push(`${size} %: Ctrl + wheel did not zoom in (× ${grown.toFixed(2)})`);
  near('the point zoomed with the wheel', { x: zoomed.x + (ground.x - was.x) * grown, y: zoomed.y + (ground.y - was.y) * grown }, ground, 2);
  for (let i = 0; i < 4; i++) { await mouse('mouseWheel', ground, { deltaX: 0, deltaY: 60, modifiers: 2 }); await sleep(30); }
  await sleep(300);

  // Dragging the ground, then the wheel alone: the drawing moves as much as the pointer, or the wheel, does.
  const hand = await page.evaluate(`(() => {
    for (let r = 0; r < 200; r += 6) for (let a = 0; a < 6.28; a += .4) {
      const x = ${ground.x} + r * Math.cos(a), y = ${ground.y} + r * Math.sin(a);
      if (document.elementFromPoint(x, y)?.matches('section.canvas, section.canvas .sheet, svg.screen')) return { x, y };
    }
    return null;
  })()`);
  if (!hand) throw new Error(`${size} %: no bare ground to hold`);
  let from = await drawing();
  await drag(hand, { x: hand.x - 60, y: hand.y - 40 });
  let to = await drawing();
  near('the drawing dragged with the mouse', { x: to.x - from.x, y: to.y - from.y }, { x: -60, y: -40 }, 2);
  from = to;
  await mouse('mouseWheel', ground, { deltaX: -60, deltaY: -40 });
  await sleep(300);
  to = await drawing();
  near('the drawing moved with the wheel', { x: to.x - from.x, y: to.y - from.y }, { x: 60, y: 40 }, 2);

  // Symbols dropped on a branch: among several circuits, the one under the pointer takes them. The core lists the zones
  // of the elements of a branch just before the zone of the branch itself (`crates/core-model/src/layout.rs`).
  const branches = () => page.evaluate(`(() => {
    const a = document.querySelector('section.canvas').getBoundingClientRect(), m = 40 * ${size / 100}, all = [];
    let own = [];
    for (const h of document.querySelectorAll('svg.screen rect.hit')) {
      const r = h.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
      if (h.dataset.t === 'point') own.push({ id: h.dataset.id, x, y, seen: x > a.left + m && x < a.right - m && y > a.top + m && y < a.bottom - m });
      else if (h.dataset.t === 'branch') { all.push({ id: h.dataset.id, column: h.x.baseVal.value, own: own.map((p) => p.id), seen: own.filter((p) => p.seen) }); own = []; }
    }
    return all;
  })()`);
  const held = (to, what) => async () => {
    const at = await page.evaluate(`(() => { const box = (s) => { const r = document.querySelector(s)?.getBoundingClientRect(); return r ? { x: r.left, y: r.top, w: r.width, h: r.height } : null; }; return { card: box('div.card[aria-hidden]'), bar: box('.dropbar') }; })()`);
    const gap = (r) => ({ x: to.x - Math.max(r.x, Math.min(r.x + r.w, to.x)), y: to.y - Math.max(r.y, Math.min(r.y + r.h, to.y)) });
    if (!at.card) wrong.push(`${size} %: no card while holding ${what}`); else near(`the card of ${what}`, gap(at.card), { x: 0, y: 0 }, 22 * size / 100);
    if (!at.bar) wrong.push(`${size} %: no mark where ${what} would go`); else near(`the mark of ${what}`, gap(at.bar), { x: 0, y: 0 }, 60 * size / 100);
  };
  const undo = async () => { await click(`(() => { const b = document.querySelector('button[aria-label="Annuler"]'); if (!b || b.disabled) return false; b.click(); return true; })()`, `undo at ${size} %`); await sleep(500); };
  const close = async () => { await page.evaluate(`document.querySelector('aside.panel .close')?.click()`); await sleep(400); };
  /** Branches of different columns whose element is on screen, from the last one. */
  const aims = async () => { const all = (await branches()).filter((b) => b.seen.length), columns = new Set(); return all.reverse().filter((b) => !columns.has(b.column) && columns.add(b.column)); };

  const source = await page.evaluate(`(() => { const r = [...document.querySelectorAll('aside.lib .item[data-kind]')].find((b) => /socket|outlet|prise/.test(b.dataset.kind))?.getBoundingClientRect(); return r ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : null; })()`);
  if (!source) throw new Error(`${size} %: no socket in the library`);
  const count = (await aims()).length;
  if (count < 3) throw new Error(`${size} %: only ${count} circuits to aim at`);
  for (let i = 0; i < 3; i++) {
    const before = await branches(), known = new Set(before.flatMap((b) => b.own)), aim = (await aims())[i];
    await drag(source, aim.seen[0], held(aim.seen[0], 'a library symbol'));
    const got = (await branches()).filter((b) => b.own.some((id) => !known.has(id))).map((b) => b.id);
    if (got.length !== 1 || got[0] !== aim.id) wrong.push(`${size} %: the library symbol dropped on branch ${aim.id} went to ${got.join(', ') || 'none'}`);
    if (got.length || (await branches()).some((b) => b.own.length !== before.find((x) => x.id === b.id)?.own.length)) await undo();
    await close();
  }
  // The same for an element already on the diagram.
  const [last, , first] = await aims(), moved = first.seen[0];
  await drag(moved, last.seen[0], held(last.seen[0], 'a moved element'));
  const holder = (await branches()).find((b) => b.own.includes(moved.id))?.id;
  if (holder !== last.id) wrong.push(`${size} %: the element dropped on branch ${last.id} is on ${holder}`);
  await close();

  // The context menu opens at the pointer.
  const [on] = await aims();
  await mouse('mousePressed', on.seen[0], { button: 'right', clickCount: 1 });
  await mouse('mouseReleased', on.seen[0], { button: 'right', clickCount: 1 });
  await sleep(400);
  const menu = await page.evaluate(`(() => { const r = document.querySelector('.ctx')?.getBoundingClientRect(); return r ? { x: r.left, y: r.top, right: r.right, bottom: r.bottom, w: innerWidth, h: innerHeight } : null; })()`);
  if (!menu) wrong.push(`${size} %: no context menu`);
  else if (menu.right > menu.w || menu.bottom > menu.h) wrong.push(`${size} %: the context menu leaves the window ${JSON.stringify(menu)}`);
  else if (menu.x > on.seen[0].x + 2 || menu.right < on.seen[0].x - 2) wrong.push(`${size} %: the context menu is away from the pointer`);
  await page.evaluate(`localStorage.removeItem('unifil-text-size')`);
  await page.send('Emulation.clearDeviceMetricsOverride');
  return wrong;
}

/** The same on the plan, and on the board view of the diagram: zoom, move, drag, context menu. */
export async function planPointerAtTextSize({ page, waitFor, click, url, size }) {
  const wrong = [];
  const near = (name, got, want, by) => {
    const off = Math.hypot(got.x - want.x, got.y - want.y);
    if (!(off <= by)) wrong.push(`${size} %: ${name} is ${Math.round(off)} px off (at most ${by})`);
  };
  const mouse = (type, p, more = {}) => page.send('Input.dispatchMouseEvent', { type, x: p.x, y: p.y, ...more });
  const wheel = async (p, more, times = 1) => { for (let i = 0; i < times; i++) { await mouse('mouseWheel', p, { deltaX: 0, deltaY: 0, ...more }); await sleep(30); } await sleep(350); };
  const drag = async (from, to, button = 'left') => {
    const buttons = button === 'left' ? 1 : 4;
    await mouse('mouseMoved', from);
    await mouse('mousePressed', from, { button, buttons, clickCount: 1 });
    for (let i = 1; i <= 12; i++) { await mouse('mouseMoved', { x: from.x + (to.x - from.x) * i / 12, y: from.y + (to.y - from.y) * i / 12 }, { button, buttons }); await sleep(20); }
    await sleep(100);
    await mouse('mouseReleased', to, { button, clickCount: 1 });
    await sleep(500);
  };
  const box = (selector) => page.evaluate(`(() => { const r = document.querySelector(${JSON.stringify(selector)})?.getBoundingClientRect(); return r ? { x: r.left, y: r.top, w: r.width, h: r.height } : null; })()`);
  const press = (label) => click(`(() => { const b = [...document.querySelectorAll('button')].find((x) => x.getAttribute('aria-label') === '${label}' || x.textContent.trim() === '${label}'); if (!b || b.disabled) return false; b.click(); return true; })()`, `${label} at ${size} %`);
  /** Wheel zoom, then a move with the wheel and with the middle button, measured on `selector`, part of the drawing. */
  const view = async (name, selector, at) => {
    let was = await box(selector);
    await wheel(at, { deltaY: -40, modifiers: 2 }, 3);
    let now = await box(selector);
    const grown = now.w / was.w;
    if (!(grown > 1.05)) wrong.push(`${size} %: Ctrl + wheel did not zoom in on ${name}`);
    near(`the point of ${name} zoomed with the wheel`, { x: now.x + (at.x - was.x) * grown, y: now.y + (at.y - was.y) * grown }, at, 3);
    was = now;
    await wheel(at, { deltaX: 40, deltaY: 30 });
    now = await box(selector);
    near(`${name} moved with the wheel`, { x: now.x - was.x, y: now.y - was.y }, { x: -40, y: -30 }, 2);
    was = now;
    await drag(at, { x: at.x + 60, y: at.y + 40 }, 'middle');
    now = await box(selector);
    near(`${name} dragged with the middle button`, { x: now.x - was.x, y: now.y - was.y }, { x: 60, y: 40 }, 2);
    await wheel(at, { deltaY: 40, modifiers: 2 }, 3);
  };

  await page.send('Emulation.setDeviceMetricsOverride', { width: 2200, height: 1300, deviceScaleFactor: 1, mobile: false });
  await page.evaluate(`localStorage.setItem('unifil-text-size', '${size}')`);
  await page.send('Page.navigate', { url });
  await waitFor(`!!document.querySelector('.home') && !document.querySelector('.splash') && (Number(document.documentElement.style.zoom) || 1) === ${size / 100}`, `the home page at ${size} %`);
  await press('Modèles');
  await click(`(() => { const b = [...document.querySelectorAll('button, [role=button]')].find((x) => x.textContent.includes("Projet d'exemple")); if (!b) return false; b.click(); return true; })()`, 'the example project');
  await click(`(() => { const b = document.querySelector('[data-use]'); if (!b) return false; b.click(); return true; })()`, 'opening the example');
  // The view left last time (list, board) is remembered.
  const schema = `[...document.querySelectorAll('main .work button[aria-pressed]')].find((x) => x.textContent.trim() === 'Schéma')`;
  await waitFor(`!!${schema}`, 'the installation step');
  await click(`(() => { ${schema}.click(); return true; })()`, 'the diagram view');
  await waitFor('document.querySelectorAll("svg.screen rect.hit[data-t=point]").length > 10', 'the example diagram');
  await click(`(() => { const b = [...document.querySelectorAll('main .work button[aria-pressed]')].find((x) => x.textContent.trim() === 'Tableau'); if (!b) return false; b.click(); return true; })()`, 'the board view');
  await waitFor('!!document.querySelector("[data-board]")', 'the board view drawn');
  await sleep(500);
  const board = await box('[data-board]');
  await view('the board', '[data-board]', { x: board.x + board.w * .5, y: board.y + Math.min(board.h * .5, 300) });

  await press('Plan');
  await waitFor('document.querySelectorAll(".wrap .stage g.furniture").length > 0 && document.querySelectorAll(".wrap .stage g.item").length > 3', 'the example plan');
  await sleep(700);
  const stage = await box('.wrap .stage');
  await view('the plan', '.wrap .stage g.furniture polygon', { x: stage.x + stage.w * .4, y: stage.y + stage.h * .5 });

  // A piece of furniture follows the pointer (to the step of the grid), and its menu opens at the pointer.
  const spot = await page.evaluate(`(() => {
    const s = document.querySelector('.wrap .stage').getBoundingClientRect(), all = [...document.querySelectorAll('.wrap .stage g.furniture')];
    for (let i = 0; i < all.length; i++) {
      const r = all[i].getBoundingClientRect();
      for (const fx of [.5, .25, .75]) for (const fy of [.5, .25, .75]) {
        const x = r.left + r.width * fx, y = r.top + r.height * fy;
        if (x < s.left + 150 || x > s.left + s.width * .7 || y < s.top + 150 || y > s.bottom - 250) continue;
        if (document.elementFromPoint(x, y)?.closest('g.furniture') === all[i]) return { i, x, y };
      }
    }
    return null;
  })()`);
  if (!spot) throw new Error(`${size} %: no furniture to hold`);
  const centre = () => page.evaluate(`(() => { const r = document.querySelectorAll('.wrap .stage g.furniture')[${spot.i}].getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  const was = await centre();
  await drag(spot, { x: spot.x + 90, y: spot.y + 70 });
  const now = await centre();
  near('the furniture dragged on the plan', { x: now.x - was.x, y: now.y - was.y }, { x: 90, y: 70 }, 16 * size / 100);
  const at = { x: spot.x + now.x - was.x, y: spot.y + now.y - was.y };
  await mouse('mousePressed', at, { button: 'right', clickCount: 1 });
  await mouse('mouseReleased', at, { button: 'right', clickCount: 1 });
  await sleep(400);
  const menu = await box('.ctx');
  if (!menu) wrong.push(`${size} %: no context menu on the plan`); else near('the context menu of the plan', menu, at, 4);
  await page.evaluate(`localStorage.removeItem('unifil-text-size')`);
  await page.send('Emulation.clearDeviceMetricsOverride');
  return wrong;
}

/** What opens over the page: the menu of a project on the home page, then the guided tour. Needs a kept project. */
export async function overlaysAtTextSize({ page, waitFor, click, url, size }) {
  const wrong = [];
  const box = (selector) => page.evaluate(`(() => { const r = document.querySelector(${JSON.stringify(selector)})?.getBoundingClientRect(); return r ? { l: r.left, t: r.top, r: r.right, b: r.bottom } : null; })()`);
  const W = 1440, H = 900;
  const inside = (name, b) => { if (!b || b.l < 0 || b.t < 0 || b.r > W + 1 || b.b > H + 1) wrong.push(`${size} %: ${name} leaves the window ${JSON.stringify(b)}`); };
  await page.send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });
  await page.evaluate(`localStorage.setItem('unifil-text-size', '${size}')`);
  await page.send('Page.navigate', { url });
  await waitFor(`!!document.querySelector('.home button.more') && !document.querySelector('.splash') && (Number(document.documentElement.style.zoom) || 1) === ${size / 100}`, `the projects at ${size} %`);
  await page.evaluate(`document.querySelector('.home button.more').scrollIntoView({ block: 'center' })`);
  await click(`(() => { document.querySelector('.home button.more').click(); return true; })()`, 'the menu of a project');
  await waitFor('!!document.querySelector(".menu[role=menu]")', 'the menu open');
  await sleep(400);
  const opener = await box('.home button.more'), menu = await box('.menu[role=menu]');
  inside('the menu of a project', menu);
  if (Math.abs(menu.r - opener.r) > 9 || Math.min(Math.abs(menu.t - opener.b), Math.abs(menu.b - opener.t)) > 9) wrong.push(`${size} %: the menu of a project is away from its button ${JSON.stringify({ menu, opener })}`);
  await click(`(() => { document.querySelector('.scrim').click(); return true; })()`, 'closing the menu');

  await click(`(() => { const b = [...document.querySelectorAll('.home nav button, .home aside button')].find((x) => x.textContent.trim() === 'Apprendre'); if (!b) return false; b.click(); return true; })()`, 'the learning section');
  // Nothing of the tour is loaded before it is asked for, and it leaves the kept projects alone.
  const pictures = `performance.getEntriesByType('resource').filter((r) => r.name.endsWith('.webp')).length`;
  const kept = `new Promise((ok, no) => { const o = indexedDB.open('unifil-web'); o.onerror = no; o.onsuccess = () => { const q = o.result.transaction('projects').objectStore('projects').getAllKeys(); q.onerror = no; q.onsuccess = () => { o.result.close(); ok(JSON.stringify(q.result)); }; }; })`;
  if (await page.evaluate(pictures)) wrong.push('pictures of the tour are loaded before it opens');
  const projects = await page.evaluate(kept);
  await click(`(() => { const b = [...document.querySelectorAll('.home button')].find((x) => x.textContent.trim() === 'Visite guidée'); if (!b) return false; b.focus(); b.click(); return true; })()`, 'the guided tour');
  // Eight stops on pictures: no project opens, and the buttons stay under the pointer from one stop to the next.
  const at = await page.evaluate('location.pathname'), next = [];
  for (let i = 1; i <= 8; i++) {
    await waitFor(`document.querySelector('dialog .count')?.textContent === 'Arrêt ${i} sur 8' && document.querySelector('dialog img')?.naturalWidth > 1000`, `stop ${i} of the tour`);
    await sleep(400);
    const shot = await box('dialog .shot'), spot = await box('dialog .spot');
    for (const [name, b] of [['the picture', shot], ['the text', await box('dialog .said')], ['the way out', await box('dialog .acts .quiet')], ['the next button', await box('dialog [data-next]')]]) inside(`${name} of stop ${i}`, b);
    if (shot.r - shot.l < 300) wrong.push(`${size} %: the picture of stop ${i} is ${Math.round(shot.r - shot.l)} px wide`);
    if (spot.l < shot.l - 1 || spot.t < shot.t - 1 || spot.r > shot.r + 1 || spot.b > shot.b + 1) wrong.push(`${size} %: stop ${i} lights a place outside its picture`);
    next.push(await box('dialog [data-next]'));
    if (!await page.evaluate('document.activeElement.matches("dialog [data-next]")')) wrong.push(`${size} %: the focus left the next button at stop ${i}`);
    await click(`(() => { document.querySelector('dialog [data-next]').click(); return true; })()`, 'the next stop');
  }
  if (next.some((b) => Math.abs(b.l - next[0].l) > 1 || Math.abs(b.t - next[0].t) > 1)) wrong.push(`${size} %: the next button moves between stops`);
  await waitFor('document.activeElement?.matches("dialog .end .primary")', 'the end of the tour');
  inside('the end of the tour', await box('dialog .end .acts'));
  if (await page.evaluate('location.pathname') !== at) wrong.push('the tour left the home page');
  if (await page.evaluate(kept) !== projects) wrong.push('the tour changed the kept projects');
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await waitFor('!document.querySelector("dialog") && document.activeElement?.textContent.trim() === "Visite guidée"', 'the tour closed, the focus back on its button');
  await page.evaluate(`localStorage.removeItem('unifil-text-size')`);
  await page.send('Emulation.clearDeviceMetricsOverride');
  return wrong;
}
