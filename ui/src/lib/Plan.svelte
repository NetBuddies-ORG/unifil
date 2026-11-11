<script lang="ts">
  // Étape « Plan » : la seconde vue du même modèle (docs/adr/0009-plan-de-position.md). La liste « À placer »,
  // les symboles, leurs repères et les mesures viennent du cœur (`View.plans`) ; ce composant ne garde que la
  // vue (déplacement, zoom) et le geste en cours, et n'envoie que des commandes.
  import { untrack } from 'svelte';
  import { t } from './i18n';
  import { drawings } from './symbols.svelte';
  import type { Command, Placed, ToPlace, View } from './types';

  let { view, run, message }: { view: View; run: (command: Command) => Promise<boolean>; message: string } = $props();

  /** Limites du cœur (`PLAN_MAX_CM`, `MIN_WALL_CM`) et pas de l'aimantation, en centimètres. */
  const MAX = 10_000, MIN_WALL = 10, GRID = 10;
  type P = { x: number; y: number };
  type Tool = 'select' | 'wall' | 'room';

  // Un niveau pour l'instant : le premier.
  const plan = $derived(view.plans?.[0]);
  const draw = (name: string) => drawings.map[name] ?? drawings.map.appliance ?? '';
  const same = (a: Placed, b: Placed | null) => !!b && a.t === b.t && (a.t === 'board' ? a.board === (b as { board: number }).board : a.point === (b as { point: number }).point);
  const metres = (cm: number) => (cm / 100).toFixed(2).replace('.', ',');

  let stage = $state<HTMLDivElement>();
  let w = $state(0), h = $state(0);
  /** Coin haut gauche de la vue, en centimètres, et pixels par centimètre. */
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let tool = $state<Tool>('select');
  /** L'élément de la liste que le prochain clic pose sur le plan. */
  let armed = $state<Placed | null>(null);
  let wallFrom = $state<P | null>(null);
  /** Le pointeur sur le plan, aimanté. */
  let hover = $state<P | null>(null);
  let sel = $state<{ t: 'item' | 'wall' | 'room'; id: number } | null>(null);
  let naming = $state<{ x: number; y: number; name: string } | null>(null);
  let space = $state(false);
  type Drag =
    | { t: 'pan'; x0: number; y0: number; cx: number; cy: number }
    | { t: 'item' | 'room'; id: number; dx: number; dy: number; x: number; y: number; moved: boolean }
    | { t: 'corner'; fx: number; fy: number; x: number; y: number; moved: boolean }
    | { t: 'list'; what: Placed; drawing: string; x0: number; y0: number; sx: number; sy: number; active: boolean };
  let drag = $state<Drag | null>(null);
  /** Le geste est relâché, la commande part : plus rien ne bouge jusqu'à la réponse. */
  let released = false;
  let skipClick = false;

  const selItem = $derived(sel?.t === 'item' ? plan?.items.find((i) => i.id === sel!.id) : undefined);
  const selWall = $derived(sel?.t === 'wall' ? plan?.walls.find((i) => i.id === sel!.id) : undefined);
  const selRoom = $derived(sel?.t === 'room' ? plan?.rooms.find((i) => i.id === sel!.id) : undefined);
  const armedEntry = $derived(plan?.to_place.find((e) => same(e.what, armed)));
  /** Taille d'un symbole : celle du cœur, sans jamais descendre sous 22 px à l'écran. */
  const size = $derived(plan && cam ? Math.max(plan.symbol_cm, 22 / cam.k) : 60);
  const px = (n: number) => n / (cam?.k ?? 1);
  const hint = $derived(armedEntry ? t('plan.hint.place', { name: [armedEntry.label, t(armedEntry.name)].filter(Boolean).join(' ') })
    : tool === 'wall' ? t(wallFrom ? 'plan.hint.wallNext' : 'plan.hint.wall') : tool === 'room' ? t('plan.hint.room') : t('plan.hint.select'));

  function fit() {
    if (!plan || !w || !h) return;
    const b = plan.bounds, k = Math.min(w / b.w, h / b.h, 1.2);
    cam = { k, x: b.x - (w / k - b.w) / 2, y: b.y - (h / k - b.h) / 2 };
  }
  // Une seule fois, à l'ouverture : la vue ne bouge jamais sous le pointeur pendant qu'on dessine.
  $effect(() => { if (w && h && plan && !cam) untrack(fit); });

  const clamp = (v: number) => Math.max(0, Math.min(MAX, v));
  const grid = (v: number) => clamp(Math.round(v / GRID) * GRID);
  const inside = (e: { clientX: number; clientY: number }) => {
    const r = stage?.getBoundingClientRect();
    return !!r && e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
  };
  function at(e: { clientX: number; clientY: number }): P {
    const r = stage!.getBoundingClientRect();
    return { x: cam!.x + (e.clientX - r.left) / cam!.k, y: cam!.y + (e.clientY - r.top) / cam!.k };
  }

  const corners = $derived.by(() => {
    const seen = new Map<string, P>();
    for (const wall of plan?.walls ?? []) {
      seen.set(`${wall.x1},${wall.y1}`, { x: wall.x1, y: wall.y1 });
      seen.set(`${wall.x2},${wall.y2}`, { x: wall.x2, y: wall.y2 });
    }
    return [...seen.values()];
  });

  /** Aimante un point de mur : sur un coin proche, sinon sur l'horizontale ou la verticale du départ, puis sur la grille. */
  function snapWall(p: P, from: P | null, free: boolean, skip?: P): { p: P; corner: boolean } {
    let best: P | null = null, reach = 12 / cam!.k;
    for (const c of corners) {
      if (skip && c.x === skip.x && c.y === skip.y) continue;
      const d = Math.hypot(c.x - p.x, c.y - p.y);
      if (d < reach) { reach = d; best = c; }
    }
    if (best) return { p: best, corner: true };
    let x = grid(p.x), y = grid(p.y);
    if (from && !free) {
      const dx = Math.abs(p.x - from.x), dy = Math.abs(p.y - from.y);
      if (dx < dy * 0.14) x = from.x; else if (dy < dx * 0.14) y = from.y;
    }
    return { p: { x, y }, corner: false };
  }

  function zoom(f: number, cx = w / 2, cy = h / 2) {
    if (!cam) return;
    const k = Math.max(0.04, Math.min(4, cam.k * f));
    cam = { k, x: cam.x + cx / cam.k - cx / k, y: cam.y + cy / cam.k - cy / k };
  }
  // La molette déplace, Ctrl + molette (ou pincer) zoome sous le pointeur, comme à l'étape Installation.
  function wheel(node: HTMLElement) {
    const on = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      const r = node.getBoundingClientRect();
      if (e.ctrlKey || e.metaKey) zoom(Math.exp(-e.deltaY * 0.01), e.clientX - r.left, e.clientY - r.top);
      else cam = { ...cam, x: cam.x + e.deltaX / cam.k, y: cam.y + e.deltaY / cam.k };
    };
    node.addEventListener('wheel', on, { passive: false });
    return { destroy: () => node.removeEventListener('wheel', on) };
  }

  /** Pose un symbole. Depuis la liste armée, on enchaîne : le même tant qu'il en reste, puis le suivant. */
  async function place(what: Placed, x: number, y: number) {
    if (!plan) return;
    const index = plan.to_place.findIndex((e) => same(e.what, what));
    if (!(await run({ type: 'place', floor: plan.floor, what, x, y })) || !armed) return;
    const list = view.plans[0]?.to_place ?? [];
    armed = list.some((e) => same(e.what, what)) ? what : (list[Math.min(Math.max(index, 0), list.length - 1)]?.what ?? null);
  }

  const startPan = (e: PointerEvent) => { drag = { t: 'pan', x0: e.clientX, y0: e.clientY, cx: cam!.x, cy: cam!.y }; };

  async function down(e: PointerEvent) {
    if (!cam || !plan) return;
    if (e.button === 1 || (e.button === 0 && space)) { e.preventDefault(); startPan(e); return; }
    if (e.button !== 0) return;
    const p = at(e);
    if (armed) { await place(armed, grid(p.x), grid(p.y)); return; }
    if (tool === 'wall') {
      const s = snapWall(p, wallFrom, e.shiftKey);
      const from = wallFrom;
      if (!from) { wallFrom = s.p; hover = s.p; return; }
      // Un second clic au même endroit arrête la série.
      if (Math.hypot(s.p.x - from.x, s.p.y - from.y) < MIN_WALL) { wallFrom = null; return; }
      // Le mur suivant repart d'ici, sauf si celui-ci vient de rejoindre un coin : la pièce est fermée.
      if (await run({ type: 'add_wall', floor: plan.floor, x1: from.x, y1: from.y, x2: s.p.x, y2: s.p.y })) wallFrom = s.corner ? null : s.p;
    } else if (tool === 'room') {
      e.preventDefault();
      naming = { x: grid(p.x), y: grid(p.y), name: '' };
    } else {
      sel = null;
      startPan(e);
    }
  }

  /** Clic sur un élément du plan : on le choisit et on peut le glisser. Hors de l'outil « Sélectionner », le clic va au plan. */
  function pick(e: PointerEvent, t: 'item' | 'wall' | 'room', id: number, x = 0, y = 0) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    sel = { t, id };
    if (t === 'wall') return;
    const p = at(e);
    drag = { t, id, dx: x - p.x, dy: y - p.y, x, y, moved: false };
  }
  function grab(e: PointerEvent, c: P) {
    if (e.button !== 0) return;
    e.stopPropagation();
    drag = { t: 'corner', fx: c.x, fy: c.y, x: c.x, y: c.y, moved: false };
  }

  function move(e: PointerEvent) {
    if (!cam || !stage || released) return;
    if (drag?.t === 'pan') { cam = { ...cam, x: drag.cx - (e.clientX - drag.x0) / cam.k, y: drag.cy - (e.clientY - drag.y0) / cam.k }; return; }
    const p = at(e);
    if (drag?.t === 'list') {
      drag.sx = e.clientX; drag.sy = e.clientY;
      if (Math.hypot(e.clientX - drag.x0, e.clientY - drag.y0) > 6) drag.active = true;
    } else if (drag?.t === 'item' || drag?.t === 'room') {
      const x = grid(p.x + drag.dx), y = grid(p.y + drag.dy);
      if (x !== drag.x || y !== drag.y) { drag.x = x; drag.y = y; drag.moved = true; }
    } else if (drag?.t === 'corner') {
      const s = snapWall(p, null, true, { x: drag.fx, y: drag.fy }).p;
      drag.x = s.x; drag.y = s.y; drag.moved = s.x !== drag.fx || s.y !== drag.fy;
    }
    hover = !inside(e) ? null : tool === 'wall' && !armed ? snapWall(p, wallFrom, e.shiftKey).p : { x: grid(p.x), y: grid(p.y) };
  }

  async function up(e: PointerEvent) {
    const d = drag;
    if (!d || !plan || released) return;
    released = true;
    try {
      if (d.t === 'item' && d.moved) await run({ type: 'move_placement', placement: d.id, x: d.x, y: d.y });
      else if (d.t === 'room' && d.moved) await run({ type: 'move_room', room: d.id, x: d.x, y: d.y });
      else if (d.t === 'corner' && d.moved) await run({ type: 'move_corner', floor: plan.floor, x: d.fx, y: d.fy, to_x: d.x, to_y: d.y });
      else if (d.t === 'list' && d.active) {
        skipClick = true;
        setTimeout(() => (skipClick = false));
        if (inside(e)) { const p = at(e); await place(d.what, grid(p.x), grid(p.y)); }
      }
    } finally {
      drag = null;
      released = false;
    }
  }

  function arm(entry: ToPlace) {
    if (skipClick) return;
    armed = same(entry.what, armed) ? null : entry.what;
    tool = 'select'; wallFrom = null; naming = null; sel = null;
  }
  function choose(next: Tool) {
    tool = next; armed = null; wallFrom = null; naming = null;
    if (next !== 'select') sel = null;
  }

  async function commitName() {
    const n = naming;
    naming = null;
    if (n && n.name.trim() && plan) await run({ type: 'add_room', floor: plan.floor, name: n.name, x: n.x, y: n.y });
  }
  async function removeSelected() {
    const s = sel;
    if (!s) return;
    const command: Command = s.t === 'item' ? { type: 'remove_placement', placement: s.id } : s.t === 'wall' ? { type: 'remove_wall', wall: s.id } : { type: 'remove_room', room: s.id };
    if (await run(command)) sel = null;
  }
  function setLength(wall: number, text: string) {
    const cm = Math.round(parseFloat(text.replace(',', '.')) * 100);
    if (Number.isFinite(cm) && cm > 0) run({ type: 'set_wall_length', wall, length_cm: cm });
  }

  const typing = (e: KeyboardEvent) => /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName);
  function key(e: KeyboardEvent) {
    if (typing(e)) return;
    if (e.code === 'Space') space = true;
    else if (e.key === 'Escape') {
      if (wallFrom) wallFrom = null; else if (armed) armed = null; else if (tool !== 'select') tool = 'select'; else sel = null;
    } else if ((e.key === 'Delete' || e.key === 'Backspace') && sel) { e.preventDefault(); removeSelected(); }
    else if (e.shiftKey && e.code === 'Digit1') fit();
  }

  // Ce qui est glissé se dessine où il est tenu, avant que le cœur ne l'enregistre.
  const held = (t: 'item' | 'room', id: number, x: number, y: number): P => (drag && drag.t === t && drag.id === id && drag.moved ? { x: drag.x, y: drag.y } : { x, y });
  const end = (x: number, y: number): P => (drag?.t === 'corner' && drag.moved && x === drag.fx && y === drag.fy ? { x: drag.x, y: drag.y } : { x, y });
  const focus = (node: HTMLInputElement) => { node.focus(); };
  const TOOLS: Tool[] = ['select', 'wall', 'room'];
