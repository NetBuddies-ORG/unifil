<script lang="ts">
  // Les boutons d'ajout, posés par-dessus le schéma aux endroits que donne le cœur (`Scene.plus`).
  // Leur cible garde 40 px à tous les zooms (docs/04-ux.md) : seule leur position suit la vue.
  // Un petit nœud au repos, sur le circuit survolé ou choisi ; le nœud le plus proche de la souris grandit doucement
  // en « + » (17 novembre 2026). Sa forme dit ce qu'il ajoute : un losange sur le rail (circuit, différentiel), un
  // rond sur le fil du circuit (dérivation), une flèche au bout d'une ligne (à la suite). Pas de libellé : une
  // infobulle courte si la souris s'attarde ; le lecteur d'écran garde la phrase complète.
  // Grandi, survolé, atteint au clavier ou menu ouvert, un « + » prolonge son fil en pointillés jusqu'à l'endroit où
  // se branchera l'élément ajouté (`Plus.preview`, donné par le cœur) : rien ne bouge, le fil laisse passer le pointeur.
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

  let { scene, cam, pointer = null, rail = () => false, open, shown = () => true, preview = () => false, label, short, over = null, active = null, moving = false, hidePlus = false, lineMark, insertLabel, itemMark, itemInsertLabel, circuitMark, circuitInsertLabel, diffMark, oninsertdiff, holderBranch, diffBranch, onhover = () => {}, room = Infinity, onadd, oninsertcircuit }: {
    scene: Scene;
    cam: { x: number; y: number; k: number };
    /** La souris sur le schéma, depuis son coin haut gauche, ou `null`. */
    pointer?: { x: number; y: number } | null;
    /** Un « + » du rail (nouveau circuit ou différentiel) : il apparaît aussi quand la souris s'en approche. */
    rail?: (target: Target) => boolean;
    /** Le bouton qui s'ouvrirait de lui-même (branche survolée, choisie ou vide) : plus de libellé à ouvrir, il n'est
     * plus lu que pour le fil fantôme d'une branche vide (`preview`). */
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

  /** Rayon d'approche en pixels : au-delà, le nœud reste petit ; à 14 px, il est grandi. */
  const NEAR = 64;
  const NEAR2 = NEAR * NEAR;
  /** Le seul « + » qui grandit à l'approche : le plus proche de la souris parmi ceux qui peuvent se montrer. */
  const nearest = $derived.by(() => {
    if (!pointer || moving) return { i: -1, g: 0 };
    let best = -1, d2 = NEAR2;
    const px = pointer.x, py = pointer.y;
    for (let i = 0; i < scene.plus.length; i++) {
      const p = scene.plus[i];
      if (!shown(p.target, i) && !rail(p.target)) continue;
      const dx = cam.x + p.x * cam.k - px, dy = cam.y + p.y * cam.k - py;
      const e2 = dx * dx + dy * dy;
      if (e2 < d2) { d2 = e2; best = i; }
    }
    if (best < 0) return { i: -1, g: 0 };
    const g = Math.max(0, Math.min(1, 1 - (Math.sqrt(d2) - 14) / (NEAR - 14)));
    return g > 0 ? { i: best, g } : { i: -1, g: 0 };
  });
  /** De 0 (nœud) à 1 (« + » entier). */
  const grow = (p: { target: Target }, i: number) =>
    hot === i || preview(p.target, i) || same(active, p.target) || same(over, p.target) ? 1 : nearest.i === i ? nearest.g : 0;
  /** Un repère « Insérer ici » ne prend le pointeur que si la souris est dessus (9 px de son centre) : posé entre deux
   * symboles serrés, il prenait le clic destiné au symbole voisin (docs/04-ux.md : deux zones cliquables ne se
   * chevauchent jamais). Le clavier les atteint tous. */
  const onMark = (x: number, y: number) => {
    if (!pointer) return false;
    const dx = cam.x + x * cam.k - pointer.x, dy = cam.y + y * cam.k - pointer.y;
    return dx * dx + dy * dy <= 81;
  };
  /** Entre deux éléments d'une dérivation, l'écart à l'écran : sous 6 px, aucun repère (le schéma est trop réduit pour
   * viser entre deux symboles ; on insère en glissant depuis la bibliothèque, ou en zoomant). */
  const roomBetweenItems = $derived(8 * cam.k >= 6);
  /** La forme dit ce qu'on ajoute. */
  const shape = (target: Target) => (rail(target) ? 'diamond' : target.t === 'branch' ? 'tag' : 'circle');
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
          {#if !moving && (hot === i || same(active, p.target) || preview(p.target, i) || (nearest.i === i && nearest.g > .5))}
            {#each p.preview as l}<line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
          {/if}
        {/each}
      </g>
    </svg>
    {#each scene.plus as p, i}
      {#if shown(p.target, i) || same(active, p.target) || same(over, p.target) || nearest.i === i}
      {@const g = grow(p, i)}
      <button class="slot {shape(p.target)}" class:quiet={nearest.i !== i && hot !== i} class:left={toLeft(p)} class:hot={hot === i || same(over, p.target) || same(active, p.target)}
        style="transform: translate3d({cam.x + p.x * cam.k}px, {cam.y + p.y * cam.k}px, 0); --g: {g}" data-t={p.target.t} data-id={p.target.id} data-branch="{p.target.t}:{p.target.id}"
        aria-label={label(p.target)} aria-haspopup="dialog" aria-expanded={same(active, p.target)}
        onpointerenter={() => (hot = i)} onpointerleave={() => { if (hot === i) hot = -1; }}
        onfocus={(e) => { if (e.currentTarget.matches(':focus-visible')) hot = i; }} onblur={() => { if (hot === i) hot = -1; }}
        onclick={(e) => { e.stopPropagation(); onadd(p.target, e.currentTarget.getBoundingClientRect()); }}>
        <svg class="node" viewBox="-12 -12 24 24" aria-hidden="true">
          {#if shape(p.target) === 'diamond'}<path class="rest" d="M0 -10.5 L10.5 0 L0 10.5 L-10.5 0 Z" /><path class="live" d="M0 -10.5 L10.5 0 L0 10.5 L-10.5 0 Z" />
          {:else if shape(p.target) === 'tag'}<path class="rest" d="M-10 -8.5 H2.5 Q4 -8.5 5 -7.4 L10.5 0 L5 7.4 Q4 8.5 2.5 8.5 H-10 Z" /><path class="live" d="M-10 -8.5 H2.5 Q4 -8.5 5 -7.4 L10.5 0 L5 7.4 Q4 8.5 2.5 8.5 H-10 Z" />
          {:else}<circle class="rest" r="10" /><circle class="live" r="10" />{/if}
          <path class="plus" d={shape(p.target) === 'tag' ? 'M-2 -4.5 V4.5 M-6.5 0 H2.5' : 'M0 -4.5 V4.5 M-4.5 0 H4.5'} />
        </svg>
        <span class="tip" aria-hidden="true">{short(p.target)}</span>
      </button>
      {/if}
    {/each}
  {/if}
  {#each scene.inserts as m (m.circuit + ':' + m.at)}
    {@const mark = lineMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins" class:active={mark === 'target'} class:quiet={mark !== 'target' && !onMark(m.x, m.y)} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: {insH}px; margin-top: {-insH / 2}px"
        data-t="circuit" data-id={m.circuit} data-branch="circuit:{m.circuit}" aria-label={insertLabel(m.circuit, m.at)} aria-haspopup="dialog" aria-expanded={mark === 'target' && !moving}
        tabindex={moving ? -1 : 0} onclick={(e) => { e.stopPropagation(); onadd({ t: 'circuit', id: m.circuit }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insert')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux rangées : une barre en travers du fil, là où la dérivation viendra. -->
        <span class="dropbar" style="transform: translate3d({cam.x + (m.x - 16) * cam.k}px, {cam.y + m.y * cam.k - 1.5}px, 0); width: {112 * cam.k}px; height: 3px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.item_inserts as m (m.branch + ':' + m.at)}
    {@const mark = itemMark(m)}
    {#if mark === 'target' || (mark !== 'hidden' && (roomBetweenItems || moving))}
      <button class="ins item" class:active={mark === 'target'} class:quiet={mark !== 'target' && !onMark(m.x, m.y)} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: {insH}px; margin-top: {-insH / 2}px"
        data-t="branch" data-id={m.branch} data-branch="branch:{m.branch}" aria-label={itemInsertLabel(m.branch, m.at)} aria-haspopup="dialog" aria-expanded={mark === 'target' && !moving}
        tabindex={moving ? -1 : 0} onclick={(e) => { e.stopPropagation(); onadd({ t: 'branch', id: m.branch }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insert')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux éléments : une barre qui coupe le fil, là où l'élément viendra. -->
        <span class="dropbar" style="transform: translate3d({cam.x + m.x * cam.k - 1.5}px, {cam.y + m.y * cam.k - 20 * cam.k}px, 0); width: 3px; height: {40 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.circuit_inserts as m (m.holder + ':' + m.at)}
    {@const mark = circuitMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins bay" class:active={mark === 'target'} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: 32px; margin-top: -16px"
        data-branch="{holderBranch(m.holder).t}:{m.holder}" aria-label={circuitInsertLabel(m.holder, m.at)} tabindex={moving ? -1 : 0}
        onclick={(e) => { e.stopPropagation(); oninsertcircuit(m.holder, m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insertCircuit')}</span>
      </button>
      {#if moving && mark === 'target'}
        <!-- Entre deux circuits : une barre qui descend du rail, là où le circuit viendra. -->
        <span class="dropbar" style="transform: translate3d({cam.x + m.x * cam.k - 1.5}px, {cam.y + (m.y - 8) * cam.k}px, 0); width: 3px; height: {128 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
  {#each scene.differential_inserts as m (m.board + ':' + (m.parent ?? 'head') + ':' + m.at)}
    {@const mark = diffMark(m)}
    {#if mark !== 'hidden'}
      <button class="ins bay" class:active={mark === 'target'} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: 32px; margin-top: -16px"
        data-branch="{diffBranch(m).t}:{diffBranch(m).id}" aria-label={t('add.insertDifferential')} tabindex={moving ? -1 : 0}
        onclick={(e) => { e.stopPropagation(); oninsertdiff(m); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{moving ? t('move.dropHere') : t('add.insertDifferential')}</span>
      </button>
      {#if moving && mark === 'target'}
        <span class="dropbar" style="transform: translate3d({cam.x + m.x * cam.k - 1.5}px, {cam.y + (m.y - 8) * cam.k}px, 0); width: 3px; height: {64 * cam.k}px" aria-hidden="true"></span>
      {/if}
    {/if}
  {/each}
</div>

<style>
  .slots { position: absolute; inset: 0; z-index: 0; pointer-events: none; }
  /* Le centre du nœud tombe sur le point donné par le cœur. La cible reste de 40 px, invisible. */
  .slot { position: absolute; left: 0; top: 0; display: grid; place-items: center; width: 40px; min-height: 40px; height: 40px; margin: -20px 0 0 -20px; padding: 0; border: 0; border-radius: 50%; background: transparent; pointer-events: auto; color: var(--text); }
  /* Seul le nœud grandi (le plus proche) prend le pointeur : deux zones cliquables ne se chevauchent jamais
     (docs/04-ux.md), même quand le schéma, réduit, serre les nœuds. Le clavier les atteint tous. */
  .slot.quiet { pointer-events: none; }
  .slot:hover { background: transparent; }
  .slot:focus-visible { outline-offset: -6px; }
  /* Le nœud grandit avec l'approche (`--g`, de 0 à 1) : un point de 8 px devient un « + » de 24 px. Doux, sans ressort. */
  .node { width: 24px; height: 24px; overflow: visible; transform: scale(calc(.34 + .66 * var(--g))); transition: transform .15s var(--ease); }
  .rest { fill: #b4bcc7; opacity: calc(1 - var(--g)); transition: opacity .15s var(--ease); }
  .live { fill: #fff; stroke: var(--volt); stroke-width: 1.5; opacity: var(--g); transition: opacity .15s var(--ease), fill .15s var(--ease); }
  .plus { fill: none; stroke: var(--text); stroke-width: 1.8; stroke-linecap: round; opacity: var(--g); transition: opacity .15s var(--ease), stroke .15s var(--ease); }
  /* Survolé, atteint au clavier, visé par un glisser ou menu ouvert : plein. */
  .slot.hot .live { fill: var(--volt); }
  .slot.hot .plus { stroke: #fff; }
  /* L'infobulle : seulement si la souris s'attarde (0,6 s), tout de suite au clavier. */
  .tip { position: absolute; left: 32px; top: 50%; transform: translateY(-50%); padding: 3px 8px; border-radius: 6px; background: var(--text); color: #fff; font-size: 12px; font-weight: 560; line-height: 1.3; white-space: nowrap; opacity: 0; pointer-events: none; transition: opacity .14s ease; }
  .slot.left .tip { left: auto; right: 32px; }
  .slot:hover .tip { opacity: 1; transition-delay: .6s; }
  .slot:focus-visible .tip { opacity: 1; }
  .slot[aria-expanded="true"] .tip { opacity: 0; transition-delay: 0s; }
  .slot:hover, .slot:focus-visible, .slot.hot { z-index: 2; }
  /* Au clavier, pas d'animation (docs/04-ux.md, « Mouvement ») : le « + » atteint est grandi d'un coup. */
  .slot:focus-visible .node, .slot:focus-visible .rest, .slot:focus-visible .live, .slot:focus-visible .plus { transition: none; }

  /* Le fil fantôme : sous les boutons, un peu plus foncé que les fils fantômes du schéma, il laisse passer le pointeur. */
  .ghosts { position: absolute; inset: 0; z-index: -1; width: 100%; height: 100%; overflow: visible; pointer-events: none; }
  .ghosts line { stroke: #7b8492; stroke-width: 1.6; stroke-dasharray: 3 4; stroke-linecap: round; animation: bar-in .12s ease-out; }

  /* Repère d'insertion : un rond posé sur le fil (point) ou sur le rail (circuit) ; « Insérer ici » au survol. */
  .ins { position: absolute; left: 0; top: 0; display: flex; align-items: center; min-height: 0; margin-left: -20px; padding: 0 0 0 11px; border: 0; border-radius: 20px; background: transparent; pointer-events: auto; white-space: nowrap; color: var(--accent); }
  .ins:hover { background: transparent; }
  .ins.quiet { pointer-events: none; }
  .mark { flex: none; display: grid; place-items: center; width: 18px; height: 18px; border: 1.5px solid #b4bcc7; border-radius: 50%; background: #b4bcc7; transform: scale(.45); transition: background-color .15s var(--ease), color .15s var(--ease), transform .15s var(--ease); }
  .mark svg { opacity: 0; transition: opacity .15s ease; }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { transform: none; }
  .ins:hover .mark svg, .ins:focus-visible .mark svg, .ins.active .mark svg { opacity: 1; }
  .mark svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .ins .label { font-size: 12px; }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { border-color: var(--volt); background: var(--volt); color: #fff; }
  /* Pendant un glisser, les places possibles se voient en bleu. */
  .moving .ins:not(.active) .mark { border-color: var(--volt); background: #fff; }
  .ins .label { max-width: 0; overflow: hidden; opacity: 0; transition: opacity .14s ease; }
  /* Comme les « + » : une infobulle si la souris s'attarde, tout de suite au clavier et pendant un glisser. */
  .ins:hover .label, .ins:focus-visible .label, .moving .ins.active .label { max-width: 200px; margin-left: 6px; padding: 3px 8px; border-radius: 6px; background: var(--text); color: #fff; opacity: 1; }
  .ins:hover .label { transition-delay: .6s; }
  /* Pendant un glisser : les repères montrent seulement, le pointeur passe au schéma dessous. L'endroit visé grossit. */
  .moving .ins { pointer-events: none; }
  .moving .ins:not(.active) .mark { opacity: .55; }
  .moving .ins.active .mark { transform: scale(1.35); }
  /* Entre deux éléments, « Déposer ici » se lit au-dessus du repère : à droite, il cachait les éléments qui suivent,
     ceux qu'un interrupteur déposé là commanderait et qui s'éclairent (20 novembre 2026). */
  .moving .ins.item.active .label { position: absolute; left: 0; bottom: 100%; margin: 0 0 2px; }
  /* L'endroit où tombera l'élément glissé : une barre bleue, sous le repère. */
  .dropbar { position: absolute; left: 0; top: 0; z-index: -1; border-radius: 2px; background: var(--accent); pointer-events: none; animation: bar-in .12s ease-out; }
  @keyframes bar-in { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .node, .rest, .live, .plus, .tip, .label, .mark, .mark svg { transition: none; } .dropbar, .ghosts line { animation: none; } }
</style>
