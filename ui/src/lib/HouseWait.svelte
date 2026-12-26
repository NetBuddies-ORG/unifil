<script lang="ts">
  // L'attente de la vue 3D : le niveau en volumes simples, à la place exacte qu'il aura, puis un fondu vers la vraie vue.
  // Three.js occupe la page pendant qu'il prépare la première image : seuls `transform` et `opacity` bougent, sur des
  // éléments entiers, pour que le navigateur les anime sans elle.
  import { fade } from 'svelte/transition';
  import { t } from './i18n';
  import type { PlanScene, View } from './types';

  let { plan, levels, drawn = true }: { plan: PlanScene; levels: View['document']['floors']; /** Faux quand la vue s'ouvre dans une pièce : on n'y verra pas le niveau d'en haut. */ drawn?: boolean } = $props();
  let w = $state(0), h = $state(0);
  let project = $state.raw<typeof import('./waiting').waiting | null>(null);
  // Sans le dessin, la barre et le texte suffisent.
  void import('./waiting').then((m) => (project = m.waiting), () => {});
  const shapes = $derived(drawn && project && w && h ? project(plan, levels, w, h) : null);
</script>

<div class="wait" bind:clientWidth={w} bind:clientHeight={h} out:fade={{ duration: 240 }}>
  {#if shapes}
    <svg viewBox="0 0 {w} {h}" aria-hidden="true">{#each shapes.ground as f}<polygon class={f.matter} points={f.points} />{/each}</svg>
    <svg class="rise" viewBox="0 0 {w} {h}" aria-hidden="true">{#each shapes.volumes as f}<polygon class={f.matter} class:shade={f.shade} points={f.points} />{/each}</svg>
  {/if}
  <div class="note glass">
    <p role="status">{t('house.loading')}</p>
    <div class="track" aria-hidden="true"><span></span></div>
  </div>
</div>

<style>
  .wait { position: absolute; inset: 0; z-index: 4; overflow: hidden; background: var(--paper); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  polygon { fill: #f4f2ec; stroke: #a9adb3; stroke-width: .6; stroke-linejoin: round; }
  polygon.shade { fill: #e2dfd7; }
  .floor { fill: #e6ddcf; stroke: none; }
  .top { fill: #59616e; stroke: #59616e; }
  .glass:is(polygon) { fill: #9cc8e4; fill-opacity: .4; }
  .leaf, .tread { fill: #d5bb99; }
  .front { fill: #5a4032; }
  .rise { animation: rise .36s var(--ease) both; }
  .note { position: absolute; left: 50%; bottom: 24px; display: grid; gap: 8px; padding: 12px 16px; transform: translateX(-50%); white-space: nowrap; animation: late .2s var(--ease) .3s both; }
  .note p { margin: 0; font-size: 14px; font-weight: 560; color: var(--text); }
  .track { height: 3px; overflow: hidden; border-radius: 999px; background: var(--line); }
  .track span { display: block; width: 40%; height: 100%; border-radius: 999px; background: var(--accent); animation: flow 1.2s var(--ease) infinite; will-change: transform; }
  @keyframes rise { from { opacity: 0; transform: translateY(12px); } }
  /* Si la vue est vite prête, le message n'a pas le temps de clignoter. */
  @keyframes late { from { opacity: 0; } }
  @keyframes flow { from { transform: translateX(-100%); } to { transform: translateX(250%); } }
  @media (prefers-reduced-motion: reduce) {
    .rise, .track span { animation: none; }
    .track span { width: 100%; opacity: .5; }
  }
</style>
