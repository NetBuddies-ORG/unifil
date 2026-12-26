<script lang="ts">
  // La planche de l'accueil : le schéma d'un projet posé sur des points comme à l'étape Installation, une barre de
  // verre en bas. Pour l'exemple (`visit`), une visite se joue trois fois à l'arrivée sur l'écran, puis une fois au
  // survol : la vue va d'arrêt en arrêt sur le schéma, puis sur le plan de position ; les dessins et les arrêts
  // viennent du cœur (`Request::Preview`). Décision et règles : docs/adr/0047-visite-de-l-exemple.md.
  import { untrack, type Snippet } from 'svelte';
  import { t } from '../i18n';
  import { reducedMotion } from '../motion';
  import type { Preview, PreviewStop } from '../types';

  let { preview, title, sub, action, onopen, visit = false, status, extra, tools }: {
    /** Les dessins du projet montré et les arrêts de sa visite ; `null` tant que le cœur n'a pas répondu. */
    preview: Preview | null;
    title: string;
    sub: string;
    /** Le libellé du bouton : toute la planche le déclenche. */
    action: string;
    onopen: () => void;
    /** Joue la visite : l'exemple seulement. */
    visit?: boolean;
    /** L'état du projet, sous le sous-titre. */
    status?: Snippet;
    /** Un second bouton dans la barre, à côté de celui qui ouvre. */
    extra?: Snippet;
    /** D'autres boutons, dans le coin de la planche (le menu « ⋯ »). */
    tools?: Snippet;
  } = $props();

  type Layer = PreviewStop['on'];
  /** Trois tours à l'arrivée, puis plus rien ne bouge ni ne tourne (budget « processeur au repos »). */
  const ROUNDS = 3;
  /** En millisecondes : le déplacement vers un arrêt (comme la transition CSS), la pause sur l'arrêt, l'attente
   * avant le premier tour, et le temps de survol qui lance un tour. */
  const TRAVEL = 1100, HOLD = 2100, START = 700, DWELL = 250;
  /** Le plus fort zoom d'un arrêt, en pixels par unité du dessin : l'image est posée à cette taille, puis seulement
   * déplacée et réduite par `transform`. */
  const MAX_ZOOM: Record<Layer, number> = { diagram: 1.5, plan: 2.5 };
  /** La marge autour d'un arrêt, et sous la barre de verre. */
  const PAD = 12;

  const uid = $props.id();
  let hovered = $state(false);
  let bar = $state<HTMLElement | null>(null);
  let stage = $state<HTMLElement | null>(null);
  let layers = $state<Record<Layer, HTMLImageElement | null>>({ diagram: null, plan: null });
  let shown = $state<Layer>('diagram');
  /** La visite se joue. `alone` : elle est partie d'elle-même (les tours de l'arrivée), d'où le bouton de pause.
   * `paused` : ce bouton l'a arrêtée sur place, et la reprend. */
  let playing = $state(false);
  let alone = $state(false);
  let paused = $state(false);
  /** Le retour à la place d'origine est plus rapide qu'un déplacement de la visite. */
  let back = $state(false);
  let caption = $state<{ n: number; total: number; key: string } | null>(null);
  let byHover = false;
  let at: PreviewStop | null = null;
  let timer = 0;
  let dwell = 0;
  /** Ce que la minuterie attend de jouer : la reprise après une pause le joue tout de suite. */
  let pending: () => void = () => {};

  const src = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg.replace('<rect width="100%" height="100%" fill="#fff"/>', ''));

  /** Où poser un dessin pour montrer un arrêt. Sans arrêt, la place de repos : la gauche du schéma (arrivée,
   * compteur, barre, premiers circuits), calée à gauche ; le schéma entier serait trop petit. */
  function frame(stop: PreviewStop | null) {
    if (!stage || !preview) return null;
    const w = stage.clientWidth, h = stage.clientHeight;
    // Au-dessus de la barre, qui prend deux lignes dans une planche étroite.
    const free = h - (bar?.offsetHeight ?? 72) - 2 * PAD;
    if (!stop) {
      const d = preview.diagram;
      if (!d.width || !d.height) return null;
      const k = Math.min(MAX_ZOOM.diagram, (w - 24) / Math.min(d.width, d.height * 1.9), (free - 16) / d.height);
      return { layer: 'diagram' as Layer, k, x: 16, y: 16 + (free - 16 - d.height * k) / 2 };
    }
    const k = Math.min(MAX_ZOOM[stop.on], (w - 2 * PAD) / stop.w, (free - 2 * PAD) / stop.h);
    return { layer: stop.on, k, x: w / 2 - (stop.x + stop.w / 2) * k, y: free / 2 - (stop.y + stop.h / 2) * k };
  }
  /** Déplace la vue. Un dessin qui arrive se pose d'abord à sa place, sans glisser, puis apparaît en fondu. */
  function show(stop: PreviewStop | null, instant = false) {
    at = stop;
    const f = frame(stop);
    const img = f && layers[f.layer];
    if (!f || !img) return;
    const jump = instant || f.layer !== shown;
    if (jump) img.style.transitionProperty = 'opacity';
    img.style.transform = `translate(${f.x.toFixed(1)}px, ${f.y.toFixed(1)}px) scale(${(f.k / MAX_ZOOM[f.layer]).toFixed(4)})`;
    if (jump) {
      void img.offsetWidth;
      img.style.transitionProperty = '';
    }
    shown = f.layer;
  }
  function rest(instant = false) {
    caption = null;
    show(null, instant);
  }
  function later(run: () => void, ms: number) {
    pending = run;
    timer = window.setTimeout(run, ms);
  }
  function play(rounds: number) {
    clearTimeout(timer);
    const stops = preview?.stops ?? [];
    if (!stops.length || reducedMotion()) {
      playing = alone = false;
      return;
    }
    let i = 0, round = 1;
    playing = true;
    back = false;
    const next = () => {
      if (i < stops.length) {
        caption = { n: i + 1, total: stops.length, key: stops[i].key };
        show(stops[i]);
        i += 1;
      } else {
        rest();
        if (round === rounds) {
          playing = alone = byHover = false;
          return;
        }
        round += 1;
        i = 0;
      }
      later(next, TRAVEL + HOLD);
    };
    next();
  }
  /** Arrête la visite là où elle est : plus rien ne bouge ni ne tourne, jusqu'à la reprise. */
  function pause() {
    clearTimeout(timer);
    paused = true;
  }
  function resume() {
    paused = false;
    pending();
  }
  /** Arrête tout et rend la planche à sa place. */
  function halt() {
    clearTimeout(timer);
    clearTimeout(dwell);
    playing = alone = byHover = paused = false;
    back = true;
    rest();
  }

  // À l'arrivée sur l'écran, dès que les dessins sont là : la place de repos, sans mouvement, puis les tours.
  $effect(() => {
    if (!preview || !stage || !layers.diagram) return;
    const tour = visit;
    untrack(() => {
      rest(true);
      if (!tour || !preview.stops.length || reducedMotion()) return;
      playing = alone = true;
      later(() => play(ROUNDS), START);
    });
    return () => {
      clearTimeout(timer);
      clearTimeout(dwell);
      playing = alone = byHover = paused = false;
    };
  });
  // Au survol de la planche, une fois les tours finis : un tour, qui s'arrête quand la souris s'en va.
  $effect(() => {
    const over = hovered;
    untrack(() => {
      clearTimeout(dwell);
      if (!over) {
        if (byHover) halt();
      } else if (visit && !playing && !reducedMotion()) {
        dwell = window.setTimeout(() => {
          byHover = true;
          play(1);
        }, DWELL);
      }
    });
  });
  // La planche change de taille : le dessin reprend sa place, sans glisser. Un onglet caché ne joue rien ; une
  // visite en pause ne joue déjà plus, et reste où elle est.
  $effect(() => {
    if (!stage) return;
    const ro = new ResizeObserver(() => show(at, true));
    ro.observe(stage);
    const hidden = () => {
      if (document.hidden && playing && !paused) halt();
    };
    document.addEventListener('visibilitychange', hidden);
    return () => {
      ro.disconnect();
      document.removeEventListener('visibilitychange', hidden);
    };
  });

  /** Le survol ne compte qu'à la souris : un doigt qui touche l'écran ne « survole » pas. */
  const hover = (on: boolean) => (e: PointerEvent) => {
    if (e.pointerType === 'mouse') hovered = on;
  };
