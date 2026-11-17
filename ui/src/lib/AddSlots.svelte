<script lang="ts">
  // Les boutons d'ajout, posés par-dessus le schéma aux endroits que donne le cœur (`Scene.plus`).
  // Ils gardent la même taille à tous les zooms (cible de 40 px, docs/04-ux.md) : seule leur position suit la vue.
  // Discrets au repos, ils s'ouvrent en « Ajouter… » quand on survole ou choisit leur branche, ou au clavier.
  // Survolé, atteint au clavier ou menu ouvert, un « + » prolonge son fil en pointillés jusqu'à l'endroit où se
  // branchera l'élément ajouté (`Plus.preview`, donné par le cœur) : rien ne bouge, le fil laisse passer le pointeur.
  // Les repères d'insertion (`Scene.item_inserts` entre deux éléments d'une dérivation, `Scene.inserts` entre deux
  // dérivations, `Scene.circuit_inserts` pour un circuit) : « Insérer ici » sur la branche survolée ou choisie ; pendant
  // un glisser, ils montrent où l'élément tombera.
  import { t } from './i18n';
  import type { Scene, Target } from './types';

  type Insert = Scene['inserts'][number];
  type ItemInsert = Scene['item_inserts'][number];
  type CircuitInsert = Scene['circuit_inserts'][number];
  type DifferentialInsert = Scene['differential_inserts'][number];
  /** `target` : l'endroit où tombera l'élément glissé, ou celui dont le menu est ouvert. */
  export type Mark = 'hidden' | 'shown' | 'target';

  let { scene, cam, open, shown = () => true, preview = () => false, label, short, over = null, active = null, moving = false, hidePlus = false, lineMark, insertLabel, itemMark, itemInsertLabel, circuitMark, circuitInsertLabel, diffMark, oninsertdiff, holderBranch, diffBranch, onhover = () => {}, room = Infinity, onadd, oninsertcircuit }: {
    scene: Scene;
    cam: { x: number; y: number; k: number };
    /** Le bouton affiche son libellé (branche survolée, choisie, ou encore vide). */
    open: (target: Target, index: number) => boolean;
    /** Le bouton est affiché : ceux du bout des dérivations seulement sur leur circuit survolé ou choisi, pour ne pas
     * couvrir le schéma de ronds. */
    shown?: (target: Target, index: number) => boolean;
    /** Le fil fantôme s'affiche sans survol (branche encore vide). */
    preview?: (target: Target, index: number) => boolean;
    /** Phrase complète, lue par le lecteur d'écran. */
    label: (target: Target) => string;
    /** Texte visible, court : un verbe et un nom. */
    short: (target: Target) => string;
    /** Cible survolée pendant un glisser depuis la bibliothèque. */
    over?: Target | null;
    /** Cible dont le menu d'ajout est ouvert. */
    active?: Target | null;
    /** Un glisser est en cours : les repères laissent passer le pointeur vers le schéma. */
    moving?: boolean;
    /** Les « + » s'effacent pendant qu'on déplace un élément du schéma. */
    hidePlus?: boolean;
    /** Repère entre deux dérivations d'un circuit. */
    lineMark: (m: Insert) => Mark;
    insertLabel: (circuit: number, at: number) => string;
    /** Repère entre deux éléments d'une dérivation. */
    itemMark: (m: ItemInsert) => Mark;
    itemInsertLabel: (branch: number, at: number) => string;
    circuitMark: (m: CircuitInsert) => Mark;
    circuitInsertLabel: (holder: number, at: number) => string;
    diffMark: (m: DifferentialInsert) => Mark;
    oninsertdiff: (m: DifferentialInsert) => void;
    /** La branche d'un repère de circuit (son différentiel ou son sous-tableau) et d'un repère de différentiel. */
    holderBranch: (holder: number) => Target;
    diffBranch: (m: DifferentialInsert) => Target;
    /** Largeur visible du schéma, en pixels depuis son bord gauche (hors du volet de réglages). */
    room?: number;
    /** La souris entre sur un bouton ou un repère : sa branche devient la branche survolée (`null` en le quittant). */
    onhover?: (target: Target | null) => void;
    /** `at` : position d'insertion, pour un repère d'un circuit (cible `circuit`) ou d'une dérivation (cible `branch`). */
    onadd: (target: Target, anchor: DOMRect, at?: number) => void;
    oninsertcircuit: (holder: number, at: number) => void;
  } = $props();

  // Le repère tient entre deux rangées : jamais plus haut que l'espace qui les sépare à ce zoom.
  const insH = $derived(Math.max(24, Math.min(40, 60 * cam.k - 20)));

  const same = (a: Target | null, b: Target) => !!a && a.t === b.t && a.id === b.id;
  /** Le libellé ouvert vers la droite sortirait de la partie visible (ou passerait sous le volet) : il s'ouvre à gauche. */
  const toLeft = (p: { x: number; target: Target }) => cam.x + p.x * cam.k + 20 + short(p.target).length * 7.5 + 28 > room;
  /** Le « + » survolé ou atteint au clavier. */
  let hot = $state(-1);
  // Les « + » changent de place et d'ordre à chaque nouvelle vue : l'ancien numéro ne désigne plus le même.
  $effect(() => { void scene; hot = -1; });
