<script lang="ts">
  // Étape « Dossier » : les feuilles telles qu'elles seront imprimées. Les schémas viennent du cœur
  // (une scène par feuille) ; ce composant ajoute le cadre, le titre, la légende et le cartouche.
  // Provisoire : l'impression passe par le navigateur. Le PDF vectoriel produit par le cœur viendra ensuite.
  import { t } from './i18n';
  import { symbolSvg } from './symbols';
  import Unifilaire from './Unifilaire.svelte';
  import type { Row, Scene, View } from './types';

  let { view, onpaper, onfix }: { view: View; onpaper: (a3: boolean) => void; onfix: () => void } = $props();

  const W = 1123, H = 794, CY = 650, AREA_W = W - 60, ROWS_PER_PAGE = 22, ROW_H = 22;
  const COLS = [0, 55, 270, 420, 510, 625, 730];
  const HEAD = ['list.letter', 'list.circuit', 'list.differential', 'list.breaker', 'list.cable', 'list.laying', 'list.content'];

  const meta = $derived(view.document.meta);
  const errors = $derived(view.findings.filter((f) => f.severity === 'error').length);
  const lists = $derived.by(() => {
    const out: Row[][] = [];
    for (let i = 0; i < view.rows.length || out.length === 0; i += ROWS_PER_PAGE) out.push(view.rows.slice(i, i + ROWS_PER_PAGE));
    return out;
  });
  const total = $derived(view.pages.length + lists.length);
  const date = $derived(meta.date.split('-').reverse().join('/'));
  const cut = (text: string, n: number) => (text.length > n ? text.slice(0, n - 1) + '…' : text);

  // Légende : une ou plusieurs lignes au-dessus du cartouche, pour les symboles hors tableau officiel.
  function legendRows(keys: string[]) {
    const rows: { key: string; name: string; x: number }[][] = [[]];
    let x = 100;
    for (const key of keys) {
      const name = t('kind.' + key), w = 46 + name.length * 6.3;
      if (x + w > W - 34 && rows[rows.length - 1].length) { rows.push([]); x = 100; }
      rows[rows.length - 1].push({ key, name, x });
      x += w;
    }
    return keys.length ? rows : [];
  }
  function place(scene: Scene, legendHeight: number) {
    const areaH = CY - 80 - legendHeight;
    const k = Math.min(AREA_W / scene.width, areaH / scene.height, 1.25);
    return { x: 30 + (AREA_W - scene.width * k) / 2, y: 62 + (areaH - scene.height * k) / 2, w: scene.width * k, h: scene.height * k };
  }
  const content = (row: Row) => cut(row.content.map(([key, n]) => (n > 1 ? `${n} × ${t('kind.' + key)}` : t('kind.' + key))).join(', ') || t('list.empty'), 60);
  const cells = (row: Row) => [row.letter, cut(row.name, 32), `${row.sensitivity_ma} mA · ${row.differential_type}`, `${row.breaker_a} A · ${row.poles}P`, row.cable, t('laying.' + row.laying), content(row)];
</script>

<svelte:head>
  {@html `<style>@media print { @page { size: ${meta.a3 ? 'A3' : 'A4'} landscape; margin: 0; } }</style>`}
</svelte:head>

