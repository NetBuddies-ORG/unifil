// « 2D | 3D | Visite » and what each one shows (docs/adr/0053-vue-3d.md), on the Plan step of the example project.
// Called from `journey.mjs`. Texts are not read, so it runs in any language.
import { setTimeout as sleep } from 'node:timers/promises';

export async function houseJourney({ page, waitFor, click, shot = async () => {} }) {
  if (!await page.evaluate('!!document.createElement("canvas").getContext("webgl2")')) { console.log('3D view not checked: this browser has no WebGL 2.'); return; }
  const go = (selector, name) => click(`(() => { const e = document.querySelector(${JSON.stringify(selector)}); if (!e || e.disabled) return false; e.click(); return true; })()`, name);
  const mode = (n, name) => click(`(() => { const e = document.querySelectorAll('.modeseg button')[${n - 1}]; if (!e) return false; e.click(); return true; })()`, name);
  const on = (n) => `document.querySelectorAll('.modeseg button')[${n - 1}].getAttribute('aria-pressed') === 'true'`;
  const ready = '!!document.querySelector(".houseview canvas") && !document.querySelector(".housewait")';
  const escape = () => page.evaluate('(document.activeElement?.blur(), window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", code: "Escape", bubbles: true })))');
  const looks = '[...document.querySelectorAll(".barmenu [data-look]")].map((b) => b.dataset.look).join()';

  // Straight to the visit, from the flat plan.
  await mode(3, 'Visite from the plan');
  await waitFor(on(3), 'Visite chosen while the view loads');
  await waitFor(`${ready} && !!document.querySelector('.house.within') && ${on(3)}`, 'inside a room', 60_000);
  await go('.viewbtn', 'what the visit shows');
  await waitFor(`${looks} === 'marks,night,listed'`, 'the choices of the visit');
  await go('[data-look=night]', 'night');
  await waitFor('!!document.querySelector(".house .veil.dark") && document.querySelector("[data-look=night]").getAttribute("aria-pressed") === "true"', 'the night');
  await go('[data-look=listed]', 'the lights of the room');
  await waitFor('!!document.querySelector(".house .lamps")', 'the list of the lights');
  await sleep(600);
  await shot('visit');

  // From above: its own choices; the garden goes and comes back.
  await mode(2, '3D from the visit');
  await waitFor(`!document.querySelector('.house.within') && ${on(2)}`, 'the level from above');
  if (!await page.evaluate('!!document.querySelector(".barmenu")')) await go('.viewbtn', 'what the 3D view shows');
  await waitFor(`${looks} === 'labels,grounds,through'`, 'the choices from above');
  await sleep(600);
  await shot('above');
  const tags = '[...document.querySelectorAll(".house .tag")].filter((e) => getComputedStyle(e).visibility === "visible").length';
  await waitFor(`${tags} === 0 && !document.querySelector('.wrap > .list')?.offsetWidth`, 'a bare picture, without the column');
  await go('[data-look=labels]', 'labels on');
  await waitFor(`${tags} > 5`, 'labels on the devices');
  await go('[data-look=labels]', 'labels off');
  await waitFor(`${tags} === 0`, 'no label left');
  await go('.viewbtn', 'the menu closed');

  // Pointing at a device names it, and a click there opens its card.
  const area = await page.evaluate('(() => { const r = document.querySelector(".house canvas").getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; })()');
  let found = null;
  for (let i = 0; i < 120 && !found; i += 1) {
    const x = area.x + area.w * (0.3 + 0.04 * (i % 12)), y = area.y + area.h * (0.25 + 0.05 * Math.floor(i / 12));
    await page.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    await sleep(40);
    if (await page.evaluate('!!document.querySelector(".house .tip")')) found = { x, y };
  }
  if (!found) throw new Error('No device was named under the pointer');
  await shot('tip');
  for (const type of ['mousePressed', 'mouseReleased']) await page.send('Input.dispatchMouseEvent', { type, ...found, button: 'left', clickCount: 1 });
  await waitFor('!!document.querySelector(".wrap aside.card") && !document.querySelector(".house .tip") && !document.querySelector(".house .pill")', 'its card, and the first advice gone');
  // What it controls, or what controls it, is named with it.
  await waitFor('getComputedStyle(document.querySelector(".house .tag.on") ?? document.body).position === "absolute" && getComputedStyle(document.querySelector(".house .tag.on")).visibility === "visible"', 'the chosen device with its label');
  await escape();

  // The small plan turns with the house, and leads into its rooms, with the keyboard too.
  const turned = 'document.querySelector(".mini .map g").getAttribute("transform")', before = await page.evaluate(turned);
  await go('.mini .turns button', 'turn left');
  await waitFor(`${turned} !== ${JSON.stringify(before)}`, 'the small plan turned');
  await page.evaluate('document.querySelector(".mini [data-room]").focus()');
  await waitFor('document.activeElement.getAttribute("aria-label").includes(document.querySelector(".mini .name").textContent)', 'the name of the room');
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
  await waitFor(`!!document.querySelector('.house.within') && ${on(3)}`, 'inside the room of the small plan');
  await mode(2, '3D again');
  await waitFor(`!document.querySelector('.house.within')`, 'above again');

  // Back inside; Escape goes from the visit to the level, then to the plan.
  await mode(3, 'Visite from the 3D view');
  await waitFor(`!!document.querySelector('.house.within') && ${on(3)}`, 'inside again');
  await sleep(100);
  for (let i = 0; i < 3 && await page.evaluate('!!document.querySelector(".house.within")'); i += 1) { await escape(); await sleep(150); }
  await waitFor(`!document.querySelector('.house.within') && ${on(2)}`, 'Escape leaves the room');
  await escape();
  await waitFor(`!document.querySelector('.houseview') && ${on(1)}`, 'Escape goes back to the plan');
}
