<script lang="ts">
  // Teinte et force d'une lampe (docs/adr/0053-vue-3d.md), dans sa fiche sur le plan et dans son menu pendant la visite.
  // Le choix habituel de son type n'est pas enregistré : le point garde `null`.
  import { t } from './i18n';
  import { usualTint } from './lighting';
  import type { Command, LampStrength, LampTint, Point } from './types';

  let { point, onrun }: { point: Point; onrun: (command: Command) => unknown } = $props();
  const TINTS: LampTint[] = ['warm', 'neutral', 'cold'];
  const STRENGTHS: (LampStrength | null)[] = ['weak', null, 'strong'];
  const usual = $derived(usualTint(point.kind));
  const tint = $derived(point.tint ?? usual), strength = $derived(point.strength ?? null);
  const set = (tint: LampTint, strength: LampStrength | null) => onrun({ type: 'set_lamp', point: point.id, tint: tint === usual ? null : tint, strength });
</script>

<div class="lamp">
  <span>{t('lamp.tint')}</span>
  <div class="seg" role="group" aria-label={t('lamp.tint')}>
    {#each TINTS as v (v)}<button type="button" class:on={tint === v} aria-pressed={tint === v} onclick={() => { if (tint !== v) set(v, strength); }}>{t('lamp.tint.' + v)}</button>{/each}
  </div>
  <span>{t('lamp.strength')}</span>
  <div class="seg" role="group" aria-label={t('lamp.strength')}>
    {#each STRENGTHS as v (v)}<button type="button" class:on={strength === v} aria-pressed={strength === v} onclick={() => { if (strength !== v) set(tint, v); }}>{t('lamp.strength.' + (v ?? 'normal'))}</button>{/each}
  </div>
  <p>{point.quantity > 1 ? t('lamp.all', { n: point.quantity }) + ' ' : ''}{t('lamp.help')}</p>
</div>

<style>
  .lamp { display: grid; gap: 4px; margin: 8px 0; }
  .lamp > span { font-size: 13px; color: var(--text-2); }
  .seg { display: grid; grid-template-columns: repeat(3, 1fr); margin-bottom: 4px; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .seg button { min-height: 40px; padding: 0 8px; border: 0; border-radius: 0; background: transparent; font-size: 13px; color: var(--text-2); }
  .seg button + button { border-left: 1px solid var(--line); }
  .seg button.on { background: var(--accent); color: #fff; font-weight: 600; }
  /* Le cadre coupe ce qui dépasse : l'anneau se dessine à l'intérieur. */
  .seg button:focus-visible { outline: none; box-shadow: inset 0 0 0 3px var(--volt), inset 0 0 0 5px #fff; }
  p { margin: 0; font-size: 12px; color: var(--text-2); }
</style>