</script>

<!-- Le survol des boutons (déjà accessibles un à un) garde la branche ouverte : rien à faire au clavier ici. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="slots" class:moving
  onpointerover={(e) => { const b = (e.target as Element).closest('button') as HTMLElement | null; if (b?.dataset.branch) { const [t, id] = b.dataset.branch.split(':'); onhover({ t: t as Target['t'], id: Number(id) }); } }}
  onpointerout={(e) => { if ((e.target as Element).closest('button') && !(e.relatedTarget as Element | null)?.closest?.('.slots button')) onhover(null); }}>
  {#if !hidePlus}
    <!-- Dans le repère du schéma : le fil fantôme a l'épaisseur et les pointillés des autres fils fantômes. -->
    <svg class="ghosts" aria-hidden="true">
      <g transform="translate({cam.x} {cam.y}) scale({cam.k})">
        {#each scene.plus as p, i}
          {#if !moving && (hot === i || same(active, p.target) || preview(p.target, i))}
            {#each p.preview as l}<line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
          {/if}
        {/each}
      </g>
    </svg>
    {#each scene.plus as p, i}
      {#if shown(p.target, i) || same(active, p.target) || same(over, p.target)}
      <button class="slot" class:left={toLeft(p)} class:open={open(p.target, i)} class:over={same(over, p.target)} class:active={same(active, p.target)}
        style="left: {cam.x + p.x * cam.k}px; top: {cam.y + p.y * cam.k}px" data-t={p.target.t} data-id={p.target.id} data-branch="{p.target.t}:{p.target.id}"
        aria-label={label(p.target)} aria-haspopup="dialog" aria-expanded={same(active, p.target)}
        onpointerenter={() => (hot = i)} onpointerleave={() => { if (hot === i) hot = -1; }}
        onfocus={(e) => { if (e.currentTarget.matches(':focus-visible')) hot = i; }} onblur={() => { if (hot === i) hot = -1; }}
        onclick={(e) => { e.stopPropagation(); onadd(p.target, e.currentTarget.getBoundingClientRect()); }}>
        <span class="dot" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 3.5v9M3.5 8h9" /></svg></span>
        <span class="label" aria-hidden="true">{short(p.target)}</span>
      </button>
      {/if}
    {/each}
  {/if}
  {#each scene.inserts as m (m.circuit + ':' + m.at)}
    {@const mark = lineMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins" class:active={mark === 'target'} style="left: {cam.x + m.x * cam.k}px; top: {cam.y + m.y * cam.k}px; height: {insH}px; margin-top: {-insH / 2}px"
        data-t="circuit" data-id={m.circuit} data-branch="circuit:{m.circuit}" aria-label={insertLabel(m.circuit, m.at)} aria-haspopup="dialog" aria-expanded={mark === 'target' && !moving}
        tabindex={moving ? -1 : 0} onclick={(e) => { e.stopPropagation(); onadd({ t: 'circuit', id: m.circuit }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insert')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux rangées : une barre en travers du fil, là où la dérivation viendra. -->
        <span class="dropbar" style="left: {cam.x + (m.x - 16) * cam.k}px; top: {cam.y + m.y * cam.k - 1.5}px; width: {112 * cam.k}px; height: 3px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.item_inserts as m (m.branch + ':' + m.at)}
    {@const mark = itemMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins" class:active={mark === 'target'} style="left: {cam.x + m.x * cam.k}px; top: {cam.y + m.y * cam.k}px; height: {insH}px; margin-top: {-insH / 2}px"
        data-t="branch" data-id={m.branch} data-branch="branch:{m.branch}" aria-label={itemInsertLabel(m.branch, m.at)} aria-haspopup="dialog" aria-expanded={mark === 'target' && !moving}
        tabindex={moving ? -1 : 0} onclick={(e) => { e.stopPropagation(); onadd({ t: 'branch', id: m.branch }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insert')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux éléments : une barre qui coupe le fil, là où l'élément viendra. -->
        <span class="dropbar" style="left: {cam.x + m.x * cam.k - 1.5}px; top: {cam.y + m.y * cam.k - 20 * cam.k}px; width: 3px; height: {40 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.circuit_inserts as m (m.holder + ':' + m.at)}
    {@const mark = circuitMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins bay" class:active={mark === 'target'} style="left: {cam.x + m.x * cam.k}px; top: {cam.y + m.y * cam.k}px; height: 32px; margin-top: -16px"
        data-branch="{holderBranch(m.holder).t}:{m.holder}" aria-label={circuitInsertLabel(m.holder, m.at)} tabindex={moving ? -1 : 0}
        onclick={(e) => { e.stopPropagation(); oninsertcircuit(m.holder, m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insertCircuit')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux circuits : une barre qui descend du rail, là où le circuit viendra. -->
        <span class="dropbar" style="left: {cam.x + m.x * cam.k - 1.5}px; top: {cam.y + (m.y - 8) * cam.k}px; width: 3px; height: {128 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.differential_inserts as m (m.board + ':' + (m.parent ?? 'head') + ':' + m.at)}
    {@const mark = diffMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins bay" class:active={mark === 'target'} style="left: {cam.x + m.x * cam.k}px; top: {cam.y + m.y * cam.k}px; height: 32px; margin-top: -16px"
        data-branch="{diffBranch(m).t}:{diffBranch(m).id}" aria-label={t('add.insertDifferential')} tabindex={moving ? -1 : 0}
        onclick={(e) => { e.stopPropagation(); oninsertdiff(m); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insertDifferential')}</span>
      </button>
      {#if moving && mark === 'target'}
        <span class="dropbar" style="left: {cam.x + m.x * cam.k - 1.5}px; top: {cam.y + (m.y - 8) * cam.k}px; width: 3px; height: {64 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
</div>

<style>
  .slots { position: absolute; inset: 0; z-index: 0; pointer-events: none; }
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
  /* Ouvert, il passe au-dessus des boutons et repères voisins que son libellé recouvre. La pastille est plus fine que
     la cible de 40 px : elle cache moins le fil fantôme et le schéma autour. */
  .slot { isolation: isolate; }
  .slot::before { content: ''; position: absolute; inset: 5px 0; z-index: -1; border-radius: 15px; }
  .slot.open, .slot:hover, .slot:focus-visible { z-index: 2; }
  .slot.open::before, .slot:hover::before, .slot:focus-visible::before { background: #fff; box-shadow: inset 0 0 0 1px var(--accent); }
  .slot:focus-visible { outline-offset: 2px; }
  /* Ouvert vers la gauche : le rond reste à sa place, le libellé passe avant lui. */
  .slot.left { flex-direction: row-reverse; padding: 0 7px 0 0; transform: translateX(calc(-100% + 40px)); }
  .slot.left.open .label, .slot.left:hover .label, .slot.left:focus-visible .label { padding: 0 8px 0 12px; }
  /* Survolé, visé par un glisser, ou menu ouvert : plein. */
  .slot:hover .dot, .slot.over .dot, .slot.active .dot { background: var(--accent); border-color: var(--accent); color: #fff; }
  .slot.over { color: var(--accent); }
  .slot.active::before { box-shadow: none; background: transparent; }
  .slot.active .label { max-width: 0; padding: 0; opacity: 0; }

  /* Le fil fantôme : sous les boutons, un peu plus foncé que les fils fantômes du schéma, il laisse passer le pointeur. */
  .ghosts { position: absolute; inset: 0; z-index: -1; width: 100%; height: 100%; overflow: visible; pointer-events: none; }
  .ghosts line { stroke: #7b8492; stroke-width: 1.6; stroke-dasharray: 3 4; stroke-linecap: round; animation: bar-in .12s ease-out; }

  /* Repère d'insertion : un rond posé sur le fil (point) ou sur le rail (circuit) ; « Insérer ici » au survol. */
  .ins { position: absolute; display: flex; align-items: center; min-height: 0; margin-left: -20px; padding: 0 0 0 11px; border: 0; border-radius: 20px; background: transparent; pointer-events: auto; white-space: nowrap; color: var(--accent); animation: appear .12s ease-out; }
  .ins:hover { background: transparent; }
  .mark { flex: none; display: grid; place-items: center; width: 18px; height: 18px; border: 1.5px solid var(--accent); border-radius: 50%; background: #fff; transition: background-color .12s ease, color .12s ease, transform .12s ease; }
  .mark svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .ins .label { font-size: 12px; }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { background: var(--accent); color: #fff; }
  .ins:hover .label, .ins:focus-visible .label, .moving .ins.active .label { max-width: 200px; margin-left: 6px; padding: 2px 10px; border-radius: 12px; background: #fff; box-shadow: inset 0 0 0 1px var(--accent); opacity: 1; }
  /* Pendant un glisser : les repères montrent seulement, le pointeur passe au schéma dessous. L'endroit visé grossit. */
  .moving .ins { pointer-events: none; }
  .moving .ins:not(.active) .mark { opacity: .55; }
  .moving .ins.active .mark { transform: scale(1.35); }
  /* L'endroit où tombera l'élément glissé : une barre bleue, sous le repère. */
  .dropbar { position: absolute; z-index: -1; border-radius: 2px; background: var(--accent); pointer-events: none; animation: bar-in .12s ease-out; }
  @keyframes bar-in { from { opacity: 0; } }
  @keyframes appear { from { opacity: 0; transform: scale(.6); } }
  @media (prefers-reduced-motion: reduce) { .dot, .label, .mark { transition: none; } .ins, .dropbar, .ghosts line { animation: none; } }
</style>