</script>

<svelte:window onkeydown={key} onkeyup={(e) => { if (e.code === 'Space') space = false; }} onpointermove={move} onpointerup={up} />

{#snippet measure(x1: number, y1: number, x2: number, y2: number, strong: boolean)}
  {@const len = Math.hypot(x2 - x1, y2 - y1)}
  {#if len >= MIN_WALL && cam}
    <!-- La mesure se lit à côté du mur, du côté gauche de son sens de tracé. -->
    {@const off = (plan?.wall_cm ?? 15) / 2 + px(10) + (Math.abs(y2 - y1) / len) * px(22)}
    {@const mx = (x1 + x2) / 2 + ((y2 - y1) / len) * off}
    {@const my = (y1 + y2) / 2 - ((x2 - x1) / len) * off}
    <text class="measure" class:strong x={mx} y={my + px(4)} font-size={px(12)} text-anchor="middle">{t('plan.metres', { value: metres(Math.round(len)) })}</text>
  {/if}
{/snippet}

<div class="wrap">
  <div class="bar">
    <div class="seg" role="group" aria-label={t('plan.tools')}>
      {#each TOOLS as name}
        <button class:on={tool === name && !armed} aria-pressed={tool === name && !armed} onclick={() => choose(name)}>{t('plan.tool.' + name)}</button>
      {/each}
    </div>
    {#if message}<span class="state err" role="alert"><i></i>{message}</span>{/if}
    <span class="spacer"></span>
    {#if plan}
      <span class="state" class:todo={plan.remaining > 0}><i></i>{plan.remaining > 0 ? t('plan.remaining', { n: plan.remaining }) : t('plan.allPlaced')}</span>
    {/if}
  </div>

  <div class="body">
    <aside class="list">
      <header>
        <h2>{t('plan.toPlace')}</h2>
        {#if plan?.to_place.length}<p>{t('plan.toPlaceSub')}</p>{/if}
      </header>
      {#if plan}
        <div class="rows">
          {#each plan.to_place as entry (entry.what.t + ('point' in entry.what ? entry.what.point : ''))}
            <button class="row" class:on={same(entry.what, armed)} aria-pressed={same(entry.what, armed)} onclick={() => arm(entry)}
              onpointerdown={(e) => { if (e.button === 0) drag = { t: 'list', what: entry.what, drawing: entry.drawing, x0: e.clientX, y0: e.clientY, sx: e.clientX, sy: e.clientY, active: false }; }}>
              <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html draw(entry.drawing)}</g></svg>
              <span class="what">{#if entry.label}<b>{entry.label}</b>{/if}{t(entry.name)}</span>
              {#if entry.total > 1}<span class="left">{t('plan.left', { n: entry.remaining, total: entry.total })}</span>{/if}
            </button>
          {:else}
            <p class="done"><i></i>{t('plan.allPlaced')}</p>
          {/each}
          {#if !view.document.circuits.some((c) => c.points.length)}<p class="note">{t('plan.nothing')}</p>{/if}
        </div>
      {/if}
    </aside>

    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="stage" class:draw={tool !== 'select' || !!armed} class:pan={drag?.t === 'pan' || space} bind:this={stage} bind:clientWidth={w} bind:clientHeight={h}
      use:wheel onpointerdown={down} onpointerleave={() => (hover = null)}>
      {#if plan && cam}
        {@const minor = cam.k * 50 >= 10 ? 50 : 100}
        <svg viewBox="{cam.x} {cam.y} {w / cam.k} {h / cam.k}" width={w} height={h} role="img" aria-label={t('dossier.plan')}>
          <defs>
            <pattern id="plan-minor" width={minor} height={minor} patternUnits="userSpaceOnUse"><path d="M{minor} 0 H0 V{minor}" class="g1" /></pattern>
            <pattern id="plan-major" width={minor * 5} height={minor * 5} patternUnits="userSpaceOnUse"><path d="M{minor * 5} 0 H0 V{minor * 5}" class="g2" /></pattern>
          </defs>
          <rect x="0" y="0" width={MAX} height={MAX} fill="#fff" />
          <rect x="0" y="0" width={MAX} height={MAX} fill="url(#plan-minor)" />
          <rect x="0" y="0" width={MAX} height={MAX} fill="url(#plan-major)" />
          <rect x="0" y="0" width={MAX} height={MAX} class="limit" />

          {#each plan.walls as wall (wall.id)}
            {@const a = end(wall.x1, wall.y1)}
            {@const b = end(wall.x2, wall.y2)}
            <line class="wall" class:on={sel?.t === 'wall' && sel.id === wall.id} x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(plan.wall_cm, px(2))} />
            <line class="hit" x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(plan.wall_cm, px(14))} onpointerdown={(e) => pick(e, 'wall', wall.id)} />
            {#if tool === 'wall' || (sel?.t === 'wall' && sel.id === wall.id) || drag?.t === 'corner'}
              {@render measure(a.x, a.y, b.x, b.y, sel?.t === 'wall' && sel.id === wall.id)}
            {/if}
          {/each}

          {#each plan.rooms as room (room.id)}
            {@const p = held('room', room.id, room.x, room.y)}
            <text class="room" class:on={sel?.t === 'room' && sel.id === room.id} x={p.x} y={p.y + px(5)} font-size={Math.max(22, px(13))} text-anchor="middle"
              onpointerdown={(e) => pick(e, 'room', room.id, room.x, room.y)}>{room.name}</text>
          {/each}

          {#each plan.items as item (item.id)}
            {@const p = held('item', item.id, item.x, item.y)}
            <g class="item" class:on={sel?.t === 'item' && sel.id === item.id} onpointerdown={(e) => pick(e, 'item', item.id, item.x, item.y)}>
              <rect class="halo" x={p.x - size / 2 - px(3)} y={p.y - size / 2 - px(3)} width={size + px(6)} height={size + px(6)} rx={px(4)} />
              <g class="sy" transform="translate({p.x - size / 2} {p.y - size / 2}) scale({size / 40})" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(item.drawing)}</g>
              {#if item.label}<text class="label" x={p.x + size * 0.42} y={p.y + size / 2} font-size={Math.max(18, px(12))}>{item.label}</text>{/if}
            </g>
          {/each}

          {#if selWall && tool === 'select'}
            {#each [{ x: selWall.x1, y: selWall.y1 }, { x: selWall.x2, y: selWall.y2 }] as c}
              {@const p = end(c.x, c.y)}
              <circle class="handle" cx={p.x} cy={p.y} r={px(6)} stroke-width={px(1.5)} onpointerdown={(e) => grab(e, c)} />
            {/each}
          {/if}

          {#if tool === 'wall' && !armed && hover}
            {#if wallFrom}
              <line class="rubber" x1={wallFrom.x} y1={wallFrom.y} x2={hover.x} y2={hover.y} stroke-width={Math.max(plan.wall_cm, px(2))} />
              {@render measure(wallFrom.x, wallFrom.y, hover.x, hover.y, true)}
            {/if}
            <circle class="dot" cx={hover.x} cy={hover.y} r={px(4)} />
          {/if}
          {#if armedEntry && hover && !drag}
            <g class="sy ghost" transform="translate({hover.x - size / 2} {hover.y - size / 2}) scale({size / 40})" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(armedEntry.drawing)}</g>
          {/if}
        </svg>

        {#if !plan.walls.length && !plan.items.length && !plan.rooms.length && !wallFrom && !armed}
          <div class="empty"><b>{t('plan.empty')}</b><span>{t('plan.emptyText')}</span></div>
        {/if}

        {#if naming}
          <input class="naming" style="left: {(naming.x - cam.x) * cam.k}px; top: {(naming.y - cam.y) * cam.k}px" aria-label={t('plan.roomName')} placeholder={t('plan.roomPlaceholder')}
            maxlength="60" bind:value={naming.name} use:focus onpointerdown={(e) => e.stopPropagation()} onblur={commitName}
            onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); else if (e.key === 'Escape') { naming = null; } }} />
        {/if}

        {#if selItem || selWall || selRoom}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="card" onpointerdown={(e) => e.stopPropagation()}>
            {#if selItem}
              <h2>{t(selItem.name)}{#if selItem.label}<span>{selItem.label}</span>{/if}</h2>
              <p>{t('plan.takeOffHelp')}</p>
              <button class="danger" onclick={removeSelected}>{t('plan.takeOff')}</button>
            {:else if selWall}
              <h2>{t('plan.wall')}</h2>
              {#key selWall.id + ':' + selWall.length_cm}
                <label>{t('plan.length')}
                  <input inputmode="decimal" value={metres(selWall.length_cm)} onchange={(e) => setLength(selWall.id, e.currentTarget.value)}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.lengthHelp')}</p>
              <button class="danger" onclick={removeSelected}>{t('plan.removeWall')}</button>
            {:else if selRoom}
              <h2>{t('plan.room')}</h2>
              {#key selRoom.id}
                <label>{t('plan.roomName')}
                  <input maxlength="60" value={selRoom.name} onchange={(e) => run({ type: 'rename_room', room: selRoom.id, name: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <button class="danger" onclick={removeSelected}>{t('plan.removeRoom')}</button>
            {/if}
          </div>
        {/if}
      {/if}
    </div>
  </div>

  <footer class="status">
    <span class="hint">{hint}</span>
    <div class="zoom" title={t('plan.help')}>
      <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={!cam} onclick={() => zoom(0.8)}>−</button>
      <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={!cam} onclick={() => zoom(1.25)}>+</button>
      <button title={t('plan.help')} disabled={!cam} onclick={fit}>{t('zoom.fit')}</button>
    </div>
  </footer>
</div>

{#if drag?.t === 'list' && drag.active}
  <div class="float" style="left: {drag.sx}px; top: {drag.sy}px"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html draw(drag.drawing)}</g></svg></div>
{/if}

<style>
  .wrap { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; min-height: 0; }
  /* Barre d'outils : les trois outils à gauche, l'état du plan à droite ; aucune action pleine sur cet écran. */
  .bar { display: flex; align-items: center; gap: 16px; min-height: 48px; padding: 6px 24px 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .spacer { flex: 1; }
  .seg { display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .seg button { min-height: 32px; padding: 0 12px; border: 0; border-radius: 0; background: transparent; font-size: 13px; color: var(--text-2); }
  .seg button + button { border-left: 1px solid var(--line); }
  .seg button:hover { background: var(--hover); }
  .seg button.on { background: var(--accent-bg); color: var(--accent); font-weight: 600; }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .state.todo i { background: #d97706; }
  .state.err i { background: var(--err); }

  .body { display: grid; grid-template-columns: 288px minmax(0, 1fr); min-height: 0; }
  .list { display: flex; flex-direction: column; min-height: 0; border-right: 1px solid var(--line); background: var(--panel); }
  .list header { padding: 16px 16px 12px; border-bottom: 1px solid var(--line); }
  .list h2 { margin: 0; font-size: 15px; font-weight: 650; }
  .list header p { margin: 4px 0 0; font-size: 13px; color: var(--muted); }
  .rows { flex: 1; min-height: 0; overflow: auto; padding: 8px; }
  .row { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 44px; padding: 4px 8px; border-color: transparent; background: transparent; font-size: 14px; font-weight: 400; text-align: left; touch-action: none; }
  .row:hover { background: var(--hover); }
  .row.on { background: var(--accent-bg); border-color: var(--accent); }
  .row svg { flex: none; width: 28px; height: 28px; }
  .row .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row .what b { margin-right: 8px; font-weight: 650; font-variant-numeric: tabular-nums; }
  .row .left { flex: none; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .done, .note { margin: 8px; font-size: 13px; color: var(--muted); }
  .done { display: flex; align-items: center; gap: 8px; color: var(--text-2); font-weight: 500; }
  .done i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }

  .stage { position: relative; min-height: 0; overflow: hidden; background: var(--paper); touch-action: none; user-select: none; }
  .stage.draw { cursor: crosshair; }
  .stage.pan, .stage.pan :global(*) { cursor: grabbing !important; }
  svg { display: block; }
  .g1 { fill: none; stroke: #eef0f3; stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .g2 { fill: none; stroke: #dfe3e9; stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .limit { fill: none; stroke: var(--line-strong); stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .wall { stroke: #1b2330; stroke-linecap: square; pointer-events: none; }
  .wall.on { stroke: var(--accent); }
  .hit { stroke: transparent; stroke-linecap: square; }
  .stage:not(.draw) .hit, .stage:not(.draw) .item, .stage:not(.draw) .room { cursor: pointer; }
  .rubber { stroke: var(--accent); stroke-linecap: square; opacity: .55; pointer-events: none; }
  .dot { fill: var(--accent); pointer-events: none; }
  .measure { fill: var(--muted); font-family: var(--font); font-variant-numeric: tabular-nums; pointer-events: none; paint-order: stroke; stroke: #fff; stroke-width: 3px; vector-effect: non-scaling-stroke; }
  .measure.strong { fill: var(--accent); font-weight: 600; }
  .room { fill: var(--text-2); font-family: var(--font); }
  .room.on { fill: var(--accent); font-weight: 600; }
  .sy { fill: none; stroke: #1b2330; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: #1b2330; }
  .sy :global(text) { fill: #1b2330; stroke: none; font-family: var(--font); }
  .row .sy, .float .sy { stroke: currentColor; stroke-width: 2; }
  .row .sy :global(.fill), .float .sy :global(.fill) { fill: currentColor; }
  .row .sy :global(text), .float .sy :global(text) { fill: currentColor; }
  .halo { fill: #fff; fill-opacity: .01; stroke: none; }
  .item.on .halo { fill: var(--accent-bg); fill-opacity: 1; stroke: var(--accent); stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .label { fill: #1b2330; font-family: var(--font); font-weight: 650; font-variant-numeric: tabular-nums; pointer-events: none; }
  .ghost { opacity: .45; pointer-events: none; }
  .handle { fill: #fff; stroke: var(--accent); cursor: move; }

  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; pointer-events: none; }
  .empty b { font-size: 15px; font-weight: 650; }
  .empty span { max-width: 420px; font-size: 13px; color: var(--muted); }
  .naming { position: absolute; width: 200px; min-height: 32px; transform: translate(-50%, -50%); font-size: 14px; }
  .card { position: absolute; top: 12px; right: 12px; width: 264px; padding: 16px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); }
  .card h2 { display: flex; align-items: baseline; gap: 8px; margin: 0 0 8px; font-size: 15px; font-weight: 650; }
  .card h2 span { font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .card p { margin: 8px 0; font-size: 13px; color: var(--muted); }
  .card label { display: block; margin: 8px 0; font-size: 13px; font-weight: 500; color: var(--muted); }
  .card input { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; color: var(--text); }
  .danger { min-height: 32px; margin-top: 4px; padding: 0 12px; font-size: 13px; color: var(--err); }

  .status { display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 48px; padding: 0 12px 0 16px; border-top: 1px solid var(--line); background: var(--panel); }
  .hint { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); }
  .zoom { flex: none; display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 13px; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--hover); }
  .float { position: fixed; z-index: 50; width: 40px; height: 40px; margin: -20px 0 0 -20px; pointer-events: none; color: var(--accent); }
</style>
