<script lang="ts">
  // Étape « Plan » : la seconde vue du même modèle (docs/adr/0009-plan-de-position.md). La liste « À placer »,
  // les symboles, leurs repères et les mesures viennent du cœur (`View.plans`) ; ce composant ne garde que la
  // vue (déplacement, zoom) et le geste en cours, et n'envoie que des commandes.
  import { untrack } from 'svelte';
  import { t } from './i18n';
  import { drawings } from './symbols.svelte';
  import { planListOpen, recentKinds, setPlanListOpen } from './prefs';
  import { FileError } from './bridge';
  import { shrink } from './picture';
  import { placedIs, placedKey, placedTarget } from './cross';
  import type { Command, WallKind, FurnitureChoice, Mount, OpeningKind, Placed, PlanOpening, StairShape, Stroke, Target, ToPlace, View } from './types';

  // `floorId` : le niveau affiché, lié à `App.svelte`, qui l'annonce au cœur avec l'écran (docs/adr/0015-vue-par-ecran.md).
  // `background` : met une image sous un niveau (requête `background`) ; `picture` : l'adresse `data:` d'une image gardée.
  // Sélection croisée : `selected` est l'élément choisi des deux étapes, tenu par `App.svelte` ; `onselect` le change,
  // `onshow` ouvre le schéma sur lui. `arrive` : ce qu'on prend dans « À placer » en arrivant (`onplaced` une fois pris).
  // `onadded` : un point vient d'être ajouté depuis le plan (« utilisés récemment », partagé avec l'étape Installation).
  // `image` : pose une image imprimée sur le plan (requête `image`, format 20).
  let { view, run, message, floorId = $bindable(null), background, image, picture, selected, onselect, onshow, arrive, onplaced, onadded }: {
    view: View; run: (command: Command) => Promise<boolean>; message: string; floorId?: number | null;
    background: (floor: number, data: string) => Promise<boolean>; image: (floor: number, data: string, x: number, y: number) => Promise<boolean>;
    picture: (key: string) => Promise<string>;
    selected: Target | null; onselect: (target: Target | null) => void; onshow: (target: Target) => void;
    arrive: Placed | null; onplaced: () => void; onadded: (kind: string) => void;
  } = $props();

  /** Limites du cœur (`PLAN_MAX_CM`, `MIN_WALL_CM`) et pas de l'aimantation, en centimètres. */
  const MAX = 10_000, MIN_WALL = 10, GRID = 10;
  type P = { x: number; y: number };
  type Tool = 'select' | 'wall' | 'partition' | OpeningKind | 'stair' | 'room' | 'furniture' | 'point' | 'calibrate' | 'adjust';
  /** Où un symbole se pose : son centre et son angle (degrés, sens horaire). */
  type Spot = P & { angle: number };
  /** Un emplacement d'ouverture sur un mur, pour l'aperçu : le cœur le recalcule à la commande. */
  type Slot = { wall: number; at: number; x1: number; y1: number; x2: number; y2: number };
  /** Largeur d'une nouvelle ouverture, pour l'aperçu seulement (`plan::default_width` décide). */
  const WIDTHS: Record<OpeningKind, number> = { door: 80, window: 120, garage: 240 };
  const isOpening = (name: Tool): name is OpeningKind => name in WIDTHS;
  /** Deux outils pour les murs : un mur extérieur (30 cm) ou une cloison (10 cm), décidé par le cœur. */
  const WALL_TOOLS: Record<string, WallKind> = { wall: 'exterior', partition: 'partition' };
  const isWall = (name: Tool) => name in WALL_TOOLS;
  /** Épaisseur dessinée de chaque type, pour l'aperçu du mur en cours seulement. */
  const THICKNESS: Record<WallKind, number> = { exterior: 30, partition: 10 };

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
    if (tool === 'calibrate' || tool === 'adjust') choose('select');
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
  const same = (a: Placed, b: Placed | null) => !!b && placedKey(a) === placedKey(b);
  const metres = (cm: number) => (cm / 100).toFixed(2).replace('.', ',');

  let stage = $state<HTMLDivElement>();
  let w = $state(0), h = $state(0);
  /** Coin haut gauche de la vue, en centimètres, et pixels par centimètre. */
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let tool = $state<Tool>('select');
  /** L'élément de la liste que le prochain clic pose sur le plan. */
  let armed = $state<Placed | null>(null);
  /** Le meuble que l'outil « furniture » pose. */
  let furnitureKey = $state<string | null>(null);

  // Ajouter un point depuis le plan : l'outil « point » pose à chaque clic un nouveau point du type `adding`, au bout
  // du circuit choisi (`add_point_on_plan`, une seule étape d'annulation). Une lampe arrive avec son interrupteur :
  // il est pris aussitôt (`armed`), puis l'outil revient à la lampe.
  let adding = $state<string | null>(null);
  /** Le circuit choisi dans la section ; celui d'un point choisi le remplace (voir l'effet plus bas). */
  let addCircuit = $state<number | null>(null);
  let addQuery = $state('');
  let recent = $state(recentKinds());
  const ADD_CATEGORIES = ['sockets', 'lighting', 'switches', 'kitchen', 'heating', 'energy', 'signal', 'other'];
  /** Les circuits qui reçoivent des points, dans l'ordre de leurs lettres : jamais le départ d'un sous-tableau. */
  const pointCircuits = $derived.by(() => {
    const feeds = new Set(view.document.boards.map((b) => b.feed));
    const letter = (id: number) => view.labels.circuits[String(id)] ?? '';
    return view.document.circuits.filter((c) => !feeds.has(c.id))
      .map((c) => ({ id: c.id, letter: letter(c.id), name: c.name }))
      .sort((a, b) => a.letter.length - b.letter.length || a.letter.localeCompare(b.letter));
  });
  const addTarget = $derived(pointCircuits.find((c) => c.id === addCircuit) ?? pointCircuits[0] ?? null);
  const circuitText = (c: { letter: string; name: string }) => (c.name.trim() ? t('plan.add.circuitOption', { letter: c.letter, name: c.name }) : t('plan.add.circuitUnnamed', { letter: c.letter }));
  const addNorm = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  const addHits = $derived(addQuery.trim() ? view.catalog.filter((k) => addNorm(t('kind.' + k.key)).includes(addNorm(addQuery.trim()))).map((k) => k.key) : []);
  const addRecent = $derived(recent.filter((key) => view.catalog.some((k) => k.key === key)));

  // Fond de plan (docs/adr/0018-fond-de-plan.md) : l'image, demandée une fois au cœur par sa clé ; masquée par niveau,
  // pour cette session seulement ; deux points et une longueur pour la mettre à l'échelle.
  const bg = $derived(plan?.background ?? null);
  let urls = $state<Record<string, string>>({});
  $effect(() => {
    const key = bg?.picture;
    // Une image introuvable laisse simplement le fond vide : le reste du plan se dessine.
    if (key && !(key in urls)) untrack(() => picture(key).then((u) => { if (u) urls = { ...urls, [key]: u }; }, () => undefined));
  });
  // Les images posées sur le plan (format 20), demandées de même, une fois chacune.
  $effect(() => {
    for (const key of plan?.images.map((i) => i.picture) ?? []) {
      if (!(key in urls)) untrack(() => picture(key).then((u) => { if (u) urls = { ...urls, [key]: u }; }, () => undefined));
    }
  });
  let imageInput = $state<HTMLInputElement>();
  /** Le centre de ce que l'écran montre, sur la grille : là où se pose une image ou une zone. */
  const middle = (): P => (cam ? { x: grid(cam.x + w / cam.k / 2), y: grid(cam.y + h / cam.k / 2) } : { x: MAX / 2, y: MAX / 2 });
  async function importImage(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file || !plan) return;
    localError = ''; reading = true;
    try {
      // Plus petite qu'un fond : elle est imprimée et voyage dans le PDF.
      const data = await shrink(file, 1600);
      const c = middle();
      if (await image(plan.floor, data, c.x, c.y)) {
        const added = current()?.images.at(-1);
        choose('select');
        sel = added ? { t: 'image', id: added.id } : null;
      }
    } catch (err) {
      localError = t('error.' + (err instanceof FileError ? err.code : 'picture_not_supported'));
    } finally {
      reading = false;
    }
  }
  async function addZone() {
    if (!plan) return;
    const c = middle();
    if (await run({ type: 'add_zone', floor: plan.floor, x: c.x, y: c.y })) {
      const added = current()?.zones.at(-1);
      choose('select');
      sel = added ? { t: 'zone', id: added.id } : null;
    }
  }
  let hidden = $state<number[]>([]);
  const bgHidden = $derived(!!floor && hidden.includes(floor.id));
  let gauge = $state<{ a: P; b: P | null; text: string } | null>(null);
  let fileInput = $state<HTMLInputElement>();
  let reading = $state(false);
  let localError = $state('');
  async function importPicture(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file || !plan) return;
    localError = ''; reading = true;
    try {
      const data = await shrink(file);
      // Aussitôt posée, l'image se met à l'échelle : c'est ce qui la rend utile.
      if (await background(plan.floor, data)) { hidden = hidden.filter((id) => id !== plan?.floor); chosen = 'background'; choose('calibrate'); }
    } catch (err) {
      localError = t('error.' + (err instanceof FileError ? err.code : 'picture_not_supported'));
    } finally {
      reading = false;
    }
  }
  function toggleBackground() {
    if (!floor) return;
    const id = floor.id;
    hidden = hidden.includes(id) ? hidden.filter((x) => x !== id) : [...hidden, id];
    if (tool === 'calibrate' || tool === 'adjust') choose('select');
  }
  async function commitMeasure(e: SubmitEvent) {
    e.preventDefault();
    const m = gauge;
    const cm = m ? centimetres(m.text) : NaN;
    if (!m?.b || !plan || !Number.isFinite(cm) || cm <= 0) return;
    if (await run({ type: 'scale_background', floor: plan.floor, x1: m.a.x, y1: m.a.y, x2: m.b.x, y2: m.b.y, length_cm: cm })) choose('select');
  }
  /** Redresse ou tourne le fond ; l'angle reste entre -180 et 180 degrés. */
  function setBackgroundAngle(angle: number) {
    if (!bg || !plan || !Number.isFinite(angle)) return;
    const a = ((((angle + 180) % 360) + 360) % 360) - 180;
    run({ type: 'place_background', floor: plan.floor, x: bg.x, y: bg.y, scale: bg.scale, angle: Math.round(a * 10) / 10 });
  }
  let wallFrom = $state<P | null>(null);
  /** Le pointeur sur le plan, aimanté. */
  let hover = $state<P | null>(null);
  /** Où le symbole armé se poserait : collé au mur proche, sinon sur la grille. */
  let ghost = $state<Spot | null>(null);
  /** Où l'ouverture de l'outil en cours se poserait. */
  let aim = $state<Slot | null>(null);
  let sel = $state<{ t: 'item' | 'wall' | 'room' | 'opening' | 'stair' | 'furniture' | 'image' | 'zone'; id: number } | null>(null);
  let naming = $state<{ x: number; y: number; name: string } | null>(null);
  let space = $state(false);
  type Drag =
    | { t: 'pan'; x0: number; y0: number; cx: number; cy: number }
    | { t: 'item' | 'room' | 'stair' | 'furniture' | 'image' | 'zone'; id: number; dx: number; dy: number; x: number; y: number; angle: number; moved: boolean }
    | { t: 'opening'; id: number; width: number; slot: Slot | null; moved: boolean }
    | { t: 'background'; x0: number; y0: number; bx: number; by: number; x: number; y: number; moved: boolean }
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
  const selFurniture = $derived(sel?.t === 'furniture' ? plan?.furniture.find((i) => i.id === sel!.id) : undefined);
  const selImage = $derived(sel?.t === 'image' ? plan?.images.find((i) => i.id === sel!.id) : undefined);
  const selZone = $derived(sel?.t === 'zone' ? plan?.zones.find((i) => i.id === sel!.id) : undefined);
  const armedEntry = $derived(plan?.to_place.find((e) => same(e.what, armed)));

  // Sélection croisée (docs/adr/0009-plan-de-position.md) : un point, un tableau, et une dérivation à télérupteur, dont
  // les boutons-poussoirs sont sur le plan (docs/adr/0025-telerupteur-et-boutons-poussoirs.md).
  const hasButtons = (branch: number) => view.document.circuits.some((c) => c.branches.some((b) => b.id === branch && b.buttons > 0));
  const target = $derived(selected && (selected.t === 'point' || selected.t === 'board' || (selected.t === 'branch' && hasButtons(selected.id))) ? selected : null);
  /** Les autres niveaux qui portent un symbole de l'élément choisi. */
  const elsewhere = $derived(target ? floors.filter((f) => f.id !== floor?.id && f.placements.some((p) => placedIs(p.what, target))) : []);
  const hereCount = $derived(target && plan ? plan.items.filter((i) => placedIs(i.what, target)).length : 0);
  /** Titre et repère de l'élément choisi, quand aucun de ses symboles n'est sur ce niveau ; nul s'il n'existe plus. */
  const targetInfo = $derived.by(() => {
    if (!target) return null;
    if (target.t === 'board') return view.document.boards.some((b) => b.id === target.id) ? { name: 'plan.board', label: view.labels.boards[String(target.id)] ?? '' } : null;
    if (target.t === 'branch') return hasButtons(target.id) ? { name: 'kind.control_pushbutton', label: view.labels.branches[String(target.id)] ?? '' } : null;
    const p = view.document.circuits.flatMap((c) => c.branches.flatMap((b) => b.items)).find((x) => x.id === target.id);
    return p ? { name: 'kind.' + p.kind, label: view.labels.points[String(target.id)] ?? '' } : null;
  });
  /** Sa ligne dans « À placer » (l'élément lui-même, pas les interrupteurs intermédiaires d'un va-et-vient), s'il n'est posé nulle part. */
  const targetEntry = $derived(target && plan ? plan.to_place.find((e) => e.what.t !== 'intermediate' && placedIs(e.what, target)) : undefined);
  /** Un symbole choisi sur le plan devient l'élément choisi de l'unifilaire ; tout autre choix le rend. */
  function share(item: number | null) {
    const what = item === null ? undefined : plan?.items.find((i) => i.id === item)?.what;
    onselect(what ? placedTarget(what) : null);
  }
  // En arrivant (ou en changeant de niveau) avec un point ou un tableau choisi, son premier symbole du niveau est choisi.
  $effect(() => {
    if (sel || !plan || armed || tool !== 'select' || !target) return;
    const first = plan.items.find((i) => placedIs(i.what, target));
    if (first) sel = { t: 'item', id: first.id };
  });
  // Un point choisi (sur le plan ou le schéma) propose son circuit pour le prochain ajout.
  $effect(() => {
    const want = target;
    if (want?.t !== 'point') return;
    untrack(() => {
      const c = view.document.circuits.find((x) => x.branches.some((b) => b.items.some((p) => p.id === want.id)));
      if (c && pointCircuits.some((x) => x.id === c.id)) addCircuit = c.id;
    });
  });
  // « Placer sur le plan » depuis l'unifilaire : l'élément est pris dans « À placer », prêt à poser d'un clic.
  $effect(() => {
    const want = arrive;
    if (!want || !plan) return;
    untrack(() => {
      if (plan!.to_place.some((e) => same(e.what, want))) { choose('select'); armed = want; chosen = 'place'; }
      onplaced();
    });
  });
  /** Taille d'un symbole : celle du cœur, sans jamais descendre sous 22 px à l'écran. */
  const size = $derived(plan && cam ? Math.max(plan.symbol_cm, 22 / cam.k) : 60);
  const px = (n: number) => n / (cam?.k ?? 1);
  const hint = $derived(armedEntry ? t('plan.hint.place', { name: [armedEntry.label, t(armedEntry.name)].filter(Boolean).join(' ') }) + (armedEntry.mount ? ' ' + t('plan.hint.stick') : '')
    : isWall(tool) ? t(wallFrom ? 'plan.hint.wallNext' : 'plan.hint.wall') : tool === 'room' ? t('plan.hint.room')
    : isOpening(tool) ? t('plan.hint.opening', { name: t('plan.opening.' + tool) }) : tool === 'stair' ? t('plan.hint.stair')
    : tool === 'furniture' && furnitureKey ? t('plan.hint.furniture', { name: t('furniture.' + furnitureKey) })
    : tool === 'point' && adding && addTarget ? t('plan.hint.add', { name: t('kind.' + adding), circuit: addTarget.letter }) + (plan?.kind_mounts[adding] ? ' ' + t('plan.hint.stick') : '')
    : tool === 'calibrate' ? t(!gauge ? 'plan.hint.calibrate1' : !gauge.b ? 'plan.hint.calibrate2' : 'plan.hint.calibrate3')
    : tool === 'adjust' ? t('plan.hint.adjust') : t('plan.hint.select'));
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
    let best: { wall: { id: number; x1: number; y1: number; thickness_cm: number }; ux: number; uy: number; len: number; along: number; d: number; side: number } | null = null;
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
      // `offset_cm` se compte depuis la face du mur, qui est à une demi-épaisseur de son axe.
      x: clamp(Math.round(near.wall.x1 + near.ux * along + nx * (near.wall.thickness_cm / 2 + mount.offset_cm))),
      y: clamp(Math.round(near.wall.y1 + near.uy * along + ny * (near.wall.thickness_cm / 2 + mount.offset_cm))),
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
    // L'interrupteur d'une lampe qu'on vient d'ajouter : une fois posé, l'outil revient à la lampe.
    if (tool === 'point') { armed = list.some((e) => same(e.what, what)) ? what : null; return; }
    armed = list.some((e) => same(e.what, what)) ? what : (list[Math.min(Math.max(index, 0), list.length - 1)]?.what ?? null);
  }

  /** Ajoute un point du type pris au bout du circuit choisi, posé ici ; il devient l'élément choisi des deux étapes. */
  async function addPoint(kind: string, spot: Spot) {
    const circuit = addTarget?.id;
    if (!plan || circuit === undefined) return;
    if (!(await run({ type: 'add_point_on_plan', circuit, kind, floor: plan.floor, x: spot.x, y: spot.y, angle: spot.angle }))) return;
    addCircuit = circuit;
    // « Utilisés récemment » ne se relit qu'à l'ouverture de la section : la liste ne bouge pas sous la main.
    onadded(kind);
    // Le point ajouté ouvre une nouvelle dérivation, la dernière du circuit ; une lampe y arrive après son interrupteur.
    const branch = view.document.circuits.find((c) => c.id === circuit)?.branches.at(-1);
    const added = branch?.items.at(-1);
    if (!branch || !added) return;
    onselect({ t: 'point', id: added.id });
    const before = branch.items.length > 1 ? branch.items[0] : null;
    const what: Placed | null = before ? { t: 'point', point: before.id } : null;
    if (what && current()?.to_place.some((e) => same(e.what, what))) armed = what;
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
    } else if (tool === 'calibrate') {
      // Deux points libres, au centimètre : on vise un trait du fond, pas la grille.
      const q = { x: Math.round(p.x), y: Math.round(p.y) };
      if (!gauge || gauge.b) gauge = { a: q, b: null, text: '' };
      else if (Math.hypot(q.x - gauge.a.x, q.y - gauge.a.y) >= MIN_WALL) gauge = { ...gauge, b: q };
    } else if (tool === 'adjust' && bg) {
      drag = { t: 'background', x0: p.x, y0: p.y, bx: bg.x, by: bg.y, x: bg.x, y: bg.y, moved: false };
    } else if (tool === 'point' && adding) {
      await addPoint(adding, stick(p, plan.kind_mounts[adding] ?? null, e.shiftKey));
    } else if (tool === 'furniture' && furnitureKey) {
      // Comme l'escalier : le meuble posé est aussitôt choisi, sa taille et son sens se règlent dans la fiche.
      if (await run({ type: 'add_furniture', floor: plan.floor, kind: furnitureKey, x: grid(p.x), y: grid(p.y) })) {
        const added = current()?.furniture.at(-1);
        choose('select');
        sel = added ? { t: 'furniture', id: added.id } : null;
      }
    } else if (isWall(tool)) {
      const s = snapWall(p, wallFrom, e.shiftKey);
      const from = wallFrom;
      if (!from) { wallFrom = s.p; hover = s.p; return; }
      // Un second clic au même endroit arrête la série.
      if (Math.hypot(s.p.x - from.x, s.p.y - from.y) < MIN_WALL) { wallFrom = null; return; }
      // Le mur suivant repart d'ici, sauf si celui-ci vient de rejoindre un coin : la pièce est fermée.
      if (await run({ type: 'add_wall', floor: plan.floor, x1: from.x, y1: from.y, x2: s.p.x, y2: s.p.y, kind: WALL_TOOLS[tool] })) wallFrom = s.corner ? null : s.p;
    } else if (tool === 'room') {
      e.preventDefault();
      naming = { x: grid(p.x), y: grid(p.y), name: '' };
    } else {
      sel = null;
      share(null);
      startPan(e);
    }
  }

  /** Clic sur un élément du plan : on le choisit et on peut le glisser. Hors de l'outil « Sélectionner », le clic va au plan. */
  function pick(e: PointerEvent, t: 'item' | 'wall' | 'room' | 'stair' | 'furniture' | 'image' | 'zone', id: number, x = 0, y = 0, angle = 0) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    sel = { t, id };
    share(t === 'item' ? id : null);
    if (t === 'wall') return;
    const p = at(e);
    drag = { t, id, dx: x - p.x, dy: y - p.y, x, y, angle, moved: false };
  }
  function pickOpening(e: PointerEvent, o: PlanOpening) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    sel = { t: 'opening', id: o.id };
    share(null);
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
    } else if (drag?.t === 'room' || drag?.t === 'stair' || drag?.t === 'furniture' || drag?.t === 'image' || drag?.t === 'zone') {
      const x = grid(p.x + drag.dx), y = grid(p.y + drag.dy);
      if (x !== drag.x || y !== drag.y) { drag.x = x; drag.y = y; drag.moved = true; }
    } else if (drag?.t === 'background') {
      drag.x = Math.round(drag.bx + p.x - drag.x0); drag.y = Math.round(drag.by + p.y - drag.y0); drag.moved = true;
    } else if (drag?.t === 'opening') {
      const s = slotAt(p, drag.width);
      if (s) { drag.slot = s; drag.moved = true; }
    } else if (drag?.t === 'corner') {
      const s = snapWall(p, null, true, { x: drag.fx, y: drag.fy }).p;
      drag.x = s.x; drag.y = s.y; drag.moved = s.x !== drag.fx || s.y !== drag.fy;
    }
    const on = inside(e);
    hover = !on ? null : isWall(tool) && !armed ? snapWall(p, wallFrom, e.shiftKey).p : { x: grid(p.x), y: grid(p.y) };
    ghost = !on ? null : armedEntry ? stick(p, armedEntry.mount, e.shiftKey)
      : tool === 'point' && adding && plan ? stick(p, plan.kind_mounts[adding] ?? null, e.shiftKey) : null;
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
      else if (d.t === 'furniture' && d.moved) await run({ type: 'move_furniture', furniture: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'image' && d.moved) await run({ type: 'move_image', image: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'zone' && d.moved) await run({ type: 'move_zone', zone: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'background' && d.moved && bg) await run({ type: 'place_background', floor: plan.floor, x: d.x, y: d.y, scale: bg.scale, angle: bg.angle });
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
    if (chosen === null) chosen = open;
    armed = same(entry.what, armed) ? null : entry.what;
    tool = 'select'; adding = null; wallFrom = null; naming = null; sel = null;
    share(null);
  }
  function choose(next: Tool, key: string | null = null) {
    // La section ouverte d'office ne change plus sous la main dès qu'on prend un outil (sinon tracer le premier mur
    // refermait « Murs et pièces » au profit de « À placer »).
    if (chosen === null) chosen = open;
    tool = next; furnitureKey = next === 'furniture' ? key : null; adding = next === 'point' ? key : null; gauge = null; armed = null; wallFrom = null; naming = null; aim = null; ghost = null;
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
      : s.t === 'opening' ? { type: 'remove_opening', opening: s.id } : s.t === 'stair' ? { type: 'remove_stair', stair: s.id }
      : s.t === 'furniture' ? { type: 'remove_furniture', furniture: s.id } : s.t === 'image' ? { type: 'remove_image', image: s.id }
      : s.t === 'zone' ? { type: 'remove_zone', zone: s.id } : { type: 'remove_room', room: s.id };
    if (await run(command)) { sel = null; if (s.t === 'item') share(null); }
  }
  const centimetres = (text: string) => Math.round(parseFloat(text.replace(',', '.')) * 100);
  function setWidth(opening: number, text: string) {
    const cm = centimetres(text);
    if (Number.isFinite(cm) && cm > 0) run({ type: 'set_opening_width', opening, width_cm: cm });
  }
  /** Change une mesure ou le sens de l'escalier choisi ; ce qui n'est pas donné reste. */
  function setStair(change: { width?: string; length?: string; length2?: string; turn?: boolean; mirror?: boolean }) {
    const s = selStair;
    if (!s) return;
    const cm = (text: string | undefined, now: number) => (text === undefined ? now : centimetres(text));
    const width_cm = cm(change.width, s.width_cm), length_cm = cm(change.length, s.length_cm), length2_cm = cm(change.length2, s.length2_cm);
    if ([width_cm, length_cm, length2_cm].every(Number.isFinite)) {
      run({ type: 'set_stair', stair: s.id, width_cm, length_cm, length2_cm, angle: (s.angle + (change.turn ? 90 : 0)) % 360, mirror: change.mirror ? !s.mirror : s.mirror });
    }
  }
  const SHAPES: StairShape[] = ['straight', 'quarter', 'spiral'];
  function setFurniture(change: { width?: string; depth?: string; turn?: boolean }) {
    const m = selFurniture;
    if (!m) return;
    if (change.turn) { run({ type: 'move_furniture', furniture: m.id, x: m.x, y: m.y, angle: (m.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? m.width_cm : centimetres(change.width), depth_cm = change.depth === undefined ? m.depth_cm : centimetres(change.depth);
    if (Number.isFinite(width_cm) && Number.isFinite(depth_cm)) run({ type: 'set_furniture_size', furniture: m.id, width_cm, depth_cm });
  }
  /** Change la largeur, le sens ou l'orientation de l'image choisie ; sa hauteur suit l'image. */
  function setImage(change: { width?: string; mirror?: boolean; turn?: boolean }) {
    const i = selImage;
    if (!i) return;
    if (change.turn) { run({ type: 'move_image', image: i.id, x: i.x, y: i.y, angle: (i.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? i.width_cm : centimetres(change.width);
    if (Number.isFinite(width_cm)) run({ type: 'set_image', image: i.id, width_cm, mirror: change.mirror ? !i.mirror : i.mirror });
  }
  function setZone(change: { width?: string; depth?: string; color?: string; turn?: boolean }) {
    const z = selZone;
    if (!z) return;
    if (change.turn) { run({ type: 'move_zone', zone: z.id, x: z.x, y: z.y, angle: (z.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? z.width_cm : centimetres(change.width), depth_cm = change.depth === undefined ? z.depth_cm : centimetres(change.depth);
    if (Number.isFinite(width_cm) && Number.isFinite(depth_cm)) run({ type: 'set_zone', zone: z.id, width_cm, depth_cm, color: change.color ?? z.color });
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
      if (gauge) gauge = null; else if (wallFrom) wallFrom = null; else if (armed) armed = null; else if (tool !== 'select') choose('select'); else { sel = null; share(null); }
    } else if ((e.key === 'Delete' || e.key === 'Backspace') && sel) { e.preventDefault(); removeSelected(); }
    else if (e.shiftKey && e.code === 'Digit1') fit();
  }

  // Ce qui est glissé se dessine où il est tenu, avant que le cœur ne l'enregistre.
  const held = (t: 'item' | 'room' | 'stair' | 'furniture' | 'image' | 'zone', id: number, x: number, y: number, angle = 0): Spot => (drag && drag.t === t && drag.id === id && drag.moved ? { x: drag.x, y: drag.y, angle: drag.angle } : { x, y, angle });
  /** L'emplacement montré en aperçu : celui de l'outil, ou celui de l'ouverture qu'on glisse. */
  const slot = $derived(drag?.t === 'opening' ? (drag.moved ? drag.slot : null) : aim);
  const end = (x: number, y: number): P => (drag?.t === 'corner' && drag.moved && x === drag.fx && y === drag.fy ? { x: drag.x, y: drag.y } : { x, y });
  const focus = (node: HTMLInputElement) => { node.focus(); };

  // Colonne de gauche, comme la bibliothèque de l'étape Installation : des sections repliables, une seule
  // ouverte à la fois. Un clic sur une ligne prend l'outil ou l'élément ; « Sélectionner » est l'état par défaut.
  type Group = 'place' | 'add' | 'background' | 'build' | 'openings' | 'furniture' | 'extras';
  const GROUPS: { key: Exclude<Group, 'place'>; tools: Tool[] }[] = [
    { key: 'build', tools: ['wall', 'partition', 'stair', 'room'] },
    { key: 'openings', tools: ['door', 'window', 'garage'] },
  ];
  let listOpen = $state(planListOpen());
  /** La section ouverte ; `null` : celle qui sert d'abord (les murs d'un niveau vide, sinon « À placer »). */
  let chosen = $state<Group | '' | null>(null);
  const open = $derived(chosen ?? (floor && !floor.walls.length && !floor.placements.length ? 'build' : 'place'));
  const toggle = (g: Group) => { chosen = open === g ? '' : g; if (chosen === 'add') recent = recentKinds(); };
  /** Reprendre l'outil déjà pris revient à « Sélectionner », comme Échap. */
  const pickTool = (name: Tool) => choose(tool === name && !armed ? 'select' : name);
  const pickFurniture = (c: FurnitureChoice) => (tool === 'furniture' && furnitureKey === c.key ? choose('select') : choose('furniture', c.key));
  const pickKind = (key: string) => (tool === 'point' && adding === key && !armed ? choose('select') : choose('point', key));
  const fold = (value: boolean) => { listOpen = value; setPlanListOpen(value); };
</script>

{#snippet bgIcon(name: 'import' | 'calibrate' | 'adjust' | 'hide' | 'remove')}
  <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">
    {#if name === 'import'}
      <rect x="6" y="8" width="28" height="24" rx="2" /><path d="M6 27l9-9 7 7 4-4 8 8" /><circle cx="27" cy="15" r="2.5" />
    {:else if name === 'calibrate'}
      <path d="M5 26l9-12 21 0M5 26h30" /><path d="M10 26v-4M15 26v-3M20 26v-4M25 26v-3M30 26v-4" />
    {:else if name === 'adjust'}
      <path d="M20 5v30M5 20h30M20 5l-4 4M20 5l4 4M20 35l-4-4M20 35l4-4M5 20l4-4M5 20l4 4M35 20l-4-4M35 20l-4 4" />
    {:else if name === 'hide'}
      <path d="M4 20c5-8 11-11 16-11s11 3 16 11c-5 8-11 11-16 11S9 28 4 20z" /><circle cx="20" cy="20" r="5" />
    {:else}
      <path d="M10 12h20M16 12V8h8v4M12 12l2 20h12l2-20" />
    {/if}
  </g></svg>
{/snippet}

<!-- Dessins des outils : des images d'interface écrites ici, pas des symboles du dossier (ceux-ci viennent du cœur). -->
{#snippet icon(name: Tool)}
  <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">
    {#if name === 'wall'}
      <rect x="5" y="13" width="30" height="14" /><path d="M10 27l14-14M17 27l14-14M24 27l11-11M5 22l9-9" />
    {:else if name === 'partition'}
      <rect x="5" y="17.5" width="30" height="5" />
    {:else if name === 'stair'}
      <rect x="9" y="5" width="22" height="30" /><path d="M9 11h22M9 17h22M9 23h22M9 29h22" />
    {:else if name === 'room'}
      <path d="M5 5h30v30H5z" stroke-dasharray="3 3" /><text x="20" y="25" font-size="13" font-weight="600" text-anchor="middle">Aa</text>
    {:else if name === 'door'}
      <path d="M3 32h8M29 32h8M11 32V12" /><path d="M11 12a20 20 0 0 1 18 20" />
    {:else if name === 'window'}
      <path d="M3 20h6M31 20h6M9 20h22" /><rect x="9" y="15" width="22" height="10" />
    {:else if name === 'garage'}
      <path d="M2 30h4M34 30h4" /><rect x="6" y="26" width="28" height="8" /><path d="M6 10h28" stroke-dasharray="3 3" />
    {/if}
  </g></svg>
{/snippet}

<svelte:window onkeydown={key} onkeyup={(e) => { if (e.code === 'Space') space = false; }} onpointermove={move} onpointerup={up} />

<!-- Les autres niveaux où l'élément choisi a un symbole : un clic y mène. -->
{#snippet alsoOn(lead: string)}
  {#if elsewhere.length}
    <p class="also">{lead}{#each elsewhere as f (f.id)}<button class="link" onclick={() => show(f.id)}>{floorName(f)}</button>{/each}</p>
  {/if}
{/snippet}

{#snippet measure(x1: number, y1: number, x2: number, y2: number, strong: boolean, thick: number)}
  {@const len = Math.hypot(x2 - x1, y2 - y1)}
  {#if len >= MIN_WALL && cam}
    <!-- La mesure se lit à côté du mur, du côté gauche de son sens de tracé. -->
    {@const off = thick / 2 + px(10) + (Math.abs(y2 - y1) / len) * px(22)}
    {@const mx = (x1 + x2) / 2 + ((y2 - y1) / len) * off}
    {@const my = (y1 + y2) / 2 - ((x2 - x1) / len) * off}
    <text class="measure" class:strong x={mx} y={my + px(4)} font-size={px(12)} text-anchor="middle">{t('plan.metres', { value: metres(Math.round(len)) })}</text>
  {/if}
{/snippet}

<div class="wrap">
  <!-- Une seule barre, comme la bascule « Schéma / Liste des circuits » de l'étape Installation : les niveaux,
       du bas de la maison vers le haut (docs/adr/0014-niveaux-du-plan.md), puis les actions sur le niveau affiché. -->
  <div class="bar">
    <div class="seg" role="tablist" aria-label={t('floor.levels')}>
      {#each floors as f (f.id)}
        <button role="tab" aria-selected={f.id === floor?.id} class:on={f.id === floor?.id} onclick={() => show(f.id)}>{floorName(f)}</button>
      {/each}
    </div>
    <button class="act" aria-expanded={panel?.t === 'add'} onclick={() => (panel = panel?.t === 'add' ? null : { t: 'add', name: unique(t('floor.preset.upstairs')), copy: false })}>+ {t('floor.add')}</button>
    {#if message || localError}<span class="state err" role="alert"><i></i>{localError || message}</span>{/if}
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
    {#if listOpen}
      <aside class="list">
        <div class="head">
          <div class="title">
            <h2>{t('plan.lib.title')}</h2>
            <button class="quiet fold" title={t('plan.lib.hide')} aria-label={t('plan.lib.hide')} onclick={() => fold(false)}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
            </button>
          </div>
          <p class="hint">{t('plan.lib.hint')}</p>
        </div>
        <div class="rows">
          <section>
            <button class="cat" class:open={open === 'place'} aria-expanded={open === 'place'} onclick={() => toggle('place')}>
              <svg class="chev" class:open={open === 'place'} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.toPlace')}<span class="count">{plan?.to_place.length ?? 0}</span>
            </button>
            {#if open === 'place' && plan}
              {#each plan.to_place as entry (placedKey(entry.what))}
                <button class="row" class:on={same(entry.what, armed)} aria-pressed={same(entry.what, armed)} onclick={() => arm(entry)}
                  onpointerdown={(e) => { if (e.button === 0) drag = { t: 'list', what: entry.what, drawing: entry.drawing, mount: entry.mount, x0: e.clientX, y0: e.clientY, sx: e.clientX, sy: e.clientY, active: false }; }}>
                  <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html draw(entry.drawing)}</g></svg>
                  <span class="what">{#if entry.label}<b>{entry.label}</b>{/if}{t(entry.name)}{#if entry.note}<small class="rownote">{entry.note}</small>{/if}</span>
                  {#if entry.total > 1}<span class="left">{t('plan.left', { n: entry.remaining, total: entry.total })}</span>{/if}
                </button>
              {:else}
                <p class="done"><i></i>{t('plan.allPlaced')}</p>
              {/each}
              {#if !view.document.circuits.some((c) => c.branches.length)}<p class="note">{t('plan.nothing')}</p>{/if}
            {/if}
          </section>
          <!-- Ajouter un point : le type, puis un clic sur le plan ; le circuit est choisi d'avance (docs/04-ux.md). -->
          <section>
            <button class="cat" class:open={open === 'add'} aria-expanded={open === 'add'} onclick={() => toggle('add')}>
              <svg class="chev" class:open={open === 'add'} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.group.add')}
            </button>
            {#if open === 'add'}
              {#if !addTarget}
                <p class="note">{t('plan.add.noCircuit')}</p>
              {:else}
                <p class="note">{t('plan.add.note')}</p>
                <label class="field">{t('plan.add.circuit')}
                  <select value={addTarget.id} onchange={(e) => (addCircuit = Number(e.currentTarget.value))}>
                    {#each pointCircuits as c (c.id)}<option value={c.id}>{circuitText(c)}</option>{/each}
                  </select>
                </label>
                <input class="field search" type="search" bind:value={addQuery} placeholder={t('library.search')} aria-label={t('library.search')} />
                {#snippet kindRow(key: string)}
                  {@const on = tool === 'point' && adding === key}
                  <button class="row tool" class:on aria-pressed={on} onclick={() => pickKind(key)}>
                    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html draw(key)}</g></svg>
                    <span class="what">{t('kind.' + key)}</span>
                  </button>
                {/snippet}
                {#if addQuery.trim()}
                  {#each addHits as key (key)}{@render kindRow(key)}{:else}<p class="note">{t('library.none')}</p>{/each}
                {:else}
                  {#if addRecent.length}
                    <h3>{t('pop.recent')}</h3>
                    {#each addRecent as key (key)}{@render kindRow(key)}{/each}
                  {/if}
                  {#each ADD_CATEGORIES as cat (cat)}
                    <h3>{t('category.' + cat)}</h3>
                    {#each view.catalog.filter((k) => k.category === cat) as k (k.key)}{@render kindRow(k.key)}{/each}
                  {/each}
                {/if}
              {/if}
            {/if}
          </section>
          <section>
            <button class="cat" class:open={open === 'background'} aria-expanded={open === 'background'} onclick={() => toggle('background')}>
              <svg class="chev" class:open={open === 'background'} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.group.background')}
            </button>
            {#if open === 'background'}
              <p class="note">{t('plan.bg.note')}</p>
              {#if !bg}
                <button class="row tool" disabled={reading} onclick={() => fileInput?.click()}>
                  {@render bgIcon('import')}<span class="what">{t(reading ? 'plan.bg.reading' : 'plan.bg.import')}</span>
                </button>
              {:else}
                <button class="row tool" class:on={tool === 'calibrate'} aria-pressed={tool === 'calibrate'} disabled={bgHidden} onclick={() => pickTool('calibrate')}>
                  {@render bgIcon('calibrate')}<span class="what">{t('plan.bg.calibrate')}</span>
                </button>
                <button class="row tool" class:on={tool === 'adjust'} aria-pressed={tool === 'adjust'} disabled={bgHidden} onclick={() => pickTool('adjust')}>
                  {@render bgIcon('adjust')}<span class="what">{t('plan.bg.adjust')}</span>
                </button>
                <button class="row tool" aria-pressed={bgHidden} onclick={toggleBackground}>
                  {@render bgIcon('hide')}<span class="what">{t(bgHidden ? 'plan.bg.show' : 'plan.bg.hide')}</span>
                </button>
                <button class="row tool" disabled={reading} onclick={() => fileInput?.click()}>
                  {@render bgIcon('import')}<span class="what">{t(reading ? 'plan.bg.reading' : 'plan.bg.replace')}</span>
                </button>
                <button class="row tool warn" onclick={() => { if (plan) { choose('select'); run({ type: 'remove_background', floor: plan.floor }); } }}>
                  {@render bgIcon('remove')}<span class="what">{t('plan.bg.remove')}</span>
                </button>
              {/if}
            {/if}
          </section>
          {#each GROUPS as g (g.key)}
            <section>
              <button class="cat" class:open={open === g.key} aria-expanded={open === g.key} onclick={() => toggle(g.key)}>
                <svg class="chev" class:open={open === g.key} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.group.' + g.key)}<span class="count">{g.tools.length}</span>
              </button>
              {#if open === g.key}
                {#each g.tools as name (name)}
                  <button class="row tool" class:on={tool === name && !armed} aria-pressed={tool === name && !armed} onclick={() => pickTool(name)}>
                    {@render icon(name)}
                    <span class="what">{t('plan.tool.' + name)}</span>
                  </button>
                {/each}
              {/if}
            </section>
          {/each}
          <section>
            <button class="cat" class:open={open === 'furniture'} aria-expanded={open === 'furniture'} onclick={() => toggle('furniture')}>
              <svg class="chev" class:open={open === 'furniture'} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.group.furniture')}<span class="count">{plan?.furniture_choices.length ?? 0}</span>
            </button>
            {#if open === 'furniture' && plan}
              {#each plan.furniture_choices as c (c.key)}
                {@const on = tool === 'furniture' && furnitureKey === c.key}
                <button class="row tool" class:on aria-pressed={on} onclick={() => pickFurniture(c)}>
                  <svg viewBox="0 0 40 40" aria-hidden="true"><path class="sy icon" d={path(c.icon)} /></svg>
                  <span class="what">{t('furniture.' + c.key)}</span>
                </button>
              {/each}
            {/if}
          </section>
          <!-- Images et zones colorées (format 20) : imprimées, contrairement au fond de plan. -->
          <section>
            <button class="cat" class:open={open === 'extras'} aria-expanded={open === 'extras'} onclick={() => toggle('extras')}>
              <svg class="chev" class:open={open === 'extras'} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('plan.group.extras')}
            </button>
            {#if open === 'extras'}
              <p class="note">{t('plan.extras.note')}</p>
              <button class="row tool" disabled={reading} onclick={() => imageInput?.click()}>
                {@render bgIcon('import')}<span class="what">{t(reading ? 'plan.bg.reading' : 'plan.image.add')}</span>
              </button>
              <button class="row tool" onclick={addZone}>
                <svg viewBox="0 0 40 40" aria-hidden="true"><rect class="zoneicon" x="7" y="10" width="26" height="20" rx="2" /></svg><span class="what">{t('plan.zone.add')}</span>
              </button>
            {/if}
          </section>
        </div>
      </aside>
    {:else}
      <aside class="list folded">
        <button class="unfold" title={t('plan.lib.show')} aria-label={t('plan.lib.show')} onclick={() => fold(true)}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg><span>{t('plan.lib.title')}</span>
        </button>
      </aside>
    {/if}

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

          <!-- Le fond de plan : pâle, sous tout le reste, jamais cliquable ; seul « Ajuster le fond » le déplace. -->
          {#if bg && urls[bg.picture] && !bgHidden}
            {@const bw = bg.width_px * bg.scale}
            {@const bh = bg.height_px * bg.scale}
            {@const cx = drag?.t === 'background' ? drag.x : bg.x}
            {@const cy = drag?.t === 'background' ? drag.y : bg.y}
            <image class="bg" class:adjusting={tool === 'adjust'} href={urls[bg.picture]} x={cx - bw / 2} y={cy - bh / 2} width={bw} height={bh}
              preserveAspectRatio="none" transform="rotate({bg.angle} {cx} {cy})" />
          {/if}

          <!-- Les images posées et les zones colorées (format 20), imprimées : sous les murs et les symboles. -->
          {#each plan.images as im (im.id)}
            {@const p = held('image', im.id, im.x, im.y, im.angle)}
            <g class="image" class:on={sel?.t === 'image' && sel.id === im.id} transform="translate({p.x} {p.y}) rotate({im.angle}) scale({im.mirror ? -1 : 1} 1)"
              onpointerdown={(e) => pick(e, 'image', im.id, im.x, im.y, im.angle)}>
              {#if urls[im.picture]}
                <image href={urls[im.picture]} x={-im.width_cm / 2} y={-im.height_cm / 2} width={im.width_cm} height={im.height_cm} preserveAspectRatio="none" />
              {/if}
              <rect class="frame" x={-im.width_cm / 2} y={-im.height_cm / 2} width={im.width_cm} height={im.height_cm} />
            </g>
          {/each}
          {#each plan.zones as z (z.id)}
            {@const p = held('zone', z.id, z.x, z.y, z.angle)}
            <polygon class="zone" class:on={sel?.t === 'zone' && sel.id === z.id} fill={z.fill} transform="translate({p.x - z.x} {p.y - z.y})"
              points={z.corners.map((c) => c.join(',')).join(' ')} onpointerdown={(e) => pick(e, 'zone', z.id, z.x, z.y, z.angle)} />
          {/each}

          <!-- Les meubles, en trait fin gris, sous tout le reste : de simples repères. -->
          {#each plan.furniture as m (m.id)}
            {@const p = held('furniture', m.id, m.x, m.y, m.angle)}
            {@const turn = p.angle - m.angle}
            <g class="furniture" class:on={sel?.t === 'furniture' && sel.id === m.id} transform="translate({p.x - m.x} {p.y - m.y}) rotate({turn} {m.x} {m.y})"
              onpointerdown={(e) => pick(e, 'furniture', m.id, m.x, m.y, m.angle)}>
              <polygon points={m.outline.map((c) => c.join(',')).join(' ')} />
              <path class="thin" d={path(m.lines)} />
            </g>
          {/each}

          {#each plan.walls as wall (wall.id)}
            {@const a = end(wall.x1, wall.y1)}
            {@const b = end(wall.x2, wall.y2)}
            <line class="wall" class:on={sel?.t === 'wall' && sel.id === wall.id} x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(wall.thickness_cm, px(2))} />
            <line class="hit" x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(wall.thickness_cm, px(14))} onpointerdown={(e) => pick(e, 'wall', wall.id)} />
            {#if isWall(tool) || (sel?.t === 'wall' && sel.id === wall.id) || drag?.t === 'corner'}
              {@render measure(a.x, a.y, b.x, b.y, sel?.t === 'wall' && sel.id === wall.id, wall.thickness_cm)}
            {/if}
          {/each}

          <!-- Portes et fenêtres : le mur est effacé sur leur largeur, puis les traits du cœur sont dessinés. -->
          {#each plan.openings as o (o.id)}
            <g class="opening" class:on={sel?.t === 'opening' && sel.id === o.id} class:away={drag?.t === 'opening' && drag.id === o.id && drag.moved}>
              <line class="gap" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(o.wall_cm, px(2)) + px(1)} />
              <path class="thin" d={path(o.lines)} />
              <!-- Le battant et son arc se cliquent aussi, pas seulement la largeur dans le mur. -->
              <path class="hit" d={path(o.lines)} fill="none" stroke-width={px(12)} onpointerdown={(e) => pickOpening(e, o)} />
              <line class="hit" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(o.wall_cm, px(16))} style="stroke-linecap:butt" onpointerdown={(e) => pickOpening(e, o)} />
            </g>
          {/each}
          {#if slot}
            <line class="slot" x1={slot.x1} y1={slot.y1} x2={slot.x2} y2={slot.y2} stroke-width={Math.max(plan.walls.find((w) => w.id === slot.wall)?.thickness_cm ?? plan.wall_cm, px(4))} />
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
            <g class="item" class:on={sel?.t === 'item' && sel.id === item.id} class:linked={placedIs(item.what, target)} onpointerdown={(e) => pick(e, 'item', item.id, item.x, item.y, item.angle)}>
              <rect class="halo" x={p.x - size / 2 - px(3)} y={p.y - size / 2 - px(3)} width={size + px(6)} height={size + px(6)} rx={px(4)} />
              <g class="sy" transform="translate({p.x - size / 2} {p.y - size / 2}) scale({size / 40}) rotate({p.angle} 20 20)" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(item.drawing)}</g>
              {#if item.label}<text class="label" x={p.x + size * item.label_at[0]} y={p.y + size * item.label_at[1] + Math.max(18, px(12)) * 0.35} font-size={Math.max(18, px(12))} text-anchor={item.label_anchor}>{item.label}</text>{/if}
              <!-- Le mot écrit sous un symbole emprunté à un autre élément (« spot » sous un point lumineux), comme sur la feuille. -->
              {#if item.mention}<text class="mention" x={p.x} y={p.y + size / 2 + Math.max(16, px(10))} font-size={Math.max(16, px(10))} text-anchor="middle">{t(item.mention)}</text>{/if}
              <!-- La note libre de l'élément (`Point.note`), en texte, sous le symbole, d'un trait discret ; sous la mention et sous le repère quand celui-ci est dessous. -->
              {#if item.note}<text class="notetext" x={p.x} y={p.y + size / 2 + Math.max(16, px(10)) * ((item.mention ? 2.1 : 1) + (item.label && item.label_at[1] > 0.2 ? 1.15 : 0))} font-size={Math.max(16, px(10))} text-anchor="middle">{item.note}</text>{/if}
            </g>
          {/each}

          {#if selWall && tool === 'select'}
            {#each [{ x: selWall.x1, y: selWall.y1 }, { x: selWall.x2, y: selWall.y2 }] as c}
              {@const p = end(c.x, c.y)}
              <circle class="handle" cx={p.x} cy={p.y} r={px(6)} stroke-width={px(1.5)} onpointerdown={(e) => grab(e, c)} />
            {/each}
          {/if}

          {#if isWall(tool) && !armed && hover}
            {@const thick = THICKNESS[WALL_TOOLS[tool]]}
            {#if wallFrom}
              <line class="rubber" x1={wallFrom.x} y1={wallFrom.y} x2={hover.x} y2={hover.y} stroke-width={Math.max(thick, px(2))} />
              {@render measure(wallFrom.x, wallFrom.y, hover.x, hover.y, true, thick)}
            {/if}
            <circle class="dot" cx={hover.x} cy={hover.y} r={px(4)} />
          {/if}
          {#if tool === 'calibrate' && gauge}
            {@const b = gauge.b ?? hover}
            {#if b}<line class="rubber gauge" x1={gauge.a.x} y1={gauge.a.y} x2={b.x} y2={b.y} stroke-width={px(3)} />{/if}
            <circle class="dot" cx={gauge.a.x} cy={gauge.a.y} r={px(5)} />
            {#if gauge.b}<circle class="dot" cx={gauge.b.x} cy={gauge.b.y} r={px(5)} />{/if}
          {/if}
          {#if ghost && !drag && (armedEntry || (tool === 'point' && adding))}
            <!-- Un nouveau point porte le dessin de son type (`symbols::name` : « socket » pour une prise neuve). -->
            <g class="sy ghost" transform="translate({ghost.x - size / 2} {ghost.y - size / 2}) scale({size / 40}) rotate({ghost.angle} 20 20)" style="stroke-width: {Math.max(1.6, (1.4 * 40) / (size * cam.k))}">{@html draw(armedEntry?.drawing ?? adding ?? '')}</g>
          {/if}
        </svg>

        {#if !plan.walls.length && !plan.items.length && !plan.rooms.length && !plan.stairs.length && !plan.furniture.length && !plan.images.length && !plan.zones.length && !(bg && !bgHidden) && !wallFrom && !armed && tool === 'select'}
          <!-- Un écran vide offre le bouton pour commencer (docs/04-ux.md, « Vide »). Dès qu'un outil est pris, il s'efface. -->
          <div class="empty">
            <b>{t('plan.empty')}</b><span>{t('plan.emptyText')}</span>
            <p>
              <button class="primary" onclick={() => { fold(true); chosen = 'build'; choose('wall'); }}>{t('plan.emptyWall')}</button>
              <button onclick={() => { fold(true); chosen = 'place'; }}>{t('plan.emptyPlace')}</button>
            </p>
          </div>
        {/if}

        {#if naming}
          <input class="naming" style="left: {(naming.x - cam.x) * cam.k}px; top: {(naming.y - cam.y) * cam.k}px" aria-label={t('plan.roomName')} placeholder={t('plan.roomPlaceholder')}
            maxlength="60" bind:value={naming.name} use:focus onpointerdown={(e) => e.stopPropagation()} onblur={commitName}
            onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); else if (e.key === 'Escape') { naming = null; } }} />
        {/if}

        {#if tool === 'calibrate' && gauge?.b}
          <form class="measurebox" style="left: {(gauge.b.x - cam.x) * cam.k}px; top: {(gauge.b.y - cam.y) * cam.k}px" onsubmit={commitMeasure}
            onpointerdown={(e) => e.stopPropagation()}>
            <label>{t('plan.bg.length')} <input inputmode="decimal" bind:value={gauge.text} use:focus placeholder="4,20" /></label>
            <button class="primary" type="submit">{t('plan.bg.lengthOk')}</button>
          </form>
        {/if}

        {#if tool === 'adjust' && bg}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="card" onpointerdown={(e) => e.stopPropagation()}>
            <h2>{t('plan.group.background')}</h2>
            {#key bg.angle}
              <label>{t('plan.bg.angle')}
                <input inputmode="decimal" value={String(bg.angle).replace('.', ',')} onchange={(e) => setBackgroundAngle(parseFloat(e.currentTarget.value.replace(',', '.')))}
                  onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
              </label>
            {/key}
            <p>{t('plan.bg.adjustHelp')}</p>
            <button class="plain" onclick={() => setBackgroundAngle(bg!.angle + 90)}>{t('plan.turn')}</button>
            <button class="plain" onclick={() => choose('select')}>{t('plan.bg.done')}</button>
          </div>
        {:else if selItem || selWall || selRoom || selOpening || selStair || selFurniture || selImage || selZone}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="card" onpointerdown={(e) => e.stopPropagation()}>
            {#if selItem}
              {@const of = placedTarget(selItem.what)}
              <h2>{t(selItem.name)}{#if selItem.label}<span>{selItem.label}</span>{/if}</h2>
              {#if selItem.note}<p class="itemnote">{selItem.note}</p>{/if}
              <button class="plain" onclick={() => onshow(of)}>{t('cross.showInSchema')}</button>
              {#if hereCount > 1}<p>{t('cross.hereN', { n: hereCount })}</p>{/if}
              {@render alsoOn(t('cross.alsoOn'))}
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
              {#if selOpening.kind === 'garage'}<p>{t('plan.garageHelp')}</p>{/if}
              {#if selOpening.kind !== 'window'}
                <div class="pair">
                  {#if selOpening.kind === 'door'}
                    <button class="plain" title={t('plan.flipHingeTitle')} onclick={() => run({ type: 'flip_opening', opening: selOpening.id, side: false })}>{t('plan.flipHinge')}</button>
                  {/if}
                  <button class="plain" title={t('plan.flipSideTitle')} onclick={() => run({ type: 'flip_opening', opening: selOpening.id, side: true })}>{t('plan.flipSide')}</button>
                </div>
              {/if}
              <button class="danger" onclick={removeSelected}>{t('plan.removeOpening')}</button>
            {:else if selStair}
              <h2>{t('plan.stair')}</h2>
              <div class="shapes" role="group" aria-label={t('plan.stairShape')}>
                {#each SHAPES as shape}
                  <button class:on={selStair.shape === shape} aria-pressed={selStair.shape === shape} onclick={() => { if (selStair && selStair.shape !== shape) run({ type: 'set_stair_shape', stair: selStair.id, shape }); }}>{t('plan.stairShape.' + shape)}</button>
                {/each}
              </div>
              {#key selStair.id + ':' + selStair.shape + ':' + selStair.width_cm + ':' + selStair.length_cm + ':' + selStair.length2_cm}
                <label>{t(selStair.shape === 'spiral' ? 'plan.diameter' : 'plan.width')}
                  <input inputmode="decimal" value={metres(selStair.width_cm)} onchange={(e) => setStair({ width: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
                {#if selStair.shape !== 'spiral'}
                  <label>{t(selStair.shape === 'quarter' ? 'plan.stairLength1' : 'plan.stairLength')}
                    <input inputmode="decimal" value={metres(selStair.length_cm)} onchange={(e) => setStair({ length: e.currentTarget.value })}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/if}
                {#if selStair.shape === 'quarter'}
                  <label>{t('plan.stairLength2')}
                    <input inputmode="decimal" value={metres(selStair.length2_cm)} onchange={(e) => setStair({ length2: e.currentTarget.value })}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/if}
              {/key}
              <p>{t('plan.stairHelp')}</p>
              <button class="plain" onclick={() => setStair({ turn: true })}>{t('plan.turn')}</button>
              {#if selStair.shape !== 'straight'}
                <button class="plain" onclick={() => setStair({ mirror: true })}>{t('plan.stairMirror.' + selStair.shape)}</button>
              {/if}
              <button class="danger" onclick={removeSelected}>{t('plan.removeStair')}</button>
            {:else if selFurniture}
              <h2>{t('furniture.' + selFurniture.kind)}</h2>
              {#key selFurniture.id + ':' + selFurniture.width_cm + ':' + selFurniture.depth_cm}
                <label>{t('plan.width')}
                  <input inputmode="decimal" value={metres(selFurniture.width_cm)} onchange={(e) => setFurniture({ width: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
                <label>{t('plan.depth')}
                  <input inputmode="decimal" value={metres(selFurniture.depth_cm)} onchange={(e) => setFurniture({ depth: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.furnitureHelp')}</p>
              <button class="plain" onclick={() => setFurniture({ turn: true })}>{t('plan.turn')}</button>
              <button class="danger" onclick={removeSelected}>{t('plan.removeFurniture')}</button>
            {:else if selImage}
              <h2>{t('plan.image')}</h2>
              {#key selImage.id + ':' + selImage.width_cm}
                <label>{t('plan.width')}
                  <input inputmode="decimal" value={metres(selImage.width_cm)} onchange={(e) => setImage({ width: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.imageHelp')}</p>
              <div class="pair">
                <button class="plain" onclick={() => setImage({ turn: true })}>{t('plan.turn')}</button>
                <button class="plain" aria-pressed={selImage.mirror} onclick={() => setImage({ mirror: true })}>{t('plan.mirror')}</button>
              </div>
              <button class="danger" onclick={removeSelected}>{t('plan.removeImage')}</button>
            {:else if selZone}
              <h2>{t('plan.zone')}</h2>
              <div class="swatches" role="group" aria-label={t('plan.zoneColor')}>
                {#each plan?.zone_colors ?? [] as [key, hex] (key)}
                  <button class:on={selZone.color === key} aria-pressed={selZone.color === key} title={t('plan.color.' + key)} aria-label={t('plan.color.' + key)}
                    onclick={() => setZone({ color: key })}><i style="background: {hex}"></i></button>
                {/each}
              </div>
              {#key selZone.id + ':' + selZone.width_cm + ':' + selZone.depth_cm}
                <label>{t('plan.width')}
                  <input inputmode="decimal" value={metres(selZone.width_cm)} onchange={(e) => setZone({ width: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
                <label>{t('plan.depth')}
                  <input inputmode="decimal" value={metres(selZone.depth_cm)} onchange={(e) => setZone({ depth: e.currentTarget.value })}
                    onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                </label>
              {/key}
              <p>{t('plan.zoneHelp')}</p>
              <button class="plain" onclick={() => setZone({ turn: true })}>{t('plan.turn')}</button>
              <button class="danger" onclick={removeSelected}>{t('plan.removeZone')}</button>
            {:else if selWall}
              <h2>{t('plan.wall')}</h2>
              <div class="shapes" role="group" aria-label={t('plan.wallKind')}>
                {#each Object.entries(WALL_TOOLS) as [toolName, kind]}
                  <button class:on={selWall.kind === kind} aria-pressed={selWall.kind === kind} onclick={() => { if (selWall && selWall.kind !== kind) run({ type: 'set_wall_kind', wall: selWall.id, kind }); }}>{t('plan.tool.' + toolName)}</button>
                {/each}
              </div>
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
        {:else if target && targetInfo && !sel && !armed && tool === 'select'}
          <!-- Le point ou le tableau choisi dans l'unifilaire n'a aucun symbole sur ce niveau. -->
          {@const shown = target}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="card" onpointerdown={(e) => e.stopPropagation()}>
            <h2>{t(targetInfo.name)}{#if targetInfo.label}<span>{targetInfo.label}</span>{/if}</h2>
            {#if elsewhere.length}
              <p>{t('cross.notHere')}</p>
              {@render alsoOn(t('cross.placedOn'))}
            {:else if targetEntry}
              {@const entry = targetEntry}
              <p>{t('cross.notPlaced')}</p>
              <button class="plain" onclick={() => { armed = entry.what; chosen = 'place'; }}>{t('cross.placeOnPlan')}</button>
            {/if}
            <button class="plain" onclick={() => onshow(shown)}>{t('cross.showInSchema')}</button>
          </div>
        {/if}
      {/if}
    </div>
  </div>

  <input class="file" type="file" accept="image/jpeg,image/png" tabindex="-1" aria-hidden="true" bind:this={fileInput} onchange={importPicture} />
  <input class="file" type="file" accept="image/jpeg,image/png" tabindex="-1" aria-hidden="true" bind:this={imageInput} onchange={importImage} />

  <footer class="status">
    {#if plan}
      <span class="state" class:todo={plan.remaining > 0}><i></i>{plan.remaining > 0 ? t('plan.remaining', { n: plan.remaining }) : t('plan.allPlaced')}</span>
    {/if}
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
  .wrap { display: flex; flex-direction: column; min-width: 0; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .wrap > .body { flex: 1; }
  /* Une seule barre, comme celle de l'étape Installation : les niveaux en bascule, puis les actions sur le niveau
     affiché. Beaucoup de niveaux : la bascule défile, les actions restent visibles. */
  .bar { display: flex; align-items: center; gap: 8px; min-height: 48px; padding: 6px 24px 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .spacer { flex: 1; }
  /* Mêmes onglets qu'à l'accueil (Réglages, Apprendre, RGIE) et dans les deux étapes : une pastille blanche sur le gris
     (17 novembre 2026 ; avant, noir à l'étape Installation et bleu pâle au Plan). */
  .seg { flex: 0 1 auto; min-width: 0; display: flex; gap: 2px; padding: 2px; overflow-x: auto; border-radius: var(--radius); background: rgba(12, 13, 16, .055); }
  .seg button { flex: none; min-height: 30px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 8px; background: transparent; font-size: 13px; color: var(--muted); font-weight: 540; }
  .seg button:hover { background: transparent; color: var(--text); }
  .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .act { flex: none; min-height: 32px; padding: 0 8px; white-space: nowrap; border: 0; background: transparent; font-size: 13px; color: var(--accent); }
  .act:hover:not(:disabled) { background: var(--hover); }
  .act:disabled { color: var(--muted); }
  .act.warn, .panel .warn { color: var(--err); }
  .panel { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 8px 24px 8px 12px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 13px; }
  .panel label { display: inline-flex; align-items: center; gap: 8px; color: var(--text-2); }
  .panel input:not([type]) { min-height: 32px; width: 200px; }
  .panel button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .state.todo i { background: #d97706; }
  .state.err i { background: var(--err); }

  .body { display: grid; grid-template-columns: auto minmax(0, 1fr); min-height: 0; }
  /* Colonne « Éléments du plan » : même tête, mêmes sections et mêmes lignes que la bibliothèque (Library.svelte). */
  .list { width: 288px; display: flex; flex-direction: column; min-height: 0; border-right: 1px solid var(--line); background: var(--panel); }
  .list.folded { width: 48px; align-items: center; padding-top: 8px; }
  .unfold { display: flex; flex-direction: column; align-items: center; gap: 10px; width: 40px; min-height: 0; padding: 10px 0; border-color: transparent; background: transparent; color: var(--text-2); font-size: 13px; font-weight: 600; }
  .unfold span { writing-mode: vertical-rl; }
  .unfold svg, .fold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .head { padding: 16px 16px 12px; border-bottom: 1px solid var(--line); }
  .title { display: flex; align-items: center; justify-content: space-between; margin: -6px -8px 6px 0; }
  .list h2 { margin: 0; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .fold { display: grid; place-items: center; width: 32px; min-height: 32px; padding: 0; }
  .head .hint { margin: 0; font-size: 13px; color: var(--muted); white-space: normal; }
  .rows { flex: 1; min-height: 0; overflow: auto; padding: 0 8px 12px; }
  section { border-bottom: 1px solid var(--line); }
  .cat { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; gap: 8px; width: 100%; min-height: 40px; padding: 0 8px; border: 0; border-radius: 0; background: var(--panel); font-weight: 600; text-align: left; color: var(--text-2); }
  .cat:hover { background: var(--panel); color: var(--text); }
  .cat.open { color: var(--text); }
  .chev { flex: none; width: 14px; height: 14px; fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform .12s ease; }
  .chev.open { transform: rotate(90deg); }
  .count { margin-left: auto; font-size: 13px; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .row { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 40px; padding: 2px 8px; border-color: transparent; background: transparent; font-weight: 400; text-align: left; touch-action: none; }
  .row:not(.tool) { cursor: grab; user-select: none; }
  .row:hover { background: var(--hover); }
  /* L'élément ou l'outil pris : cadre et texte gras, pas seulement une couleur (docs/04-ux.md). */
  .row.on { background: var(--accent-bg); border-color: var(--accent); font-weight: 600; }
  .row svg { flex: none; width: 28px; height: 28px; }
  .row .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row .what b { margin-right: 8px; font-weight: 650; font-variant-numeric: tabular-nums; }
  .row .left { flex: none; font-size: 12px; font-weight: 400; color: var(--muted); font-variant-numeric: tabular-nums; }
  .done, .note { margin: 8px; font-size: 13px; color: var(--muted); }
  .done { display: flex; align-items: center; gap: 8px; color: var(--text-2); font-weight: 500; }
  .done i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  /* Section « Ajouter un point » : le circuit, la recherche, puis les types par catégorie. */
  .field { display: flex; flex-direction: column; gap: 4px; margin: 4px 8px 8px; font-size: 13px; color: var(--text-2); }
  .field select { min-height: 32px; }
  .search { display: block; width: calc(100% - 16px); min-height: 32px; box-sizing: border-box; }
  .rows h3 { margin: 12px 8px 4px; font-size: 12px; font-weight: 600; color: var(--muted); }

  .stage { position: relative; min-height: 0; overflow: hidden; background: var(--paper); touch-action: none; user-select: none; }
  .stage.draw { cursor: crosshair; }
  .stage.pan, .stage.pan :global(*) { cursor: grabbing !important; }
  svg { display: block; }
  .g1 { fill: none; stroke: #eef0f3; stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .g2 { fill: none; stroke: #dfe3e9; stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .limit { fill: none; stroke: var(--line-strong); stroke-width: 1px; vector-effect: non-scaling-stroke; }
  /* Murs, portes, fenêtres et escaliers en gris : un repère, pour que les symboles électriques ressortent. Même
     teinte que la feuille du dossier (`BUILDING` dans dossier.rs). */
  .wall { stroke: #5d6878; stroke-linecap: square; pointer-events: none; }
  .wall.on { stroke: var(--accent); }
  .hit { stroke: transparent; stroke-linecap: square; }
  .stage:not(.draw) .hit, .stage:not(.draw) .item, .stage:not(.draw) .room, .stage:not(.draw) .stair { cursor: pointer; }
  .gap { stroke: #fff; pointer-events: none; }
  .thin { fill: none; stroke: #5d6878; stroke-width: 1.5px; stroke-linecap: round; stroke-linejoin: round; vector-effect: non-scaling-stroke; pointer-events: none; }
  .opening.on .thin, .stair.on .thin { stroke: var(--accent); }
  .opening.away { opacity: .3; }
  .slot { stroke: var(--accent); opacity: .55; pointer-events: none; }
  .stair polygon { fill: #fff; stroke: none; }
  /* Fond de plan : pâle et jamais cliquable, sauf pour l'ajuster. */
  .bg { opacity: .35; pointer-events: none; }
  .bg.adjusting { opacity: .55; }
  .gauge { stroke-linecap: round; opacity: .9; }
  .file { display: none; }
  .measurebox { position: absolute; z-index: 5; display: flex; align-items: flex-end; gap: 8px; padding: 8px; transform: translate(12px, 12px); border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); font-size: 13px; }
  .measurebox label { display: flex; flex-direction: column; gap: 4px; color: var(--text-2); }
  .measurebox input { width: 96px; min-height: 32px; font-size: 15px; }
  .measurebox button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .list .note { margin: 0 8px 8px; font-size: 13px; color: var(--muted); }
  .row.warn { color: var(--err); }
  .row:disabled { opacity: .5; }
  /* Meubles : gris et fins, cliquables sur toute leur emprise. */
  .image .frame { fill: none; stroke: transparent; vector-effect: non-scaling-stroke; stroke-width: 2px; }
  .image.on .frame { stroke: var(--accent); }
  .stage:not(.draw) .image, .stage:not(.draw) .zone { cursor: pointer; }
  .zone { fill-opacity: .5; stroke: none; }
  .zone.on { stroke: var(--accent); stroke-width: 2px; vector-effect: non-scaling-stroke; }
  .zoneicon { fill: #f2d35c; fill-opacity: .6; stroke: currentColor; }
  .swatches { display: flex; gap: 8px; }
  .swatches button { display: grid; place-items: center; width: 36px; height: 36px; padding: 0; border-radius: var(--radius); }
  .swatches button i { width: 20px; height: 20px; border-radius: 50%; }
  .swatches button.on { box-shadow: 0 0 0 2px var(--accent); }
  .furniture polygon { fill: #fff; fill-opacity: .01; stroke: none; }
  .furniture .thin { stroke: #9aa3b0; stroke-width: 1px; }
  .furniture.on polygon { fill: var(--accent-bg); fill-opacity: .6; }
  .furniture.on .thin { stroke: var(--accent); }
  .stage:not(.draw) .furniture { cursor: pointer; }
  .pair { display: flex; gap: 8px; }
  .pair .plain { margin: 4px 0 8px; }
  .shapes { display: flex; margin: 0 0 8px; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .shapes button { flex: 1; min-height: 32px; padding: 0 8px; border: 0; border-radius: 0; background: transparent; font-size: 13px; color: var(--text-2); }
  .shapes button + button { border-left: 1px solid var(--line); }
  .shapes button.on { background: var(--accent-bg); color: var(--accent); font-weight: 600; }
  .row svg .icon { fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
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
  /* Les autres symboles du même point (ses interrupteurs, ses autres prises) : un cadre en tirets, pas la couleur seule. */
  .item.linked:not(.on) .halo { fill: var(--accent-bg); fill-opacity: 1; stroke: var(--accent); stroke-width: 1.5px; stroke-dasharray: 4 3; vector-effect: non-scaling-stroke; }
  .also { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 8px; }
  .also .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; text-decoration: underline; }
  .label { fill: #1b2330; font-family: var(--font); font-weight: 650; font-variant-numeric: tabular-nums; pointer-events: none; }
  .notetext { fill: #5d6878; font-family: var(--font); font-style: italic; pointer-events: none; }
  .rownote { display: block; font-size: 13px; font-weight: 400; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .itemnote { margin: 0 0 8px; font-style: italic; color: var(--text-2); }
  .mention { fill: #1b2330; font-family: var(--font); font-weight: 450; pointer-events: none; }
  .ghost { opacity: .45; pointer-events: none; }
  .handle { fill: #fff; stroke: var(--accent); cursor: move; }

  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; pointer-events: none; }
  .empty b { font-size: 15px; font-weight: 650; }
  .empty span { max-width: 420px; font-size: 13px; color: var(--muted); }
  .empty p { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin: 16px 0 0; pointer-events: auto; }
  .naming { position: absolute; width: 200px; min-height: 32px; transform: translate(-50%, -50%); font-size: 14px; }
  .card { position: absolute; top: 12px; right: 12px; width: 264px; padding: 16px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); }
  .card h2 { display: flex; align-items: baseline; gap: 8px; margin: 0 0 8px; font-size: 15px; font-weight: 650; }
  .card h2 span { font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .card p { margin: 8px 0; font-size: 13px; color: var(--muted); }
  .card label { display: block; margin: 8px 0; font-size: 13px; font-weight: 500; color: var(--muted); }
  .card input { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; color: var(--text); }
  .danger { min-height: 32px; margin-top: 4px; padding: 0 12px; font-size: 13px; color: var(--err); }

  .status { display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 48px; padding: 0 12px 0 16px; border-top: 1px solid var(--line); background: var(--panel); }
  .status .state { flex: none; }
  .status .hint { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); }
  .zoom { flex: none; display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 13px; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--hover); }
  .float { position: fixed; z-index: 50; width: 40px; height: 40px; margin: -20px 0 0 -20px; pointer-events: none; color: var(--accent); }
</style>
