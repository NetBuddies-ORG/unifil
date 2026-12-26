// The sections of the home page that act on several projects at once. Called by `journey.mjs`, in French.

/** The trash (docs/adr/0034-corbeille-des-projets.md): needs at least two kept projects, and gives back at least one. */
export async function trashJourney({ page, waitFor, click, url, shot = async () => {} }) {
  const rows = 'document.querySelectorAll(".page tbody tr").length';
  const nav = (label) => click(`(() => { const b = [...document.querySelectorAll('.home nav button')].find((x) => x.textContent.trim() === '${label}'); if (!b) return false; b.click(); return true; })()`, `the section ${label}`);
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
