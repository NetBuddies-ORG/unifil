<script lang="ts">
  // En-tête commun aux panneaux « Vérification » et « Assistant IA » : deux onglets et la fermeture. Sur un projet neuf il
  // n'y a rien à vérifier : le titre seul.
  import { t } from './i18n';

  interface Props {
    on: 'checks' | 'ai';
    /** Montre l'autre onglet ; absent, le titre seul. */
    onswitch?: () => void;
    closeLabel: string;
    onclose: () => void;
  }
  let { on, onswitch, closeLabel, onclose }: Props = $props();
  const TABS = [{ key: 'checks', label: 'findings.title' }, { key: 'ai', label: 'ai.panelTitle' }] as const;
</script>

<header>
  {#if onswitch}
    <div class="tabs">
      {#each TABS as tab (tab.key)}
        <button aria-pressed={tab.key === on} onclick={() => { if (tab.key !== on) onswitch(); }}>{t(tab.label)}</button>
      {/each}
    </div>
  {:else}
    <h2>{t(TABS.find((tab) => tab.key === on)!.label)}</h2>
  {/if}
  <button class="quiet close" title={closeLabel} aria-label={closeLabel} onclick={onclose}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </button>
</header>

<style>
  header { flex: none; display: flex; align-items: center; min-height: 52px; padding: 6px 6px 6px 8px; }
  h2 { flex: 1; margin: 0; padding-left: 8px; font-size: 17px; font-weight: 650; }
  .tabs { flex: 1; min-width: 0; display: flex; gap: 4px; }
  .tabs button { min-height: 40px; padding: 0 12px; border-color: transparent; background: transparent; font-size: 15px; font-weight: 500; color: var(--text-2); white-space: nowrap; }
  .tabs button:hover { background: var(--hover); }
  .tabs button[aria-pressed='true'] { background: var(--fill); font-weight: 650; color: var(--text); }
  .close { display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; }
  .close svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
</style>
