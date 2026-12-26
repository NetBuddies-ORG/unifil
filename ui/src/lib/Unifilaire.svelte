<script lang="ts" module>
  let nextDefPrefix = 0;

  /** Pendant l'essai de l'installation (docs/adr/0052-essai-de-l-installation.md) : ce que le cœur dit sous tension
   * (`View.trial`), mis en ensembles par `App.svelte`. Ici, seulement le dessin. */
  export interface TrialMarks {
    /** Lampes allumées, et autres éléments alimentés. */
    lit: Set<number>;
    live: Set<number>;
    /** Éléments et circuits sans tension en amont (coupés par une protection ou un appareil de tableau). */
    deadPoints: Set<number>;
    deadCircuits: Set<number>;
    /** Différentiels et circuits coupés : « 0 » sur eux, « I » sinon. */
    open: Set<number>;
    /** Chaque commande : basculée ou non quand elle n'a qu'un contact, `null` sinon (va-et-vient, double allumage). */
    contacts: Map<number, boolean | null>;
  }
</script>

<script lang="ts">
  // Dessine la scène calculée par le cœur. Aucune mise en page ici : seulement le rendu et les clics.
  // Les boutons d'ajout ne sont pas dessinés ici : à l'écran, `AddSlots.svelte` les pose par-dessus, à taille fixe.
  import { sceneSymbolName, symbolMarkup } from './symbols.svelte';
  import { t } from './i18n';
  import type { Scene, Target } from './types';

  let { scene, selected = null, interactive = true, box = null, over = null, ghost = null, moved = null, lit = null, also = null, flash = null, trial = null, symbols = null, onselect = () => {}, onhover = () => {} }: {
    scene: Scene;
    /** Les dessins d'un autre document que celui de la vue (un modèle), venus du cœur avec sa scène. */
    symbols?: Record<string, string> | null;
    selected?: Target | null;
    /** Faux pour une feuille imprimée : ni sélection ni survol. */
    interactive?: boolean;
    /** Emplacement dans une feuille du dossier ; sans lui, le schéma prend sa taille naturelle. */
    box?: { x: number; y: number; w: number; h: number } | null;
    /** Cible survolée pendant un glisser : la seule zone surlignée. */
    over?: Target | null;
    /** Pendant un glisser : l'élément tenu, dessiné en fantôme là où il tomberait. Sa place (`x`, `y`, `lines`) est
     * celle du repère visé (`ItemInsert.ghost`, `Insert.ghost`), ses symboles ceux de son type (`Scene.stands`) :
     * tout vient du cœur, rien n'est placé ici. */
    ghost?: { x: number; y: number; lines: Scene['lines']; symbols: Scene['symbols'] } | null;
    /** Élément du schéma qu'on est en train de déplacer. */
    moved?: Target | null;
    /** Éléments qui « s'éclairent » : ce que commanderait l'interrupteur qu'on s'apprête à poser, ou ce qu'emporte celui
     * qu'on déplace (identifiants de points). */
    lit?: Set<number> | null;
    /** Les autres éléments choisis avec `selected` (Ctrl ou Cmd + clic) : marqués comme lui. */
    also?: Set<number> | null;
    /** Élément qui vient d'être ajouté : un bref éclair montre où il est arrivé. `n` relance l'éclair. `short` : plus
     * court, quand la carte du glisser vient de le rejoindre et a déjà montré où il allait. */
    flash?: { target: Target; n: number; short?: boolean } | null;
    /** L'essai en cours, ou rien. */
    trial?: TrialMarks | null;
    /** `add` : Ctrl ou Cmd tenu, le clic ajoute l'élément au choix ou l'en retire. */
    onselect?: (target: Target | null, add?: boolean) => void;
    /** Branche survolée par la souris (null en la quittant). */
    onhover?: (target: Target | null) => void;
  } = $props();

  const uid = `u${++nextDefPrefix}-`;
  const same = (a: Target | null | undefined, b: Target) => !!a && a.t === b.t && a.id === b.id;
  const targetOf = (el: SVGElement): Target => ({ t: el.dataset.t as Target['t'], id: Number(el.dataset.id) });

  // Pré-filtrage léger sans construire de tables intermédiaires : un grand schéma compte ~1 100 zones `hit`,
  // un scan linéaire sans allocations est bien plus rapide qu'une indexation reconstruite à chaque commande.
  const litHits = $derived(lit && lit.size > 0 ? scene.hits.filter((h) => h.target.t === 'point' && lit.has(h.target.id)) : []);
  const picked = (h: Scene['hits'][number]) => !!also && h.target.t === 'point' && also.has(h.target.id);
  const selHits = $derived(selected || moved || also ? scene.hits.filter((h) => same(selected, h.target) || same(moved, h.target) || picked(h)) : []);
  const flashHits = $derived(flash ? scene.hits.filter((h) => same(flash.target, h.target)) : []);
  const overHits = $derived(over ? scene.hits.filter((h) => same(over, h.target)) : []);

  // L'essai : lampes allumées (halo et rayons), éléments alimentés (halo), ce qui est hors tension (voilé), et « I » ou
  // « 0 » sur les protections et les interrupteurs. Un état ne repose jamais sur la seule couleur (docs/04-ux.md).
  const trialHits = $derived.by(() => {
    if (!trial) return null;
    const lamps: Scene['hits'] = [], live: Scene['hits'] = [], dead: Scene['hits'] = [];
    const marks: { h: Scene['hits'][number]; on: boolean }[] = [];
    for (const h of scene.hits) {
      const id = h.target.id;
      if (h.target.t === 'point') {
        if (trial.lit.has(id)) lamps.push(h);
        else if (trial.live.has(id)) live.push(h);
        else if (trial.deadPoints.has(id)) dead.push(h);
        const c = trial.contacts.get(id);
        if (typeof c === 'boolean') marks.push({ h, on: c });
      } else if (h.target.t === 'circuit' || h.target.t === 'differential') {
        if (h.target.t === 'circuit' && trial.deadCircuits.has(id) && !trial.open.has(id)) dead.push(h);
        marks.push({ h, on: !trial.open.has(id) });
      }
    }
    return { lamps, live, dead, marks };
  });
  function hitLabel(h: Scene['hits'][number]): string {
    const base = t('target.' + h.target.t);
    if (!trial) return base;
    const id = h.target.id;
    if (h.target.t === 'point') {
      if (trial.lit.has(id) || trial.live.has(id)) return `${base}, ${t('trial.lit')}`;
      const c = trial.contacts.get(id);
      if (c === null) return base;
      if (c !== undefined) return `${base}, ${c ? t('trial.contactOn') : t('trial.contactOff')}`;
      return `${base}, ${t('trial.unlit')}`;
    }
    if (h.target.t === 'circuit' || h.target.t === 'differential') return `${base}, ${trial.open.has(id) ? t('trial.open') : t('trial.armed')}`;
    return base;
  }

  // Registre stable clé → identifiant `<defs>` : une même forme garde toujours le même `#uN-k` d'une commande à
  // l'autre, afin que `<use href=...>` reste inchangé pour les centaines de symboles non modifiés.
  const defIds = new Map<string, string>();
  const idForKey = (key: string) => {
    let id = defIds.get(key);
    if (!id) { id = `${uid}${defIds.size}`; defIds.set(key, id); }
    return id;
  };
  const symbolDefs = $derived.by(() => {
    const seen = new Set<string>();
    const list: { id: string; svg: string }[] = [];
    for (let i = 0; i < scene.symbols.length; i++) {
      const s = scene.symbols[i];
      const key = sceneSymbolName(s.kind, s.inline, s.per_box, s.opts);
      if (seen.has(key)) continue;
      seen.add(key);
      list.push({ id: idForKey(key), svg: symbols?.[key] ?? symbolMarkup(key) });
    }
    return list;
  });
  const symbolHref = (s: Scene['symbols'][number]) => `#${idForKey(sceneSymbolName(s.kind, s.inline, s.per_box, s.opts))}`;

  function svgClick(e: MouseEvent) {
    if (!interactive) return;
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    if (!hit) return;
    e.stopPropagation();
    onselect(targetOf(hit), e.ctrlKey || e.metaKey);
  }
  function svgKeydown(e: KeyboardEvent) {
    if (!interactive || (e.key !== 'Enter' && e.key !== ' ')) return;
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    if (!hit) return;
    e.preventDefault();
    onselect(targetOf(hit), e.ctrlKey || e.metaKey);
  }
  function svgPointerOver(e: PointerEvent) {
    if (!interactive) return;
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    if (hit) onhover(targetOf(hit));
  }
  function svgPointerOut(e: PointerEvent) {
    if (!interactive) return;
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    if (!hit) return;
    const next = (e.relatedTarget as Element | null)?.closest?.('.hit') as SVGElement | null;
    if (!next) onhover(null);
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
<svg x={box?.x} y={box?.y} width={box ? box.w : scene.width} height={box ? box.h : scene.height} viewBox="0 0 {scene.width} {scene.height}" class:screen={!box} role="img" aria-label={t('diagram.label')}
  onclick={svgClick} onkeydown={svgKeydown} onpointerover={svgPointerOver} onpointerout={svgPointerOut}>
  {#if symbolDefs.length}
    <defs>
      {#each symbolDefs as d (d.id)}<g id={d.id} class="sy-def">{@html d.svg}</g>{/each}
    </defs>
  {/if}
  {#each litHits as h}<rect class="lit" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/each}
  {#if trialHits}
    {#each trialHits.live as h}<rect class="tlive" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/each}
    {#each trialHits.lamps as h}
      <rect class="tlamp" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />
      <g class="rays" aria-hidden="true">
        <path d="M{h.x - 2} {h.y - 2} l -7 -7 M{h.x + h.w + 2} {h.y - 2} l 7 -7 M{h.x - 2} {h.y + h.h + 2} l -7 7 M{h.x + h.w + 2} {h.y + h.h + 2} l 7 7 M{h.x + h.w / 2} {h.y - 4} v -8 M{h.x + h.w / 2} {h.y + h.h + 4} v 8" />
      </g>
    {/each}
  {/if}
  {#each selHits as h}<rect class="selbox" class:moved={same(moved, h.target)} x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/each}
  {#if flash}
    {#each flashHits as h}{#key flash.n}<rect class="flash" class:short={flash.short} x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/key}{/each}
  {/if}
  {#each scene.lines as l}<line class={l.class} x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
  {#each scene.contacts as c}
    <path class="wire" d="M{c.x} {c.y} V{c.y + 6} M{c.x} {c.y + 30} L{c.x - 9} {c.y + 8}" /><circle cx={c.x - 9} cy={c.y + 8} r="2.6" />
  {/each}
  {#each scene.masks as m}<rect x={m.x} y={m.y} width={m.w} height={m.h} fill="#fff" />{/each}
  {#each scene.symbols as s}
    <!-- Les marques de pose sont dessinées pour un trait horizontal : on les tourne le long du départ vertical. -->
    <g class="sy" transform={s.vertical ? `translate(${s.x} ${s.y}) rotate(-90) translate(-20 -26)` : `translate(${s.x} ${s.y}) scale(${s.scale})`}><use href={symbolHref(s)} /></g>
  {/each}
  {#each scene.texts as x}
    <text class:bold={x.bold} class:ref={!!x.page_ref} text-anchor={x.anchor} transform={x.vertical ? `translate(${x.x} ${x.y}) rotate(-90)` : `translate(${x.x} ${x.y})`}>{x.page_ref ? t(x.page_ref.key ?? (x.page_ref.to ? 'ref.to' : x.page_ref.detail ? 'ref.fromDetail' : 'ref.from'), { page: x.page_ref.page, detail: x.page_ref.detail }) : x.key ? t(x.key) : x.text}</text>
  {/each}
  {#each scene.breaks as b}
    <path class="break" d="M{b.x} 4 V{scene.height - 4}" />
    <text class="breaklabel" x={b.x - 6} y="14" text-anchor="end">{t('ref.page', { page: b.page })}</text><text class="breaklabel" x={b.x + 6} y="14">{t('ref.page', { page: b.page + 1 })}</text>
  {/each}
  {#if trialHits}
    {#each trialHits.dead as h}<rect class="tdead" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/each}
    {#each trialHits.marks as m}
      <g class="tmark" class:open={!m.on} aria-hidden="true" transform="translate({m.h.x + m.h.w - 9} {m.h.y + 9})">
        <rect x="-8" y="-8" width="16" height="16" rx="4" /><text y="4" text-anchor="middle">{m.on ? 'I' : '0'}</text>
      </g>
    {/each}
  {/if}
  {#if interactive}
    {#each scene.hits as h}
      <rect class="hit" data-t={h.target.t} data-id={h.target.id} x={h.x} y={h.y} width={h.w} height={h.h} rx="6" role="button" tabindex="0" aria-label={hitLabel(h)} />
    {/each}
    {#each overHits as h}<rect class="overbox" x={h.x} y={h.y} width={h.w} height={h.h} rx="6" />{/each}
    {#if ghost}
      <!-- Par-dessus tout : entre deux éléments, le fantôme prend la place que le suivant lui laissera. -->
      <g class="phantom" aria-hidden="true">
        {#each ghost.lines as l}<line class="lead" x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} />{/each}
        <g class="seat" style="transform: translate({ghost.x}px, {ghost.y}px)">
          {#each ghost.symbols as s}
            <g transform="translate({s.x} {s.y}) scale({s.scale})">
              <rect class="back" width="40" height="40" rx="6" />
              <g class="sy">{@html symbolMarkup(sceneSymbolName(s.kind, s.inline, s.per_box, s.opts))}</g>
            </g>
          {/each}
        </g>
      </g>
    {/if}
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
  .bus { stroke: #1b2330; stroke-width: 3; fill: none; }
  .frame { stroke: #1b2330; stroke-width: 0.8; fill: none; }
  .ghost { stroke: var(--faint); stroke-width: 1.4; stroke-dasharray: 3 4; fill: none; }
  svg.screen .ghost { stroke: var(--ghost); }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy-def :global(.fill) { fill: #1b2330; }
  .sy-def :global(text) { fill: #1b2330; stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
  .hit { fill: transparent; cursor: pointer; outline: none; }
  .hit:hover { fill: rgba(12, 13, 16, .04); }
  .hit:focus-visible { stroke: var(--accent); stroke-width: 2; }
  /* Pendant un glisser, une seule zone surlignée, pâle : ce qu'elle couvre reste lisible (15 décembre 2026 ; avant,
     toutes les zones possibles étaient teintées et la zone visée cachait ses symboles). */
  .overbox { fill: rgba(76, 157, 255, .16); stroke: var(--volt); stroke-width: 2; pointer-events: none; animation: lit-in .12s var(--ease); }
  /* Le fantôme de l'élément glissé : son dessin à l'encre sur un fond pâle cerclé de volt, qui couvre ce qui est
     dessous. Il glisse d'une place à l'autre (docs/04-ux.md, « Mouvement », glisser-déposer). */
  .phantom { pointer-events: none; animation: lit-in .12s var(--ease); }
  .phantom .seat { transition: transform .12s var(--ease); }
  .phantom .back { fill: var(--accent-bg); fill-opacity: .92; stroke: var(--volt); stroke-width: 1.5; stroke-dasharray: 4 3; vector-effect: non-scaling-stroke; }
  .phantom .sy { opacity: .75; }
  .phantom .sy :global(.fill) { fill: #1b2330; }
  .phantom .sy :global(text) { fill: #1b2330; stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
  .phantom .lead { stroke: #7b8492; stroke-width: 1.6; stroke-dasharray: 3 4; stroke-linecap: round; fill: none; }
  .selbox { fill: rgba(76, 157, 255, .38); stroke: var(--accent); stroke-width: 1.5; pointer-events: none; }
  .selbox.moved { stroke-dasharray: 5 4; }
  /* Ce que commandera l'interrupteur : un halo bleu pâle cerclé de bleu, sans trait ajouté au schéma ni filtre coûteux.
     Un fondu court à l'apparition (docs/04-ux.md, « Mouvement » : 150 ms au plus quand le système limite les mouvements). */
  .lit { fill: var(--accent-bg); stroke: var(--volt); stroke-width: 2.5; pointer-events: none; animation: lit-in .15s var(--ease); }
  @keyframes lit-in { from { opacity: 0; } }
  /* L'essai : une lampe allumée reçoit un halo volt et des rayons (la forme dit l'état, pas seulement la couleur) ;
     un élément alimenté, un trait volt en pointillé ; ce qui est hors tension est voilé de blanc. */
  .tlamp { fill: var(--accent-bg); stroke: var(--volt); stroke-width: 2.5; pointer-events: none; animation: lit-in .15s var(--ease); }
  .rays path { stroke: var(--volt); stroke-width: 2.5; stroke-linecap: round; fill: none; pointer-events: none; }
  .tlive { fill: none; stroke: var(--volt); stroke-width: 1.5; stroke-dasharray: 4 3; pointer-events: none; }
  .tdead { fill: #fff; fill-opacity: .55; pointer-events: none; }
  .tmark { pointer-events: none; }
  .tmark rect { fill: #1b2330; }
  .tmark text { fill: #fff; font: 700 11px var(--mono, monospace); }
  .tmark.open rect { fill: #fff; stroke: #1b2330; stroke-width: 1.5; }
  .tmark.open text { fill: #1b2330; }
  @media (prefers-reduced-motion: reduce) { .tlamp { animation: none; } }
  /* L'éclair sur l'élément ajouté est volt : à l'encre, c'était un pavé gris (13 novembre 2026). */
  .flash { fill: var(--volt); opacity: 0; animation: flash 1.1s ease-out; pointer-events: none; }
  .flash.short { animation-duration: .6s; }
  @keyframes flash { 0% { opacity: .85; } 100% { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .flash { animation: none; } }
</style>
