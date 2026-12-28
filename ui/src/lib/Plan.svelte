<script lang="ts">
  // Étape « Plan » : la seconde vue du même modèle (docs/adr/0009-plan-de-position.md). La liste « À placer »,
  // les symboles, leurs repères et les mesures viennent du cœur (`View.plans`) ; ce composant ne garde que la
  // vue (déplacement, zoom) et le geste en cours, et n'envoie que des commandes.
  import { formatRoute } from './route';
  import { untrack, tick as settled } from 'svelte';
  import { t } from './i18n';
  import { onControl, typing } from './keys';
  import { panelSlide, pop, slidingPill } from './motion';
  import { drawings } from './symbols.svelte';
  import { planListOpen, recentKinds, setPlanListOpen, setShowVolumes, showVolumes } from './prefs';
  import { FileError } from './bridge';
  import { isPdf, openPdf, shrink, type PdfDocument } from './picture';
  import { placedIs, placedKey, placedTarget } from './cross';
  import {
    angleFromCenter,
    clampOverlay,
    clampPlan,
    clampPlanCamera,
    controlArcPath,
    DEFAULT_ZONE_CM,
    DRAG_THRESHOLD_PX,
    FURNITURE_CM,
    IMAGE_CM,
    localToWorld,
    movePlan,
    nearestWall,
    openingPreviewLines,
    PLAN_MAX,
    PLAN_MIN_WALL,
    PLAN_MOVE_GRID,
    planMinZoom,
    planZoomSpeed,
    quarterStairHandles,
    rectCorners,
    resizeCursor,
    resizeOpeningEnd,
    resizeQuarterStair,
    resizeRectCorner,
    resizeSpiralStair,
    rotateHandlePos,
    snapWall,
    stairPreview,
    STAIR_FLIGHT_CM,
    STAIR_WIDTH_CM,
    straightStairPreview,
    wallEndAtLength,
    ZONE_CM,
    type OpeningSlot,
    type PlanCamera,
    type Point2D,
    type QuarterStairHandle,
    type WallSegment,
    type WallSnap,
  } from './plan-snap';
  import PlanMinimap from './PlanMinimap.svelte';
  import HouseWait from './HouseWait.svelte';
  import LampChoice from './LampChoice.svelte';
  import { isLamp } from './lighting';
  import { uiZoom } from './camera';
  import { APART, marks, scales, textWidth, type Box as MarkBox, type Mark } from './plan-marks';
  import DragCard, { type Box } from './DragCard.svelte';
  import { LABEL_REACH_CM, MAX_NOTE_CHARS } from './types';
  import type { HouseLook } from './House3d.svelte';
  import type { Branch, Circuit, Command, FurnitureChoice, ItemView, Kind, Mount, OpeningKind, Part, Placed, PlanOpening, Point, Row, SocketOption, StairShape, Stroke, SymbolSize, Target, ToPlace, View, WallKind } from './types';

  // `floorId` : le niveau affiché, lié à `App.svelte`, qui l'annonce au cœur avec l'écran (docs/adr/0015-vue-par-ecran.md).
  // `background` : met une image sous un niveau (requête `background`) ; `picture` : l'adresse `data:` d'une image gardée.
  // Sélection croisée : `selected` est l'élément choisi des deux étapes, tenu par `App.svelte` ; `onselect` le change,
  // `onshow` ouvre le schéma sur lui. `arrive` : ce qu'on prend dans « À placer » en arrivant (`onplaced` une fois pris).
  // `onadded` : un point vient d'être ajouté depuis le plan (« utilisés récemment », partagé avec l'étape Installation).
  // `image` : pose une image imprimée sur le plan (requête `image`, format 20). `onundo` : annuler depuis le toast.
  let { view, run, message, onundo, onimage, floorId = $bindable(null), cameras, background, image, picture, selected, onselect, onshow, arrive, onplaced, onadded, onlight, onact }: {
    /** L'éclairage de la visite 3D : l'ouvrir ou le fermer, puis chaque interrupteur. */ onlight: (on: boolean) => void; onact: (part: Part) => Promise<void>;
    view: View; run: (command: Command) => Promise<boolean>; message: string; onundo?: () => Promise<boolean>;
    /** Enregistre une image de la vue 3D ; répond ce qu'il faut en dire. */
    onimage: (image: Blob) => Promise<string>; floorId?: number | null;
    /** Caméras gardées en mémoire par niveau jusqu'à la fermeture du projet. */
    cameras?: Map<number, PlanCamera>;
    background: (floor: number, data: string) => Promise<boolean>; image: (floor: number, data: string, x: number, y: number) => Promise<boolean>;
    picture: (key: string) => Promise<string>;
    selected: Target | null; onselect: (target: Target | null) => void; onshow: (target: Target) => void;
    arrive: Placed | null; onplaced: () => void; onadded: (kind: string) => void;
  } = $props();

  type P = Point2D;
  type Tool = 'select' | 'wall' | 'partition' | OpeningKind | 'stair' | 'room' | 'furniture' | 'zone' | 'point' | 'calibrate' | 'adjust';
  type Family = 'place' | 'add' | 'build' | 'furnish';
  type SelKind = 'item' | 'wall' | 'room' | 'opening' | 'stair' | 'furniture' | 'image' | 'zone';
  type Sel = { t: SelKind; id: number };
  /** Où un symbole se pose : son centre et son angle (degrés, sens horaire). */
  type Spot = P & { angle: number };
  /** Largeur d'une nouvelle ouverture, pour l'aperçu seulement (`plan::default_width` décide). */
  const WIDTHS: Record<OpeningKind, number> = {
    door: 80,
    double_door: 140,
    sliding_door: 80,
    window: 120,
    bay_window: 240,
    garage: 240,
  };
  /** Largeurs courantes proposées en accès rapide dans la fiche de chaque type d'ouverture (cm). */
  const PRESET_WIDTHS: Record<OpeningKind, readonly number[]> = {
    door: [73, 83, 93, 100],
    double_door: [120, 140, 160, 180],
    sliding_door: [73, 83, 93, 120],
    window: [80, 100, 120, 160],
    bay_window: [180, 240, 300, 400],
    garage: [240, 300, 400, 500],
  };
  const isOpening = (name: Tool): name is OpeningKind => name in WIDTHS;
  const canFlipHinge = (k: OpeningKind) => k === 'door' || k === 'sliding_door' || k === 'bay_window';
  const canFlipSide = (k: OpeningKind) => k === 'door' || k === 'double_door' || k === 'garage';
  const flipHingeTitleKey = (k: OpeningKind) => (k === 'door' ? 'plan.flipHingeTitle' : 'plan.flipSashTitle');
  /** Deux outils pour les murs : un mur extérieur (20 cm) ou une cloison (10 cm), décidé par le cœur. */
  const WALL_TOOLS: Record<string, WallKind> = { wall: 'exterior', partition: 'partition' };
  const isWall = (name: Tool) => name in WALL_TOOLS;
  /** Épaisseur dessinée de chaque type, pour l'aperçu du mur en cours seulement. */
  const THICKNESS: Record<WallKind, number> = { exterior: 20, partition: 10 };
  const ROOM_PRESETS = ['kitchen', 'living', 'bedroom', 'bathroom', 'hall', 'wc', 'garage', 'cellar'] as const;
  const RAIL_FAMILIES: Family[] = ['place', 'add', 'build', 'furnish'];
  /** Largeur de la fiche flottante à droite, avec son écart (`var(--gap)`). */
  const CARD_W = 320;
  const NOTICE_MS = 8000;

  // Toast « Annuler » après un retrait ou une suppression (principe 4 de docs/04-ux.md).
  let notice = $state<{ text: string; undo: boolean; n: number } | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  function clearNotice() {
    clearTimeout(noticeTimer);
    notice = null;
  }
  /** Vrai entre une commande envoyée depuis le plan et la scène qui en résulte (annonce d'échelle). */
  let edited = false;
  function say(text: string, undo = true) {
    clearTimeout(noticeTimer);
    notice = { text, undo, n: (notice?.n ?? 0) + 1 };
    noticeTimer = setTimeout(() => (notice = null), NOTICE_MS);
  }
  async function exec(command: Command): Promise<boolean> {
    clearNotice();
    edited = true;
    return run(command);
  }
  async function undoNotice() {
    clearNotice();
    await onundo?.();
  }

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
  const floorTabTitle = (f: { name: string; placements: unknown[] }) => {
    const name = floorName(f);
    const n = f.placements.length;
    if (n === 0) return t('floor.tabTitleEmpty', { name });
    if (n === 1) return t('floor.tabTitleOne', { name });
    return t('floor.tabTitle', { name, n });
  };
  const PRESETS = ['cellar', 'ground', 'upstairs', 'attic', 'garage'];
  /** Ajout d'un niveau en cours, dans la barre : jamais de fenêtre par-dessus. */
  let panel = $state<{ t: 'add'; name: string; copy: boolean } | null>(null);
  /** Menus déroulants (`floors` : niveaux, `view` : affichage, `sheet` : feuille, en bas) et bulle d'aide `?`. */
  type BarMenu = 'floors' | 'view' | 'sheet';
  let barMenu = $state<BarMenu | null>(null);
  /** La ligne de la liste des niveaux qu'on renomme (ou déplace), ou dont on confirme la suppression. */
  let floorRow = $state<{ id: number; t: 'edit' | 'ask'; name: string } | null>(null);
  function toggleMenu(m: BarMenu) {
    barMenu = barMenu === m ? null : m;
    floorRow = null; helpOpen = false; ctx = null;
  }
  /** Clavier d'un menu déroulant : le choix en cours prend le focus, les flèches passent d'une ligne à l'autre, Échap
   *  rend le focus au bouton. Rien de tout cela n'arrive au plan, où les mêmes touches déplacent ou retirent. */
  function menuKeys(node: HTMLElement) {
    const lines = () => [...node.querySelectorAll<HTMLElement>('button:not(:disabled), select')];
    (node.querySelector<HTMLElement>('button.on') ?? lines()[0])?.focus({ preventScroll: true });
    const onkey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && floorRow) { e.preventDefault(); e.stopPropagation(); closeRow(); return; }
      if (e.target instanceof HTMLInputElement && e.key !== 'Escape') { e.stopPropagation(); return; }
      if (e.key === 'Escape') {
        e.preventDefault(); e.stopPropagation();
        barMenu = null;
        node.parentElement?.querySelector<HTMLElement>(':scope > button')?.focus();
        return;
      }
      if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'PageUp', 'PageDown', 'Delete', 'Backspace'].includes(e.key)) return;
      e.stopPropagation();
      if (e.target instanceof HTMLSelectElement) return;
      const all = lines(), at = all.indexOf(e.target as HTMLElement);
      const to = e.key === 'ArrowDown' ? at + 1 : e.key === 'ArrowUp' ? at - 1 : e.key === 'Home' ? 0 : e.key === 'End' ? all.length - 1 : null;
      if (to === null) return;
      e.preventDefault();
      all[(to + all.length) % all.length]?.focus();
    };
    node.addEventListener('keydown', onkey);
    return { destroy: () => node.removeEventListener('keydown', onkey) };
  }
  let helpOpen = $state(false);
  /** Menu contextuel (clic droit sur un élément du plan). Jamais nécessaire : tout est dans la fiche. */
  let ctx = $state<{ sel: Sel; x: number; y: number } | null>(null);

  /** Un nom qu'aucun niveau ne porte : « Étage », puis « Étage 2 ». */
  function unique(base: string) {
    const taken = new Set(floors.map((f) => floorName(f).toLocaleLowerCase()));
    let name = base;
    for (let n = 2; taken.has(name.toLocaleLowerCase()); n++) name = `${base} ${n}`;
    return name;
  }
  function show(id: number) {
    if (id === floorId) return;
    if (plan && (liveCam ?? cam)) cameras?.set(plan.floor, { ...(liveCam ?? cam!), w });
    floorId = id;
    panel = null; barMenu = null; ctx = null; helpOpen = false;
    sel = null; wallFrom = null; wallTyped = ''; naming = null; hover = null; wallSnap = null; ghost = null; aim = null; hoveredItem = null;
    bgAnglePreview = null;
    if (tool === 'calibrate' || tool === 'adjust') choose('select');
    cancelCamAnim();
    clearCamGestureTimers();
    liveCam = null;
    miniCam = null;
    camGesturing = false;
    if (worldEl) worldEl.style.transform = '';
    cam = null;
  }
  async function addFloor(e: SubmitEvent) {
    e.preventDefault();
    if (panel?.t !== 'add' || !panel.name.trim() || !floor) return;
    const before = new Set(floors.map((f) => f.id));
    if (!(await exec({ type: 'add_floor', name: panel.name, after: floor.id, walls_from: panel.copy ? floor.id : null }))) return;
    const added = view.document.floors.find((f) => !before.has(f.id));
    panel = null;
    if (added) show(added.id);
  }
  /** Referme la ligne ouverte ; le clavier revient sur son niveau. */
  function closeRow() {
    const id = floorRow?.id;
    floorRow = null;
    void settled().then(() => document.querySelector<HTMLElement>(`.floormenu [data-floor="${id}"]`)?.focus());
  }
  async function renameFloor(e: SubmitEvent) {
    e.preventDefault();
    if (floorRow?.t !== 'edit' || !floorRow.name.trim()) return;
    const { id, name } = floorRow, f = floors.find((x) => x.id === id);
    if (f && name.trim() === floorName(f)) return closeRow();
    if (await exec({ type: 'rename_floor', floor: id, name })) closeRow();
  }
  /** Le menu reste ouvert : on y voit le niveau changer de place. */
  async function moveFloor(id: number, up: boolean) {
    await exec({ type: 'move_floor', floor: id, up });
  }
  /** Un niveau vide part sans question ; sinon sa ligne dit d'abord ce qui part. */
  async function removeFloor(f: (typeof floors)[number]) {
    if (floors.length < 2) return;
    if (floorRow?.t !== 'ask' && (f.walls.length || f.placements.length)) { floorRow = { id: f.id, t: 'ask', name: '' }; return; }
    const at = floors.findIndex((x) => x.id === f.id), next = floors[at + 1] ?? floors[at - 1], shown = f.id === floor?.id, name = floorName(f);
    if (!(await exec({ type: 'remove_floor', floor: f.id }))) return;
    floorRow = null; barMenu = null;
    if (shown) { floorId = null; show(next.id); }
    say(t('floor.removed', { name }));
  }
  const draw = (name: string) => drawings.map[name] ?? drawings.map.appliance ?? '';
  // Registre stable dessin → identifiant `<defs>` : une même forme garde toujours le même `#ps-k` d'une commande à
  // l'autre, afin que `<use href=...>` reste inchangé pour les symboles non modifiés.
  /** Cadre d'une icône de liste : des prises sur un même socle (« socket/1x4 ») débordent du carré habituel. */
  const iconBox = (name: string) => {
    const n = Number(/^socket\/\dx(\d)/.exec(name)?.[1] ?? 1);
    const side = Math.max(40, n > 2 ? n * 16 : 40);
    return `${20 - side / 2} ${20 - side / 2} ${side} ${side}`;
  };
  const planDefIds = new Map<string, string>();
  const planDefId = (name: string) => {
    let id = planDefIds.get(name);
    if (!id) { id = `ps-${planDefIds.size}`; planDefIds.set(name, id); }
    return id;
  };
  const itemSymbolDefs = $derived.by(() => {
    const seen = new Set<string>();
    const list: { id: string; svg: string }[] = [];
    if (!plan) return list;
    for (const item of plan.items) {
      if (seen.has(item.drawing)) continue;
      seen.add(item.drawing);
      list.push({ id: planDefId(item.drawing), svg: draw(item.drawing) });
    }
    return list;
  });
  const same = (a: Placed, b: Placed | null) => !!b && placedKey(a) === placedKey(b);
  const metres = (cm: number) => (cm / 100).toFixed(2).replace('.', ',');
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

  let stage = $state<HTMLDivElement>();
  let svgEl = $state<SVGSVGElement>();
  let worldEl = $state<SVGGElement>();
  let stageRect: DOMRect | null = null;
  let w = $state(0), h = $state(0);
  /** Un menu tient dans la hauteur du plan, texte à 200 % compris : au-delà, il défile. */
  const menuMax = $derived(Math.max(160, h - 12));
  /** Coin haut gauche de la vue, en centimètres, et pixels par centimètre. */
  let cam = $state<PlanCamera | null>(null);
  let camGoal: PlanCamera | null = null;
  let camAnim = 0;
  /** Geste continu (molette/zoom ou glisser la vue) : une seule transform GPU sur `.world` jusqu'à l'arrêt du geste. */
  let camGesturing = $state(false);
  let liveCam: PlanCamera | null = null;
  /** La caméra du geste en cours, lue par la seule mini-carte : son rectangle suit le geste sans redessiner le plan. */
  let miniCam = $state.raw<PlanCamera | null>(null);
  let wheelRaf = 0;
  let wheelCommitTimer: ReturnType<typeof setTimeout> | undefined;
  let pendingWheel: { dx: number; dy: number; zoomLog: number; cx: number; cy: number } | null = null;
  let panRaf = 0;
  let pendingPan: { x: number; y: number } | null = null;
  const WHEEL_COMMIT_MS = 110;
  function clearCamGestureTimers() {
    if (wheelRaf) { cancelAnimationFrame(wheelRaf); wheelRaf = 0; }
    if (panRaf) { cancelAnimationFrame(panRaf); panRaf = 0; }
    clearTimeout(wheelCommitTimer);
    wheelCommitTimer = undefined;
    pendingWheel = null;
    pendingPan = null;
  }
  function applyLiveCam(next: PlanCamera) {
    if (!cam) return;
    liveCam = next;
    miniCam = next;
    if (!camGesturing) camGesturing = true;
    const s = next.k / cam.k;
    const tx = cam.x - s * next.x;
    const ty = cam.y - s * next.y;
    if (worldEl) worldEl.style.transform = `matrix(${s}, 0, 0, ${s}, ${tx}, ${ty})`;
  }
  function commitLiveCam() {
    clearCamGestureTimers();
    if (liveCam) {
      const next = liveCam;
      liveCam = null;
      if (worldEl) worldEl.style.transform = '';
      cam = next;
    } else if (worldEl?.style.transform) {
      worldEl.style.transform = '';
    }
    miniCam = null;
    if (camGesturing) camGesturing = false;
  }
  $effect(() => {
    const el = stage;
    if (!el) { stageRect = null; return; }
    const refresh = () => { stageRect = el.getBoundingClientRect(); };
    refresh();
    const ro = new ResizeObserver(refresh);
    ro.observe(el);
    window.addEventListener('resize', refresh);
    return () => { ro.disconnect(); window.removeEventListener('resize', refresh); clearCamGestureTimers(); };
  });
  function cancelCamAnim() {
    cancelAnimationFrame(camAnim);
    camAnim = 0;
    camGoal = null;
  }
  /** Toute l'étendue du modèle (100 m × 100 m) : la caméra s'y promène librement, comme sur une feuille sans bord. */
  const PLAN_AREA = { x: 0, y: 0, w: PLAN_MAX, h: PLAN_MAX };
  const currentMinZoom = () => (plan && w && h ? planMinZoom(plan.bounds, roomW(), h) : 0.04);
  const boundedCam = (c: PlanCamera): PlanCamera => (w && h ? clampPlanCamera(c, PLAN_AREA, roomW(), h, 80, 0) : c);
  function moveTo(next: PlanCamera, animate = true) {
    commitLiveCam();
    cancelCamAnim();
    const goal = boundedCam(next);
    const reduced = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!animate || !cam || reduced) { cam = goal; return; }
    const from = cam, t0 = performance.now(), duration = 200;
    camGoal = goal;
    const frame = (now: number) => {
      const p = Math.min(1, (now - t0) / duration), e = 1 - (1 - p) ** 3;
      cam = { x: from.x + (goal.x - from.x) * e, y: from.y + (goal.y - from.y) * e, k: from.k + (goal.k - from.k) * e };
      if (p < 1) camAnim = requestAnimationFrame(frame); else { camAnim = 0; camGoal = null; }
    };
    camAnim = requestAnimationFrame(frame);
  }

  let tool = $state<Tool>('select');
  /** L'élément de la liste que le prochain clic pose sur le plan. */
  let armed = $state<Placed | null>(null);
  /** Le meuble que l'outil « furniture » pose. */
  let furnitureKey = $state<string | null>(null);
  /** Couleur choisie pour tracer une nouvelle zone de couleur (cliquer-glisser). */
  let zoneColor = $state('yellow');
  /** Surbrillance d'un circuit entier sur le plan (null : tout afficher normalement). */
  let highlightCircuit = $state<number | null>(null);
  /** Symbole survolé en mode sélection, pour montrer les arcs interrupteur ↔ lampe en direct. */
  let hoveredItem = $state<number | null>(null);
  /** L'autre niveau montré en filigrane pour aligner murs et escaliers, choisi dans « Affichage » ; null : aucun. */
  let ghostId = $state<number | null>(null);
  /** Cadre discret de l'emprise imprimée A4/A3 sur le canevas. */
  let showSheet = $state(true);
  /** Cote en mètres tapée au clavier pendant le tracé d'un mur (optionnel). */
  let wallTyped = $state('');

  // Ajouter un point depuis le plan : l'outil « point » pose à chaque clic un nouveau point du type `adding`, au bout
  // du circuit choisi (`add_point_on_plan`, une seule étape d'annulation). Une lampe arrive avec son interrupteur :
  // il est pris aussitôt (`armed`), puis l'outil revient à la lampe.
  let adding = $state<string | null>(null);
  /** Le circuit choisi dans la section ; celui d'un point choisi le remplace (voir l'effet plus bas). */
  let addCircuit = $state<number | null>(null);
  let addQuery = $state('');
  let placeQuery = $state('');
  let showPlaced = $state(false);
  let recent = $state(recentKinds());
  const ADD_CATEGORIES = ['sockets', 'lighting', 'switches', 'kitchen', 'heating', 'energy', 'security', 'intercom', 'other'];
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
  function circuitSummary(c: Circuit, row: Row | null): string {
    if (row) return `${row.curve}${row.breaker_a} · ${row.cable}`;
    const defaultCond = c.three_phase
      ? (view.document.network === 'tri400_n' ? 5 : 4)
      : 3;
    const n = c.conductors ?? (c.protective ? defaultCond : Math.max(2, defaultCond - 1));
    const sec = c.section_x10 % 10 === 0 ? String(c.section_x10 / 10) : (c.section_x10 / 10).toFixed(1).replace('.', ',');
    return `${c.curve}${c.breaker_a} · ${c.cable.toUpperCase()} ${n}${c.protective ? 'G' : '×'}${sec}`;
  }
  /** Ce qu'on peut ajouter d'une famille ; les raccourcis de prise (« Prise étanche »…) suivent la prise. */
  function addKeys(cat: string): string[] {
    const keys = view.catalog.filter((k) => k.category === cat).map((k) => k.key);
    if (cat === 'sockets') keys.splice(1, 0, ...view.presets.map((p) => p.key));
    return keys;
  }
  const addable = $derived([...view.catalog.map((k) => k.key), ...view.presets.map((p) => p.key)]);
  const addHits = $derived(addQuery.trim() ? addable.filter((key) => norm(t('kind.' + key)).includes(norm(addQuery.trim()))) : []);
  const addRecent = $derived(recent.filter((key) => addable.includes(key)));

  // Index des circuits, dérivations, points, lignes de tableau et catalogue : sert au regroupement par circuit,
  // à la surbrillance, à la fiche enrichie d'un symbole et aux arcs visuels interrupteur ↔ lampe.
  const circuitLookup = $derived.by(() => {
    type CircuitMeta = { id: number; letter: string; name: string; order: number };
    const orderById = new Map<number, number>();
    const letterOf = (id: number) => view.labels.circuits[String(id)] ?? '';
    const ordered = [...view.document.circuits]
      .map((c) => ({ id: c.id, letter: letterOf(c.id), name: c.name }))
      .sort((a, b) => a.letter.length - b.letter.length || a.letter.localeCompare(b.letter));
    ordered.forEach((c, i) => orderById.set(c.id, i));
    const metaByCircuit = new Map<number, CircuitMeta>();
    const byPoint = new Map<number, { circuit: Circuit; branch: Branch; point: Point; index: number; meta: CircuitMeta }>();
    const byBranch = new Map<number, { circuit: Circuit; branch: Branch; meta: CircuitMeta }>();
    for (const c of view.document.circuits) {
      const meta: CircuitMeta = { id: c.id, letter: letterOf(c.id), name: c.name, order: orderById.get(c.id) ?? 9999 };
      metaByCircuit.set(c.id, meta);
      for (const b of c.branches) {
        byBranch.set(b.id, { circuit: c, branch: b, meta });
        b.items.forEach((p, index) => byPoint.set(p.id, { circuit: c, branch: b, point: p, index, meta }));
      }
    }
    const rowByCircuit = new Map<number, Row>();
    for (const r of view.rows) rowByCircuit.set(r.circuit, r);
    const kindByKey = new Map<string, Kind>();
    for (const k of view.catalog) kindByKey.set(k.key, k);
    // Un raccourci de bibliothèque (« Prise étanche ») est de la famille de sa prise.
    for (const p of view.presets) { const k = kindByKey.get(p.kind); if (k) kindByKey.set(p.key, k); }
    return { metaByCircuit, byPoint, byBranch, rowByCircuit, kindByKey };
  });

  function placedCircuitId(what: Placed): number | null {
    if (what.t === 'board') return null;
    if (what.t === 'button') return circuitLookup.byBranch.get(what.branch)?.meta.id ?? null;
    return circuitLookup.byPoint.get(what.point)?.meta.id ?? null;
  }

  const activeHighlight = $derived(highlightCircuit !== null && circuitLookup.metaByCircuit.has(highlightCircuit) ? highlightCircuit : null);
  const highlightedMeta = $derived(activeHighlight !== null ? circuitLookup.metaByCircuit.get(activeHighlight) ?? null : null);
  const highlightedItemIds = $derived.by<Set<number> | null>(() => {
    if (activeHighlight === null || !plan) return null;
    const ids = new Set<number>();
    for (const it of plan.items) {
      if (placedCircuitId(it.what) === activeHighlight) ids.add(it.id);
    }
    return ids;
  });
  function toggleHighlight(circuitId: number) {
    highlightCircuit = activeHighlight === circuitId ? null : circuitId;
  }

  // Filtre d'affichage par famille (13 décembre 2026, docs/04-ux.md « Écran Plan ») : un choix d'écran, jamais une
  // commande ni une donnée du document ; il revient sur « Tout » à chaque ouverture de l'écran et ne touche pas le dossier.
  type ShowFamily = 'lighting' | 'sockets' | 'appliances';
  const SHOW_FAMILIES: ShowFamily[] = ['lighting', 'sockets', 'appliances'];
  let family = $state<ShowFamily | null>(null);
  /** Volumes de la salle de bain (7.1.3.2) : un choix d'écran gardé sur l'appareil, jamais imprimé (ADR 0044). */
  let volumesOn = $state(showVolumes());
  /** La famille d'un symbole : celle du point, pour ses interrupteurs aussi (on lit l'éclairage avec ses commandes) ;
   *  un bouton-poussoir commande l'éclairage ; un tableau n'en a pas et reste toujours net, comme repère. */
  function familyOf(what: Placed): ShowFamily | null {
    if (what.t === 'board') return null;
    if (what.t === 'button') return 'lighting';
    return familyOfKind(circuitLookup.byPoint.get(what.point)?.point.kind);
  }
  function familyOfKind(kind: string | null | undefined): ShowFamily | null {
    if (!kind) return null;
    const cat = circuitLookup.kindByKey.get(kind)?.category;
    if (cat === 'lighting' || cat === 'switches') return 'lighting';
    if (cat === 'sockets' || kind === 'tv_socket') return 'sockets';
    return 'appliances';
  }
  /** Vrai quand le filtre pâlit ce symbole : il n'est alors plus pris à la souris. */
  const filteredOut = (what: Placed) => { const f = family && familyOf(what); return !!f && f !== family; };

  type ToPlaceGroup = { key: string; circuitId: number | null; title: string; remaining: number; entries: ToPlace[] };
  /** « À placer » regroupé par circuit (tableaux en tête), avec recherche sans accents. */
  const toPlaceGroups = $derived.by<ToPlaceGroup[]>(() => {
    const entries = plan?.to_place ?? [];
    if (!entries.length) return [];
    const q = norm(placeQuery.trim());
    const map = new Map<string, { order: number; circuitId: number | null; title: string; remaining: number; entries: ToPlace[] }>();
    for (const entry of entries) {
      let key = 'other', title = '', order = 9999, circuitId: number | null = null;
      if (entry.what.t === 'board') {
        key = 'boards'; title = t('plan.boardsGroup'); order = -1;
      } else {
        const meta = entry.what.t === 'button'
          ? circuitLookup.byBranch.get(entry.what.branch)?.meta
          : circuitLookup.byPoint.get(entry.what.point)?.meta;
        if (meta) {
          key = 'c:' + meta.id;
          circuitId = meta.id;
          title = circuitText(meta);
          order = meta.order;
        }
      }
      if (q) {
        const hay = norm([entry.label, t(entry.name), entry.note, title].filter(Boolean).join(' '));
        if (!hay.includes(q)) continue;
      }
      let g = map.get(key);
      if (!g) { g = { order, circuitId, title, remaining: 0, entries: [] }; map.set(key, g); }
      g.remaining += entry.remaining;
      g.entries.push(entry);
    }
    return [...map.entries()]
      .sort((a, b) => a[1].order - b[1].order)
      .map(([key, g]) => ({ key, circuitId: g.circuitId, title: g.title, remaining: g.remaining, entries: g.entries }));
  });

  type PlacedRow = {
    key: string;
    floorId: number;
    floorLabel: string;
    here: boolean;
    itemId: number | null;
    circuitId: number | null;
    what: Placed;
    label: string;
    name: string;
    note: string;
    drawing: string;
    x: number;
    y: number;
  };
  /** Symboles déjà posés (ce niveau d'abord, puis les autres niveaux) pour retrouver un point d'un clic. */
  const placedRows = $derived.by<PlacedRow[]>(() => {
    if (!plan || !floor) return [];
    const q = norm(placeQuery.trim());
    const rows: PlacedRow[] = [];
    const currentFloorName = floorName(floor);
    for (const item of plan.items) {
      const cid = placedCircuitId(item.what);
      const cTitle = cid !== null ? circuitText(circuitLookup.metaByCircuit.get(cid)!) : '';
      // La note n'est plus écrite sur le plan, mais la liste la montre et la recherche la trouve.
      const itemNote = item.what.t === 'point' ? circuitLookup.byPoint.get(item.what.point)?.point.note ?? '' : '';
      if (q) {
        const hay = norm([item.label, t(item.name), itemNote, currentFloorName, cTitle].filter(Boolean).join(' '));
        if (!hay.includes(q)) continue;
      }
      rows.push({
        key: `here:${item.id}`,
        floorId: floor.id,
        floorLabel: currentFloorName,
        here: true,
        itemId: item.id,
        circuitId: cid,
        what: item.what,
        label: item.label,
        name: item.name,
        note: itemNote,
        drawing: item.drawing,
        x: item.x,
        y: item.y,
      });
    }
    for (const f of floors) {
      if (f.id === floor.id) continue;
      const fname = floorName(f);
      for (const p of f.placements) {
        let label = '', name = 'kind.appliance', note = '', drawing = 'appliance';
        if (p.what.t === 'board') {
          label = view.labels.boards[String(p.what.board)] ?? '';
          name = 'plan.board';
          drawing = 'board';
        } else if (p.what.t === 'button') {
          label = view.labels.branches[String(p.what.branch)] ?? '';
          name = 'kind.control_pushbutton';
          drawing = 'control_pushbutton';
        } else if (p.what.t === 'intermediate') {
          label = view.labels.points[String(p.what.point)] ?? '';
          name = 'kind.control_intermediate';
          drawing = 'control_intermediate';
        } else {
          const pt = circuitLookup.byPoint.get(p.what.point)?.point;
          label = view.labels.points[String(p.what.point)] ?? '';
          name = pt ? 'kind.' + pt.kind : 'kind.appliance';
          note = pt?.note ?? '';
          drawing = pt?.kind ?? 'appliance';
        }
        const cid = placedCircuitId(p.what);
        const cTitle = cid !== null ? circuitText(circuitLookup.metaByCircuit.get(cid)!) : '';
        if (q) {
          const hay = norm([label, t(name), note, fname, cTitle].filter(Boolean).join(' '));
          if (!hay.includes(q)) continue;
        }
        rows.push({
          key: `other:${f.id}:${p.id}`,
          floorId: f.id,
          floorLabel: fname,
          here: false,
          itemId: null,
          circuitId: cid,
          what: p.what,
          label,
          name,
          note,
          drawing,
          x: p.x,
          y: p.y,
        });
      }
    }
    return rows;
  });

  type PlacedGroup = { key: string; circuitId: number | null; title: string; rows: PlacedRow[] };
  /** « Déjà placés » regroupé par circuit, pour pouvoir surligner un circuit même une fois tout posé. */
  const placedGroups = $derived.by<PlacedGroup[]>(() => {
    if (!placedRows.length) return [];
    const map = new Map<string, { order: number; circuitId: number | null; title: string; rows: PlacedRow[] }>();
    for (const row of placedRows) {
      let key = 'other', title = '', order = 9999;
      if (row.what.t === 'board') {
        key = 'boards'; title = t('plan.boardsGroup'); order = -1;
      } else if (row.circuitId !== null) {
        const meta = circuitLookup.metaByCircuit.get(row.circuitId);
        if (meta) { key = 'c:' + meta.id; title = circuitText(meta); order = meta.order; }
      }
      let g = map.get(key);
      if (!g) { g = { order, circuitId: row.circuitId, title, rows: [] }; map.set(key, g); }
      g.rows.push(row);
    }
    return [...map.entries()]
      .sort((a, b) => a[1].order - b[1].order)
      .map(([key, g]) => ({ key, circuitId: g.circuitId, title: g.title, rows: g.rows }));
  });

  // Le filigrane : jamais le niveau affiché lui-même ; un niveau supprimé n'est plus trouvé.
  const ghostFloor = $derived(floors.find((f) => f.id === ghostId && f.id !== floor?.id) ?? null);
  const ghostFloorDraw = $derived.by(() => {
    if (!ghostFloor) return null;
    const wallById = new Map(ghostFloor.walls.map((w) => [w.id, w]));
    const openings: { x1: number; y1: number; x2: number; y2: number; thick: number; solid: Stroke[]; dashed: Stroke[] }[] = [];
    for (const o of ghostFloor.openings) {
      const w = wallById.get(o.wall);
      if (!w) continue;
      const dx = w.x2 - w.x1, dy = w.y2 - w.y1, len = Math.hypot(dx, dy);
      if (len < 1) continue;
      const ux = dx / len, uy = dy / len;
      const slot: OpeningSlot = {
        wall: w.id, at: o.at, width: o.width_cm, thick: THICKNESS[w.kind], ux, uy,
        x1: w.x1 + ux * o.at, y1: w.y1 + uy * o.at,
        x2: w.x1 + ux * (o.at + o.width_cm), y2: w.y1 + uy * (o.at + o.width_cm),
      };
      const lines = openingPreviewLines(slot, o.kind, o.flip);
      openings.push({ x1: slot.x1, y1: slot.y1, x2: slot.x2, y2: slot.y2, thick: slot.thick, ...lines });
    }
    const stairs = ghostFloor.stairs.map((s) => stairPreview(s));
    return { walls: ghostFloor.walls, openings, stairs };
  });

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
  /** Le centre de ce que l'écran montre (hors fiche de droite), sur la demi-grille : là où se pose une image ou une zone. */
  const middle = (): P => (cam ? { x: movePlan(cam.x + roomW() / cam.k / 2), y: movePlan(cam.y + h / cam.k / 2) } : { x: PLAN_MAX / 2, y: PLAN_MAX / 2 });
  async function importImage(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file || !plan) return;
    localError = ''; reading = true; clearNotice();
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
  /** Couleur hex d'une clé de zone (`plan.zone_colors`). */
  const zoneFill = (key: string) => plan?.zone_colors.find(([k]) => k === key)?.[1] ?? '#f2d35c';
  let hidden = $state<number[]>([]);
  const bgHidden = $derived(!!floor && hidden.includes(floor.id));
  /** Visibilité locale du fond (session), pour s'adapter aux scans très pâles ou très chargés. */
  let bgOpacity = $state(0.35);
  /** Inclinaison affichée en direct pendant le glisser du curseur, validée au relâchement en une seule commande. */
  let bgAnglePreview = $state<number | null>(null);
  let bgDropping = $state(false);
  let gauge = $state<{ a: P; b: P | null; text: string } | null>(null);
  let fileInput = $state<HTMLInputElement>();
  let reading = $state(false);
  let localError = $state('');
  // Le numéro et le nombre de pages vivent à part : la fiche qui se ferme (transition de sortie) le lit encore après `pdfPending = null`.
  let pdfPending = $state<{ doc: PdfDocument } | null>(null);
  let pdfPage = $state(1);
  let pdfPages = $state(1);
  function cancelPdf() {
    pdfPending?.doc.close();
    pdfPending = null;
  }
  $effect(() => () => {
    clearTimeout(noticeTimer);
    cancelCamAnim();
    pdfPending?.doc.close();
  });

  async function commitPdf(e: SubmitEvent) {
    e.preventDefault();
    if (!pdfPending || !plan) return;
    const { doc } = pdfPending;
    const page = pdfPage;
    pdfPending = null;
    localError = ''; reading = true; clearNotice();
    try {
      const data = await doc.render(page);
      if (await background(plan.floor, data)) { hidden = hidden.filter((id) => id !== plan?.floor); choose('calibrate'); }
    } catch (err) {
      localError = t('error.' + (err instanceof FileError ? err.code : 'picture_not_supported'));
    } finally {
      doc.close();
      reading = false;
    }
  }
  async function loadBackgroundFile(file: File) {
    if (!plan) return;
    cancelPdf();
    barMenu = null;
    localError = ''; reading = true; clearNotice();
    try {
      if (isPdf(file)) {
        const doc = await openPdf(file);
        if (doc.pages > 1) {
          pdfPage = 1;
          pdfPages = doc.pages;
          pdfPending = { doc };
          return;
        }
        try {
          const data = await doc.render(1);
          if (await background(plan.floor, data)) { hidden = hidden.filter((id) => id !== plan?.floor); choose('calibrate'); }
        } finally {
          doc.close();
        }
        return;
      }
      const data = await shrink(file);
      // Aussitôt posée, l'image se met à l'échelle : c'est ce qui la rend utile.
      if (await background(plan.floor, data)) { hidden = hidden.filter((id) => id !== plan?.floor); choose('calibrate'); }
    } catch (err) {
      localError = t('error.' + (err instanceof FileError ? err.code : 'picture_not_supported'));
    } finally {
      reading = false;
    }
  }
  async function importPicture(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (file) await loadBackgroundFile(file);
  }
  const isBgMime = (type: string) => type === 'application/pdf' || type === 'image/jpeg' || type === 'image/png';
  const isBgFile = (file: File) => isPdf(file) || file.type === 'image/jpeg' || file.type === 'image/png' || /\.(png|jpe?g|pdf)$/i.test(file.name);
  function onWrapDragOver(e: DragEvent) {
    const dt = e.dataTransfer;
    if (!dt?.types.includes('Files')) return;
    const items = [...(dt.items ?? [])];
    // On n'intercepte que les images et PDF : un fichier .unifil continue jusqu'à App.svelte.
    if (items.some((it) => it.kind === 'file' && isBgMime(it.type))) {
      e.preventDefault();
      e.stopPropagation();
      bgDropping = true;
    }
  }
  function onWrapDragLeave(e: DragEvent) {
    if (!e.currentTarget || !(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) bgDropping = false;
  }
  async function onWrapDrop(e: DragEvent) {
    bgDropping = false;
    const files = [...(e.dataTransfer?.files ?? [])];
    if (!files.length || files.some((f) => f.name.toLowerCase().endsWith('.unifil'))) return;
    const file = files.find(isBgFile);
    if (!file) return;
    e.preventDefault();
    e.stopPropagation();
    await loadBackgroundFile(file);
  }

  function toggleBackground() {
    if (!floor) return;
    barMenu = null;
    const id = floor.id;
    hidden = hidden.includes(id) ? hidden.filter((x) => x !== id) : [...hidden, id];
    if (tool === 'calibrate' || tool === 'adjust') choose('select');
  }
  async function removeBackground() {
    if (!plan) return;
    barMenu = null;
    choose('select');
    await exec({ type: 'remove_background', floor: plan.floor });
  }
  async function commitMeasure(e: SubmitEvent) {
    e.preventDefault();
    const m = gauge;
    const cm = m ? centimetres(m.text) : NaN;
    if (!m?.b || !plan || !Number.isFinite(cm) || cm <= 0) return;
    if (await exec({ type: 'scale_background', floor: plan.floor, x1: m.a.x, y1: m.a.y, x2: m.b.x, y2: m.b.y, length_cm: cm })) choose('select');
  }
  /** Redresse ou tourne le fond ; l'angle reste entre -180 et 180 degrés. */
  function setBackgroundAngle(angle: number) {
    bgAnglePreview = null;
    if (!bg || !plan || !Number.isFinite(angle)) return;
    const a = ((((angle + 180) % 360) + 360) % 360) - 180;
    exec({ type: 'place_background', floor: plan.floor, x: bg.x, y: bg.y, scale: bg.scale, angle: Math.round(a * 10) / 10 });
  }

  let wallFrom = $state<P | null>(null);
  /** Le pointeur sur le plan, aimanté (pour murs, escaliers, meubles, mise à l'échelle). */
  let hover = $state<(P & { angle?: number }) | null>(null);
  /** Résultat complet de l'aimantation des murs (coin, jonction en T, lignes guides). */
  let wallSnap = $state<WallSnap | null>(null);
  /** Où le symbole armé se poserait : collé au mur proche, sinon sur la grille. */
  let ghost = $state<Spot | null>(null);
  /** Où l'ouverture de l'outil en cours se poserait. */
  let aim = $state<OpeningSlot | null>(null);
  /** Inversion gauche/droite (bit 0) mémorisée pendant la pose d'une ouverture (touche R). */
  let aimHinge = $state(false);
  let sel = $state<Sel | null>(null);
  let naming = $state<{ x: number; y: number; name: string } | null>(null);
  let space = $state(false);
  type Drag =
    | { t: 'pan'; x0: number; y0: number; cx: number; cy: number; pointerId?: number }
    | { t: 'item' | 'room' | 'stair' | 'furniture' | 'image' | 'zone'; id: number; dx: number; dy: number; x: number; y: number; angle: number; mount?: Mount | null; sx0: number; sy0: number; active: boolean; moved: boolean }
    | { t: 'opening'; id: number; kind: OpeningKind; flip: number; width: number; slot: OpeningSlot | null; sx0: number; sy0: number; active: boolean; moved: boolean }
    | { t: 'background'; x0: number; y0: number; bx: number; by: number; x: number; y: number; sx0: number; sy0: number; active: boolean; moved: boolean }
    | { t: 'corner'; fx: number; fy: number; x: number; y: number; sx0: number; sy0: number; active: boolean; moved: boolean }
    | { t: 'resizeRect'; kind: 'furniture' | 'zone' | 'image' | 'stairStraight'; id: number; corner: 0 | 1 | 2 | 3; orig: { x: number; y: number; w: number; h: number; angle: number }; x: number; y: number; w: number; h: number; moved: boolean }
    | { t: 'rotate'; kind: 'item' | 'furniture' | 'zone' | 'image' | 'stair'; id: number; cx: number; cy: number; origAngle: number; angle: number; moved: boolean }
    | { t: 'resizeOpening'; id: number; wall: WallSegment; kind: OpeningKind; flip: number; side: 'start' | 'end'; origAt: number; origW: number; slot: OpeningSlot; moved: boolean }
    | { t: 'resizeStair'; id: number; shape: 'quarter' | 'winder' | 'spiral'; handle: QuarterStairHandle | 'radius'; orig: { x: number; y: number; width_cm: number; length_cm: number; length2_cm: number; angle: number; mirror: boolean }; x: number; y: number; width_cm: number; length_cm: number; length2_cm: number; moved: boolean }
    | { t: 'drawZone'; x0: number; y0: number; x1: number; y1: number; sx0: number; sy0: number; moved: boolean }
    | { t: 'list'; what: Placed; drawing: string; label: string; mount: Mount | null; x0: number; y0: number; active: boolean }
    | { t: 'label'; id: number; ix: number; iy: number; gx: number; gy: number; x: number; y: number; sx0: number; sy0: number; active: boolean; moved: boolean };
  let drag = $state<Drag | null>(null);
  /** Le quadrillage ne sert qu'à dessiner : outil de pose pris, élément en main, ou élément qu'on glisse ou étire. */
  const gridOn = $derived(!!armed || !['select', 'calibrate', 'adjust'].includes(tool)
    || (!!drag && drag.t !== 'pan' && drag.t !== 'background' && drag.t !== 'corner' && drag.t !== 'label' && ('active' in drag ? drag.active : drag.moved)));
  /** Le geste est relâché, la commande part : plus rien ne bouge jusqu'à la réponse. */
  let released = false;
  let skipClick = false;
  // Glisser depuis « À placer » (docs/04-ux.md, « Mouvement », glisser-déposer) : une carte suit le pointeur, la ligne
  // d'origine pâlit, l'aperçu collé au mur montre où le symbole se posera ; au lâcher, la carte rejoint le symbole
  // posé, ou retourne à sa ligne si rien n'est posé.
  let card = $state<ReturnType<typeof DragCard>>();
  const listDrag = $derived(drag?.t === 'list' && drag.active ? drag : null);
  const listHeld = $derived(listDrag ? { drawing: draw(listDrag.drawing), label: listDrag.label } : null);
  /** Le pointeur est sur le plan : le lâcher poserait le symbole. */
  let listOver = $state(false);
  /** La ligne d'où part le glisser, et ce que la carte emporte encore après le lâcher (sa ligne reste pâle). */
  let listSource: HTMLElement | null = null;
  let flying = $state<Placed | null>(null);
  /** Où un symbole posé est dessiné à l'écran : sa place et sa taille viennent du cœur, vues par la caméra. */
  function itemBox(item: ItemView): Box | null {
    const r = stageRect ?? stage?.getBoundingClientRect(), c = camGoal ?? liveCam ?? cam;
    if (!r || !c) return null;
    const k = c.k * uiZoom(), side = size * k;
    return { x: r.left + (marksOf(item, item).sx - c.x) * k - side / 2, y: r.top + (marksOf(item, item).sy - c.y) * k - side / 2, w: side, h: side };
  }

  const selItem = $derived(sel?.t === 'item' ? plan?.items.find((i) => i.id === sel!.id) : undefined);
  const selWall = $derived(sel?.t === 'wall' ? plan?.walls.find((i) => i.id === sel!.id) : undefined);
  const selRoom = $derived(sel?.t === 'room' ? plan?.rooms.find((i) => i.id === sel!.id) : undefined);
  const selOpening = $derived(sel?.t === 'opening' ? plan?.openings.find((i) => i.id === sel!.id) : undefined);
  const selOpeningWallLen = $derived.by(() => {
    if (!selOpening || !plan) return 0;
    const w = plan.walls.find((x) => x.id === selOpening.wall);
    return w ? Math.round(Math.hypot(w.x2 - w.x1, w.y2 - w.y1)) : 0;
  });
  const selStair = $derived(sel?.t === 'stair' ? plan?.stairs.find((i) => i.id === sel!.id) : undefined);
  const selFurniture = $derived(sel?.t === 'furniture' ? plan?.furniture.find((i) => i.id === sel!.id) : undefined);
  const selImage = $derived(sel?.t === 'image' ? plan?.images.find((i) => i.id === sel!.id) : undefined);
  const selZone = $derived(sel?.t === 'zone' ? plan?.zones.find((i) => i.id === sel!.id) : undefined);
  const armedEntry = $derived(plan?.to_place.find((e) => same(e.what, armed)));
  const furnChoice = $derived(tool === 'furniture' && furnitureKey ? plan?.furniture_choices.find((c) => c.key === furnitureKey) ?? null : null);

  /** Informations du modèle associées au symbole choisi (circuit, câble, point éditable, tableau). */
  const selItemInfo = $derived.by(() => {
    if (!selItem) return null;
    const what = selItem.what;
    if (what.t === 'board') {
      const board = view.document.boards.find((b) => b.id === what.board);
      if (!board) return null;
      const diffIds = new Set(view.document.differentials.filter((d) => d.board === board.id).map((d) => d.id));
      const circuits = view.document.circuits.filter((c) => c.differential === board.id || diffIds.has(c.differential)).length;
      return { t: 'board' as const, board, circuits };
    }
    if (what.t === 'button') {
      const hit = circuitLookup.byBranch.get(what.branch);
      if (!hit) return null;
      const row = circuitLookup.rowByCircuit.get(hit.circuit.id) ?? null;
      return { t: 'button' as const, circuit: hit.circuit, branch: hit.branch, meta: hit.meta, row };
    }
    const hit = circuitLookup.byPoint.get(what.point);
    if (!hit) return null;
    const row = circuitLookup.rowByCircuit.get(hit.circuit.id) ?? null;
    const kind = circuitLookup.kindByKey.get(hit.point.kind) ?? null;
    return { t: 'point' as const, isIntermediate: what.t === 'intermediate', circuit: hit.circuit, branch: hit.branch, point: hit.point, kind, meta: hit.meta, row };
  });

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
  const targetPlaced = (x: NonNullable<typeof target>): Placed =>
    x.t === 'branch' ? { t: 'button', branch: x.id } : x.t === 'board' ? { t: 'board', board: x.id } : { t: 'point', point: x.id };
  /** Choisir une famille rend ce qu'elle pâlirait (le symbole choisi, l'élément pris), au lieu de revenir sur « Tout ». */
  function pickFamily(f: ShowFamily | null) {
    family = f;
    if (!f) return;
    if ((selItem && filteredOut(selItem.what)) || (target && filteredOut(targetPlaced(target)))) { sel = null; share(null); }
    if (armed && filteredOut(armed)) armed = null;
    if (adding && tool === 'point' && (familyOfKind(adding) ?? f) !== f) choose('select');
  }
  // Ce qu'on choisit ou prend ailleurs (liste « À placer », schéma, recherche) doit se voir : un filtre qui le pâlirait
  // repasse sur « Tout ».
  $effect(() => {
    if (!family) return;
    const wanted: Placed[] = [];
    if (armed) wanted.push(armed);
    if (selItem) wanted.push(selItem.what);
    if (target) wanted.push(targetPlaced(target));
    const addingOut = !!adding && tool === 'point' && (familyOfKind(adding) ?? family) !== family;
    if (addingOut || wanted.some(filteredOut)) family = null;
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

  // Vue 3D du niveau (docs/adr/0053-vue-3d.md) : posée sur le plan, elle partage sa sélection et sa fiche. Son code et
  // Three.js ne sont chargés qu'à la première ouverture. Prendre un outil ou un élément à placer ramène au plan.
  let inHouse = $state(false);
  /** En 3D, à hauteur d'yeux dans une pièce : la souris n'y fait pas la même chose que vue d'en haut. */
  let visiting = $state(false);
  let HouseComp = $state<typeof import('./House3d.svelte').default | null>(null);
  let houseFailed = $state(false);
  /** L'attente est à l'écran, la vue 3D peut se préparer dessous ; puis sa première image est prête. */
  let houseStarted = $state(false), houseReady = $state(false);
  let warmed = false;
  /** La souris ou le clavier arrive sur « 3D » : son code et ses images se préparent avant le clic. */
  async function prepareHouse() {
    if (warmed) return;
    warmed = true;
    try { const m = await import('./House3d.svelte'); HouseComp ??= m.default; await m.warm(); } catch { warmed = false; }
  }
  /** La pièce où commencer, quand la visite se demande depuis sa fiche ; `any` : la première. Oubliée une fois entré. */
  let houseRoom = $state<number | 'any' | null>(null);
  /** Les trois façons de voir le niveau : à plat, en volume vu d'en haut, ou depuis une pièce. */
  type Mode = 'flat' | 'volume' | 'visit';
  const mode = $derived<Mode>(!inHouse ? 'flat' : visiting || houseRoom !== null ? 'visit' : 'volume');
  function setMode(to: Mode) {
    if (to === 'visit' && !plan?.rooms.length) { if (inHouse) imageNotice = t('house.insideNone'); else say(t('house.insideNone'), false); return; }
    if (to === mode) return;
    if (to === 'flat') inHouse = false;
    else if (!inHouse) { houseRoom = to === 'visit' ? 'any' : null; void openHouse(); }
    else if (to === 'visit') { imageNotice = houseView && !houseView.enterHere() ? t('house.insideNone') : ''; }
    else { houseRoom = null; while (houseView?.leave() && visiting) {} }
  }
  /** Ce que montre la vue 3D ; gardé tant qu'on reste sur l'étape. `yard` : ce niveau a un jardin à montrer. */
  let look = $state<HouseLook>({ labels: false, marks: false, grounds: true, through: false, night: false, listed: false }), yard = $state(false);
  async function openHouse() {
    barMenu = null; helpOpen = false; ctx = null;
    choose('select');
    houseFailed = houseStarted = houseReady = false;
    inHouse = true;
    try { HouseComp ??= (await import('./House3d.svelte')).default; } catch { houseFailed = true; return; }
    // Préparer la vue bloque la page : on laisse d'abord l'attente se dessiner.
    requestAnimationFrame(() => requestAnimationFrame(() => (houseStarted = true)));
  }
  $effect(() => { if (tool !== 'select' || armed) inHouse = false; });
  /** Le niveau que montre la 3D : le précédent, tant que le cœur n'a pas envoyé celui qu'on vient de choisir. */
  let lastPlan: typeof plan;
  const housePlan = $derived(plan ? (lastPlan = plan) : lastPlan);
  /** La visite prend l'escalier : le niveau change sans ajouter d'étape au bouton Retour du navigateur. */
  function climbTo(id: number) {
    houseRoom = null;
    history.replaceState(null, '', formatRoute({ screen: 'project', step: 'plan', floor: id }));
    show(id);
  }
  let houseView = $state<{ image: () => Promise<Blob | null>; leave: () => boolean; enterHere: () => boolean; enterRoom: (id?: number) => boolean; zoom: (k: number) => void; whole: () => void }>();
  function visitRoom(id: number) {
    sel = null;
    if (inHouse) { houseView?.enterRoom(id); return; }
    houseRoom = id;
    void openHouse();
  }
  /** Ce qui change la vue sans que son bouton le nomme : dit dans l'infobulle de « Affichage », avec un point. */
  const viewNotes = $derived(inHouse ? [] : [
    ghostFloor ? t('plan.ghostFloor.active', { name: floorName(ghostFloor) }) : '',
    bg && bgHidden ? t('plan.bg.hidden') : '',
  ].filter(Boolean));
  let imageBusy = $state(false), imageNotice = $state('');
  $effect(() => { if (!inHouse) { imageNotice = ''; houseRoom = null; } });
  async function saveHouse() {
    if (imageBusy || !houseView) return;
    imageBusy = true; imageNotice = '';
    try {
      const image = await houseView.image();
      imageNotice = image ? await onimage(image) : t('error.image_write_failed');
    } finally { imageBusy = false; }
  }
  /** La fiche de droite est ouverte (réglages d'un élément, ajustement du fond, ou rappel de sélection croisée). */
  const cardOpen = $derived(
    !!plan && (
      (tool === 'adjust' && !!bg)
      || !!(selItem || selWall || selRoom || selOpening || selStair || selFurniture || selImage || selZone)
      || (!!target && !!targetInfo && !sel && !armed && tool === 'select')
    ),
  );
  /** Largeur visible du plan : la fiche de droite, qui flotte dessus, en couvre la droite. */
  const roomW = () => Math.max(120, w - (cardOpen ? CARD_W : 0));

  /** Le plan se montre tel qu'il sera imprimé (format 24, `docs/adr/0040-plan-a-l-echelle-du-papier.md`) : un
   *  symbole et ses textes ont, en cm du plan, la taille que le cœur leur donne sur la feuille (`PlanScene.sizes`),
   *  quel que soit le zoom. Seule la zone où cliquer garde une taille minimale à l'écran. */
  const fs = $derived(plan?.sizes ?? { symbol: 60, label: 18, room: 22, room_dy: 8 });
  /** « Tout voir », en pixels par centimètre : le repère du zoom affiché et des tailles à l'écran. */
  const wholeK = $derived(plan && w && h ? Math.min(w / plan.bounds.w, h / plan.bounds.h, 1.2) : 1);
  /** À l'écran, en approchant, symboles et textes grandissent moins vite que le plan : la place se dégage (ADR 0040). */
  const seen = $derived(scales((cam?.k ?? wholeK) / wholeK));
  const size = $derived(fs.symbol * seen.symbol);
  const labelSize = $derived(fs.label * seen.label), roomSize = $derived(fs.room * seen.room);
  /** Où se dessine un symbole collé à un mur, depuis sa place, s'il prenait l'angle `angle` : comme `ItemView.at`
   *  dans le cœur, à la taille dessinée à l'écran : sa tige touche toujours le mur. */
  function drawnAt(mount: Mount | null | undefined, angle: number, scale = seen.symbol): [number, number] {
    if (!mount || !plan) return [0, 0];
    const a = ((((angle - (mount.turn % 360)) % 360) + 360) % 360) * Math.PI / 180;
    const pull = mount.offset_cm * (size / plan.symbol_cm - 1);
    return [-Math.sin(a) * pull, Math.cos(a) * pull];
  }
  /** Les places du symbole dessiné et de son repère, venues du cœur ; pendant un geste, suivies là où le symbole ou
   *  son repère est tenu. */
  function marksOf(item: ItemView, p: Spot, scale = seen.symbol) {
    // Un symbole qui touche son mur le touche encore, dessiné plus petit.
    const [dx, dy] = p.angle !== item.angle || item.face ? drawnAt(item.mount, p.angle, scale) : item.at;
    // Le centre du repère : là où la main l'a posé, sinon la place du cœur, rapprochée d'un symbole plus petit.
    const wide = textWidth(item.label, fs.label) / 2;
    const x = item.label_at[0] + (item.label_anchor === 'start' ? wide : item.label_anchor === 'end' ? -wide : 0), y = item.label_at[1] - fs.label * 0.35;
    const [lx, ly] = item.label_moved ? [x, y] : [dx + (x - item.at[0]) * scale, dy + (y - item.at[1]) * scale];
    return { sx: p.x + dx, sy: p.y + dy, lx: p.x + lx, ly: p.y + ly };
  }
  /** Le symbole ou le repère qu'on glisse sort des groupes le temps du geste. */
  const heldId = $derived(drag && (drag.t === 'item' || drag.t === 'label') && drag.moved ? drag.id : null);
  /** Le zoom où la vue s'arrête : les repères se rangent une fois par déplacement, pas à chaque image. */
  let restK = $state(0);
  $effect(() => { const k = cam?.k; if (k) restK = camGoal?.k ?? k; });
  const labels = $derived.by<Mark[]>(() => {
    if (!plan || !restK) return [];
    const zoom = restK / wholeK, s = scales(zoom), room = fs.room * s.room;
    const items = plan.items.filter((i) => i.id !== heldId && !filteredOut(i.what)).map((i) => {
      const m = marksOf(i, i, s.symbol);
      return { id: i.id, drawing: i.drawing, label: i.label, x: m.sx, y: m.sy, wide: i.wide, angle: i.angle, at: [m.lx - m.sx, m.ly - m.sy] as [number, number], moved: i.label_moved };
    });
    const names = plan.rooms.map((r): MarkBox => {
      const x = r.x + r.at[0], y = r.y + r.at[1] + fs.room_dy * s.room, half = textWidth(r.name, room) * 0.46;
      return [x - half, y - room * 0.8, x + half, y + room * 0.2];
    });
    return marks(items, plan.walls, names, { zoom, k: restK, symbol: fs.symbol * s.symbol, label: fs.label * s.label });
  });
  /** Les repères à dessiner : ceux qu'on a rangés, et celui qu'on tient, sous la main. */
  const heldMark = $derived.by<Mark | null>(() => {
    const item = heldId === null ? undefined : plan?.items.find((i) => i.id === heldId);
    if (!item?.label || !drag) return null;
    const m = marksOf(item, held('item', item.id, item.x, item.y, item.angle));
    const [x, y] = drag.t === 'label' ? [item.x + drag.x, item.y + drag.y] : [m.lx, m.ly];
    return { id: item.id, ids: [item.id], text: item.label, x, y, lead: null };
  });
  /** Approche un groupe jusqu'à ce que chaque symbole ait son repère. */
  function openGroup(mark: Mark) {
    const all = plan?.items.filter((i) => mark.ids.includes(i.id)) ?? [];
    if (!all.length || !cam) return;
    const k = Math.max(cam.k, wholeK * APART * 1.05), x = all.reduce((n, i) => n + i.x, 0) / all.length, y = all.reduce((n, i) => n + i.y, 0) / all.length;
    moveTo({ k, x: x - roomW() / (2 * k), y: y - h / (2 * k) });
  }
  /** Où un clic sur un nom de pièce a mené : un second clic, sans avoir bougé, montre de nouveau tout le niveau. */
  let nearRoom: { id: number; cam: PlanCamera } | null = null;
  function approachRoom(id: number) {
    const r = plan?.rooms.find((x) => x.id === id);
    if (!r || !cam) return;
    const c = cam;
    if (nearRoom?.id === id && !camAnim && Math.abs(nearRoom.cam.k - c.k) < 1e-6 && Math.abs(nearRoom.cam.x - c.x) < 1 && Math.abs(nearRoom.cam.y - c.y) < 1) { nearRoom = null; fit(true); return; }
    const W = roomW(), k = Math.max(c.k, wholeK * APART * 1.05, Math.min(W / 570, h / 380, 3.2)), x = r.x + r.at[0], y = r.y + r.at[1];
    moveTo({ k, x: x - W / (2 * k), y: y - h / (2 * k) });
    nearRoom = { id, cam: camGoal ?? cam };
  }
  const SYMBOL_SIZES: SymbolSize[] = ['small', 'normal', 'large'];
  const symbolSize = $derived<SymbolSize>(view.document.meta.symbol_size ?? 'normal');
  const px = (n: number) => n / (cam?.k ?? 1);
  /** Épaisseur de trait des symboles, posée une seule fois sur `<svg>` via `--sy-sw` (jamais sur chaque symbole). */
  const symbolStrokeWidth = $derived(Math.max(1.6, (1.4 * 40) / (size * (cam?.k ?? 1))));
  const hint = $derived(inHouse ? imageNotice || (visiting && look.night ? t('light.notice') : '') : armedEntry ? t('plan.hint.place', { name: [armedEntry.label, t(armedEntry.name)].filter(Boolean).join(' ') }) + (armedEntry.mount ? ' ' + t('plan.hint.stick') : '')
    : isWall(tool) ? t(wallFrom ? 'plan.hint.wallNext' : 'plan.hint.wall') : tool === 'room' ? t('plan.hint.room')
    : isOpening(tool) ? t(
      canFlipHinge(tool) && canFlipSide(tool) ? 'plan.hint.openingFlip'
        : canFlipSide(tool) ? 'plan.hint.openingSide'
        : canFlipHinge(tool) ? 'plan.hint.openingHinge'
        : 'plan.hint.opening',
      { name: t('plan.opening.' + tool) },
    ) : tool === 'stair' ? t('plan.hint.stair')
    : tool === 'zone' ? t('plan.hint.zone')
    : tool === 'furniture' && furnitureKey ? t('plan.hint.furniture', { name: t('furniture.' + furnitureKey) })
    : tool === 'point' && adding && addTarget ? t('plan.hint.add', { name: t('kind.' + adding), circuit: addTarget.letter }) + (plan?.kind_mounts[adding] ? ' ' + t('plan.hint.stick') : '')
    : tool === 'calibrate' ? t(!gauge ? 'plan.hint.calibrate1' : !gauge.b ? 'plan.hint.calibrate2' : 'plan.hint.calibrate3')
    : tool === 'adjust' ? t('plan.hint.adjust') : '');

  /** Libellé court de la pilule de mode actif en haut du canevas ; vide en mode sélection. */
  const modeLabel = $derived.by(() => {
    if (armedEntry) {
      const name = [armedEntry.label, t(armedEntry.name)].filter(Boolean).join(' ');
      const rest = armedEntry.total > 1 ? ' · ' + t('plan.left', { n: armedEntry.remaining, total: armedEntry.total }) : '';
      return t('plan.mode.place', { name }) + rest;
    }
    if (tool === 'point' && adding && addTarget) return t('plan.mode.add', { name: t('kind.' + adding), circuit: circuitText(addTarget) });
    if (isWall(tool)) return t(wallFrom ? 'plan.mode.wallNext' : 'plan.mode.wallStart', { tool: t('plan.tool.' + tool) });
    if (isOpening(tool)) return t('plan.mode.opening', { name: t('plan.opening.' + tool) });
    if (tool === 'stair') return t('plan.mode.place', { name: t('plan.tool.stair') });
    if (tool === 'room') return t('plan.tool.room');
    if (tool === 'zone') return t('plan.mode.zone');
    if (tool === 'furniture' && furnitureKey) return t('plan.mode.place', { name: t('furniture.' + furnitureKey) });
    if (tool === 'calibrate') return t('plan.bg.calibrate');
    if (tool === 'adjust') return t('plan.bg.adjust');
    return '';
  });

  const path = (lines: Stroke[]) => lines.map((l) => 'M' + l.map((p) => p.join(' ')).join('L')).join('');

  /** Le zoom affiché : 100 % quand tout le niveau tient dans la zone (« Tout voir », fiche fermée). */
  const zoomPercent = $derived.by(() => {
    const c = miniCam ?? cam, b = plan?.bounds;
    return c && b && w && h ? Math.round((c.k / wholeK) * 100) : 100;
  });
  function fit(animate = false, b = plan?.bounds) {
    if (!b || !w || !h) return;
    const W = roomW(), k = Math.min(W / b.w, h / b.h, 1.2);
    moveTo({ k, x: b.x - (W / k - b.w) / 2, y: b.y - (h / k - b.h) / 2 }, animate);
  }
  // Changement de niveau piloté depuis l'extérieur (Retour / Avancer du navigateur) : on sauve la vue précédente
  // et on laisse le niveau ciblé restaurer sa propre caméra gardée en mémoire.
  let activeFloorId: number | null = null;
  $effect(() => {
    const id = floor?.id ?? null;
    if (id === activeFloorId) return;
    const prev = activeFloorId;
    activeFloorId = id;
    if (prev !== null) {
      untrack(() => {
        if (liveCam ?? cam) cameras?.set(prev, { ...(liveCam ?? cam!), w });
        panel = null; barMenu = null; ctx = null; helpOpen = false;
        sel = null; wallFrom = null; wallTyped = ''; naming = null; hover = null; wallSnap = null; ghost = null; aim = null; hoveredItem = null;
        cancelCamAnim();
        clearCamGestureTimers();
        liveCam = null;
        miniCam = null;
        camGesturing = false;
        if (worldEl) worldEl.style.transform = '';
        cam = null;
      });
    }
  });
  // À l'ouverture d'un niveau : on retrouve la caméra où on l'avait laissée, sinon « Tout voir ».
  $effect(() => {
    if (w && h && plan && !cam) {
      untrack(() => {
        const saved = cameras?.get(plan.floor);
        // La colonne se replie parfois juste après : la vue gardée revient au même centre, l'effet de largeur fait le reste.
        if (saved) cam = boundedCam({ k: saved.k, x: saved.x + ((saved.w ?? w) - w) / (2 * saved.k), y: saved.y });
        else fit(false);
      });
    }
  });
  // Mémorise la caméra du niveau courant tant que le projet reste ouvert.
  $effect(() => {
    const c = cam, f = plan?.floor;
    if (c && f !== undefined) cameras?.set(f, { ...c, w: untrack(() => w) });
  });

  // Quand la largeur de la zone de travail change (colonne repliée/dépliée, fenêtre), on garde le centre visible.
  let prevW = 0;
  $effect(() => {
    const nw = w;
    if (prevW && nw && nw !== prevW && cam) {
      const dw = nw - prevW;
      untrack(() => {
        if (!cam) return;
        commitLiveCam();
        cancelCamAnim();
        cam = boundedCam({ ...cam, x: cam.x - dw / (2 * cam.k) });
      });
    }
    prevW = nw;
  });

  /** Boîte englobante (en cm) de l'élément choisi, pour qu'il ne reste jamais caché sous la fiche de droite. */
  function selectionBox(): { x1: number; y1: number; x2: number; y2: number } | null {
    if (selItem) { const r = size / 2; return { x1: selItem.x - r, y1: selItem.y - r, x2: selItem.x + r, y2: selItem.y + r }; }
    if (selWall) return { x1: Math.min(selWall.x1, selWall.x2), y1: Math.min(selWall.y1, selWall.y2), x2: Math.max(selWall.x1, selWall.x2), y2: Math.max(selWall.y1, selWall.y2) };
    if (selOpening) return { x1: Math.min(selOpening.x1, selOpening.x2), y1: Math.min(selOpening.y1, selOpening.y2), x2: Math.max(selOpening.x1, selOpening.x2), y2: Math.max(selOpening.y1, selOpening.y2) };
    if (selRoom) {
      const x = selRoom.x + selRoom.at[0], y = selRoom.y + selRoom.at[1];
      return { x1: x - 60, y1: y - 25, x2: x + 60, y2: y + 25 };
    }
    const poly = selStair?.outline ?? selFurniture?.outline ?? selImage?.corners ?? selZone?.corners;
    if (poly?.length) {
      let x1 = Infinity, y1 = Infinity, x2 = -Infinity, y2 = -Infinity;
      for (const [x, y] of poly) { x1 = Math.min(x1, x); y1 = Math.min(y1, y); x2 = Math.max(x2, x); y2 = Math.max(y2, y); }
      return { x1, y1, x2, y2 };
    }
    return null;
  }

  /** Ramène l'élément choisi dans la zone visible (à gauche de la fiche), sans changer le zoom. */
  function ensureSelectedVisible() {
    if (!cam || !w || !h) return;
    const box = selectionBox();
    if (!box) return;
    const c = camGoal ?? cam, m = 28, W = roomW();
    const x1 = (box.x1 - c.x) * c.k, x2 = (box.x2 - c.x) * c.k;
    const y1 = (box.y1 - c.y) * c.k, y2 = (box.y2 - c.y) * c.k;
    let dx = 0, dy = 0;
    if (x2 > W - m) dx = (x2 - (W - m)) / c.k;
    if (x1 - dx * c.k < m) dx = (x1 - m) / c.k;
    if (y2 > h - m) dy = (y2 - (h - m)) / c.k;
    if (y1 - dy * c.k < m) dy = (y1 - m) / c.k;
    if (Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5) return;
    moveTo({ ...c, x: c.x + dx, y: c.y + dy }, true);
  }
  $effect(() => {
    const s = sel;
    if (s && cardOpen && !drag) untrack(() => ensureSelectedVisible());
  });

  /** Centre doucement la vue sur un point du plan (hors fiche de droite). */
  function centerOn(x: number, y: number) {
    if (!cam || !w || !h) return;
    const c = camGoal ?? cam;
    moveTo({ k: c.k, x: x - roomW() / (2 * c.k), y: y - h / (2 * c.k) }, true);
  }
  function jumpToPlaced(row: PlacedRow) {
    choose('select');
    if (row.here && row.itemId !== null) {
      sel = { t: 'item', id: row.itemId };
      share(row.itemId);
      centerOn(row.x, row.y);
    } else {
      onselect(placedTarget(row.what));
      show(row.floorId);
    }
  }

  const inside = (e: { clientX: number; clientY: number }) => {
    const r = stageRect ?? stage?.getBoundingClientRect();
    return !!r && e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
  };
  function at(e: { clientX: number; clientY: number }): P {
    const r = stageRect ?? stage!.getBoundingClientRect();
    const c = liveCam ?? cam!, k = c.k * uiZoom();
    return { x: c.x + (e.clientX - r.left) / k, y: c.y + (e.clientY - r.top) / k };
  }

  const corners = $derived.by(() => {
    const seen = new Map<string, P>();
    for (const wall of plan?.walls ?? []) {
      seen.set(`${wall.x1},${wall.y1}`, { x: wall.x1, y: wall.y1 });
      seen.set(`${wall.x2},${wall.y2}`, { x: wall.x2, y: wall.y2 });
    }
    // Calque fantôme actif : on s'aimante aussi sur les coins du niveau de référence pour aligner l'étage.
    if (ghostFloor) {
      for (const wall of ghostFloor.walls) {
        seen.set(`${wall.x1},${wall.y1}`, { x: wall.x1, y: wall.y1 });
        seen.set(`${wall.x2},${wall.y2}`, { x: wall.x2, y: wall.y2 });
      }
    }
    return [...seen.values()];
  });

  /** Colle un symbole au mur proche, dos au mur, du côté du pointeur ; loin d'un mur (ou avec Maj), il va sur la demi-grille (5 cm, ou 1 cm avec Maj) et garde `angle`. */
  function stick(p: P, mount: Mount | null, free: boolean, angle = 0): Spot {
    const near = mount && !free ? nearestWall(p, plan?.walls ?? []) : null;
    if (!mount || !near || near.d > Math.max(50, 20 / cam!.k)) return { x: movePlan(p.x, free), y: movePlan(p.y, free), angle };
    const along = Math.round(near.along / PLAN_MOVE_GRID) * PLAN_MOVE_GRID, nx = -near.uy * near.side, ny = near.ux * near.side;
    const turn = Math.round((Math.atan2(-nx, ny) * 180) / Math.PI) + mount.turn;
    return {
      // `offset_cm` se compte depuis la face du mur, qui est à une demi-épaisseur de son axe.
      x: clampPlan(Math.round(near.wall.x1 + near.ux * along + nx * (near.wall.thickness_cm / 2 + mount.offset_cm))),
      y: clampPlan(Math.round(near.wall.y1 + near.uy * along + ny * (near.wall.thickness_cm / 2 + mount.offset_cm))),
      angle: ((turn % 360) + 360) % 360,
    };
  }

  /** Une télé se colle au mur comme une prise, son dos contre lui ; les autres meubles se posent librement. */
  function furnMount(key: string, depth?: number): Mount | null {
    const c = plan?.furniture_choices.find((x) => x.key === key);
    return c?.on_wall ? { turn: 0, offset_cm: Math.ceil((depth ?? c.depth_cm) / 2) } : null;
  }

  /** Où une ouverture de cette largeur se poserait sur le mur proche du pointeur. */
  function slotAt(p: P, width: number, free = false): OpeningSlot | null {
    const near = nearestWall(p, plan?.walls ?? []);
    if (!near || near.d > Math.max(60, 24 / cam!.k) || near.len < 30) return null;
    const len = Math.round(near.len), wide = Math.min(width, len);
    const step = free ? 1 : PLAN_MOVE_GRID;
    const atPos = Math.max(0, Math.min(len - wide, Math.round((near.along - wide / 2) / step) * step));
    const { wall, ux, uy } = near;
    return {
      wall: wall.id,
      at: atPos,
      width: wide,
      thick: wall.thickness_cm,
      ux,
      uy,
      x1: wall.x1 + ux * atPos,
      y1: wall.y1 + uy * atPos,
      x2: wall.x1 + ux * (atPos + wide),
      y2: wall.y1 + uy * (atPos + wide),
      side: near.side < 0 ? -1 : 1,
      wallLen: len,
    };
  }
  /** Orientation initiale (`flip`) d'une ouverture d'après son type, le côté du pointeur et `aimHinge`. */
  function openingAimFlip(kind: OpeningKind, s: OpeningSlot | null, hinge: boolean): number {
    return (canFlipHinge(kind) && hinge ? 1 : 0) | (canFlipSide(kind) && s?.side === -1 ? 2 : 0);
  }

  function zoom(f: number, cx = roomW() / 2, cy = h / 2) {
    if (!cam) return;
    commitLiveCam();
    cancelCamAnim();
    const minK = currentMinZoom();
    const k = Math.max(minK, Math.min(4, cam.k * f));
    cam = boundedCam({ k, x: cam.x + cx / cam.k - cx / k, y: cam.y + cy / cam.k - cy / k });
  }
  // La molette déplace, Ctrl + molette (ou pincer) zoome sous le pointeur, comme à l'étape Installation.
  // Les deltas reçus entre deux images sont regroupés en un seul `requestAnimationFrame` sur `.world`,
  // puis reportés dans le `viewBox` une fois le geste arrêté.
  function wheel(node: HTMLElement) {
    const flush = () => {
      wheelRaf = 0;
      const pw = pendingWheel;
      pendingWheel = null;
      if (!pw || !cam) return;
      const z = uiZoom();
      let next = liveCam ?? cam;
      if (pw.dx || pw.dy) next = boundedCam({ ...next, x: next.x + pw.dx / z / next.k, y: next.y + pw.dy / z / next.k });
      if (pw.zoomLog) {
        const r = stageRect ?? node.getBoundingClientRect();
        const cx = (pw.cx - r.left) / z, cy = (pw.cy - r.top) / z;
        const minK = currentMinZoom();
        const k = Math.max(minK, Math.min(4, next.k * Math.exp(pw.zoomLog)));
        next = boundedCam({ k, x: next.x + cx / next.k - cx / k, y: next.y + cy / next.k - cy / k });
      }
      applyLiveCam(next);
      clearTimeout(wheelCommitTimer);
      wheelCommitTimer = setTimeout(commitLiveCam, WHEEL_COMMIT_MS);
    };
    const on = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      if (ctx) ctx = null;
      cancelCamAnim();
      if (!pendingWheel) pendingWheel = { dx: 0, dy: 0, zoomLog: 0, cx: e.clientX, cy: e.clientY };
      if (e.ctrlKey || e.metaKey) {
        const curK = (liveCam ?? cam).k;
        const speed = planZoomSpeed(curK, currentMinZoom());
        pendingWheel.zoomLog += -e.deltaY * 0.008 * speed;
        pendingWheel.cx = e.clientX;
        pendingWheel.cy = e.clientY;
      } else {
        pendingWheel.dx += e.deltaX;
        pendingWheel.dy += e.deltaY;
      }
      if (!wheelRaf) wheelRaf = requestAnimationFrame(flush);
    };
    node.addEventListener('wheel', on, { passive: false });
    return { destroy: () => { node.removeEventListener('wheel', on); clearCamGestureTimers(); } };
  }

  /** Pose un symbole. Depuis la liste armée, on enchaîne : le même tant qu'il en reste, puis le suivant. */
  async function place(what: Placed, spot: Spot) {
    if (!plan) return;
    const index = plan.to_place.findIndex((e) => same(e.what, what));
    if (!(await exec({ type: 'place', floor: plan.floor, what, x: spot.x, y: spot.y, angle: spot.angle })) || !armed) return;
    const list = current()?.to_place ?? [];
    // L'interrupteur d'une lampe qu'on vient d'ajouter : une fois posé, l'outil revient à la lampe.
    if (tool === 'point') { armed = list.some((e) => same(e.what, what)) ? what : null; return; }
    armed = list.some((e) => same(e.what, what)) ? what : (list[Math.min(Math.max(index, 0), list.length - 1)]?.what ?? null);
  }

  /** Ajoute un point du type pris au bout du circuit choisi, posé ici ; il devient l'élément choisi des deux étapes. */
  async function addPoint(kind: string, spot: Spot) {
    const circuit = addTarget?.id;
    if (!plan || circuit === undefined) return;
    if (!(await exec({ type: 'add_point_on_plan', circuit, kind, floor: plan.floor, x: spot.x, y: spot.y, angle: spot.angle }))) return;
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

  const startPan = (e: PointerEvent) => {
    commitLiveCam();
    cancelCamAnim();
    try { stage?.setPointerCapture(e.pointerId); } catch {}
    drag = { t: 'pan', x0: e.clientX, y0: e.clientY, cx: cam!.x, cy: cam!.y, pointerId: e.pointerId };
  };

  async function down(e: PointerEvent) {
    commitLiveCam();
    if (!cam || !plan) return;
    ctx = null; barMenu = null; helpOpen = false;
    if (naming) await commitName();
    if (e.button === 1 || (e.button === 0 && space)) { e.preventDefault(); startPan(e); return; }
    if (e.button !== 0) return;
    const p = at(e);
    if (armed) { await place(armed, stick(p, armedEntry?.mount ?? null, e.shiftKey)); return; }
    if (isOpening(tool)) {
      const s = slotAt(p, WIDTHS[tool], e.shiftKey);
      if (s) await exec({ type: 'add_opening', wall: s.wall, kind: tool, at: s.at, flip: openingAimFlip(tool, s, aimHinge) });
    } else if (tool === 'stair') {
      // L'escalier posé est aussitôt choisi : sa taille et son sens se règlent dans la fiche.
      if (await exec({ type: 'add_stair', floor: plan.floor, x: movePlan(p.x, e.shiftKey), y: movePlan(p.y, e.shiftKey) })) {
        const added = current()?.stairs.at(-1);
        choose('select');
        sel = added ? { t: 'stair', id: added.id } : null;
      }
    } else if (tool === 'calibrate') {
      // Deux points libres, au centimètre : on vise un trait du fond, pas la grille.
      const q = { x: Math.round(p.x), y: Math.round(p.y) };
      if (!gauge || gauge.b) gauge = { a: q, b: null, text: '' };
      else if (Math.hypot(q.x - gauge.a.x, q.y - gauge.a.y) >= PLAN_MIN_WALL) gauge = { ...gauge, b: q };
    } else if (tool === 'adjust' && bg) {
      drag = { t: 'background', x0: p.x, y0: p.y, bx: bg.x, by: bg.y, x: bg.x, y: bg.y, sx0: e.clientX, sy0: e.clientY, active: false, moved: false };
    } else if (tool === 'point' && adding) {
      await addPoint(adding, stick(p, plan.kind_mounts[adding] ?? null, e.shiftKey));
    } else if (tool === 'zone') {
      const x0 = movePlan(p.x, e.shiftKey);
      const y0 = movePlan(p.y, e.shiftKey);
      drag = { t: 'drawZone', x0, y0, x1: x0, y1: y0, sx0: e.clientX, sy0: e.clientY, moved: false };
    } else if (tool === 'furniture' && furnitureKey) {
      // Comme l'escalier : le meuble posé est aussitôt choisi, sa taille et son sens se règlent dans la fiche.
      if (await exec({ type: 'add_furniture', floor: plan.floor, kind: furnitureKey, ...stick(p, furnMount(furnitureKey), e.shiftKey) })) {
        const added = current()?.furniture.at(-1);
        choose('select');
        sel = added ? { t: 'furniture', id: added.id } : null;
      }
    } else if (isWall(tool)) {
      wallTyped = '';
      const s = snapWall(p, corners, plan.walls, cam.k, wallFrom, e.shiftKey, undefined, THICKNESS[WALL_TOOLS[tool]]);
      const from = wallFrom;
      if (!from) { wallFrom = s.p; hover = s.p; wallSnap = s; return; }
      // Un second clic au même endroit annule le mur commencé.
      if (Math.hypot(s.p.x - from.x, s.p.y - from.y) < PLAN_MIN_WALL) { wallFrom = null; return; }
      // Un mur par geste : le suivant se commence d'un nouveau clic, aimanté sur un bout de mur (demande du 14 décembre 2026).
      if (await exec({ type: 'add_wall', floor: plan.floor, x1: from.x, y1: from.y, x2: s.p.x, y2: s.p.y, kind: WALL_TOOLS[tool] })) {
        wallFrom = null;
        wallSnap = null;
      }
    } else if (tool === 'room') {
      e.preventDefault();
      naming = { x: movePlan(p.x, e.shiftKey), y: movePlan(p.y, e.shiftKey), name: '' };
    } else {
      sel = null;
      share(null);
      startPan(e);
    }
  }

  /** Clic sur un élément du plan : on le choisit et on peut le glisser (après le seuil anti-glissement de 6 px). */
  function pick(e: PointerEvent, t: 'item' | 'wall' | 'room' | 'stair' | 'furniture' | 'image' | 'zone', id: number, x = 0, y = 0, angle = 0) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    ctx = null; barMenu = null; helpOpen = false;
    sel = { t, id };
    share(t === 'item' ? id : null);
    if (t === 'wall') return;
    const p = at(e);
    const furn = t === 'furniture' ? plan?.furniture.find((i) => i.id === id) : undefined;
    const mount = t === 'item' ? plan?.items.find((i) => i.id === id)?.mount ?? null : furn && furnMount(furn.kind, furn.depth_cm);
    drag = { t, id, dx: x - p.x, dy: y - p.y, x, y, angle, mount, sx0: e.clientX, sy0: e.clientY, active: false, moved: false };
  }
  /** Saisit le repère d'un symbole pour le déplacer (format 24) ; le symbole, lui, ne bouge pas. */
  function pickLabel(e: PointerEvent, item: ItemView) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    ctx = null; barMenu = null; helpOpen = false;
    sel = { t: 'item', id: item.id };
    share(item.id);
    const b = (e.currentTarget as SVGTextElement).getBBox();
    const x = b.x + b.width / 2 - item.x, y = b.y + b.height / 2 - item.y, p = at(e);
    drag = { t: 'label', id: item.id, ix: item.x, iy: item.y, gx: item.x + x - p.x, gy: item.y + y - p.y, x, y, sx0: e.clientX, sy0: e.clientY, active: false, moved: false };
  }
  const openingFlip = (id: number) => floor?.openings.find((o) => o.id === id)?.flip ?? 0;
  function pickOpening(e: PointerEvent, o: PlanOpening) {
    if (tool !== 'select' || armed || space || e.button !== 0 || !cam) return;
    e.stopPropagation();
    ctx = null; barMenu = null; helpOpen = false;
    sel = { t: 'opening', id: o.id };
    share(null);
    drag = { t: 'opening', id: o.id, kind: o.kind, flip: openingFlip(o.id), width: o.width_cm, slot: null, sx0: e.clientX, sy0: e.clientY, active: false, moved: false };
  }
  function grab(e: PointerEvent, c: P) {
    if (e.button !== 0) return;
    e.stopPropagation();
    ctx = null;
    drag = { t: 'corner', fx: c.x, fy: c.y, x: c.x, y: c.y, sx0: e.clientX, sy0: e.clientY, active: false, moved: false };
  }
  function grabRectCorner(e: PointerEvent, kind: 'furniture' | 'zone' | 'image' | 'stairStraight', id: number, corner: 0 | 1 | 2 | 3, orig: { x: number; y: number; w: number; h: number; angle: number }) {
    if (e.button !== 0) return;
    e.stopPropagation();
    ctx = null;
    drag = { t: 'resizeRect', kind, id, corner, orig, x: orig.x, y: orig.y, w: orig.w, h: orig.h, moved: false };
  }
  function grabRotate(e: PointerEvent, kind: 'item' | 'furniture' | 'zone' | 'image' | 'stair', id: number, cx: number, cy: number, origAngle: number) {
    if (e.button !== 0) return;
    e.stopPropagation();
    ctx = null;
    drag = { t: 'rotate', kind, id, cx, cy, origAngle, angle: origAngle, moved: false };
  }
  function grabOpeningEnd(e: PointerEvent, o: PlanOpening, side: 'start' | 'end') {
    if (e.button !== 0 || !plan) return;
    const w = plan.walls.find((x) => x.id === o.wall);
    if (!w) return;
    e.stopPropagation();
    ctx = null;
    const dx = w.x2 - w.x1, dy = w.y2 - w.y1, len = Math.hypot(dx, dy);
    if (len < 1) return;
    const ux = dx / len, uy = dy / len;
    const slot: OpeningSlot = { wall: w.id, at: o.at, width: o.width_cm, thick: o.wall_cm, ux, uy, x1: o.x1, y1: o.y1, x2: o.x2, y2: o.y2, wallLen: Math.round(len) };
    drag = { t: 'resizeOpening', id: o.id, wall: w, kind: o.kind, flip: openingFlip(o.id), side, origAt: o.at, origW: o.width_cm, slot, moved: false };
  }
  function grabStairHandle(e: PointerEvent, s: NonNullable<typeof selStair>, handle: QuarterStairHandle | 'radius') {
    if (e.button !== 0 || s.shape === 'straight') return;
    e.stopPropagation();
    ctx = null;
    const orig = { x: s.x, y: s.y, width_cm: s.width_cm, length_cm: s.length_cm, length2_cm: s.length2_cm, angle: s.angle, mirror: s.mirror };
    drag = { t: 'resizeStair', id: s.id, shape: s.shape, handle, orig, x: s.x, y: s.y, width_cm: s.width_cm, length_cm: s.length_cm, length2_cm: s.length2_cm, moved: false };
  }
  function openCtx(e: MouseEvent, kind: SelKind, id: number) {
    if (tool !== 'select' || armed) return;
    e.preventDefault();
    e.stopPropagation();
    barMenu = null; helpOpen = false;
    sel = { t: kind, id };
    share(kind === 'item' ? id : null);
    const z = uiZoom();
    const x = Math.min(e.clientX / z, window.innerWidth / z - 232);
    const y = Math.min(e.clientY / z, window.innerHeight / z - 200);
    ctx = { sel: { t: kind, id }, x: Math.max(8, x), y: Math.max(8, y) };
  }

  function flushPan() {
    panRaf = 0;
    const pt = pendingPan;
    pendingPan = null;
    if (!pt || drag?.t !== 'pan' || !cam) return;
    const base = liveCam ?? cam, k = base.k * uiZoom();
    applyLiveCam(boundedCam({ ...base, x: drag.cx - (pt.x - drag.x0) / k, y: drag.cy - (pt.y - drag.y0) / k }));
  }

  function move(e: PointerEvent) {
    if (!cam || !stage || released) return;
    const raw = e.getCoalescedEvents?.();
    const ev = raw && raw.length ? raw[raw.length - 1] : e;
    if (drag?.t === 'pan') {
      pendingPan = { x: ev.clientX, y: ev.clientY };
      if (!panRaf) panRaf = requestAnimationFrame(flushPan);
      return;
    }
    const p = at(ev);
    if (drag?.t === 'list') {
      card?.move(ev.clientX, ev.clientY);
      if (Math.hypot(ev.clientX - drag.x0, ev.clientY - drag.y0) > DRAG_THRESHOLD_PX) drag.active = true;
      // L'aperçu collé au mur, comme pour un symbole armé au clic : on voit où il se posera.
      const on = drag.active && inside(ev);
      listOver = on;
      ghost = on ? stick(p, drag.mount, ev.shiftKey) : null;
      return;
    } else if (drag?.t === 'drawZone') {
      if (!drag.moved && Math.hypot(ev.clientX - drag.sx0, ev.clientY - drag.sy0) < DRAG_THRESHOLD_PX) return;
      drag.x1 = movePlan(p.x, ev.shiftKey);
      drag.y1 = movePlan(p.y, ev.shiftKey);
      drag.moved = true;
      return;
    } else if (drag?.t === 'resizeRect') {
      const id = drag.id, kind = drag.kind === 'furniture' ? plan?.furniture.find((m) => m.id === id)?.kind : undefined;
      const [wide, deep] = plan?.furniture_choices.find((c) => c.key === kind)?.bounds ?? [FURNITURE_CM, FURNITURE_CM];
      const bounds = drag.kind === 'furniture'
        ? { minW: wide[0], maxW: wide[1], minH: deep[0], maxH: deep[1] }
        : drag.kind === 'zone'
          ? { minW: ZONE_CM[0], maxW: ZONE_CM[1], minH: ZONE_CM[0], maxH: ZONE_CM[1] }
          : drag.kind === 'image'
            ? { minW: IMAGE_CM[0], maxW: IMAGE_CM[1], minH: IMAGE_CM[0], maxH: IMAGE_CM[1] }
            : { minW: STAIR_WIDTH_CM[0], maxW: STAIR_WIDTH_CM[1], minH: STAIR_FLIGHT_CM[0], maxH: STAIR_FLIGHT_CM[1] };
      const r = resizeRectCorner(drag.orig, drag.corner, p, bounds, drag.kind === 'image', e.shiftKey);
      drag.x = r.x; drag.y = r.y; drag.w = r.w; drag.h = r.h;
      drag.moved = r.w !== drag.orig.w || r.h !== drag.orig.h || r.x !== drag.orig.x || r.y !== drag.orig.y;
      return;
    } else if (drag?.t === 'rotate') {
      const a = angleFromCenter(drag.cx, drag.cy, p, e.shiftKey);
      drag.angle = a;
      drag.moved = a !== drag.origAngle;
      return;
    } else if (drag?.t === 'resizeOpening') {
      const res = resizeOpeningEnd(drag.wall, { at: drag.origAt, width_cm: drag.origW }, drag.side, p, e.shiftKey);
      if (res) {
        drag.slot = res;
        drag.moved = res.at !== drag.origAt || res.width !== drag.origW;
      }
      return;
    } else if (drag?.t === 'resizeStair') {
      if (drag.shape === 'spiral') {
        const d = resizeSpiralStair(drag.orig, p, e.shiftKey);
        drag.width_cm = d;
        drag.moved = d !== drag.orig.width_cm;
      } else if (drag.handle !== 'radius') {
        const res = resizeQuarterStair(drag.orig, drag.handle, p, e.shiftKey);
        drag.x = res.x; drag.y = res.y; drag.width_cm = res.width_cm; drag.length_cm = res.length_cm; drag.length2_cm = res.length2_cm;
        drag.moved = res.width_cm !== drag.orig.width_cm || res.length_cm !== drag.orig.length_cm || res.length2_cm !== drag.orig.length2_cm || res.x !== drag.orig.x || res.y !== drag.orig.y;
      }
      return;
    } else if (drag) {
      if (!drag.active) {
        if (Math.hypot(e.clientX - drag.sx0, e.clientY - drag.sy0) < DRAG_THRESHOLD_PX) return;
        drag.active = true;
      }
      if (drag.t === 'label') {
        const reach = (v: number) => Math.max(-LABEL_REACH_CM, Math.min(LABEL_REACH_CM, Math.round(v)));
        const x = reach(p.x + drag.gx - drag.ix), y = reach(p.y + drag.gy - drag.iy);
        if (x !== drag.x || y !== drag.y) { drag.x = x; drag.y = y; drag.moved = true; }
      } else if (drag.t === 'item' || (drag.t === 'furniture' && drag.mount)) {
        const s = stick({ x: p.x + drag.dx, y: p.y + drag.dy }, drag.mount ?? null, e.shiftKey, drag.angle);
        if (s.x !== drag.x || s.y !== drag.y || s.angle !== drag.angle) { drag.x = s.x; drag.y = s.y; drag.angle = s.angle; drag.moved = true; }
      } else if (drag.t === 'room' || drag.t === 'stair' || drag.t === 'furniture' || drag.t === 'image' || drag.t === 'zone') {
        const x = movePlan(p.x + drag.dx, e.shiftKey), y = movePlan(p.y + drag.dy, e.shiftKey);
        if (x !== drag.x || y !== drag.y) { drag.x = x; drag.y = y; drag.moved = true; }
      } else if (drag.t === 'background') {
        drag.x = Math.round(drag.bx + p.x - drag.x0); drag.y = Math.round(drag.by + p.y - drag.y0); drag.moved = true;
      } else if (drag.t === 'opening') {
        const s = slotAt(p, drag.width, e.shiftKey);
        if (s) { drag.slot = s; drag.moved = true; }
      } else if (drag.t === 'corner') {
        const fx = drag.fx, fy = drag.fy;
        const own = plan?.walls.find((w) => (w.x1 === fx && w.y1 === fy) || (w.x2 === fx && w.y2 === fy));
        const s = snapWall(p, corners, plan?.walls ?? [], cam.k, null, e.shiftKey, { x: fx, y: fy }, own?.thickness_cm ?? 0);
        wallSnap = s;
        drag.x = s.p.x; drag.y = s.p.y; drag.moved = s.p.x !== drag.fx || s.p.y !== drag.fy;
      }
      return;
    }

    const on = inside(e);
    if (on && isWall(tool) && !armed) {
      const s = snapWall(p, corners, plan?.walls ?? [], cam.k, wallFrom, e.shiftKey, undefined, THICKNESS[WALL_TOOLS[tool]]);
      wallSnap = s;
      hover = s.p;
    } else {
      wallSnap = null;
      const needsHover = (tool === 'calibrate' && !!gauge) || (!armed && (tool === 'stair' || (tool === 'furniture' && !!furnitureKey)));
      hover = on && needsHover ? stick(p, tool === 'furniture' && furnitureKey ? furnMount(furnitureKey) : null, e.shiftKey) : null;
    }
    ghost = !on ? null : armedEntry ? stick(p, armedEntry.mount, e.shiftKey)
      : tool === 'point' && adding && plan ? stick(p, plan.kind_mounts[adding] ?? null, e.shiftKey) : null;
    aim = on && !armed && isOpening(tool) ? slotAt(p, WIDTHS[tool], e.shiftKey) : null;
  }

  async function up(e: PointerEvent) {
    const d = drag;
    if (!d || !plan || released) return;
    if (d.t === 'pan') {
      if (panRaf) { cancelAnimationFrame(panRaf); panRaf = 0; }
      if (pendingPan) {
        const pt = pendingPan;
        pendingPan = null;
        if (cam) {
          const base = liveCam ?? cam, k = base.k * uiZoom();
          applyLiveCam(boundedCam({ ...base, x: d.cx - (pt.x - d.x0) / k, y: d.cy - (pt.y - d.y0) / k }));
        }
      }
      if (d.pointerId !== undefined) { try { stage?.releasePointerCapture(d.pointerId); } catch {} }
      commitLiveCam();
      drag = null;
      return;
    }
    released = true;
    try {
      if (d.t === 'item' && d.moved) await exec({ type: 'move_placement', placement: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'label' && d.moved) await exec({ type: 'move_label', placement: d.id, at: [d.x, d.y] });
      else if (d.t === 'room' && !d.moved) approachRoom(d.id);
      else if (d.t === 'room') await exec({ type: 'move_room', room: d.id, x: d.x, y: d.y });
      else if (d.t === 'stair' && d.moved) await exec({ type: 'move_stair', stair: d.id, x: d.x, y: d.y });
      else if (d.t === 'furniture' && d.moved) await exec({ type: 'move_furniture', furniture: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'image' && d.moved) await exec({ type: 'move_image', image: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'zone' && d.moved) await exec({ type: 'move_zone', zone: d.id, x: d.x, y: d.y, angle: d.angle });
      else if (d.t === 'background' && d.moved && bg) await exec({ type: 'place_background', floor: plan.floor, x: d.x, y: d.y, scale: bg.scale, angle: bg.angle });
      else if (d.t === 'opening' && d.moved && d.slot) await exec({ type: 'move_opening', opening: d.id, wall: d.slot.wall, at: d.slot.at });
      else if (d.t === 'corner' && d.moved) await exec({ type: 'move_corner', floor: plan.floor, x: d.fx, y: d.fy, to_x: d.x, to_y: d.y });
      else if (d.t === 'resizeRect' && d.moved) {
        if (d.kind === 'furniture') {
          await exec({ type: 'set_furniture_size', furniture: d.id, width_cm: d.w, depth_cm: d.h });
          if (d.x !== d.orig.x || d.y !== d.orig.y) await exec({ type: 'move_furniture', furniture: d.id, x: d.x, y: d.y, angle: d.orig.angle });
        } else if (d.kind === 'zone') {
          const z = plan.zones.find((x) => x.id === d.id);
          if (z) {
            await exec({ type: 'set_zone', zone: d.id, width_cm: d.w, depth_cm: d.h, color: z.color });
            if (d.x !== d.orig.x || d.y !== d.orig.y) await exec({ type: 'move_zone', zone: d.id, x: d.x, y: d.y, angle: d.orig.angle });
          }
        } else if (d.kind === 'image') {
          const im = plan.images.find((x) => x.id === d.id);
          if (im) {
            await exec({ type: 'set_image', image: d.id, width_cm: d.w, mirror: im.mirror });
            if (d.x !== d.orig.x || d.y !== d.orig.y) await exec({ type: 'move_image', image: d.id, x: d.x, y: d.y, angle: d.orig.angle });
          }
        } else {
          await exec({ type: 'set_stair', stair: d.id, width_cm: d.w, length_cm: d.h, length2_cm: 0, angle: d.orig.angle, mirror: false });
          if (d.x !== d.orig.x || d.y !== d.orig.y) await exec({ type: 'move_stair', stair: d.id, x: d.x, y: d.y });
        }
      } else if (d.t === 'resizeStair' && d.moved) {
        await exec({ type: 'set_stair', stair: d.id, width_cm: d.width_cm, length_cm: d.length_cm, length2_cm: d.length2_cm, angle: d.orig.angle, mirror: d.orig.mirror });
        if (d.x !== d.orig.x || d.y !== d.orig.y) await exec({ type: 'move_stair', stair: d.id, x: d.x, y: d.y });
      } else if (d.t === 'rotate' && d.moved) {
        if (d.kind === 'item') await exec({ type: 'move_placement', placement: d.id, x: d.cx, y: d.cy, angle: d.angle });
        else if (d.kind === 'furniture') await exec({ type: 'move_furniture', furniture: d.id, x: d.cx, y: d.cy, angle: d.angle });
        else if (d.kind === 'zone') await exec({ type: 'move_zone', zone: d.id, x: d.cx, y: d.cy, angle: d.angle });
        else if (d.kind === 'image') await exec({ type: 'move_image', image: d.id, x: d.cx, y: d.cy, angle: d.angle });
        else {
          const s = plan.stairs.find((x) => x.id === d.id);
          if (s) await exec({ type: 'set_stair', stair: d.id, width_cm: s.width_cm, length_cm: s.length_cm, length2_cm: s.length2_cm, angle: d.angle, mirror: s.mirror });
        }
      } else if (d.t === 'resizeOpening' && d.moved) {
        if (d.slot.width !== d.origW) await exec({ type: 'set_opening_width', opening: d.id, width_cm: d.slot.width });
        const after = current()?.openings.find((o) => o.id === d.id);
        if (after && after.at !== d.slot.at) await exec({ type: 'move_opening', opening: d.id, wall: d.slot.wall, at: d.slot.at });
      } else if (d.t === 'drawZone') {
        const rawW = Math.abs(d.x1 - d.x0), rawH = Math.abs(d.y1 - d.y0);
        const dragged = d.moved && (rawW >= ZONE_CM[0] || rawH >= ZONE_CM[0]);
        const cx = dragged ? clampPlan(Math.round((d.x0 + d.x1) / 2)) : d.x0;
        const cy = dragged ? clampPlan(Math.round((d.y0 + d.y1) / 2)) : d.y0;
        if (await exec({ type: 'add_zone', floor: plan.floor, x: cx, y: cy })) {
          const added = current()?.zones.at(-1);
          if (added) {
            const wCm = dragged ? Math.max(ZONE_CM[0], Math.min(ZONE_CM[1], Math.round(rawW))) : DEFAULT_ZONE_CM[0];
            const hCm = dragged ? Math.max(ZONE_CM[0], Math.min(ZONE_CM[1], Math.round(rawH))) : DEFAULT_ZONE_CM[1];
            if (wCm !== added.width_cm || hCm !== added.depth_cm || zoneColor !== added.color) {
              await exec({ type: 'set_zone', zone: added.id, width_cm: wCm, depth_cm: hCm, color: zoneColor });
            }
            choose('select');
            sel = { t: 'zone', id: added.id };
          }
        }
      } else if (d.t === 'list' && d.active) {
        skipClick = true;
        setTimeout(() => (skipClick = false));
        ghost = null;
        const before = new Set(plan.items.map((i) => i.id));
        if (inside(e)) await place(d.what, stick(at(e), d.mount, e.shiftKey));
        // La carte rejoint le symbole posé, là où le cœur le dessine ; si rien n'est posé, elle retourne à sa ligne.
        const added = current()?.items.find((i) => !before.has(i.id));
        const row = listSource?.isConnected ? listSource.getBoundingClientRect() : null;
        const box = added ? itemBox(added) : row && row.width > 0 ? { x: row.left, y: row.top, w: row.width, h: row.height } : null;
        if (card) {
          card.keep();
          flying = d.what;
          card.land(box, () => (flying = null));
        }
      }
    } finally {
      listOver = false;
      drag = null;
      if (d.t === 'corner') wallSnap = null;
      released = false;
    }
  }

  function arm(entry: ToPlace) {
    if (skipClick) return;
    if (chosen === null) chosen = open;
    armed = same(entry.what, armed) ? null : entry.what;
    tool = 'select'; adding = null; wallFrom = null; wallTyped = ''; naming = null; sel = null; wallSnap = null; ctx = null;
    share(null);
  }
  function choose(next: Tool, key: string | null = null) {
    // La famille ouverte d'office ne change plus sous la main dès qu'on prend un outil.
    if (chosen === null) chosen = open;
    tool = next; furnitureKey = next === 'furniture' ? key : null; adding = next === 'point' ? key : null;
    gauge = null; armed = null; wallFrom = null; wallTyped = ''; naming = null; aim = null; aimHinge = false; ghost = null; wallSnap = null; hover = null;
    bgAnglePreview = null; barMenu = null; ctx = null;
    if (next !== 'select') sel = null;
  }
  function closeCard() {
    if (tool === 'adjust') choose('select');
    else { sel = null; share(null); }
  }

  async function commitName(forced?: string) {
    const n = naming;
    naming = null;
    const text = (forced ?? n?.name ?? '').trim();
    if (n && text && plan) await exec({ type: 'add_room', floor: plan.floor, name: text, x: n.x, y: n.y });
  }
  async function removeTarget(s: Sel | null = sel) {
    if (!s) return;
    ctx = null;
    const command: Command = s.t === 'item' ? { type: 'remove_placement', placement: s.id } : s.t === 'wall' ? { type: 'remove_wall', wall: s.id }
      : s.t === 'opening' ? { type: 'remove_opening', opening: s.id } : s.t === 'stair' ? { type: 'remove_stair', stair: s.id }
      : s.t === 'furniture' ? { type: 'remove_furniture', furniture: s.id } : s.t === 'image' ? { type: 'remove_image', image: s.id }
      : s.t === 'zone' ? { type: 'remove_zone', zone: s.id } : { type: 'remove_room', room: s.id };
    if (await exec(command)) {
      if (sel?.t === s.t && sel.id === s.id) sel = null;
      // Pas de message : « Annuler » de la barre du projet le défait (15 décembre 2026, comme sur le schéma).
      if (s.t === 'item') share(null);
    }
  }
  const removeSelected = () => removeTarget(sel);
  const centimetres = (text: string) => Math.round(parseFloat(text.replace(',', '.')) * 100);
  const hiddenText = (by: 'wardrobe' | 'door') => (by === 'door' ? 'hidden.door' : 'hidden.wardrobe');
  /** Hauteur du symbole choisi ; une saisie illisible ou refusée par le cœur rend la valeur d'avant. */
  async function setHeight(input: HTMLInputElement) {
    const height = selItem?.height;
    if (!selItem || !height) return;
    const height_cm = centimetres(input.value);
    if (!Number.isFinite(height_cm) || !(await exec({ type: 'set_height', placement: selItem.id, height_cm }))) input.value = metres(height.cm);
  }
  /** Hauteur du centre de la télé choisie, comme `setHeight`. */
  async function setFurnitureHeight(input: HTMLInputElement) {
    const height = selFurniture?.height;
    if (!selFurniture || !height) return;
    const height_cm = centimetres(input.value);
    if (!Number.isFinite(height_cm) || !(await exec({ type: 'set_furniture_height', furniture: selFurniture.id, height_cm }))) input.value = metres(height.cm);
  }
  function setWidth(opening: number, text: string) {
    const cm = centimetres(text);
    if (Number.isFinite(cm) && cm > 0) exec({ type: 'set_opening_width', opening, width_cm: cm });
  }
  /** Change une mesure ou le sens de l'escalier choisi ; ce qui n'est pas donné reste. */
  function setStair(change: { width?: string; length?: string; length2?: string; turn?: boolean; mirror?: boolean }, s = selStair) {
    if (!s) return;
    const cm = (text: string | undefined, now: number) => (text === undefined ? now : centimetres(text));
    const width_cm = cm(change.width, s.width_cm), length_cm = cm(change.length, s.length_cm), length2_cm = cm(change.length2, s.length2_cm);
    if ([width_cm, length_cm, length2_cm].every(Number.isFinite)) {
      exec({ type: 'set_stair', stair: s.id, width_cm, length_cm, length2_cm, angle: (s.angle + (change.turn ? 90 : 0)) % 360, mirror: change.mirror ? !s.mirror : s.mirror });
    }
  }
  const SHAPES: StairShape[] = ['straight', 'quarter', 'winder', 'spiral'];
  /** Les formes qui tournent d'un quart, avec un palier ou des marches tournantes : mêmes mesures, mêmes poignées. */
  const turns = (shape: StairShape) => shape === 'quarter' || shape === 'winder';
  const DETECTOR_BEAMS: { kind: string; label: string }[] = [
    { kind: 'control_detector_wide', label: 'detector.beam.wide' },
    { kind: 'control_detector_narrow', label: 'detector.beam.narrow' },
    { kind: 'control_detector', label: 'detector.beam.standard' },
  ];
  const isDetectorKind = (kind: string) => DETECTOR_BEAMS.some((b) => b.kind === kind);
  function setFurniture(change: { width?: string; depth?: string; turn?: boolean }, m = selFurniture) {
    if (!m) return;
    if (change.turn) { exec({ type: 'move_furniture', furniture: m.id, x: m.x, y: m.y, angle: (m.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? m.width_cm : centimetres(change.width), depth_cm = change.depth === undefined ? m.depth_cm : centimetres(change.depth);
    if (Number.isFinite(width_cm) && Number.isFinite(depth_cm)) exec({ type: 'set_furniture_size', furniture: m.id, width_cm, depth_cm });
  }
  /** Change la largeur, le sens ou l'orientation de l'image choisie ; sa hauteur suit l'image. */
  function setImage(change: { width?: string; mirror?: boolean; turn?: boolean }, i = selImage) {
    if (!i) return;
    if (change.turn) { exec({ type: 'move_image', image: i.id, x: i.x, y: i.y, angle: (i.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? i.width_cm : centimetres(change.width);
    if (Number.isFinite(width_cm)) exec({ type: 'set_image', image: i.id, width_cm, mirror: change.mirror ? !i.mirror : i.mirror });
  }
  function setZone(change: { width?: string; depth?: string; color?: string; turn?: boolean }, z = selZone) {
    if (!z) return;
    if (change.turn) { exec({ type: 'move_zone', zone: z.id, x: z.x, y: z.y, angle: (z.angle + 90) % 360 }); return; }
    const width_cm = change.width === undefined ? z.width_cm : centimetres(change.width), depth_cm = change.depth === undefined ? z.depth_cm : centimetres(change.depth);
    if (Number.isFinite(width_cm) && Number.isFinite(depth_cm)) exec({ type: 'set_zone', zone: z.id, width_cm, depth_cm, color: change.color ?? z.color });
  }
  function turnItem(i = selItem) {
    if (i) exec({ type: 'move_placement', placement: i.id, x: i.x, y: i.y, angle: (i.angle + 90) % 360 });
  }
  function setLength(wall: number, text: string) {
    const cm = Math.round(parseFloat(text.replace(',', '.')) * 100);
    if (Number.isFinite(cm) && cm > 0) exec({ type: 'set_wall_length', wall, length_cm: cm });
  }

  function rotateSelected(delta: number) {
    const normAng = (a: number) => (((a + delta) % 360) + 360) % 360;
    if (selItem) exec({ type: 'move_placement', placement: selItem.id, x: selItem.x, y: selItem.y, angle: normAng(selItem.angle) });
    else if (selFurniture) exec({ type: 'move_furniture', furniture: selFurniture.id, x: selFurniture.x, y: selFurniture.y, angle: normAng(selFurniture.angle) });
    else if (selZone) exec({ type: 'move_zone', zone: selZone.id, x: selZone.x, y: selZone.y, angle: normAng(selZone.angle) });
    else if (selImage) exec({ type: 'move_image', image: selImage.id, x: selImage.x, y: selImage.y, angle: normAng(selImage.angle) });
    else if (selStair) exec({ type: 'set_stair', stair: selStair.id, width_cm: selStair.width_cm, length_cm: selStair.length_cm, length2_cm: selStair.length2_cm, angle: normAng(selStair.angle), mirror: selStair.mirror });
    else if (selOpening) {
      if (canFlipSide(selOpening.kind)) exec({ type: 'flip_opening', opening: selOpening.id, side: true });
      else if (canFlipHinge(selOpening.kind)) exec({ type: 'flip_opening', opening: selOpening.id, side: false });
    }
  }
  function nudgeSelected(dx: number, dy: number) {
    if (selItem) exec({ type: 'move_placement', placement: selItem.id, x: clampPlan(selItem.x + dx), y: clampPlan(selItem.y + dy), angle: selItem.angle });
    else if (selRoom) exec({ type: 'move_room', room: selRoom.id, x: clampPlan(selRoom.x + dx), y: clampPlan(selRoom.y + dy) });
    else if (selStair) exec({ type: 'move_stair', stair: selStair.id, x: clampPlan(selStair.x + dx), y: clampPlan(selStair.y + dy) });
    else if (selFurniture) exec({ type: 'move_furniture', furniture: selFurniture.id, x: clampPlan(selFurniture.x + dx), y: clampPlan(selFurniture.y + dy), angle: selFurniture.angle });
    else if (selImage) exec({ type: 'move_image', image: selImage.id, x: clampPlan(selImage.x + dx), y: clampPlan(selImage.y + dy), angle: selImage.angle });
    else if (selZone) exec({ type: 'move_zone', zone: selZone.id, x: clampPlan(selZone.x + dx), y: clampPlan(selZone.y + dy), angle: selZone.angle });
    else if (selOpening && plan) {
      const w = plan.walls.find((x) => x.id === selOpening.wall);
      if (!w) return;
      const len = Math.hypot(w.x2 - w.x1, w.y2 - w.y1);
      if (len < 1) return;
      const delta = Math.round(((dx * (w.x2 - w.x1) + dy * (w.y2 - w.y1)) / len));
      if (!delta) return;
      const maxAt = Math.max(0, Math.round(len) - selOpening.width_cm);
      const nextAt = Math.max(0, Math.min(maxAt, selOpening.at + delta));
      if (nextAt !== selOpening.at) exec({ type: 'move_opening', opening: selOpening.id, wall: selOpening.wall, at: nextAt });
    }
  }
  async function commitWallTyped() {
    if (!plan || !isWall(tool) || !wallFrom || !wallTyped) return;
    const cm = centimetres(wallTyped);
    const dir = hover ?? { x: wallFrom.x + 100, y: wallFrom.y };
    const to = wallEndAtLength(wallFrom, dir, cm);
    wallTyped = '';
    if (!to) return;
    if (await exec({ type: 'add_wall', floor: plan.floor, x1: wallFrom.x, y1: wallFrom.y, x2: to.x, y2: to.y, kind: WALL_TOOLS[tool] })) {
      wallFrom = null;
      wallSnap = null;
      hover = to;
    }
  }

  /** Renonce à l'action en cours, un pas à la fois : le mur commencé, puis l'outil. Faux s'il n'y a rien à annuler. */
  function cancelAction(): boolean {
    if (gauge) gauge = null;
    else if (wallTyped) wallTyped = '';
    else if (wallFrom) { wallFrom = null; wallSnap = null; }
    else if (armed) { armed = null; ghost = null; }
    else if (tool !== 'select') choose('select');
    else return false;
    return true;
  }
  /** Clic droit sur le plan : annule comme Échap ; sans action en cours, le menu d'un élément s'ouvre (`openCtx`). */
  function rightClick(e: MouseEvent) {
    if (/^(INPUT|TEXTAREA)$/.test((e.target as Element).tagName)) return;
    e.preventDefault();
    if (released || drag?.t === 'pan') return;
    // Un geste en cours : ce qui était glissé reprend sa place.
    if (drag) { drag = null; ghost = null; wallSnap = null; listOver = false; }
    else cancelAction();
  }

  function key(e: KeyboardEvent) {
    if (typing(e)) return;
    // En 3D, aucun raccourci ne touche au plan, qu'on ne voit pas : Échap lâche la sélection, puis ramène au plan.
    if (inHouse) {
      if (e.key !== 'Escape') return;
      if (ctx || barMenu || helpOpen) { ctx = null; barMenu = null; helpOpen = false; }
      else if (sel) { sel = null; share(null); }
      else if (highlightCircuit !== null) highlightCircuit = null;
      else if (!houseView?.leave()) inHouse = false;
      return;
    }
    // Un bouton atteint au clavier garde ses touches : elles ne suppriment, ne tournent ni ne déplacent l'élément choisi.
    if (onControl(e) && /^( |Enter|Delete|Backspace|Arrow.*|r|R)$/.test(e.key)) return;
    if (e.code === 'Space') { space = true; e.preventDefault(); }
    else if ((e.key === 'PageUp' || e.key === 'PageDown') && !drag && !wallFrom && !panel) {
      e.preventDefault();
      const next = floors[floorIndex + (e.key === 'PageUp' ? 1 : -1)];
      if (next) show(next.id);
    }
    else if (e.key === 'Escape') {
      if (ctx) ctx = null;
      else if (barMenu || helpOpen) { barMenu = null; helpOpen = false; }
      else if (panel) panel = null;
      else if (cancelAction()) {}
      else if (sel) { sel = null; share(null); }
      else if (highlightCircuit !== null) highlightCircuit = null;
    } else if (isWall(tool) && wallFrom && !armed && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (/^[0-9]$/.test(e.key) && wallTyped.length < 6) {
        wallTyped += e.key; e.preventDefault();
      } else if ((e.key === ',' || e.key === '.') && !wallTyped.includes(',') && wallTyped.length < 5) {
        wallTyped += wallTyped ? ',' : '0,'; e.preventDefault();
      } else if (e.key === 'Backspace' && wallTyped) {
        wallTyped = wallTyped.slice(0, -1); e.preventDefault();
      } else if (e.key === 'Enter' && wallTyped) {
        e.preventDefault(); commitWallTyped();
      }
    } else if ((e.key === 'Delete' || e.key === 'Backspace') && sel) { e.preventDefault(); removeSelected(); }
    else if (e.shiftKey && e.code === 'Digit1') fit(true);
    else if (isOpening(tool) && !armed && !drag && canFlipHinge(tool) && !e.ctrlKey && !e.metaKey && !e.altKey && (e.key === 'r' || e.key === 'R')) {
      e.preventDefault();
      aimHinge = !aimHinge;
    } else if (sel && tool === 'select' && !armed && !drag && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (e.key === 'r' || e.key === 'R') { e.preventDefault(); rotateSelected(e.shiftKey ? 270 : 90); }
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight' || e.key === 'ArrowUp' || e.key === 'ArrowDown') {
        e.preventDefault();
        const step = e.shiftKey ? 1 : PLAN_MOVE_GRID;
        nudgeSelected(e.key === 'ArrowLeft' ? -step : e.key === 'ArrowRight' ? step : 0, e.key === 'ArrowUp' ? -step : e.key === 'ArrowDown' ? step : 0);
      }
    }
  }
  function onWindowPointerDown(e: PointerEvent) {
    const el = e.target as Element | null;
    if (ctx && !el?.closest('.ctx')) ctx = null;
    if (barMenu && !el?.closest('.menuwrap')) barMenu = null;
    if (helpOpen && !el?.closest('.helppin')) helpOpen = false;
  }

  // Ce qui est glissé, redimensionné ou pivoté se dessine en direct, avant que le cœur ne l'enregistre.
  const held = (t: 'item' | 'room' | 'stair' | 'furniture' | 'image' | 'zone', id: number, x: number, y: number, angle = 0): Spot => {
    if (drag && drag.t === t && drag.id === id && drag.moved) return { x: drag.x, y: drag.y, angle: drag.angle };
    if (drag?.t === 'rotate' && drag.kind === t && drag.id === id && drag.moved) return { x, y, angle: drag.angle };
    return { x, y, angle };
  };
  function furnState(m: { id: number; x: number; y: number; width_cm: number; depth_cm: number; angle: number }) {
    if (drag?.t === 'resizeRect' && drag.kind === 'furniture' && drag.id === m.id && drag.moved) {
      return { x: drag.x, y: drag.y, w: drag.w, h: drag.h, angle: m.angle, resized: true };
    }
    const p = held('furniture', m.id, m.x, m.y, m.angle);
    return { x: p.x, y: p.y, w: m.width_cm, h: m.depth_cm, angle: p.angle, resized: false };
  }
  function zoneState(z: { id: number; x: number; y: number; width_cm: number; depth_cm: number; angle: number }) {
    if (drag?.t === 'resizeRect' && drag.kind === 'zone' && drag.id === z.id && drag.moved) {
      return { x: drag.x, y: drag.y, w: drag.w, h: drag.h, angle: z.angle, custom: true };
    }
    if (drag?.t === 'rotate' && drag.kind === 'zone' && drag.id === z.id && drag.moved) {
      return { x: z.x, y: z.y, w: z.width_cm, h: z.depth_cm, angle: drag.angle, custom: true };
    }
    const p = held('zone', z.id, z.x, z.y, z.angle);
    return { x: p.x, y: p.y, w: z.width_cm, h: z.depth_cm, angle: p.angle, custom: false };
  }
  function imageState(im: { id: number; x: number; y: number; width_cm: number; height_cm: number; angle: number }) {
    if (drag?.t === 'resizeRect' && drag.kind === 'image' && drag.id === im.id && drag.moved) {
      return { x: drag.x, y: drag.y, w: drag.w, h: drag.h, angle: im.angle };
    }
    const p = held('image', im.id, im.x, im.y, im.angle);
    return { x: p.x, y: p.y, w: im.width_cm, h: im.height_cm, angle: p.angle };
  }
  function stairState(s: NonNullable<typeof selStair>) {
    if (drag?.t === 'resizeRect' && drag.kind === 'stairStraight' && drag.id === s.id && drag.moved) {
      return { x: drag.x, y: drag.y, width_cm: drag.w, length_cm: drag.h, length2_cm: 0, angle: s.angle, shape: s.shape, mirror: s.mirror, custom: true };
    }
    if (drag?.t === 'resizeStair' && drag.id === s.id && drag.moved) {
      return { x: drag.x, y: drag.y, width_cm: drag.width_cm, length_cm: drag.length_cm, length2_cm: drag.length2_cm, angle: s.angle, shape: s.shape, mirror: s.mirror, custom: true };
    }
    if (drag?.t === 'rotate' && drag.kind === 'stair' && drag.id === s.id && drag.moved) {
      return { x: s.x, y: s.y, width_cm: s.width_cm, length_cm: s.length_cm, length2_cm: s.length2_cm, angle: drag.angle, shape: s.shape, mirror: s.mirror, custom: true };
    }
    const p = held('stair', s.id, s.x, s.y, s.angle);
    return { x: p.x, y: p.y, width_cm: s.width_cm, length_cm: s.length_cm, length2_cm: s.length2_cm, angle: p.angle, shape: s.shape, mirror: s.mirror, custom: false };
  }

  /** L'emplacement montré en aperçu : celui de l'outil, de l'ouverture qu'on glisse ou qu'on étire. */
  const slot = $derived(drag?.t === 'opening' ? (drag.moved ? drag.slot : null) : drag?.t === 'resizeOpening' ? (drag.moved ? drag.slot : null) : aim);
  const slotKind = $derived<OpeningKind | null>(drag?.t === 'opening' || drag?.t === 'resizeOpening' ? drag.kind : isOpening(tool) ? tool : null);
  const slotFlip = $derived(
    drag?.t === 'opening' || drag?.t === 'resizeOpening' ? drag.flip
      : isOpening(tool) ? openingAimFlip(tool, aim, aimHinge) : 0,
  );
  const slotPreview = $derived(slot && slotKind ? openingPreviewLines(slot, slotKind, slotFlip) : null);
  /** Cotes de distance aux deux extrémités du mur lors de la pose, du déplacement ou du redimensionnement d'une ouverture. */
  const openingDims = $derived.by<{ x1: number; y1: number; x2: number; y2: number; tx: number; ty: number; nx: number; ny: number; len: number }[]>(() => {
    if (!slot || !cam || slot.wallLen === undefined) return [];
    const { ux, uy, thick, at: a, width, wallLen } = slot;
    // Du côté opposé à l'ouverture pour ne pas gêner le battant ni son arc.
    const side = (slotFlip & 2) === 0 ? -1 : 1;
    const nx = -uy * side, ny = ux * side;
    const off = thick / 2 + px(14);
    const lbl = off + px(12);
    const out: { x1: number; y1: number; x2: number; y2: number; tx: number; ty: number; nx: number; ny: number; len: number }[] = [];
    const pushSeg = (ax: number, ay: number, bx: number, by: number, len: number) => {
      if (len < 5) return;
      out.push({
        x1: ax + nx * off, y1: ay + ny * off,
        x2: bx + nx * off, y2: by + ny * off,
        tx: (ax + bx) / 2 + nx * lbl, ty: (ay + by) / 2 + ny * lbl + px(4),
        nx, ny, len,
      });
    };
    pushSeg(slot.x1 - ux * a, slot.y1 - uy * a, slot.x1, slot.y1, a);
    const rest = Math.max(0, Math.round(wallLen - a - width));
    pushSeg(slot.x2, slot.y2, slot.x2 + ux * rest, slot.y2 + uy * rest, rest);
    return out;
  });
  const end = (x: number, y: number): P => (drag?.t === 'corner' && drag.moved && x === drag.fx && y === drag.fy ? { x: drag.x, y: drag.y } : { x, y });
  const focus = (node: HTMLInputElement) => { node.focus(); };
  const focusAll = (node: HTMLElement) => { node.focus(); if (node instanceof HTMLInputElement) node.select(); };
  /** Quadrillage du dessin de l'écran vide. */
  const GRID = Array.from({ length: 17 }, (_, i) => `M${10 + i * 20} 0V210`).join('') + Array.from({ length: 11 }, (_, i) => `M0 ${5 + i * 20}H340`).join('');

  /** Étiquette de cote / angle en direct pendant un redimensionnement, une rotation ou le tracé d'une zone. */
  const liveTag = $derived.by<{ x: number; y: number; text: string } | null>(() => {
    if (!drag || !cam) return null;
    if (drag.t === 'resizeRect' && drag.moved) {
      const rad = (drag.orig.angle * Math.PI) / 180;
      const halfH = (Math.abs(Math.sin(rad)) * drag.w + Math.abs(Math.cos(rad)) * drag.h) / 2;
      return { x: drag.x, y: drag.y - halfH - px(38), text: `${metres(drag.w)} × ${metres(drag.h)} m` };
    }
    if (drag.t === 'resizeStair' && drag.moved) {
      if (drag.shape === 'spiral') {
        return { x: drag.x, y: drag.y - drag.width_cm / 2 - px(38), text: `Ø ${metres(drag.width_cm)} m` };
      }
      const cw = drag.width_cm + drag.length2_cm, ch = drag.width_cm + drag.length_cm;
      const rad = (drag.orig.angle * Math.PI) / 180;
      const halfH = (Math.abs(Math.sin(rad)) * cw + Math.abs(Math.cos(rad)) * ch) / 2;
      return {
        x: drag.x,
        y: drag.y - halfH - px(38),
        text: t('plan.stairTag', { w: metres(drag.width_cm), l1: metres(drag.length_cm), l2: metres(drag.length2_cm) }),
      };
    }
    if (drag.t === 'rotate' && drag.moved) {
      return { x: drag.cx, y: drag.cy - px(28), text: `${drag.angle}°` };
    }
    if (drag.t === 'resizeOpening' && drag.moved) {
      return { x: (drag.slot.x1 + drag.slot.x2) / 2, y: (drag.slot.y1 + drag.slot.y2) / 2 - px(22), text: t('plan.metres', { value: metres(drag.slot.width) }) };
    }
    if (drag.t === 'drawZone' && drag.moved) {
      const zw = Math.abs(drag.x1 - drag.x0), zh = Math.abs(drag.y1 - drag.y0);
      return { x: (drag.x0 + drag.x1) / 2, y: Math.min(drag.y0, drag.y1) - px(14), text: `${metres(zw)} × ${metres(zh)} m` };
    }
    return null;
  });

  // Arcs visuels interrupteur ↔ lampe(s) à la sélection ou au survol (jamais imprimés).
  const controlArcs = $derived.by<{ key: string; from: number; to: number; d: string; a: P; b: P }[]>(() => {
    if (!plan || tool !== 'select' || armed) return [];
    const focusIt = hoveredItem !== null ? plan.items.find((i) => i.id === hoveredItem) ?? selItem : selItem;
    if (!focusIt || focusIt.what.t === 'board') return [];
    const branch = focusIt.what.t === 'button'
      ? circuitLookup.byBranch.get(focusIt.what.branch)?.branch
      : circuitLookup.byPoint.get(focusIt.what.point)?.branch;
    if (!branch) return [];
    type Role = { item: (typeof plan.items)[number]; pos: P; control: boolean; idx: number };
    const members: Role[] = [];
    for (const item of plan.items) {
      const w = item.what;
      if (w.t === 'button' && w.branch === branch.id) {
        members.push({ item, pos: held('item', item.id, item.x, item.y, item.angle), control: true, idx: -1 });
      } else if (w.t === 'point' || w.t === 'intermediate') {
        const hit = circuitLookup.byPoint.get(w.point);
        if (!hit || hit.branch.id !== branch.id) continue;
        const kind = circuitLookup.kindByKey.get(hit.point.kind);
        const isSwitch = w.t === 'intermediate' || !!kind?.switch;
        if (isSwitch) {
          members.push({ item, pos: held('item', item.id, item.x, item.y, item.angle), control: true, idx: hit.index });
        } else if (!kind?.socket || hit.point.controlled || branch.device !== null) {
          members.push({ item, pos: held('item', item.id, item.x, item.y, item.angle), control: false, idx: hit.index });
        }
      }
    }
    const me = members.find((m) => m.item.id === focusIt.id);
    if (!me) return [];
    const out: { key: string; from: number; to: number; d: string; a: P; b: P }[] = [];
    if (me.control) {
      for (const other of members) {
        if (other.control || other.idx <= me.idx) continue;
        const d = controlArcPath(me.pos, other.pos);
        if (d) out.push({ key: `${me.item.id}-${other.item.id}`, from: me.item.id, to: other.item.id, d, a: me.pos, b: other.pos });
      }
    } else {
      for (const other of members) {
        if (!other.control || other.idx >= me.idx) continue;
        const d = controlArcPath(other.pos, me.pos);
        if (d) out.push({ key: `${other.item.id}-${me.item.id}`, from: other.item.id, to: me.item.id, d, a: other.pos, b: me.pos });
      }
    }
    return out;
  });

  // Échelle d'impression estimée sur la feuille A4/A3 (même logique que `dossier::plan_drawing`).
  /** L'échelle et la feuille du dossier, calculées par le cœur pour ce niveau (`PlanScene.print`). */
  const printInfo = $derived(plan ? {
    scale: plan.print.scale ?? null,
    paper: plan.print.paper,
    sheetBox: { x: plan.print.sheet[0], y: plan.print.sheet[1], w: plan.print.sheet[2], h: plan.print.sheet[3] },
  } : null);

  // Quand un geste sur le plan fait changer l'échelle d'impression, on le dit une fois. Ouvrir un autre projet,
  // changer de niveau ou de format de papier ne le dit pas : seul un geste passé par `exec` compte.
  let lastScale: { floor: number; paper: string; scale: number | null } | null = null;
  $effect(() => {
    if (!plan || !printInfo) return;
    const now = { floor: plan.floor, paper: printInfo.paper, scale: printInfo.scale };
    const before = lastScale, byGesture = edited;
    lastScale = now;
    edited = false;
    if (!byGesture || !before || before.floor !== now.floor || before.paper !== now.paper || before.scale === now.scale) return;
    if (untrack(() => notice?.undo)) return;
    const smaller = now.scale === null || (before.scale !== null && now.scale > before.scale);
    const key = now.scale === null ? 'plan.printScale.changedFit' : smaller ? 'plan.printScale.changedSmaller' : 'plan.printScale.changedLarger';
    untrack(() => say(t(key, { n: now.scale ?? 0, paper: now.paper }), false));
  });

  const hasAnyContent = $derived(
    !!plan && (
      plan.walls.length > 0 || plan.items.length > 0 || plan.rooms.length > 0
      || plan.stairs.length > 0 || plan.furniture.length > 0 || plan.images.length > 0
      || plan.zones.length > 0 || !!(bg && !bgHidden)
    ),
  );

  // Mini-carte du plan : affichée dès que le bâtiment déborde de la vue visible. Elle reste affichée pendant qu'on déplace
  // la vue (son rectangle suit `miniCam`). Pendant le glisser d'un élément, elle reste montée, masquée en CSS, pour éviter
  // un démontage/remontage de centaines de nœuds SVG.
  const showMinimap = $derived(
    !!plan && !!cam && hasAnyContent && w > 240 && h > 200 && (
      cam.x > plan.bounds.x + 15
      || cam.y > plan.bounds.y + 15
      || cam.x + roomW() / cam.k < plan.bounds.x + plan.bounds.w - 15
      || cam.y + h / cam.k < plan.bounds.y + plan.bounds.h - 15
    ),
  );

  // Position bornée des bulles flottantes (nom de pièce, mise à l'échelle et mini-barre collée à la sélection).
  const namingPos = $derived(naming && cam ? clampOverlay((naming.x - cam.x) * cam.k - 130, (naming.y - cam.y) * cam.k - 24, 260, 128, roomW(), h) : null);
  const measurePos = $derived(tool === 'calibrate' && gauge?.b && cam ? clampOverlay((gauge.b.x - cam.x) * cam.k + 12, (gauge.b.y - cam.y) * cam.k + 12, 240, 80, roomW(), h) : null);
  /** La vraie taille de la mini-barre : elle dépend de la langue et des actions de l'élément. */
  let selBarW = $state(0), selBarH = $state(0);
  const selBarPos = $derived.by(() => {
    if (!sel || tool !== 'select' || armed || drag || camGesturing || ctx || naming || !cam || !w || !h) return null;
    const box = selectionBox();
    if (!box) return null;
    const x1 = (box.x1 - cam.x) * cam.k, x2 = (box.x2 - cam.x) * cam.k;
    const y1 = (box.y1 - cam.y) * cam.k, y2 = (box.y2 - cam.y) * cam.k;
    const barW = selBarW || 210, barH = selBarH || 46;
    const hasTopHandle = sel.t === 'item' || sel.t === 'furniture' || sel.t === 'zone' || sel.t === 'image' || sel.t === 'stair';
    const topSafe = (modeLabel || highlightedMeta) ? 62 : 14;
    let y = hasTopHandle ? y2 + 16 : y1 - barH - 14;
    if (hasTopHandle && y + barH > h - 14) y = y1 - barH - 44;
    else if (!hasTopHandle && y < topSafe) y = y2 + 14;
    return clampOverlay((x1 + x2) / 2 - barW / 2, y, barW, barH, roomW(), h, 12);
  });

  // Colonne de gauche à rail de familles (comme Library.svelte, docs/adr/0023-le-fil.md) : une famille toujours ouverte.
  let listOpen = $state(planListOpen());
  /** La famille ouverte ; `null` : celle qui sert d'abord (les murs d'un niveau vide, sinon « À placer »). */
  let chosen = $state<Family | null>(null);
  const open = $derived<Family>(chosen ?? (floor && !floor.walls.length && !floor.placements.length ? 'build' : 'place'));
  function selectFamily(f: Family) {
    chosen = f;
    if (!listShown) fold(true);
    if (f === 'add') recent = recentKinds();
  }
  /** Reprendre l'outil déjà pris revient à « Sélectionner », comme Échap. */
  const pickTool = (name: Tool) => choose(tool === name && !armed ? 'select' : name);
  const pickFurniture = (c: FurnitureChoice) => (tool === 'furniture' && furnitureKey === c.key ? choose('select') : choose('furniture', c.key));
  const pickKind = (key: string) => (tool === 'point' && adding === key && !armed ? choose('select') : choose('point', key));
  // Comme la bibliothèque de l'étape Installation (`App.svelte`, `LIB_ROOM`) : sous 820 px de mise en page (texte à
  // 200 % sur un portable), la colonne se replie d'elle-même sans changer la préférence, et se rouvre pour cette fois.
  const LIST_ROOM = 820;
  let wrapW = $state(0);
  let listPeek = $state(false);
  const roomy = $derived(wrapW === 0 || wrapW >= LIST_ROOM);
  /** Tout est placé, ou rien n'est dessiné : la colonne se replie d'elle-même en arrivant sur un niveau, jamais à la pose du dernier symbole (le
   *  plan bougerait sous la main). La préférence ne change pas ; rouvrir la colonne vaut jusqu'à la sortie de l'étape. */
  let tidy = $state(false);
  let reopened = false;
  const planFloor = $derived(plan?.floor);
  $effect.pre(() => {
    if (planFloor === undefined) return;
    untrack(() => { tidy = !reopened && (plan!.remaining === 0 || !(plan!.walls.length || plan!.items.length)); });
  });
  const listShown = $derived(listPeek || (listOpen && roomy && !tidy));
  const fold = (value: boolean) => {
    if (value) { reopened = true; tidy = false; }
    listPeek = value && !roomy;
    if (roomy) { listOpen = value; setPlanListOpen(value); }
  };

  /** Le nom court, sous l'icône du rail ; le nom complet reste en titre et pour le lecteur d'écran. */
  const familyName = (f: Family) => t('plan.rail.short.' + f);
  const familyTitle = (f: Family) => (f === 'place' ? t('plan.toPlace') : f === 'add' ? t('plan.group.add') : f === 'build' ? t('plan.rail.build') : t('plan.rail.furnish'));
</script>

{#snippet choice(key: keyof HouseLook, name: string, tip: string)}
  <button data-look={key} aria-pressed={look[key]} title={t(tip)} onclick={() => (look[key] = !look[key])}>{t(name)}{@render tick(look[key])}</button>
{/snippet}

{#snippet eyeIcon()}
  <svg class="eye" viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12s3.8-6.5 10-6.5S22 12 22 12s-3.8 6.5-10 6.5S2 12 2 12z" /><circle cx="12" cy="12" r="3" /></svg>
{/snippet}

{#snippet layersIcon()}
  <svg class="layico" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4 3 9l9 5 9-5-9-5z" /><path d="M3 14l9 5 9-5" /></svg>
{/snippet}

{#snippet rotIcon()}
  <svg class="rotico" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.3-5.6" /><path d="M20 4v5h-5" /></svg>
{/snippet}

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

{#snippet chevron(open: boolean)}
  <svg class="chev" class:open viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
{/snippet}

{#snippet tick(on: boolean)}
  {#if on}<svg class="tick" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{/if}
{/snippet}

{#snippet railIcon(fam: Family)}
  <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">
    {#if fam === 'place'}
      <path d="M20 7v9M13 24a7 7 0 0 1 14 0" /><circle cx="20" cy="28" r="2.5" class="fill" />
    {:else if fam === 'add'}
      <circle cx="20" cy="20" r="12" /><path d="M20 13v14M13 20h14" />
    {:else if fam === 'build'}
      <path d="M8 31V9h24" stroke-width="3" /><path d="M16 31V18a13 13 0 0 1 13 13" />
    {:else}
      <rect x="7" y="13" width="26" height="15" rx="2" /><path d="M12 13v-3h16v3M12 28v3M28 28v3M13 20h14" />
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
      <path d="M3 29h6M31 29h6" /><path d="M9 29L28 18l-2-3.2L7 25.8z" /><path d="M31 29a22 22 0 0 0-3-11" stroke-dasharray="2.5 2.5" />
    {:else if name === 'double_door'}
      <path d="M2 29h5M33 29h5" /><path d="M7 29l11.2-6.5-1.4-2.5L5.6 26.5zM33 29l-11.2-6.5 1.4-2.5L34.4 26.5z" /><path d="M20 29a13 13 0 0 0-1.8-6.5M20 29a13 13 0 0 1 1.8-6.5" stroke-dasharray="2.2 2.2" />
    {:else if name === 'sliding_door'}
      <path d="M3 20h5M32 20h5" /><rect x="8" y="17.5" width="14" height="5" /><path d="M22 20h10" stroke-dasharray="2.5 2.5" /><path d="M27.5 17l-3 3 3 3" />
    {:else if name === 'window'}
      <path d="M3 20h5M32 20h5" /><rect x="8" y="14" width="24" height="12" /><path d="M12 14v12M28 14v12M12 18.5h16M12 21.5h16" />
    {:else if name === 'bay_window'}
      <path d="M2 20h4M34 20h4M6 13h28M6 27h28" /><rect x="6" y="15.5" width="16" height="4" /><rect x="18" y="20.5" width="16" height="4" />
    {:else if name === 'garage'}
      <path d="M2 30h4M34 30h4" /><rect x="6" y="26" width="28" height="8" /><path d="M6 10h28" stroke-dasharray="3 3" />
    {/if}
  </g></svg>
{/snippet}

<svelte:window onkeydown={key} onkeyup={(e) => { if (e.code === 'Space') space = false; }} onpointermove={move} onpointerup={up} onpointerdown={onWindowPointerDown} />

<!-- Les autres niveaux où l'élément choisi a un symbole : un clic y mène. -->
{#snippet alsoOn(lead: string)}
  {#if elsewhere.length}
    <p class="also">{lead}{#each elsewhere as f (f.id)}<button class="link" onclick={() => show(f.id)}>{floorName(f)}</button>{/each}</p>
  {/if}
{/snippet}

{#snippet measure(x1: number, y1: number, x2: number, y2: number, strong: boolean, thick: number)}
  {@const len = Math.hypot(x2 - x1, y2 - y1)}
  {#if len >= PLAN_MIN_WALL && cam}
    <!-- La mesure se lit à côté du mur, du côté gauche de son sens de tracé. -->
    {@const off = thick / 2 + px(10) + (Math.abs(y2 - y1) / len) * px(22)}
    {@const mx = (x1 + x2) / 2 + ((y2 - y1) / len) * off}
    {@const my = (y1 + y2) / 2 - ((x2 - x1) / len) * off}
    <text class="measure" class:strong x={mx} y={my + px(4)} font-size={px(12)} text-anchor="middle">{t('plan.metres', { value: metres(Math.round(len)) })}</text>
  {/if}
{/snippet}

{#snippet toolRow(name: Tool)}
  <button class="row tool" class:on={tool === name && !armed} aria-pressed={tool === name && !armed} onclick={() => pickTool(name)}>
    {@render icon(name)}
    <span class="what">{t('plan.tool.' + name)}</span>
  </button>
{/snippet}

{#snippet kindRow(key: string)}
  {@const on = tool === 'point' && adding === key}
  <button class="row tool" class:on aria-pressed={on} onclick={() => pickKind(key)}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html draw(key)}</g></svg>
    <span class="what">{t('kind.' + key)}</span>
  </button>
{/snippet}

<!-- Mise en page alignée sur l'étape Installation (« Le fil », docs/adr/0023-le-fil.md) :
     colonne à rail sur sa propre feuille à gauche (repliable), zone de travail à droite. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="wrap" class:inhouse={inHouse} bind:clientWidth={wrapW} ondragover={onWrapDragOver} ondragleave={onWrapDragLeave} ondrop={onWrapDrop}>
  <!-- Repliée, la colonne garde son rail nommé : un clic sur une famille la rouvre. -->
    <aside class="list" class:folded={!listShown}>
      <div class="shell">
        <nav class="rail" aria-label={t('plan.lib.title')}>
          {#if !listShown}
            <button class="quiet unfold" title={t('plan.lib.show')} aria-label={t('plan.lib.show')} aria-expanded="false" onclick={() => fold(true)}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
            </button>
          {/if}
          {#each RAIL_FAMILIES as fam (fam)}
            {@const active = listShown && open === fam}
            <button class="fam" class:on={active} aria-pressed={active} title={familyTitle(fam)} aria-label={familyTitle(fam)} onclick={() => selectFamily(fam)}>
              {@render railIcon(fam)}
              <span class="famname">{familyName(fam)}</span>
              {#if fam === 'place' && (plan?.remaining ?? 0) > 0}
                <span class="badge">{plan!.remaining}</span>
              {/if}
            </button>
          {/each}
        </nav>
        {#if listShown}
        <div class="col">
          <div class="head">
            <h2>{familyTitle(open)}</h2>
            <button class="quiet fold" title={t('plan.lib.hide')} aria-label={t('plan.lib.hide')} onclick={() => fold(false)}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
            </button>
          </div>
          {#if open === 'place'}
            {#if (plan?.to_place.length ?? 0) > 0 || placedRows.length > 0 || placeQuery}
              <input class="search" type="search" bind:value={placeQuery} placeholder={t('plan.searchToPlace')} aria-label={t('plan.searchToPlace')} />
            {/if}
            <div class="rows">
              {#if plan}
                {#each toPlaceGroups as group (group.key)}
                  {#if group.title}
                    <h3 class="ghead">
                      <span>{group.title}</span>
                      <span class="gmeta">
                        {#if group.circuitId !== null}
                          {@const cid = group.circuitId}
                          {@const lit = activeHighlight === cid}
                          <button class="eyebtn" class:on={lit} aria-pressed={lit}
                            title={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                            aria-label={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                            onclick={() => toggleHighlight(cid)}>{@render eyeIcon()}</button>
                        {/if}
                        <span class="gcount">{group.remaining}</span>
                      </span>
                    </h3>
                  {/if}
                  {#each group.entries as entry (placedKey(entry.what))}
                    <button class="row" class:on={same(entry.what, armed)} class:held={same(entry.what, listDrag?.what ?? flying)} aria-pressed={same(entry.what, armed)} onclick={() => arm(entry)}
                      onpointerdown={(e) => { if (e.button === 0) { listSource = e.currentTarget; drag = { t: 'list', what: entry.what, drawing: entry.drawing, label: [entry.label, t(entry.name)].filter(Boolean).join(' · '), mount: entry.mount, x0: e.clientX, y0: e.clientY, active: false }; } }}>
                      <svg viewBox={iconBox(entry.drawing)} aria-hidden="true"><g class="sy">{@html draw(entry.drawing)}</g></svg>
                      <span class="what">{#if entry.label}<b>{entry.label}</b>{/if}{t(entry.name)}{#if entry.note}<small class="rownote">{entry.note}</small>{/if}</span>
                      {#if entry.total > 1}<span class="left">{t('plan.left', { n: entry.remaining, total: entry.total })}</span>{/if}
                    </button>
                  {/each}
                {:else}
                  {#if placeQuery.trim()}
                    <p class="note">{t('library.none')}</p>
                  {:else}
                    <p class="done"><i></i>{t('plan.allPlaced')}</p>
                  {/if}
                {/each}
                {#if !view.document.circuits.some((c) => c.branches.length)}<p class="note">{t('plan.nothing')}</p>{/if}

                {#if placedRows.length > 0}
                  {@const expanded = showPlaced || !!placeQuery.trim()}
                  <div class="placedbox">
                    <button class="subtoggle" aria-expanded={expanded} onclick={() => (showPlaced = !showPlaced)}>
                      <svg class="chev" class:open={expanded} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
                      <span>{t('plan.placedSection', { n: placedRows.length })}</span>
                    </button>
                    {#if expanded}
                      {#each placedGroups as pg (pg.key)}
                        {#if pg.title}
                          <h3 class="ghead">
                            <span>{pg.title}</span>
                            <span class="gmeta">
                              {#if pg.circuitId !== null}
                                {@const cid = pg.circuitId}
                                {@const lit = activeHighlight === cid}
                                <button class="eyebtn" class:on={lit} aria-pressed={lit}
                                  title={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                                  aria-label={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                                  onclick={() => toggleHighlight(cid)}>{@render eyeIcon()}</button>
                              {/if}
                              <span class="gcount">{pg.rows.length}</span>
                            </span>
                          </h3>
                        {/if}
                        {#each pg.rows as row (row.key)}
                          <button class="row tool placedrow" class:on={row.here && sel?.t === 'item' && sel.id === row.itemId} onclick={() => jumpToPlaced(row)}>
                            <svg viewBox={iconBox(row.drawing)} aria-hidden="true"><g class="sy">{@html draw(row.drawing)}</g></svg>
                            <span class="what">{#if row.label}<b>{row.label}</b>{/if}{t(row.name)}{#if row.note}<small class="rownote">{row.note}</small>{/if}{#if !row.here}<small class="rownote">{t('plan.placedOtherFloor', { floor: row.floorLabel })}</small>{/if}</span>
                          </button>
                        {/each}
                      {/each}
                    {/if}
                  </div>
                {/if}
              {/if}
            </div>
          {:else if open === 'add'}
            {#if !addTarget}
              <div class="rows"><p class="note">{t('plan.add.noCircuit')}</p></div>
            {:else}
              <label class="field">{t('plan.add.circuit')}
                <select value={addTarget.id} onchange={(e) => (addCircuit = Number(e.currentTarget.value))}>
                  {#each pointCircuits as c (c.id)}<option value={c.id}>{circuitText(c)}</option>{/each}
                </select>
              </label>
              <input class="search" type="search" bind:value={addQuery} placeholder={t('library.search')} aria-label={t('library.search')} />
              <div class="rows">
                <p class="note">{t('plan.add.note')}</p>
                {#if addQuery.trim()}
                  {#each addHits as key (key)}{@render kindRow(key)}{:else}<p class="note">{t('library.none')}</p>{/each}
                {:else}
                  {#if addRecent.length}
                    <h3>{t('pop.recent')}</h3>
                    {#each addRecent as key (key)}{@render kindRow(key)}{/each}
                  {/if}
                  {#each ADD_CATEGORIES as cat (cat)}
                    <h3>{t('category.' + cat)}</h3>
                    {#each addKeys(cat) as key (key)}{@render kindRow(key)}{/each}
                  {/each}
                {/if}
              </div>
            {/if}
          {:else if open === 'build'}
            <div class="rows">
              <h3>{t('plan.group.build')}</h3>
              {@render toolRow('wall')}
              {@render toolRow('partition')}
              {@render toolRow('room')}
              <h3>{t('plan.group.openings')}</h3>
              {@render toolRow('door')}
              {@render toolRow('double_door')}
              {@render toolRow('sliding_door')}
              {@render toolRow('window')}
              {@render toolRow('bay_window')}
              {@render toolRow('garage')}
              <h3>{t('plan.stair')}</h3>
              {@render toolRow('stair')}
            </div>
          {:else}
            <div class="rows">
              <h3>{t('plan.group.furniture')}</h3>
              {#if plan}
                {#each plan.furniture_choices as c (c.key)}
                  {@const on = tool === 'furniture' && furnitureKey === c.key}
                  <button class="row tool" class:on aria-pressed={on} onclick={() => pickFurniture(c)}>
                    <svg viewBox="0 0 40 40" aria-hidden="true"><path class="sy icon" d={path(c.icon)} /></svg>
                    <span class="what">{t('furniture.' + c.key)}</span>
                  </button>
                {/each}
              {/if}
              <h3>{t('plan.group.extras')}</h3>
              <p class="note">{t('plan.extras.note')}</p>
              <button class="row tool" disabled={reading} onclick={() => imageInput?.click()}>
                {@render bgIcon('import')}<span class="what">{t(reading ? 'plan.bg.reading' : 'plan.image.add')}</span>
              </button>
              <button class="row tool" class:on={tool === 'zone' && !armed} aria-pressed={tool === 'zone' && !armed} onclick={() => pickTool('zone')}>
                <svg viewBox="0 0 40 40" aria-hidden="true"><rect class="zoneicon" style="fill: {zoneFill(zoneColor)}" x="7" y="10" width="26" height="20" rx="2" /></svg><span class="what">{t('plan.zone.add')}</span>
              </button>
              {#if tool === 'zone' && !armed && plan?.zone_colors.length}
                <div class="swatches toolswatches" role="group" aria-label={t('plan.zoneColor')}>
                  {#each plan.zone_colors as [key, hex] (key)}
                    <button class:on={zoneColor === key} aria-pressed={zoneColor === key} title={t('plan.color.' + key)} aria-label={t('plan.color.' + key)}
                      onclick={() => (zoneColor = key)}><i style="background: {hex}"></i></button>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        </div>
        {/if}
      </div>
    </aside>

  <div class="work">
    <!-- Barre du haut : le niveau affiché, puis « Affichage » et la bascule 2D | 3D (docs/04-ux.md, « Écran Plan »).
         Sa largeur ne dépend pas du nombre de niveaux. -->
    <div class="tophead">
      <div class="bar">
        <div class="menuwrap floorwrap">
          <button class="act floorbtn" class:on={barMenu === 'floors'} aria-expanded={barMenu === 'floors'} title={t('floor.choose')} onclick={() => toggleMenu('floors')}>
            {@render layersIcon()}
            <span class="floorname">{floor ? floorName(floor) : ''}</span>
            {@render chevron(barMenu === 'floors')}
          </button>
          {#if barMenu === 'floors'}
            <div class="barmenu floormenu glass" style="max-height: {menuMax}px" role="group" aria-label={t('floor.levels')} use:menuKeys in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
              <!-- Comme la maison : le niveau le plus haut en premier. Le document garde l'ordre du bas vers le haut. -->
              {#each [...floors].reverse() as f (f.id)}
                {@const here = f.id === floor?.id}
                {#if floorRow?.id === f.id && floorRow.t === 'edit'}
                  <form class="floorrow edit" onsubmit={renameFloor}>
                    <input bind:value={floorRow.name} maxlength="60" aria-label={t('floor.name')} use:focusAll />
                    {#if floors.length > 1}
                      <button class="iconbtn" type="button" disabled={floors.at(-1) === f} title={t('floor.up')} aria-label={t('floor.up')} onclick={() => moveFloor(f.id, true)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg></button>
                      <button class="iconbtn" type="button" disabled={floors[0] === f} title={t('floor.down')} aria-label={t('floor.down')} onclick={() => moveFloor(f.id, false)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M6 13l6 6 6-6" /></svg></button>
                    {/if}
                    <button class="do" type="submit" disabled={!floorRow.name.trim()}>{t('floor.ok')}</button>
                  </form>
                {:else if floorRow?.id === f.id}
                  <div class="floorrow ask" role="alert">
                    <p><b>{t('floor.removeAsk', { name: floorName(f) })}</b>{t('floor.removeWhat', { walls: f.walls.length, symbols: f.placements.length })}</p>
                    <button class="do" onclick={() => removeFloor(f)}>{t('floor.removeOk')}</button>
                    <button class="no" onclick={closeRow} use:focusAll>{t('floor.no')}</button>
                  </div>
                {:else}
                  <div class="floorrow" class:on={here}>
                    <button class="floorpick" class:on={here} data-floor={f.id} aria-current={here ? 'true' : undefined} title={floorTabTitle(f)}
                      onclick={() => { if (here) barMenu = null; else show(f.id); }}>
                      <span class="floorname">{floorName(f)}</span>
                      <span class="floorcount">{f.placements.length ? t(f.placements.length === 1 ? 'floor.countOne' : 'floor.count', { n: f.placements.length }) : t('floor.empty')}</span>
                    </button>
                    <button class="iconbtn" data-edit title={t('floor.edit', { name: floorName(f) })} aria-label={t('floor.edit', { name: floorName(f) })}
                      onclick={() => (floorRow = { id: f.id, t: 'edit', name: floorName(f) })}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20l1-4L16 5l3 3L8 19zM14 7l3 3" /></svg></button>
                    {#if floors.length > 1}
                      <button class="iconbtn" data-remove title={t('floor.remove', { name: floorName(f) })} aria-label={t('floor.remove', { name: floorName(f) })}
                        onclick={() => removeFloor(f)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13" /></svg></button>
                    {/if}
                  </div>
                {/if}
              {/each}
              <hr />
              <button class="addfloor" onclick={() => { barMenu = null; panel = { t: 'add', name: unique(t('floor.preset.upstairs')), copy: false }; }}>+ {t('floor.add')}</button>
            </div>
          {/if}
        </div>
        {#if message || localError}<span class="state err" role="alert"><i></i>{localError || message}</span>{/if}
        {#if reading}<span class="state reading" role="status">{t('plan.bg.reading')}</span>{/if}
        <span class="spacer"></span>
        {#if floor && (inHouse || hasAnyContent || bg || floors.length > 1)}
          <div class="menuwrap">
            <button class="act viewbtn" class:on={barMenu === 'view' || family !== null || tool === 'calibrate' || tool === 'adjust'} aria-expanded={barMenu === 'view'}
              title={viewNotes.join(' · ') || undefined} onclick={() => toggleMenu('view')}>
              {@render eyeIcon()}
              <span>{family ? t('plan.view.filtered', { family: t('plan.family.' + family) }) : t('plan.view.button')}</span>
              {#if viewNotes.length}<i class="viewdot"></i>{/if}
              {@render chevron(barMenu === 'view')}
            </button>
            {#if barMenu === 'view'}
              <div class="barmenu glass" style="max-height: {menuMax}px" role="group" aria-label={t('plan.view.button')} use:menuKeys in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
                {#if inHouse}
                  <h3>{t('plan.view.show')}</h3>
                  {#if mode === 'visit'}
                    {@render choice('marks', 'house.marks', 'house.marksTip')}
                    {@render choice('night', 'light.night', 'light.nightTip')}
                    {@render choice('listed', 'light.list', 'light.titleTip')}
                  {:else}
                    {@render choice('labels', 'house.marks', 'house.marksTip')}
                    {#if yard}{@render choice('grounds', 'house.grounds', 'house.groundsTip')}{/if}
                    {@render choice('through', 'house.through', 'house.throughTip')}
                  {/if}
                {/if}
                {#if plan?.items.length}
                  <h3>{t('plan.family.label')}</h3>
                  {#each [null, ...SHOW_FAMILIES] as f (f)}
                    <button class="fampick" class:on={family === f} aria-pressed={family === f} onclick={() => pickFamily(f)}>{t('plan.family.' + (f ?? 'all'))}{@render tick(family === f)}</button>
                  {/each}
                {/if}
                {#if !inHouse}
                  {#if floors.length > 1}
                    <h3>{t('plan.ghostFloor.label')}</h3>
                    <select class="ghostpick" aria-label={t('plan.ghostFloor.label')} value={ghostFloor?.id ?? ''} onchange={(e) => (ghostId = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
                      <option value="">{t('plan.ghostFloor.none')}</option>
                      {#each [...floors].reverse().filter((f) => f.id !== floor?.id) as f (f.id)}
                        <option value={f.id}>{f.walls.length || f.stairs.length ? floorName(f) : t('plan.ghostFloor.noWalls', { name: floorName(f) })}</option>
                      {/each}
                    </select>
                  {/if}
                  <h3>{t('plan.group.background')}</h3>
                  {#if !bg}
                    <button class="bgbtn" disabled={reading} title={t('plan.bg.note')} onclick={() => fileInput?.click()}>{t('plan.bg.import')}</button>
                  {:else}
                    <button aria-pressed={!bgHidden} onclick={toggleBackground}>{t('plan.bg.show')}{@render tick(!bgHidden)}</button>
                    <button class:on={tool === 'calibrate'} disabled={bgHidden} onclick={() => pickTool('calibrate')}>{t('plan.bg.calibrate')}</button>
                    <button class:on={tool === 'adjust'} disabled={bgHidden} onclick={() => pickTool('adjust')}>{t('plan.bg.adjust')}</button>
                    <button disabled={reading} onclick={() => { barMenu = null; fileInput?.click(); }}>{t('plan.bg.replace')}</button>
                    <button class="danger" onclick={removeBackground}>{t('plan.bg.remove')}</button>
                  {/if}
                  {#if plan?.volumes.length}
                    <h3>{t('plan.volumes.group')}</h3>
                    <button aria-pressed={volumesOn} title={t('plan.volumes.tip')} onclick={() => { volumesOn = !volumesOn; setShowVolumes(volumesOn); }}>{t('plan.volumes.show')}{@render tick(volumesOn)}</button>
                  {/if}
                {/if}
              </div>
            {/if}
          </div>
        {/if}
        {#if inHouse || plan?.walls.length}
          <div class="seg modeseg" role="group" aria-label={t('plan.mode.label')} use:slidingPill>
            <button class:on={mode === 'flat'} aria-pressed={mode === 'flat'} title={t('house.back')} onclick={() => setMode('flat')}>{t('plan.mode.flat')}</button>
            <button class:on={mode === 'volume'} aria-pressed={mode === 'volume'} title={t('house.tip')} onpointerenter={prepareHouse} onfocus={prepareHouse} onclick={() => setMode('volume')}>{t('plan.mode.volume')}</button>
            <button class:on={mode === 'visit'} aria-pressed={mode === 'visit'} aria-disabled={!plan?.rooms.length} title={t(plan?.rooms.length ? 'house.insideTip' : 'house.insideNone')} onpointerenter={prepareHouse} onfocus={prepareHouse} onclick={() => setMode('visit')}>{t('plan.mode.visit')}</button>
          </div>
        {/if}
      </div>

      {#if panel?.t === 'add' && floor}
        <form class="panel" onsubmit={addFloor} in:pop={{ y: -4, scale: 0.99, duration: 150 }} out:pop={{ y: -3, scale: 0.99, duration: 100, exit: true }}>
          <div class="chips">
            {#each PRESETS as key}
              <button type="button" onclick={() => { if (panel?.t === 'add') panel.name = unique(t('floor.preset.' + key)); }}>{t('floor.preset.' + key)}</button>
            {/each}
          </div>
          <label>{t('floor.name')} <input bind:value={panel.name} maxlength="60" use:focus /></label>
          {#if floor.walls.length}
            <label class="check"><input type="checkbox" bind:checked={panel.copy} /> {t('floor.copyWalls', { name: floorName(floor) })}</label>
          {/if}
          <button class="primary" type="submit" disabled={!panel.name.trim()}>{t('floor.create')}</button>
          <button type="button" onclick={() => (panel = null)}>{t('floor.cancel')}</button>
        </form>
      {:else if pdfPending}
        <form class="panel" onsubmit={commitPdf} in:pop={{ y: -4, scale: 0.99, duration: 150 }} out:pop={{ y: -3, scale: 0.99, duration: 100, exit: true }}>
          <label>{t('plan.pdfPage', { total: pdfPages })}
            <input type="number" min="1" max={pdfPages} bind:value={pdfPage} />
          </label>
          <button class="primary" type="submit" disabled={reading}>{t('plan.pdfImport')}</button>
          <button type="button" onclick={cancelPdf}>{t('plan.pdfCancel')}</button>
        </form>
      {/if}
    </div>

    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="stage" class:draw={tool !== 'select' || !!armed} class:pan={drag?.t === 'pan' || space} bind:this={stage} bind:clientWidth={w} bind:clientHeight={h}
      use:wheel onpointerdown={down} oncontextmenu={rightClick} onpointerleave={() => { hover = null; wallSnap = null; ghost = null; aim = null; hoveredItem = null; }}>
      <!-- À part du plan : elle reste ouverte pendant que le cœur prépare un autre niveau. -->
      {#if inHouse && housePlan}
        <div class="houseview" style="padding-right: {cardOpen ? CARD_W : 0}px">
          {#if houseFailed}
            <p role="status">{t('house.failed')}</p>
          {:else if HouseComp && houseStarted}
            <HouseComp {look} ongrounds={(has: boolean) => (yard = has)} onready={() => { houseReady = true; houseRoom = null; }} bind:this={houseView} onvisit={(v: boolean) => (visiting = v)} plan={housePlan} items={family ? housePlan.items.filter((i) => !filteredOut(i.what)) : housePlan.items} highlight={highlightedItemIds} links={controlArcs} selected={sel?.t === 'item' ? sel.id : null} enter={houseRoom} doc={view.document} trial={view.trial} {onlight} {onact} onrun={exec} onfloor={climbTo} onclose={() => (inHouse = false)}
              onselect={(id) => { sel = id === null ? null : { t: 'item', id }; share(id); }} />
          {/if}
          {#if !houseReady && !houseFailed}
            <div class="housewait" style="right: {cardOpen ? CARD_W : 0}px"><HouseWait plan={housePlan} levels={view.document.floors} drawn={houseRoom === null} /></div>
          {/if}
        </div>
      {/if}
      {#if plan && cam}
        {@const minor = cam.k * 50 >= 10 ? 50 : 100}
        <svg bind:this={svgEl} style="--sy-sw: {symbolStrokeWidth}" viewBox="{cam.x} {cam.y} {w / cam.k} {h / cam.k}" width={w} height={h} role="img" aria-label={t('dossier.plan')}>
          <defs>
            <pattern id="plan-minor" width={minor} height={minor} patternUnits="userSpaceOnUse"><path d="M{minor} 0 H0 V{minor}" class="g1" /></pattern>
            <pattern id="plan-major" width={minor * 5} height={minor * 5} patternUnits="userSpaceOnUse"><path d="M{minor * 5} 0 H0 V{minor * 5}" class="g2" /></pattern>
            {#each itemSymbolDefs as d (d.id)}<g id={d.id} class="sy-def">{@html d.svg}</g>{/each}
          </defs>
          <g class="world" bind:this={worldEl}>
          <!-- Quadrillage sans bord, montré seulement en dessinant (`gridOn`) : il remplit toute la vue ; seul le cadre de la page imprimée sert de repère. -->
          <rect class="gridrect" class:on={gridOn} x={-5000} y={-5000} width={PLAN_MAX + 10000} height={PLAN_MAX + 10000} fill="url(#plan-minor)" />
          <rect class="gridrect" class:on={gridOn} x={-5000} y={-5000} width={PLAN_MAX + 10000} height={PLAN_MAX + 10000} fill="url(#plan-major)" />

          <!-- Le fond de plan : pâle, sous tout le reste, jamais cliquable ; seul « Ajuster le fond » le déplace. -->
          {#if bg && urls[bg.picture] && !bgHidden}
            {@const bw = bg.width_px * bg.scale}
            {@const bh = bg.height_px * bg.scale}
            {@const cx = drag?.t === 'background' && drag.moved ? drag.x : bg.x}
            {@const cy = drag?.t === 'background' && drag.moved ? drag.y : bg.y}
            {@const ang = bgAnglePreview ?? bg.angle}
            <image class="bg" style="opacity: {tool === 'adjust' ? Math.max(0.55, bgOpacity) : bgOpacity}" href={urls[bg.picture]}
              x={cx - bw / 2} y={cy - bh / 2} width={bw} height={bh} preserveAspectRatio="none" transform="rotate({ang} {cx} {cy})" />
          {/if}

          <!-- Calque fantôme du niveau inférieur (ou adjacent) : murs, ouvertures et escaliers en filigrane. -->
          {#if ghostFloorDraw}
            <g class="ghostfloor" aria-hidden="true">
              {#each ghostFloorDraw.walls as gw (gw.id)}
                <line class="gwall" x1={gw.x1} y1={gw.y1} x2={gw.x2} y2={gw.y2} stroke-width={Math.max(THICKNESS[gw.kind], px(2))} />
              {/each}
              {#each ghostFloorDraw.openings as go, idx (idx)}
                <line class="ggap" x1={go.x1} y1={go.y1} x2={go.x2} y2={go.y2} stroke-width={Math.max(go.thick, px(2)) + px(1)} />
                <path class="gthin" d={path(go.solid)} />
                {#if go.dashed.length}<path class="gthin dashed" d={path(go.dashed)} />{/if}
              {/each}
              {#each ghostFloorDraw.stairs as gs, idx (idx)}
                <polygon class="gstair" points={gs.outline.map((c) => c.join(',')).join(' ')} />
                <path class="gthin" d={path(gs.lines)} />
              {/each}
            </g>
          {/if}

          <!-- Cadre de la zone imprimable A4 / A3, affiché par défaut ; l'échelle en barre d'état le masque. -->
          {#if showSheet && printInfo}
            {@const sb = printInfo.sheetBox}
            <g class="sheetpreview" aria-hidden="true">
              <rect class="sheetframe" x={sb.x} y={sb.y} width={sb.w} height={sb.h} />
              <text class="sheetlabel" x={sb.x + px(8)} y={sb.y + px(18)} font-size={px(12)} text-anchor="start">
                {printInfo.scale !== null
                  ? t('plan.printScale.frame', { paper: printInfo.paper, n: printInfo.scale })
                  : t('plan.printScale.frameFit', { paper: printInfo.paper })}
              </text>
            </g>
          {/if}

          <!-- Les images posées et les zones colorées (format 20), imprimées : sous les murs et les symboles. -->
          {#each plan.images as im (im.id)}
            {@const st = imageState(im)}
            <g class="image" class:on={sel?.t === 'image' && sel.id === im.id} transform="translate({st.x} {st.y}) rotate({st.angle}) scale({im.mirror ? -1 : 1} 1)"
              onpointerdown={(e) => pick(e, 'image', im.id, im.x, im.y, im.angle)} oncontextmenu={(e) => openCtx(e, 'image', im.id)}>
              {#if urls[im.picture]}
                <image href={urls[im.picture]} x={-st.w / 2} y={-st.h / 2} width={st.w} height={st.h} preserveAspectRatio="none" />
              {/if}
              <rect class="frame" x={-st.w / 2} y={-st.h / 2} width={st.w} height={st.h} />
            </g>
          {/each}
          {#each plan.zones as z (z.id)}
            {@const st = zoneState(z)}
            {@const pts = st.custom ? rectCorners(st.x, st.y, st.w, st.h, st.angle) : z.corners}
            <polygon class="zone" class:on={sel?.t === 'zone' && sel.id === z.id} fill={z.fill}
              transform={st.custom ? undefined : `translate(${st.x - z.x} ${st.y - z.y})`}
              points={pts.map((c) => c.join(',')).join(' ')}
              onpointerdown={(e) => pick(e, 'zone', z.id, z.x, z.y, z.angle)} oncontextmenu={(e) => openCtx(e, 'zone', z.id)} />
          {/each}
          {#if drag?.t === 'drawZone' && drag.moved}
            <rect class="zone drawzone" fill={zoneFill(zoneColor)}
              x={Math.min(drag.x0, drag.x1)} y={Math.min(drag.y0, drag.y1)}
              width={Math.max(1, Math.abs(drag.x1 - drag.x0))} height={Math.max(1, Math.abs(drag.y1 - drag.y0))} />
          {/if}

          <!-- Les meubles, en trait fin gris, sous tout le reste : de simples repères. -->
          {#each plan.furniture as m (m.id)}
            {@const st = furnState(m)}
            {@const tf = st.resized
              ? `translate(${st.x} ${st.y}) rotate(${m.angle}) scale(${st.w / Math.max(1, m.width_cm)} ${st.h / Math.max(1, m.depth_cm)}) rotate(${-m.angle}) translate(${-m.x} ${-m.y})`
              : `translate(${st.x - m.x} ${st.y - m.y}) rotate(${st.angle - m.angle} ${m.x} ${m.y})`}
            <g class="furniture" class:on={sel?.t === 'furniture' && sel.id === m.id} transform={tf}
              onpointerdown={(e) => pick(e, 'furniture', m.id, m.x, m.y, m.angle)} oncontextmenu={(e) => openCtx(e, 'furniture', m.id)}>
              <polygon points={m.outline.map((c) => c.join(',')).join(' ')} />
              <path class="thin" d={path(m.lines)} />
            </g>
          {/each}

          <!-- Volumes de la salle de bain, vus de dessus, sous les murs : à l'écran seulement (ADR 0044). -->
          {#if volumesOn}
            {#each plan.volumes as v, i (i)}
              <g class="volume" class:v2={v.zone === 2} aria-hidden="true">
                <polygon points={v.outline.map((c) => c.join(',')).join(' ')} />
                <text x={v.label[0]} y={v.label[1]} font-size={px(11)} text-anchor="middle" dominant-baseline="middle">{t(v.zone === 2 ? 'plan.volumes.v2' : 'plan.volumes.v01')}</text>
              </g>
            {/each}
          {/if}

          {#each plan.walls as wall (wall.id)}
            {@const a = end(wall.x1, wall.y1)}
            {@const b = end(wall.x2, wall.y2)}
            {@const isOn = sel?.t === 'wall' && sel.id === wall.id}
            {#if isOn}
              <line class="wallhalo" x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(wall.thickness_cm, px(2)) + px(8)} />
            {/if}
            <line class="wall" class:on={isOn} x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(wall.thickness_cm, px(2))} />
          {/each}
          <!-- L'intérieur des murs, après tous leurs contours : deux murs qui se rejoignent s'ouvrent l'un dans l'autre. -->
          {#each plan.walls as wall (wall.id)}
            {@const a = end(wall.x1, wall.y1)}
            {@const b = end(wall.x2, wall.y2)}
            {@const isOn = sel?.t === 'wall' && sel.id === wall.id}
            {#if wall.thickness_cm > px(3)}
              <line class="wallfill" x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={wall.thickness_cm - px(2.4)} />
            {/if}
            <line class="hit" x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke-width={Math.max(wall.thickness_cm, px(14))}
              onpointerdown={(e) => pick(e, 'wall', wall.id)} oncontextmenu={(e) => openCtx(e, 'wall', wall.id)} />
            {#if isWall(tool) || isOn || drag?.t === 'corner'}
              {@render measure(a.x, a.y, b.x, b.y, isOn, wall.thickness_cm)}
            {/if}
          {/each}

          <!-- Portes et fenêtres : le mur est effacé sur leur largeur, puis les traits du cœur sont dessinés. -->
          {#each plan.openings as o (o.id)}
            <g class="opening" class:on={sel?.t === 'opening' && sel.id === o.id} class:away={(drag?.t === 'opening' || drag?.t === 'resizeOpening') && drag.id === o.id && drag.moved}>
              <line class="gap" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(o.wall_cm, px(2)) + px(1)} />
              <path class="thin" d={path(o.lines)} />
              {#if o.dashed.length}
                <path class="thin dash" d={path(o.dashed)} />
              {/if}
              <!-- Le battant et son arc se cliquent aussi, pas seulement la largeur dans le mur. -->
              <path class="hit" d={path(o.lines)} fill="none" stroke-width={px(12)}
                onpointerdown={(e) => pickOpening(e, o)} oncontextmenu={(e) => openCtx(e, 'opening', o.id)} />
              {#if o.dashed.length}
                <path class="hit" d={path(o.dashed)} fill="none" stroke-width={px(12)}
                  onpointerdown={(e) => pickOpening(e, o)} oncontextmenu={(e) => openCtx(e, 'opening', o.id)} />
              {/if}
              <line class="hit" x1={o.x1} y1={o.y1} x2={o.x2} y2={o.y2} stroke-width={Math.max(o.wall_cm, px(16))} style="stroke-linecap:butt"
                onpointerdown={(e) => pickOpening(e, o)} oncontextmenu={(e) => openCtx(e, 'opening', o.id)} />
            </g>
          {/each}
          <!-- Aperçu fantôme complet de l'ouverture (avec battant / vitrage / pointillés de garage). -->
          {#if slot && slotPreview}
            <g class="opening ghost">
              <line class="gap" x1={slot.x1} y1={slot.y1} x2={slot.x2} y2={slot.y2} stroke-width={Math.max(slot.thick, px(2)) + px(1)} />
              <line class="slot" x1={slot.x1} y1={slot.y1} x2={slot.x2} y2={slot.y2} stroke-width={Math.max(slot.thick, px(4))} />
              <path class="thin slotline" d={path(slotPreview.solid)} />
              {#if slotPreview.dashed.length}
                <path class="thin slotline dashed" d={path(slotPreview.dashed)} />
              {/if}
            </g>
          {/if}
          <!-- Cotes de distance aux deux extrémités du mur lors de la pose ou du déplacement d'une ouverture. -->
          {#if openingDims.length}
            {@const tk = px(4)}
            <g class="opdims" aria-hidden="true">
              {#each openingDims as d}
                <path class="opdim" d="M{d.x1} {d.y1}L{d.x2} {d.y2}M{d.x1 - d.nx * tk} {d.y1 - d.ny * tk}L{d.x1 + d.nx * tk} {d.y1 + d.ny * tk}M{d.x2 - d.nx * tk} {d.y2 - d.ny * tk}L{d.x2 + d.nx * tk} {d.y2 + d.ny * tk}" />
                <text class="measure strong" x={d.tx} y={d.ty} font-size={px(11)} text-anchor="middle">{t('plan.metres', { value: metres(d.len) })}</text>
              {/each}
            </g>
          {/if}

          {#each plan.stairs as stair (stair.id)}
            {@const st = stairState(stair)}
            {@const geom = st.custom ? stairPreview(st) : { outline: stair.outline, lines: stair.lines }}
            <g class="stair" class:on={sel?.t === 'stair' && sel.id === stair.id}
              transform={st.custom ? undefined : `translate(${st.x - stair.x} ${st.y - stair.y})`}
              onpointerdown={(e) => pick(e, 'stair', stair.id, stair.x, stair.y, stair.angle)} oncontextmenu={(e) => openCtx(e, 'stair', stair.id)}>
              <polygon points={geom.outline.map((c) => c.join(',')).join(' ')} />
              <path class="thin" d={path(geom.lines)} />
            </g>
          {/each}

          <!-- Aperçus fantômes des escaliers et des meubles à l'échelle exacte sous le pointeur. -->
          {#if tool === 'stair' && !armed && !drag && hover}
            {@const sp = straightStairPreview(hover.x, hover.y)}
            <g class="stair ghost">
              <polygon points={sp.outline.map((c) => c.join(',')).join(' ')} />
              <path class="thin" d={path(sp.lines)} />
            </g>
          {/if}
          {#if furnChoice && !armed && !drag && hover}
            {@const sc = Math.max(furnChoice.width_cm, furnChoice.depth_cm) / 34}
            <g class="furniture ghost" transform="translate({hover.x} {hover.y}) rotate({hover.angle ?? 0})">
              <rect class="footprint" x={-furnChoice.width_cm / 2} y={-furnChoice.depth_cm / 2} width={furnChoice.width_cm} height={furnChoice.depth_cm} />
              <g transform="scale({sc}) translate(-20 -20)"><path class="thin" d={path(furnChoice.icon)} /></g>
            </g>
          {/if}

          {#each plan.rooms as room (room.id)}
            <!-- Le cœur écarte le nom des symboles (`RoomView.at`) ; le glisser part de l'endroit où il est écrit. -->
            {@const p = held('room', room.id, room.x + room.at[0], room.y + room.at[1])}
            <text class="room" class:on={sel?.t === 'room' && sel.id === room.id} x={p.x} y={p.y + fs.room_dy * seen.room} font-size={roomSize} text-anchor="middle"
              onpointerdown={(e) => pick(e, 'room', room.id, room.x + room.at[0], room.y + room.at[1])} oncontextmenu={(e) => openCtx(e, 'room', room.id)}>{room.name}</text>
          {/each}

          <!-- Un repère un peu plus loin garde un trait vers son symbole, sous les symboles. -->
          {#each labels as mark (mark.id)}
            {#if mark.lead}<path class="lead" d="M{mark.lead[0]} {mark.lead[1]}L{mark.lead[2]} {mark.lead[3]}" />{/if}
          {/each}

          {#each plan.items as item (item.id)}
            {@const p = held('item', item.id, item.x, item.y, item.angle)}
            {@const isHl = !!highlightedItemIds?.has(item.id)}
            {@const isOut = filteredOut(item.what)}
            {@const isDim = !isOut && !!highlightedItemIds && !isHl}
            {@const m = marksOf(item, p)}
            {@const hs = Math.max(size, px(28))}
            {@const hw = Math.max(size * item.wide, hs)}
            {@const hpad = hs === size ? size * 0.08 : px(3)}
            {@const hrx = hs === size ? size * 0.1 : px(4)}
            <g class="item" class:on={sel?.t === 'item' && sel.id === item.id} class:linked={placedIs(item.what, target)} class:hl={isHl && !isOut} class:dim={isDim} class:out={isOut}
              onpointerdown={(e) => pick(e, 'item', item.id, item.x, item.y, item.angle)}
              onpointerenter={() => (hoveredItem = item.id)}
              onpointerleave={() => { if (hoveredItem === item.id) hoveredItem = null; }}
              oncontextmenu={(e) => openCtx(e, 'item', item.id)}>
              <!-- Le halo est aussi la zone où cliquer : jamais plus petite que 28 px à l'écran, même de loin. -->
              <rect class="halo" x={m.sx - hw / 2 - hpad} y={m.sy - hs / 2 - hpad} width={hw + hpad * 2} transform={item.wide > 1 ? `rotate(${p.angle} ${m.sx} ${m.sy})` : undefined} height={hs + hpad * 2} rx={hrx} />
              <g class="sy" transform="translate({m.sx - size / 2} {m.sy - size / 2}) scale({size / 40}) rotate({p.angle} 20 20)"><use href="#{planDefId(item.drawing)}" /></g>
              {#if item.hidden && !item.hidden.accepted}
                {@const r = Math.max(6, size * 0.2)}
                <g class="hiddenmark" transform="translate({m.sx + size * 0.45} {m.sy - size * 0.45})"><title>{t(hiddenText(item.hidden.by))}</title><circle {r} /><path d="M0 {-r * 0.55}V{r * 0.12}M0 {r * 0.5}V{r * 0.52}" stroke-width={r * 0.3} /></g>
              {/if}
              <!-- Rien d'autre que le symbole et son repère : la note et la mention (« spot ») restent sur le schéma (ADR 0040). -->
            </g>
          {/each}

          <!-- Les repères, rangés pour l'écran (`plan-marks.ts`). Un repère seul se glisse à la main (`move_label`) ; celui d'un
               groupe approche le groupe. Sans place libre sur la feuille (`label_crowded`), il est marqué ici, jamais sur la feuille. -->
          {#each heldMark ? [...labels, heldMark] : labels as mark (mark.id)}
            {@const item = plan.items.find((i) => i.id === mark.id)}
            {@const many = mark.ids.length > 1}
            {#if item}
              {@const crowded = !many && item.label_crowded}
              <text class="label" class:many class:crowded class:on={sel?.t === 'item' && mark.ids.includes(sel.id)}
                class:dim={!!highlightedItemIds && !mark.ids.some((id) => highlightedItemIds!.has(id))} x={mark.x} y={mark.y + labelSize * 0.35} font-size={labelSize} text-anchor="middle"
                onpointerdown={(e) => { if (!many) pickLabel(e, item); else if (tool === 'select' && !armed && !space && e.button === 0) { e.stopPropagation(); openGroup(mark); } }}
                oncontextmenu={(e) => { if (!many) openCtx(e, 'item', item.id); }}><title>{many ? t('plan.label.many', { n: mark.ids.length, label: item.label }) : t(crowded ? 'plan.label.crowded' : 'plan.label.drag')}</title>{mark.text}</text>
            {/if}
          {/each}

          <!-- Arcs visuels interrupteur ↔ lampe(s) à la sélection ou au survol (jamais imprimés). -->
          {#if controlArcs.length}
            <g class="controlarcs" aria-hidden="true">
              {#each controlArcs as arc (arc.key)}
                <path class="carc" d={arc.d} />
                <circle class="cdot" cx={arc.a.x} cy={arc.a.y} r={px(3.5)} />
                <circle class="cdot" cx={arc.b.x} cy={arc.b.y} r={px(3.5)} />
              {/each}
            </g>
          {/if}

          <!-- Points d'ancrage : chaque bout de mur, pour commencer le mur suivant (jamais imprimés). -->
          {#if isWall(tool) && !armed && !drag}
            {#each corners as c (`${c.x},${c.y}`)}
              <circle class="anchor" cx={c.x} cy={c.y} r={px(4)} stroke-width={px(1.5)} />
            {/each}
          {/if}

          <!-- Repères d'alignement des murs, à la manière de Figma (jamais imprimés) : axe ou face alignés,
               écarts égaux entre murs parallèles, murs de même longueur. -->
          {#if wallSnap}
            {#each wallSnap.same as g}
              <line class="same" x1={g.x1} y1={g.y1} x2={g.x2} y2={g.y2} stroke-width={px(4)} />
            {/each}
            {#each wallSnap.guides as g}
              <line class="guide" x1={g.x1} y1={g.y1} x2={g.x2} y2={g.y2} />
              {#each [[g.x1, g.y1], [g.x2, g.y2]] as [gx, gy]}
                <path class="guidex" d="M{gx - px(3.5)} {gy - px(3.5)}L{gx + px(3.5)} {gy + px(3.5)}M{gx - px(3.5)} {gy + px(3.5)}L{gx + px(3.5)} {gy - px(3.5)}" />
              {/each}
            {/each}
            {#each wallSnap.spacing as m}
              {@const vert = m.x1 === m.x2}
              {@const tk = px(5)}
              <path class="spacing" d={vert
                ? `M${m.x1} ${m.y1}L${m.x2} ${m.y2}M${m.x1 - tk} ${m.y1}L${m.x1 + tk} ${m.y1}M${m.x2 - tk} ${m.y2}L${m.x2 + tk} ${m.y2}`
                : `M${m.x1} ${m.y1}L${m.x2} ${m.y2}M${m.x1} ${m.y1 - tk}L${m.x1} ${m.y1 + tk}M${m.x2} ${m.y2 - tk}L${m.x2} ${m.y2 + tk}`} />
              <text class="spacingtag" x={vert ? m.x1 + px(8) : (m.x1 + m.x2) / 2} y={vert ? (m.y1 + m.y2) / 2 + px(4) : m.y1 - px(8)}
                font-size={px(11)} text-anchor={vert ? 'start' : 'middle'}>{t('plan.metres', { value: metres(m.len) })}</text>
            {/each}
          {/if}

          <!-- Poignées de manipulation directe sur l'élément choisi (coins, largeur d'ouverture, rotation libre). -->
          {#if tool === 'select' && !armed}
            {#if selWall}
              {#each [{ x: selWall.x1, y: selWall.y1 }, { x: selWall.x2, y: selWall.y2 }] as c}
                {@const p = end(c.x, c.y)}
                <circle class="handle" cx={p.x} cy={p.y} r={px(6)} stroke-width={px(1.5)} onpointerdown={(e) => grab(e, c)} />
              {/each}
            {:else if selOpening}
              {@const a = drag?.t === 'resizeOpening' && drag.id === selOpening.id && drag.moved ? { x: drag.slot.x1, y: drag.slot.y1 } : { x: selOpening.x1, y: selOpening.y1 }}
              {@const b = drag?.t === 'resizeOpening' && drag.id === selOpening.id && drag.moved ? { x: drag.slot.x2, y: drag.slot.y2 } : { x: selOpening.x2, y: selOpening.y2 }}
              <circle class="handle end" cx={a.x} cy={a.y} r={px(6)} stroke-width={px(1.5)} onpointerdown={(e) => grabOpeningEnd(e, selOpening, 'start')}><title>{t('plan.handle.resize')}</title></circle>
              <circle class="handle end" cx={b.x} cy={b.y} r={px(6)} stroke-width={px(1.5)} onpointerdown={(e) => grabOpeningEnd(e, selOpening, 'end')}><title>{t('plan.handle.resize')}</title></circle>
            {:else if selFurniture}
              {@const st = furnState(selFurniture)}
              {@const cs = rectCorners(st.x, st.y, st.w, st.h, st.angle)}
              {@const rh = rotateHandlePos(st.x, st.y, st.h / 2, st.angle, px(22))}
              {@const hs = px(5)}
              <line class="rotstem" x1={rh.stem.x} y1={rh.stem.y} x2={rh.handle.x} y2={rh.handle.y} />
              <circle class="handle rot" cx={rh.handle.x} cy={rh.handle.y} r={px(6)} stroke-width={px(1.5)}
                onpointerdown={(e) => grabRotate(e, 'furniture', selFurniture.id, selFurniture.x, selFurniture.y, selFurniture.angle)}><title>{t('plan.handle.rotate')}</title></circle>
              {#each cs as [cx, cy], idx (idx)}
                <rect class="handle corner" x={cx - hs} y={cy - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabRectCorner(e, 'furniture', selFurniture.id, idx as 0 | 1 | 2 | 3, { x: selFurniture.x, y: selFurniture.y, w: selFurniture.width_cm, h: selFurniture.depth_cm, angle: selFurniture.angle })}><title>{t('plan.handle.resize')}</title></rect>
              {/each}
            {:else if selZone}
              {@const st = zoneState(selZone)}
              {@const cs = rectCorners(st.x, st.y, st.w, st.h, st.angle)}
              {@const rh = rotateHandlePos(st.x, st.y, st.h / 2, st.angle, px(22))}
              {@const hs = px(5)}
              <line class="rotstem" x1={rh.stem.x} y1={rh.stem.y} x2={rh.handle.x} y2={rh.handle.y} />
              <circle class="handle rot" cx={rh.handle.x} cy={rh.handle.y} r={px(6)} stroke-width={px(1.5)}
                onpointerdown={(e) => grabRotate(e, 'zone', selZone.id, selZone.x, selZone.y, selZone.angle)}><title>{t('plan.handle.rotate')}</title></circle>
              {#each cs as [cx, cy], idx (idx)}
                <rect class="handle corner" x={cx - hs} y={cy - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabRectCorner(e, 'zone', selZone.id, idx as 0 | 1 | 2 | 3, { x: selZone.x, y: selZone.y, w: selZone.width_cm, h: selZone.depth_cm, angle: selZone.angle })}><title>{t('plan.handle.resize')}</title></rect>
              {/each}
            {:else if selImage}
              {@const st = imageState(selImage)}
              {@const cs = rectCorners(st.x, st.y, st.w, st.h, st.angle)}
              {@const rh = rotateHandlePos(st.x, st.y, st.h / 2, st.angle, px(22))}
              {@const hs = px(5)}
              <line class="rotstem" x1={rh.stem.x} y1={rh.stem.y} x2={rh.handle.x} y2={rh.handle.y} />
              <circle class="handle rot" cx={rh.handle.x} cy={rh.handle.y} r={px(6)} stroke-width={px(1.5)}
                onpointerdown={(e) => grabRotate(e, 'image', selImage.id, selImage.x, selImage.y, selImage.angle)}><title>{t('plan.handle.rotate')}</title></circle>
              {#each cs as [cx, cy], idx (idx)}
                <rect class="handle corner" x={cx - hs} y={cy - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabRectCorner(e, 'image', selImage.id, idx as 0 | 1 | 2 | 3, { x: selImage.x, y: selImage.y, w: selImage.width_cm, h: selImage.height_cm, angle: selImage.angle })}><title>{t('plan.handle.resize')}</title></rect>
              {/each}
            {:else if selStair}
              {@const st = stairState(selStair)}
              {@const topHalf = st.shape === 'spiral' ? st.width_cm / 2 : turns(st.shape) ? (st.length_cm + st.width_cm) / 2 : st.length_cm / 2}
              {@const rh = rotateHandlePos(st.x, st.y, topHalf, st.angle, px(22))}
              {@const hs = px(5)}
              <line class="rotstem" x1={rh.stem.x} y1={rh.stem.y} x2={rh.handle.x} y2={rh.handle.y} />
              <circle class="handle rot" cx={rh.handle.x} cy={rh.handle.y} r={px(6)} stroke-width={px(1.5)}
                onpointerdown={(e) => grabRotate(e, 'stair', selStair.id, selStair.x, selStair.y, selStair.angle)}><title>{t('plan.handle.rotate')}</title></circle>
              {#if st.shape === 'straight'}
                {@const cs = rectCorners(st.x, st.y, st.width_cm, st.length_cm, st.angle)}
                {#each cs as [cx, cy], idx (idx)}
                  <rect class="handle corner" style="cursor: {resizeCursor(st.angle + (idx % 2 === 0 ? 45 : 135))}" x={cx - hs} y={cy - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                    onpointerdown={(e) => grabRectCorner(e, 'stairStraight', selStair.id, idx as 0 | 1 | 2 | 3, { x: selStair.x, y: selStair.y, w: selStair.width_cm, h: selStair.length_cm, angle: selStair.angle })}><title>{t('plan.handle.resize')}</title></rect>
                {/each}
              {:else if turns(st.shape)}
                {@const qh = quarterStairHandles(st)}
                {@const diagCur = resizeCursor(st.angle + (st.mirror ? 135 : 45))}
                <rect class="handle corner" style="cursor: {diagCur}" x={qh.outer.x - hs} y={qh.outer.y - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabStairHandle(e, selStair, 'outer')}><title>{t('plan.handle.stairLanding')}</title></rect>
                <rect class="handle corner" style="cursor: {diagCur}" x={qh.inner.x - hs} y={qh.inner.y - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabStairHandle(e, selStair, 'inner')}><title>{t('plan.handle.stairWidth')}</title></rect>
                <rect class="handle corner" style="cursor: {resizeCursor(st.angle + 90)}" x={qh.flight1.x - hs} y={qh.flight1.y - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabStairHandle(e, selStair, 'flight1')}><title>{t('plan.handle.stairFlight1')}</title></rect>
                <rect class="handle corner" style="cursor: {resizeCursor(st.angle)}" x={qh.flight2.x - hs} y={qh.flight2.y - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                  onpointerdown={(e) => grabStairHandle(e, selStair, 'flight2')}><title>{t('plan.handle.stairFlight2')}</title></rect>
              {:else}
                {@const r = st.width_cm / 2}
                {#each [[r, 0, 0], [0, r, 90], [-r, 0, 0]] as [lx, ly, dir], idx (idx)}
                  {@const [rx, ry] = localToWorld(st.x, st.y, st.angle, lx, ly)}
                  <rect class="handle corner" style="cursor: {resizeCursor(st.angle + dir)}" x={rx - hs} y={ry - hs} width={hs * 2} height={hs * 2} rx={px(2)} stroke-width={px(1.5)}
                    onpointerdown={(e) => grabStairHandle(e, selStair, 'radius')}><title>{t('plan.handle.stairDiameter')}</title></rect>
                {/each}
              {/if}
            {:else if selItem}
              {@const p = held('item', selItem.id, selItem.x, selItem.y, selItem.angle)}
              {@const m = marksOf(selItem, p)}
              {@const rh = rotateHandlePos(m.sx, m.sy, size / 2 + px(3), p.angle, px(18))}
              <line class="rotstem" x1={rh.stem.x} y1={rh.stem.y} x2={rh.handle.x} y2={rh.handle.y} />
              <circle class="handle rot" cx={rh.handle.x} cy={rh.handle.y} r={px(5.5)} stroke-width={px(1.5)}
                onpointerdown={(e) => grabRotate(e, 'item', selItem.id, selItem.x, selItem.y, selItem.angle)}><title>{t('plan.handle.rotate')}</title></circle>
            {/if}
          {/if}

          {#if liveTag}
            <text class="measure strong livetag" x={liveTag.x} y={liveTag.y} font-size={px(12)} text-anchor="middle">{liveTag.text}</text>
          {/if}

          {#if isWall(tool) && !armed && hover}
            {@const thick = THICKNESS[WALL_TOOLS[tool]]}
            {#if wallFrom}
              <line class="rubber" x1={wallFrom.x} y1={wallFrom.y} x2={hover.x} y2={hover.y} stroke-width={Math.max(thick, px(2))} />
              {#if wallTyped}
                <text class="measure strong livetag" x={(wallFrom.x + hover.x) / 2} y={(wallFrom.y + hover.y) / 2 - thick / 2 - px(14)} font-size={px(13)} text-anchor="middle">{wallTyped} m ↵</text>
              {:else}
                {@render measure(wallFrom.x, wallFrom.y, hover.x, hover.y, true, thick)}
              {/if}
            {/if}
            {#if wallSnap && (wallSnap.corner || wallSnap.onWall)}
              <circle class="snapring" cx={hover.x} cy={hover.y} r={px(8)} stroke-width={px(2)} />
            {/if}
            <circle class="dot" cx={hover.x} cy={hover.y} r={px(4)} />
          {:else if drag?.t === 'corner' && drag.moved && wallSnap && (wallSnap.corner || wallSnap.onWall)}
            <circle class="snapring" cx={wallSnap.p.x} cy={wallSnap.p.y} r={px(9)} stroke-width={px(2)} />
          {/if}

          {#if tool === 'calibrate' && gauge}
            {@const b = gauge.b ?? hover}
            {#if b}<line class="rubber gauge" x1={gauge.a.x} y1={gauge.a.y} x2={b.x} y2={b.y} stroke-width={px(3)} />{/if}
            <circle class="dot" cx={gauge.a.x} cy={gauge.a.y} r={px(5)} />
            {#if gauge.b}<circle class="dot" cx={gauge.b.x} cy={gauge.b.y} r={px(5)} />{/if}
          {/if}
          {#if ghost && listDrag}
            <!-- Pendant un glisser depuis « À placer » : le même aperçu, là où le lâcher poserait le symbole. -->
            {@const gm = drawnAt(listDrag.mount, ghost.angle)}
            <g class="sy ghost" transform="translate({ghost.x + gm[0] - size / 2} {ghost.y + gm[1] - size / 2}) scale({size / 40}) rotate({ghost.angle} 20 20)">{@html draw(listDrag.drawing)}</g>
          {:else if ghost && !drag && (armedEntry || (tool === 'point' && adding))}
            <!-- Un nouveau point porte le dessin de son type (`symbols::name` : « socket » pour une prise neuve). -->
            {@const gm = drawnAt(armedEntry ? armedEntry.mount : adding ? plan.kind_mounts[adding] : null, ghost.angle)}
            <g class="sy ghost" transform="translate({ghost.x + gm[0] - size / 2} {ghost.y + gm[1] - size / 2}) scale({size / 40}) rotate({ghost.angle} 20 20)">{@html draw(armedEntry?.drawing ?? adding ?? '')}</g>
          {/if}
          </g>
        </svg>

        <!-- Pilule de mode actif, ou pilule de surbrillance de circuit en haut du canevas. -->
        {#if modeLabel}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="modepill glass" role="status" style="left: calc(50% - {(cardOpen ? CARD_W : 0) / 2}px)" onpointerdown={(e) => e.stopPropagation()} in:pop={{ y: -6, scale: 0.98, duration: 160 }} out:pop={{ y: -4, scale: 0.98, duration: 100, exit: true }}>
            <i class="modedot"></i>
            <span>{modeLabel}</span>
            <button onclick={() => { armed = null; choose('select'); }}>{t('plan.mode.done')}</button>
          </div>
        {:else if highlightedMeta}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="modepill hlpill glass" role="status" style="left: calc(50% - {(cardOpen ? CARD_W : 0) / 2}px)" onpointerdown={(e) => e.stopPropagation()} in:pop={{ y: -6, scale: 0.98, duration: 160 }} out:pop={{ y: -4, scale: 0.98, duration: 100, exit: true }}>
            <i class="modedot hldot"></i>
            <span>{t('plan.highlight.pill', { circuit: circuitText(highlightedMeta), n: highlightedItemIds?.size ?? 0 })}</span>
            <button onclick={() => (highlightCircuit = null)}>{t('plan.highlight.clear')}</button>
          </div>
        {/if}

        <!-- Mini-barre contextuelle collée à l'élément sélectionné : gestes ultra-fréquents sans traverser l'écran. -->
        {#if selBarPos && sel && !inHouse}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="selbar glass" role="group" bind:offsetWidth={selBarW} bind:offsetHeight={selBarH} aria-label={t('plan.quick.label')}
            style="left: {selBarPos.x}px; top: {selBarPos.y}px; max-width: {Math.max(160, roomW() - 24)}px" onpointerdown={(e) => e.stopPropagation()}
            in:pop={{ y: 3, scale: 0.97, duration: 130 }} out:pop={{ y: 2, scale: 0.98, duration: 90, exit: true }}>
            {#if selItem}
              {@const of = placedTarget(selItem.what)}
              <button title={t('plan.turn')} onclick={() => turnItem()}>{@render rotIcon()}<span>{t('plan.quick.turn')}</span></button>
              <button title={t('cross.showInSchema')} onclick={() => onshow(of)}>{t('plan.quick.schema')}</button>
              <button class="danger" onclick={removeSelected}>{t('plan.quick.remove')}</button>
            {:else if selOpening}
              {#if canFlipHinge(selOpening.kind)}
                <button title={t(flipHingeTitleKey(selOpening.kind))} onclick={() => exec({ type: 'flip_opening', opening: selOpening.id, side: false })}>{t('plan.flipHinge')}</button>
              {/if}
              {#if canFlipSide(selOpening.kind)}
                <button title={t('plan.flipSideTitle')} onclick={() => exec({ type: 'flip_opening', opening: selOpening.id, side: true })}>{t('plan.flipSide')}</button>
              {/if}
              <button class="danger" onclick={removeSelected}>{t('plan.quick.delete')}</button>
            {:else if selWall}
              <button class="danger" onclick={removeSelected}>{t('plan.quick.delete')}</button>
            {:else if selStair}
              <button title={t('plan.turn')} onclick={() => setStair({ turn: true })}>{@render rotIcon()}<span>{t('plan.quick.turn')}</span></button>
              {#if selStair.shape !== 'straight'}
                <button title={t('plan.stairMirror.' + selStair.shape)} onclick={() => setStair({ mirror: true })}>{t('plan.flipHinge')}</button>
              {/if}
              <button class="danger" onclick={removeSelected}>{t('plan.quick.delete')}</button>
            {:else if selFurniture}
              <button title={t('plan.turn')} onclick={() => setFurniture({ turn: true })}>{@render rotIcon()}<span>{t('plan.quick.turn')}</span></button>
              <button class="danger" onclick={removeSelected}>{t('plan.quick.remove')}</button>
            {:else if selImage}
              <button title={t('plan.turn')} onclick={() => setImage({ turn: true })}>{@render rotIcon()}<span>{t('plan.quick.turn')}</span></button>
              <button aria-pressed={selImage.mirror} onclick={() => setImage({ mirror: true })}>{t('plan.mirror')}</button>
              <button class="danger" onclick={removeSelected}>{t('plan.quick.remove')}</button>
            {:else if selZone}
              <button title={t('plan.turn')} onclick={() => setZone({ turn: true })}>{@render rotIcon()}<span>{t('plan.quick.turn')}</span></button>
              <button class="danger" onclick={removeSelected}>{t('plan.quick.remove')}</button>
            {:else if selRoom}
              <button class="danger" onclick={removeSelected}>{t('plan.quick.delete')}</button>
            {/if}
          </div>
        {/if}

        {#if !hasAnyContent && !wallFrom && !armed && tool === 'select'}
          <!-- Un écran vide offre les actions pour commencer (docs/04-ux.md, « Vide »). Dès qu'un outil est pris, il s'efface. -->
          <div class="empty" style="right: {cardOpen ? CARD_W : 0}px">
            <!-- Un plan qui se trace, murs puis porte, lampes et prise ; immobile si le système demande moins de mouvement. -->
            <svg class="house" viewBox="0 0 340 210" aria-hidden="true">
              <path class="gd" d={GRID} />
              <path class="wl" pathLength="1" d="M70 185V35H270V185H190" />
              <path class="wl b" pathLength="1" d="M150 185H70M170 35V110H270" />
              <path class="wl c" pathLength="1" d="M150 185A40 40 0 0 1 190 145V185" />
              <g class="lp" style="--d: 2.6s"><circle cx="120" cy="105" r="26" class="gl" /><path d="M112 97L128 113M128 97L112 113" /></g>
              <g class="lp" style="--d: 3s"><circle cx="220" cy="72" r="24" class="gl" /><path d="M212 64L228 80M228 64L212 80" /></g>
              <path class="lp" style="--d: 3.3s" d="M252 140H270M252 140a9 9 0 1 0 0 .1M252 131V149" />
            </svg>
            <b>{t('plan.empty')}</b><span>{t('plan.emptyText')}</span>
            <!-- L'appui ne doit pas atteindre le plan : il y commencerait un déplacement qui capture la souris, et le clic se perdrait. -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <p onpointerdown={(e) => e.stopPropagation()}>
              <button class="primary" onclick={() => { fold(true); chosen = 'build'; choose('wall'); }}>{t('plan.emptyWall')}</button>
              <button onclick={() => { fold(true); chosen = 'place'; }}>{t('plan.emptyPlace')}</button>
              <button disabled={reading} onclick={() => fileInput?.click()}>{t(reading ? 'plan.bg.reading' : 'plan.emptyImport')}</button>
            </p>
          </div>
        {/if}

        {#if naming && namingPos}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="naming glass" style="left: {namingPos.x}px; top: {namingPos.y}px"
            in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}
            onpointerdown={(e) => e.stopPropagation()}
            onfocusout={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) commitName(); }}>
            <input aria-label={t('plan.roomName')} placeholder={t('plan.roomPlaceholder')}
              maxlength="60" bind:value={naming.name} use:focus
              onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); commitName(); } else if (e.key === 'Escape') { e.preventDefault(); naming = null; } }} />
            <div class="roomchips">
              {#each ROOM_PRESETS as key (key)}
                <button type="button" onclick={() => commitName(t('plan.roomPreset.' + key))}>{t('plan.roomPreset.' + key)}</button>
              {/each}
            </div>
          </div>
        {/if}

        {#if measurePos && gauge?.b}
          <form class="measurebox glass" style="left: {measurePos.x}px; top: {measurePos.y}px" onsubmit={commitMeasure}
            in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}
            onpointerdown={(e) => e.stopPropagation()}>
            <label>{t('plan.bg.length')} <input inputmode="decimal" bind:value={gauge.text} use:focus placeholder="4,20" /></label>
            <button class="primary" type="submit">{t('plan.bg.lengthOk')}</button>
          </form>
        {/if}

        <!-- Fiche de droite : surface en verre alignée sur `aside.panel` de l'étape Installation, bouton ✕ et pied fixe. -->
        {#if cardOpen}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <aside class="card" onpointerdown={(e) => e.stopPropagation()} in:panelSlide={{ x: 18, duration: 200 }} out:panelSlide={{ x: 10, duration: 120, exit: true }}>
            <button class="quiet close" title={t('panel.close')} aria-label={t('panel.close')} onclick={closeCard}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
            </button>
            {#if tool === 'adjust' && bg}
              <div class="pbody">
                <h2>{t('plan.group.background')}</h2>
                <p>{t('plan.bg.adjustHelp')}</p>
                <label class="slider">{t('plan.bg.angle')} <span>{String(bgAnglePreview ?? bg.angle).replace('.', ',')}°</span>
                  <input type="range" min="-45" max="45" step="0.5" value={Math.max(-45, Math.min(45, bgAnglePreview ?? bg.angle))}
                    oninput={(e) => (bgAnglePreview = parseFloat(e.currentTarget.value))}
                    onchange={(e) => setBackgroundAngle(parseFloat(e.currentTarget.value))} />
                </label>
                {#key bg.angle}
                  <label>{t('plan.bg.angle')}
                    <input inputmode="decimal" value={String(bg.angle).replace('.', ',')} onchange={(e) => setBackgroundAngle(parseFloat(e.currentTarget.value.replace(',', '.')))}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/key}
                <label class="slider">{t('plan.bg.opacity')} <span>{Math.round(bgOpacity * 100)} %</span>
                  <input type="range" min="10" max="85" step="5" value={Math.round(bgOpacity * 100)}
                    oninput={(e) => (bgOpacity = parseFloat(e.currentTarget.value) / 100)} />
                </label>
                <div class="acts">
                  <button onclick={() => setBackgroundAngle(bg!.angle + 90)}>{t('plan.turn')}</button>
                </div>
              </div>
              <div class="pfoot">
                <button class="primary full" onclick={() => choose('select')}>{t('plan.bg.done')}</button>
              </div>
            {:else if selItem}
              <!-- Les actions (tourner, inverser, retirer) sont dans la mini-barre ; la fiche ne les reprend qu'en 3D, sans mini-barre. -->
              {@const of = placedTarget(selItem.what)}
              {@const info = selItemInfo}
              <div class="pbody">
                <h2>{t(selItem.name)}{#if selItem.label}<span>{selItem.label}</span>{/if}</h2>
                {#if info && (info.t === 'point' || info.t === 'button')}
                  {@const lit = activeHighlight === info.meta.id}
                  <div class="circuitbox">
                    <div class="cbhead">
                      <b>{circuitText(info.meta)}</b>
                      <button class="eyebtn" class:on={lit} aria-pressed={lit}
                        title={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                        aria-label={t(lit ? 'plan.highlight.off' : 'plan.highlight.on')}
                        onclick={() => toggleHighlight(info.meta.id)}>{@render eyeIcon()}</button>
                    </div>
                    <span class="cbmeta">{circuitSummary(info.circuit, info.row)}</span>
                  </div>
                {:else if info?.t === 'board'}
                  <div class="circuitbox">
                    <b>{info.board.name}</b>
                    <span class="cbmeta">{info.circuits === 1 ? t('plan.item.boardSummaryOne') : t('plan.item.boardSummary', { n: info.circuits })}</span>
                  </div>
                {/if}
                {#if inHouse}
                  <div class="acts">
                    <button onclick={() => onshow(of)}>{t('cross.showInSchema')}</button>
                    <button onclick={() => turnItem()}>{t('plan.turn')}</button>
                  </div>
                {/if}
                {#if selItem.hidden}
                  <div class="hiddenbox" class:accepted={selItem.hidden.accepted}>
                    <b>{t(hiddenText(selItem.hidden.by))}</b>
                    <span>{t(selItem.hidden.accepted ? 'hidden.accepted' : 'findings.advice')}</span>
                    <button onclick={() => exec({ type: 'accept_hidden', placement: selItem.id, ok: !selItem.hidden?.accepted })}>{t(selItem.hidden.accepted ? 'hidden.again' : 'hidden.accept')}</button>
                  </div>
                {/if}
                {#if selItem.height}
                  {@const high = selItem.height}
                  {#key selItem.id + ':' + high.cm + ':' + high.set}
                    <label>{t('height.label')}
                      <input inputmode="decimal" value={metres(high.cm)} onchange={(e) => setHeight(e.currentTarget)}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  {/key}
                  <p class="smallhelp">{t('height.help', { value: metres(high.usual) })}</p>
                  {#if high.set}<div class="acts"><button onclick={() => exec({ type: 'set_height', placement: selItem.id, height_cm: null })}>{t('height.reset')}</button></div>{/if}
                {/if}
                {#if info?.t === 'point'}
                  {#key info.point.id + ':' + (info.point.note ?? '')}
                    <label>{t('note.label')}
                      <input value={info.point.note ?? ''} maxlength={MAX_NOTE_CHARS} placeholder={t('note.placeholder')}
                        onchange={(e) => exec({ type: 'set_note', point: info.point.id, note: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  {/key}
                  <p class="smallhelp">{t('note.help', { max: MAX_NOTE_CHARS })}</p>
                  {#if !info.isIntermediate && info.kind?.socket}
                    <!-- Le nombre de prises se règle sur le schéma seulement. -->
                    <div class="quickopts">
                      {#each (['waterproof', 'child_safe'] as SocketOption[]) as option}
                        <label class="check"><input type="checkbox" checked={info.point[option]} onchange={(e) => exec({ type: 'set_socket_option', point: info.point.id, option, on: e.currentTarget.checked })} /> {t('socket.' + option)}</label>
                      {/each}
                    </div>
                  {:else if !info.isIntermediate && info.kind?.light}
                    <div class="quickopts">
                      <label class="check"><input type="checkbox" checked={info.point.waterproof} onchange={(e) => exec({ type: 'set_socket_option', point: info.point.id, option: 'waterproof', on: e.currentTarget.checked })} /> {t('light.waterproof')}</label>
                    </div>
                    {#if isLamp(info.point.kind)}<LampChoice point={info.point} onrun={exec} />{/if}
                  {:else if !info.isIntermediate && isDetectorKind(info.point.kind)}
                    <div class="shapes" role="group" aria-label={t('detector.beam')}>
                      {#each DETECTOR_BEAMS as b (b.kind)}
                        <button class:on={info.point.kind === b.kind} aria-pressed={info.point.kind === b.kind}
                          onclick={() => { if (info.point.kind !== b.kind) exec({ type: 'set_switch_kind', point: info.point.id, kind: b.kind }); }}>{t(b.label)}</button>
                      {/each}
                    </div>
                    <p class="smallhelp">{t('detector.beam.help')}</p>
                  {/if}
                {/if}
                {#if selItem.angle !== 0}
                  <p class="anglehint">{t('plan.angle')} : {selItem.angle}°</p>
                {/if}
                {#if hereCount > 1}<p>{t('cross.hereN', { n: hereCount })}</p>{/if}
                {@render alsoOn(t('cross.alsoOn'))}
                <p>{t('plan.takeOffHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.takeOff')}</button></div>{/if}
            {:else if selOpening}
              <div class="pbody">
                <h2>{t('plan.opening.' + selOpening.kind)}</h2>
                {#if inHouse && (canFlipHinge(selOpening.kind) || canFlipSide(selOpening.kind))}
                  <div class="acts">
                    {#if canFlipHinge(selOpening.kind)}
                      <button title={t(flipHingeTitleKey(selOpening.kind))} onclick={() => exec({ type: 'flip_opening', opening: selOpening.id, side: false })}>{t('plan.flipHinge')}</button>
                    {/if}
                    {#if canFlipSide(selOpening.kind)}
                      <button title={t('plan.flipSideTitle')} onclick={() => exec({ type: 'flip_opening', opening: selOpening.id, side: true })}>{t('plan.flipSide')}</button>
                    {/if}
                  </div>
                {/if}
                {#key selOpening.id + ':' + selOpening.width_cm}
                  <label>{t('plan.width')}
                    <input inputmode="decimal" value={metres(selOpening.width_cm)} onchange={(e) => setWidth(selOpening.id, e.currentTarget.value)}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/key}
                <div class="widthchips" role="group" aria-label={t('plan.widthPresets')}>
                  {#each PRESET_WIDTHS[selOpening.kind] as cm (cm)}
                    <button type="button" class:on={selOpening.width_cm === cm} aria-pressed={selOpening.width_cm === cm}
                      disabled={selOpeningWallLen > 0 && cm > selOpeningWallLen}
                      onclick={() => exec({ type: 'set_opening_width', opening: selOpening.id, width_cm: cm })}>
                      {t('plan.metres', { value: metres(cm) })}
                    </button>
                  {/each}
                </div>
                <p>{t('plan.openingHelp')}</p>
                {#if selOpening.kind === 'garage'}<p>{t('plan.garageHelp')}</p>{/if}
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeOpening')}</button></div>{/if}
            {:else if selStair}
              <div class="pbody">
                <h2>{t('plan.stair')}</h2>
                {#if inHouse}
                  <div class="acts">
                    <button onclick={() => setStair({ turn: true })}>{t('plan.turn')}</button>
                    {#if selStair.shape !== 'straight'}
                      <button onclick={() => setStair({ mirror: true })}>{t('plan.stairMirror.' + selStair.shape)}</button>
                    {/if}
                  </div>
                {/if}
                <div class="shapes" role="group" aria-label={t('plan.stairShape')}>
                  {#each SHAPES as shape}
                    <button class:on={selStair.shape === shape} aria-pressed={selStair.shape === shape} onclick={() => { if (selStair && selStair.shape !== shape) exec({ type: 'set_stair_shape', stair: selStair.id, shape }); }}>{t('plan.stairShape.' + shape)}</button>
                  {/each}
                </div>
                {#key selStair.id + ':' + selStair.shape + ':' + selStair.width_cm + ':' + selStair.length_cm + ':' + selStair.length2_cm}
                  {#if selStair.shape === 'spiral'}
                    <label>{t('plan.diameter')}
                      <input inputmode="decimal" value={metres(selStair.width_cm)} onchange={(e) => setStair({ width: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  {:else}
                    <div class="pair">
                      <label>{t('plan.width')}
                        <input inputmode="decimal" value={metres(selStair.width_cm)} onchange={(e) => setStair({ width: e.currentTarget.value })}
                          onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                      </label>
                      <label>{t(turns(selStair.shape) ? 'plan.stairLength1' : 'plan.stairLength')}
                        <input inputmode="decimal" value={metres(selStair.length_cm)} onchange={(e) => setStair({ length: e.currentTarget.value })}
                          onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                      </label>
                    </div>
                  {/if}
                  {#if turns(selStair.shape)}
                    <label>{t('plan.stairLength2')}
                      <input inputmode="decimal" value={metres(selStair.length2_cm)} onchange={(e) => setStair({ length2: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  {/if}
                {/key}
                <p>{t('plan.stairHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeStair')}</button></div>{/if}
            {:else if selFurniture}
              <div class="pbody">
                <h2>{t('furniture.' + selFurniture.kind)}</h2>
                {#if inHouse}
                  <div class="acts">
                    <button onclick={() => setFurniture({ turn: true })}>{t('plan.turn')}</button>
                  </div>
                {/if}
                {#key selFurniture.id + ':' + selFurniture.width_cm + ':' + selFurniture.depth_cm}
                  <div class="pair">
                    <label>{t('plan.width')}
                      <input inputmode="decimal" value={metres(selFurniture.width_cm)} onchange={(e) => setFurniture({ width: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                    <label>{t('plan.depth')}
                      <input inputmode="decimal" value={metres(selFurniture.depth_cm)} onchange={(e) => setFurniture({ depth: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  </div>
                {/key}
                {#if selFurniture.height}
                  {@const high = selFurniture.height}
                  {#key selFurniture.id + ':' + high.cm + ':' + high.set}
                    <label>{t('height.center')}
                      <input inputmode="decimal" value={metres(high.cm)} onchange={(e) => setFurnitureHeight(e.currentTarget)}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  {/key}
                  <p class="smallhelp">{t('height.help', { value: metres(high.usual) })}</p>
                  {#if high.set}<div class="acts"><button onclick={() => exec({ type: 'set_furniture_height', furniture: selFurniture.id, height_cm: null })}>{t('height.reset')}</button></div>{/if}
                {/if}
                <p>{t('plan.furnitureHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeFurniture')}</button></div>{/if}
            {:else if selImage}
              <div class="pbody">
                <h2>{t('plan.image')}</h2>
                {#if inHouse}
                  <div class="acts">
                    <button onclick={() => setImage({ turn: true })}>{t('plan.turn')}</button>
                    <button aria-pressed={selImage.mirror} onclick={() => setImage({ mirror: true })}>{t('plan.mirror')}</button>
                  </div>
                {/if}
                {#key selImage.id + ':' + selImage.width_cm}
                  <label>{t('plan.width')}
                    <input inputmode="decimal" value={metres(selImage.width_cm)} onchange={(e) => setImage({ width: e.currentTarget.value })}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/key}
                <p>{t('plan.imageHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeImage')}</button></div>{/if}
            {:else if selZone}
              <div class="pbody">
                <h2>{t('plan.zone')}</h2>
                {#if inHouse}
                  <div class="acts">
                    <button onclick={() => setZone({ turn: true })}>{t('plan.turn')}</button>
                  </div>
                {/if}
                <div class="swatches" role="group" aria-label={t('plan.zoneColor')}>
                  {#each plan?.zone_colors ?? [] as [key, hex] (key)}
                    <button class:on={selZone.color === key} aria-pressed={selZone.color === key} title={t('plan.color.' + key)} aria-label={t('plan.color.' + key)}
                      onclick={() => setZone({ color: key })}><i style="background: {hex}"></i></button>
                  {/each}
                </div>
                {#key selZone.id + ':' + selZone.width_cm + ':' + selZone.depth_cm}
                  <div class="pair">
                    <label>{t('plan.width')}
                      <input inputmode="decimal" value={metres(selZone.width_cm)} onchange={(e) => setZone({ width: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                    <label>{t('plan.depth')}
                      <input inputmode="decimal" value={metres(selZone.depth_cm)} onchange={(e) => setZone({ depth: e.currentTarget.value })}
                        onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                    </label>
                  </div>
                {/key}
                <p>{t('plan.zoneHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeZone')}</button></div>{/if}
            {:else if selWall}
              <div class="pbody">
                <h2>{t('plan.wall')}</h2>
                <div class="shapes" role="group" aria-label={t('plan.wallKind')}>
                  {#each Object.entries(WALL_TOOLS) as [toolName, kind]}
                    <button class:on={selWall.kind === kind} aria-pressed={selWall.kind === kind} onclick={() => { if (selWall && selWall.kind !== kind) exec({ type: 'set_wall_kind', wall: selWall.id, kind }); }}>{t('plan.tool.' + toolName)}</button>
                  {/each}
                </div>
                {#key selWall.id + ':' + selWall.length_cm}
                  <label>{t('plan.length')}
                    <input inputmode="decimal" value={metres(selWall.length_cm)} onchange={(e) => setLength(selWall.id, e.currentTarget.value)}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/key}
                <p>{t('plan.lengthHelp')}</p>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeWall')}</button></div>{/if}
            {:else if selRoom}
              <div class="pbody">
                <h2>{t('plan.room')}</h2>
                {#if plan?.walls.length}<button title={t('house.insideTip')} onclick={() => { if (selRoom) visitRoom(selRoom.id); }}>{t('house.inside')}</button>{/if}
                {#key selRoom.id + ':' + selRoom.name}
                  <label>{t('plan.roomName')}
                    <input maxlength="60" value={selRoom.name} onchange={(e) => exec({ type: 'rename_room', room: selRoom.id, name: e.currentTarget.value })}
                      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
                  </label>
                {/key}
                <div class="roomchips">
                  {#each ROOM_PRESETS as key (key)}
                    {@const preset = t('plan.roomPreset.' + key)}
                    <button type="button" onclick={() => { if (selRoom) exec({ type: 'rename_room', room: selRoom.id, name: preset }); }}>{preset}</button>
                  {/each}
                </div>
              </div>
              {#if inHouse}<div class="pfoot"><button class="danger" onclick={removeSelected}>{t('plan.removeRoom')}</button></div>{/if}
            {:else if target && targetInfo && !sel && !armed && tool === 'select'}
              <!-- Le point ou le tableau choisi dans l'unifilaire n'a aucun symbole sur ce niveau. -->
              {@const shown = target}
              <div class="pbody">
                <h2>{t(targetInfo.name)}{#if targetInfo.label}<span>{targetInfo.label}</span>{/if}</h2>
                <div class="acts">
                  {#if !elsewhere.length && targetEntry}
                    {@const entry = targetEntry}
                    <button onclick={() => { armed = entry.what; chosen = 'place'; }}>{t('cross.placeOnPlan')}</button>
                  {/if}
                  <button onclick={() => onshow(shown)}>{t('cross.showInSchema')}</button>
                </div>
                {#if elsewhere.length}
                  <p>{t('cross.notHere')}</p>
                  {@render alsoOn(t('cross.placedOn'))}
                {:else if targetEntry}
                  <p>{t('cross.notPlaced')}</p>
                {/if}
              </div>
            {/if}
          </aside>
        {/if}

        {#if showMinimap && !inHouse}
          <PlanMinimap
            {plan}
            camera={miniCam ?? cam}
            roomWidth={roomW()}
            roomHeight={h}
            label={t('plan.minimap.label')}
            hidden={!!drag && drag.t !== 'pan'}
            selectedItemId={sel?.t === 'item' ? sel.id : null}
            {highlightedItemIds}
            onmove={(next) => { commitLiveCam(); cancelCamAnim(); cam = boundedCam(next); }}
          />
        {/if}

        <!-- Toast « Annuler » après une suppression ou un retrait (docs/04-ux.md, principe 4). -->
        {#if notice && !drag}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="toast" role="status" style="left: calc(50% - {(cardOpen ? CARD_W : 0) / 2}px)" onpointerdown={(e) => e.stopPropagation()} in:pop={{ y: 8, scale: 0.98, duration: 160 }} out:pop={{ y: 6, scale: 0.98, duration: 110, exit: true }}>
            <span>{notice.text}</span>
            {#if notice.undo && view.can_undo && onundo}<button onclick={undoNotice}>{t('action.undo')}</button>{/if}
          </div>
        {/if}

        {#if bgDropping}
          <div class="bgdrop" aria-hidden="true" in:pop={{ y: 0, scale: 0.99, duration: 140 }} out:pop={{ y: 0, scale: 0.99, duration: 100, exit: true }}><span>{t('plan.bg.drop')}</span></div>
        {/if}
      {/if}
    </div>

    <footer class="status">
      {#if plan}
        <span class="state" class:todo={plan.remaining > 0}><i></i>{plan.remaining > 0 ? t('plan.remaining', { n: plan.remaining }) : t('plan.allPlaced')}</span>
      {/if}
      {#if hint}<span class="hint" role={imageNotice ? 'status' : undefined}>{hint}</span>{/if}
      <div class="tools">
        {#if inHouse && HouseComp}
          <button class="housebtn" disabled={imageBusy} title={t('house.saveTip')} onclick={saveHouse}>{t('house.save')}</button>
        {/if}
        {#if printInfo && !inHouse}
          <div class="menuwrap">
            <button class="scalebtn" class:on={barMenu === 'sheet'} aria-expanded={barMenu === 'sheet'} title={t('plan.printScale.tip', { paper: printInfo.paper })} onclick={() => toggleMenu('sheet')}>
              {printInfo.scale !== null
                ? t('plan.printScale.frame', { paper: printInfo.paper, n: printInfo.scale })
                : t('plan.printScale.frameFit', { paper: printInfo.paper })}
              {@render chevron(barMenu === 'sheet')}
            </button>
            {#if barMenu === 'sheet'}
              <div class="barmenu up glass" style="max-height: {menuMax}px" role="group" aria-label={t('plan.printScale.label')} use:menuKeys in:pop={{ y: 4, duration: 140 }} out:pop={{ y: 2, scale: 0.98, duration: 90, exit: true }}>
                {#if plan?.items.length}
                  <h3>{t('plan.symbolSize.label')}</h3>
                  {#each SYMBOL_SIZES as s (s)}
                    <button class="sizepick" class:on={symbolSize === s} aria-pressed={symbolSize === s} title={t('plan.symbolSize.tip')}
                      onclick={() => { if (symbolSize !== s) exec({ type: 'set_symbol_size', size: s }); }}>{t('plan.symbolSize.' + s)}{@render tick(symbolSize === s)}</button>
                  {/each}
                {/if}
                <h3>{t('plan.printScale.label')}</h3>
                <button class="sheetshow" aria-pressed={showSheet} onclick={() => (showSheet = !showSheet)}>{t('plan.printScale.showFrame')}{@render tick(showSheet)}</button>
                <button class="sheetfit" onclick={() => { barMenu = null; showSheet = true; fit(true, printInfo?.sheetBox); }}>{t('plan.printScale.fitSheet')}</button>
                <p>{t('plan.printScale.tip', { paper: printInfo.paper })}</p>
              </div>
            {/if}
          </div>
        {/if}
        {#if !inHouse}<div class="zoom">
          <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={!cam} onclick={() => zoom(0.8)}>−</button>
          <output aria-label={t('zoom.level')}>{zoomPercent} %</output>
          <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={!cam} onclick={() => zoom(1.25)}>+</button>
          <button title={t('plan.help.fit')} disabled={!cam} onclick={() => fit(true)}>{t('zoom.fit')}</button>
        </div>
        {:else if houseReady}<div class="zoom">
          <button title={t('zoom.out')} aria-label={t('zoom.out')} onclick={() => houseView?.zoom(1.25)}>−</button>
          <button title={t('zoom.in')} aria-label={t('zoom.in')} onclick={() => houseView?.zoom(0.8)}>+</button>
          {#if !visiting}<button onclick={() => houseView?.whole()}>{t('zoom.fit')}</button>{/if}
        </div>{/if}
        <div class="helppin">
          <button class="help" aria-expanded={helpOpen} title={t('plan.help.label')} aria-label={t('plan.help.label')}
            onclick={() => { helpOpen = !helpOpen; barMenu = null; ctx = null; }}>?</button>
          {#if helpOpen}
            <div class="bubble" role="note" in:pop={{ y: 6, scale: 0.96, duration: 150 }} out:pop={{ y: 4, scale: 0.98, duration: 100, exit: true }}>
              <b>{t('plan.help.label')}</b>
              <ul>
                {#if inHouse}
                <li>{t(visiting ? 'house.hintInside' : 'house.hint')}</li>
                <li>{t(visiting ? 'house.walk' : 'house.enterHelp')}</li>
                <li>{t('house.notice')}</li>
                {:else}
                <li>{t('plan.help.select')}</li>
                <li>{t('plan.help.wheel')}</li>
                <li>{t('plan.help.zoom')}</li>
                <li>{t('plan.help.pan')}</li>
                <li>{t('plan.help.fit')}</li>
                <li>{t('plan.help.floors')}</li>
                <li>{t('plan.help.shift')}</li>
                <li>{t('plan.help.nudge')}</li>
                <li>{t('plan.help.wallLength')}</li>
                <li>{t('plan.help.escape')}</li>
                <li>{t('plan.help.delete')}</li>
                <li>{t('plan.help.context')}</li>
                <li>{t('plan.help.drop')}</li>
                {/if}
              </ul>
            </div>
          {/if}
        </div>
      </div>
    </footer>
  </div>

  <input class="file" type="file" accept="image/jpeg,image/png,application/pdf" tabindex="-1" aria-hidden="true" bind:this={fileInput} onchange={importPicture} />
  <input class="file" type="file" accept="image/jpeg,image/png" tabindex="-1" aria-hidden="true" bind:this={imageInput} onchange={importImage} />
</div>

{#if ctx && plan}
  {@const targetSel = ctx.sel}
  <div class="ctx" role="menu" aria-label={t('ctx.label')} style="left: {ctx.x}px; top: {ctx.y}px" in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
    {#if targetSel.t === 'item'}
      {@const item = plan.items.find((i) => i.id === targetSel.id)}
      {#if item}
        <button role="menuitem" onclick={() => { const of = placedTarget(item.what); ctx = null; onshow(of); }}>{t('cross.showInSchema')}</button>
        <button role="menuitem" onclick={() => { ctx = null; turnItem(item); }}>{t('plan.turn')}</button>
        {#if item.label_moved}
          <button role="menuitem" onclick={() => { const placement = item.id; ctx = null; exec({ type: 'move_label', placement, at: null }); }}>{t('plan.label.reset')}</button>
        {/if}
      {/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.takeOff')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'opening'}
      {@const op = plan.openings.find((o) => o.id === targetSel.id)}
      {#if op && canFlipHinge(op.kind)}
        <button role="menuitem" onclick={() => { ctx = null; exec({ type: 'flip_opening', opening: op.id, side: false }); }}>{t('plan.flipHinge')}</button>
      {/if}
      {#if op && canFlipSide(op.kind)}
        <button role="menuitem" onclick={() => { ctx = null; exec({ type: 'flip_opening', opening: op.id, side: true }); }}>{t('plan.flipSide')}</button>
      {/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeOpening')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'stair'}
      {@const st = plan.stairs.find((s) => s.id === targetSel.id)}
      {#if st}
        <button role="menuitem" onclick={() => { ctx = null; setStair({ turn: true }, st); }}>{t('plan.turn')}</button>
        {#if st.shape !== 'straight'}
          <button role="menuitem" onclick={() => { ctx = null; setStair({ mirror: true }, st); }}>{t('plan.stairMirror.' + st.shape)}</button>
        {/if}
      {/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeStair')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'furniture'}
      {@const m = plan.furniture.find((x) => x.id === targetSel.id)}
      {#if m}<button role="menuitem" onclick={() => { ctx = null; setFurniture({ turn: true }, m); }}>{t('plan.turn')}</button>{/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeFurniture')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'image'}
      {@const im = plan.images.find((x) => x.id === targetSel.id)}
      {#if im}
        <button role="menuitem" onclick={() => { ctx = null; setImage({ turn: true }, im); }}>{t('plan.turn')}</button>
        <button role="menuitem" onclick={() => { ctx = null; setImage({ mirror: true }, im); }}>{t('plan.mirror')}</button>
      {/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeImage')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'zone'}
      {@const z = plan.zones.find((x) => x.id === targetSel.id)}
      {#if z}<button role="menuitem" onclick={() => { ctx = null; setZone({ turn: true }, z); }}>{t('plan.turn')}</button>{/if}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeZone')}<kbd>Suppr</kbd></button>
    {:else if targetSel.t === 'wall'}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeWall')}<kbd>Suppr</kbd></button>
    {:else}
      <button role="menuitem" class="danger" onclick={() => removeTarget(targetSel)}>{t('plan.removeRoom')}<kbd>Suppr</kbd></button>
    {/if}
  </div>
{/if}

<DragCard bind:this={card} held={listHeld} ok={listOver} adds />

<style>
  /* Même mise en page deux feuilles que l'étape Installation (App.svelte) : colonne à rail + zone de travail. */
  .wrap { position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr); column-gap: var(--gap); min-width: 0; min-height: 0; }

  /* Colonne « Éléments du plan » : rail nommé (72 px) + liste ; repliée, il reste le rail. */
  /* En 3D, on regarde : la colonne revient avec le plan. */
  .wrap.inhouse { grid-template-columns: minmax(0, 1fr); }
  .wrap.inhouse > .list { display: none; }
  .list { width: 308px; min-height: 0; display: flex; flex-direction: column; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .list.folded { width: 72px; }
  .list.folded .shell { grid-template-columns: 72px; }
  .list.folded .rail { border-right: 0; }
  .unfold { flex: none; display: grid; place-items: center; width: 40px; height: 40px; min-height: 0; padding: 0; }
  .unfold svg, .fold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }

  .shell { flex: 1; min-height: 0; display: grid; grid-template-columns: 72px minmax(0, 1fr); }
  .rail { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 8px 0; border-right: 1px solid var(--line); overflow: auto; }
  .fam { position: relative; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; width: 64px; height: 54px; min-height: 0; padding: 0; border: 0; border-radius: var(--radius); background: transparent; color: var(--text); transition: background-color .14s var(--ease), color .14s var(--ease); }
  .fam:hover { background: rgba(12, 13, 16, .06); }
  .fam svg { width: 26px; height: 26px; }
  .famname { font-size: var(--label); font-weight: 560; line-height: 14px; white-space: nowrap; }
  .fam .sy { stroke: currentColor; stroke-width: 2; }
  .fam .sy :global(.fill) { fill: currentColor; }
  .fam::after { content: ""; position: absolute; left: -4px; top: 19px; width: 3px; height: 16px; border-radius: 2px; background: var(--volt); box-shadow: 0 0 0 1px var(--accent); opacity: 0; transform: scaleY(.3); transition: opacity .16s var(--ease), transform .18s var(--ease); pointer-events: none; }
  .fam.on { background: var(--accent); color: #fff; }
  .fam.on::after { opacity: 1; transform: scaleY(1); }
  .fam .badge { position: absolute; right: 8px; top: 3px; min-width: 16px; padding: 0 3px; border-radius: 999px; background: var(--panel); box-shadow: 0 0 0 1px var(--line-strong); font-size: var(--label); font-weight: 650; line-height: 15px; text-align: center; color: var(--text); font-variant-numeric: tabular-nums; }
  .fam.on .badge { background: var(--volt); box-shadow: 0 0 0 1px var(--accent); color: var(--on-volt); }

  .col { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 44px; padding: 0 6px 0 14px; }
  .list h2 { margin: 0; font-size: 14px; font-weight: 620; letter-spacing: -0.015em; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .fold { display: grid; place-items: center; width: 32px; min-height: 32px; padding: 0; }
  .search { flex: none; display: block; width: calc(100% - 20px); margin: 0 10px 8px; min-height: 36px; border: 1px solid var(--line-strong); background: var(--panel); font-size: 14px; }
  .field { flex: none; display: flex; flex-direction: column; gap: 4px; margin: 0 10px 8px; font-size: 14px; color: var(--text-2); }
  .field select { min-height: 34px; font-size: 14px; }
  .rows { flex: 1; min-height: 0; overflow: auto; padding: 0 6px 12px; }
  .rows h3 { margin: 12px 8px 4px; font-size: 14px; font-weight: 600; color: var(--muted); }
  .rows h3:first-child { margin-top: 4px; }
  .rows .ghead { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .rows .ghead > span:first-child { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .rows .gmeta { flex: none; display: inline-flex; align-items: center; gap: 4px; }
  .rows .gcount { flex: none; font-variant-numeric: tabular-nums; }
  .eyebtn { display: grid; place-items: center; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; border-radius: 6px; background: transparent; color: var(--muted); }
  .eyebtn:hover { background: rgba(12, 13, 16, .08); color: var(--text); }
  .eyebtn.on { background: var(--accent-bg); color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .eye { width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .layico { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .rotico { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .toolswatches { padding: 4px 8px 6px; }

  .row { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 40px; padding: 2px 8px; border-color: transparent; border-radius: var(--radius); background: transparent; font-weight: 400; text-align: left; touch-action: none; transition: background-color .12s var(--ease), border-color .12s var(--ease), opacity .15s var(--ease); }
  /* La ligne qu'on est en train de glisser : pâle, en place, on voit d'où vient le symbole. */
  .row.held { opacity: .35; }
  .row:not(.tool) { cursor: grab; user-select: none; }
  .row:hover { background: rgba(12, 13, 16, .055); border-color: transparent; }
  /* L'élément ou l'outil pris : cadre et texte gras, pas seulement une couleur (docs/04-ux.md). */
  .row.on { background: var(--accent-bg); border-color: var(--accent); font-weight: 600; }
  .row:disabled { opacity: .5; }
  .row svg { flex: none; width: 28px; height: 28px; }
  .row .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; }
  .row .what b { margin-right: 6px; font-weight: 650; font-variant-numeric: tabular-nums; }
  .row .left { flex: none; font-size: var(--label); font-weight: 400; color: var(--muted); font-variant-numeric: tabular-nums; }
  .rownote { display: block; font-size: 14px; font-weight: 400; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .done, .note { margin: 6px 8px; font-size: 14px; color: var(--muted); }
  .done { display: flex; align-items: center; gap: 8px; color: var(--text-2); font-weight: 500; }
  .done i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .placedbox { margin-top: 12px; padding-top: 8px; border-top: 1px solid var(--line); }
  .subtoggle { display: flex; align-items: center; gap: 6px; width: 100%; min-height: 36px; padding: 0 8px; border: 0; background: transparent; font-size: 14px; font-weight: 600; color: var(--text-2); text-align: left; }
  .subtoggle:hover { background: rgba(12, 13, 16, .055); color: var(--text); }
  .placedrow { opacity: .88; }
  .placedrow:hover, .placedrow.on { opacity: 1; }
  .chev { flex: none; width: 14px; height: 14px; fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform .12s var(--ease); }
  .subtoggle .chev.open { transform: rotate(90deg); }
  .act .chev.open, .scalebtn .chev.open { transform: rotate(180deg); }
  .row svg .icon { fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .zoneicon { fill: #f2d35c; fill-opacity: .6; stroke: currentColor; }

  /* Zone de travail : feuille arrondie à droite de la colonne. */
  .work { container-type: inline-size; display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr) auto; min-width: 0; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .tophead { position: relative; z-index: 20; }
  .bar { display: flex; align-items: center; gap: 8px; min-height: 48px; padding: 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .spacer { flex: 1; }
  .seg { flex: 0 1 auto; min-width: 0; display: flex; gap: 2px; padding: 2px; overflow-x: auto; border-radius: var(--radius); background: var(--fill); }
  .seg button { flex: none; display: inline-flex; align-items: center; gap: 6px; min-height: 30px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 8px; background: transparent; font-size: 14px; color: var(--muted); font-weight: 540; }
  .seg button[aria-disabled=true] { opacity: .6; }
  .seg button:hover { background: transparent; color: var(--text); }
  .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .act { flex: none; display: inline-flex; align-items: center; gap: 6px; min-height: 32px; padding: 0 10px; white-space: nowrap; border: 0; background: transparent; font-size: 14px; color: var(--accent); }
  .act:hover:not(:disabled) { background: var(--hover); }
  .act.on { background: rgba(12, 13, 16, .08); font-weight: 600; }
  .act:disabled { color: var(--muted); }
  .act svg { flex: none; width: 18px; height: 18px; }
  .act .chev { width: 14px; height: 14px; }
  .viewdot { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .floorwrap { flex: 0 1 auto; min-width: 0; }
  .floorbtn { max-width: 100%; font-size: 14px; font-weight: 620; color: var(--text); }
  .floorname { min-width: 0; max-width: 260px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .reading { flex: none; color: var(--muted); }

  .menuwrap { position: relative; flex: none; }
  .barmenu { position: absolute; right: 0; top: calc(100% + 6px); z-index: 30; width: 272px; padding: 4px; background: #fff; transform-origin: top right; }
  .barmenu button { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 36px; padding: 0 10px; border: 0; border-radius: 8px; background: transparent; font-size: 14px; font-weight: 500; text-align: left; color: var(--text); transition: background-color .1s var(--ease); }
  .barmenu button:hover:not(:disabled) { background: var(--hover); }
  .barmenu button.on { background: var(--accent-bg); font-weight: 600; }
  .barmenu button.danger { color: var(--err); }
  .barmenu { overflow-y: auto; }
  .barmenu.up { top: auto; bottom: calc(100% + 6px); transform-origin: bottom right; }
  .barmenu h3 { margin: 0; padding: 8px 10px 4px; font-size: 14px; font-weight: 600; color: var(--muted); }
  .barmenu p { margin: 0; padding: 4px 10px 8px; font-size: 14px; color: var(--muted); }
  .barmenu select { width: calc(100% - 20px); margin: 0 10px 4px; min-height: 36px; font-size: 14px; }
  .floormenu { left: 0; right: auto; width: 340px; max-width: calc(100cqw - 24px); transform-origin: top left; }
  .floorrow { display: flex; align-items: center; gap: 2px; min-height: 48px; border-radius: 8px; }
  .floorrow.on { background: var(--accent-bg); }
  .barmenu .floorpick { flex: 1; min-width: 0; min-height: 48px; flex-direction: column; align-items: flex-start; justify-content: center; line-height: 1.3; }
  .barmenu .floorpick.on { background: transparent; }
  .floorpick .floorname { max-width: 100%; }
  .floorcount { font-size: 14px; font-weight: 400; color: var(--muted); font-variant-numeric: tabular-nums; }
  .barmenu .iconbtn { flex: none; width: 40px; min-height: 40px; padding: 0; justify-content: center; color: var(--text-2); }
  .iconbtn svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .barmenu .iconbtn:disabled { opacity: .4; }
  .floorrow.edit, .floorrow.ask { gap: 4px; padding: 4px; }
  .floorrow.edit input { flex: 1; min-width: 0; min-height: 40px; font-size: 14px; }
  .floorrow.ask { column-gap: 8px; flex-wrap: wrap; justify-content: flex-end; }
  .floorrow.ask p { flex: 1 1 100%; padding: 4px 6px; line-height: 1.4; }
  .floorrow.ask b { display: block; font-weight: 600; color: var(--text); overflow-wrap: anywhere; }
  .floorrow .do, .floorrow .no { flex: none; width: auto; min-height: 40px; padding: 0 14px; justify-content: center; font-weight: 600; }
  .barmenu .floorrow .do { background: var(--accent); color: #fff; }
  .barmenu .floorrow .do:hover:not(:disabled) { background: var(--accent); opacity: .88; }
  .barmenu .floorrow .do:disabled { background: var(--fill); color: var(--muted); }
  .tick { flex: none; width: 16px; height: 16px; fill: none; stroke: var(--accent); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .barmenu button:disabled { color: var(--muted); }
  .barmenu hr { margin: 4px 6px; border: 0; border-top: 1px solid var(--line); }

  .panel { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 8px 16px 8px 12px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 14px; }
  .panel label { display: inline-flex; align-items: center; gap: 8px; color: var(--text-2); }
  .panel input:not([type]), .panel input[type="number"] { min-height: 32px; width: 180px; }
  .panel input[type="number"] { width: 84px; }
  .panel button { min-height: 32px; padding: 0 12px; font-size: 14px; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .check input { width: 16px; height: 16px; min-height: 0; accent-color: var(--accent); }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); transition: background-color .18s var(--ease); }
  .state.todo i { background: var(--warn-dot); }
  .state.err i { background: var(--err); }

  /* Canevas du plan. */
  .stage { position: relative; min-height: 0; overflow: hidden; background: var(--paper); touch-action: none; user-select: none; }
  .stage.draw { cursor: crosshair; }
  .stage.pan { cursor: grabbing; }
  .stage.pan > svg { pointer-events: none; }
  svg { display: block; }
  .stage > svg { background: #fff; }
  .stage > svg .world { transform-origin: 0px 0px; will-change: transform; }
  .stage > svg .sy { stroke-width: var(--sy-sw, 1.6); }
  .gridrect { pointer-events: none; opacity: 0; visibility: hidden; transition: opacity .16s var(--ease), visibility 0s .16s; }
  .gridrect.on { opacity: 1; visibility: visible; transition: opacity .16s var(--ease); }
  .g1 { fill: none; stroke: #eef0f3; stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .g2 { fill: none; stroke: #dfe3e9; stroke-width: 1px; vector-effect: non-scaling-stroke; }

  /* Murs, portes, fenêtres et escaliers en gris (#5d6878) ; halo volt à la sélection (« Le fil »). */
  .wallhalo { stroke: var(--volt); stroke-linecap: square; opacity: .48; pointer-events: none; }
  .wall { stroke: #5d6878; stroke-linecap: square; pointer-events: none; }
  .wall.on { stroke: var(--accent); }
  .wallfill { stroke: #e3e7ec; stroke-linecap: square; pointer-events: none; }
  .hit { stroke: transparent; stroke-linecap: square; }
  .stage:not(.draw) .hit, .stage:not(.draw) .item, .stage:not(.draw) .room, .stage:not(.draw) .stair, .stage:not(.draw) .furniture, .stage:not(.draw) .image, .stage:not(.draw) .zone { cursor: pointer; }
  .gap { stroke: #fff; pointer-events: none; }
  .thin { fill: none; stroke: #5d6878; stroke-width: 1.5px; stroke-linecap: round; stroke-linejoin: round; vector-effect: non-scaling-stroke; pointer-events: none; }
  .opening .thin.dash { stroke: #7b8594; stroke-width: 1.15px; stroke-dasharray: 4 3; opacity: .78; }
  .opening.on .thin { stroke: var(--accent); stroke-width: 2.2px; }
  .opening.on .thin.dash { stroke: var(--accent); stroke-width: 1.4px; opacity: .88; }
  .stair .thin { stroke: var(--faint); stroke-width: 1px; }
  .stair.on .thin { stroke: var(--accent); }
  .stair.on polygon { fill: rgba(76, 157, 255, .28); }
  .opening.away { opacity: .3; }
  .slot { stroke: var(--volt); opacity: .28; pointer-events: none; }
  .slotline { stroke: var(--accent); }
  .slotline.dashed { stroke-dasharray: 4 3; stroke-width: 1.15px; opacity: .78; }
  .opdims { pointer-events: none; }
  .opdim { fill: none; stroke: var(--accent); stroke-width: 1.1px; opacity: .65; vector-effect: non-scaling-stroke; }
  .stair polygon { fill: #fff; stroke: none; }
  .stair.ghost polygon { fill: rgba(76, 157, 255, .14); }
  .stair.ghost .thin { stroke: var(--accent); }

  .bg { pointer-events: none; }
  .ghostfloor { opacity: .24; pointer-events: none; }
  .ghostfloor .gwall { stroke: #4a6484; stroke-linecap: square; }
  .ghostfloor .ggap { stroke: #fff; }
  .ghostfloor .gthin { fill: none; stroke: #4a6484; stroke-width: 1.4px; stroke-linecap: round; stroke-linejoin: round; vector-effect: non-scaling-stroke; }
  .ghostfloor .gthin.dashed { stroke-dasharray: 5 4; }
  .ghostfloor .gstair { fill: rgba(74, 100, 132, .12); stroke: none; }
  .sheetpreview { pointer-events: none; }
  .sheetframe { fill: none; stroke: #3769be; stroke-width: 1.5px; stroke-dasharray: 8 6; opacity: .55; vector-effect: non-scaling-stroke; }
  .sheetlabel { fill: #3769be; font-family: var(--font); font-weight: 600; font-variant-numeric: tabular-nums; paint-order: stroke; stroke: #fff; stroke-width: 3px; vector-effect: non-scaling-stroke; opacity: .82; }
  .drawzone { stroke: var(--accent); stroke-width: 1.5px; stroke-dasharray: 5 4; vector-effect: non-scaling-stroke; pointer-events: none; }
  .gauge { stroke-linecap: round; opacity: .9; }
  .file { display: none; }

  .image .frame { fill: none; stroke: transparent; vector-effect: non-scaling-stroke; stroke-width: 2px; }
  .image.on .frame { stroke: var(--accent); stroke-width: 2.5px; }
  .zone { fill-opacity: .5; stroke: none; }
  .zone.on { stroke: var(--accent); stroke-width: 2.5px; vector-effect: non-scaling-stroke; }
  .furniture polygon { fill: #fff; fill-opacity: .01; stroke: none; }
  .volume { pointer-events: none; }
  .volume polygon { fill: rgba(76, 157, 255, .12); stroke: rgba(76, 157, 255, .55); stroke-width: 1px; stroke-dasharray: 4 3; vector-effect: non-scaling-stroke; }
  .volume.v2 polygon { fill: rgba(76, 157, 255, .06); }
  .volume text { fill: #3d6fb0; font-family: var(--font); }
  .furniture .thin { stroke: var(--faint); stroke-width: 1px; }
  .furniture.on polygon { fill: rgba(76, 157, 255, .28); }
  .furniture.on .thin { stroke: var(--accent); }
  .furniture.ghost .footprint { fill: rgba(76, 157, 255, .14); stroke: none; }
  .furniture.ghost .thin { stroke: var(--accent); stroke-width: 1.4px; }

  /* Repères d'alignement : un magenta propre, lisible sur le plan gris et distinct du volt et de l'erreur. */
  .guide { stroke: #d1267a; stroke-width: 1.25px; stroke-dasharray: 5 3; vector-effect: non-scaling-stroke; pointer-events: none; }
  .guidex, .spacing { stroke: #d1267a; stroke-width: 1.25px; fill: none; vector-effect: non-scaling-stroke; pointer-events: none; }
  .spacingtag { fill: #d1267a; font-family: var(--font); font-weight: 650; font-variant-numeric: tabular-nums; paint-order: stroke; stroke: #fff; stroke-width: 3px; pointer-events: none; }
  .same { stroke: #d1267a; opacity: .35; stroke-linecap: butt; pointer-events: none; }
  .anchor { fill: #fff; stroke: var(--accent); opacity: .8; pointer-events: none; }
  .snapring { fill: rgba(76, 157, 255, .28); stroke: var(--accent); pointer-events: none; }
  .rubber { stroke: var(--accent); stroke-linecap: square; opacity: .55; pointer-events: none; }
  .dot { fill: var(--accent); pointer-events: none; }
  .measure { fill: var(--muted); font-family: var(--font); font-variant-numeric: tabular-nums; pointer-events: none; paint-order: stroke; stroke: #fff; stroke-width: 3px; vector-effect: non-scaling-stroke; }
  .measure.strong { fill: var(--accent); font-weight: 600; }
  .room { fill: var(--muted); font-family: var(--font); }
  .room.on { fill: var(--accent); font-weight: 650; paint-order: stroke; stroke: rgba(76, 157, 255, .45); stroke-width: 4px; vector-effect: non-scaling-stroke; }
  .sy { fill: none; stroke: #1b2330; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill), .sy-def :global(.fill) { fill: #1b2330; }
  .sy :global(text), .sy-def :global(text) { fill: #1b2330; stroke: none; font-family: var(--font); }
  .row .sy { stroke: currentColor; stroke-width: 2; }
  .row .sy :global(.fill) { fill: currentColor; }
  .row .sy :global(text) { fill: currentColor; }
  .halo { fill: #fff; fill-opacity: .01; stroke: none; }
  /* Même sélection que Unifilaire.svelte : fond bleu pâle volt, filet encre. */
  .item { transition: opacity .12s var(--ease); }
  .item.on .halo { fill: rgba(76, 157, 255, .32); fill-opacity: 1; stroke: var(--accent); stroke-width: 1.5px; vector-effect: non-scaling-stroke; }
  .item.linked:not(.on) .halo { fill: var(--accent-bg); fill-opacity: 1; stroke: var(--accent); stroke-width: 1.5px; stroke-dasharray: 4 3; vector-effect: non-scaling-stroke; }
  .item.hl:not(.on) .halo { fill: rgba(55, 105, 190, .2); fill-opacity: 1; stroke: #3769be; stroke-width: 1.6px; vector-effect: non-scaling-stroke; }
  .item.dim { opacity: .22; }
  .item.dim:hover { opacity: .68; }
  /* Pâli par le filtre de famille : visible pour garder les repères, mais ni pris ni survolé. */
  .item.out { opacity: .14; pointer-events: none; }
  .controlarcs { pointer-events: none; }
  .carc { fill: none; stroke: #2563eb; stroke-width: 1.8px; stroke-dasharray: 5 4; stroke-linecap: round; opacity: .8; vector-effect: non-scaling-stroke; }
  .cdot { fill: #2563eb; opacity: .85; }
  /* Un repère se saisit pour être déplacé (format 24) ; il reste au-dessus du halo de son symbole. */
  .label { fill: #1b2330; font-family: var(--font); font-weight: 650; font-variant-numeric: tabular-nums; cursor: move; paint-order: stroke; stroke: rgba(255, 255, 255, .85); stroke-width: 3px; vector-effect: non-scaling-stroke; }
  .label.crowded { fill: var(--warn); stroke: #fff8e6; stroke-width: 4px; }
  .label.many { cursor: zoom-in; }
  .label.on { fill: var(--accent); }
  .label.dim { opacity: .22; }
  .lead { fill: none; stroke: var(--faint); stroke-width: 1px; vector-effect: non-scaling-stroke; pointer-events: none; }
  .ghost { opacity: .55; pointer-events: none; }
  .rotstem { stroke: var(--accent); stroke-width: 1.3px; vector-effect: non-scaling-stroke; pointer-events: none; opacity: .75; }
  .handle { fill: #fff; stroke: var(--accent); cursor: move; }
  .handle.corner { cursor: nwse-resize; }
  .handle.rot { cursor: grab; }
  .handle.end { cursor: ew-resize; }
  .handle:hover { fill: var(--volt); }
  .livetag { font-weight: 650; }

  /* Prise derrière une armoire, interrupteur derrière une porte : un conseil, à l'écran seulement (ADR 0053). */
  .hiddenmark { pointer-events: none; }
  .hiddenmark circle { fill: #fff4e5; stroke: #b45309; stroke-width: 1.5; }
  .hiddenmark path { fill: none; stroke: #7c3a06; stroke-linecap: round; }
  .hiddenbox { display: grid; gap: 6px; justify-items: start; padding: 10px 12px; border: 1px solid #b45309; border-radius: var(--radius); background: #fff4e5; color: #5f2d05; font-size: 14px; }
  .hiddenbox.accepted { border-color: var(--line-strong); background: transparent; color: var(--text-2); }
  .hiddenbox button { min-height: 32px; }

  /* Pilule de mode actif / surbrillance en haut au centre du canevas. */
  /* La vue 3D couvre le plan, sous la fiche de droite et les messages. */
  .houseview { position: absolute; inset: 0; z-index: 9; display: grid; background: var(--paper); }
  .housebtn { display: inline-flex; align-items: center; gap: 6px; }
  /* Au-dessus de la vue 3D : c'est aussi là qu'on arrête de suivre un circuit. */
  .modepill.hlpill { z-index: 10; }
  .housewait { position: absolute; inset: 0; pointer-events: none; }
  .houseview > p { margin: 0; padding: 24px; }
  .modepill { position: absolute; top: 12px; z-index: 8; display: inline-flex; align-items: center; gap: 10px; max-width: calc(100% - 24px); padding: 4px 6px 4px 12px; transform: translateX(-50%); background: rgba(255, 255, 255, .92); font-size: 14px; font-weight: 560; color: var(--text); }
  .modepill span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .modepill button { flex: none; min-height: 30px; padding: 0 12px; border-color: var(--line-strong); border-radius: 8px; background: var(--panel); font-size: 14px; font-weight: 600; color: var(--text); }
  .modepill button:hover { background: var(--hover); }
  .modedot { flex: none; width: 7px; height: 7px; border-radius: 50%; background: var(--volt); box-shadow: 0 0 0 1.5px var(--accent); }
  .modedot.hldot { background: #3769be; box-shadow: 0 0 0 1.5px #1d4ed8; }

  /* Mini-barre contextuelle collée à la sélection. */
  .selbar { position: absolute; z-index: 9; display: inline-flex; flex-wrap: wrap; width: max-content; align-items: center; gap: 2px; padding: 3px; background: rgba(255, 255, 255, .94); transform-origin: center bottom; }
  .selbar button { display: inline-flex; align-items: center; gap: 6px; min-height: 40px; padding: 0 12px; border: 0; border-radius: 9px; background: transparent; font-size: 14px; font-weight: 560; color: var(--text); white-space: nowrap; transition: background-color .1s var(--ease); }
  .selbar button:hover { background: var(--hover); }
  .selbar button[aria-pressed="true"] { background: var(--accent-bg); font-weight: 620; }
  .selbar button.danger { color: var(--err); }
  .selbar button.danger:hover { background: var(--err-bg); }

  /* Écran vide. */
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; pointer-events: none; }
  .house { flex: 0 1 236px; min-height: 0; width: 380px; max-width: 100%; margin-bottom: 12px; overflow: visible; fill: none; stroke: var(--text); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .house .gd { stroke: var(--line); stroke-width: 1; }
  .house .wl { stroke-width: 5; stroke-dasharray: 1; animation: trace 1.3s var(--ease) both; }
  .house .b { animation-delay: 1.1s; }
  .house .c { stroke-width: 2.4; animation-delay: 2s; }
  .house .gl { fill: #ffe9a6; stroke: none; }
  .house .lp { animation: light .5s var(--d) both; }
  @keyframes trace { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
  @keyframes light { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .house .wl, .house .lp { animation: none; } }
  .empty b { font-size: 18px; font-weight: 650; }
  .empty span { max-width: 440px; font-size: 14px; color: var(--muted); }
  .empty p { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin: 16px 0 0; pointer-events: auto; }

  /* Bulles flottantes bornées dans la zone visible. */
  .naming { position: absolute; z-index: 11; width: 260px; padding: 8px; background: rgba(255, 255, 255, .95); transform-origin: top left; }
  .naming input { display: block; width: 100%; min-height: 36px; font-size: 14px; }
  .roomchips { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 8px; }
  .roomchips button { min-height: 28px; padding: 0 8px; border-color: var(--line); border-radius: 8px; background: rgba(12, 13, 16, .04); font-size: 14px; font-weight: 500; color: var(--text-2); transition: background-color .12s var(--ease), color .12s var(--ease); }
  .roomchips button:hover { background: var(--hover); color: var(--text); }
  .measurebox { position: absolute; z-index: 11; display: flex; align-items: flex-end; gap: 8px; padding: 10px; background: rgba(255, 255, 255, .95); font-size: 14px; transform-origin: top left; }
  .measurebox label { display: flex; flex-direction: column; gap: 4px; color: var(--text-2); }
  .measurebox input { width: 100px; min-height: 34px; font-size: 15px; }
  .measurebox button { min-height: 34px; padding: 0 12px; font-size: 14px; }

  /* Fiche de droite : presque opaque, bouton ✕, corps défilable, pied fixe (identique à aside.panel). */
  .card { position: absolute; top: var(--gap); right: var(--gap); z-index: 10; width: 312px; max-height: calc(100% - 2 * var(--gap)); display: flex; flex-direction: column; padding: 0; border: 0; border-radius: var(--radius-lg); overflow: hidden;
    background: rgba(255, 255, 255, .97); box-shadow: var(--glass-shadow); }
  .card .close { position: absolute; z-index: 1; top: 6px; right: 6px; display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; background: transparent; }
  .card .close:hover { background: var(--hover); }
  .card .close svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .pbody { flex: 1; min-height: 0; overflow: auto; padding: 16px 16px 16px; }
  .pfoot { flex: none; padding: 8px 16px; border-top: 1px solid var(--line); }
  .pfoot .danger { width: 100%; min-height: 40px; margin: 0; background: transparent; color: var(--err); }
  .pfoot .danger:hover { background: var(--err-bg); }
  .pfoot .full { width: 100%; min-height: 40px; }
  .card h2 { display: flex; align-items: baseline; gap: 8px; margin: 0 0 4px; padding-right: 36px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  .card h2 span { font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .card p { margin: 8px 0; font-size: 14px; color: var(--muted); }
  .card .smallhelp { margin: -2px 0 8px; font-size: 14px; }
  .card .anglehint { margin: 6px 0; font-size: 14px; font-variant-numeric: tabular-nums; }
  .circuitbox { display: flex; flex-direction: column; gap: 2px; margin: 6px 0 8px; padding: 8px 10px; border: 1px solid var(--line); border-radius: var(--radius); background: rgba(12, 13, 16, .035); }
  .cbhead { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .circuitbox b { font-size: 14px; font-weight: 620; color: var(--text); min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cbmeta { font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  .card label { display: block; margin: 8px 0; font-size: 14px; font-weight: 500; color: var(--muted); }
  .card input:not([type="range"]):not([type="checkbox"]) { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; color: var(--text); font-variant-numeric: tabular-nums; }
  .quickopts { display: flex; flex-direction: column; gap: 6px; margin: 8px 0; }
  .card .check { display: flex; align-items: center; gap: 8px; margin: 0; font-size: 14px; font-weight: 400; color: var(--text); cursor: pointer; }
  .card .slider { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 4px; }
  .card .slider span { font-size: 14px; font-weight: 600; color: var(--text); font-variant-numeric: tabular-nums; }
  .card .slider input[type="range"] { width: 100%; min-height: 24px; margin: 2px 0 0; padding: 0; border: 0; background: transparent; accent-color: var(--accent); }
  .acts { display: flex; flex-wrap: wrap; gap: 0 2px; margin: 4px 0 8px -8px; }
  .acts button { min-height: 36px; margin: 0; padding: 0 8px; border-color: transparent; background: transparent; font-size: 14px; font-weight: 500; color: var(--text); }
  .acts button:hover:not(:disabled) { background: var(--hover); }
  .acts button[aria-pressed="true"] { background: var(--accent-bg); font-weight: 600; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin: 4px 0; }
  .pair label { margin: 4px 0; }
  .widthchips { display: flex; flex-wrap: wrap; gap: 4px; margin: 0 0 8px; }
  .widthchips button { flex: 1 0 auto; min-height: 28px; padding: 0 8px; border: 1px solid var(--line); border-radius: 8px; background: rgba(12, 13, 16, .035); font-size: 14px; font-weight: 500; font-variant-numeric: tabular-nums; color: var(--text-2); transition: background-color .12s var(--ease), color .12s var(--ease), border-color .12s var(--ease); }
  .widthchips button:hover:not(:disabled) { background: var(--hover); color: var(--text); }
  .widthchips button.on { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 600; }
  .widthchips button:disabled { opacity: .4; cursor: not-allowed; }
  .shapes { display: grid; grid-template-columns: 1fr 1fr; margin: 6px 0 10px; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .shapes button { min-height: 34px; padding: 0 8px; border: 0; border-radius: 0; background: transparent; font-size: 14px; color: var(--text-2); }
  .shapes button:nth-child(even) { border-left: 1px solid var(--line); }
  .shapes button:nth-child(n + 3) { border-top: 1px solid var(--line); }
  .shapes button.on { background: var(--accent); color: #fff; font-weight: 600; }
  .swatches { display: flex; gap: 8px; margin: 4px 0 8px; }
  .swatches button { display: grid; place-items: center; width: 36px; height: 36px; min-height: 36px; padding: 0; border-radius: var(--radius); }
  .swatches button i { width: 20px; height: 20px; border-radius: 50%; }
  .swatches button.on { box-shadow: 0 0 0 2px var(--accent); }
  .also { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 8px; }
  .also .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 14px; font-weight: 600; text-decoration: underline; }

  /* Toast « Supprimé — Annuler » et dépôt de fond de plan. */
  .toast { position: absolute; bottom: 16px; z-index: 12; display: flex; align-items: center; gap: 12px; max-width: min(520px, calc(100% - 32px)); padding: 6px 6px 6px 16px; transform: translateX(-50%); border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); box-shadow: var(--glass-shadow); color: var(--text); font-size: 14px; }
  .toast button { flex: none; min-height: 32px; padding: 0 12px; font-weight: 600; color: var(--accent); }
  .bgdrop { position: absolute; inset: 12px; z-index: 35; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: var(--radius-lg); background: rgba(227, 239, 255, .9); pointer-events: none; }
  .bgdrop span { font-size: 16px; font-weight: 620; color: var(--accent); text-align: center; padding: 0 16px; }

  /* Barre d'état et bulle d'aide `?` (identique à App.svelte). */
  .status { position: relative; z-index: 15; display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 48px; padding: 0 12px 0 16px; border-top: 1px solid var(--line); background: var(--panel); }
  .status .state { flex: none; }
  .status .hint { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; color: var(--muted); }
  .tools { flex: none; display: flex; align-items: center; gap: 8px; }
  .scalebtn, .housebtn { flex: none; min-height: 32px; padding: 0 10px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: transparent; font-size: 14px; font-weight: 540; color: var(--text-2); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .scalebtn:hover, .housebtn:hover { background: var(--hover); color: var(--text); }
  .scalebtn { display: inline-flex; align-items: center; gap: 6px; }
  .scalebtn.on { background: var(--accent-bg); border-color: var(--accent); color: var(--accent); font-weight: 620; }
  .zoom { flex: none; display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 14px; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom output { align-self: center; min-width: 52px; text-align: center; font-size: 14px; font-variant-numeric: tabular-nums; }
  .zoom button:hover { background: var(--hover); }
  .helppin { position: relative; }
  .help { width: 32px; min-height: 32px; padding: 0; border-radius: 50%; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .bubble { position: absolute; right: 0; bottom: calc(100% + 10px); z-index: 25; width: 340px; padding: 12px 16px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .96); box-shadow: var(--glass-shadow); font-size: 14px; transform-origin: bottom right; }
  .bubble ul { margin: 6px 0 0; padding-left: 18px; color: var(--text-2); }
  .bubble li + li { margin-top: 4px; }

  /* Menu clic droit (même style que ContextMenu.svelte). */
  .ctx { position: fixed; z-index: 40; width: 220px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .96); box-shadow: var(--glass-shadow); transform-origin: top left; }
  .ctx button { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 36px; margin: 0; padding: 0 10px; border: 0; border-radius: 8px; background: transparent; font-size: 14px; font-weight: 500; text-align: left; color: var(--text); transition: background-color .1s var(--ease); }
  .ctx button:hover:not(:disabled) { background: var(--hover); }
  .ctx button.danger { color: var(--err); }
  .ctx kbd { font: inherit; font-size: var(--label); font-weight: 400; color: var(--muted); }
  /* Zone étroite (texte agrandi, petite fenêtre) : la barre du haut et la barre d'état passent sur plusieurs lignes
     plutôt que de couper un bouton ou l'aide (WCAG 1.4.4, 1.4.10). Après leurs règles, pour l'emporter. */
  @container (max-width: 760px) {
    /* Rangé à droite, même passé à la ligne : le menu « Affichage » s'ouvre vers la gauche et serait coupé. */
    .bar { flex-wrap: wrap; justify-content: flex-end; }
    .status { flex-wrap: wrap; height: auto; min-height: 48px; padding: 6px 12px; row-gap: 4px; }
    .status .hint { order: 3; flex-basis: 100%; white-space: normal; }
    .tools { flex-wrap: wrap; }
  }
  /* Contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : les traits pâles ou transparents du plan à l'écran passent
     pleins et foncés. Murs et symboles ne changent pas (déjà 5,6:1 et plus). */
  :global([data-contrast="more"]) .opening .thin.dash { stroke: var(--faint); opacity: 1; }
  :global([data-contrast="more"]) .sheetframe { opacity: 1; }
  :global([data-contrast="more"]) .volume polygon { stroke: var(--volt); }
  :global([data-contrast="more"]) .slot { opacity: .6; }
</style>
