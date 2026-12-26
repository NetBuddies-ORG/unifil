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
