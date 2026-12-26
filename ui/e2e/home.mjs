// The sections of the home page that act on several projects at once. Called by `journey.mjs`, in French.

/** The trash (docs/adr/0034-corbeille-des-projets.md): needs at least two kept projects, and gives back at least one. */
export async function trashJourney({ page, waitFor, click, url, shot = async () => {} }) {
  const rows = 'document.querySelectorAll(".page tbody tr").length';
  const nav = (label) => click(`(() => { const b = [...document.querySelectorAll('.home nav button')].find((x) => x.querySelector('.label')?.textContent.trim() === '${label}'); if (!b) return false; b.click(); return true; })()`, `the section ${label}`);
  const button = (label, within = '.page') => `(() => { const b = [...document.querySelectorAll('${within} button')].find((x) => x.textContent.trim() === '${label}'); if (!b || b.disabled) return false; b.click(); return true; })()`;
  const projects = 'document.querySelectorAll(".projects button.more").length';
  const trashOne = async () => {
    const before = await page.evaluate(projects);
    await click(`(() => { const b = document.querySelector('.projects button.more'); if (!b) return false; b.click(); return true; })()`, 'the menu of a project');
    await waitFor('!!document.querySelector(".menu[role=menu]")', 'the menu open');
    await click(button('Mettre à la corbeille', '.menu'), 'to the trash');
    await waitFor(`${projects} === ${before - 1} && !document.querySelector(".menu")`, 'the project gone from the list');
  };

  await page.send('Page.navigate', { url });
  await waitFor(`!!document.querySelector(".home") && !document.querySelector(".splash") && ${projects} >= 2`, 'the kept projects');
  const kept = await page.evaluate(projects);
  await nav('Corbeille');
  await waitFor('!!document.querySelector(".void button")', 'the empty trash');
  await shot('empty');
  await click(button('Voir mes projets'), 'back to the projects');
  await waitFor(`${projects} === ${kept}`, 'the projects again');
  await trashOne();
  await trashOne();
  await nav('Corbeille');
  await waitFor(`${rows} === 2 && !document.querySelector(".bulk")`, 'two projects in the trash');

  // Both ticked at once, restored together.
  await click(`(() => { document.querySelector('.page thead input').click(); return true; })()`, 'choosing all');
  await waitFor('/^2 choisis/.test(document.querySelector(".bulk")?.textContent.trim())', 'both chosen');
  await shot('picked');
  await click(button('Restaurer', '.bulk'), 'restoring both');
  await waitFor('!!document.querySelector(".void") && /^2 projets/.test(document.querySelector(".page .ok")?.textContent)', 'both restored');
  await nav('Projets');
  await waitFor(`${projects} === ${kept}`, 'both back among the projects');

  // Removing for good asks first, says how many, and "Annuler" keeps everything.
  await trashOne();
  await trashOne();
  await nav('Corbeille');
  await waitFor(`${rows} === 2`, 'two projects in the trash again');
  await click(`(() => { document.querySelector('.page tbody input').click(); return true; })()`, 'choosing one');
  await waitFor('document.querySelector(".page thead input").indeterminate', 'the header half ticked');
  await click(button('Supprimer définitivement', '.bulk'), 'asking to remove it');
  await waitFor('document.querySelector(".bulk")?.getAttribute("role") === "alertdialog" && document.activeElement?.textContent.trim() === "Annuler"', 'the question, the focus on the safe answer');
  await shot('confirm');
  await click(button('Annuler', '.bulk'), 'keeping it');
  await waitFor(`${rows} === 2 && document.querySelector(".bulk")?.getAttribute("role") === "group"`, 'nothing removed');
  await click(button('Supprimer définitivement', '.bulk'), 'asking again');
  await click(button('Supprimer définitivement', '.bulk'), 'removing it for good');
  await waitFor(`${rows} === 1 && !document.querySelector(".bulk")`, 'one removed, the other kept');
  await click(button('Restaurer', '.page tbody'), 'restoring the last one');
  await waitFor('!!document.querySelector(".void")', 'the trash empty again');
}

