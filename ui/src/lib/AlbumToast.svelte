<script lang="ts">
  // L'avancement des images 3D du dossier (docs/adr/0054-images-3d-dans-le-dossier.md) : un toast, jamais une fenêtre qui
  // bloque. On continue à travailler, sur toutes les étapes du projet.
  import { t } from './i18n';
  import { pop } from './motion';

  let { progress, news, pdf, onclose }: { progress: { done: number; total: number } | null; news: 'done' | 'failed' | null; /** Un PDF attend ces images. */ pdf: boolean; onclose: () => void } = $props();
</script>

<div class="album glass" in:pop={{ y: 8, scale: 0.98, duration: 160 }} out:pop={{ y: 6, scale: 0.98, duration: 110, exit: true }}>
  <!-- Seul ce texte est lu à voix haute, une fois : pas chaque image. -->
  <p role="status">
    {#if progress}<strong>{t('dossier.picturesBusy')}</strong> <span>{t(pdf ? 'dossier.picturesPdf' : 'dossier.picturesFree')}</span>
    {:else if news}<strong>{t(news === 'done' ? 'dossier.picturesDone' : 'dossier.picturesFailed')}</strong>{/if}
  </p>
  {#if progress}
    <span class="count">{t('dossier.picturesCount', { n: progress.done, total: progress.total })}</span>
    <progress max={progress.total} value={progress.done} aria-label={t('dossier.picturesBusy')}></progress>
  {:else}
    <button onclick={onclose}>{t('action.close')}</button>
  {/if}
</div>

<style>
  .album { position: fixed; z-index: 15; left: 50%; bottom: 76px; transform: translateX(-50%); display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 8px 24px; width: max-content; min-width: min(320px, calc(100vw - 32px)); max-width: min(480px, calc(100vw - 32px)); padding: 12px 16px; border-radius: var(--radius-lg); font-size: 14px; }
  p { margin: 0; }
  strong { display: block; font-weight: 600; }
  p span, .count { color: var(--text-2); font-size: 13px; }
  .count { font-variant-numeric: tabular-nums; }
  progress { grid-column: 1 / -1; appearance: none; width: 100%; height: 4px; border: 0; border-radius: 2px; overflow: hidden; background: var(--line); }
  progress::-webkit-progress-bar { background: var(--line); }
  progress::-webkit-progress-value { background: var(--accent); transition: width .2s var(--ease); }
  progress::-moz-progress-bar { background: var(--accent); }
  button { min-height: 32px; padding: 0 12px; font-weight: 600; }
</style>
