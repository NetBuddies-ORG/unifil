<script lang="ts">
  // Barre des actions sur plusieurs lignes choisies, posée en bas de la liste. Elle dit combien de lignes sont choisies,
  // porte les actions données, ou la question à laquelle il faut d'abord répondre.
  import type { Snippet } from 'svelte';
  import { t } from '../i18n';

  let { label, question = '', onclear, children }: { label: string; question?: string; onclear: () => void; children: Snippet } = $props();
</script>

<div class="bulk" role={question ? 'alertdialog' : 'group'} aria-label={question || label}>
  <span class="text" role={question ? undefined : 'status'}>{question || label}</span>
  <div class="acts">
    {@render children()}
  </div>
  {#if !question}
    <button class="clear" title={t('bulk.clear')} aria-label={t('bulk.clear')} onclick={onclear}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg></button>
  {/if}
</div>

<style>
  .bulk { position: sticky; bottom: 16px; z-index: 5; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 4px 16px; width: fit-content; max-width: 100%; margin: 24px auto 0; padding: 6px 6px 6px 18px; border-radius: var(--radius-lg); background: var(--accent); color: #fff; box-shadow: 0 16px 40px -10px rgba(20, 22, 40, .5); animation: up .2s var(--ease); }
  @keyframes up { from { opacity: 0; transform: translateY(12px); } }
  @media (prefers-reduced-motion: reduce) { .bulk { animation: none; } }
  .text { flex: 1 1 auto; font-weight: 600; }
  .acts { display: flex; flex-wrap: wrap; gap: 4px; }
  .bulk :global(button) { border-color: transparent; background: transparent; color: #fff; }
  .bulk :global(button:hover) { background: rgba(255, 255, 255, .16); }
  .bulk :global(button:focus-visible) { outline: 2px solid #fff; outline-offset: -3px; box-shadow: none; }
  .bulk :global(button.danger) { background: #fff; color: var(--err); }
  .bulk :global(button.danger:hover) { background: var(--err-bg); }
  .clear { display: grid; place-items: center; width: 40px; padding: 0; }
  /* Page étroite ou texte agrandi : le compte et la croix sur une ligne, les actions dessous. */
  @container (max-width: 620px) {
    .bulk { width: auto; padding: 6px; gap: 0; }
    .text { padding-left: 10px; }
    .acts { order: 1; flex: 1 0 100%; }
    .bulk :global(button) { padding: 0 10px; }
  }
  .clear svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
</style>
