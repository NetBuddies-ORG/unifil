<script lang="ts">
  // Étape Installation, vue « Liste des circuits » : les lignes composées par le cœur (`View.rows`, les mêmes que
  // la liste imprimée du dossier), réglables case par case. Chaque changement est une commande du cœur ; rien n'est
  // calculé ici, sauf le regroupement des lignes qui se suivent sous le même tableau et le même différentiel.
  import { tick } from 'svelte';
  import { t } from './i18n';
  import { fieldOf, findingText } from './findings';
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
    holderTitle: (holder: number) => { name: string; detail: string };
    run: (command: Command) => unknown;
    /** Ouvre la vérification sur le premier constat de ce circuit. */
    oncheck: (circuit: number) => void;
    onselect: (circuit: number) => void;
    onmore: (circuit: number) => void;
    onschema: () => void;
    /** Ajoute le premier circuit ; absent s'il n'y a aucun différentiel où le poser. */
    onfirst: (() => Promise<void>) | null;
    ontemplate: () => void;
  }
  let { view, selected, breakers, sections, section, boardName, holderTitle, run, oncheck, onselect, onmore, onschema, onfirst, ontemplate }: Props = $props();

  /** Largeur de la feuille. Quand la place manque, les appareils s'effacent d'abord, puis le câble et la pose : ils
   * restent dans la fiche du circuit. */
  let width = $state(1200);
  const wide = $derived(width > 1080), mid = $derived(width > 760);
  const cols = $derived(5 + (mid ? 2 : 0) + (wide ? 1 : 0));
  type Line = { row: Row; c: Circuit; n: number; findings: Finding[]; board: string | null; holder: { name: string; detail: string; count: number } | null };
  const lines = $derived.by(() => {
    const doc = view.document;
    const many = doc.boards.length > 1;
    const out: Line[] = [];
    let board: number | null = null, holder: number | null = null, group: Line['holder'] = null;
    for (const row of view.rows) {
      const c = doc.circuits.find((x) => x.id === row.circuit);
      if (!c) continue;
      const newBoard = row.board !== board, newHolder = newBoard || row.holder !== holder;
      board = row.board; holder = row.holder;
      if (newHolder) group = { ...holderTitle(row.holder), count: 0 };
      out.push({ row, c, n: out.length, findings: view.findings.filter((f) => f.circuit === row.circuit), board: many && newBoard ? boardName(row.board) : null, holder: newHolder ? group : null });
      if (group) group.count++;
    }
    return out;
  });
  /** Le circuit choisi, ou celui de l'élément ou de la dérivation choisis sur le schéma. */
  const current = $derived(selected?.t === 'circuit' ? selected.id : selected?.t === 'point' ? view.document.circuits.find((c) => c.branches.some((b) => b.items.some((p) => p.id === selected!.id)))?.id ?? null : selected?.t === 'branch' ? view.document.circuits.find((c) => c.branches.some((b) => b.id === selected!.id))?.id ?? null : null);

  /** Ce que le circuit alimente. Les boîtes de dérivation n'y sont pas des appareils : elles restent dans l'infobulle. */
  const content = (row: Row, all = false) => row.feeds ? t('list.feeds', { board: row.feeds })
    : row.content.length ? (all || row.content.every(([key]) => key === 'junction_box') ? row.content : row.content.filter(([key]) => key !== 'junction_box')).map(([key, n]) => (n > 1 ? `${n} × ` : '') + t('kind.' + key)).join(', ') : t('list.empty');
  /** Le constat qui vise une case ; ce qui bloque passe avant un conseil. */
  const flagOf = (findings: Finding[], field: string) => findings.filter((f) => fieldOf(f) === field).sort((a, b) => +(a.severity === 'warning') - +(b.severity === 'warning'))[0];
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
  {#snippet pick(n: number, col: number, column: string, row: Row, flag: Finding | undefined, value: string | number, shown: string, options: [string | number, string][], command: (value: string) => Command)}
    <!-- La valeur courte se lit, la liste du navigateur est posée dessus, invisible : clic, clavier et lecteur d'écran passent par elle. -->
    <span class="cell" class:bad={flag && flag.severity !== 'warning'} class:soft={flag?.severity === 'warning'} title={flag ? findingText(flag, row.letter, t) : shown}>
      <span class="shown" aria-hidden="true">{shown}</span>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
      <select data-r={n} data-c={col} {value} aria-label={cell(column, row)} onchange={(e) => run(command(e.currentTarget.value))}>
        {#each options as [v, label] (v)}<option value={v}>{label}</option>{/each}
      </select>
    </span>
  {/snippet}
  <div class="sheet" bind:clientWidth={width}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <table onkeydown={onkey}>
    <thead>
      <tr>
        <th class="letter">{t('list.letter')}</th>
        <th>{t('list.circuit')}</th>
        <th class="breaker">{t('list.breaker')}</th>
        <th class="section">{t('list.section')}</th>
        {#if mid}
          <th class="cable">{t('list.cable')}</th>
          <th class="laying" class:wide>{t('list.laying')}</th>
        {/if}
        {#if wide}<th class="content">{t('list.devices')}</th>{/if}
        <th class="more"><span class="sr">{t('list.more')}</span></th>
      </tr>
    </thead>
    <tbody bind:this={body}>
      {#each lines as { row, c, n, findings, board, holder } (row.circuit)}
        {#if board !== null}<tr class="board"><th colspan={cols} scope="colgroup">{board}</th></tr>{/if}
        {#if holder !== null}
          <tr class="holder"><th colspan={cols} scope="colgroup">{holder.name}<span>{holder.detail ? holder.detail + ' · ' : ''}{t(holder.count > 1 ? 'list.countN' : 'list.count', { n: holder.count })}</span></th></tr>
        {/if}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <tr class="row" class:on={current === c.id} data-circuit={c.id} aria-selected={current === c.id}
          onclick={() => onselect(c.id)} onfocusin={() => { if (current !== c.id) onselect(c.id); }}>
          <th class="letter" scope="row">
            {#if findings.length}
              {@const warn = findings.every((f) => f.severity === 'warning')}
              {@const label = t('list.flag', { letter: row.letter, state: t(warn ? 'list.toCheck' : 'list.toFix') })}
              <!-- Rond ou triangle avec « ! » : la gravité ne tient pas qu'à la couleur. -->
              <button class="flag" title={label} aria-label={label} onclick={(e) => { e.stopPropagation(); oncheck(c.id); }}>
                <span class="badge">{row.letter}</span>
                <svg class:warn viewBox="0 0 24 24" aria-hidden="true">
                  {#if warn}<path class="shape" d="M12 3 1.5 21h21z" /><path class="mark" d="M12 10v5m0 3v.1" />{:else}<circle class="shape" cx="12" cy="12" r="10.5" /><path class="mark" d="M12 6v7m0 4v.1" />{/if}
                </svg>
              </button>
            {:else}<span class="badge">{row.letter}</span>{/if}
          </th>
          <td>
            <input data-r={n} data-c="0" value={c.name} maxlength="60" placeholder={t('list.namePlaceholder')} aria-label={cell('list.name', row)} onchange={(e) => run({ type: 'rename_circuit', circuit: c.id, name: e.currentTarget.value })} />
            <!-- Les notes libres du circuit, comme dans la liste imprimée : « A1 : lave-linge ». En texte. -->
            {#if row.notes.length}<div class="usernotes">{#each row.notes as note, i}{i > 0 ? ' · ' : ''}{note.label}{note.label ? ' : ' : ''}{note.note}{/each}</div>{/if}
          </td>
          <td>{@render pick(n, 1, 'list.breaker', row, flagOf(findings, 'breaker'), c.breaker_a, `${c.breaker_a} A`, breakers.map((x) => [x, `${x} A`]), (v) => ({ type: 'set_breaker', circuit: c.id, amps: +v }))}</td>
          <td>{@render pick(n, 2, 'list.section', row, flagOf(findings, 'section'), c.section_x10, section(c.section_x10), sections.map((x) => [x, section(x)]), (v) => ({ type: 'set_section', circuit: c.id, section_x10: +v }))}</td>
          {#if mid}
            <td>{@render pick(n, 3, 'list.cableType', row, undefined, c.cable, c.cable, view.cables.map((x) => [x, t('cable.' + x)]), (v) => ({ type: 'set_cable', circuit: c.id, cable: v }))}</td>
            <td>{@render pick(n, 4, 'list.laying', row, flagOf(findings, 'laying'), c.laying, t('laying.' + c.laying), view.layings.map((l) => [l.key, t('laying.' + l.key)]), (v) => ({ type: 'set_laying', circuit: c.id, laying: v }))}</td>
          {/if}
          {#if wide}<td class="content" title={content(row, true)}>{content(row)}</td>{/if}
          <td class="more"><button class="quiet" title={t('list.moreHelp', { letter: row.letter })} aria-label={t('list.moreHelp', { letter: row.letter })} onclick={(e) => { e.stopPropagation(); onmore(c.id); }}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg></button></td>
        </tr>
      {/each}
    </tbody>
  </table>
  </div>
{/if}

<style>
  .sheet { max-width: 1500px; min-width: 520px; margin: 0 auto; padding: 0 20px 40px; }
  table { width: 100%; border-collapse: separate; border-spacing: 0; table-layout: fixed; font-variant-numeric: tabular-nums; }
  th, td { padding: 0 12px; text-align: left; font-weight: 400; }
  thead th { position: sticky; top: 0; z-index: 2; height: 40px; background: var(--panel); border-bottom: 1px solid var(--line-strong); font-size: 14px; font-weight: 500; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  thead th.letter { width: 76px; }
  thead th.breaker { width: 116px; }
  thead th.section { width: 116px; }
  thead th.cable { width: 112px; }
  thead th.laying { width: 136px; }
  thead th.laying.wide { width: 184px; }
  thead th.content { width: 24%; }
  thead th.more { width: 60px; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  tr.board th { height: 52px; padding-top: 16px; font-size: 17px; font-weight: 650; }
  tr.holder th { height: 56px; padding-bottom: 10px; border-bottom: 1px solid var(--line); font-weight: 650; vertical-align: bottom; }
  tr.holder span { margin-left: 10px; font-size: 14px; font-weight: 400; color: var(--muted); }

  tr.row { cursor: default; }
  tr.row th, tr.row td { height: 52px; border-bottom: 1px solid var(--line); }
  tr.row:hover { background: var(--paper); }
  tr.row.on { background: var(--accent-bg); }
  .badge { display: inline-grid; place-items: center; min-width: 28px; height: 28px; padding: 0 5px; border-radius: 8px; background: var(--fill); font-size: 14px; font-weight: 650; }

  .flag { position: relative; display: grid; place-items: center; width: 40px; min-height: 40px; margin-left: -6px; padding: 0; border: 0; background: transparent; }
  .flag:hover .badge { background: var(--hover); }
  .flag svg { position: absolute; top: 0; right: 0; width: 16px; height: 16px; overflow: visible; stroke-linecap: round; stroke-linejoin: round; }
  .flag .shape { fill: var(--err); stroke: var(--panel); stroke-width: 3; paint-order: stroke; }
  .flag .warn .shape { fill: var(--warn); }
  .flag .mark { fill: none; stroke: #fff; stroke-width: 2.5; }

  /* Une case se lit comme du texte ; le fond et la flèche disent au survol qu'elle se règle. */
  .cell, td input { margin: 0 -8px; padding: 0 8px; border-radius: 8px; }
  .cell { position: relative; display: flex; align-items: center; gap: 6px; min-height: 40px; }
  .shown { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cell svg, td.more svg { flex: none; width: 16px; height: 16px; fill: none; stroke: var(--text-2); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .cell svg { margin-left: auto; opacity: 0; }
  .cell select { position: absolute; inset: 0; width: 100%; min-height: 0; height: 100%; padding: 0; border: 0; opacity: 0; cursor: pointer; }
  .cell.bad { background: var(--err-bg); color: var(--err); font-weight: 600; }
  .cell.soft { background: #fef6e4; color: var(--warn); font-weight: 600; }
  .cell:not(.bad, .soft):hover, td input:hover { background: var(--fill); }
  .cell:hover svg, .cell:focus-within svg { opacity: 1; }
  .cell:has(select:focus-visible) { outline: 2px solid var(--accent); box-shadow: 0 0 0 5px var(--volt); }
  td input { display: block; width: calc(100% + 16px); min-height: 40px; border: 0; background: transparent; font-weight: 550; text-overflow: ellipsis; }
  td input::placeholder { font-weight: 400; }
  td input:focus-visible { background: var(--panel); outline-offset: 0; }
  .usernotes { margin-top: -6px; padding-bottom: 8px; font-size: 14px; line-height: 1.4; color: var(--muted); overflow-wrap: anywhere; }
  tr.on .usernotes, tr.on td.content { color: var(--text-2); }
  td.content { font-size: 14px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  td.more button { display: grid; place-items: center; width: 40px; min-height: 40px; margin-left: -4px; padding: 0; }
  /* Sans survol (écran tactile) ou en contraste élevé, la flèche reste visible. */
  @media (hover: none) { .cell svg { opacity: 1; } }
  :global(:root[data-contrast="more"]) .cell svg { opacity: 1; }

  .none { display: flex; flex-direction: column; justify-content: safe center; align-items: center; gap: 6px; height: 100%; padding: 24px; text-align: center; }
  .none > * { flex: none; }
  .none svg { flex: 0 1 150px; width: 300px; min-height: 40px; max-width: 100%; fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .none .dot { fill: var(--volt); stroke: var(--volt); }
  .none .lamp { fill: var(--accent-bg); }
  .none .next { stroke: var(--faint); stroke-dasharray: 4 6; }
  .none h2 { margin: 14px 0 0; font-size: 18px; font-weight: 650; }
  .none p { max-width: 360px; margin: 0 0 14px; color: var(--text-2); }
  .none .acts { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
</style>
