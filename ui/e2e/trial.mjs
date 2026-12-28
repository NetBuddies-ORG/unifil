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

  // Loads: the current follows what is switched on; too much on one breaker opens it after a few seconds.
  const lcd = 'Number(document.querySelector(".boards [data-watts]").dataset.watts)';
  const choose = async (name) => page.evaluate(`document.querySelector('.boards .slot.breaker[data-n="${name}"], .boards .slot.breaker[aria-label*="${name}"]').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  const quiet = await page.evaluate(lcd);
  await choose('Prises RDC');
  await waitFor('document.querySelectorAll("aside.panel .load input").length > 2', 'the appliances of the circuit');
  const count = await page.evaluate('document.querySelectorAll("aside.panel .load input").length');
  for (let i = 0; i < count; i++) await press(`document.querySelectorAll('aside.panel .load input')[${i}]`, 'an appliance');
  await waitFor(`${lcd} === ${quiet} + 3350 && ${warned} === false`, 'the power of the circuit on the meter');
  await sleep(500);
  await shot('loads');
  // Everything on at once: each breaker of the example holds, its head differential and the supply do not.
  const all = await page.evaluate('[...document.querySelectorAll(".boards .slot.breaker")].length');
  for (let i = 0; i < all; i++) {
    await page.evaluate(`document.querySelectorAll('.boards .slot.breaker')[${i}].dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
    await sleep(30);
    for (let k = 0; ; k++) {
      const left = await page.evaluate(`(() => { const e = [...document.querySelectorAll('aside.panel .load input')].find((x) => !x.checked); e?.click(); return !!e; })()`);
      if (!left || k > 8) break;
      await sleep(40);
    }
  }
  await press('document.querySelector("aside.panel [data-all]")', 'the overview, everything on');
  await waitFor(`${warned} && document.querySelectorAll('aside.panel [data-over]').length > 0 && !!document.querySelector('.boards .tag.hot .gauge .fill')`, 'the overloads listed and drawn');
  await shot('over');
  await press('document.querySelector("aside.panel [data-over]")', 'what is overloaded');
  await waitFor('!!document.querySelector("aside.panel .strain")', 'what an overload means');
  await sleep(300);
  await shot('strain');
  await press('document.querySelector("aside.panel [data-all]")', 'the overview');
  await press('document.querySelector("aside.panel .again")', 'starting over');
  await waitFor(`${state} === ${JSON.stringify(before)}`, 'everything back at rest');
  await press('document.querySelector("[data-trial]")', 'stopping the trial');
  await waitFor('!document.querySelector("aside.panel") && !!document.querySelector(".boards [data-add]")', 'the board as before');

  // Faults: a small leak holds, two of them open the differential, which opens again while they last; a short circuit opens
  // the breaker alone. The insulation is only measured with the breaker of the circuit cut.
  await press('document.querySelector("[data-trial]")', 'a trial for the faults');
  await waitFor('!!document.querySelector("aside.panel .pfoot")', 'the trial panel');
  const see = (expression) => page.evaluate(`(${expression}).dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  const reading = 'document.querySelector("aside.panel [data-reading]").textContent';
  const flip = 'document.querySelector("aside.panel [data-flip]")';
  const breakerAt = async (n) => { await see(slot('breaker', n)); await waitFor('!!document.querySelector("aside.panel [data-fault]")', 'the faults of a circuit'); };
  // Two circuits behind the differential of 30 mA that follows the head, found by cutting it.
  await see(slot('differential', 1));
  await press(flip, 'cutting the second differential');
  await waitFor('document.querySelectorAll(".boards .slot.breaker.dead").length > 1', 'its circuits off');
  const [x, y] = await page.evaluate('[...document.querySelectorAll(".boards .slot.breaker")].flatMap((e, i) => (e.matches(".dead") ? [i] : [])).slice(0, 2)');
  await press(flip, 'arming it');
  await breakerAt(x);
  await waitFor(`${reading}.startsWith('230')`, 'the voltage of a live circuit');
  await press('document.querySelector("aside.panel [data-fault=\'1\']")', 'a small leak');
  await sleep(300);
  if (await page.evaluate(`${off} !== 0`)) throw new Error('A leak of 15 mA opened something');
  await press('document.querySelector("aside.panel [data-tool=earth]")', 'the insulation');
  await waitFor(`${reading}.startsWith('-')`, 'no insulation under power');
  await page.evaluate('document.querySelector("aside.panel .danger").scrollIntoView({ block: "end" })');
  await shot('measure');
  await breakerAt(y);
  await press('document.querySelector("aside.panel [data-fault=\'1\']")', 'a second small leak');
  await waitFor(`${off} === 1 && ${slot('differential', 1)}.matches('.off')`, 'the differential opened by both leaks');
  await see(slot('differential', 1));
  await sleep(300);
  await shot('leak');
  await press(flip, 'arming with the leaks still there');
  await waitFor(`!!document.querySelector('aside.panel [data-again]') && ${off} === 1`, 'open again, and why');
  await breakerAt(y);
  await press(flip, 'cutting one of the two circuits');
  await waitFor(`${reading}.includes('k')`, 'its insulation');
  await press('document.querySelector("aside.panel [data-fault=\'0\']")', 'no fault any more');
  await see(slot('differential', 1));
  await press(flip, 'arming the differential');
  await waitFor(`${off} === 1 && !!document.querySelector('aside.panel [data-leak="15"]')`, 'the differential holds, with one leak left');
  await breakerAt(x);
  await press('document.querySelector("aside.panel [data-fault=\'3\']")', 'a short circuit');
  await waitFor(`${off} === 2 && ${slot('breaker', x)}.matches('.off') && ${reading}.startsWith('0')`, 'the breaker alone opened');
  await sleep(300);
  await shot('short');
  await press('document.querySelector("aside.panel [data-all]")', 'the overview');
  await waitFor('document.querySelectorAll("aside.panel [data-faulty]").length === 1', 'the fault in the overview');
  await press('document.querySelector("[data-trial]")', 'stopping the trial');
  await waitFor('!document.querySelector("aside.panel")', 'the trial over');

  // Ready-made situations: each starts the trial over. The hunt names no circuit before every other one has power again.
  await press('document.querySelector("[data-trial]")', 'a trial for the situations');
  await waitFor('document.querySelectorAll("aside.panel [data-situation]").length === 4', 'the four situations');
  await page.evaluate('document.querySelector("aside.panel .sits").scrollIntoView({ block: "end" })');
  await shot('situations');
  const situation = async (key) => {
    if (await page.evaluate('!!document.querySelector("aside.panel [data-all]")')) await press('document.querySelector("aside.panel [data-all]")', 'the overview');
    await press(`document.querySelector('aside.panel [data-situation="${key}"]')`, `the situation ${key}`);
  };
  await situation('winter');
  await waitFor('!!document.querySelector("aside.panel .strain") && document.querySelectorAll("aside.panel [data-over]").length > 0', 'too much at once');
  await sleep(300);
  await shot('winter');
  await situation('sockets');
  await waitFor(`document.querySelectorAll('aside.panel .load input').length > 1 && [...document.querySelectorAll('aside.panel .load input')].every((e) => e.checked)`, 'a loaded circuit of sockets');
  await situation('leak');
  await waitFor(`${off} === 1 && document.querySelectorAll('aside.panel [data-faulty]').length === 1`, 'the appliance that leaks');
  await situation('hunt');
  await waitFor(`${off} === 1 && !!document.querySelector('aside.panel [data-hunt=looking]') && !document.querySelector('aside.panel [data-faulty]')`, 'a hidden leak');
  if (await page.evaluate('document.querySelector("aside.panel .pbody").scrollTop > 0')) throw new Error('What to do is out of sight');
  await sleep(300);
  await shot('hunt');
  const tripped = await page.evaluate('[...document.querySelectorAll(".boards .slot.differential")].findIndex((e) => e.matches(".off"))');
  const suspects = await page.evaluate('[...document.querySelectorAll(".boards .slot.breaker")].flatMap((e, i) => (e.matches(".dead") ? [i] : []))');
  const work = async (kind, n) => { await see(slot(kind, n)); await sleep(60); await press(flip, `the lever of ${kind} ${n}`); await sleep(60); };
  for (const n of suspects) await work('breaker', n);
  if (await page.evaluate('!!document.querySelector("aside.panel [data-fault]")')) throw new Error('The faults show during a hunt');
  await work('differential', tripped);
  for (const n of suspects) {
    await work('breaker', n);
    if (await page.evaluate(`${slot('differential', tripped)}.matches('.off')`)) { await work('breaker', n); await work('differential', tripped); }
  }
  await waitFor(`${off} === 1 && !!document.querySelector('aside.panel [data-hunt=found]')`, 'the leaking circuit found');
  await sleep(300);
  await shot('found');
  await press('document.querySelector("[data-trial]")', 'stopping the trial');
  await waitFor('!document.querySelector("aside.panel")', 'the trial over');

  // The hob on a breaker of 20 A instead of 32 A: it opens by itself, says why, and opens again while the hob stays on.
  const tab = (n) => press(`document.querySelectorAll('.viewbar .seg button')[${n}]`, 'a view');
  await tab(1);
  const cell = `[...document.querySelectorAll('table tbody tr select')].find((s) => s.value === '32' && [...s.options].some((o) => o.value === '20'))`;
  await waitFor(`!!${cell}`, 'the breaker of the hob in the list');
  await press(`(() => { const s = ${cell}; return { click() { s.value = '20'; s.dispatchEvent(new Event('change', { bubbles: true })); } }; })()`, 'a smaller breaker');
  await sleep(400);
  await tab(2);
  await waitFor('!!document.querySelector(".boards .slot.breaker")', 'the board again');
  await press('document.querySelector("[data-trial]")', 'the trial again');
  await waitFor('!!document.querySelector("aside.panel .pfoot")', 'the trial panel');
  await page.evaluate(`${slot('breaker', 0)}.dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  await press('document.querySelector("aside.panel .load input")', 'the hob');
  await waitFor(`!!document.querySelector('aside.panel .lines .trips') && ${off} === 0`, 'the overload before the breaker opens');
  await shot('trips');
  await waitFor(`${off} === 1 && document.querySelectorAll('.boards .tag.trip').length === 1`, 'the breaker opened by the overload');
  await sleep(300);
  await shot('overload');
  await press('document.querySelector("aside.panel [data-flip]")', 'arming it with the hob still on');
  await waitFor(`${off} === 0`, 'armed for a moment');
  await waitFor(`${off} === 1`, 'open again');
  await press('document.querySelector("aside.panel .load input")', 'the hob off');
  await press('document.querySelector("aside.panel [data-flip]")', 'arming it for good');
  await sleep(6000);
  if (await page.evaluate(`${off} !== 0`)) throw new Error('The breaker opened without an overload');
  await press('document.querySelector("[data-trial]")', 'stopping the trial');
  await waitFor('!document.querySelector("aside.panel")', 'the trial over');
  await press('document.querySelector(\'button[aria-label="Annuler"], button[aria-label="Ongedaan maken"]\')', 'the breaker as before');
}
