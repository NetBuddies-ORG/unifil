<script lang="ts">
  // Dessine la scène calculée par le cœur. Aucune mise en page ici : seulement le rendu et les clics.
  // Les boutons d'ajout ne sont pas dessinés ici : à l'écran, `AddSlots.svelte` les pose par-dessus, à taille fixe.
  import { sceneSymbolSvg } from './symbols.svelte';
  import { t } from './i18n';
  import type { Scene, Target } from './types';

  let { scene, selected = null, interactive = true, box = null, droppable = null, over = null, moved = null, lit = null, flash = null, onselect = () => {}, onhover = () => {} }: {
    scene: Scene;
    selected?: Target | null;
    /** Faux pour une feuille imprimée : ni sélection ni survol. */
    interactive?: boolean;
    /** Emplacement dans une feuille du dossier ; sans lui, le schéma prend sa taille naturelle. */
    box?: { x: number; y: number; w: number; h: number } | null;
    /** Pendant un glisser : dit si une cible accepte le symbole glissé. */
    droppable?: ((target: Target) => boolean) | null;
    /** Cible survolée pendant un glisser. */
    over?: Target | null;
    /** Élément du schéma qu'on est en train de déplacer. */
    moved?: Target | null;
    /** Éléments qui « s'éclairent » : ce que commanderait l'interrupteur qu'on s'apprête à poser, ou ce qu'emporte celui
     * qu'on déplace (identifiants de points). */
    lit?: Set<number> | null;
    /** Élément qui vient d'être ajouté : un bref éclair montre où il est arrivé. `n` relance l'éclair. */
    flash?: { target: Target; n: number } | null;
    onselect?: (target: Target | null) => void;
    /** Branche survolée par la souris (null en la quittant). */
    onhover?: (target: Target | null) => void;
  } = $props();

  const same = (a: Target | null | undefined, b: Target) => !!a && a.t === b.t && a.id === b.id;
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<svg x={box?.x} y={box?.y} width={box ? box.w : scene.width} height={box ? box.h : scene.height} viewBox="0 0 {scene.width} {scene.height}" class:screen={!box} role="img" aria-label={t('diagram.label')}>
  {#each scene.hits as h}
    {#if lit && h.target.t === 'point' && lit.has(h.target.id)}<rect class="lit" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/if}
    {#if same(selected, h.target) || same(moved, h.target)}<rect class="selbox" class:moved={same(moved, h.target)} x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/if}
    {#if flash && same(flash.target, h.target)}{#key flash.n}<rect class="flash" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/key}{/if}
  {/each}
  {#each scene.lines as l}<line class={l.class} x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
  {#each scene.contacts as c}
    <path class="wire" d="M{c.x} {c.y} V{c.y + 6} M{c.x} {c.y + 30} L{c.x - 9} {c.y + 8}" /><circle cx={c.x - 9} cy={c.y + 8} r="2.6" />
  {/each}
  {#each scene.masks as m}<rect x={m.x} y={m.y} width={m.w} height={m.h} fill="#fff" />{/each}
  {#each scene.symbols as s}
    <!-- Les marques de pose sont dessinées pour un trait horizontal : on les tourne le long du départ vertical. -->
    <g class="sy" transform={s.vertical ? `translate(${s.x} ${s.y}) rotate(-90) translate(-20 -26)` : `translate(${s.x} ${s.y}) scale(${s.scale})`}>{@html sceneSymbolSvg(s.kind, s.inline, s.per_box, s.opts)}</g>
  {/each}
  {#each scene.texts as x}
    <text class:bold={x.bold} class:ref={!!x.page_ref} text-anchor={x.anchor} transform={x.vertical ? `translate(${x.x} ${x.y}) rotate(-90)` : `translate(${x.x} ${x.y})`}>{x.page_ref ? t(x.page_ref.key ?? (x.page_ref.to ? 'ref.to' : x.page_ref.detail ? 'ref.fromDetail' : 'ref.from'), { page: x.page_ref.page, detail: x.page_ref.detail }) : x.key ? t(x.key) : x.text}</text>
  {/each}
  {#each scene.breaks as b}
    <path class="break" d="M{b.x} 4 V{scene.height - 4}" />
    <text class="breaklabel" x={b.x - 6} y="14" text-anchor="end">{t('ref.page', { page: b.page })}</text><text class="breaklabel" x={b.x + 6} y="14">{t('ref.page', { page: b.page + 1 })}</text>
  {/each}
  {#if interactive}
  {#each scene.hits as h}
    <rect class="hit" class:drop={droppable?.(h.target)} class:over={same(over, h.target)} data-t={h.target.t} data-id={h.target.id} x={h.x} y={h.y} width={h.w} height={h.h} rx="6" role="button" tabindex="0" aria-label={t('target.' + h.target.t)}
      onpointerenter={() => onhover(h.target)} onpointerleave={() => onhover(null)}
      onclick={(e) => { e.stopPropagation(); onselect(h.target); }}
      onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect(h.target); } }} />
  {/each}
  {/if}
</svg>

<style>
  svg.screen { display: block; overflow: visible; }
  text.ref { font-style: italic; }
  .break { stroke: var(--accent); stroke-width: 1.2; stroke-dasharray: 7 6; fill: none; opacity: .75; }
  text.breaklabel { fill: var(--accent); font-weight: 600; }
  text { font: 11px system-ui, "Segoe UI", sans-serif; fill: #1b2330; }
  text.bold { font-size: 13px; font-weight: 700; }
  /* À l'écran, la police de l'application, un peu plus grande : la feuille imprimée garde ses tailles. */
  svg.screen text { font-family: var(--font); font-size: 11.5px; font-weight: 450; letter-spacing: 0; }
  svg.screen text.bold { font-size: 14px; font-weight: 650; }
  .wire { stroke: #1b2330; stroke-width: 1.6; fill: none; }
  .bus { stroke: #1b2330; stroke-width: 3; }
  .frame { stroke: #1b2330; stroke-width: 0.8; }
  .ghost { stroke: #9aa3af; stroke-width: 1.4; stroke-dasharray: 3 4; }
  svg.screen .ghost { stroke: #c3c9d2; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: #1b2330; }
  .sy :global(text) { fill: #1b2330; stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
  .hit { fill: transparent; cursor: pointer; outline: none; }
  .hit:hover { fill: rgba(12, 13, 16, .04); }
  .hit:focus-visible { stroke: var(--accent); stroke-width: 2; }
  .hit.drop { fill: rgba(76, 157, 255, .25); stroke: var(--accent); stroke-width: 1.5; stroke-dasharray: 5 4; }
  .hit.over { fill: rgba(76, 157, 255, .7); stroke: var(--accent); stroke-width: 2; stroke-dasharray: none; }
  .selbox { fill: rgba(76, 157, 255, .38); stroke: var(--accent); stroke-width: 1.5; }
  .selbox.moved { stroke-dasharray: 5 4; }
  /* Ce que commandera l'interrupteur : un halo bleu pâle cerclé de bleu, sans trait ajouté au schéma. Un fondu court à
     l'apparition (docs/04-ux.md, « Mouvement » : un fondu de 150 ms au plus reste permis quand le système limite les
     mouvements). */
  .lit { fill: var(--accent-bg); stroke: var(--volt); stroke-width: 2; filter: drop-shadow(0 0 5px rgba(76, 157, 255, .7)); pointer-events: none; animation: lit-in .15s var(--ease); }
  @keyframes lit-in { from { opacity: 0; } }
  /* L'éclair sur l'élément ajouté est volt : à l'encre, c'était un pavé gris (13 novembre 2026). */
  .flash { fill: var(--volt); opacity: 0; animation: flash 1.1s ease-out; pointer-events: none; }
  @keyframes flash { 0% { opacity: .85; } 100% { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .flash { animation: none; } }
</style>
