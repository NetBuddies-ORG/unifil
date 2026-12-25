<script lang="ts">
  // Étape Installation, vue « Liste des circuits » : les lignes composées par le cœur (`View.rows`, les mêmes que
  // la liste imprimée du dossier), réglables case par case. Chaque changement est une commande du cœur ; rien n'est
  // calculé ici, sauf le regroupement des lignes qui se suivent sous le même tableau et le même différentiel.
  import { tick } from 'svelte';
  import { reference, t } from './i18n';
  import { articleOf, noArticleKey, quickFix, solutionKey } from './findings';
  import type { Circuit, Command, Finding, Row, Target, View } from './types';

  interface Props {
    view: View;
    selected: Target | null;
    /** Valeurs proposées, les mêmes que dans le volet de réglages. */
    breakers: number[];
    sections: number[];
    section: (x10: number) => string;
    boardName: (board: number) => string;
    /** Le titre d'un groupe : le différentiel, ou « sur l'arrivée » d'un sous-tableau. */
    holderLabel: (holder: number) => string;
    run: (command: Command) => unknown;
    onfix: (command: Command, action: string) => unknown;
    openSource: (url: string) => Promise<void>;
    onselect: (circuit: number) => void;
    onmore: (circuit: number) => void;
    onschema: () => void;
    /** Ajoute le premier circuit ; absent s'il n'y a aucun différentiel où le poser. */
    onfirst: (() => Promise<void>) | null;
    ontemplate: () => void;
  }
  let { view, selected, breakers, sections, section, boardName, holderLabel, run, onfix, openSource, onselect, onmore, onschema, onfirst, ontemplate }: Props = $props();
  let sourceFailed = $state<string | null>(null);
  function followSource(e: MouseEvent, url: string) {
    e.preventDefault();
    e.stopPropagation();
    sourceFailed = null;
    openSource(url).catch(() => (sourceFailed = url));
  }

  const COLS = 8;
  type Line = { row: Row; c: Circuit; n: number; findings: Finding[]; board: string | null; holder: string | null };
  const lines = $derived.by(() => {
    const doc = view.document;
    const many = doc.boards.length > 1;
    const out: Line[] = [];
    let board: number | null = null, holder: number | null = null;
    for (const row of view.rows) {
      const c = doc.circuits.find((x) => x.id === row.circuit);
      if (!c) continue;
      const newBoard = row.board !== board, newHolder = newBoard || row.holder !== holder;
      board = row.board; holder = row.holder;
      out.push({ row, c, n: out.length, findings: view.findings.filter((f) => f.circuit === row.circuit), board: many && newBoard ? boardName(row.board) : null, holder: newHolder ? holderLabel(row.holder) : null });
    }
    return out;
  });
  /** Le circuit choisi, ou celui de l'élément ou de la dérivation choisis sur le schéma. */
  const current = $derived(selected?.t === 'circuit' ? selected.id : selected?.t === 'point' ? view.document.circuits.find((c) => c.branches.some((b) => b.items.some((p) => p.id === selected!.id)))?.id ?? null : selected?.t === 'branch' ? view.document.circuits.find((c) => c.branches.some((b) => b.id === selected!.id))?.id ?? null : null);

  const content = (row: Row) => row.feeds ? t('list.feeds', { board: row.feeds })
    : row.content.length ? row.content.map(([key, n]) => (n > 1 ? `${n} × ` : '') + t('kind.' + key)).join(', ') : t('list.empty');
  const cell = (column: string, row: Row) => t('list.cell', { column: t(column), letter: row.letter });

  let body = $state<HTMLElement | null>(null);
  // La ligne choisie (ici, sur le schéma ou depuis la vérification) reste visible.
  $effect(() => { const id = current; if (id !== null && body) tick().then(() => body?.querySelector(`[data-circuit="${id}"]`)?.scrollIntoView({ block: 'nearest' })); });

  /** Le premier circuit s'ajoute sans quitter la liste. Le bouton disparaît avec la liste vide : le clavier passe au
   * nom du circuit, première case à régler. */
  async function first() {
    await onfirst?.();
    await tick();
    body?.querySelector<HTMLInputElement>('input[data-r="0"][data-c="0"]')?.focus();
  }

  // Comme dans un tableur : les flèches passent d'une case à l'autre, Entrée ouvre la liste ou valide le nom.
  function onkey(e: KeyboardEvent) {
    const el = e.target as HTMLElement;
    if (el.dataset.r === undefined || e.altKey || e.ctrlKey || e.metaKey) return;
    const r = +el.dataset.r, c = +el.dataset.c!;
    const go = (dr: number, dc: number) => {
      const next = body?.querySelector<HTMLElement>(`[data-r="${r + dr}"][data-c="${c + dc}"]`);
      if (next) { e.preventDefault(); next.focus(); } else if (el.tagName === 'SELECT') e.preventDefault();
    };
    if (e.key === 'ArrowUp') go(-1, 0);
    else if (e.key === 'ArrowDown') go(1, 0);
    else if (el.tagName === 'SELECT' && e.key === 'ArrowLeft') go(0, -1);
    else if (el.tagName === 'SELECT' && e.key === 'ArrowRight') go(0, 1);
    else if (e.key === 'Enter') {
      if (el.tagName === 'SELECT') { e.preventDefault(); try { (el as HTMLSelectElement).showPicker(); } catch { /* le navigateur garde son propre geste */ } }
      else go(1, 0);
    }
  }