</script>

<!-- Le survol n'est qu'un écho à l'écran (l'encadrement, un tour de la visite) : l'action est sur le bouton de la
     planche, qui s'atteint au clavier. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="board" onpointerenter={hover(true)} onpointerleave={hover(false)}>
  <!-- Les dessins sont des images sans texte saisi, venues du cœur ; la barre de verre dit ce qu'ils montrent. -->
  <div class="stage" class:back bind:this={stage} aria-hidden="true">
    {#if preview}
      <img class="layer" class:on={shown === 'diagram'} bind:this={layers.diagram} src={src(preview.diagram.svg)} alt=""
        style="width: {preview.diagram.width * MAX_ZOOM.diagram}px; height: {preview.diagram.height * MAX_ZOOM.diagram}px" />
      {#if preview.plan && visit}
        <img class="layer" class:on={shown === 'plan'} bind:this={layers.plan} src={src(preview.plan.svg)} alt=""
          style="width: {preview.plan.width * MAX_ZOOM.plan}px; height: {preview.plan.height * MAX_ZOOM.plan}px" />
      {/if}
    {/if}
  </div>
  <div class="floating glass" bind:this={bar}>
    <span class="who">
      <span class="title" id="{uid}-title">{title}</span>
      <!-- La légende d'un arrêt prend, le temps de la visite, la place du sous-titre : rien ne s'ajoute à l'écran.
           Le lecteur d'écran garde le sous-titre. -->
      <span class="sub swap" class:touring={caption !== null}>
        <span class="still" id="{uid}-sub">{sub}</span>
        <span class="cap" aria-hidden="true">{#if caption}<b>{caption.n}/{caption.total}</b><span>{t('home.visit.' + caption.key)}</span>{/if}</span>
      </span>
      {#if status}<span class="status" id="{uid}-status">{@render status()}</span>{/if}
    </span>
    <span class="acts">
      {#if extra}<span class="extra">{@render extra()}</span>{/if}
      <!-- Le bouton de la planche, nommé par son texte et décrit par ceux de la barre ; il s'étend à toute la
           planche (`::after`). -->
      <button class="go" onclick={onopen} aria-describedby="{uid}-title {uid}-sub{status ? ` ${uid}-status` : ''}">{action}</button>
    </span>
  </div>
  <!-- Le coin de la planche, après son bouton dans l'ordre du clavier. Ce qui bouge seul plus de cinq secondes
       se met en pause d'un clic (WCAG 2.2.2) : un petit bouton rond, sans texte, qui devient « reprendre ». -->
  <div class="corner">
    {#if playing && alone}
      {@const label = t(paused ? 'home.visit.resume' : 'home.visit.pause')}
      <button class="pause glass" title={label} aria-label={label} onclick={paused ? resume : pause}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={paused ? 'M9 6.5v11l8.5-5.5z' : 'M8 6.5h2.5v11H8zM13.5 6.5H16v11h-2.5z'} /></svg>
      </button>
    {/if}
    {@render tools?.()}
  </div>
</div>

<style>
  /* La planche : le schéma sur des points, une barre de verre en bas. `isolation` garde la scène (`z-index: -1`)
     au-dessus du fond de la planche et sous la barre. */
  .board { position: relative; isolation: isolate; display: flex; align-items: flex-end; height: 100%; min-height: 320px; padding: 12px; overflow: hidden;
    border: 1px solid var(--line); border-radius: var(--radius-lg);
    background-color: var(--panel); background-image: radial-gradient(var(--line-strong) 1px, transparent 1px); background-size: 16px 16px; transition: border-color .16s var(--ease); }
  .board:hover, .board:has(.go:focus-visible) { border-color: var(--text-2); }
  .stage { position: absolute; inset: 0; z-index: -1; overflow: hidden; }
  /* Un dessin : posé à la taille de son plus fort zoom, puis déplacé et réduit par `transform` seul. */
  .layer { position: absolute; left: 0; top: 0; max-width: none; transform-origin: 0 0; opacity: 0; transition: transform 1.1s var(--ease), opacity .4s var(--ease); }
  .layer.on { opacity: 1; }
  .stage.back .layer { transition: transform .4s var(--ease), opacity .3s var(--ease); }
  .floating { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px 12px; padding: 12px 14px; }
  .who { flex: 1 1 200px; display: flex; flex-direction: column; min-width: 0; }
  .title { font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  /* La description passe à la ligne plutôt que d’être coupée (texte agrandi). */
  .sub { font-size: 14px; color: var(--muted); }
  .swap { position: relative; }
  .still, .cap { transition: opacity .15s var(--ease); }
  .still { display: block; }
  .cap { position: absolute; inset: 0; display: flex; gap: 6px; opacity: 0; color: var(--text-2); }
  .cap b { flex: none; font-weight: 600; font-variant-numeric: tabular-nums; color: var(--muted); }
  .cap span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .swap.touring .still { opacity: 0; }
  .swap.touring .cap { opacity: 1; }
  .go { flex: none; min-height: 40px; font-size: 14px; transition: border-color .16s var(--ease); }
  .go::after { content: ""; position: absolute; inset: 0; }
  /* Au-dessus de la zone du bouton de la planche. */
  .acts { flex: none; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 4px 12px; max-width: 100%; }
  .extra { position: relative; z-index: 1; flex: none; }
  .extra :global(button) { min-height: 40px; font-size: 14px; }
  .board:hover .go { border-color: var(--text-2); }
  .status { display: flex; margin-top: 2px; }
  /* Au-dessus de la zone du bouton de la planche, pour rester cliquable. */
  .corner { position: absolute; z-index: 1; right: 12px; top: 12px; display: flex; align-items: center; gap: 8px; }
  /* Le bouton de pause : un petit disque de verre, discret. Sa zone cliquable garde 40 px (docs/04-ux.md). */
  .pause { position: relative; width: 28px; height: 28px; min-height: 0; padding: 0; border: 0; border-radius: 50%; display: grid; place-items: center; }
  .pause::before { content: ""; position: absolute; inset: -6px; }
  .pause svg { width: 14px; height: 14px; fill: var(--muted); }
  .pause:hover svg, .pause:focus-visible svg { fill: var(--text); }
</style>
