// Trying out the installation from the board (docs/adr/0052-essai-de-l-installation.md), on the example project, the
// Board view already open. The button that starts it is still hidden: until it is shown, this runs only against a build
// made with `VITE_TRIAL=1`, not from `journey.mjs`. Texts are not read, so it runs in any language.
import { setTimeout as sleep } from 'node:timers/promises';

/** `shot(name)`: called at a few moments, to look at the screen. Throws when something does not answer as it should. */
export async function trialJourney({ page, waitFor, click, shot = async () => {} }) {
  const press = (expression, name) => click(`(() => { const e = ${expression}; if (!e || e.disabled) return false; e.click(); return true; })()`, name);
  /** A real click in the middle of a drawing, brought on screen first. */
  const point = async (expression, name) => {
    const at = await page.evaluate(`(() => { const r = (${expression})?.getBoundingClientRect(); return r ? { x: r.x + r.width / 2, y: r.y + r.height / 2, top: document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.closest('[data-slot]') === (${expression}).closest('[data-slot]') } : null; })()`);
    if (!at?.top) throw new Error(`${name} is not under the pointer: ${JSON.stringify(at)}`);
    for (const type of ['mousePressed', 'mouseReleased']) await page.send('Input.dispatchMouseEvent', { type, x: at.x, y: at.y, button: 'left', clickCount: 1 });
  };
  const slot = (kind, n) => `document.querySelectorAll('.boards .slot.${kind}')[${n}]`;
  const focus = async (expression) => { await page.evaluate(`(${expression}).focus()`); await sleep(400); };
  const off = 'document.querySelectorAll(".boards .slot.off").length';
  const warned = '!!document.querySelector("[data-trial-state].warn")';

  await press('document.querySelector("[data-trial]")', 'starting the trial');
  await waitFor(`!!document.querySelector('aside.panel .pfoot') && ${off} === 0 && !${warned} && !document.querySelector('.boards [data-add]')`, 'the trial, everything on and nothing to add');
  await sleep(500);
  await shot('start');

  // The lever works the breaker; the rest of its front only shows it.
  await focus(slot('breaker', 0));
  await point(`${slot('breaker', 0)}.querySelector('.lever .well')`, 'the lever of a breaker');
  await waitFor(`${slot('breaker', 0)}.matches('.off.on') && ${off} === 1 && ${warned} && document.querySelectorAll('.boards .tag.dead').length === 1`, 'the breaker cut by its lever');
  await point(`${slot('breaker', 0)}.querySelector('text.amp')`, 'the front of the breaker');
  await sleep(300);
  if (await page.evaluate(`${off} !== 1`)) throw new Error('Clicking the front of a breaker worked its lever');
  if (await page.evaluate('!document.querySelector(\'button[aria-label="Annuler"], button[aria-label="Ongedaan maken"]\')?.disabled')) throw new Error('A trial can be undone like a change');
  await focus(slot('breaker', 0));
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', windowsVirtualKeyCode: 32, text: ' ' });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
  await waitFor(`${off} === 0 && !${warned}`, 'the breaker armed again with Space');

  // A test button trips; the panel lists what is cut and leads back to it.
  await focus(slot('differential', 1));
  await point(`${slot('differential', 1)}.querySelector('.testbtn')`, 'the test button of the second differential');
  await waitFor(`${slot('differential', 1)}.matches('.off.on') && document.querySelectorAll('.boards .tag.trip').length === 1 && document.querySelectorAll('.boards .slot.breaker.dead').length > 1`, 'the differential tripped, its circuits off');
  await sleep(400);
  await shot('tripped');
  await press('document.querySelector("aside.panel [data-all]")', 'back to the whole board');
  await waitFor('document.querySelectorAll("aside.panel .cuts button").length === 1 && document.activeElement === document.querySelector("aside.panel h2")', 'what is cut, the focus on the title');
  await shot('list');
  await press('document.querySelector("aside.panel .cuts button")', 'the tripped differential in the list');
  await press('document.querySelector("aside.panel [data-flip]")', 'arming it');
  await waitFor(`${off} === 0`, 'armed again');

  // Cut above: the second differential says so, and its test button does nothing.
  await focus(slot('differential', 0));
  await point(`${slot('differential', 0)}.querySelector('.lever .well')`, 'the lever of the head differential');
  await waitFor(`${off} === 1 && document.querySelectorAll('.boards .slot.dead').length === document.querySelectorAll('.boards .slot').length - 1`, 'everything off behind the head');
  await page.evaluate(`(${slot('differential', 1)}).dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  await waitFor('document.querySelector("aside.panel [data-test]")?.disabled && document.querySelectorAll("aside.panel .acts").length === 2', 'a differential cut from above');
  await sleep(400);
  await shot('above');
  await press('document.querySelectorAll("aside.panel .acts")[1].querySelector("button")', 'going to what cuts it');
  await waitFor(`${slot('differential', 0)}.matches('.on')`, 'the head differential shown');
  await press('document.querySelector("aside.panel [data-flip]")', 'arming the head');
  await waitFor(`${off} === 0`, 'the head armed');

  // Board devices work from the board too, and a timer goes off by itself.
  const devices = await page.evaluate('document.querySelectorAll(".boards .slot.device").length');
  if (!devices) throw new Error('The example has no board device to work');
  const state = `${slot('device', 0)}.querySelector('text.state').textContent`;
  const before = await page.evaluate(state);
  await focus(slot('device', 0));
  await point(`${slot('device', 0)}.querySelector('.nose')`, 'a board device');
  await waitFor(`${state} !== ${JSON.stringify(before)} && ${slot('device', 0)}.matches('.on') && document.querySelectorAll('.boards .slot.on').length === 1`, 'the board device worked and chosen');
  await shot('device');

  await press('[...document.querySelectorAll("aside.panel [data-all]")][0]', 'the overview');
  await press('document.querySelector("aside.panel .again")', 'starting over');
  await waitFor(`${state} === ${JSON.stringify(before)}`, 'everything back at rest');
  await press('document.querySelector("[data-trial]")', 'stopping the trial');
  await waitFor('!document.querySelector("aside.panel") && !!document.querySelector(".boards [data-add]")', 'the board as before');
}
