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

  let { scene, cam, pointer = null, gesturing = false, rail = () => false, open, shown = () => true, preview = () => false, label, short, over = null, active = null, moving = false, ghosted = false, pasting = false, hidePlus = false, lineMark, insertLabel, itemMark, itemInsertLabel, circuitMark, circuitInsertLabel, diffMark, oninsertdiff, holderBranch, diffBranch, onhover = () => {}, room = Infinity, roomH = Infinity, onadd, oninsertcircuit, onpaste }: {
    scene: Scene;
    cam: { x: number; y: number; k: number };
    /** La souris sur le schéma, depuis son coin haut gauche, ou `null`. */
    pointer?: { x: number; y: number } | null;
    /** Geste de vue continu (glisser le fond, molette/zoom) : les nœuds s'effacent pour ne pas freiner le dessin. */
    gesturing?: boolean;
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
    /** L'élément glissé est dessiné en fantôme à l'endroit visé (`Unifilaire`) : au bout d'un circuit, son fil y mène
     * déjà, la barre du repère ne le barre pas. */
    ghosted?: boolean;
    /** Mode « Coller ici » : les repères compatibles restent visibles et cliquables pour poser la copie. */
    pasting?: boolean;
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
    /** Largeur et hauteur visibles du schéma, en pixels depuis son bord haut gauche (hors volet de réglages). */
    room?: number;
    roomH?: number;
    /** La souris entre sur un bouton ou un repère : sa branche devient la branche survolée (`null` en le quittant). */
    onhover?: (target: Target | null) => void;
    /** `at` : position d'insertion, pour un repère d'un circuit (cible `circuit`) ou d'une dérivation (cible `branch`). */
    onadd: (target: Target, anchor: DOMRect, at?: number) => void;
    oninsertcircuit: (holder: number, at: number) => void;
    onpaste?: (where: { t: 'circuit'; holder: number; at: number } | { t: 'line'; circuit: number; at: number } | { t: 'item'; branch: number; at: number }) => void;
  } = $props();

  // Le repère tient entre deux rangées : jamais plus haut que l'espace qui les sépare à ce zoom.
  const insH = $derived(Math.max(24, Math.min(40, 60 * cam.k - 20)));

  const same = (a: Target | null, b: Target) => !!a && a.t === b.t && a.id === b.id;
  const VIEW_PAD = 64;
  const inView = (x: number, y: number) => {
    const sx = cam.x + x * cam.k, sy = cam.y + y * cam.k;
    return sx >= -VIEW_PAD && sx <= room + VIEW_PAD && sy >= -VIEW_PAD && sy <= roomH + VIEW_PAD;
  };
  /** Le libellé ouvert vers la droite sortirait de la partie visible (ou passerait sous le volet) : il s'ouvre à gauche. */
  const toLeft = (p: { x: number; target: Target }) => cam.x + p.x * cam.k + 20 + short(p.target).length * 7.5 + 28 > room;
  /** Le « + » survolé ou atteint au clavier. */
  let hot = $state(-1);

  /** Rayon d'approche en pixels : au-delà, le nœud reste petit ; à 14 px, il est grandi. */
  const NEAR = 64;
  const NEAR2 = NEAR * NEAR;
  /** Le seul « + » qui grandit à l'approche : le plus proche de la souris parmi ceux qui peuvent se montrer. */
  const nearest = $derived.by(() => {
    if (!pointer || moving || gesturing || hidePlus) return { i: -1, g: 0 };
    let best = -1, d2 = NEAR2;
    const px = pointer.x, py = pointer.y;
    for (let i = 0; i < scene.plus.length; i++) {
      const p = scene.plus[i];
      const dx = cam.x + p.x * cam.k - px, dy = cam.y + p.y * cam.k - py;
      const e2 = dx * dx + dy * dy;
      if (e2 >= d2) continue;
      if (!shown(p.target, i) && !rail(p.target)) continue;
      d2 = e2; best = i;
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
  // Pré-filtrage des repères visibles : sur un grand schéma (400 points), le template ne parcourt ainsi qu'une poignée
  // d'éléments au lieu de plus d'un millier à chaque changement de vue ou de glisser.
  const visiblePlus = $derived.by(() => {
    if (hidePlus || gesturing) return [];
    const out: { p: Scene['plus'][number]; i: number }[] = [];
    const ni = nearest.i;
    for (let i = 0; i < scene.plus.length; i++) {
      const p = scene.plus[i];
      const force = same(active, p.target) || same(over, p.target) || ni === i;
      if (!force && !inView(p.x, p.y)) continue;
      if (force || shown(p.target, i)) out.push({ p, i });
    }
    return out;
  });
  const ghostLines = $derived.by(() => {
    if (hidePlus || moving || gesturing) return [];
    const out: Scene['plus'][number]['preview'][number][] = [];
    for (const { p, i } of visiblePlus) {
      if (hot === i || same(active, p.target) || preview(p.target, i) || (nearest.i === i && nearest.g > .5)) {
        for (const l of p.preview) out.push(l);
      }
    }
    return out;
  });
  const visibleInserts = $derived.by(() => {
    if (gesturing) return [];
    const out: { m: Insert; mark: Mark }[] = [];
    for (const m of scene.inserts) {
      const mark = lineMark(m);
      if (mark === 'hidden') continue;
      if (mark === 'target' || inView(m.x, m.y)) out.push({ m, mark });
    }
    return out;
  });
  const visibleItemInserts = $derived.by(() => {
    if (gesturing) return [];
    const out: { m: ItemInsert; mark: Mark }[] = [];
    const allow = roomBetweenItems || moving || pasting;
    for (const m of scene.item_inserts) {
      const mark = itemMark(m);
      if (mark === 'hidden') continue;
      if (mark === 'target' || (allow && inView(m.x, m.y))) out.push({ m, mark });
    }
    return out;
  });
  const visibleCircuitInserts = $derived.by(() => {
    if (gesturing) return [];
    const out: { m: CircuitInsert; mark: Mark }[] = [];
    for (const m of scene.circuit_inserts) {
      const mark = circuitMark(m);
      if (mark === 'hidden') continue;
      if (mark === 'target' || inView(m.x, m.y)) out.push({ m, mark });
    }
    return out;
  });
  const visibleDiffInserts = $derived.by(() => {
    if (gesturing) return [];
    const out: { m: DifferentialInsert; mark: Mark }[] = [];
    for (const m of scene.differential_inserts) {
      const mark = diffMark(m);
      if (mark === 'hidden') continue;
      if (mark === 'target' || inView(m.x, m.y)) out.push({ m, mark });
    }
    return out;
  });
  /** En cours de glisser : les repères ne sont ni cliquables ni focalisables. Un seul `<path>` dessine tous les ronds
   *  possibles (évite de créer et détruire des dizaines de boutons à chaque passage d'une dérivation à l'autre) et un
   *  seul repère actif porte l'étiquette « Déposer ici » et la barre bleue. Sa place est donnée depuis l'origine du
   *  schéma (la vue est portée par `.aim`) : il glisse d'une place à l'autre sans traîner quand la vue défile. */
  const movingOverlay = $derived.by(() => {
    if (!moving || gesturing) return null;
    const dots: string[] = [];
    let activeMark: {
      x: number;
      y: number;
      cls: string;
      h: number;
      label: string;
      barX: number;
      barY: number;
      barW: number;
      barH: number;
    } | null = null;
    const dot = (x: number, y: number) => {
      const sx = cam.x + x * cam.k, sy = cam.y + y * cam.k;
      dots.push(`M${sx - 4} ${sy}a4 4 0 1 0 8 0a4 4 0 1 0 -8 0`);
    };
    for (const { m, mark } of visibleInserts) {
      if (mark === 'target') {
        activeMark = {
          x: m.x * cam.k, y: m.y * cam.k, cls: 'ins', h: insH, label: t('move.dropHere'),
          barX: (m.x - 16) * cam.k, barY: m.y * cam.k - 1.5, barW: m.end && ghosted ? 0 : 112 * cam.k, barH: 3,
        };
      } else dot(m.x, m.y);
    }
    for (const { m, mark } of visibleItemInserts) {
      if (mark === 'target') {
        activeMark = {
          x: m.x * cam.k, y: m.y * cam.k, cls: 'ins item', h: insH, label: t('move.dropHere'),
          barX: m.x * cam.k - 1.5, barY: m.y * cam.k - 20 * cam.k, barW: 3, barH: 40 * cam.k,
        };
      } else dot(m.x, m.y);
    }
    for (const { m, mark } of visibleCircuitInserts) {
      if (mark === 'target') {
        activeMark = {
          x: m.x * cam.k, y: m.y * cam.k, cls: 'ins bay', h: 32, label: t('move.dropHere'),
          barX: m.x * cam.k - 1.5, barY: (m.y - 8) * cam.k, barW: 3, barH: 128 * cam.k,
        };
      } else dot(m.x, m.y);
    }
    for (const { m, mark } of visibleDiffInserts) {
      if (mark === 'target') {
        activeMark = {
          x: m.x * cam.k, y: m.y * cam.k, cls: 'ins bay', h: 32, label: t('move.dropHere'),
          barX: m.x * cam.k - 1.5, barY: (m.y - 8) * cam.k, barW: 3, barH: 64 * cam.k,
        };
      } else dot(m.x, m.y);
    }
    return { dots: dots.join(''), active: activeMark };
  });
  // Les « + » changent de place et d'ordre à chaque nouvelle vue : l'ancien numéro ne désigne plus le même.
  $effect(() => { void scene; hot = -1; });
</script>

<!-- Le survol des boutons (déjà accessibles un à un) garde la branche ouverte : rien à faire au clavier ici. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="slots" class:moving class:pasting class:gesturing
  onpointerover={(e) => { const b = (e.target as Element).closest('button') as HTMLElement | null; if (b?.dataset.branch) { const [t, id] = b.dataset.branch.split(':'); onhover({ t: t as Target['t'], id: Number(id) }); } }}
  onpointerout={(e) => { if ((e.target as Element).closest('button') && !(e.relatedTarget as Element | null)?.closest?.('.slots button')) onhover(null); }}>
  {#if !hidePlus && !gesturing}
    {#if ghostLines.length}
      <!-- Dans le repère du schéma : le fil fantôme a l'épaisseur et les pointillés des autres fils fantômes. -->
      <svg class="ghosts" aria-hidden="true">
        <g transform="translate({cam.x} {cam.y}) scale({cam.k})">
          {#each ghostLines as l}<line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
        </g>
      </svg>
    {/if}
    {#each visiblePlus as { p, i } (p.target.t + ':' + p.target.id + ':' + i)}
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
    {/each}
  {/if}
  {#if moving && movingOverlay}
    {#if movingOverlay.dots}
      <svg class="movemarks" aria-hidden="true"><path d={movingOverlay.dots} /></svg>
    {/if}
    {#if movingOverlay.active}
      {@const a = movingOverlay.active}
      <div class="aim" style="transform: translate3d({cam.x}px, {cam.y}px, 0)" aria-hidden="true">
        <div class="{a.cls} active" style="transform: translate3d({a.x}px, {a.y}px, 0); height: {a.h}px; margin-top: {-a.h / 2}px">
          <span class="mark"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
          <span class="label">{a.label}</span>
        </div>
        {#if a.barW}<span class="dropbar" style="transform: translate3d({a.barX}px, {a.barY}px, 0); width: {a.barW}px; height: {a.barH}px"></span>{/if}
      </div>
    {/if}
  {:else}
  {#each visibleInserts as { m, mark } (m.circuit + ':' + m.at)}
      <button class="ins" class:active={mark === 'target'} class:quiet={!pasting && mark !== 'target' && !onMark(m.x, m.y)} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: {insH}px; margin-top: {-insH / 2}px"
        data-t="circuit" data-id={m.circuit} data-branch="circuit:{m.circuit}" aria-label={pasting ? t('clip.pasteHere') : insertLabel(m.circuit, m.at)} aria-haspopup={pasting ? undefined : 'dialog'} aria-expanded={!pasting && mark === 'target'}
        tabindex={0} onclick={(e) => { e.stopPropagation(); if (pasting && onpaste) onpaste({ t: 'line', circuit: m.circuit, at: m.at }); else onadd({ t: 'circuit', id: m.circuit }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{pasting ? t('clip.pasteHere') : t('add.insert')}</span>
      </button>
  {/each}
  {#each visibleItemInserts as { m, mark } (m.branch + ':' + m.at)}
      <button class="ins item" class:active={mark === 'target'} class:quiet={!pasting && mark !== 'target' && !onMark(m.x, m.y)} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: {insH}px; margin-top: {-insH / 2}px"
        data-t="branch" data-id={m.branch} data-branch="branch:{m.branch}" aria-label={pasting ? t('clip.pasteHere') : itemInsertLabel(m.branch, m.at)} aria-haspopup={pasting ? undefined : 'dialog'} aria-expanded={!pasting && mark === 'target'}
        tabindex={0} onclick={(e) => { e.stopPropagation(); if (pasting && onpaste) onpaste({ t: 'item', branch: m.branch, at: m.at }); else onadd({ t: 'branch', id: m.branch }, e.currentTarget.getBoundingClientRect(), m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{pasting ? t('clip.pasteHere') : t('add.insert')}</span>
      </button>
  {/each}
  {#each visibleCircuitInserts as { m, mark } (m.holder + ':' + m.at)}
      <button class="ins bay" class:active={mark === 'target'} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: 32px; margin-top: -16px"
        data-branch="{holderBranch(m.holder).t}:{m.holder}" aria-label={pasting ? t('clip.pasteHere') : circuitInsertLabel(m.holder, m.at)} tabindex={0}
        onclick={(e) => { e.stopPropagation(); if (pasting && onpaste) onpaste({ t: 'circuit', holder: m.holder, at: m.at }); else oninsertcircuit(m.holder, m.at); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{pasting ? t('clip.pasteHere') : t('add.insertCircuit')}</span>
      </button>
  {/each}
  {#each visibleDiffInserts as { m, mark } (m.board + ':' + (m.parent ?? 'head') + ':' + m.at)}
      <button class="ins bay" class:active={mark === 'target'} style="transform: translate3d({cam.x + m.x * cam.k}px, {cam.y + m.y * cam.k}px, 0); height: 32px; margin-top: -16px"
        data-branch="{diffBranch(m).t}:{diffBranch(m).id}" aria-label={t('add.insertDifferential')} tabindex={0}
        onclick={(e) => { e.stopPropagation(); oninsertdiff(m); }}>
        <span class="mark" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M8 4.5v7M4.5 8h7" /></svg></span>
        <span class="label" aria-hidden="true">{t('add.insertDifferential')}</span>
      </button>
  {/each}
  {/if}
</div>

<style>
  .slots { position: absolute; inset: 0; z-index: 0; pointer-events: none; }
  .slots.gesturing { opacity: 0; }
  /* Le centre du nœud tombe sur le point donné par le cœur. La cible reste de 40 px, invisible. */
  .slot { position: absolute; left: 0; top: 0; display: grid; place-items: center; width: 40px; min-height: 40px; height: 40px; margin: -20px 0 0 -20px; padding: 0; border: 0; border-radius: 50%; background: transparent; pointer-events: auto; color: var(--text); }
  /* Seul le nœud grandi (le plus proche) prend le pointeur : deux zones cliquables ne se chevauchent jamais
     (docs/04-ux.md), même quand le schéma, réduit, serre les nœuds. Le clavier les atteint tous. */
  .slot.quiet { pointer-events: none; }
  .slot:hover { background: transparent; }
  .slot:focus-visible { outline-offset: -6px; }
  /* Le nœud grandit avec l'approche (`--g`, de 0 à 1) : un point de 8 px devient un « + » de 24 px. Doux, sans ressort. */
  .node { width: 24px; height: 24px; overflow: visible; transform: scale(calc(.34 + .66 * var(--g))); transition: transform .15s var(--ease); }
  .rest { fill: var(--node); opacity: calc(1 - var(--g)); transition: opacity .15s var(--ease); }
  .live { fill: #fff; stroke: var(--volt); stroke-width: 1.5; opacity: var(--g); transition: opacity .15s var(--ease), fill .15s var(--ease); }
  .plus { fill: none; stroke: var(--text); stroke-width: 1.8; stroke-linecap: round; opacity: var(--g); transition: opacity .15s var(--ease), stroke .15s var(--ease); }
  /* Survolé, atteint au clavier, visé par un glisser ou menu ouvert : plein. */
  .slot.hot .live { fill: var(--volt); }
  .slot.hot .plus { stroke: #fff; }
  /* L'infobulle : seulement si la souris s'attarde (0,6 s), tout de suite au clavier. */
  .tip { position: absolute; left: 32px; top: 50%; transform: translateY(-50%); padding: 3px 8px; border-radius: 6px; background: var(--text); color: #fff; font-size: var(--label); font-weight: 560; line-height: 1.3; white-space: nowrap; opacity: 0; pointer-events: none; transition: opacity .14s ease; }
  .slot.left .tip { left: auto; right: 32px; }
  .slot:hover .tip { opacity: 1; transition-delay: .6s; }
  .slot:focus-visible .tip { opacity: 1; }
  .slot[aria-expanded="true"] .tip { opacity: 0; transition-delay: 0s; }
  .slot:hover, .slot:focus-visible, .slot.hot { z-index: 2; }
  /* Au clavier, pas d'animation (docs/04-ux.md, « Mouvement ») : le « + » atteint est grandi d'un coup. */
  .slot:focus-visible .node, .slot:focus-visible .rest, .slot:focus-visible .live, .slot:focus-visible .plus { transition: none; }

  /* Le fil fantôme : sous les boutons, un peu plus foncé que les fils fantômes du schéma, il laisse passer le pointeur. */
  .ghosts, .movemarks { position: absolute; inset: 0; z-index: -1; width: 100%; height: 100%; overflow: visible; pointer-events: none; }
  .ghosts line { stroke: #7b8492; stroke-width: 1.6; stroke-dasharray: 3 4; stroke-linecap: round; animation: bar-in .12s ease-out; }
  .movemarks path { fill: #fff; stroke: var(--volt); stroke-width: 1.5; opacity: .55; }

  /* Repère d'insertion : un rond posé sur le fil (point) ou sur le rail (circuit) ; « Insérer ici » au survol. */
  .ins { position: absolute; left: 0; top: 0; display: flex; align-items: center; min-height: 0; margin-left: -20px; padding: 0 0 0 11px; border: 0; border-radius: 20px; background: transparent; pointer-events: auto; white-space: nowrap; color: var(--accent); }
  .ins:hover { background: transparent; }
  .ins.quiet { pointer-events: none; }
  .mark { flex: none; display: grid; place-items: center; width: 18px; height: 18px; border: 1.5px solid var(--node); border-radius: 50%; background: var(--node); transform: scale(.45); transition: background-color .15s var(--ease), color .15s var(--ease), transform .15s var(--ease); }
  .mark svg { opacity: 0; transition: opacity .15s ease; }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { transform: none; }
  .ins:hover .mark svg, .ins:focus-visible .mark svg, .ins.active .mark svg { opacity: 1; }
  .mark svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .ins .label { font-size: var(--label); }
  .ins:hover .mark, .ins:focus-visible .mark, .ins.active .mark { border-color: var(--volt); background: var(--volt); color: var(--on-volt); }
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
  /* Mode « Coller ici » : toutes les places compatibles sont visibles en pastilles bleues ; « Coller ici » s'affiche au survol sans délai. */
  .pasting .ins { z-index: 2; }
  .pasting .ins:hover, .pasting .ins:focus-visible { z-index: 5; }
  .pasting .ins .mark { transform: none; border-color: var(--volt); background: var(--accent-bg); color: #1c5fb8; }
  .pasting .ins .mark svg { opacity: 1; }
  .pasting .ins:hover .mark, .pasting .ins:focus-visible .mark { background: var(--volt); color: var(--on-volt); transform: scale(1.15); }
  .pasting .ins:hover .label, .pasting .ins:focus-visible .label { background: var(--volt); color: var(--on-volt); font-weight: 600; transition-delay: 0s; }
  /* Entre deux éléments, « Déposer ici » se lit au-dessus du repère : à droite, il cachait les éléments qui suivent,
     ceux qu'un interrupteur déposé là commanderait et qui s'éclairent (20 novembre 2026). */
  .moving .ins.item.active .label { position: absolute; left: 0; bottom: 100%; margin: 0 0 2px; }
  /* Sur le fil d'un circuit, il se lit à gauche du repère : à droite, il couvrait le fantôme de l'élément glissé,
     dessiné là où il tombera (15 décembre 2026). */
  .moving .ins.active:not(.item):not(.bay) .label { position: absolute; right: 100%; top: 50%; margin: 0; transform: translateY(-50%); }
  /* L'endroit où tombera l'élément glissé : une barre bleue, sous le repère. */
  .dropbar { position: absolute; left: 0; top: 0; z-index: -1; border-radius: 2px; background: var(--accent); pointer-events: none; animation: bar-in .12s ease-out; }
  /* Un seul repère visé : il glisse d'une place à l'autre au lieu de s'éteindre et de se rallumer (docs/04-ux.md,
     « Mouvement », glisser-déposer). `.aim` suit la vue, sans transition. */
  .aim { position: absolute; left: 0; top: 0; pointer-events: none; }
  .aim .ins, .aim .dropbar { transition: transform .12s var(--ease); }
  @keyframes bar-in { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .node, .rest, .live, .plus, .tip, .label, .mark, .mark svg { transition: none; } .dropbar, .ghosts line { animation: none; } }
</style>