{#snippet block(n: number)}
  {#snippet cell(x: number, w: number, head: string, lines: string[])}
    <rect {x} y={CY} width={w} height="114" fill="none" stroke="#1b2330" />
    <text x={x + 8} y={CY + 16} class="cap">{head}</text>
    {#each lines as line, i}<text x={x + 8} y={CY + 36 + i * 17} class={i === 0 ? 'strong' : 'line'}>{line}</text>{/each}
  {/snippet}
  {#snippet sign(x: number, w: number)}
    <text x={x + 8} y={CY + 106} class="cap">{t('block.sign')}</text><path d="M{x + 100} {CY + 106} H{x + w - 10}" stroke="#9aa3af" />
  {/snippet}
  <rect x="20" y="20" width={W - 40} height={H - 40} fill="none" stroke="#1b2330" stroke-width="1.5" />
  {@render cell(20, 290, t('block.installation'), [meta.address, `${t('block.voltage')} : ${t('network.short.' + view.document.network)}`, meta.client ? `${t('meta.client')} : ${meta.client}` : ''])}
  {@render cell(310, 290, t('block.responsible'), [meta.responsible, meta.quality, meta.vat ? `${t('meta.vat')} : ${meta.vat}` : ''])}{@render sign(310, 290)}
  {@render cell(600, 290, t('block.organism'), [meta.organism])}{@render sign(600, 290)}
  {@render cell(890, 213, t('block.document'), [`N° ${meta.number}`, `${t('meta.version')} ${meta.version}`, `${t('meta.date')} : ${date}`, t('block.page', { n, total })])}
  {#if view.entitlements.watermark}<text x={W / 2} y={H / 2} class="mark" text-anchor="middle" transform="rotate(-24 {W / 2} {H / 2})">{t('block.watermark')}</text>{/if}
{/snippet}

<div class="wrap">
  <div class="bar">
    {#if errors}
      <span>⚠ {t(errors > 1 ? 'dossier.errors' : 'dossier.error', { n: errors })}</span><button onclick={onfix}>{t('dossier.see')}</button>
    {:else}
      <span class="ok">✓ {t('dossier.ready')}</span>
    {/if}
    <label>{t('dossier.paper')}
      <select value={meta.a3 ? 'A3' : 'A4'} onchange={(e) => onpaper(e.currentTarget.value === 'A3')}><option>A4</option><option>A3</option></select>
    </label>
    <button class="primary" onclick={() => window.print()}>{t('dossier.print')}</button>
  </div>

  <div class="pages">
    {#each view.pages as scene, i}
      {@const legend = legendRows(scene.legend)}
      {@const lh = legend.length ? legend.length * 24 + 8 : 0}
      {@const box = place(scene, lh)}
      <svg viewBox="0 0 {W} {H}" class="page">
        <text x="34" y="46" class="title">{view.pages.length > 1 ? t('dossier.diagramN', { n: i + 1, total: view.pages.length }) : t('dossier.diagram')}</text>
        <Unifilaire {scene} interactive={false} {box} />
        {#if legend.length}
          {@const y0 = CY - lh}
          <text x="34" y={y0 + 15} class="strong">{t('dossier.legend')}</text>
          {#each legend as row, r}
            {#each row as item}
              <g class="sy" transform="translate({item.x} {y0 + r * 24}) scale(0.55)">{@html symbolSvg(item.key)}</g>
              <text x={item.x + 27} y={y0 + r * 24 + 15} class="line">{item.name}</text>
            {/each}
          {/each}
        {/if}
        {@render block(i + 1)}
      </svg>
    {/each}

    {#each lists as rows, i}
      <svg viewBox="0 0 {W} {H}" class="page">
        <text x="34" y="46" class="title">{lists.length > 1 ? t('dossier.listN', { n: i + 1, total: lists.length }) : t('dossier.list')}</text>
        <g transform="translate(30 62)">
          <rect width={AREA_W} height={ROW_H} fill="#eef1f5" />
          {#each HEAD as head, j}<text x={COLS[j] + 6} y="15" class="th">{t(head)}</text>{/each}
          {#each rows as row, k}
            {@const y = ROW_H * (k + 1)}
            <path d="M0 {y} H{AREA_W}" stroke="#c9ced6" />
            {#each cells(row) as text, j}<text x={COLS[j] + 6} y={y + 15} class={j === 0 ? 'strong small' : 'line'}>{text}</text>{/each}
          {/each}
          <rect width={AREA_W} height={ROW_H * (rows.length + 1)} fill="none" stroke="#1b2330" />
        </g>
        {@render block(view.pages.length + i + 1)}
      </svg>
    {/each}
  </div>
</div>

<style>
  .wrap { display: grid; grid-template-rows: auto 1fr; min-height: 0; }
  .bar { display: flex; gap: 12px; align-items: center; justify-content: center; flex-wrap: wrap; padding: 10px; background: var(--panel); border-bottom: 1px solid var(--line); }
  .bar label { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 14px; }
  .ok { color: var(--ok); font-weight: 600; }
  .pages { overflow: auto; padding: 20px; }
  .page { display: block; margin: 0 auto 20px; width: min(1000px, 100%); height: auto; aspect-ratio: 1123 / 794; background: #fff; box-shadow: 0 1px 2px rgba(17, 24, 39, .08), 0 6px 20px rgba(17, 24, 39, .1); }
  text { font-family: system-ui, "Segoe UI", sans-serif; fill: #1b2330; }
  .title { font-size: 17px; font-weight: 700; }
  .cap { font-size: 9.5px; fill: #5d6878; text-transform: uppercase; }
  .strong { font-size: 13px; font-weight: 700; }
  .strong.small { font-size: 11.5px; }
  .line { font-size: 11.5px; }
  .th { font-size: 11px; font-weight: 700; }
  .mark { font-size: 54px; font-weight: 700; fill: rgba(179, 38, 30, .13); pointer-events: none; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: #1b2330; }
  .sy :global(text) { fill: #1b2330; stroke: none; }
  @media print {
    .bar { display: none; }
    .wrap, .pages { display: block; overflow: visible; padding: 0; }
    .page { width: 100vw; height: 100vh; margin: 0; box-shadow: none; break-after: page; }
  }
</style>
