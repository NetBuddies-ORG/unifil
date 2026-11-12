<script lang="ts">
  // Étape « Plan » : la seconde vue du même modèle (docs/adr/0009-plan-de-position.md). La liste « À placer »,
  // les symboles, leurs repères et les mesures viennent du cœur (`View.plans`) ; ce composant ne garde que la
  // vue (déplacement, zoom) et le geste en cours, et n'envoie que des commandes.
  import { untrack } from 'svelte';
  import { t } from './i18n';
  import { drawings } from './symbols.svelte';
  import type { Command, Mount, OpeningKind, Placed, PlanOpening, Stroke, ToPlace, View } from './types';

  // `floorId` : le niveau affiché, lié à `App.svelte`, qui l'annonce au cœur avec l'écran (docs/adr/0015-vue-par-ecran.md).
  let { view, run, message, floorId = $bindable(null) }: { view: View; run: (command: Command) => Promise<boolean>; message: string; floorId?: number | null } = $props();

  /** Limites du cœur (`PLAN_MAX_CM`, `MIN_WALL_CM`) et pas de l'aimantation, en centimètres. */
  const MAX = 10_000, MIN_WALL = 10, GRID = 10;
  type P = { x: number; y: number };
  type Tool = 'select' | 'wall' | OpeningKind | 'stair' | 'room';
  /** Où un symbole se pose : son centre et son angle (degrés, sens horaire). */
  type Spot = P & { angle: number };
  /** Un emplacement d'ouverture sur un mur, pour l'aperçu : le cœur le recalcule à la commande. */
  type Slot = { wall: number; at: number; x1: number; y1: number; x2: number; y2: number };
  /** Largeur d'une nouvelle ouverture, pour l'aperçu seulement (`plan::default_width` décide). */
  const WIDTHS: Record<OpeningKind, number> = { door: 80, window: 120, garage: 240 };
  const isOpening = (name: Tool): name is OpeningKind => name in WIDTHS;

  // Le niveau affiché est un état de l'écran, pas du document : en changer n'est pas une commande. La liste va
  // du bas de la maison vers le haut, dans l'ordre des feuilles du dossier (docs/adr/0014-niveaux-du-plan.md).
  const floors = $derived(view.document.floors);
  const floorIndex = $derived(Math.max(0, floors.findIndex((f) => f.id === floorId)));
  const floor = $derived(floors[floorIndex]);
  // Le cœur n'envoie que le niveau annoncé : on le retrouve par son identifiant. Juste après un changement
  // d'onglet, la réponse n'est pas encore là et rien ne s'affiche, plutôt qu'un geste sur le mauvais niveau.
  const plan = $derived(view.plans?.find((p) => p.floor === floor?.id));
  /** La scène du niveau affiché, relue après une commande. */
  const current = () => view.plans.find((p) => p.floor === floor?.id);
  const floorName = (f: { name: string }) => f.name || t('floor.default');
  const PRESETS = ['cellar', 'ground', 'upstairs', 'attic', 'garage'];
  /** Ajout, renommage ou suppression en cours, dans la barre des niveaux : jamais de fenêtre par-dessus. */
  let panel = $state<{ t: 'add'; name: string; copy: boolean } | { t: 'rename'; name: string } | { t: 'remove' } | null>(null);
  /** Un nom qu'aucun niveau ne porte : « Étage », puis « Étage 2 ». */
  function unique(base: string) {
    const taken = new Set(floors.map((f) => floorName(f).toLocaleLowerCase()));
    let name = base;
    for (let n = 2; taken.has(name.toLocaleLowerCase()); n++) name = `${base} ${n}`;
    return name;
  }
  function show(id: number) {
    if (id === floorId) return;
    floorId = id;
    panel = null; sel = null; wallFrom = null; naming = null; hover = null; ghost = null; aim = null;
    cam = null;
  }
  async function addFloor(e: SubmitEvent) {
    e.preventDefault();
    if (panel?.t !== 'add' || !panel.name.trim() || !floor) return;
    const before = new Set(floors.map((f) => f.id));
    if (!(await run({ type: 'add_floor', name: panel.name, after: floor.id, walls_from: panel.copy ? floor.id : null }))) return;
    const added = view.document.floors.find((f) => !before.has(f.id));
    panel = null;
    if (added) show(added.id);
  }
  async function renameFloor(e: SubmitEvent) {
    e.preventDefault();
    if (panel?.t !== 'rename' || !panel.name.trim() || !floor) return;
    if (await run({ type: 'rename_floor', floor: floor.id, name: panel.name })) panel = null;
  }
  async function removeFloor() {
    if (!floor || floors.length < 2) return;
    // Un niveau vide part sans question ; sinon la barre dit d'abord ce qui part.
    if (panel?.t !== 'remove' && (floor.walls.length || floor.placements.length)) { panel = { t: 'remove' }; return; }
    const next = floors[floorIndex + 1] ?? floors[floorIndex - 1];
    if (await run({ type: 'remove_floor', floor: floor.id })) { floorId = null; show(next.id); panel = null; }
  }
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
  /** Où le symbole armé se poserait : collé au mur proche, sinon sur la grille. */
  let ghost = $state<Spot | null>(null);
  /** Où l'ouverture de l'outil en cours se poserait. */
  let aim = $state<Slot | null>(null);
  let sel = $state<{ t: 'item' | 'wall' | 'room' | 'opening' | 'stair'; id: number } | null>(null);
  let naming = $state<{ x: number; y: number; name: string } | null>(null);
  let space = $state(false);
  type Drag =
    | { t: 'pan'; x0: number; y0: number; cx: number; cy: number }
    | { t: 'item' | 'room' | 'stair'; id: number; dx: number; dy: number; x: number; y: number; angle: number; moved: boolean }
    | { t: 'opening'; id: number; width: number; slot: Slot | null; moved: boolean }
    | { t: 'corner'; fx: number; fy: number; x: number; y: number; moved: boolean }
    | { t: 'list'; what: Placed; drawing: string; mount: Mount | null; x0: number; y0: number; sx: number; sy: number; active: boolean };
  let drag = $state<Drag | null>(null);
  /** Le geste est relâché, la commande part : plus rien ne bouge jusqu'à la réponse. */
  let released = false;
  let skipClick = false;

  const selItem = $derived(sel?.t === 'item' ? plan?.items.find((i) => i.id === sel!.id) : undefined);
  const selWall = $derived(sel?.t === 'wall' ? plan?.walls.find((i) => i.id === sel!.id) : undefined);
  const selRoom = $derived(sel?.t === 'room' ? plan?.rooms.find((i) => i.id === sel!.id) : undefined);
  const selOpening = $derived(sel?.t === 'opening' ? plan?.openings.find((i) => i.id === sel!.id) : undefined);
  const selStair = $derived(sel?.t === 'stair' ? plan?.stairs.find((i) => i.id === sel!.id) : undefined);
  const armedEntry = $derived(plan?.to_place.find((e) => same(e.what, armed)));
  /** Taille d'un symbole : celle du cœur, sans jamais descendre sous 22 px à l'écran. */
  const size = $derived(plan && cam ? Math.max(plan.symbol_cm, 22 / cam.k) : 60);
  const px = (n: number) => n / (cam?.k ?? 1);
  const hint = $derived(armedEntry ? t('plan.hint.place', { name: [armedEntry.label, t(armedEntry.name)].filter(Boolean).join(' ') }) + (armedEntry.mount ? ' ' + t('plan.hint.stick') : '')
    : tool === 'wall' ? t(wallFrom ? 'plan.hint.wallNext' : 'plan.hint.wall') : tool === 'room' ? t('plan.hint.room')
    : isOpening(tool) ? t('plan.hint.opening', { name: t('plan.opening.' + tool) }) : tool === 'stair' ? t('plan.hint.stair') : t('plan.hint.select'));
  const path = (lines: Stroke[]) => lines.map((l) => 'M' + l.map((p) => p.join(' ')).join('L')).join('');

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

  /** Le mur le plus proche du point : où le point s'y projette (`along`, depuis le départ du mur) et de quel côté il est. */
  function nearest(p: P) {
    let best: { wall: { id: number; x1: number; y1: number }; ux: number; uy: number; len: number; along: number; d: number; side: number } | null = null;
    for (const wall of plan?.walls ?? []) {
      const dx = wall.x2 - wall.x1, dy = wall.y2 - wall.y1, len = Math.hypot(dx, dy);
      if (!len) continue;
      const ux = dx / len, uy = dy / len;
      const along = Math.max(0, Math.min(len, (p.x - wall.x1) * ux + (p.y - wall.y1) * uy));
      const rx = p.x - wall.x1 - ux * along, ry = p.y - wall.y1 - uy * along, d = Math.hypot(rx, ry);
      if (!best || d < best.d) best = { wall, ux, uy, len, along, d, side: rx * -uy + ry * ux < 0 ? -1 : 1 };
    }
    return best;
  }

  /** Colle un symbole au mur proche, dos au mur, du côté du pointeur ; loin d'un mur (ou avec Maj), il va sur la grille et garde `angle`. */
  function stick(p: P, mount: Mount | null, free: boolean, angle = 0): Spot {
    const near = mount && !free ? nearest(p) : null;
    if (!mount || !near || near.d > Math.max(50, 20 / cam!.k)) return { x: grid(p.x), y: grid(p.y), angle };
    const along = Math.round(near.along / 5) * 5, nx = -near.uy * near.side, ny = near.ux * near.side;
    const turn = Math.round((Math.atan2(-nx, ny) * 180) / Math.PI) + mount.turn;
    return {
      x: clamp(Math.round(near.wall.x1 + near.ux * along + nx * mount.offset_cm)),
      y: clamp(Math.round(near.wall.y1 + near.uy * along + ny * mount.offset_cm)),
      angle: ((turn % 360) + 360) % 360,
    };
  }

  /** Où une ouverture de cette largeur se poserait sur le mur proche du pointeur. */
  function slotAt(p: P, width: number): Slot | null {
    const near = nearest(p);
    if (!near || near.d > Math.max(60, 24 / cam!.k) || near.len < 30) return null;
    const len = Math.round(near.len), wide = Math.min(width, len);
    const at = Math.max(0, Math.min(len - wide, Math.round((near.along - wide / 2) / 5) * 5));
    const { wall, ux, uy } = near;
    return { wall: wall.id, at, x1: wall.x1 + ux * at, y1: wall.y1 + uy * at, x2: wall.x1 + ux * (at + wide), y2: wall.y1 + uy * (at + wide) };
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
  async function place(what: Placed, spot: Spot) {
    if (!plan) return;
    const index = plan.to_place.findIndex((e) => same(e.what, what));
    if (!(await run({ type: 'place', floor: plan.floor, what, x: spot.x, y: spot.y, angle: spot.angle })) || !armed) return;
    const list = current()?.to_place ?? [];
    armed = list.some((e) => same(e.what, what)) ? what : (list[Math.min(Math.max(index, 0), list.length - 1)]?.what ?? null);
  }

  const startPan = (e: PointerEvent) => { drag = { t: 'pan', x0: e.clientX, y0: e.clientY, cx: cam!.x, cy: cam!.y }; };

  async function down(e: PointerEvent) {
    if (!cam || !plan) return;
    if (e.button === 1 || (e.button === 0 && space)) { e.preventDefault(); startPan(e); return; }
    if (e.button !== 0) return;
    const p = at(e);
    if (armed) { await place(armed, stick(p, armedEntry?.mount ?? null, e.shiftKey)); return; }
    if (isOpening(tool)) {
      const s = slotAt(p, WIDTHS[tool]);
      if (s) await run({ type: 'add_opening', wall: s.wall, kind: tool, at: s.at });
    } else if (tool === 'stair') {
      // L'escalier posé est aussitôt choisi : sa taille et son sens se règlent dans la fiche.
      if (await run({ type: 'add_stair', floor: plan.floor, x: grid(p.x), y: grid(p.y) })) {
        const added = current()?.stairs.at(-1);
        tool = 'select';
        sel = added ? { t: 'stair', id: added.id } : null;
      }
    } else if (tool === 'wall') {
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
  function pick(e: PointerEvent, t: 'item' | 'wall' | 'room' | 'stair', id: number, x = 0, y = 0, angle = 0) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    sel = { t, id };
    if (t === 'wall') return;
    const p = at(e);
    drag = { t, id, dx: x - p.x, dy: y - p.y, x, y, angle, moved: false };
  }
  function pickOpening(e: PointerEvent, o: PlanOpening) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    sel = { t: 'opening', id: o.id };
    drag = { t: 'opening', id: o.id, width: o.width_cm, slot: null, moved: false };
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
    } else if (drag?.t === 'item') {
      const id = drag.id, mount = plan?.items.find((i) => i.id === id)?.mount ?? null;
      const s = stick({ x: p.x + drag.dx, y: p.y + drag.dy }, mount, e.shiftKey, drag.angle);
      if (s.x !== drag.x || s.y !== drag.y || s.angle !== drag.angle) { drag.x = s.x; drag.y = s.y; drag.angle = s.angle; drag.moved = true; }
    } else if (drag?.t === 'room' || drag?.t === 'stair') {
      const x = grid(p.x + drag.dx), y = grid(p.y + drag.dy);
      if (x !== drag.x || y !== drag.y) { drag.x = x; drag.y = y; drag.moved = true; }
    } else if (drag?.t === 'opening') {
      const s = slotAt(p, drag.width);
      if (s) { drag.slot = s; drag.moved = true; }
    } else if (drag?.t === 'corner') {
      const s = snapWall(p, null, true, { x: drag.fx, y: drag.fy }).p;
      drag.x = s.x; drag.y = s.y; drag.moved = s.x !== drag.fx || s.y !== drag.fy;
    }
    const on = inside(e);
    hover = !on ? null : tool === 'wall' && !armed ? snapWall(p, wallFrom, e.shiftKey).p : { x: grid(p.x), y: grid(p.y) };
    ghost = on && armedEntry ? stick(p, armedEntry.mount, e.shiftKey) : null;
    aim = on && !armed && isOpening(tool) ? slotAt(p, WIDTHS[tool]) : null;
  }

  async function up(e: PointerEvent) {
    const d = drag;
    if (!d || !plan || released) return;
    released = true;
    try {
      if (d.t === 'item' && d.moved) await run({ type: 'move_placement', placement: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'room' && d.moved) await run({ type: 'move_room', room: d.id, x: d.x, y: d.y });
      else if (d.t === 'stair' && d.moved) await run({ type: 'move_stair', stair: d.id, x: d.x, y: d.y });
      else if (d.t === 'opening' && d.moved && d.slot) await run({ type: 'move_opening', opening: d.id, wall: d.slot.wall, at: d.slot.at });
      else if (d.t === 'corner' && d.moved) await run({ type: 'move_corner', floor: plan.floor, x: d.fx, y: d.fy, to_x: d.x, to_y: d.y });
      else if (d.t === 'list' && d.active) {
        skipClick = true;
        setTimeout(() => (skipClick = false));
        if (inside(e)) await place(d.what, stick(at(e), d.mount, e.shiftKey));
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
    tool = next; armed = null; wallFrom = null; naming = null; aim = null; ghost = null;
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
    const command: Command = s.t === 'item' ? { type: 'remove_placement', placement: s.id } : s.t === 'wall' ? { type: 'remove_wall', wall: s.id }
      : s.t === 'opening' ? { type: 'remove_opening', opening: s.id } : s.t === 'stair' ? { type: 'remove_stair', stair: s.id } : { type: 'remove_room', room: s.id };
    if (await run(command)) sel = null;
  }
  const centimetres = (text: string) => Math.round(parseFloat(text.replace(',', '.')) * 100);
  function setWidth(opening: number, text: string) {
    const cm = centimetres(text);
    if (Number.isFinite(cm) && cm > 0) run({ type: 'set_opening_width', opening, width_cm: cm });
  }
  /** Change une mesure ou le sens de l'escalier choisi ; ce qui n'est pas donné reste. */
  function setStair(change: { width?: string; length?: string; turn?: boolean }) {
    const s = selStair;
    if (!s) return;
    const width_cm = change.width === undefined ? s.width_cm : centimetres(change.width), length_cm = change.length === undefined ? s.length_cm : centimetres(change.length);
    if (Number.isFinite(width_cm) && Number.isFinite(length_cm)) run({ type: 'set_stair', stair: s.id, width_cm, length_cm, angle: (s.angle + (change.turn ? 90 : 0)) % 360 });
  }
  function turnItem() {
    const i = selItem;
    if (i) run({ type: 'move_placement', placement: i.id, x: i.x, y: i.y, angle: (i.angle + 90) % 360 });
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
  const held = (t: 'item' | 'room' | 'stair', id: number, x: number, y: number, angle = 0): Spot => (drag && drag.t === t && drag.id === id && drag.moved ? { x: drag.x, y: drag.y, angle: drag.angle } : { x, y, angle });
  /** L'emplacement montré en aperçu : celui de l'outil, ou celui de l'ouverture qu'on glisse. */
  const slot = $derived(drag?.t === 'opening' ? (drag.moved ? drag.slot : null) : aim);
  const end = (x: number, y: number): P => (drag?.t === 'corner' && drag.moved && x === drag.fx && y === drag.fy ? { x: drag.x, y: drag.y } : { x, y });
  const focus = (node: HTMLInputElement) => { node.focus(); };
  const TOOLS: Tool[] = ['select', 'wall', 'door', 'window', 'garage', 'stair', 'room'];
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

  <div class="floors">
    <div class="tabs" role="tablist" aria-label={t('floor.levels')}>
      {#each floors as f (f.id)}
        <button role="tab" aria-selected={f.id === floor?.id} class:on={f.id === floor?.id} onclick={() => show(f.id)}>{floorName(f)}</button>
      {/each}
    </div>
    <button class="act" aria-expanded={panel?.t === 'add'} onclick={() => (panel = panel?.t === 'add' ? null : { t: 'add', name: unique(t('floor.preset.upstairs')), copy: false })}>+ {t('floor.add')}</button>
    <span class="spacer"></span>
    {#if floor}
      <button class="act" aria-expanded={panel?.t === 'rename'} onclick={() => (panel = panel?.t === 'rename' ? null : { t: 'rename', name: floorName(floor) })}>{t('floor.rename')}</button>
      {#if floors.length > 1}
        <button class="act" title={t('floor.downTitle')} disabled={floorIndex === 0} onclick={() => run({ type: 'move_floor', floor: floor.id, up: false })}>{t('floor.down')}</button>
        <button class="act" title={t('floor.upTitle')} disabled={floorIndex === floors.length - 1} onclick={() => run({ type: 'move_floor', floor: floor.id, up: true })}>{t('floor.up')}</button>
        <button class="act warn" onclick={removeFloor}>{t('floor.remove')}</button>
      {/if}
    {/if}
  </div>
  {#if panel?.t === 'add' && floor}
    <form class="panel" onsubmit={addFloor}>
      <div class="chips">
        {#each PRESETS as key}
          <button type="button" onclick={() => { if (panel?.t === 'add') panel.name = unique(t('floor.preset.' + key)); }}>{t('floor.preset.' + key)}</button>
        {/each}
      </div>
      <label>{t('floor.name')} <input bind:value={panel.name} maxlength="60" /></label>
      {#if floor.walls.length}
        <label class="check"><input type="checkbox" bind:checked={panel.copy} /> {t('floor.copyWalls', { name: floorName(floor) })}</label>
      {/if}
      <button class="primary" type="submit" disabled={!panel.name.trim()}>{t('floor.create')}</button>
      <button type="button" onclick={() => (panel = null)}>{t('floor.cancel')}</button>
    </form>
  {:else if panel?.t === 'rename'}
    <form class="panel" onsubmit={renameFloor}>
      <label>{t('floor.name')} <input bind:value={panel.name} maxlength="60" /></label>
      <button class="primary" type="submit" disabled={!panel.name.trim()}>{t('floor.renameOk')}</button>
      <button type="button" onclick={() => (panel = null)}>{t('floor.cancel')}</button>
    </form>
  {:else if panel?.t === 'remove' && floor && floors.length > 1}
    <div class="panel" role="alert">
      <span>{t('floor.removeAsk', { name: floorName(floor), walls: floor.walls.length, symbols: floor.placements.length })}</span>
      <button class="warn" onclick={removeFloor}>{t('floor.removeOk')}</button>
      <button onclick={() => (panel = null)}>{t('floor.cancel')}</button>
    </div>
  {/if}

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
              onpointerdown={(e) => { if (e.button === 0) drag = { t: 'list', what: entry.what, drawing: entry.drawing, mount: entry.mount, x0: e.clientX, y0: e.clientY, sx: e.clientX, sy: e.clientY, active: false }; }}>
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
      use:wheel onpointerdown={down} onpointerleave={() => { hover = null; ghost = null; aim = null; }}>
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

          <!-- Portes et fenêtres : le mur est effacé sur leur largeur, puis les traits du cœur sont dessinés. -->
          {#each plan.openings as o (o.id)}
            <g class="opening" class:on={sel?.t === 'opening' && sel.id === o.id} class:away={drag?.t === 'opening' && drag.id === o.id && drag.moved}>
              <line class="gap" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(plan.wall_cm, px(2)) + px(1)} />
              <path class="thin" d={path(o.lines)} />
              <line class="hit" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(plan.wall_cm, px(16))} style="stroke-linecap:butt" onpointerdown={(e) => pickOpening(e, o)} />
            </g>
          {/each}
          {#if slot}
            <line class="slot" x1={slot.x1} y1={slot.y1} x2={slot.x2} y2={slot.y2} stroke-width={Math.max(plan.wall_cm, px(4))} />
          {/if}

          {#each plan.stairs as stair (stair.id)}
            {@const p = held('stair', stair.id, stair.x, stair.y)}
            <g class="stair" class:on={sel?.t === 'stair' && sel.id === stair.id} transform="translate({p.x - stair.x} {p.y - stair.y})" onpointerdown={(e) => pick(e, 'stair', stair.id, stair.x, stair.y)}>
              <polygon points={stair.outline.map((c) => c.join(',')).join(' ')} />
              <path class="thin" d={path(stair.lines)} />
            </g>
          {/each}

          {#each plan.rooms as room (room.id)}
            {@const p = held('room', room.id, room.x, room.y)}
            <text class="room" class:on={sel?.t === 'room' && sel.id === room.id} x={p.x} y={p.y + px(5)} font-size={Math.max(22, px(13))} text-anchor="middle"
              onpointerdown={(e) => pick(e, 'room', room.id, room.x, room.y)}>{room.name}</text>
          {/each}

          {#each plan.items as item (item.id)}
            {@const p = held('item', item.id, item.x, item.y, item.angle)}
            <g class="item" class:on={sel?.t === 'item' && sel.id === item.id} onpointerdown={(e) => pick(e, 'item', item.id, item.x, item.y, item.angle)}>
              <rect class="halo" x={p.x - size / 2 - px(3)} y={p.y - size / 2 - px(3)} width={size + px(6)} height={size + px(6)} rx={px(4)} />
              <g class="sy" transform="translate({p.x - size / 2} {p.y - size / 2}) scale({size / 40}) rotate({p.angle} 20 20)" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(item.drawing)}</g>
              {#if item.label}<text class="label" x={p.x + size * item.label_at[0]} y={p.y + size * item.label_at[1] + Math.max(18, px(12)) * 0.35} font-size={Math.max(18, px(12))} text-anchor={item.label_anchor}>{item.label}</text>{/if}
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
          {#if armedEntry && ghost && !drag}
            <g class="sy ghost" transform="translate({ghost.x - size / 2} {ghost.y - size / 2}) scale({size / 40}) rotate({ghost.angle} 20 20)" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(armedEntry.drawing)}</g>
          {/if}
        </svg>

        {#if !plan.walls.length && !plan.items.length && !plan.rooms.length && !plan.stairs.length && !wallFrom && !armed}
          <div class="empty"><b>{t('plan.empty')}</b><span>{t('plan.emptyText')}</span></div>
        {/if}

        {#if naming}
          <input class="naming" style="left: {(naming.x - cam.x) * cam.k}px; top: {(naming.y - cam.y) * cam.k}px" aria-label={t('plan.roomName')} placeholder={t('plan.roomPlaceholder')}
            maxlength="60" bind:value={naming.name} use:focus onpointerdown={(e) => e.stopPropagation()} onblur={commitName}
            onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); else if (e.key === 'Escape') { naming = null; } }} />
        {/if}

        {#if selItem || selWall || selRoom || selOpening || selStair}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="card" onpointerdown={(e) => e.stopPropagation()}>
            {#if selItem}
              <h2>{t(selItem.name)}{#if selItem.label}<span>{selItem.label}</span>{/if}</h2>
              <button class="plain" onclick={turnItem}>{t('plan.turn')}</button>
              <p>{t('plan.takeOffHelp')}</p>
              <button class="danger" onclick={removeSelected}>{t('plan.takeOff')}</button>
            {:else if selOpening}
              <h2>{t('plan.opening.' + selOpening.kind)}</h2>
              {#key selOpening.id + ':' + selOpening.width_cm}
                <label>{t('plan.width')}
                  <input inputmode="decimal" value={metres(selOpening.width_cm)} onchange={(e) => setWidth(selOpening.id, e.currentTarget.value)}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.openingHelp')}</p>
              {#if selOpening.kind === 'door'}<button class="plain" onclick={() => run({ type: 'flip_opening', opening: selOpening.id })}>{t('plan.flip')}</button>{/if}
              <button class="danger" onclick={removeSelected}>{t('plan.removeOpening')}</button>
            {:else if selStair}
              <h2>{t('plan.stair')}</h2>
              {#key selStair.id + ':' + selStair.width_cm + ':' + selStair.length_cm}
                <label>{t('plan.width')}
                  <input inputmode="decimal" value={metres(selStair.width_cm)} onchange={(e) => setStair({ width: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
                <label>{t('plan.stairLength')}
                  <input inputmode="decimal" value={metres(selStair.length_cm)} onchange={(e) => setStair({ length: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.stairHelp')}</p>
              <button class="plain" onclick={() => setStair({ turn: true })}>{t('plan.turn')}</button>
              <button class="danger" onclick={removeSelected}>{t('plan.removeStair')}</button>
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
  .wrap { display: flex; flex-direction: column; min-height: 0; }
  .wrap > .body { flex: 1; }
  /* Les niveaux : des onglets du bas de la maison vers le haut, puis les actions sur le niveau affiché. */
  .floors { display: flex; align-items: center; gap: 4px; min-height: 40px; padding: 0 24px 0 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .tabs { display: flex; align-self: stretch; gap: 4px; min-width: 0; overflow-x: auto; }
  .tabs button { min-height: 40px; padding: 0 12px; white-space: nowrap; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; font-size: 13px; color: var(--text-2); }
  .tabs button:hover { background: var(--hover); }
  .tabs button.on { border-bottom-color: var(--accent); color: var(--text); font-weight: 600; }
  .act { min-height: 28px; padding: 0 8px; white-space: nowrap; border: 0; background: transparent; font-size: 13px; color: var(--accent); }
  .act:hover:not(:disabled) { background: var(--hover); }
  .act:disabled { color: var(--muted); }
  .act.warn, .panel .warn { color: var(--err); }
  .panel { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 8px 24px 8px 12px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 13px; }
  .panel label { display: inline-flex; align-items: center; gap: 8px; color: var(--text-2); }
  .panel input:not([type]) { min-height: 32px; width: 200px; }
  .panel button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  /* Barre d'outils : les trois outils à gauche, l'état du plan à droite ; aucune action pleine sur cet écran. */
  .bar { display: flex; align-items: center; gap: 16px; min-height: 48px; padding: 6px 24px 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .spacer { flex: 1; }
  .seg { display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .seg button { min-height: 32px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 0; background: transparent; font-size: 13px; color: var(--text-2); }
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
  .stage:not(.draw) .hit, .stage:not(.draw) .item, .stage:not(.draw) .room, .stage:not(.draw) .stair { cursor: pointer; }
  .gap { stroke: #fff; pointer-events: none; }
  .thin { fill: none; stroke: #1b2330; stroke-width: 1.5px; stroke-linecap: round; stroke-linejoin: round; vector-effect: non-scaling-stroke; pointer-events: none; }
  .opening.on .thin, .stair.on .thin { stroke: var(--accent); }
  .opening.away { opacity: .3; }
  .slot { stroke: var(--accent); opacity: .55; pointer-events: none; }
  .stair polygon { fill: #fff; stroke: none; }
  .stair.on polygon { fill: var(--accent-bg); }
  .plain { display: block; min-height: 32px; margin: 4px 0 8px; padding: 0 12px; font-size: 13px; }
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
