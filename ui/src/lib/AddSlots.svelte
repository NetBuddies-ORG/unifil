<script lang="ts">
  // Les boutons d'ajout, posés par-dessus le schéma aux endroits que donne le cœur (`Scene.plus`).
  // Ils gardent la même taille à tous les zooms (cible de 40 px, docs/04-ux.md) : seule leur position suit la vue.
  // Discrets au repos, ils s'ouvrent en « Ajouter… » quand on survole ou choisit leur branche, ou au clavier.
  // Entre deux points d'un circuit survolé ou choisi, un repère « Insérer ici » (`Scene.inserts`).
  import { t } from './i18n';
  import type { Scene, Target } from './types';

  let { scene, cam, open, label, over = null, active = null, inserts, insertLabel, activeInsert = null, onadd }: {
    scene: Scene;
    cam: { x: number; y: number; k: number };
    /** Le bouton affiche son libellé (branche survolée, choisie, ou encore vide). */
    open: (target: Target, index: number) => boolean;
    label: (target: Target) => string;
    /** Cible survolée pendant un glisser depuis la bibliothèque. */
    over?: Target | null;
    /** Cible dont le menu d'ajout est ouvert. */
    active?: Target | null;
    /** Les repères d'insertion de ce circuit sont-ils visibles ? */
    inserts: (circuit: number) => boolean;
    insertLabel: (circuit: number, at: number) => string;
    /** Repère d'insertion dont le menu est ouvert. */
    activeInsert?: { circuit: number; at: number } | null;
    /** `at` : position d'insertion, pour un repère entre deux points. */
    onadd: (target: Target, anchor: DOMRect, at?: number) => void;
  } = $props();

  // Le repère tient entre deux rangées : jamais plus haut que l'espace qui les sépare à ce zoom.
  const insH = $derived(Math.max(24, Math.min(40, 60 * cam.k - 20)));
  const isActive = (circuit: number, at: number) => !!activeInsert && activeInsert.circuit === circuit && activeInsert.at === at;

  const same = (a: Target | null, b: Target) => !!a && a.t === b.t && a.id === b.id;
</script>

<div class="slots">
  {#each scene.plus as p, i}
    <button class="slot" class:open={open(p.target, i)} class:over={same(over, p.target)} class:active={same(active, p.target)}
      style="left: {cam.x + p.x * cam.k}px; top: {cam.y + p.y * cam.k}px" data-t={p.target.t} data-id={p.target.id}
      aria-label={label(p.target)} aria-haspopup="dialog" aria-expanded={same(active, p.target)}
      onclick={(e) => { e.stopPropagation(); onadd(p.target, e.currentTarget.getBoundingClientRect()); }}>
      <span class="dot" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 3.5v9M3.5 8h9" /></svg></span>
      <span class="label" aria-hidden="true">{label(p.target)}</span>
    </button>
  {/each}
  {#each scene.inserts as m (m.circuit + ':' + m.at)}
    {#if inserts(m.circuit) || isActive(m.circuit, m.at)}
      <button class="ins" class:active={isActive(m.circuit, m.at)} style="left: {cam.x + m.x * cam.k}px; top: {cam.y + m.y * cam.k}px; height: {insH}px; margin-top: {-insH / 2}px"
        data-t="circuit" data-id={m.circuit} aria-label={insertLabel(m.circuit, m.at)} aria-haspopup="dialog" aria-expanded={isActive(m.circuit, m.at)}
        onclick={(e) => { e.stopPropagation(); onadd({ t: 'circuit', id: m.circuit }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{t('add.insert')}</span>
      </button>
    {/if}
  {/each}
</div>

<style>
  .slots { position: absolute; inset: 0; pointer-events: none; }
  /* Le centre du rond tombe sur le point donné par le cœur ; le libellé s'ouvre vers la droite. */
  .slot { position: absolute; display: flex; align-items: center; gap: 0; min-height: 40px; height: 40px; margin: -20px 0 0 -20px; padding: 0 0 0 7px; border: 0; border-radius: 20px; background: transparent; pointer-events: auto; white-space: nowrap; color: var(--muted); }
  .slot:hover { background: transparent; }
  .dot { flex: none; display: grid; place-items: center; width: 26px; height: 26px; border: 1.5px dashed #aab2bd; border-radius: 50%; background: #fff; transition: border-color .12s ease, background-color .12s ease, color .12s ease; }
  .dot svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .label { max-width: 0; overflow: hidden; font-size: 13px; font-weight: 600; opacity: 0; transition: max-width .16s ease, opacity .12s ease, padding .16s ease; }

  /* Ouvert : une pastille blanche bordée de bleu, « + Ajouter… ». */
  .slot.open, .slot:hover, .slot:focus-visible { color: var(--accent); }
  .slot.open .dot, .slot:hover .dot, .slot:focus-visible .dot { border: 1.5px solid var(--accent); }
  .slot.open .label, .slot:hover .label, .slot:focus-visible .label { max-width: 260px; padding: 0 12px 0 8px; opacity: 1; }
  .slot.open, .slot:hover, .slot:focus-visible { background: #fff; box-shadow: inset 0 0 0 1px var(--accent); }
  .slot:focus-visible { outline-offset: 2px; }
  /* Survolé, visé par un glisser, ou menu ouvert : plein. */
  .slot:hover .dot, .slot.over .dot, .slot.active .dot { background: var(--accent); border-color: var(--accent); color: #fff; }
  .slot.over { color: var(--accent); }
  .slot.active { box-shadow: none; background: transparent; }
  .slot.active .label { max-width: 0; padding: 0; opacity: 0; }

  /* Repère d'insertion : un petit rond posé sur le fil, entre deux rangées ; « Insérer ici » au survol. */
  .ins { position: absolute; display: flex; align-items: center; min-height: 0; margin-left: -20px; padding: 0 0 0 11px; border: 0; border-radius: 20px; background: transparent; pointer-events: auto; white-space: nowrap; color: var(--accent); animation: appear .12s ease-out; }
  .ins:hover { background: transparent; }
  .mark { flex: none; display: grid; place-items: center; width: 18px; height: 18px; border: 1.5px solid var(--accent); border-radius: 50%; background: #fff; transition: background-color .12s ease, color .12s ease; }
  .mark svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .ins .label { font-size: 12px; }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { background: var(--accent); color: #fff; }
  .ins:hover .label, .ins:focus-visible .label { max-width: 200px; margin-left: 6px; padding: 2px 10px; border-radius: 12px; background: #fff; box-shadow: inset 0 0 0 1px var(--accent); opacity: 1; }
  @keyframes appear { from { opacity: 0; transform: scale(.6); } }
  @media (prefers-reduced-motion: reduce) { .dot, .label { transition: none; } .ins { animation: none; } }
</style>
