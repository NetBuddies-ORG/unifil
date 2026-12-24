<script lang="ts">
  // Visite guidée de l'écran « Installation », en quatre étapes (docs/04-ux.md, « Aide intégrée ») :
  // une zone mise en évidence et une bulle à côté. On peut la passer à tout moment.
  import { onMount } from 'svelte';
  import { t } from './i18n';
  import { onControl } from './keys';

  let { onclose }: { onclose: () => void } = $props();

  const STEPS = [
    { key: 'tour.1', target: '.steps' },
    { key: 'tour.2', target: 'aside.lib' },
    { key: 'tour.3', target: '.canvas' },
    { key: 'tour.4', target: '.status' },
  ];
  let i = $state(0);
  let rect = $state<DOMRect | null>(null);
  let card = $state<HTMLElement | null>(null);

  function measure() {
    rect = document.querySelector(STEPS[i].target)?.getBoundingClientRect() ?? null;
  }
  onMount(measure);
  $effect(() => { void i; measure(); card?.focus(); });

  // La bulle se place à droite de la zone, sinon à gauche, sinon dessous ; toujours dans la fenêtre.
  const pos = $derived.by(() => {
    if (!rect) return { left: 24, top: 24 };
    const w = 360, gap = 16, vw = window.innerWidth, vh = window.innerHeight;
    let left = rect.right + gap <= vw - w ? rect.right + gap : rect.left - gap - w >= 8 ? rect.left - gap - w : Math.min(vw - w - 8, Math.max(8, rect.left));
    let top = rect.right + gap <= vw - w || rect.left - gap - w >= 8 ? Math.max(8, rect.top + 8) : Math.min(vh - 220, rect.bottom + gap);
    if (rect.width > vw * 0.4 && rect.height > vh * 0.5) { left = rect.left + rect.width / 2 - w / 2; top = rect.top + rect.height / 2 - 90; }
    return { left, top: Math.min(top, vh - 220) };
  });

  function next() {
    if (i + 1 < STEPS.length) i += 1; else onclose();
  }
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') onclose();
    else if (e.key === 'ArrowRight' || (e.key === 'Enter' && !onControl(e))) { e.preventDefault(); next(); }
    else if (e.key === 'ArrowLeft' && i > 0) i -= 1;
  }
</script>

<svelte:window onresize={measure} onkeydown={onkey} />

<div class="veil" aria-hidden="true">
  {#if rect}<div class="spot" style="left: {rect.left - 6}px; top: {rect.top - 6}px; width: {rect.width + 12}px; height: {rect.height + 12}px"></div>{/if}
</div>
<div class="card" role="dialog" aria-modal="true" aria-labelledby="tour-title" tabindex="-1" bind:this={card} style="left: {pos.left}px; top: {pos.top}px">
  {#key i}
    <div class="stepbody">
      <p class="count">{t('tour.counter', { n: i + 1, total: STEPS.length })}</p>
      <h2 id="tour-title">{t(STEPS[i].key)}</h2>
      <p>{t(STEPS[i].key + '.text')}</p>
    </div>
  {/key}
  <div class="actions">
    <button class="quiet" onclick={onclose}>{t('tour.skip')}</button>
    <button class="primary" onclick={next}>{i + 1 < STEPS.length ? t('tour.next') : t('tour.done')}</button>
  </div>
</div>

<style>
  .veil { position: fixed; inset: 0; z-index: 60; pointer-events: auto; animation: veil-in .18s var(--ease); }
  .spot { position: fixed; border-radius: var(--radius); box-shadow: 0 0 0 9999px rgba(17, 24, 39, .5); outline: 2px solid var(--accent); transition: left .24s var(--ease), top .24s var(--ease), width .24s var(--ease), height .24s var(--ease); }
  .card { position: fixed; z-index: 61; width: 360px; padding: 16px 20px; border: 1px solid var(--line-strong); border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 12px 32px rgba(17, 24, 39, .2); transition: left .24s var(--ease), top .24s var(--ease); animation: card-in .18s var(--ease); }
  .card:focus { outline: none; }
  .stepbody { animation: step-in .15s var(--ease); }
  .count { margin: 0; font-size: 13px; font-weight: 600; color: var(--accent); }
  h2 { margin: 4px 0 6px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  .stepbody > p:not(.count) { margin: 0; }
  .actions { display: flex; justify-content: space-between; margin-top: 16px; }
  .actions button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  @keyframes veil-in { from { opacity: 0; } }
  @keyframes card-in { from { opacity: 0; transform: translateY(6px) scale(.97); } }
  @keyframes step-in { from { opacity: 0; transform: translateY(3px); } }
  @media (prefers-reduced-motion: reduce) { .veil, .card, .stepbody { animation: none; } .spot, .card { transition: none; } }
</style>