/** The project list (docs/adr/0046-plusieurs-projets-sur-le-web.md): needs at least two kept projects, and leaves them. */
export async function projectsJourney({ page, waitFor, click, url, shot = async () => {} }) {
  const rows = 'document.querySelectorAll(".projects .row").length';
  const button = (label, within) => `(() => { const b = [...document.querySelectorAll('${within} button')].find((x) => x.textContent.trim() === '${label}'); if (!b || b.disabled) return false; b.click(); return true; })()`;
  await page.send('Page.navigate', { url });
  await waitFor(`!!document.querySelector(".home") && !document.querySelector(".splash") && ${rows} >= 2`, 'the list of projects');
  const kept = await page.evaluate(rows);

  // All of them to the trash at once; one "Annuler" brings them all back.
  await click(`(() => { document.querySelector('.projects .head input').click(); return true; })()`, 'choosing every project');
  await waitFor(`document.querySelectorAll(".projects .row.picked").length === ${kept} && !!document.querySelector(".bulk")`, 'every project chosen');
  await shot('picked');
  await click(button('Mettre à la corbeille', '.bulk'), 'all to the trash');
  await waitFor('!document.querySelector(".projects .row") && !!document.querySelector(".undo button")', 'no project left, and a way back');
  await click(button('Annuler', '.undo'), 'undoing it');
  await waitFor(`${rows} === ${kept} && !document.querySelector(".undo")`, 'every project back');

  // Pinned together, then no longer.
  const pinned = 'document.querySelector(".projects .group")?.textContent.startsWith("Épinglés")';
  for (const [label, want] of [['Épingler', `${pinned} === true`], ['Ne plus épingler', `${pinned} === false`]]) {
    await click(`(() => { document.querySelector('.projects .head input').click(); return true; })()`, 'choosing every project again');
    await waitFor('!!document.querySelector(".bulk")', 'the actions');
    await click(button(label, '.bulk'), label);
    await waitFor(`${want} && !document.querySelector(".bulk")`, label);
  }

  // A chosen project that the search hides is not acted upon.
  await click(`(() => { document.querySelector('.projects .row input').click(); return true; })()`, 'choosing one');
  await waitFor('!!document.querySelector(".bulk")', 'one chosen');
  const search = (text) => page.evaluate(`(() => { const i = document.querySelector('.projects input[type=search]'); i.value = '${text}'; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await search('zzzz');
  await waitFor(`${rows} === 0 && !document.querySelector(".bulk")`, 'nothing found, nothing to act on');
  await search('');
  await waitFor(`${rows} === ${kept}`, 'the whole list');

  // Sorted by client: one run, no periods; the choice is kept by the device.
  const sort = (v) => page.evaluate(`(() => { const s = document.querySelector('.projects .sort select'); s.value = '${v}'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sort('client');
  await waitFor(`${rows} === ${kept} && !document.querySelector(".projects .group")`, 'one run of projects');
  await page.send('Page.reload');
  await waitFor(`!document.querySelector(".splash") && document.querySelector(".projects .sort select")?.value === "client" && ${rows} === ${kept}`, 'the order kept after a reload');
  await sort('date');
  await waitFor('!!document.querySelector(".projects .group")', 'the periods again');

  // The two menus: "Dupliquer…" offers its two ways in place, the arrow offers the other ways to start.
  await click(`(() => { document.querySelector('.projects button.more').click(); return true; })()`, 'the menu of a project');
  await waitFor('document.querySelectorAll(".menu [role=menuitem]").length === 4', 'four actions');
  await shot('menu');
  await click(`(() => { document.querySelector('.menu [data-copies]').click(); return true; })()`, 'duplicating');
  await waitFor('document.querySelectorAll(".menu [role=menuitem]").length === 2 && document.activeElement?.matches(".menu [role=menuitem]")', 'the two ways to duplicate');
  await click(`(() => { document.querySelector('.scrim').click(); return true; })()`, 'closing the menu');
  await waitFor('!document.querySelector(".menu")', 'the menu closed');
  await click(`(() => { document.querySelector('[data-starts]').click(); return true; })()`, 'the other ways to start');
  await waitFor('document.querySelectorAll(".menu [role=menuitem]").length === 3', 'template, file, other software');
  await shot('starts');
  await click(`(() => { document.querySelector('.scrim').click(); return true; })()`, 'closing it');
  await waitFor('!document.querySelector(".menu")', 'the second menu closed');
}

/** The project step (docs/04-ux.md): every value is changed in place. Starts on a new project, and leaves it empty. */
export async function projectJourney({ page, waitFor, click, shot = async () => {} }) {
  const values = () => page.evaluate('JSON.stringify([...document.querySelectorAll(".form input.value")].map((i) => i.value))').then(JSON.parse);
  const state = 'document.querySelector(".end .state")?.textContent';
  const missing = async () => Number(/^\d+/.exec(await page.evaluate(state))?.[0] ?? 0);
  const type = async (text) => { await page.send('Input.insertText', { text }); };
  const enter = async () => { for (const kind of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type: kind, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 }); };
  const empty = await values();
  const before = await missing();
  await shot('empty');

  // Street, number, locality, in a row: Enter keeps a value and goes on to the next one.
  await page.evaluate('document.querySelector(".form input.value").focus()');
  for (const text of ['Rue Fictive', '12 bte 3', '5000 Namur']) { await type(text); await enter(); }
  await waitFor('document.querySelector("h1")?.textContent === "Rue Fictive 12 bte 3"', 'the address as the title');
  await waitFor(`Number(/^\\d+/.exec(${state})?.[0] ?? 0) === ${before - 1}`, 'the address complete, counted once');
  if (!(await page.evaluate('document.activeElement === document.querySelectorAll(".form input.value")[3]'))) throw new Error('Enter did not go on to the next value');
  await shot('address');

  // The locality is one value and one step: a single undo empties both of its fields.
  const undo = () => page.evaluate('[...document.querySelectorAll("header button")].find((b) => b.getAttribute("aria-label")?.startsWith("Annuler")).click()');
  await undo();
  await waitFor('document.querySelectorAll(".form input.value")[2].value === ""', 'the locality undone at once');
  await undo();
  await undo();
  await waitFor(`JSON.stringify([...document.querySelectorAll(".form input.value")].map((i) => i.value)) === ${JSON.stringify(JSON.stringify(empty))}`, 'the project as it was');

  // Suggestions: a locality is found by its name in the other language, Enter takes it; Escape keeps what is written.
  const third = 'document.querySelectorAll(".form input.value")[2]';
  const options = `[...${third}.parentElement.querySelectorAll("[role=option]")]`;
  const key = async (name, code) => { for (const kind of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type: kind, key: name, code: name, windowsVirtualKeyCode: code }); };
  await page.evaluate(`${third}.focus()`);
  await type('anvers');
  await waitFor(`${options}[0]?.getAttribute("aria-selected") === "true" && ${third}.getAttribute("aria-expanded") === "true"`, 'the localities offered');
  await shot('localities');
  await enter();
  await waitFor(`${third}.value === "2000 Antwerpen"`, 'the locality taken');
  await undo();
  await waitFor(`${third}.value === ""`, 'the suggestion undone at once');
  await page.evaluate(`${third}.focus()`);
  await type('namu');
  await waitFor(`${options}.length > 0`, 'the localities offered again');
  await key('Escape', 27);
  await waitFor(`${options}.length === 0`, 'the suggestions closed');
  await enter();
  await waitFor(`${third}.value === "namu" && !!document.querySelector(".end .state")`, 'what was written, kept');
  await undo();
  await waitFor(`${third}.value === ""`, 'the locality empty again');
  // With the mouse: a click takes the second one.
  await page.evaluate(`${third}.focus()`);
  await type('5000');
  await waitFor(`${options}.length === 2 && !${options}.some((o) => o.getAttribute("aria-selected") === "true")`, 'two localities for one code, none chosen');
  const spot = JSON.parse(await page.evaluate(`(() => { const b = ${options}[0].getBoundingClientRect(); return JSON.stringify({ x: b.x + b.width / 2, y: b.y + b.height / 2 }); })()`));
  for (const kind of ['mousePressed', 'mouseReleased']) await page.send('Input.dispatchMouseEvent', { type: kind, ...spot, button: 'left', clickCount: 1 });
  await waitFor(`${third}.value === "5000 Namur" && ${options}.length === 0`, 'the locality taken with the mouse');
  await undo();
  await waitFor(`JSON.stringify([...document.querySelectorAll(".form input.value")].map((i) => i.value)) === ${JSON.stringify(JSON.stringify(empty))}`, 'the project empty again');

  // The name of the project in the bar opens the file and template sheet; Escape closes it.
  await click('(() => { document.querySelector("[data-project-file]").click(); return true; })()', 'the name of the project');
  await waitFor('!!document.querySelector("#project-file form") && document.activeElement?.id === "project-file"', 'the file and template sheet');
  await shot('file');
  for (const kind of ['keyDown', 'keyUp']) await page.send('Input.dispatchKeyEvent', { type: kind, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await waitFor('!document.querySelector("#project-file") && document.activeElement?.getAttribute("aria-haspopup") === "dialog"', 'the sheet closed, focus on its button');
}

/** The templates (docs/04-ux.md): what one holds is seen before it is used; a personal one is renamed and deleted. */
export async function templatesJourney({ page, waitFor, click, url, shot = async () => {} }) {
  const press = (selector, what) => click(`(() => { const b = document.querySelector(${JSON.stringify(selector)}); if (!b || b.disabled) return false; b.click(); return true; })()`, what);
  const nav = (n) => press(`.rail nav button:nth-of-type(${n})`, 'a section of the home page');
  const items = (id) => `[...document.querySelectorAll('[aria-labelledby="${id}"] .item')]`;
  const title = 'document.querySelector(".panel .title h2")?.textContent';
  const choose = (i) => click(`(() => { const b = ${items('tpl-builtin')}[${i}]; if (!b) return false; b.click(); return true; })()`, 'a template');
  await page.send('Page.navigate', { url });
  await waitFor('!!document.querySelector(".rail nav button") && !document.querySelector(".splash")', 'the home page');
  await nav(2);

  // The example first, then a house: its real diagram with its texts, its plan, its circuits.
  await waitFor(`${items('tpl-builtin')}.length === 7 && !!document.querySelector(".view svg text")`, 'the templates, the first one drawn');
  await choose(1);
  await waitFor(`${title} === ${items('tpl-builtin')}[1].querySelector("b").textContent && document.querySelectorAll(".view svg use").length > 10`, 'the house drawn');
  await shot('diagram');
  await press('#tpl-tab-plan', 'its plan');
  await waitFor('document.querySelector(".view img")?.naturalWidth > 0', 'the plan drawn');
  await shot('plan');
  await press('#tpl-tab-circuits', 'its circuits');
  await waitFor('document.querySelectorAll(".view tbody tr").length > 5 && [...document.querySelectorAll(".view tbody td")].every((d) => d.textContent.trim())', 'the circuits listed');
  await shot('circuits');
  // The view stays when another template is chosen; the one to verify says so.
  await choose(6);
  await waitFor('!!document.querySelector(".band .state.warn") && !!document.querySelector(".view tbody tr")', 'the solar template, to verify');
  await choose(1);
  await waitFor('document.querySelectorAll(".view tbody tr").length > 5', 'the house again');

  // Used, then kept as a personal template.
  await press('[data-use]', 'using the template');
  await waitFor('!!document.querySelector("[data-project-file]") && !!document.querySelector("svg.screen")', 'the new project, on its installation');
  await press('[data-project-file]', 'the file and template sheet');
  await waitFor('!!document.querySelector("#project-file form")', 'the sheet');
  await page.evaluate('document.querySelector("#project-file form input").focus()');
  await page.send('Input.insertText', { text: 'Ma maison <b>type</b>' });
  await press('#project-file form button', 'saving the template');
  await waitFor('!!document.querySelector("#project-file .done")', 'the template saved');
  await page.send('Page.navigate', { url });
  await waitFor('!!document.querySelector(".rail nav button") && !document.querySelector(".splash")', 'the home page again');
  await nav(2);
  await waitFor(`${title} === "Ma maison <b>type</b>" && !!document.querySelector(".view svg text") && document.querySelectorAll("[role=tab]").length === 2`, 'the personal template, without a plan');
  await shot('mine');
  await press('[data-rename]', 'renaming');
  await waitFor('document.activeElement?.matches(".rename input")', 'the name selected');
  await page.send('Input.insertText', { text: 'Villa' });
  await press('.rename button[type=submit]', 'the new name');
  await waitFor(`${title} === "Villa" && ${items('tpl-mine')}[0]?.querySelector("b").textContent === "Villa" && document.activeElement?.matches("[data-rename]")`, 'renamed');
  await press('[data-delete]', 'deleting');
  await waitFor('document.activeElement?.matches(".band .cancel")', 'the question, on the harmless answer');
  await shot('delete');
  await press('.band .danger', 'the deletion');
  await waitFor(`${items('tpl-mine')}.length === 0 && !!document.querySelector('[aria-labelledby="tpl-mine"] .sub') && document.activeElement?.matches(".item")`, 'the template deleted');
}
