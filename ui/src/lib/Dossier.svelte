<script lang="ts">
  // Étape « Dossier » : l'aperçu des feuilles composées par le cœur (cadre, titre, légende, liste, cartouche).
  // Le PDF est produit par le cœur à partir des mêmes feuilles : ce qu'on voit ici est ce qui sera imprimé.
  import { t } from './i18n';
  import { symbolSvg } from './symbols.svelte';
  import Unifilaire from './Unifilaire.svelte';
  import type { View } from './types';

  let { view, busy, notice, message, onpaper, onfix, onpdf }: {
    view: View;
    /** Le PDF est en préparation. */
    busy: boolean;
    /** Confirmation après l'enregistrement du PDF (desktop). */
    notice: string;
    message: string;
    onpaper: (a3: boolean) => void;
    onfix: () => void;
    onpdf: () => void;
  } = $props();

  const errors = $derived(view.findings.filter((f) => f.severity === 'error').length);
</script>

<div class="wrap">
  <div class="bar">
    {#if errors}
      <span>⚠ {t(errors > 1 ? 'dossier.errors' : 'dossier.error', { n: errors })}</span><button onclick={onfix}>{t('dossier.see')}</button>
    {:else}
      <span class="ok">✓ {t('dossier.ready')}</span>
    {/if}
    <label>{t('dossier.paper')}
      <select value={view.document.meta.a3 ? 'A3' : 'A4'} onchange={(e) => onpaper(e.currentTarget.value === 'A3')}><option>A4</option><option>A3</option></select>
    </label>
    <button class="primary" disabled={busy} onclick={onpdf}>{busy ? t('dossier.pdfBusy') : t('dossier.pdf')}</button>
    {#if message}<span class="err" role="alert">{message}</span>{:else if notice}<span class="ok" role="status">{notice}</span>{/if}
  </div>

  <div class="pages">
    {#each view.sheets as sheet, i (i)}
      <svg viewBox="0 0 {sheet.width} {sheet.height}" class="page" role="img" aria-label={t('block.page', { n: i + 1, total: view.sheets.length })}>
        {#if sheet.diagram && view.pages[sheet.diagram.page]}
          <Unifilaire scene={view.pages[sheet.diagram.page]} interactive={false} box={sheet.diagram} />
        {/if}
        {#each sheet.items as item}
          {#if item.t === 'rect'}
            <rect x={item.x} y={item.y} width={item.w} height={item.h} fill={item.fill ?? 'none'} stroke={item.stroke ?? 'none'} stroke-width={item.width} />
          {:else if item.t === 'line'}
            <line x1={item.x1} y1={item.y1} x2={item.x2} y2={item.y2} stroke={item.color} stroke-width={item.width} />
          {:else if item.t === 'text'}
            <text x={item.x} y={item.y} font-size={item.size} font-weight={item.bold ? 700 : 400} text-anchor={item.anchor} fill={item.color} opacity={item.alpha}
              transform={item.rotate ? `rotate(${item.rotate} ${item.x} ${item.y})` : undefined}>{item.text}</text>
          {:else}
            <g class="sy" transform="translate({item.x} {item.y}) scale({item.scale})">{@html symbolSvg(item.key)}</g>
          {/if}
        {/each}
      </svg>
    {/each}
  </div>
</div>

<style>
  .wrap { display: grid; grid-template-rows: auto 1fr; min-height: 0; }
  .bar { display: flex; gap: 12px; align-items: center; justify-content: center; flex-wrap: wrap; padding: 10px; background: var(--panel); border-bottom: 1px solid var(--line); }
  .bar label { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 14px; }
  .ok { color: var(--ok); font-weight: 600; }
  .err { color: var(--err); font-weight: 600; }
  .pages { overflow: auto; padding: 20px; }
  .page { display: block; margin: 0 auto 20px; width: min(1000px, 100%); height: auto; aspect-ratio: 1123 / 794; background: #fff; box-shadow: 0 1px 2px rgba(17, 24, 39, .08), 0 6px 20px rgba(17, 24, 39, .1); }
  /* Même police que le PDF (Helvetica, ou ses équivalents métriques), pour que l'aperçu ne mente pas. */
  .page :global(svg text), .page text { font-family: Helvetica, Arial, "Liberation Sans", sans-serif; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: #1b2330; }
  .sy :global(text) { fill: #1b2330; stroke: none; }
</style>
