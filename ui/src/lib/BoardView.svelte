<script lang="ts">
  // Étape Installation, vue « Tableau » : le coffret de chaque tableau, calculé par le cœur (`View.boards`,
  // `board_view.rs`, docs/adr/0035-vue-tableau.md) : les appareils, leur ordre, leurs rangées, ce qui les alimente
  // (`holder`) et la place libre viennent du cœur. Ici, seulement le dessin, dont les cotes sont dans `boardDraw.ts` :
  // le capot, et dessous les goulottes, les peignes et les fils. Ils disent qui alimente quoi, pas la phase de chaque
  // circuit, que le modèle ne connaît pas. Choisir un appareil choisit son circuit, comme sur le schéma.
  // Tous les tableaux sont sur une même surface, qu'on déplace et qu'on zoome comme le schéma ; de loin, la lettre et
  // le calibre grandissent et les noms s'effacent. Largeur des rangées, capot et tableau affiché se règlent dans la
  // barre des vues (`App.svelte`).
  import { tick, untrack } from 'svelte';
  import { t } from './i18n';
  import { clampCamera, zoomCameraAt, zoomSpeed, ZOOM_MAX, type Camera } from './camera';
  import { boxHeight, boxWidth, chain, combs, conductors, freePlace, H, holderFor, M, MX, NEW, NH, NOSE, PITCH, PX, route, rowY, slotX, terminals, TOP } from './boardDraw';
  import { locale } from './locale.svelte';
  import { share, watts } from './trialText';
  import type { BoardFace, BoardSlot, Power, Target, View } from './types';

  interface Props {
    view: View;
    selected: Target | null;
    boardName: (board: number) => string;
    onselect: (target: Target | null) => void;
    /** La place libre : ajoute un circuit sous ce différentiel (ou sur l'arrivée d'un sous-tableau) et rend son identifiant. */
    onadd: (holder: number) => Promise<number | null>;
    /** L'essai en cours (docs/adr/0052-essai-de-l-installation.md) : leviers en haut (I) ou en bas (0), appareils
     * hors tension voilés, bouton « T » qui fait déclencher. */
    trial?: Power | null;
    ontest?: (id: number) => void;
    /** Pendant l'essai : actionne l'appareil (son levier, ou Espace). Choisir ne fait que le montrer dans le panneau. */
    onflip?: (target: Target) => void;
    /** Largeur cachée à droite par le volet de réglages, qui flotte sur la vue. */
    covered?: number;
    /** La vue telle qu'on l'a laissée, tant que le projet est ouvert. */
    memory: { cam: Camera | null };
    /** Le zoom affiché par la barre du bas (1 = 100 %). */
    zoom?: number;
    /** Le capot est retiré : on voit les fils. */
    open?: boolean;
    /** Le tableau dont la barre parle : celui de l'appareil choisi, sinon le dernier choisi, sinon le principal. */
    picked?: number | null;
  }
  let { view, selected, boardName, onselect, onadd, trial = null, ontest = () => {}, onflip = () => {}, covered = 0, memory, zoom = $bindable(1), open = false, picked = $bindable(null) }: Props = $props();

  /** Le levier d'un appareil pendant l'essai : en bas quand il est coupé. Hors essai, toujours en haut. */
  const isOpen = (s: BoardSlot) => !!trial && (s.target.t === 'differential' || s.target.t === 'circuit') && trial.open.includes(s.target.id);
  /** Un appareil de dérivation fermé, ou rien hors essai. */
  const deviceOn = (s: BoardSlot) => (trial && s.kind === 'device' ? trial.devices.find((d) => d.branch === s.target.id)?.on ?? false : null);
  /** Le circuit d'un appareil de dérivation. */
  const circuitOfBranch = (branch: number) => doc.circuits.find((c) => c.branches.some((b) => b.id === branch))?.id;
  /** Les protections sans tension derrière elles : les différentiels et les circuits. */
  const cut = $derived(new Set(trial?.cut.map((c) => c.id)));
  const isCut = (s: BoardSlot) => cut.has(s.target.t === 'branch' ? circuitOfBranch(s.target.id) ?? -1 : s.target.id);
  /** Coupé plus haut : son propre levier est en haut, mais rien n'arrive. */
  const isDead = (s: BoardSlot) => isCut(s) && !isOpen(s);
  const isTripped = (s: BoardSlot) => !!trial && (trial.tested.includes(s.target.id) || trial.overloaded.includes(s.target.id));
  /** Le courant à travers une protection, et si elle dépasse son calibre. */
  const flows = $derived(new Map(trial?.flows.map((f) => [f.id, f])));
  const strain = (s: BoardSlot) => (s.kind === 'device' ? 'fine' : flows.get(s.target.id)?.strain ?? 'fine');
  const drawing = $derived(trial?.loads.reduce((a, l) => a + l.draws, 0) ?? 0);
  const stateText = (s: BoardSlot) => {
    if (!trial) return '';
    const d = deviceOn(s);
    const own = d !== null ? t(d ? 'trial.deviceOn' : 'trial.deviceOff')
      : s.target.t === 'differential' || s.target.t === 'circuit' ? t(trial.overloaded.includes(s.target.id) ? 'trial.byOverload' : isTripped(s) ? 'trial.tripped' : isOpen(s) ? 'trial.open' : 'trial.armed') : '';
    if (isDead(s)) return `${own}, ${t('trial.dead').toLocaleLowerCase()}`;
    return strain(s) === 'fine' ? own : `${own}, ${t('trial.overShort').toLocaleLowerCase()}`;
  };

  const doc = $derived(view.document);
  /** Le circuit choisi, ou celui de l'élément ou de la dérivation choisis ailleurs (sélection croisée). */
  const current = $derived.by(() => {
    const s = selected;
    if (!s) return null;
    if (s.t === 'circuit') return s.id;
    if (s.t === 'branch' || s.t === 'device') return doc.circuits.find((c) => c.branches.some((b) => b.id === s.id))?.id ?? null;
    if (s.t === 'point') return doc.circuits.find((c) => c.branches.some((b) => b.items.some((p) => p.id === s.id)))?.id ?? null;
    return null;
  });
  function chosen(s: BoardSlot): boolean {
    if (!selected) return false;
    if (s.target.t === selected.t && s.target.id === selected.id) return true;
    // L'essai et le schéma nomment l'appareil lui-même (`device`), le tableau sa dérivation.
    if (selected.t === 'device') return s.kind === 'device' && s.target.id === selected.id;
    // Un disjoncteur s'allume avec son circuit, même quand on a choisi un de ses éléments.
    return s.target.t === 'circuit' && s.target.id === current && selected.t !== 'branch';
  }

  const neutral = $derived(doc.network === 'mono230' || doc.network === 'tri400_n');
  const isBreaker = (s: BoardSlot) => s.kind === 'breaker' || s.kind === 'rcbo' || s.kind === 'feed';
  const key = (s: BoardSlot) => s.target.t + s.target.id + s.kind;
  const GRADIENTS = [
    { id: 'body', stops: ['#ebebe7', '#dfdfda', '#d2d2cc'] }, { id: 'nose', stops: ['#fdfdfb', '#f3f3ef', '#e9e9e4'] },
    { id: 'lever', stops: ['#5a5f66', '#34383d', '#25282c'] }, { id: 'rail', stops: ['#c6cacc', '#eef0f1', '#b4b9bc'] },
    { id: 'metal', stops: ['#eceeef', '#a9adb0'] }, { id: 'copper', stops: ['#e6bd6a', '#c18f3a'] },
    { id: 'blank', stops: ['#f7f7f4', '#ecece8'] }, { id: 'plate', stops: ['#ffffff', '#f4f4f1'] }, { id: 'frame', stops: ['#eeeeea', '#dcdcd7'] },
  ];
  /** Le capot : la plaque, percée devant chaque rangée. */
  function plate(f: BoardFace): string {
    const w = boxWidth(f), h = boxHeight(f), l = f.row_modules * M + 8;
    return `M12 12h${w - 24}v${h - 24}h${24 - w}z` + Array.from({ length: f.rows }, (_, r) => `M${PX - 4} ${rowY(r) + NOSE - 4}h${l}v${NH + 8}h${-l}z`).join('');
  }
  /** Garde l'intérieur dessiné le temps que le capot revienne dessus. */
  const hold = (_: Element) => ({ duration: matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 400 });

  /** Ce qu'on écrit sous l'appareil : le nom tel qu'écrit, sinon le tableau qu'un départ alimente. */
  const title = (s: BoardSlot) => s.name || (s.kind === 'feed' && s.feeds !== null ? boardName(s.feeds) : '');
  const pen = document.createElement('canvas').getContext('2d');
  let fontsReady = $state(false);
  document.fonts.ready.then(() => (fontsReady = true));
  /** Coupe un nom en lignes d'au plus `room` pixels, aux espaces ou après un trait d'union quand c'est possible, « … » s'il en reste. */
  function wrap(text: string, room: number, lines: number): string[] {
    void fontsReady;
    if (pen) pen.font = '550 9.5px "Inter Variable", system-ui, sans-serif';
    const fits = (s: string) => (pen ? pen.measureText(s).width : s.length * 5.5) <= room;
    const out: string[] = [];
    let rest = text.trim();
    while (rest && out.length < lines) {
      if (fits(rest)) { out.push(rest); return out; }
      let max = 1;
      while (max < rest.length && fits(rest.slice(0, max + 1).trimEnd())) max++;
      const at = Math.max(rest.lastIndexOf(' ', max), rest.lastIndexOf('-', max - 1) + 1);
      const cut = at >= 3 ? at : max;
      out.push(rest.slice(0, cut).trimEnd());
      rest = rest.slice(cut).trimStart();
    }
    if (rest && out.length) {
      let last = out[out.length - 1];
      while (last && !fits(last + '…')) last = last.slice(0, -1);
      out[out.length - 1] = last.trimEnd() + '…';
    }
    return out;
  }

  function what(s: BoardSlot): string {
    switch (s.kind) {
      case 'differential': return t('boardview.differential', { n: s.number });
      case 'breaker': return t('boardview.breaker');
      case 'rcbo': return t('boardview.rcbo');
      case 'feed': return t('boardview.feed', { name: s.feeds === null ? '' : boardName(s.feeds) });
      case 'surge': return t('target.surge');
      case 'device': return t('kind.device_' + s.device);
    }
  }
  function label(s: BoardSlot): string {
    return t('boardview.slot', { what: what(s), letter: s.letter || '—', lines: s.lines.join(' ') || '—', modules: s.modules })
      + (s.name ? ' · ' + s.name : '') + (s.cable ? ' · ' + s.cable : '');
  }
  function press(e: KeyboardEvent, s: BoardSlot) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    e.preventDefault();
    if (trial && e.key === ' ' && s.kind !== 'surge') { if (!e.repeat) onflip(s.target); } else onselect(s.target);
  }
  /** Pendant l'essai, un clic sur le levier l'actionne ; ailleurs sur l'appareil, il le montre. Un appareil de dérivation
   * n'a qu'une manœuvre : tout son devant l'actionne. */
  function hit(e: MouseEvent, s: BoardSlot) {
    if (trial && (s.kind === 'device' || (e.target as Element).closest('.lever'))) onflip(s.target);
    else onselect(s.target);
  }

  /** Le circuit qui vient d'être ajouté : son disjoncteur s'enclenche sur le rail, et un lecteur d'écran l'entend. */
  let added = $state<number | null>(null), adding = false;
  const addedLetter = $derived(added === null ? '' : view.boards.flatMap((f) => f.slots).find((s) => isBreaker(s) && s.target.id === added)?.letter ?? '');
  async function add(holder: number, el: Element) {
    if (adding) return;
    adding = true;
    try {
      const id = await onadd(holder);
      if (id === null) return;
      added = id;
      // Au clavier, le focus reste sur la place libre : c'est elle qu'on garde à l'écran, pour enchaîner.
      await tick();
      await tick();
      if (el.matches(':focus-visible')) reveal(el);
    } finally { adding = false; }
  }
  const numberOf = (f: BoardFace, holder: number) => f.slots.find((s) => s.kind === 'differential' && s.target.id === holder)?.number ?? 0;

  let root = $state<HTMLElement | null>(null), sheet = $state<HTMLElement | null>(null);
  let cam = $state<Camera | null>(untrack(() => memory.cam));
  /** Ce que la vue garde cadré tant qu'on n'y touche pas : tout, un tableau, ou rien. */
  let framed: 'all' | number | null = null;
  let anim = 0;
  /** Sous `READABLE`, on ne lit plus la lettre ni le calibre d'un disjoncteur. */
  const PAD = 24, FIT_MAX = 1.25, READABLE = 0.55;
  /** De loin : la lettre et le calibre en grand, sans les noms. */
  const far = $derived(!!cam && cam.k < 0.75);
  $effect(() => { if (cam) { zoom = cam.k; memory.cam = $state.snapshot(cam); } });

  const room = () => ({ width: Math.max(0, (root?.clientWidth ?? 0) - covered), height: root?.clientHeight ?? 0 });
  /** Pixels de l'écran par pixel de la vue : l'interface agrandie (taille du texte) compte double dans les gestes. */
  const px = () => (root && root.offsetWidth ? root.getBoundingClientRect().width / root.offsetWidth : 1);
  const content = () => ({ width: sheet?.offsetWidth ?? 1, height: sheet?.offsetHeight ?? 1 });
  const scaleFor = (w: number, h: number, most: number) => Math.min(most, (room().width - 2 * PAD) / Math.max(1, w), (room().height - 2 * PAD) / Math.max(1, h));
  const least = () => Math.max(0.02, Math.min(0.5, scaleFor(content().width, content().height, 1) * 0.8));
  const bounded = (c: Camera) => clampCamera(c, content(), room());
  function moveTo(next: Camera, animate = true) {
    cancelAnimationFrame(anim);
    if (!cam || !animate || matchMedia('(prefers-reduced-motion: reduce)').matches) { cam = next; return; }
    const from = $state.snapshot(cam), t0 = performance.now();
    const step = (now: number) => {
      const p = Math.min(1, Math.max(0, (now - t0) / 240)), e = 1 - (1 - p) ** 3;
      cam = { x: from.x + (next.x - from.x) * e, y: from.y + (next.y - from.y) * e, k: from.k + (next.k - from.k) * e };
      if (p < 1) anim = requestAnimationFrame(step);
    };
    anim = requestAnimationFrame(step);
  }
  /** Cadre tout, ou un seul tableau. */
  function frame(what: 'all' | number, animate = true, floor = 0.02) {
    const el = what === 'all' ? sheet : sheet?.querySelector<HTMLElement>(`[data-board="${what}"]`);
    if (!el || !root || !root.clientWidth) return;
    const at = what === 'all' ? { x: 0, y: 0 } : { x: el.offsetLeft, y: el.offsetTop };
    const whole = scaleFor(el.offsetWidth, el.offsetHeight, FIT_MAX), k = Math.max(floor, whole), r = room();
    framed = k > whole ? null : what;
    moveTo({ k, x: Math.max(PAD, (r.width - el.offsetWidth * k) / 2) - at.x * k, y: Math.max(PAD, (r.height - el.offsetHeight * k) / 2) - at.y * k }, animate);
  }
  export const fit = () => frame('all');
  /** Montre un tableau en entier, et le garde cadré tant qu'on ne touche pas à la vue. */
  export const show = (board: number) => frame(view.boards.length > 1 ? board : 'all');
  /** Un cran de zoom, autour du centre ; `null` revient à 100 %. */
  export function zoomBy(direction: 1 | -1 | null) {
    if (!cam) return;
    const factor = direction === null ? 1 / cam.k : 1.25 ** (direction * zoomSpeed(cam.k, least())), r = room();
    framed = null;
    moveTo(bounded(zoomCameraAt(cam, factor, r.width / 2, r.height / 2, least(), ZOOM_MAX)));
  }
  /** Amène un appareil et son étiquette, qui le dépasse un peu, dans la partie visible, sans changer le zoom. */
  function reveal(el: Element | null | undefined) {
    if (!el || !root || !cam) return;
    const a = el.getBoundingClientRect(), o = root.getBoundingClientRect(), r = room(), m = 16, z = px();
    const near = (from: number, to: number, size: number) => (from < m || to - from > size - 2 * m ? m - from : to > size - m ? size - m - to : 0);
    const dx = near((a.left - o.left) / z, (a.right - o.left) / z, r.width), dy = near((a.top - o.top) / z, (a.bottom - o.top) / z + 16 * cam.k, r.height);
    if (Math.abs(dx) < 1 && Math.abs(dy) < 1) return;
    framed = null;
    moveTo({ ...cam, x: cam.x + dx, y: cam.y + dy });
  }

  // Seul un nouveau choix change de tableau : le dessin refait (largeur, annulation) laisse la barre où elle est.
  $effect(() => {
    void current;
    const s = selected;
    untrack(() => {
      const f = s && view.boards.find((f) => f.slots.some((o) => chosen(o)));
      if (f) picked = f.board;
    });
  });

  // Première ouverture : le tableau principal en entier s'il reste lisible, sinon ses premières rangées, avec le
  // compteur. « Tout voir » montre le reste. Ensuite, la vue laissée.
  $effect(() => { if (root && sheet && view.boards.length) untrack(() => { if (!cam) frame(view.boards.length > 1 ? view.boards[0].board : 'all', false, READABLE); }); });
  // Le dessin ou la fenêtre changent de taille : on recadre ce qui l'était, sinon on garde la vue dans ses limites.
  $effect(() => {
    if (!root || !sheet) return;
    let first = true;
    const ro = new ResizeObserver(() => {
      if (first) { first = false; return; }
      if (framed !== null) frame(framed, false, 0.15); else if (cam) cam = bounded(cam);
    });
    ro.observe(root);
    ro.observe(sheet);
    return () => { ro.disconnect(); cancelAnimationFrame(anim); };
  });
  // L'appareil choisi, ici ou ailleurs, reste visible, aussi quand le volet s'ouvre.
  $effect(() => { const s = selected; void current; void covered; if (s && root) tick().then(() => reveal(root?.querySelector('[data-on="true"]'))); });

  // Molette : déplace ; Ctrl + molette ou pincement : zoome sous le pointeur. Écouteur non passif, comme sur le schéma.
  $effect(() => {
    const el = root;
    if (!el) return;
    const onwheel = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      cancelAnimationFrame(anim);
      framed = null;
      const o = el.getBoundingClientRect(), z = px();
      cam = bounded(e.ctrlKey || e.metaKey
        ? zoomCameraAt(cam, Math.exp(-e.deltaY * 0.002 * zoomSpeed(cam.k, least())), (e.clientX - o.left) / z, (e.clientY - o.top) / z, least(), ZOOM_MAX)
        : { ...cam, x: cam.x - (e.shiftKey ? e.deltaY : e.deltaX) / z, y: cam.y - (e.shiftKey ? 0 : e.deltaY) / z });
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });
  // Glisser déplace la vue, même en partant d'un appareil ; sans bouger, c'est un clic.
  let pan: { id: number; x: number; y: number; cam: Camera } | null = null;
  let panning = $state(false), swallow = false;
  function down(e: PointerEvent) {
    swallow = false;
    if (cam && (e.button === 0 || e.button === 1)) { cancelAnimationFrame(anim); pan = { id: e.pointerId, x: e.clientX, y: e.clientY, cam: $state.snapshot(cam) }; }
  }
  function drag(e: PointerEvent) {
    if (!pan || e.pointerId !== pan.id) return;
    const dx = e.clientX - pan.x, dy = e.clientY - pan.y;
    if (!panning && Math.hypot(dx, dy) < 5) return;
    if (!panning) { panning = true; framed = null; root?.setPointerCapture(e.pointerId); }
    cam = bounded({ ...pan.cam, x: pan.cam.x + dx / px(), y: pan.cam.y + dy / px() });
  }
  function up() { swallow = panning; pan = null; panning = false; }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="boards" class:panning class:far class:open class:trial={!!trial} bind:this={root} onpointerdown={down} onpointermove={drag} onpointerup={up} onpointercancel={up}
  onclickcapture={(e) => { if (swallow) { swallow = false; e.stopPropagation(); e.preventDefault(); } }}
  onfocusin={(e) => { const el = e.target as Element; if (el.matches(':focus-visible')) reveal(el); }}
  onclick={(e) => { if (!(e.target as Element).closest('[data-slot], [data-add]')) onselect(null); }}>
  <!-- Les dégradés et la vis, partagés par tous les tableaux. -->
  <svg class="defs" width="0" height="0" aria-hidden="true">
    <defs>
      {#each GRADIENTS as g (g.id)}
        <linearGradient id="bv-{g.id}" x1="0" y1="0" x2="0" y2="1">{#each g.stops as c, i (i)}<stop offset={i / (g.stops.length - 1)} stop-color={c} />{/each}</linearGradient>
      {/each}
      <pattern id="bv-fh" width="12" height="60" patternUnits="userSpaceOnUse"><rect x="4" width="4" height="60" fill="#aab0b4" /></pattern>
      <pattern id="bv-fv" width="60" height="12" patternUnits="userSpaceOnUse"><rect y="4" width="60" height="4" fill="#aab0b4" /></pattern>
      <g id="bv-screw"><circle r="8.5" fill="#8d8f8c" /><circle r="7.2" fill="#3c3e40" /><circle r="5.6" fill="url(#bv-metal)" /><path d="M-4 0H4M0-4V4" stroke="#55585a" stroke-width="1.5" /></g>
    </defs>
  </svg>
  <div class="sheet" bind:this={sheet} style={cam ? `transform: translate(${cam.x}px, ${cam.y}px) scale(${cam.k})` : 'visibility: hidden'}>
  {#each view.boards as f, i (f.board)}
    {@const main = i === 0}
    {@const left = main ? MX : 6}
    {@const w = boxWidth(f)}
    {@const h = boxHeight(f)}
    {@const vw = left + w + 16}
    {@const vh = (main ? Math.max(h, 320) : h) + 24}
    {@const through = chain(f, selected, current)}
    {@const place = trial ? null : freePlace(f)}
    <section class="board" data-board={f.board} aria-label={boardName(f.board)}>
      {#if view.boards.length > 1}
        <header style="padding-left: {left}px">
          <h2>{boardName(f.board)}</h2>
          {#if f.fed_by}<span class="fed">{t('boardview.fedBy', { letter: f.fed_by })}</span>{/if}
        </header>
      {/if}
      <svg width={vw} height={vh} viewBox="0 0 {vw} {vh}" role="group" aria-label={boardName(f.board)}>
        {#if main}
          <!-- Le compteur, hors du coffret : la partie du gestionnaire de réseau. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <g class="meter" class:on={selected?.t === 'meter'} data-slot role="button" tabindex="0" aria-label={t('target.meter')} transform="translate(6 40)"
            onclick={() => onselect({ t: 'meter', id: 0 })} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect({ t: 'meter', id: 0 }); } }}>
            <rect width="132" height="190" rx="10" fill="url(#bv-frame)" class="edge" />
            <rect x="8" y="8" width="116" height="118" rx="6" fill="#fbfbf9" stroke="#cfd0cb" />
            <rect x="18" y="22" width="96" height="42" rx="4" fill="#c9d3c4" stroke="#8f9a8a" />
            <text x="106" y="50" class="lcd" data-watts={trial ? drawing : undefined}>{trial ? watts(drawing, locale.code) : 'kWh'}</text>
            <text x="66" y="86" class="mid mname">{t('target.meter')}</text>
            <text x="66" y="104" class="mid mnet">{t('network.short.' + doc.network)}{doc.supply.meter_a ? ` · ${doc.supply.meter_a} A` : ''}</text>
            <rect x="20" y="136" width="92" height="42" rx="4" fill="#e9e9e4" stroke="#c0c1bc" />
            {#each [0, 1, 2, 3] as k (k)}<use href="#bv-screw" x={33 + k * 22} y="157" />{/each}
            <rect class="ring" x="-3" y="-3" width="138" height="196" rx="12" />
          </g>
          <path d="M72 230V262Q72 280 90 280H{MX - 24}Q{MX - 6} 280 {MX - 6} 262V52Q{MX - 6} 34 {MX + 12} 34H{MX + 30}" class="incoming" />
          <text x="84" y="304" class="mid supply">{f.supply}</text>
        {/if}
        <g transform="translate({left} 6)">
          {#each [10, 6, 3] as o (o)}<rect x={-o / 2} y={o} width={w + o} height={h} rx="14" fill="#14162a" opacity=".05" />{/each}
          <rect width={w} height={h} rx="12" fill="url(#bv-frame)" class="edge" />
          <rect x="9" y="9" width={w - 18} height={h - 18} rx="6" fill="#c9ccce" />
          {#if open}
            <!-- L'intérieur : rails, goulottes, peignes et fils. Il reste le temps que le capot se repose. -->
            <g out:hold>
              {#each Array.from({ length: f.rows }, (_, r) => rowY(r)) as ry (ry)}
                <rect x={PX - 6} y={ry + H / 2 - 20} width={f.row_modules * M + 12} height="40" fill="url(#bv-rail)" />
                <path d="M{PX - 6} {ry + H / 2 - 13}h{f.row_modules * M + 12}M{PX - 6} {ry + H / 2 + 13}h{f.row_modules * M + 12}" class="railedge" />
              {/each}
              {#each [14, w - 44] as dx (dx)}{@render duct(dx, TOP - 42, 30, f.rows * PITCH + 18, true)}{/each}
              {@render duct(44, TOP - 46, w - 88, 18, false)}
              {#each Array.from({ length: f.rows }, (_, r) => rowY(r)) as ry (ry)}{@render duct(44, ry + H + 14, w - 88, 40, false)}{/each}
              {#each f.slots as s (key(s))}
                {@const sy = rowY(s.row)}
                {#each conductors(s.poles, neutral) as c, k (k)}
                  {@const tx = slotX(s) + terminals(s)[k]}
                  <!-- Un disjoncteur est alimenté par son peigne ; le reste, par des fils venus de la goulotte. -->
                  {#if !isBreaker(s)}<path d="M{tx} {sy - 36}V{sy + 12}" class="wire {c}" />{/if}
                  <path d="M{tx} {sy + H - 12}V{sy + H + 20}" class="wire {s.kind === 'surge' ? 'pe' : c}" />
                {/each}
              {/each}
              {#each combs(f) as c (c.y + ':' + c.x1)}
                {#each c.teeth as x (x)}<rect x={x - 3} y={c.y - 8} width="6" height="20" fill="url(#bv-copper)" />{/each}
                <rect x={c.x1 + 4} y={c.y - 19} width={c.x2 - c.x1 - 8} height="13" rx="2" fill="#5e6468" />
                <rect x={c.x1 + 4} y={c.y - 19} width={c.x2 - c.x1 - 8} height="4" rx="2" fill="#7d8488" />
                {#each conductors(c.poles, neutral) as p, k (k)}<path d="M{c.x1 + 12 + k * 8} {c.y - 36}V{c.y - 18}" class="wire {p}" />{/each}
              {/each}
              {@render earthbar(f, main)}
            </g>
          {/if}
          {#if open && through.length}
            {@const d = route(f, through)}
            <g class="route" class:no={through.some((s) => isCut(s))} data-route><path {d} class="under" />{#key d}<path {d} class="way" />{/key}</g>
          {/if}
          {#each f.slots as s (key(s))}
            {@const sw = s.modules * M}
            {@const on = chosen(s)}
            <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
            <g class="slot {s.kind}" class:on class:off={isOpen(s)} class:dead={isDead(s)} class:snap={added !== null && isBreaker(s) && s.target.id === added} data-slot data-on={on} role="button" tabindex="0" aria-pressed={on} aria-label={trial ? `${label(s)}, ${stateText(s)}` : label(s)}
              transform="translate({slotX(s)} {rowY(s.row)})" onclick={(e) => hit(e, s)} onkeydown={(e) => press(e, s)}>
              <title>{trial ? `${label(s)}, ${stateText(s)}` : label(s)}</title>
              <rect x=".7" width={sw - 1.4} height={H} rx="3" fill="url(#bv-body)" class="shell" />
              {#if open}{#each terminals(s) as tx (tx)}<use href="#bv-screw" x={tx} y="20" /><use href="#bv-screw" x={tx} y={H - 20} />{/each}{/if}
              <path d="M1 {NOSE - 3}H{sw - 1}M1 {NOSE + NH + 3}H{sw - 1}" class="step" />
              <rect x="1.4" y={NOSE} width={sw - 2.8} height={NH} rx="2.5" fill="url(#bv-nose)" class="nose" />
              {#if s.kind === 'differential'}{@render differential(s, sw)}
              {:else if s.kind === 'device'}{@render device(s, sw)}
              {:else if s.kind === 'surge'}
                <text x={sw / 2} y={NOSE + 20} class="mid type">{t('boardview.short.surge')}</text>
                {#each terminals(s) as tx (tx)}<rect x={tx - 7} y={NOSE + 34} width="14" height="26" rx="2" fill="#2f9e44" stroke="#1d6f42" />{/each}
              {:else}
                <text x={sw / 2} y={NOSE + 18} class="mid amp">{s.lines[0]}</text>
                {@render lever(sw / 2 - 21, NOSE + 26, 42, isOpen(s))}
                <text x={sw / 2} y={NOSE + 80} class="mid tiny">{s.poles}P{s.sensitivity_ma ? ` · ${s.sensitivity_ma} mA` : ''}</text>
              {/if}
              <rect class="ring" x="1.5" y={NOSE - 2} width={sw - 3} height={NH + 4} rx="4" />
            </g>
          {/each}
          <!-- Le capot : une plaque percée devant chaque rangée, et des obturateurs dans les places libres. -->
          <g class="cover" aria-hidden="true">
            {#each f.spare as s (s.row + ':' + s.start)}
              {@const sx = slotX(s)}
              <rect x={sx + 1} y={rowY(s.row) + NOSE - 1} width={s.modules * M - 2} height={NH + 2} rx="2" fill="url(#bv-blank)" class="blank" />
              {#each Array.from({ length: s.modules - 1 }, (_, k) => sx + (k + 1) * M) as lx (lx)}<path d="M{lx} {rowY(s.row) + NOSE + 2}v{NH - 4}" class="blankline" />{/each}
            {/each}
            <path d={plate(f)} fill-rule="evenodd" fill="url(#bv-plate)" class="edge" />
            {#each Array.from({ length: f.rows }, (_, r) => rowY(r) + NOSE) as cy (cy)}
              <path d="M{PX - 4} {cy + NH + 4}V{cy - 4}h{f.row_modules * M + 8}" fill="none" stroke="#8f908b" stroke-width="1.6" opacity=".7" />
            {/each}
            {#each [[32, 32], [w - 32, 32], [32, h - 32], [w - 32, h - 32]] as [cx, cy] (cx + ':' + cy)}<circle {cx} {cy} r="9" fill="#e3e3df" stroke="#c0c1bc" /><path d="M{cx - 5} {cy}h10" stroke="#8f908b" stroke-width="2.4" />{/each}
          </g>
          <!-- Les étiquettes : sur le capot, ou au bas des appareils quand il est retiré. -->
          <g aria-hidden="true">
            {#each f.slots as s (key(s))}
              {#if s.kind === 'differential' || isBreaker(s)}
                {@const sw = s.modules * M}
                {@const head = s.kind === 'differential'}
                <g class="tag" class:head class:narrow={head && s.modules < 4} class:on={chosen(s)} class:dead={isCut(s)} class:trip={isTripped(s)} class:hot={strain(s) !== 'fine'} data-slot transform="translate({slotX(s)} {rowY(s.row) + NOSE + NH + 6})" onclick={() => onselect(s.target)}>
                  <title>{label(s)}</title>
                  <g class="slide">
                    <rect class="card" x="2" width={sw - 4} height="48" rx="3" />
                    <text class="mid letter" x={sw / 2} y="19">{head ? t('boardview.differentialShort', { n: s.number }) : s.letter}{strain(s) === 'fine' ? '' : ' !'}</text>
                    {#each wrap(isTripped(s) ? t('trial.trippedShort') : isOpen(s) ? t('trial.cutShort') : strain(s) !== 'fine' ? t('trial.overShort') : title(s), sw - 12, 2) as line, k (k)}<text class="mid name" x={sw / 2} y={31 + k * 11}>{line}</text>{/each}
                    {#if trial && !isCut(s)}
                      {@const f = flows.get(s.target.id)}
                      <g class="gauge {strain(s)}"><rect x="4" y="51" width={sw - 8} height="7" rx="3.5" class="track" />{#if f}<rect x="4" y="51" width={(sw - 8) * share(f)} height="7" rx="3.5" class="fill" />{/if}</g>
                    {/if}
                  </g>
                </g>
              {/if}
            {/each}
          </g>
          {#if place}
            {@const under = holderFor(f, selected, current)}
            {@const n = numberOf(f, under)}
            {@const name = n ? t('boardview.addUnder', { n }) : t('boardview.addFeed')}
            <g class="free" data-add role="button" tabindex="0" aria-label={name} transform="translate({slotX(place)} {rowY(place.row)})"
              onclick={(e) => add(under, e.currentTarget)} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); if (!e.repeat) add(under, e.currentTarget); } }}>
              <title>{name}</title>
              <rect x="3" y={NOSE} width={NEW * M - 6} height={NH} rx="4" class="hole" />
              <path d="M{(NEW * M) / 2} {NOSE + NH / 2 - 12}v24M{(NEW * M) / 2 - 12} {NOSE + NH / 2}h24" class="plus" />
              <g transform="translate(0 {NOSE + NH + 6})">
                <g class="slide">
                  <rect class="card" x="2" width={NEW * M - 4} height="48" rx="3" />
                  <text class="mid word" x={(NEW * M) / 2} y="17">{t('boardview.add')}</text>
                  {#if n}<text class="mid name" x={(NEW * M) / 2} y="33">{t('boardview.addUnderShort', { n })}</text>{/if}
                </g>
              </g>
              <rect class="ring" x="1.5" y={NOSE - 2} width={NEW * M - 3} height={NH + 4} rx="4" />
            </g>
          {/if}
        </g>
      </svg>
    </section>
  {/each}
  </div>
  <p class="said" role="status">{addedLetter && t('boardview.added', { letter: addedLetter })}</p>
</div>

{#snippet duct(x: number, y: number, w: number, h: number, up: boolean)}
  <rect {x} {y} width={w} height={h} rx="2" fill="#d3d6d8" />
  <rect {x} {y} width={w} height={h} fill="url(#bv-{up ? 'fv' : 'fh'})" />
  <rect x={x + (up ? 7 : 0)} y={y + (up ? 0 : 7)} width={w - (up ? 14 : 0)} height={h - (up ? 0 : 14)} fill="#e4e6e7" />
{/snippet}

{#snippet lever(x: number, y: number, w: number, off: boolean)}
  <g class="lever">
    <rect {x} {y} width={w} height="42" rx="3.5" fill="#1d1f22" class="well" />
    <g class="arm">
      <rect x={x + 2} y={y + 2} width={w - 4} height="21" rx="3" fill="url(#bv-lever)" />
      <path d="M{x + 6} {y + 18.5}H{x + w - 6}M{x + 6} {y + 15.5}H{x + w - 6}" class="grip" />
      <text x={x + w / 2} y={y + 12.5} class="mid onoff">{off ? '0' : 'I'}</text>
    </g>
  </g>
{/snippet}

{#snippet testbutton(s: BoardSlot, x: number, y: number)}
  <!-- Au clavier, le panneau d'essai offre le même bouton. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <g class="testbtn" onclick={(e) => { if (!trial) return; e.stopPropagation(); ontest(s.target.id); }}>
    <rect {x} {y} width="18" height="18" rx="4" class="test" /><text x={x + 9} y={y + 13} class="mid testmark">T</text>
  </g>
{/snippet}

{#snippet differential(s: BoardSlot, w: number)}
  {#if s.modules >= 4}
    <text x="32" y={NOSE + 17} class="mid dname">{t('boardview.differentialShort', { n: s.number })}</text>
    {@render lever(12, NOSE + 24, 40, isOpen(s))}
    <text x="88" y={NOSE + 20} class="mid type">{s.rating_a} A</text>
    <text x="88" y={NOSE + 38} class="mid type">{s.sensitivity_ma} mA</text>
    <text x="88" y={NOSE + 53} class="mid tiny">{s.lines[1]}</text>
    <text x="88" y={NOSE + 77} class="mid tiny">{s.poles}P</text>
    {@render testbutton(s, 112, NOSE + 60)}
  {:else}
    <text x={w / 2} y={NOSE + 15} class="mid type">{s.sensitivity_ma} mA</text>
    {@render lever(6, NOSE + 22, 34, isOpen(s))}
    {@render testbutton(s, 45, NOSE + 34)}
    <text x={w / 2} y={NOSE + 80} class="mid tiny">{s.rating_a} A · {s.lines[1]}</text>
  {/if}
{/snippet}

{#snippet device(s: BoardSlot, w: number)}
  {@const on = deviceOn(s)}
  <g transform="translate({w / 2} {NOSE + 17})">
    {#if on !== null}<text y="5" class="mid state">{on ? 'I' : '0'}</text>
    {:else if s.device === 'time_switch'}<circle r="11" class="dial" /><path d="M0 -10v3M10 0h-3M0 10v-3M-10 0h3M0 0V-6M0 0l4 3" class="hand" />
    {:else if s.device === 'timer'}<circle r="10" fill="url(#bv-lever)" /><path d="M0 0l5 -6" stroke="#fff" stroke-width="2" />
    {:else if s.device === 'twilight_switch'}<circle r="5" class="dial" /><path d="M0 -10v3M10 0h-3M0 10v-3M-10 0h3M7 -7l-2 2M7 7l-2 -2M-7 7l2 -2M-7 -7l2 2" class="hand" />
    {:else}<rect x="-9" y="-11" width="18" height="22" rx="3" fill="#1d1f22" /><rect x="-7" y="-9" width="14" height="10" rx="2" fill="url(#bv-lever)" />{/if}
  </g>
  <text transform="translate({w / 2 + 3} {NOSE + 58}) rotate(-90)" class="mid dev">{t('boardview.short.' + s.device)}</text>
{/snippet}

{#snippet earthbar(f: BoardFace, main: boolean)}
  {@const y = TOP + f.rows * PITCH - 4}
  {@const n = Math.min(f.earth_terminals, Math.floor((f.row_modules * M - 150) / 15))}
  {@const ohm = main ? doc.supply.earth_ohm_x10 : null}
  {@const text = t('boardview.earth', { n: f.earth_terminals }) + (ohm !== null ? ` · R = ${String(ohm / 10).replace('.', ',')} Ω` : '')}
  {#snippet bar()}
    {#each Array.from({ length: n }, (_, k) => PX + 15 + k * 15) as x (x)}<path d="M{x} {y - 28}V{y + 6}" class="wire pe" /><path d="M{x} {y - 28}V{y + 6}" class="wire pe2" />{/each}
    <rect x={PX} {y} width={n * 15 + 16} height="16" rx="3" fill="url(#bv-copper)" class="earth" />
    {#each Array.from({ length: n }, (_, k) => PX + 15 + k * 15) as x (x)}<circle cx={x} cy={y + 8} r="4.4" fill="url(#bv-metal)" stroke="#8a6a25" stroke-width=".6" />{/each}
    <text x={PX} y={y + 28} class="earthtext">{text}</text>
  {/snippet}
  {#if main}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <g class="earthbar" class:on={selected?.t === 'earth'} data-slot data-on={selected?.t === 'earth'} role="button" tabindex="0" aria-label={t('target.earth')}
      onclick={() => onselect({ t: 'earth', id: 0 })} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect({ t: 'earth', id: 0 }); } }}>
      {@render bar()}
      <rect class="ring" x={PX - 4} y={y - 4} width={n * 15 + 24} height="24" rx="5" />
    </g>
  {:else}{@render bar()}{/if}
{/snippet}

<style>
  /* `clip` et non `hidden` : le navigateur ne doit pas faire défiler la surface de lui-même quand un appareil prend le focus. */
  .boards { flex: 1; min-height: 0; position: relative; overflow: clip; touch-action: none; user-select: none; background: #eff0ee; cursor: grab; }
  .boards.panning, .boards.panning * { cursor: grabbing; }
  .defs { position: absolute; }
  .sheet { position: absolute; left: 0; top: 0; width: max-content; display: flex; align-items: flex-start; gap: 48px; transform-origin: 0 0; }
  header { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; margin: 0 0 8px; }
  h2 { margin: 0; font-size: 22px; font-weight: 650; }
  .fed { font-size: 16px; color: var(--text-2); }
  svg { display: block; max-width: none; }
  text { font-size: 10.5px; font-weight: 600; fill: #23262e; }
  text.mid { text-anchor: middle; }
  text.amp { font-size: 15px; font-weight: 700; }
  text.type { font-size: 12.5px; font-weight: 650; }
  text.tiny { font-size: 9px; font-weight: 500; fill: #55585a; }
  text.dname { font-size: 11px; font-weight: 650; }
  text.dev { font-size: 8.5px; }
  text.state { font-size: 15px; font-weight: 700; }
  text.onoff { font-size: 10px; font-weight: 700; fill: #fff; }
  text.mname { font-size: 13px; }
  text.mnet { font-size: 9.5px; font-weight: 500; fill: #55585a; }
  text.lcd { font-size: 20px; text-anchor: end; fill: #1c241a; }
  text.supply { font-size: 12px; font-weight: 550; fill: #3b3f48; }
  text.earthtext { font-size: 11px; font-weight: 550; fill: #3b3f48; }
  .edge { stroke: #b4b5b0; }
  .shell { stroke: #a9aaa5; stroke-width: .8; }
  .step { stroke: #9fa09b; stroke-width: .8; }
  .nose { stroke: #b9bab5; stroke-width: .8; }
  .railedge { stroke: #8f9497; }
  .dial { fill: #fff; stroke: #6f7274; }
  .hand { fill: none; stroke: #23262e; stroke-width: 1.5; }
  .grip { stroke: #101214; opacity: .55; }
  .test { fill: #e9b820; stroke: #a57f08; }
  text.testmark { font-size: 11px; font-weight: 700; fill: #3c2f00; }
  .incoming { fill: none; stroke: #1f2226; stroke-width: 13; }

  .said { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .slot, .tag, .meter, .earthbar, .free { cursor: pointer; outline: none; }
  .ring { fill: none; stroke: none; stroke-width: 4; pointer-events: none; }
  .slot:hover > .ring, .meter:hover > .ring, .free:hover > .ring, .earthbar:hover > .ring { stroke: rgba(76, 157, 255, .55); }
  :is(.slot, .meter, .earthbar).on > .ring { stroke: var(--volt); }
  :is(.slot, .meter, .earthbar, .free):focus-visible > .ring { stroke: var(--accent); }

  /* La place libre : un trou en pointillé dans la rangée, avec un « + ». */
  .hole { fill: #fff; stroke: #6f7274; stroke-width: 1.6; stroke-dasharray: 5 4; }
  .plus { fill: none; stroke: var(--text); stroke-width: 2.6; stroke-linecap: round; }
  .free .card { stroke-dasharray: 5 4; }
  .free:hover .card { stroke: var(--volt); }
  text.word { font-size: 11px; font-weight: 650; fill: var(--text); }
  .far .plus { stroke-width: 4; }
  .far text.word { transform: translateY(11px); }
  .open.far text.word { transform: none; }
  .snap { animation: snap .28s var(--ease); }
  @keyframes snap { from { opacity: 0; translate: 0 -26px; } }

  .card { fill: #fff; stroke: #cfd0cb; transition: fill .2s; }
  .tag:hover .card { stroke: var(--volt); }
  .tag.on .card { fill: var(--accent-bg); stroke: var(--volt); stroke-width: 2; }
  .tag text { fill: var(--text); }
  text.letter { font-size: 18px; font-weight: 700; }
  .tag.head text.letter { font-size: 15px; }
  text.name { font-size: 9.5px; font-weight: 550; }
  /* De loin, la lettre et le calibre grandissent et les noms s'effacent. */
  .far text.name { display: none; }
  .far text.letter { font-size: 29px; transform: translateY(15px); }
  .far .tag.head text.letter { font-size: 27px; }
  .far .tag.head.narrow text.letter { font-size: 17px; transform: translateY(11px); }
  .far text.amp { font-size: 20px; }

  /* Le capot se soulève ; les étiquettes descendent au bas des appareils. */
  .cover { transition: opacity .3s var(--ease), transform .4s var(--ease); }
  .open .cover { opacity: 0; transform: translateY(-46px); pointer-events: none; }
  .blank { stroke: #c4c5c0; }
  .blankline { stroke: #d2d3ce; }
  .slide { transition: transform .35s var(--ease); }
  .open .slide { transform: translateY(39px); }
  .open .card { height: 25px; }
  .open text.name { display: none; }
  .open.far text.letter { font-size: 23px; transform: translateY(2px); }
  .open.far .tag.head text.letter { font-size: 21px; }
  .open.far .tag.head.narrow text.letter { font-size: 17px; transform: none; }

  .wire { fill: none; stroke-width: 4.6; }
  .wire.n { stroke: #2f74c0; }
  .wire.l1 { stroke: #7a4a2b; }
  .wire.l2 { stroke: #23262e; }
  .wire.l3 { stroke: #8b9099; }
  .wire.pe { stroke: #2f9e44; }
  .wire.pe2 { stroke: #f2d13a; stroke-dasharray: 5 5; }
  .earth { stroke: #a07a2c; }
  .route { pointer-events: none; }
  .route path { fill: none; stroke-linejoin: round; stroke-linecap: round; }
  .under { stroke: #fff; stroke-width: 11; opacity: .9; }
  .way { stroke: var(--volt); stroke-width: 6; stroke-dasharray: 14 10; animation: way .7s linear 4; }
  @keyframes way { to { stroke-dashoffset: -24; } }

  /* L'essai : le levier dit l'état (en haut I, en bas 0) ; ce qui n'a plus de tension en amont est voilé. */
  .arm { transition: transform .13s cubic-bezier(.5, 0, .8, .4); }
  .slot.off .arm { transform: translateY(17px); }
  .slot.dead { opacity: .55; }
  .tag.dead .card { fill: #e2e3e0; }
  .tag.trip .card { fill: var(--err-bg); stroke: var(--err); stroke-width: 2; }
  .tag.trip text { fill: var(--err); }
  .tag.hot .card { stroke: var(--warn); stroke-width: 2; }
  .track { fill: #d9dad5; stroke: #8b8d88; stroke-width: .6; }
  .fill { fill: var(--text); transition: width .2s var(--ease); }
  .gauge.slight .fill, .gauge.over .fill { fill: var(--warn-dot); }
  .gauge.trips .fill { fill: var(--err); }
  /* Capot retiré, l'étiquette est plus courte : la jauge remonte sous elle. */
  .open .gauge { transform: translateY(-23px); }
  .trial .lever:hover .well { stroke: var(--volt); stroke-width: 3; }
  .route.no .way { stroke: var(--muted); animation: none; }
  .trial .testbtn:hover .test { fill: #f7c331; }
  @media (prefers-reduced-motion: reduce) { .cover, .slide, .arm, .card, .fill { transition: none; } .way, .snap { animation: none; } }

  /* Contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : le contour du coffret, des appareils, des étiquettes et des
     places libres passe au gris foncé ; les couleurs des fils restent. */
  :global([data-contrast="more"]) :is(.edge, .shell, .nose, .card, .blank, .blankline, .hole, .dial, .test) { stroke: var(--faint); }
  :global([data-contrast="more"]) :is(text.tiny, text.mnet, text.supply, text.earthtext) { fill: var(--text); }
</style>