</script>

{#if lines.length === 0}
  <div class="none" role="note">
    <!-- Un circuit déjà dessiné, deux à venir : ce que la liste décrira. Décor, le texte dit tout. -->
    <svg viewBox="0 0 300 150" aria-hidden="true">
      <path d="M30 30h32M90 30h180M62 30l24-13M110 30v22l-9 18m9 4v36" />
      <circle class="dot" cx="62" cy="30" r="3" />
      <circle class="lamp" cx="110" cy="122" r="11" />
      <path d="M103 115l14 14m0-14l-14 14" />
      <g class="next">
        <path d="M180 30v22l-9 18m9 4v36M250 30v22l-9 18m9 4v36" />
        <circle cx="180" cy="122" r="11" /><circle cx="250" cy="122" r="11" />
      </g>
    </svg>
    <h2>{t('list.none.title')}</h2>
    <p>{t(onfirst ? 'list.none.text' : 'list.none.schema')}</p>
    <div class="acts">
      {#if onfirst}
        <button class="primary" onclick={first}>{t('add.circuit')}</button>
      {:else}
        <button class="primary" onclick={onschema}>{t('list.toSchema')}</button>
      {/if}
      <button onclick={ontemplate}>{t('list.none.template')}</button>
    </div>
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <table onkeydown={onkey}>
    <thead>
      <tr>
        <th class="letter">{t('list.letter')}</th>
        <th class="name">{t('list.name')}</th>
        <th class="breaker">{t('list.breaker')}</th>
        <th class="section">{t('list.section')}</th>
        <th class="cable">{t('list.cableType')}</th>
        <th class="laying">{t('list.laying')}</th>
        <th class="content">{t('list.content')}</th>
        <th class="more"><span class="sr">{t('list.more')}</span></th>
      </tr>
    </thead>
    <tbody bind:this={body}>
      {#each lines as { row, c, n, findings, board, holder } (row.circuit)}
        {#if board !== null}<tr class="board"><th colspan={COLS} scope="colgroup">{board}</th></tr>{/if}
        {#if holder !== null}<tr class="holder"><th colspan={COLS} scope="colgroup">{holder}</th></tr>{/if}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <tr class="row" class:on={current === c.id} class:noted={findings.length > 0 || row.notes.length > 0} data-circuit={c.id} aria-selected={current === c.id}
          onclick={() => onselect(c.id)} onfocusin={() => { if (current !== c.id) onselect(c.id); }}>
          <th class="letter" scope="row">{row.letter}</th>
          <td><input data-r={n} data-c="0" value={c.name} maxlength="60" aria-label={cell('list.name', row)} onchange={(e) => run({ type: 'rename_circuit', circuit: c.id, name: e.currentTarget.value })} /></td>
          <td>
            <select data-r={n} data-c="1" value={c.breaker_a} aria-label={cell('list.breaker', row)} onchange={(e) => run({ type: 'set_breaker', circuit: c.id, amps: +e.currentTarget.value })}>
              {#each breakers as a}<option value={a}>{a} A</option>{/each}
            </select>
          </td>
          <td>
            <select data-r={n} data-c="2" value={c.section_x10} aria-label={cell('list.section', row)} onchange={(e) => run({ type: 'set_section', circuit: c.id, section_x10: +e.currentTarget.value })}>
              {#each sections as s}<option value={s}>{section(s)}</option>{/each}
            </select>
          </td>
          <td>
            <select data-r={n} data-c="3" value={c.cable} aria-label={cell('list.cableType', row)} onchange={(e) => run({ type: 'set_cable', circuit: c.id, cable: e.currentTarget.value })}>
              {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
            </select>
          </td>
          <td>
            <select data-r={n} data-c="4" value={c.laying} aria-label={cell('list.laying', row)} onchange={(e) => run({ type: 'set_laying', circuit: c.id, laying: e.currentTarget.value })}>
              {#each view.layings as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
            </select>
          </td>
          <td class="content" title={content(row)}>{content(row)}</td>
          <td class="more"><button class="quiet" title={t('list.moreHelp', { letter: row.letter })} onclick={(e) => { e.stopPropagation(); onmore(c.id); }}>{t('list.more')}</button></td>
        </tr>
        {#if row.notes.length}
          <!-- Les notes libres du circuit, comme dans la liste imprimée : « A1 : lave-linge ». En texte. -->
          <tr class="usernotes" class:on={current === c.id}>
            <td></td>
            <td colspan={COLS - 1}>{#each row.notes as n, i}{#if i > 0} · {/if}<b>{n.label}</b>{n.label ? ' : ' : ''}{n.note}{/each}</td>
          </tr>
        {/if}
        {#each findings as f}
          {@const fix = quickFix(f, view.document)}
          {@const art = articleOf(f, view.reference)}
          <tr class="note" class:warn={f.severity === 'warning'} class:on={current === c.id}>
            <td></td>
            <td colspan={COLS - 1}>
              <div class="note-msg">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4 2.5 20h19L12 4Zm0 6v5m0 2.5v.5" /></svg>
                <b>{t(f.severity === 'warning' ? 'list.toCheck' : 'list.toFix')}</b>
                {t('finding.' + f.code, { letter: row.letter, value: f.value, limit: f.limit })}
              </div>
              <div class="note-help">
                <span class="note-sol">{t(solutionKey(f), { value: f.value, limit: f.limit })}</span>
                {#if fix}
                  {@const label = t(fix.labelKey, fix.params)}
                  <button class="note-act" onclick={(e) => { e.stopPropagation(); onfix(fix.command, label); }}>{label}</button>
                {/if}
                {#if art}
                  <a class="note-ref" href={art.url} target="_blank" rel="noopener noreferrer" onclick={(e) => followSource(e, art.url)}
                    aria-label={t('rgie.readArticleLabel', { ref: reference(f.reference), page: art.page })}>{t('findings.reference', { ref: reference(f.reference) })} · {t('rgie.readArticle', { page: art.page })} ↗</a>
                {:else if noArticleKey(f) === 'findings.advice'}
                  <small class="note-advice">{t('findings.advice')}</small>
                {/if}
              </div>
            </td>
          </tr>
        {/each}
      {/each}
    </tbody>
  </table>
  {#if sourceFailed}<p class="failed" role="alert">{t('rgie.openFailed')} <span class="url">{sourceFailed}</span></p>{/if}
{/if}

<style>
  table { width: 100%; min-width: 984px; border-collapse: separate; border-spacing: 0; table-layout: fixed; background: var(--panel); font-variant-numeric: tabular-nums; }
  th, td { padding: 0; border-bottom: 1px solid var(--line); border-right: 1px solid var(--line); text-align: left; font-weight: 400; }
  th:last-child, td:last-child { border-right: 0; }
  thead th { position: sticky; top: 0; z-index: 2; height: 36px; padding: 0 10px; background: var(--paper); border-bottom-color: var(--line-strong); font-size: 14px; font-weight: 600; color: var(--text-2); white-space: nowrap; }
  th.letter { width: 72px; }
  th.breaker { width: 96px; }
  th.section { width: 112px; }
  th.cable { width: 184px; }
  th.laying { width: 144px; }
  th.more { width: 132px; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  tr.board th { height: 44px; padding: 12px 10px 0; background: var(--panel); border-right: 0; font-size: 15px; font-weight: 650; vertical-align: middle; }
  tr.holder th { height: 32px; padding: 0 10px; background: var(--paper); border-right: 0; font-size: 14px; font-weight: 600; color: var(--text-2); }

  tr.row { cursor: default; }
  tr.row th.letter { padding: 0 10px; font-weight: 650; }
  tr.row:hover td, tr.row:hover th { background: var(--hover); }
  tr.row.on td, tr.row.on th, tr.note.on td { background: var(--accent-bg); }
  tr.row.on th.letter { box-shadow: inset 3px 0 0 var(--accent); color: var(--accent); }
  tr.row.noted td, tr.row.noted th { border-bottom-color: transparent; }

  /* Une case : le champ remplit la cellule ; au repos, un trait sous le champ dit qu'on peut y écrire (3:1, WCAG 1.4.11). */
  td input, td select { display: block; width: 100%; min-height: 43px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; box-shadow: inset 0 -1px 0 var(--line-strong); text-overflow: ellipsis; }
  td select { cursor: pointer; }
  td input:hover, td select:hover { box-shadow: inset 0 0 0 1px var(--line-strong); }
  td input:focus-visible, td select:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; background: #fff; }
  td.content { padding: 0 10px; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  td.more button { display: block; width: 100%; min-height: 43px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 14px; color: var(--accent); white-space: nowrap; }
  td.more button:hover { background: var(--accent-bg); }

  tr.usernotes td { padding: 0 10px 8px; border-right: 0; font-size: 14px; line-height: 1.4; color: var(--text-2); }
  tr.usernotes.on td { background: var(--accent-bg); }
  tr.usernotes b { font-weight: 600; }
  tr.note td { padding: 0 10px 10px; border-right: 0; font-size: 14px; line-height: 1.4; color: var(--err); }
  tr.note.warn td { color: var(--warn); }
  tr.note svg { width: 16px; height: 16px; margin-right: 4px; vertical-align: -3px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  tr.note b { margin-right: 6px; font-weight: 600; }
  .note-help { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin-top: 4px; padding-left: 20px; color: var(--text-2); }
  .note-sol { flex: 1 1 280px; }
  .note-act { min-height: 28px; padding: 0 10px; font-size: 14px; font-weight: 600; color: var(--text); background: var(--panel); border-color: var(--line-strong); white-space: nowrap; }
  .note-act:hover { background: var(--hover); }
  .note-ref { font-size: 14px; color: var(--accent); white-space: nowrap; text-decoration: none; }
  .note-ref:hover { text-decoration: underline; }
  .note-advice { font-size: 14px; color: var(--muted); }
  .failed { margin: 8px 10px; font-size: 14px; color: var(--warn); }
  .url { user-select: all; word-break: break-all; }

  /* Texte agrandi ou fenêtre basse : le dessin rétrécit, les boutons restent à l'écran. */
  .none { display: flex; flex-direction: column; justify-content: safe center; align-items: center; gap: 6px; height: 100%; padding: 24px; text-align: center; }
  .none > * { flex: none; }
  .none svg { flex: 0 1 150px; width: 300px; min-height: 40px; max-width: 100%; fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .none .dot { fill: var(--volt); stroke: var(--volt); }
  .none .lamp { fill: var(--accent-bg); }
  .none .next { stroke: var(--faint); stroke-dasharray: 4 6; }
  .none h2 { margin: 14px 0 0; font-size: 18px; font-weight: 650; }
  .none p { max-width: 360px; margin: 0 0 14px; color: var(--text-2); }
  .none .acts { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
  /* Fenêtre étroite ou texte agrandi (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : le contenu d'un circuit passe à la ligne au
     lieu d'être coupé ; la liste défile de côté. */
  @container app (max-width: 820px) {
    td.content { min-width: 220px; padding: 8px 10px; white-space: normal; }
  }
</style>
