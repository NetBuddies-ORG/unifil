<script lang="ts">
  // Étape Installation, vue « Tableau » : la face avant de chaque tableau, calculée par le cœur (`View.boards`,
  // `board_view.rs`, docs/adr/0035-vue-tableau.md) : les appareils, leur ordre, leurs rangées, ce qui les alimente
  // (`holder`), le coffret proposé et la place libre viennent du cœur. Ici, seulement le dessin : modules en pixels,
  // bornes, leviers, fils du peigne et étiquettes. Les fils disent qui alimente quoi, pas le câblage réel des
  // phases, que le modèle ne connaît pas. Choisir un appareil choisit son circuit, comme sur le schéma.
  // Tous les tableaux sont sur une même surface, qu'on déplace et qu'on zoome comme le schéma ; de loin, la lettre et
  // le calibre grandissent et les noms s'effacent.
  import { tick, untrack } from 'svelte';
  import { t } from './i18n';
  import { clampCamera, zoomCameraAt, zoomSpeed, ZOOM_MAX, type Camera } from './camera';
  import { slidingPill } from './motion';
  import type { BoardFace, BoardSlot, Power, Target, View } from './types';

  interface Props {
    view: View;
    selected: Target | null;
    boardName: (board: number) => string;
    onselect: (target: Target | null) => void;
    /** L'essai en cours (docs/adr/0052-essai-de-l-installation.md) : leviers en haut (I) ou en bas (0), appareils
     * hors tension voilés, bouton « T » qui fait déclencher. */
    trial?: Power | null;
    ontest?: (id: number) => void;
    /** Largeur cachée à droite par le volet de réglages, qui flotte sur la vue. */
    covered?: number;
    /** La vue telle qu'on l'a laissée, tant que le projet est ouvert. */
    memory: { cam: Camera | null };
    /** Le zoom affiché par la barre du bas (1 = 100 %). */
    zoom?: number;
    onwidth: (board: number, modules: number) => void;
  }
  let { view, selected, boardName, onselect, trial = null, ontest = () => {}, covered = 0, memory, zoom = $bindable(1), onwidth }: Props = $props();

  /** Les largeurs de rangée que le cœur accepte (`ROW_WIDTHS`, `model.rs`). */
  const WIDTHS = [13, 18, 24];

  /** Le levier d'un appareil pendant l'essai : en bas quand il est coupé. Hors essai, toujours en haut. */
  const isOpen = (s: BoardSlot) => !!trial && (s.target.t === 'differential' || s.target.t === 'circuit') && trial.open.includes(s.target.id);
  /** Un appareil de dérivation fermé, ou rien hors essai. */
  const deviceOn = (s: BoardSlot) => (trial && s.target.t === 'device' ? trial.devices.find((d) => d.branch === s.target.id)?.on ?? false : null);
  /** Un disjoncteur sous tension en amont mais rien derrière lui : coupé plus haut. */
  const isDead = (s: BoardSlot) => !!trial && s.target.t === 'circuit' && !trial.circuits.includes(s.target.id) && !trial.open.includes(s.target.id);
  const stateText = (s: BoardSlot) => {
    if (!trial) return '';
    const d = deviceOn(s);
    if (d !== null) return d ? t('trial.deviceOn') : t('trial.deviceOff');
    if (s.target.t === 'differential' || s.target.t === 'circuit') return trial.tested.includes(s.target.id) ? t('trial.tripped') : isOpen(s) ? t('trial.open') : t('trial.armed');
    return '';
  };

  /** Un module de 17,5 mm à l'écran, les hauteurs d'une rangée (peigne, appareils, départs, étiquettes), les
   * marges du coffret (à gauche, les fils qui passent d'une rangée à l'autre) et la place du compteur. */
  const M = 34, BUS = 40, DEV = 120, STUB = 12, TAG = 70, ROW = BUS + DEV + STUB + TAG + 10;
  const PADL = 52, PADR = 20, TOP = 20, METER = 150, EARTH = 44;

  const doc = $derived(view.document);
  /** Le circuit choisi, ou celui de l'élément ou de la dérivation choisis ailleurs (sélection croisée). */
  const current = $derived.by(() => {
    const s = selected;
    if (!s) return null;
    if (s.t === 'circuit') return s.id;
    if (s.t === 'branch') return doc.circuits.find((c) => c.branches.some((b) => b.id === s.id))?.id ?? null;
    if (s.t === 'point') return doc.circuits.find((c) => c.branches.some((b) => b.items.some((p) => p.id === s.id)))?.id ?? null;
    return null;
  });
  function chosen(s: BoardSlot): boolean {
    if (!selected) return false;
    if (s.target.t === selected.t && s.target.id === selected.id) return true;
    // Un disjoncteur s'allume avec son circuit, même quand on a choisi un de ses éléments.
    return s.target.t === 'circuit' && s.target.id === current && selected.t !== 'branch';
  }

  const width = (f: BoardFace) => PADL + f.row_modules * M + PADR;
  const height = (f: BoardFace) => TOP + f.rows * ROW + EARTH + 8;
  const x = (start: number, main: boolean) => (main ? METER : 0) + PADL + start * M;
  const rowTop = (row: number) => TOP + row * ROW;
  const y = (row: number) => rowTop(row) + BUS;
  /** La hauteur d'un peigne : 0 ce qui est sur l'arrivée, 1 sous un différentiel de tête, 2 et 3 sous un différentiel
   * en aval. Le peigne du niveau 3 et son neutre restent au-dessus des appareils (`BUS`). */
  const busY = (row: number, level: number) => rowTop(row) + 8 + level * 9;
  /** Le niveau d'un différentiel dans son tableau : 1 pour une tête. */
  function depth(id: number): number {
    let n = 0;
    let d = doc.differentials.find((x) => x.id === id);
    while (d && n < 3) {
      n++;
      const parent: number | null = d.parent;
      d = parent === null ? undefined : doc.differentials.find((x) => x.id === parent);
    }
    return n;
  }

  const neutral = $derived(doc.network === 'mono230' || doc.network === 'tri400_n');
  const isNeutral = (s: BoardSlot, i: number) => neutral && (s.poles === 2 || s.poles === 4) && i === 0;
  /** L'abscisse des bornes d'un appareil, une par pôle, à partir de son bord gauche. */
  const terminals = (s: BoardSlot) => Array.from({ length: s.poles }, (_, i) => ((i + 0.5) * s.modules * M) / s.poles);
  const mm2 = (x10: number) => String(x10 / 10).replace('.', ',');
  const gauge = (x10: number) => (x10 <= 15 ? 2.2 : x10 <= 25 ? 3 : x10 <= 40 ? 3.8 : 4.8);

  interface Wire { d: string; n: boolean; holder: number }
  /** Les fils d'un tableau : pour chaque différentiel (et pour l'arrivée), le peigne sur chaque rangée, les
   * descentes vers ses appareils, la montée le long du bord gauche quand il change de rangée, et les liaisons des
   * appareils de tableau avec leur disjoncteur. */
  function wires(f: BoardFace, main: boolean): Wire[] {
    const out: Wire[] = [];
    const add = (holder: number, n: boolean, d: string) => out.push({ d, n: n && neutral, holder });
    const holders = [f.board, ...f.slots.filter((s) => s.kind === 'differential').map((s) => s.target.id)];
    let lane = 0;
    for (const h of holders) {
      const members = f.slots.filter((s) => s.holder === h && s.kind !== 'device');
      const source = f.slots.find((s) => s.kind === 'differential' && s.target.id === h);
      if (!members.length) continue;
      const level = h === f.board ? 0 : depth(h);
      const rows = [...new Set([...members.map((s) => s.row), source?.row ?? 0])].sort((a, b) => a - b);
      const spans = h === f.board || rows.length > 1;
      const lx = (main ? METER : 0) + 10 + (spans ? lane++ % 5 : 0) * 9;
      const seam = source ? x(source.start, main) + source.modules * M : 0;
      for (const k of [0, 1]) {
        const dy = k * 4, dx = k * 3;
        for (const r of rows) {
          const xs = members.filter((s) => s.row === r).flatMap((s) => terminals(s).map((t) => x(s.start, main) + t));
          if (source && source.row === r) xs.push(seam + dx - 1.5);
          if (spans) xs.push(lx + dx);
          if (xs.length > 1) add(h, k === 1, `M${Math.min(...xs)} ${busY(r, level) + dy} H ${Math.max(...xs)}`);
        }
        if (spans && rows.length > 1) add(h, k === 1, `M${lx + dx} ${busY(rows[0], level) + dy} V ${busY(rows[rows.length - 1], level) + dy}`);
        if (source) {
          const t = terminals(source);
          const from = x(source.start, main) + t[t.length - 1 - k];
          add(h, k === 1, `M${from} ${y(source.row) + DEV} v ${5 + dx} H ${seam + dx - 1.5} V ${busY(source.row, level) + dy}`);
        }
      }
      for (const s of members) {
        terminals(s).forEach((t, i) => {
          const n = isNeutral(s, i);
          add(h, n, `M${x(s.start, main) + t} ${busY(s.row, level) + (n ? 4 : 0)} V ${y(s.row) + 2}`);
        });
      }
    }
    // Un appareil de tableau se branche après son disjoncteur.
    for (const s of f.slots) {
      if (s.kind !== 'device') continue;
      const b = f.slots.find((o) => o.letter === s.letter && o.row === s.row && o.cable);
      if (!b) continue;
      const from = x(b.start, main) + terminals(b)[b.poles - 1];
      add(b.holder, false, `M${from} ${y(s.row) + DEV} v 7 H ${x(s.start, main) + (s.modules * M) / 2} v -7`);
    }
    return out;
  }
  /** Du circuit choisi jusqu'à l'arrivée : ce qui l'alimente. */
  function path(f: BoardFace): Set<number> {
    const set = new Set<number>();
    let s = f.slots.find((o) => chosen(o));
    while (s) {
      const h = s.holder;
      if (set.has(h)) break;
      set.add(h);
      s = f.slots.find((o) => o.kind === 'differential' && o.target.id === h);
    }
    return set;
  }

  /** Ce qu'on écrit sous l'appareil : le nom tel qu'écrit, sinon le tableau qu'un départ alimente. */
  const title = (s: BoardSlot) => s.name || (s.kind === 'feed' && s.feeds !== null ? boardName(s.feeds) : '');
  const pen = document.createElement('canvas').getContext('2d');
  let fontsReady = $state(false);
  document.fonts.ready.then(() => (fontsReady = true));
  /** Coupe un nom en lignes d'au plus `room` pixels, aux espaces ou après un trait d'union quand c'est possible, « … » s'il en reste. */
  function wrap(text: string, room: number, lines: number): string[] {
    void fontsReady;
    if (pen) pen.font = '10.5px "Inter Variable", system-ui, sans-serif';
    const fits = (s: string) => (pen ? pen.measureText(s).width : s.length * 6) <= room;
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
  const short = (s: BoardSlot) => (s.kind === 'surge' ? t('boardview.short.surge') : t('boardview.short.' + s.device));
  function label(s: BoardSlot): string {
    return t('boardview.slot', { what: what(s), letter: s.letter || '—', lines: s.lines.join(' ') || '—', modules: s.modules })
      + (s.name ? ' · ' + s.name : '') + (s.cable ? ' · ' + s.cable : '');
  }
  function key(e: KeyboardEvent, s: BoardSlot) {
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect(s.target); }
  }

  let root = $state<HTMLElement | null>(null), sheet = $state<HTMLElement | null>(null);
  let cam = $state<Camera | null>(untrack(() => memory.cam));
  /** Ce que la vue garde cadré tant qu'on n'y touche pas : tout, un tableau, ou rien. */
  let framed: 'all' | number | null = null;
  let anim = 0;
  const PAD = 24, FIT_MAX = 1.25;
  /** De loin : la lettre et le calibre en grand. De plus loin encore, les noms s'effacent. */
  const far = $derived(!!cam && cam.k < 0.75), hush = $derived(!!cam && cam.k < 0.55);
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
  /** Un cran de zoom, autour du centre ; `null` revient à 100 %. */
  export function zoomBy(direction: 1 | -1 | null) {
    if (!cam) return;
    const factor = direction === null ? 1 / cam.k : 1.25 ** (direction * zoomSpeed(cam.k, least())), r = room();
    framed = null;
    moveTo(bounded(zoomCameraAt(cam, factor, r.width / 2, r.height / 2, least(), ZOOM_MAX)));
  }
  /** Amène un appareil dans la partie visible, sans changer le zoom. */
  function reveal(el: Element | null | undefined) {
    if (!el || !root || !cam) return;
    const a = el.getBoundingClientRect(), o = root.getBoundingClientRect(), r = room(), m = 16, z = px();
    const near = (from: number, to: number, size: number) => (from < m || to - from > size - 2 * m ? m - from : to > size - m ? size - m - to : 0);
    const dx = near((a.left - o.left) / z, (a.right - o.left) / z, r.width), dy = near((a.top - o.top) / z, (a.bottom - o.top) / z, r.height);
    if (Math.abs(dx) < 1 && Math.abs(dy) < 1) return;
    framed = null;
    moveTo({ ...cam, x: cam.x + dx, y: cam.y + dy });
  }

  /** Le tableau dont la barre parle : celui de l'appareil choisi, sinon le dernier choisi, sinon le principal. */
  let picked = $state<number | null>(null);
  const active = $derived(view.boards.find((f) => f.board === picked) ?? view.boards[0]);
  // Seul un nouveau choix change de tableau : le dessin refait (largeur, annulation) laisse la barre où elle est.
  $effect(() => {
    void current;
    const s = selected;
    untrack(() => {
      const f = s && view.boards.find((f) => f.slots.some((o) => chosen(o)));
      if (f) picked = f.board;
    });
  });

  // Première ouverture : le tableau principal en entier, ou ses premières rangées quand la fenêtre est trop basse pour
  // qu'on y distingue quoi que ce soit. Ensuite, la vue laissée.
  $effect(() => { if (root && sheet && view.boards.length) untrack(() => { if (!cam) frame(view.boards.length > 1 ? view.boards[0].board : 'all', false, 0.15); }); });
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

