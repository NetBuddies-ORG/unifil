<script lang="ts">
  // Étape « Dossier » : l'aperçu des feuilles composées par le cœur (cadre, titre, légende, liste, cartouche).
  // Le PDF est produit par le cœur à partir des mêmes feuilles : ce qu'on voit ici est ce qui sera imprimé.
  import { t } from './i18n';
  import { symbolSvg } from './symbols.svelte';
  import Unifilaire from './Unifilaire.svelte';
  import type { View } from './types';

  let { view, busy, notice, message, onpaper, onfix, onpdf, onlicence }: {
    view: View;
    /** Le PDF est en préparation. */
    busy: boolean;
    /** Confirmation après l'enregistrement du PDF (desktop). */
    notice: string;
    message: string;
    onpaper: (a3: boolean) => void;
    onfix: () => void;
    onpdf: () => void;
    /** Desktop : ouvre « Ma licence ». Un client qui a payé mais pas collé sa clé le voit avant d'imprimer. */
    onlicence?: () => void;
  } = $props();

  const errors = $derived(view.findings.filter((f) => f.severity === 'error').length);
</script>

<div class="wrap">
  <div class="bar">
    {#if errors}
      <span class="state err"><i></i>{t(errors > 1 ? 'dossier.errors' : 'dossier.error', { n: errors })}</span>
      <button class="link" onclick={onfix}>{t('dossier.see')}</button>
    {:else}
      <span class="state ok"><i></i>{t('dossier.ready')}</span>
    {/if}
    {#if message}<span class="state err" role="alert"><i></i>{message}</span>{:else if notice}<span class="state ok" role="status"><i></i>{notice}</span>{/if}
    {#if onlicence && view.entitlements.watermark}
      <span class="state free"><i></i>{t('dossier.free')}</span>
      <button class="link" onclick={onlicence}>{t('dossier.enterLicence')}</button>
    {/if}
    <span class="spacer"></span>
    <label>{t('dossier.paper')}
      <select value={view.document.meta.a3 ? 'A3' : 'A4'} onchange={(e) => onpaper(e.currentTarget.value === 'A3')}><option>A4</option><option>A3</option></select>
    </label>
    <button class="primary" disabled={busy} onclick={onpdf}>{busy ? t('dossier.pdfBusy') : t('dossier.pdf')}</button>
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
          {:else if item.t === 'strokes'}
            <path d={item.lines.map((l) => 'M' + l.map((p) => p.join(' ')).join('L')).join('')} fill="none" stroke={item.color} stroke-width={item.width}
              stroke-linecap="round" stroke-linejoin="round" />
          {:else}
            <g class="sy" transform="translate({item.x} {item.y}) scale({item.scale}){item.rotate ? ` rotate(${item.rotate} 20 20)` : ''}">{@html symbolSvg(item.key)}</g>
          {/if}
        {/each}
      </svg>
    {/each}
  </div>
</div>

<style>
  .wrap { display: grid; grid-template-rows: auto 1fr; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  /* Barre d'outils du dossier : l'état à gauche, le format et l'unique action pleine à droite. */
  .bar { display: flex; align-items: center; gap: 16px; min-height: 48px; padding: 6px 24px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .bar label { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--muted); }
  .bar select { min-height: 32px; font-size: 13px; }
  .bar button.primary { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .spacer { flex: 1; }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .state.err i { background: var(--err); }
  .state.free i { background: #d97706; }
  .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; }
  .link:hover { background: transparent; text-decoration: underline; }
  .pages { overflow: auto; padding: 24px; }
  .page { display: block; margin: 0 auto 20px; width: min(1000px, 100%); height: auto; aspect-ratio: 1123 / 794; background: #fff; border: 1px solid var(--line-strong); box-shadow: 0 1px 3px rgba(17, 24, 39, .06); }
  /* Même police que le PDF (Helvetica, ou ses équivalents métriques), pour que l'aperçu ne mente pas. */
  .page :global(svg text), .page text { font-family: Helvetica, Arial, "Liberation Sans", sans-serif; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: #1b2330; }
  .sy :global(text) { fill: #1b2330; stroke: none; }
</style>
