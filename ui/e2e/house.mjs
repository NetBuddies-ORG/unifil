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
  await waitFor(`${tags} > 5`, 'labels on the devices');
  await go('[data-look=labels]', 'labels off');
  await waitFor(`${tags} === 0`, 'no label left');
  await go('[data-look=labels]', 'labels back');

  // Back inside; Escape goes from the visit to the level, then to the plan.
  await mode(3, 'Visite from the 3D view');
  await waitFor(`!!document.querySelector('.house.within') && ${on(3)}`, 'inside again');
  await sleep(100);
  for (let i = 0; i < 3 && await page.evaluate('!!document.querySelector(".house.within")'); i += 1) { await escape(); await sleep(150); }
  await waitFor(`!document.querySelector('.house.within') && ${on(2)}`, 'Escape leaves the room');
  await escape();
  await waitFor(`!document.querySelector('.houseview') && ${on(1)}`, 'Escape goes back to the plan');
}