{#if active}
  <div class="bar" style="padding-right: {16 + covered}px">
    {#if view.boards.length > 1}
      <div class="seg" role="group" aria-label={t('boardview.which')} use:slidingPill>
        {#each view.boards as f (f.board)}
          <button class:on={f.board === active.board} aria-pressed={f.board === active.board} onclick={() => { picked = f.board; frame(f.board); }}>{boardName(f.board)}</button>
        {/each}
      </div>
    {/if}
    <div class="widths" role="group" aria-label={t('boardview.widthOf', { name: boardName(active.board) })}>
      <span>{t('boardview.width')}</span>
      <div class="seg" use:slidingPill>
        {#each WIDTHS as n (n)}
          <button class:on={active.row_modules === n} aria-pressed={active.row_modules === n} title={t('boardview.widthTip', { n })} disabled={!!trial}
            onclick={() => { if (active.row_modules !== n) { framed = view.boards.length > 1 ? active.board : 'all'; onwidth(active.board, n); } }}>{n}</button>
        {/each}
      </div>
      <span>{t('boardview.modules')}</span>
    </div>
    <span class="stats">{t('boardview.stats', { rows: active.rows, modules: active.row_modules, used: active.used, free: active.free, percent: active.free_percent })}</span>
    <details class="about"><summary>{t('boardview.about')}</summary><p>{t('boardview.hint')}</p></details>
  </div>
{/if}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="boards" class:panning class:far class:hush bind:this={root} onpointerdown={down} onpointermove={drag} onpointerup={up} onpointercancel={up}
  onclickcapture={(e) => { if (swallow) { swallow = false; e.stopPropagation(); e.preventDefault(); } }}
  onfocusin={(e) => { const el = e.target as Element; if (el.matches(':focus-visible')) reveal(el); }}
  onclick={(e) => { if (!(e.target as Element).closest('[data-slot]')) onselect(null); }}>
  <div class="sheet" bind:this={sheet} style={cam ? `transform: translate(${cam.x}px, ${cam.y}px) scale(${cam.k})` : 'visibility: hidden'}>
  {#each view.boards as f, i (f.board)}
    {@const main = i === 0}
    {@const all = wires(f, main)}
    {@const live = path(f)}
    {@const earthLabel = main && doc.supply.earth_ohm_x10 !== null ? `${t('boardview.earth', { n: f.earth_terminals })} · R = ${String(doc.supply.earth_ohm_x10 / 10).replace('.', ',')} Ω` : t('boardview.earth', { n: f.earth_terminals })}
    {@const earthW = Math.min(f.row_modules * M, main && doc.supply.earth_ohm_x10 !== null ? 320 : 280)}
    <section class="board" data-board={f.board} aria-label={boardName(f.board)}>
      <header>
        <h2>{boardName(f.board)}</h2>
        {#if f.fed_by}<span class="fed">{t('boardview.fedBy', { letter: f.fed_by })}</span>{/if}
      </header>
      <svg width={width(f) + (main ? METER : 0)} height={height(f)} viewBox="0 0 {width(f) + (main ? METER : 0)} {height(f)}" role="group" aria-label={boardName(f.board)}>
        <defs>
          <pattern id="spare-{f.board}" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="7" class="hatch" /></pattern>
        </defs>
        <g transform="translate({main ? METER : 0} 0)">
          <rect x="1" y="1" width={width(f) - 2} height={height(f) - 2} rx="12" class="box" />
          <rect x="4" y="4" width={width(f) - 8} height={height(f) - 8} rx="9" class="inner" />
        </g>
        {#each Array.from({ length: f.rows }, (_, r) => r) as r (r)}
          <rect x={x(0, main) - 6} y={y(r) + DEV / 2 - 6} width={f.row_modules * M + 12} height="12" class="rail" />
        {/each}
        {#if main}
          <!-- Le compteur, hors du coffret : la partie du gestionnaire de réseau. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <g class="meter" class:on={selected?.t === 'meter'} data-slot role="button" tabindex="0" aria-label={t('target.meter')}
            onclick={() => onselect({ t: 'meter', id: 0 })} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect({ t: 'meter', id: 0 }); } }}>
            <rect x="8" y={TOP + 16} width="96" height="112" rx="6" class="meterbox" />
            <rect x="22" y={TOP + 30} width="68" height="26" rx="3" class="display" />
            <text x="56" y={TOP + 48} class="mid">kWh</text>
            <text x="56" y={TOP + 80} class="mid">{t('target.meter')}</text>
            {#if doc.supply.meter_a}<text x="56" y={TOP + 96} class="mid small">{doc.supply.meter_a} A</text>{/if}
          </g>
          <path d="M56 {TOP + 128} V {TOP + 150} H {METER - 14} V {busY(0, 0)} H {METER + 10}" class="incoming" />
          <text x="20" y={TOP + 168} class="small">{f.supply}</text>
        {:else}
          <path d="M10 2 V {busY(0, 0)}" class="incoming" />
        {/if}
        {#each all as w, k (k)}
          {#if live.has(w.holder)}<path d={w.d} class="halo" />{/if}
        {/each}
        {#each all as w, k (k)}
          <path d={w.d} class="wire" class:n={w.n} />
        {/each}
        {#each f.spare as s (s.row + ':' + s.start)}
          <rect x={x(s.start, main) + 1} y={y(s.row)} width={s.modules * M - 2} height={DEV} rx="4" fill="url(#spare-{f.board})" class="spare" />
          {#if s.modules >= 3}<text x={x(s.start, main) + (s.modules * M) / 2} y={y(s.row) + DEV / 2 + 4} class="mid muted">{t(s.modules > 1 ? 'boardview.freeN' : 'boardview.free', { n: s.modules })}</text>{/if}
        {/each}
        {#each f.slots as s (s.target.t + s.target.id + s.kind)}
          {@const sx = x(s.start, main)}
          {@const sy = y(s.row)}
          {@const w = s.modules * M}
          {@const cx = sx + w / 2}
          {@const on = chosen(s)}
          {@const big = s.kind === 'differential'}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          {@const open = isOpen(s)}
          {@const dev = deviceOn(s)}
          <g class="slot {s.kind}" class:on class:dead={isDead(s)} data-slot data-on={on} role="button" tabindex="0" aria-pressed={on} aria-label={trial ? `${label(s)}, ${stateText(s)}` : label(s)}
            onclick={() => onselect(s.target)} onkeydown={(e) => key(e, s)}>
            <title>{trial ? `${label(s)}, ${stateText(s)}` : label(s)}</title>
            <rect x={sx + 1} y={sy} width={w - 2} height={DEV} rx="5" class="dev" />
            <rect x={sx + 1} y={sy + 18} width={w - 2} height={DEV - 36} class="face" />
            {#each terminals(s) as tx, i (i)}
              {#each [sy + 9, sy + DEV - 9] as ty (ty)}
                <circle cx={sx + tx} cy={ty} r="4.5" class="screw" />
                <path d="M{sx + tx - 2.6} {ty + 2} l 5.2 -4" class="slit" />
              {/each}
              {#if big && isNeutral(s, i)}<text x={sx + tx + 9} y={sy + 13} class="small nlabel">N</text>{/if}
            {/each}
            {#if s.kind === 'device' || s.kind === 'surge'}
              <text transform="translate({cx + 4} {sy + DEV / 2}) rotate(-90)" class="mid small">{short(s)}</text>
              {#if s.letter}<text x={cx} y={sy + DEV - 22} class="mid small muted">{s.letter}</text>{/if}
              {#if dev !== null}<text x={cx} y={sy + 30} class="mid trialmark" class:off={!dev}>{dev ? 'I' : '0'}</text>{/if}
              {#if s.kind === 'surge'}<path d="M{cx} {sy + DEV} v 10 M{cx - 8} {sy + DEV + 10} h 16 M{cx - 5} {sy + DEV + 14} h 10 M{cx - 2} {sy + DEV + 18} h 4" class="ground" />{/if}
            {:else}
              {@const lw = Math.max(16, Math.min(w - 16, big ? 44 : w - 16))}
              {@const ly = open ? 11 : 0}
              <g class="faraway" aria-hidden="true">
                <text x={cx} y={sy + 58} class="mid big">{big ? t('boardview.differentialShort', { n: s.number }) : s.letter}</text>
                <text x={cx} y={sy + 93} class="mid mark" textLength={!big && s.lines[0]?.length > 3 ? w - 10 : undefined} lengthAdjust="spacingAndGlyphs">{big ? `${s.sensitivity_ma} mA` : s.lines[0]}</text>
              </g>
              <g class="close">
              <text x={cx} y={sy + 30} class="mid" class:letter={!big} class:small={big}>{big ? t('boardview.differentialShort', { n: s.number }) : s.letter}</text>
              <rect x={cx - lw / 2} y={sy + 35} width={lw} height="30" rx="4" class="recess" />
              <rect x={cx - lw / 2 + 2} y={sy + 37 + ly} width={lw - 4} height="15" rx="3" class="lever" />
              <path d="M{cx - 4} {sy + 42 + ly} h 8 M{cx - 4} {sy + 46 + ly} h 8" class="grip" />
              <text x={cx} y={open ? sy + 46 : sy + 62} class="mid small onmark" class:trialmark={!!trial}>{open ? '0' : 'I'}</text>
              {#if big}
                {#if trial}
                  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                  <g class="testbtn" onclick={(e) => { e.stopPropagation(); ontest(s.target.id); }}>
                    <circle cx={sx + w - 11} cy={sy + 46} r="6.5" class="test" />
                    <text x={sx + w - 11} y={sy + 49.5} class="mid small">T</text>
                  </g>
                {:else}
                  <circle cx={sx + w - 11} cy={sy + 46} r="6.5" class="test" />
                  <text x={sx + w - 11} y={sy + 49.5} class="mid small">T</text>
                {/if}
                <text x={cx} y={sy + 84} class="mid sens">{s.sensitivity_ma} mA</text>
                <text x={cx} y={sy + 97} class="mid small muted">{s.rating_a} A · {s.lines[1]}</text>
              {:else}
                <text x={cx} y={sy + 79} class="mid rating">{s.lines[0]}</text>
                <text x={cx} y={sy + 90} class="mid tiny muted">{s.poles}P</text>
                {#if s.sensitivity_ma}<text x={cx} y={sy + 101} class="mid tiny rcd">{s.sensitivity_ma} mA</text>{/if}
              {/if}
              </g>
              {#if s.cable}<path d="M{cx} {sy + DEV} v {STUB + 8}" class="sheath" style="stroke-width:{gauge(s.section_x10)}" />{/if}
              {@const ty = sy + DEV + STUB}
              {#if big}
                <path d="M{sx + 9} {ty} H {sx + w - 9} l 6 6 V {ty + 50} H {sx + 3} V {ty + 6} Z" class="tag" />
                <rect x={sx + 3} y={ty + 6} width={w - 6} height="15" class="band" />
                <text x={cx} y={ty + 17} class="mid small bandtext">{t('boardview.differentialShort', { n: s.number })}</text>
                {#each wrap(title(s), w - 14, 2) as line, k (k)}
                  <text x={cx} y={ty + 34 + k * 12} class="mid name">{line}</text>
                {/each}
              {:else}
                <path d="M{sx + 8} {ty} H {sx + w - 8} l 5 6 V {ty + TAG} H {sx + 3} V {ty + 6} Z" class="tag" />
                <rect x={sx + 3} y={ty + 6} width={w - 6} height="14" class="band" />
                <text x={sx + 8} y={ty + 16.5} class="bandtext">{s.letter}</text>
                {#if s.section_x10}<text x={sx + w - 8} y={ty + 16} class="gauge bandtext end">{mm2(s.section_x10)}mm²</text>{/if}
                {@const parts = wrap(title(s), w - 9, 3)}
                {#each parts as line, k (k)}
                  <text x={cx} y={ty + 46 + (k - (parts.length - 1) / 2) * 13} class="mid name">{line}</text>
                {/each}
              {/if}
            {/if}
          </g>
        {/each}
        {#if main}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <g class="earthbar" class:on={selected?.t === 'earth'} data-slot data-on={selected?.t === 'earth'} role="button" tabindex="0" aria-label={t('target.earth')}
            onclick={() => onselect({ t: 'earth', id: 0 })} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onselect({ t: 'earth', id: 0 }); } }}>
            <rect x={x(0, main)} y={TOP + f.rows * ROW + 4} width={earthW} height="26" rx="4" class="earth" />
            <path d="M{x(0, main) + 4} {TOP + f.rows * ROW + 4} h {earthW - 8}" class="earthstripe" />
            <text x={x(0, main) + 10} y={TOP + f.rows * ROW + 21} class="small earthtext">{earthLabel}</text>
          </g>
        {:else}
          <rect x={x(0, main)} y={TOP + f.rows * ROW + 4} width={earthW} height="26" rx="4" class="earth" />
          <path d="M{x(0, main) + 4} {TOP + f.rows * ROW + 4} h {earthW - 8}" class="earthstripe" />
          <text x={x(0, main) + 10} y={TOP + f.rows * ROW + 21} class="small earthtext">{earthLabel}</text>
        {/if}
      </svg>
    </section>
  {/each}
  </div>
</div>
<p class="hint" style="padding-right: {16 + covered}px">{t('boardview.hint')}</p>

<style>
  .bar { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; padding: 8px 16px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 14px; color: var(--text-2); }
  /* Fenêtre basse ou grand texte : la note se replie dans la barre, la place va au dessin. */
  .about { display: none; position: relative; }
  .about summary { cursor: pointer; min-height: 32px; display: flex; align-items: center; text-decoration: underline; text-underline-offset: 3px; }
  .about p { max-height: 120px; overflow-y: auto; position: absolute; z-index: 5; right: 0; top: 100%; width: min(420px, 80vw); margin: 4px 0 0; padding: 12px 14px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--panel); line-height: 1.45; box-shadow: 0 12px 32px -16px rgba(20, 22, 40, .4); }
  @container boardwrap (max-height: 460px) {
    .hint { display: none; }
    .about { display: block; }
  }
  .widths { display: flex; align-items: center; gap: 8px; }
  .seg { display: flex; gap: 2px; padding: 2px; border-radius: var(--radius); background: var(--fill); }
  .seg button { min-height: 32px; min-width: 40px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 8px; background: transparent; font-size: 14px; color: var(--muted); font-weight: 540; font-variant-numeric: tabular-nums; }
  .seg button:hover { color: var(--text); }
  .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  /* `clip` et non `hidden` : le navigateur ne doit pas faire défiler la surface de lui-même quand un appareil prend le focus. */
  .boards { flex: 1; min-height: 0; position: relative; overflow: clip; touch-action: none; user-select: none; background: var(--paper); cursor: grab; }
  .boards.panning, .boards.panning * { cursor: grabbing; }
  .sheet { position: absolute; left: 0; top: 0; width: max-content; display: flex; align-items: flex-start; gap: 48px; transform-origin: 0 0; }
  .faraway { display: none; }
  .far .faraway { display: inline; }
  .far .close { display: none; }
  .hush .name, .hush .gauge { display: none; }
  text.big { font-size: 34px; font-weight: 750; }
  text.mark { font-size: 23px; font-weight: 650; }
  .slot.differential text.big { font-size: 30px; }
  .hush text.big { font-size: 40px; letter-spacing: -.04em; }
  .hush text.mark { font-size: 28px; letter-spacing: -.03em; }
  .hush .slot.differential text.big { font-size: 38px; }
  text.name { font-size: 10.5px; }
  text.end { text-anchor: end; }
  header { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; margin: 0 0 8px; }
  h2 { margin: 0; font-size: 16px; font-weight: 650; }
  .fed { font-size: 14px; color: var(--text-2); }
  .stats { font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  svg { display: block; max-width: none; }
  text { font-size: 11px; fill: var(--text, #1d1f24); }
  text.mid { text-anchor: middle; }
  text.small { font-size: 10px; }
  text.tiny { font-size: 9px; }
  text.gauge { font-size: 8px; }
  text.muted { fill: var(--text-2); }
  text.letter { font-size: 13px; font-weight: 700; }
  text.rating { font-size: 12px; font-weight: 700; }
  text.sens { font-size: 16px; font-weight: 750; }
  text.rcd { font-weight: 700; }
  text.nlabel { fill: #2f6fd0; font-weight: 700; }
  text.onmark { fill: #2f7d3b; font-weight: 700; }
  text.bandtext { fill: #fff; font-weight: 700; }
  .box { fill: #d9dbd6; stroke: #8f908a; }
  .inner { fill: #f4f4f1; stroke: #c4c5bf; }
  .rail { fill: #c3c5be; stroke: #a9aba4; }
  .dev { fill: #fff; stroke: #7f8079; stroke-width: 1; }
  .face { fill: #f6f7f4; stroke: #d5d6d0; }
  .screw { fill: #dcdfd9; stroke: #6f716a; }
  .slit { stroke: #55574f; stroke-width: 1.3; }
  .recess { fill: #e2e4df; stroke: #a7a9a2; }
  .lever { fill: #2e3138; }
  .grip { stroke: #8d909a; stroke-width: 1; }
  .test { fill: #f3d36a; stroke: #9a8224; }
  /* L'essai : le levier dit l'état (en haut I, en bas 0) ; un disjoncteur sans tension en amont est voilé. Le bouton
     test se clique (au clavier, le panneau d'essai offre le même bouton). */
  .trialmark { font-weight: 700; }
  .trialmark.off { fill: var(--text-2); }
  .slot.dead { opacity: .45; }
  .testbtn { cursor: pointer; }
  .testbtn:hover .test { fill: #f7c331; }
  .slot { cursor: pointer; outline: none; }
  .slot:hover .face { fill: var(--hover, #e9edf6); }
  .slot.on .dev { stroke: var(--accent, #2b3bff); stroke-width: 2.5; }
  .slot.on .face, .slot.on .tag { fill: var(--accent-bg, #eef2ff); }
  .slot.on .tag { stroke: var(--accent, #2b3bff); stroke-width: 2; }
  .slot:focus-visible .dev { stroke: var(--accent, #2b3bff); stroke-width: 3; }
  .wire { fill: none; stroke: #5a3a28; stroke-width: 1.8; stroke-linejoin: round; }
  .wire.n { stroke: #2f6fd0; }
  .halo { fill: none; stroke: var(--accent, #2b3bff); stroke-width: 7; stroke-opacity: 0.22; stroke-linecap: round; }
  .sheath { fill: none; stroke: #8b909a; }
  .ground { fill: none; stroke: #4f7f34; stroke-width: 2; }
  .tag { fill: #fffdf6; stroke: #a8a692; }
  .band { fill: #2e3138; }
  .slot.on .band { fill: var(--accent, #2b3bff); }
  .hole { fill: #f4f4f1; stroke: #8f908a; }
  .spare { stroke: #cfd0ca; stroke-dasharray: 3 3; }
  .hatch { stroke: #dcddd7; stroke-width: 2; }
  .earth { fill: #e7f1e2; stroke: #5c8a4a; }
  .earthstripe { stroke: #e2c22b; stroke-width: 3; stroke-dasharray: 10 8; }
  .earthtext { fill: #2f5a21; }
  .earthbar { cursor: pointer; outline: none; }
  .earthbar:hover .earth { fill: #dbead3; }
  .earthbar.on .earth { fill: var(--accent-bg, #eef2ff); stroke: var(--accent, #2b3bff); stroke-width: 2; }
  .earthbar:focus-visible .earth { stroke: var(--accent, #2b3bff); stroke-width: 3; }
  .meter { cursor: pointer; outline: none; }
  .meterbox { fill: #fff; stroke: #8d8e88; }
  .meter.on .meterbox { fill: var(--accent-bg, #eef2ff); stroke: var(--accent, #2b3bff); stroke-width: 2; }
  .meter:focus-visible .meterbox { stroke: var(--accent, #2b3bff); stroke-width: 3; }
  .display { fill: #eef0f2; stroke: #9a9b95; }
  .incoming { fill: none; stroke: #3b3f48; stroke-width: 3; }
  .hint { flex: none; margin: 0; padding: 7px 16px; border-top: 1px solid var(--line); background: var(--panel); font-size: 14px; line-height: 1.4; color: var(--text-2); }
  /* Contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : le contour de chaque appareil, du coffret et des emplacements
     libres passe au gris foncé ; les couleurs des fils et des leviers restent. */
  :global([data-contrast="more"]) :is(.box, .inner, .rail, .face, .recess, .tag, .hole, .display, .sheath) { stroke: var(--faint); }
  :global([data-contrast="more"]) :is(.spare, .hatch, .grip) { stroke: var(--faint); }
  :global([data-contrast="more"]) text.nlabel { fill: var(--volt); }
</style>
