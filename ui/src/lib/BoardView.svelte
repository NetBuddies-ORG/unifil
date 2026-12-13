<script lang="ts">
  // Étape Installation, vue « Tableau » : la face avant de chaque tableau, calculée par le cœur (`View.boards`,
  // `board_view.rs`, docs/adr/0035-vue-tableau.md). Rien n'est calculé ici sauf le passage des modules aux pixels :
  // les appareils, leur ordre, leurs rangées, le coffret proposé et la place libre viennent du cœur. Choisir un
  // appareil choisit son circuit (ou son différentiel, sa dérivation, le parafoudre), comme sur le schéma.
  import { tick } from 'svelte';
  import { t } from './i18n';
  import type { BoardFace, BoardSlot, Target, View } from './types';

  interface Props {
    view: View;
    selected: Target | null;
    boardName: (board: number) => string;
    onselect: (target: Target | null) => void;
  }
  let { view, selected, boardName, onselect }: Props = $props();

  /** Un module de 17,5 mm à l'écran, la hauteur d'une rangée, la marge du coffret, la place du compteur. */
  const M = 30, ROW = 128, DEV = 96, PAD = 22, TOP = 24, METER = 150, EARTH = 44;

  const doc = $derived(view.document);
  /** Le circuit choisi, ou celui de l'élément ou de la dérivation choisis ailleurs (sélection croisée). */
  const current = $derived.by(() => {
    const s = selected;
    if (!s) return null;
    if (s.t === 'circuit') return s.id;
    if (s.t === 'branch') return doc.circuits.find((c) => c.branches.some((b) => b.id === s.id))?.id ?? null;
    if (s.t === 'point') return doc.circuits.find((c) => c.branches.some((b) => b.items.some((p) => p.id === s.id)))?.id ?? null;
    return null;
  });
  function chosen(s: BoardSlot): boolean {
    if (!selected) return false;
    if (s.target.t === selected.t && s.target.id === selected.id) return true;
    // Un disjoncteur s'allume avec son circuit, même quand on a choisi un de ses éléments.
    return s.target.t === 'circuit' && s.target.id === current && selected.t !== 'branch';
  }

  const width = (f: BoardFace) => f.row_modules * M + 2 * PAD;
  const height = (f: BoardFace) => TOP + f.rows * ROW + EARTH + PAD;
  const x = (f: BoardFace, start: number, main: boolean) => (main ? METER : 0) + PAD + start * M;
  const y = (row: number) => TOP + row * ROW + 16;

  function what(s: BoardSlot): string {
    switch (s.kind) {
      case 'differential': return t('target.differential');
      case 'breaker': return t('boardview.breaker');
      case 'rcbo': return t('boardview.rcbo');
      case 'feed': return t('boardview.feed', { name: s.feeds === null ? '' : boardName(s.feeds) });
      case 'surge': return t('target.surge');
      case 'device': return t('kind.device_' + s.device);
    }
  }
  const short = (s: BoardSlot) => (s.kind === 'surge' ? t('boardview.short.surge') : t('boardview.short.' + s.device));
  function label(s: BoardSlot): string {
    return t('boardview.slot', { what: what(s), letter: s.letter || '—', lines: s.lines.join(' ') || '—', modules: s.modules })
      + (s.cable ? ' · ' + s.cable : '');
  }
  function key(e: KeyboardEvent, s: BoardSlot) {
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect(s.target); }
  }

  let root = $state<HTMLElement | null>(null);
  // L'appareil choisi ailleurs reste visible.
  $effect(() => { const c = current; const s = selected; if ((c !== null || s) && root) tick().then(() => root?.querySelector('[data-on="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })); });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="boards" bind:this={root} onclick={(e) => { if (!(e.target as Element).closest('[data-slot]')) onselect(null); }}>
  {#each view.boards as f, i (f.board)}
    {@const main = i === 0}
    <section class="board" aria-label={boardName(f.board)}>
      <header>
        <h2>{boardName(f.board)}</h2>
        {#if f.fed_by}<span class="fed">{t('boardview.fedBy', { letter: f.fed_by })}</span>{/if}
        <span class="stats">{t('boardview.stats', { rows: f.rows, modules: f.row_modules, used: f.used, free: f.free, percent: f.free_percent })}</span>
      </header>
      <svg width={width(f) + (main ? METER : 0)} height={height(f)} viewBox="0 0 {width(f) + (main ? METER : 0)} {height(f)}" role="group" aria-label={boardName(f.board)}>
        <defs>
          <pattern id="spare-{f.board}" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="7" class="hatch" /></pattern>
        </defs>
        {#if main}
          <!-- Le compteur, hors du coffret : la partie du gestionnaire de réseau. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <g class="meter" class:on={selected?.t === 'meter'} data-slot role="button" tabindex="0" aria-label={t('target.meter')}
            onclick={() => onselect({ t: 'meter', id: 0 })} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect({ t: 'meter', id: 0 }); } }}>
            <rect x="8" y={TOP + 16} width="96" height="112" rx="6" class="meterbox" />
            <rect x="22" y={TOP + 30} width="68" height="26" rx="3" class="display" />
            <text x="56" y={TOP + 48} class="mid">kWh</text>
            <text x="56" y={TOP + 80} class="mid">{t('target.meter')}</text>
            {#if doc.supply.meter_a}<text x="56" y={TOP + 96} class="mid small">{doc.supply.meter_a} A</text>{/if}
          </g>
          <path d="M56 {TOP + 128} V {TOP + 150} H {METER - 14} V {TOP + 40} H {METER + 8}" class="incoming" />
          <text x="20" y={TOP + 168} class="small">{f.supply}</text>
        {/if}
        <g transform="translate({main ? METER : 0} 0)">
          <rect x="1" y="1" width={width(f) - 2} height={height(f) - 2} rx="12" class="box" />
          <rect x="10" y="10" width={width(f) - 20} height={height(f) - 20} rx="8" class="inner" />
        </g>
        {#each Array.from({ length: f.rows }, (_, r) => r) as r (r)}
          <rect x={x(f, 0, main) - 6} y={y(r) + 22} width={f.row_modules * M + 12} height="9" class="rail" />
        {/each}
        {#each f.spare as s (s.row + ':' + s.start)}
          <rect x={x(f, s.start, main) + 1} y={y(s.row)} width={s.modules * M - 2} height={DEV} rx="4" fill="url(#spare-{f.board})" class="spare" />
          {#if s.modules >= 3}<text x={x(f, s.start, main) + (s.modules * M) / 2} y={y(s.row) + DEV / 2 + 4} class="mid muted">{t(s.modules > 1 ? 'boardview.freeN' : 'boardview.free', { n: s.modules })}</text>{/if}
        {/each}
        {#each f.slots as s (s.target.t + s.target.id + s.kind)}
          {@const sx = x(f, s.start, main)}
          {@const sy = y(s.row)}
          {@const w = s.modules * M}
          {@const on = chosen(s)}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <g class="slot {s.kind}" class:on data-slot data-on={on} role="button" tabindex="0" aria-pressed={on} aria-label={label(s)}
            onclick={() => onselect(s.target)} onkeydown={(e) => key(e, s)}>
            <title>{label(s)}</title>
            {#if s.cable || s.kind === 'feed'}<line x1={sx + w / 2} y1={sy} x2={sx + w / 2} y2={sy - 14} class="cable" />{/if}
            <rect x={sx + 1} y={sy} width={w - 2} height={DEV} rx="4" class="dev" />
            {#if s.kind === 'device' || s.kind === 'surge'}
              <text transform="translate({sx + w / 2 + 4} {sy + DEV / 2}) rotate(-90)" class="mid small">{short(s)}</text>
              {#if s.letter}<text x={sx + w / 2} y={sy + DEV - 8} class="mid small muted">{s.letter}</text>{/if}
            {:else}
              {#if s.letter}<text x={sx + w / 2} y={sy + 20} class="mid letter">{s.letter}</text>{/if}
              <rect x={sx + w / 2 - 5} y={sy + (s.letter ? 30 : 16)} width="10" height="14" rx="2" class="toggle" />
              {#each s.lines as line, k (k)}
                <text x={sx + w / 2} y={sy + (s.letter ? 60 : 48) + k * 12} class="mid small">{line}</text>
              {/each}
              {#if s.kind === 'feed' && s.feeds !== null}<text x={sx + w / 2} y={sy + DEV - 6} class="mid small muted">→</text>{/if}
            {/if}
          </g>
        {/each}
        <rect x={x(f, 0, main)} y={TOP + f.rows * ROW + 8} width={Math.min(f.row_modules * M, 260)} height="26" rx="4" class="earth" />
        <text x={x(f, 0, main) + 10} y={TOP + f.rows * ROW + 25} class="small earthtext">{t('boardview.earth', { n: f.earth_terminals })}</text>
      </svg>
    </section>
  {/each}
  <p class="hint">{t('boardview.hint')}</p>
</div>

<style>
  .boards { position: absolute; inset: 0; overflow: auto; padding: 24px 28px 48px; background: var(--paper); }
  .board { margin: 0 0 28px; }
  header { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; margin: 0 0 8px; }
  h2 { margin: 0; font-size: 16px; font-weight: 650; }
  .fed { font-size: 13px; color: var(--text-2); }
  .stats { font-size: 13px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  svg { display: block; max-width: none; }
  text { font-size: 11px; fill: var(--text, #1d1f24); }
  text.mid { text-anchor: middle; }
  text.small { font-size: 10px; }
  text.muted { fill: var(--text-2); }
  text.letter { font-size: 13px; font-weight: 700; }
  .box { fill: #e6e7e3; stroke: #9c9d97; }
  .inner { fill: #fbfbf9; stroke: #cfd0ca; }
  .rail { fill: #bcbdb6; }
  .dev { fill: #fff; stroke: #7f8079; stroke-width: 1; }
  .slot { cursor: pointer; outline: none; }
  .slot:hover .dev { fill: var(--hover, #f2f4f8); }
  .slot.on .dev { fill: var(--accent-bg, #eef2ff); stroke: var(--accent, #2b3bff); stroke-width: 2; }
  .slot:focus-visible .dev { stroke: var(--accent, #2b3bff); stroke-width: 3; }
  .slot.differential .toggle { fill: #e0e3ea; }
  .toggle { fill: #3a3d45; }
  .cable { stroke: #6b707b; stroke-width: 1.6; }
  .spare { stroke: #cfd0ca; stroke-dasharray: 3 3; }
  .hatch { stroke: #d7d8d2; stroke-width: 2; }
  .earth { fill: #e7f1e2; stroke: #5c8a4a; }
  .earthtext { fill: #2f5a21; }
  .meter { cursor: pointer; outline: none; }
  .meterbox { fill: #fff; stroke: #8d8e88; }
  .meter.on .meterbox { fill: var(--accent-bg, #eef2ff); stroke: var(--accent, #2b3bff); stroke-width: 2; }
  .meter:focus-visible .meterbox { stroke: var(--accent, #2b3bff); stroke-width: 3; }
  .display { fill: #eef0f2; stroke: #9a9b95; }
  .incoming { fill: none; stroke: #3b3f48; stroke-width: 2.2; }
  .hint { max-width: 720px; margin: 0; font-size: 13px; line-height: 1.45; color: var(--text-2); }
</style>
