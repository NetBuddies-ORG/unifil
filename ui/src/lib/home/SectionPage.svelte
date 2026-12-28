<script lang="ts" generics="K extends string">
  // La page d'une section de l'accueil : son titre, sa bascule et ses actions en haut, puis un panneau blanc et, dessous,
  // une ligne d'explication (Apprendre, RGIE, Réglages, À propos). Tout est facultatif ; sans titre, pas d'en-tête.
  import type { Snippet } from 'svelte';
  import { slidingPill } from '../motion';

  let { title = '', tabs = [], tab = $bindable(), before, actions, foot = '', children }: {
    title?: string;
    /** `dot` : ce que dit le point d'un onglet qui a du neuf. */
    tabs?: { key: K; label: string; dot?: string }[];
    tab?: K;
    /** Devant le titre : un retour. */
    before?: Snippet;
    actions?: Snippet;
    foot?: string;
    children: Snippet;
  } = $props();

  let panel = $state<HTMLElement>();
  // Un autre onglet se lit depuis son début, là où tout le panneau défile.
  $effect(() => { void tab; if (panel) panel.scrollTop = 0; });
</script>

{#if title}
<header>
  {@render before?.()}
  <h1>{title}</h1>
  {#if tabs.length}
  <div class="seg" role="tablist" aria-label={title} use:slidingPill>
    {#each tabs as x (x.key)}
      <button role="tab" aria-selected={tab === x.key} class:on={tab === x.key} onclick={() => (tab = x.key)}>{x.label}{#if x.dot}<i title={x.dot} role="img" aria-label={x.dot}></i>{/if}</button>
    {/each}
  </div>
  {/if}
  <div class="actions">{@render actions?.()}</div>
</header>
{/if}

<div class="panel" bind:this={panel}>
  {@render children()}
  {#if foot}<p class="foot">{foot}</p>{/if}
</div>

<style>
  header { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; min-height: 72px; padding: 8px 12px 8px 32px; }
  h1 { margin: 0; font-size: 26px; font-weight: 680; letter-spacing: -0.035em; }
  .seg { display: flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .seg button { min-height: 40px; padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; }
  .seg button:hover { color: var(--text); }
  .seg button.on { color: var(--text); font-weight: 620; }
  .seg i { display: inline-block; width: 7px; height: 7px; margin-left: 8px; border-radius: 50%; background: var(--volt); box-shadow: 0 0 0 1.5px var(--accent); vertical-align: 1px; }
  .actions { flex: 1 1 0; display: flex; align-items: center; justify-content: flex-end; gap: 8px; min-width: min-content; }
  .actions :global(input) { flex: 1 1 110px; width: 110px; min-width: 110px; max-width: 320px; }
  .actions :global(:is(button, a)) { flex: none; }

  .panel { flex: 1; min-height: 0; display: flex; flex-direction: column; margin: 0 var(--gap) var(--gap); overflow: hidden; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  .panel:first-child { margin-top: var(--gap); }
  .foot { flex: none; margin: 0; padding: 13px 20px; border-top: 1px solid var(--line); font-size: 14px; color: var(--muted); }

  /* Peu de place, ou texte agrandi : tout le panneau défile (voir aussi `TwoPane.svelte`). */
  @container app (max-width: 800px) {
    header { padding-left: 16px; }
    .seg button { padding: 0 10px; }
    .panel { overflow: auto; }
  }
</style>
