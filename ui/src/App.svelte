<script lang="ts">
  // L'application : l'écran d'accueil (projets récents), puis les étapes d'un projet. Écran « Installation » :
  // l'unifilaire dessiné par le cœur, les boutons + pour ajouter, un panneau de réglages et la vérification.
  // Même code sur le desktop et sur le web.
  import { onMount, tick, untrack } from 'svelte';
  import { share } from './lib/share';
  import { createBridge, FileError, type CoreBridge, type Project as OpenProject, type Recent } from './lib/bridge';
  import { dictionary, reference, t } from './lib/i18n';
  import { locale } from './lib/locale.svelte';
  import { drawings, symbolSvg } from './lib/symbols.svelte';
  import Home, { type HomeActions } from './lib/Home.svelte';
  import { installationView, lastDownload, libraryOpen, pushRecentKind, recentKinds, setInstallationView, setLastDownload, setLibraryOpen, textSize, type InstallationView } from './lib/prefs';
  import Library from './lib/Library.svelte';
  import Project from './lib/Project.svelte';
  import Unifilaire, { type TrialMarks } from './lib/Unifilaire.svelte';
  import TrialPanel from './lib/TrialPanel.svelte';
  import { strained } from './lib/trialText';
  import AddSlots, { type Mark } from './lib/AddSlots.svelte';
  import DragCard, { type Box } from './lib/DragCard.svelte';
  import WebReminder from './lib/WebReminder.svelte';
  import ContextMenu from './lib/ContextMenu.svelte';
  import DetailPanel from './lib/DetailPanel.svelte';
  import AlbumToast from './lib/AlbumToast.svelte';
  import ProjectHeader from './lib/ProjectHeader.svelte';
  import Minimap from './lib/Minimap.svelte';
  import Splash from './lib/Splash.svelte';
  import LoadingPill from './lib/LoadingPill.svelte';
  import { pop, slidingPill } from './lib/motion';

  // Écrans secondaires chargés à la demande : allège le bundle initial et accélère le démarrage sur les machines faibles.
  type PlanModule = typeof import('./lib/Plan.svelte');
  type DossierModule = typeof import('./lib/Dossier.svelte');
  type BoardViewModule = typeof import('./lib/BoardView.svelte');
  type CircuitTableModule = typeof import('./lib/CircuitTable.svelte');
  type TourModule = typeof import('./lib/Tour.svelte');
  type AiPanelModule = typeof import('./lib/AiPanel.svelte');
  let PlanComp = $state.raw<PlanModule['default'] | null>(null);
  let DossierComp = $state.raw<DossierModule['default'] | null>(null);
  let BoardViewComp = $state.raw<BoardViewModule['default'] | null>(null);
  let CircuitTableComp = $state.raw<CircuitTableModule['default'] | null>(null);
  let TourComp = $state.raw<TourModule['default'] | null>(null);
  let AiPanelComp = $state.raw<AiPanelModule['default'] | null>(null);
  import { STEPS, type ProjectStep } from './lib/steps';
  import { clampCamera, fitCamera, minZoom, openCamera, scenePoint, uiZoom, zoomCameraAt, zoomSpeed, ZOOM_MAX, ZOOM_READ, type Camera } from './lib/camera';
  import type { PlanCamera } from './lib/plan-snap';
  import { formatRoute, parseRoute, resolveFloor, sameRoute, type AppRoute, type HomeSection } from './lib/route';
  import type { AiProposal, Branch, Circuit, Command, Differential, Kind, Part, Placed, Point, Reply, Scene, Target, View, TrikkerNote, Finding } from './lib/types';
  import { floorsOf } from './lib/cross';
  import { onControl, typing } from './lib/keys';
  import CheckPanel from './lib/CheckPanel.svelte';
  import { countFindings, sortFindings, stepOf, targetOf, type FindingCount } from './lib/findings';

  const BREAKERS = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
  const SECTIONS = [15, 25, 40, 60, 100, 160, 250, 350];
  // « Voir tous les symboles » du menu d'ajout ; les commandes (`switches`) y ont leur propre rangée, toujours visible.
  const CATEGORIES = ['sockets', 'lighting', 'kitchen', 'heating', 'energy', 'security', 'intercom', 'other'];

  let step = $state<ProjectStep>('installation');
  // Au lancement, l'accueil : on choisit son projet avant de travailler.
  let screen = $state<'home' | 'project'>('home');
  let recents = $state<Recent[]>([]);
  let bridge = $state<CoreBridge | null>(null);
  // `$state.raw` : la vue est remplacée en entier à chaque réponse du cœur, jamais modifiée sur place. Un `$state`
  // profond l'enveloppait de proxies à chaque réponse (430 Ko de JSON), et chaque lecture du schéma passait par eux :
  // la moitié du temps d'un clic (docs/performance/rapport-2026-11-12.md, § 12).
  let view = $state.raw<View | null>(null);
  // Le schéma de chaque réponse garde les objets du précédent là où rien n'a changé (`share`) : Svelte ne réévalue
  // que les éléments modifiés au lieu des quelque 2 500 du schéma. Seulement la scène et les pages imprimées :
  // comparer aussi le document coûtait plus qu'il ne rapportait (docs/performance/rapport-2026-11-12.md, § 13).
  function keep(next: View): View {
    if (view) {
      next.scene = share(view.scene, next.scene);
      next.pages = share(view.pages, next.pages);
      // Un plan inchangé garde ses objets : la 3D ne reconstruit pas la maison pour la teinte d'une lampe (0,3 s).
      next.plans = share(view.plans, next.plans);
    }
    return next;
  }
  let message = $state('');
  let selected = $state<Target | null>(null);
  /** Plusieurs éléments choisis ensemble sur le schéma (Ctrl ou Cmd + clic) : leurs points, dans l'ordre des clics. Vide
   * pour un choix simple ; sinon `selected` est l'un d'eux (le dernier cliqué), et le lot se glisse (`move_items`,
   * `detach_items`) ou se supprime (`remove_items`) en une étape. Rien n'est gardé dans le projet. */
  let picked = $state<number[]>([]);
  /** L'élément choisi par le menu d'ajout : le schéma l'éclaire, mais sa fiche ne s'ouvre pas à côté du menu, ni quand
   * il se ferme (24 décembre 2026). Comparé par référence : tout autre choix, même du même élément, est un nouvel objet
   * et ouvre la fiche. */
  let quiet = $state.raw<Target | null>(null);
  // `at` : le menu insère à cette position, entre deux dérivations d'un circuit (cible `circuit`) ou entre deux
  // éléments d'une dérivation (cible `branch`).
  let popover = $state<{ target: Target; x: number; y: number; at?: number } | null>(null);
  /** La tuile du menu d'ajout survolée ou atteinte au clavier : une commande y montre ce qu'elle commanderait. */
  let popHover = $state<string | null>(null);
  // Glisser un symbole depuis la bibliothèque : `over` est l'endroit du schéma où il se brancherait.
  // `at` : pour un élément lâché sur un circuit ou une dérivation, sa place (repère du cœur le plus proche).
  // `ok` : le lâcher ajouterait le symbole (la carte du glisser le dit).
  let drag = $state<{ key: string; x0: number; y0: number; x: number; y: number; active: boolean; over: Target | null; at?: number; ok: boolean } | null>(null);
  // Déplacer un élément, une dérivation, un circuit ou un différentiel du schéma en le glissant : `drop` est l'endroit
  // où il tomberait, un repère donné par le cœur (`Scene.item_inserts`, `inserts`, `circuit_inserts`,
  // `differential_inserts`). `item` : sur une dérivation ; `detach` : un élément qui part seul sur une nouvelle
  // dérivation ; `branch` : une dérivation entière. `stay` : c'est sa place actuelle, rien ne bougera.
  type Drop = ({ t: 'item'; branch: number } | { t: 'detach'; circuit: number } | { t: 'branch'; circuit: number } | { t: 'circuit'; holder: number } | { t: 'differential'; parent: number | null }) & { at: number; stay: boolean };
  // `many` : les éléments choisis ensemble qui partent avec `what` (`picked`), sinon `null`.
  let move = $state<{ what: Target; x0: number; y0: number; x: number; y: number; active: boolean; copy: boolean; drop: Drop | null; many: number[] | null } | null>(null);
  // Presse-papiers du schéma (Ctrl + C / X / V) : conservé en mémoire entre projets dans la même fenêtre.
  type Clip =
    | { mode: 'copy' | 'cut'; t: 'circuit'; sourceId: number; docToken: number; data: Circuit; label: string }
    | { mode: 'copy' | 'cut'; t: 'branch'; sourceId: number; docToken: number; data: Branch; label: string }
    | { mode: 'copy' | 'cut'; t: 'point'; sourceId: number; docToken: number; data: Point; label: string };
  let clip = $state.raw<Clip | null>(null);
  /** Mode « Coller ici » : actif quand Ctrl + V est appelé sans cible sélectionnée compatible. */
  let pastePick = $state(false);
  /** Identifiant de session de document : permet de distinguer un couper-coller dans le même projet ou entre deux projets. */
  let docToken = 0;
  // Après une suppression, un déplacement ou une copie : ce qui s'est passé, et « Annuler » (docs/04-ux.md, pas de
  // boîte de confirmation). Le message s'efface à la commande suivante.
  let notice = $state<{ text: string; n: number } | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const NOTICE_MS = 8000;
  // Vue du schéma : position et zoom, comme dans les outils de dessin.
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let viewport = $state<HTMLElement | null>(null);
  let sheetEl = $state<HTMLDivElement | null>(null);
  /** La carte qui suit le pointeur pendant un glisser, puis rejoint l'élément déposé ou retourne d'où elle vient. */
  let card = $state<ReturnType<typeof DragCard>>();
  /** La ligne de la bibliothèque d'où part le glisser : la carte y retourne si on renonce. */
  let dragSource: HTMLElement | null = null;
  /** Le symbole de la bibliothèque dont la carte est encore en route après le lâcher : sa ligne reste pâle. */
  let flyKey = $state<string | null>(null);
  let pan: { x: number; y: number; cx: number; cy: number; moved: boolean; pointerId?: number } | null = null;
  /** Geste continu sur la caméra (pan ou molette/zoom) : la transformation vit sur `.sheet` jusqu'à la fin du geste. */
  let camGesturing = $state(false);
  let liveCam: Camera | null = null;
  /** La caméra du geste en cours, lue par la seule mini-carte : son rectangle suit le geste sans redessiner le schéma. */
  let miniCam = $state.raw<Camera | null>(null);
  let wheelRaf = 0;
  let wheelCommitTimer: ReturnType<typeof setTimeout> | undefined;
  let pendingWheel: { dx: number; dy: number; zoomLog: number; cx: number; cy: number } | null = null;
  let ptrMoveRaf = 0;
  let pendingPtr: { x: number; y: number } | null = null;
  let movePos = { x: 0, y: 0 };
  let dragPos = { x: 0, y: 0 };
  let spaceHeld = false;
  let swallowClick = false;
  // Cadrage : « Tout voir » se refait tout seul (schéma agrandi, fenêtre redimensionnée) tant que
  // l'utilisateur n'a pas déplacé la vue lui-même.
  const FIT_MAX = 1.6;
  const FIT_PAD = 40;
  /** Largeur du volet de réglages, posé sur le schéma quand quelque chose est choisi. */
  const PANEL_W = 360;
  /** La vue suit seule le schéma : 'read' sans descendre sous une taille lisible, 'all' après « Tout voir », false dès que
   * l'utilisateur la déplace. */
  let autoFit: 'read' | 'all' | false = 'read';
  let camGoal: { x: number; y: number; k: number } | null = null;
  let camAnim = 0;
  /** En pixels de la fenêtre, comme le pointeur ; la vue (`cam`) est en pixels de mise en page (`uiZoom`). */
  let vpRect = $state<DOMRect | null>(null);
  // Branche survolée : son bouton d'ajout s'ouvre. Un court délai évite qu'il se referme quand on va vers lui.
  let hover = $state<Target | null>(null);
  /** La souris sur le schéma, depuis son coin haut gauche : les boutons d'ajout grandissent quand elle s'en approche. */
  let pointer = $state<{ x: number; y: number } | null>(null);
  let hoverTimer: ReturnType<typeof setTimeout> | undefined;
  // Élément qui vient d'être ajouté : un bref éclair sur le schéma (`short` : après un glisser, quand la carte l'a rejoint).
  let flash = $state<{ target: Target; n: number; short?: boolean } | null>(null);
  let libOpen = $state(libraryOpen());
  // Largeur de l'étape Installation, en pixels de mise en page (le texte agrandi la réduit d'autant). Sous `LIB_ROOM`,
  // la bibliothèque dépliée laisserait trop peu de schéma : elle se replie d'elle-même, sans changer la préférence, et
  // se rouvre à la demande pour cette fois (`libPeek`). Texte à 200 % sur un portable de 1366 px : 683 px.
  const LIB_ROOM = 820;
  let mainW = $state(0);
  let libPeek = $state(false);
  const libShown = $derived(libPeek || (libOpen && (mainW === 0 || mainW >= LIB_ROOM)));
  function foldLibrary() {
    libPeek = false;
    if (mainW === 0 || mainW >= LIB_ROOM) { libOpen = false; setLibraryOpen(false); }
  }
  function unfoldLibrary() {
    if (mainW === 0 || mainW >= LIB_ROOM) { libOpen = true; setLibraryOpen(true); } else libPeek = true;
  }
  // Étape Installation : le schéma, ou la liste des circuits (CircuitTable.svelte). Dans la liste, le volet de
  // réglages ne s'ouvre que sur demande (« Plus de réglages »), pour ne pas couvrir les cases qu'on modifie.
  let instView = $state<InstallationView>(installationView());
  let listMore = $state(false);
  /** Panneau « Vérification » (CheckPanel.svelte), à la place de la fiche, et le constat qu'il déplie. */
  let findingsOpen = $state(false);
  let checkKey = $state<string | null>(null);
  /** Onglet « Assistant IA » du panneau de vérification, ouvert aussi par la barre d'état (docs/adr/0038-echange-avec-une-ia.md). */
  let aiOpen = $state(false);
  /** La question posée depuis un constat (« Demander à mon IA »). */
  let aiRequest = $state.raw<{ text: string } | null>(null);
  let helpOpen = $state(false);
  /** Le texte pour l'IA, écrit par le cœur sans les données du cartouche (docs/adr/0038-echange-avec-une-ia.md). */
  async function forAi(goal: string, question: string): Promise<string> {
    const reply = await bridge!.send({ op: 'for_ai', goal, question });
    if (!reply.ok || reply.file === undefined) throw new Error('for_ai');
    return reply.file;
  }
  /** Ce que ferait chaque changement de la réponse de l'IA ; ne change rien. Rend la clé d'erreur si rien n'est lisible. */
  async function readAi(text: string): Promise<AiProposal[] | string> {
    const reply = await bridge!.send({ op: 'read_ai', text });
    return reply.ok ? reply.ai ?? [] : `error.${reply.error?.code ?? 'generic'}`;
  }
  /** Applique les changements cochés en une seule étape annulable, puis enregistre comme toute modification. */
  async function applyAi(text: string, accepted: number[]): Promise<AiProposal[] | string> {
    const reply = await exchange({ op: 'apply_ai', text, accepted });
    return reply.ok ? reply.ai ?? [] : `error.${reply.error?.code ?? 'generic'}`;
  }

  /** Ouvre la vérification, sur le premier constat d'un circuit ou là où on l'avait laissée, et montre ce qu'il vise. */
  function openChecks(circuit?: number) {
    const all = sortFindings(view?.findings ?? []);
    const at = (circuit === undefined ? all.find((x) => x.key === checkKey) : all.find((x) => x.finding.circuit === circuit)) ?? all[0];
    checkKey = at?.key ?? null;
    findingsOpen = true;
    helpOpen = false; aiOpen = false; listMore = false; popover = null;
    quiet = selected;
    if (at) showFinding(at.finding);
  }
  /** Ferme la vérification ; le clavier revient au bouton qui l'ouvre. */
  function closeChecks() {
    findingsOpen = false;
    document.querySelector<HTMLElement>('[data-checks]')?.focus({ preventScroll: true });
  }
  /** Ouvre l'assistant IA à la place de la vérification ou de la fiche, avec une question sur un constat ou sans. */
  function openAi(question?: string) {
    if (question) aiRequest = { text: question };
    aiOpen = true;
    findingsOpen = false; helpOpen = false; listMore = false; popover = null;
    quiet = selected;
  }
  /** Un autre projet : la question et la réponse du précédent n'ont plus de sens. */
  function forgetAi() { aiOpen = false; aiRequest = null; AiPanelComp = null; }
  function closeAi() {
    aiOpen = false;
    document.querySelector<HTMLElement>('[data-ai-toggle]')?.focus({ preventScroll: true });
  }
  /** Choisit ce que vise un constat sans ouvrir sa fiche : la vue l'amène à l'écran. */
  function showFinding(f: Finding) {
    const target = targetOf(f);
    if (!target) return;
    picked = [];
    selected = target;
    quiet = selected;
  }
  /** Mène là où un constat se corrige : son étape, ou la fiche de ce qu'il vise. */
  function goToFinding(f: Finding) {
    findingsOpen = false;
    const to = stepOf(f), target = targetOf(f);
    if (to !== 'installation') { openStep(to); return; }
    if (!target) return;
    listMore = instView === 'list';
    picked = [];
    selected = target;
    quiet = null;
  }
  /** Où se trouve ce qu'un constat vise : le nom du circuit, sinon le différentiel, la terre, le compteur ou l'étape. */
  function placeOf(f: Finding): string {
    const target = targetOf(f);
    if (target?.t === 'circuit') return doc?.circuits.find((c) => c.id === target.id)?.name || t('circuit.title', { letter: letterOf(target.id) });
    if (target?.t === 'differential') { const d = doc?.differentials.find((x) => x.id === target.id); return d ? diffLabel(d) : ''; }
    return target ? t('target.' + target.t) : t('findings.step', { step: t('step.' + stepOf(f)) });
  }
  async function applyQuickFix(command: Command, action: string) {
    if (await run(command)) say(t('notice.fixed', { action }));
  }
  // Menu d'ajout : recherche, symboles récents, confirmation de ce qui vient d'être ajouté.
  let popQuery = $state('');
  let popAll = $state(false);
  let popAdded = $state('');
  let popH = $state(0);
  let recent = $state(recentKinds());
  const COMMON = ['socket', 'light', 'wall_light', 'data_socket', 'heater', 'washing_machine'];
  // Fichier du projet (desktop) : enregistré peu après chaque changement, sans jamais poser de question (docs/04-ux.md).
  let fileName = $state<string | null>(null);
  let saveFailed = $state(false);
  let saving = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  const SAVE_DELAY_MS = 400;

  // La date vient de l'enveloppe : le cœur n'a pas d'horloge.
  const today = () => new Date().toISOString().slice(0, 10);
  const defaultName = () => t('file.defaultName', { date: today() });

  // PDF du dossier : produit par le cœur, enregistré par l'enveloppe.
  let pdfBusy = $state(false);
  let pdfNotice = $state('');
  /** Ce que le dernier fichier Trikker dit autrement que le projet ; `null` tant qu'aucun n'a été produit. */
  let trikkerReport = $state<TrikkerNote[] | null>(null);
  /** Ce qu'un fichier Trikker ouvert disait autrement que le projet obtenu (docs/adr/0030-import-trikker.md) ; `null`
   * une fois refermé, ou quand le projet ne vient pas de Trikker. */
  let importReport = $state<TrikkerNote[] | null>(null);
  // Fermeture anormale signalée par l'enveloppe au lancement (desktop).
  let unclean = $state<{ path: string; name: string } | null>(null);
  // Desktop : projet dont les dernières modifications attendent dans la copie de secours (docs/adr/0021-copie-de-secours.md).
  let recovery = $state<string | null>(null);
  // Web : le navigateur refuse de garder le projet (stockage plein ou désactivé) ; dit tant que cela dure.
  let notKept = $state(false);
  let touring = $state(false);
  $effect(() => {
    if (screen === 'project' && step === 'plan' && !PlanComp) {
      import('./lib/Plan.svelte').then((m) => (PlanComp = m.default));
    }
    if (screen === 'project' && step === 'dossier' && !DossierComp) {
      import('./lib/Dossier.svelte').then((m) => (DossierComp = m.default));
    }
    if (screen === 'project' && step === 'installation' && instView === 'board' && !BoardViewComp) {
      import('./lib/BoardView.svelte').then((m) => (BoardViewComp = m.default));
    }
    if (screen === 'project' && step === 'installation' && instView === 'list' && !CircuitTableComp) {
      import('./lib/CircuitTable.svelte').then((m) => (CircuitTableComp = m.default));
    }
    if (touring && !TourComp) {
      import('./lib/Tour.svelte').then((m) => (TourComp = m.default));
    }
    if (aiOpen && !AiPanelComp) {
      import('./lib/AiPanel.svelte').then((m) => (AiPanelComp = m.default));
    }
  });
  // Un fichier glissé au-dessus de la fenêtre (web : on l'ouvre nous-mêmes ; desktop : l'enveloppe s'en charge).
  let dropping = $state(false);
  // Web : rappel de télécharger quand le travail n'est gardé que par le navigateur depuis un moment.
  const REMIND_AFTER_MS = 15 * 60 * 1000;
  let remind = $state(false);
  // Web : le projet de démonstration est ouvert ; rien ne s'enregistre ni ne se télécharge
  // (docs/adr/0036-projet-de-demonstration.md).
  let demo = $state(false);
  // « Plus tard » : le rappel se tait pour le même délai, sans faire croire que le fichier a été téléchargé.
  let remindQuietUntil = 0;

  // La langue change (Réglages) : l'écran suit seul, puisque `t()` la lit ; le cœur reçoit les textes de la nouvelle
  // langue pour le dossier imprimé, et la page déclare sa langue (lecteurs d'écran, césure).
  let textsLang = '';
  $effect(() => {
    const code = locale.code;
    document.documentElement.lang = code;
    if (!ready || !bridge || code === textsLang) return;
    textsLang = code;
    untrack(() => bridge!.send({ op: 'texts', texts: dictionary() })).then((reply) => { if (reply.view) view = keep(reply.view); }).catch(() => {});
  });

  // Démarrage : on attend la reprise locale (`init`, `startup`, projets récents) avant de révéler l'accueil,
  // pour ne jamais montrer une page vide qui saute ensuite. La chorégraphie du logo démarre au premier rendu
  // peint, en parallèle du chargement, afin qu'un blocage WASM ne la coupe jamais en plein milieu.
  const MIN_SPLASH_MS = 850;
  const SPLASH_EXIT_MS = 240;
  let bootStage = $state<'starting' | 'local'>('starting');
  let booted = $state(false);
  let splashVisible = $state(true);
  let splashLeaving = $state(false);
  // Retour visuel pendant la lecture locale d'un projet (docs/04-ux.md : rien au-dessus de 100 ms sans retour).
  let busyLabel = $state<string | null>(null);

  /** Lit la route actuelle, tout en acceptant temporairement les anciens liens `#/...`. */
  function routeAddress() {
    return window.location.hash.startsWith('#/')
      ? window.location.hash
      : `${window.location.pathname}${window.location.search}`;
  }

  function isCanonicalAddress(address: string) {
    return window.location.hash === '' && `${window.location.pathname}${window.location.search}` === address;
  }

  onMount(async () => {
    const initialRoute = parseRoute(routeAddress());
    const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    const minDisplay = reduced
      ? Promise.resolve()
      : new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r, MIN_SPLASH_MS))));
    try {
      bridge = await createBridge();
      bootStage = 'local';
      // D'abord reprendre le projet gardé (web), puis seulement le reste.
      await bridge.init(today());
      // Le cœur écrit le dossier imprimé avec nos traductions : il ne contient aucun texte lui-même.
      const initial = await bridge.send({ op: 'texts', texts: dictionary() });
      if (initial.view) view = keep(initial.view);
      textsLang = locale.code;
      ready = true;
      if (textSize() !== 100) bridge.setZoom(textSize() / 100).catch(() => {});
      if (bridge.target === 'web' && !lastDownload()) setLastDownload(Date.now());
      await bridge.onExternalOpen?.((e) => {
        if (e.opened) { show(e.opened); if (e.opened.reply.ok) afterOpen(enter('installation')); }
        else if (e.error) message = t('error.' + e.error);
      });
      bridge.onKept?.((kept) => (notKept = !kept));
      const start = await bridge.startup();
      recovery = start.recovery;
      // Le bandeau de la copie de secours dit déjà l'arrêt : un seul message.
      if (start.unclean && start.unclean_name && !recovery) unclean = { path: start.unclean, name: start.unclean_name };
      if (start.opened) {
        show(start.opened);
        if (start.opened.reply.ok) {
          afterOpen(() => {
            if (initialRoute.screen === 'project') applyProjectRoute(initialRoute);
            else enter('installation')();
          });
        }
      } else if (initialRoute.screen === 'project' && bridge.target === 'web' && view) {
        applyProjectRoute(initialRoute);
      } else {
        homeSection = initialRoute.screen === 'home' ? initialRoute.section : 'projects';
      }
      routeReady = true;
      const canonical = formatRoute(currentRoute);
      if (!isCanonicalAddress(canonical)) history.replaceState(null, '', canonical);
      await loadRecents();
    } finally {
      await minDisplay;
      booted = true;
      if (reduced) {
        splashVisible = false;
      } else {
        splashLeaving = true;
        setTimeout(() => (splashVisible = false), SPLASH_EXIT_MS);
      }
    }
  });

  /** Retour à l'accueil : le projet en cours est d'abord écrit dans son fichier, puis refermé. */
  /** Section active de l'accueil, synchronisée avec l'adresse `/accueil/...`. */
  let homeSection = $state<HomeSection>('projects');
  /** Mémoire de vue d'un projet ouvert (caméras par niveau du plan et positions de défilement) : vidée à sa fermeture. */
  const planCameras = new Map<number, PlanCamera>();
  const scrollMemory = new Map<string, number>();
  /** La vue du tableau, telle qu'on l'a laissée, et son zoom affiché en bas. */
  const boardMemory: { cam: Camera | null } = { cam: null };
  let boardZoom = $state(1);
  /** Le capot retiré et le tableau dont la barre parle : réglages de la vue, gardés tant que le projet est ouvert. */
  let boardOpen = $state(false);
  let boardPicked = $state<number | null>(null);
  const boardFace = $derived(view?.boards.find((f) => f.board === boardPicked) ?? view?.boards[0]);
  /** Les largeurs de rangée que le cœur accepte (`ROW_WIDTHS`, `model.rs`). */
  const ROW_WIDTHS = [13, 18, 24];
  let boardRef = $state<{ fit: () => void; show: (board: number) => void; zoomBy: (direction: 1 | -1 | null) => void } | null>(null);
  let lastPlanFloor: number | null = null;
  function resetViewMemory() {
    commitLiveCam();
    cam = null;
    autoFit = 'read';
    planCameras.clear();
    boardMemory.cam = null;
    boardOpen = false;
    boardPicked = null;
    scrollMemory.clear();
    lastPlanFloor = null;
  }
  function keepScroll(node: HTMLElement, key: string) {
    const saved = scrollMemory.get(key) ?? 0;
    if (saved > 0) requestAnimationFrame(() => { node.scrollTop = saved; });
    const save = () => scrollMemory.set(key, node.scrollTop);
    node.addEventListener('scroll', save, { passive: true });
    return { destroy: () => { save(); node.removeEventListener('scroll', save); } };
  }
  async function goHome(start: HomeSection = 'projects') {
    homeSection = start;
    busyLabel = t('loading.local');
    try {
      await flush();
      const back = await bridge?.home().catch(() => null);
      // En quittant la démonstration, le moteur reprend le projet du navigateur.
      if (back) { show(back); afterOpen(); }
      else resetViewMemory();
      demo = false;
      touring = false;
      popover = null;
      drag = null;
      move = null;
      findingsOpen = false; forgetAi();
      message = '';
      pdfNotice = '';
      trikkerReport = null;
      importReport = null;
      screen = 'home';
      await loadRecents();
    } finally {
      busyLabel = null;
    }
  }

  async function loadRecents() {
    if (!bridge) return;
    try {
      recents = await bridge.recent();
    } catch {
      recents = []; // liste illisible : l'accueil reste utilisable
    }
  }

  /** Le niveau affiché par l'étape Plan (`Plan.svelte`) : un état de l'écran, annoncé avec lui. */
  let planFloor = $state<number | null>(null);
  // Routes locales : l'adresse reflète l'écran courant pour Retour, Avancer et le rechargement,
  // sans jamais écrire d'identifiant ni de chemin de projet (ADR 0021).
  let routeReady = $state(false);
  let applyingRoute = 0;
  const currentRoute = $derived<AppRoute>(
    screen === 'home'
      ? { screen: 'home', section: homeSection }
      : step === 'installation'
        ? { screen: 'project', step: 'installation', view: instView }
        : step === 'plan'
          ? { screen: 'project', step: 'plan', floor: planFloor }
          : { screen: 'project', step },
  );
  function applyProjectRoute(route: Extract<AppRoute, { screen: 'project' }>) {
    screen = 'project';
    step = route.step;
    if (route.step === 'installation') {
      instView = route.view;
      setInstallationView(route.view);
    } else if (route.step === 'plan') {
      const resolved = resolveFloor(route.floor, view?.document.floors ?? []);
      planFloor = resolved;
      if (resolved !== null) lastPlanFloor = resolved;
    }
  }
  $effect(() => {
    const r = currentRoute;
    if (!routeReady || applyingRoute > 0) return;
    const next = formatRoute(r);
    if (isCanonicalAddress(next)) return;
    // Migration des anciens liens en `#/...` : remplace l'adresse sans ajouter une étape à Retour.
    if (window.location.hash.startsWith('#/')) {
      history.replaceState(null, '', next);
    } else {
      history.pushState(null, '', next);
    }
  });
  $effect(() => {
    const onRouteEvent = async () => {
      if (!routeReady || applyingRoute > 0) return;
      const target = parseRoute(routeAddress());
      const canonical = formatRoute(target);
      if (sameRoute(target, currentRoute)) {
        if (!isCanonicalAddress(canonical)) history.replaceState(null, '', canonical);
        return;
      }
      applyingRoute++;
      try {
        if (target.screen === 'home') {
          if (screen === 'project') await goHome(target.section);
          else homeSection = target.section;
        } else if (screen === 'project' || (bridge?.target === 'web' && !!view)) {
          applyProjectRoute(target);
        } else {
          // Desktop sans projet ouvert : une adresse de projet ramène proprement à l'accueil, sans erreur.
          screen = 'home';
          homeSection = 'projects';
        }
        await tick();
        const finalAddress = formatRoute(currentRoute);
        if (!isCanonicalAddress(finalAddress)) history.replaceState(null, '', finalAddress);
      } finally {
        applyingRoute--;
      }
    };
    window.addEventListener('popstate', onRouteEvent);
    window.addEventListener('hashchange', onRouteEvent);
    return () => {
      window.removeEventListener('popstate', onRouteEvent);
      window.removeEventListener('hashchange', onRouteEvent);
    };
  });

  const errorText = (reply: Reply) => (reply.ok ? '' : t('error.' + (reply.error?.code ?? 'generic')));
  const fileError = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));

  // Le cœur ne prépare que ce que l'écran affiché dessine (docs/adr/0015-vue-par-ecran.md) : on lui annonce
  // l'écran à chaque changement, d'un seul endroit, quel que soit le chemin qui a changé `step` ou `screen`.
  // Seulement après `init` (web : le projet gardé d'abord). Pas par `send` : ce n'est pas une modification.
  let ready = $state(false);
  // Numéro de la dernière requête : une réponse à `show` arrivée après une modification plus récente est ignorée.
  let sent = 0;
  // La vue « Tableau » de l'étape Installation est un écran à part pour le cœur : lui seul reçoit les tableaux.
  const shown = $derived(screen === 'home' ? 'home' : step === 'installation' && instView === 'board' ? 'board' : step);
  $effect(() => {
    const s = shown;
    const floor = s === 'plan' ? planFloor : null;
    if (s === 'plan' && planFloor !== null) lastPlanFloor = planFloor;
    if (!ready || !bridge) return;
    const mine = ++sent;
    untrack(() => bridge!.send({ op: 'show', screen: s, ...(floor === null ? {} : { floor }) })).then((reply) => {
      if (mine === sent && reply.view) view = keep(reply.view);
    }).catch(() => {});
  });

  // Sélection croisée : `selected` vaut pour les deux étapes. Vers le plan, on ouvre le niveau où l'élément choisi
  // est posé (le premier du bas vers le haut), sinon le dernier niveau visité ou le premier niveau.
  /** Ce que l'étape Plan doit prendre dans « À placer » en s'ouvrant (bouton « Placer sur le plan »). */
  let planPlace = $state<Placed | null>(null);
  function openStep(name: (typeof STEPS)[number]) {
    if (name === 'plan' && step !== 'plan') {
      const floors = view?.document.floors ?? [];
      const ofSelected = view ? floorsOf(floors, selected)[0]?.id ?? null : null;
      planFloor = ofSelected ?? resolveFloor(lastPlanFloor, floors);
    }
    step = name;
  }
  /** « Voir sur le plan » ou « Placer sur le plan » depuis la fiche d'un point ou d'un tableau. */
  function showOnPlan(target: Target) {
    selected = target;
    if (view && !floorsOf(view.document.floors, target).length) planPlace = target.t === 'board' ? { t: 'board', board: target.id } : target.t === 'branch' ? { t: 'button', branch: target.id } : { t: 'point', point: target.id };
    openStep('plan');
  }
  /** « Voir dans le schéma » depuis le plan : l'étape Installation s'ouvre sur le schéma, l'élément ramené à la vue. */
  function showInSchema(target: Target) {
    selected = target;
    popover = null;
    instView = 'schema';
    listMore = false;
    step = 'installation';
  }

  async function send(request: Parameters<CoreBridge['send']>[0]) {
    if (!bridge) return false;
    return (await exchange(request)).ok;
  }
  /** Comme `send`, en rendant toute la réponse. */
  async function exchange(request: Parameters<CoreBridge['send']>[0]): Promise<Reply> {
    notice = null;
    sent++;
    const reply = await bridge!.send(request);
    if (reply.view) view = keep(reply.view);
    message = errorText(reply);
    if (bridge!.target === 'desktop' && reply.view?.dirty) {
      clearTimeout(saveTimer);
      saveTimer = setTimeout(flush, SAVE_DELAY_MS);
    }
    // Pas de minuterie (processeur au repos) : le rappel se décide à chaque modification.
    if (bridge!.target === 'web' && reply.view) remind = !demo && reply.view.dirty && reply.view.document.circuits.length > 0 && Date.now() - lastDownload() > REMIND_AFTER_MS && Date.now() > remindQuietUntil;
    return reply;
  }
  const run = (command: Command) => send({ op: 'apply', command });

  function show(project: OpenProject) {
    if (project.reply.view) view = keep(project.reply.view);
    fileName = project.name;
    message = errorText(project.reply);
  }

  /** Écrit tout de suite ce qui attend d'être enregistré (desktop). `always` : même si le cœur ne voit rien de neuf
   * (le travail repris de la copie de secours n'est pas encore dans le fichier). */
  async function flush(always = false) {
    clearTimeout(saveTimer);
    if (!bridge || bridge.target !== 'desktop' || !(view?.dirty || always)) return;
    saving = true;
    try {
      const project = await bridge.save();
      if (project.reply.view) view = keep(project.reply.view);
      fileName = project.name;
      saveFailed = false;
    } catch (e) {
      saveFailed = true;
      message = fileError(e);
    } finally {
      saving = false;
    }
  }

  /** Nouveau, ouvrir, enregistrer une copie : le projet en cours est d'abord écrit dans son fichier. */
  async function fileAction(action: (b: CoreBridge) => Promise<OpenProject | null>, then?: () => void, busy?: string) {
    if (!bridge) return;
    if (busy) busyLabel = busy;
    try {
      await flush();
      const project = await action(bridge);
      if (!project) return;
      show(project);
      if (project.reply.ok) afterOpen(then);
    } catch (e) {
      message = fileError(e);
    } finally {
      if (busy) busyLabel = null;
    }
  }
  function afterOpen(then?: () => void) {
    docToken += 1;
    pastePick = false;
    saveFailed = false;
    selected = null;
    planPlace = null;
    popover = null;
    resetViewMemory();
    findingsOpen = false; forgetAi();
    unclean = null;
    then?.();
  }
  const enter = (first: (typeof STEPS)[number]) => () => { screen = 'project'; step = first; };
  const newProject = (template: string | null = null) => {
    const stem = template === 'example' ? t('templates.example') : template ? `${t('template.' + template)} ${today()}` : defaultName();
    return fileAction((b) => b.newProject(today(), stem, template), enter(template ? 'installation' : 'project'), t('loading.project'));
  };
  /** Un projet à partir d'un modèle personnel : son nom et la date pour le fichier, comme un modèle d'Unifil. */
  const newFromPersonal = (id: string, name: string) =>
    fileAction((b) => b.newProject(today(), `${name} ${today()}`, null, id), enter('installation'), t('loading.project'));
  /** Garde l'installation du projet ouvert comme modèle personnel ; le projet lui-même ne change pas. */
  async function saveTemplate(name: string): Promise<{ ok: boolean; text: string }> {
    if (!bridge) return { ok: false, text: t('error.generic') };
    try {
      const reply = await bridge.saveTemplate(name);
      return { ok: reply.ok, text: errorText(reply) };
    } catch (e) {
      return { ok: false, text: fileError(e) };
    }
  }
  const openProject = () => fileAction((b) => b.open(), enter('installation'));
  /** Un nouveau projet à partir d'un fichier Trikker, puis la liste de ce qu'il faut vérifier. */
  const openTrikker = () => fileAction(async (b) => {
    const project = await b.openTrikker(today());
    if (project?.reply.ok) importReport = project.reply.report ?? [];
    return project;
  }, enter('installation'));
  /** Web : le projet de démonstration, modifiable, jamais gardé ; le projet du navigateur ne change pas. */
  const openDemo = () => fileAction(async (b) => {
    const project = await b.openDemo!();
    if (project.reply.ok) { demo = true; remind = false; }
    return project;
  }, enter('installation'), t('loading.project'));
  const openRecent = (path: string) => fileAction((b) => b.openRecent!(path), enter('installation'), t('loading.project'));
  /** Rend vrai si la copie a bien été écrite (ou téléchargée). */
  const saveCopy = async () => {
    let done = false;
    await fileAction((b) => b.saveAs(fileName ?? (view?.address || defaultName())), () => { done = true; if (bridge?.target === 'web') { setLastDownload(Date.now()); remind = false; } });
    return done;
  };
  // Bouton « Enregistrer » de la barre du projet, et Ctrl/Cmd + S (docs/adr/0022-barre-du-projet.md) : il rassure,
  // sans jamais devenir nécessaire. Desktop : écrit le fichier tout de suite. Web : télécharge le fichier.
  // L'enregistrement automatique continue, aucune question n'est posée. Une coche confirme un court instant.
  let savedFlash = $state(false);
  let savedTimer: ReturnType<typeof setTimeout> | undefined;
  const SAVED_FLASH_MS = 2000;
  async function saveNow() {
    if (!bridge) return;
    if (bridge.target === 'desktop') {
      await flush(true);
      if (saveFailed) return;
    } else if (!(await saveCopy())) return;
    savedFlash = true;
    clearTimeout(savedTimer);
    savedTimer = setTimeout(() => (savedFlash = false), SAVED_FLASH_MS);
  }

  const homeActions: HomeActions = {
    create: (template) => newProject(template),
    createPersonal: newFromPersonal,
    open: openProject,
    importFile: openTrikker,
    openDemo,
    openRecent,
    duplicate: (r, mode) => {
      const v = Number(r.version) || 1;
      const stem = mode === 'version' ? t('home.versionStem', { name: r.name, v: v + 1 }) : t('home.clientStem', { name: r.name });
      fileAction((b) => b.duplicateRecent!(r.path, mode, today(), stem), enter(mode === 'version' ? 'project' : 'project'), t('loading.project'));
    },
    // Le PDF d'un projet récent, sans quitter l'accueil : on l'ouvre, on enregistre le PDF, on le referme.
    pdf: async (r) => {
      await fileAction((b) => b.openRecent!(r.path));
      if (!message) await exportPdf();
      await bridge?.home().catch(() => {});
      await loadRecents();
    },
    // Desktop : la visite se fait sur un projet d'exemple. Web : sur la démonstration, qui n'est jamais gardée : aucun
    // projet de la liste ne change.
    tour: async () => {
      if (bridge?.target === 'web') await openDemo();
      else await newProject('example');
      if (screen === 'project') { step = 'installation'; instView = 'schema'; libOpen = true; libPeek = true; touring = true; }
    },
    refresh: loadRecents,
    dismissUnclean: () => (unclean = null),
    // Le fichier du projet, puis le travail repris en une étape (« Annuler » ramène la version du fichier), écrit
    // aussitôt dans le fichier. S'il ne peut pas l'être, la copie de secours reste et la barre le dit.
    resumeRecovery: async () => {
      await fileAction((b) => b.resumeRecovery!(), enter('installation'), t('loading.project'));
      recovery = null;
      if (screen === 'project') await flush(true);
    },
    discardRecovery: async () => {
      recovery = null;
      await bridge?.discardRecovery?.().catch(() => {});
    },
  };

  // Glisser un fichier .unifil sur la fenêtre. Desktop : l'enveloppe reçoit le chemin et ouvre le projet.
  function dragOver(e: DragEvent) {
    if (!e.dataTransfer?.types.includes('Files')) return;
    e.preventDefault();
    dropping = true;
  }
  async function drop(e: DragEvent) {
    dropping = false;
    if (!e.dataTransfer?.files.length) return;
    e.preventDefault();
    const file = [...e.dataTransfer.files].find((f) => f.name.toLowerCase().endsWith('.unifil'));
    if (file && bridge?.openFile) await fileAction((b) => b.openFile!(file), enter('installation'), t('loading.project'));
  }
  const fileStatus = $derived(
    demo ? t('demo.status') : bridge?.target === 'web' ? (notKept ? t('file.notKept') : t('file.browser')) : saveFailed ? t('file.failed') : saving || view?.dirty ? t('file.saving') : t('file.saved'),
  );

  // Les dessins des symboles viennent du cœur avec la vue. La table ne change que quand une prise prend des
  // options qu'aucune autre n'avait (le cœur n'envoie que les variantes utilisées).
  let drawingNames = '';
  $effect(() => {
    if (!view) return;
    const names = Object.keys(view.symbols).join();
    if (names !== drawingNames) { drawingNames = names; drawings.map = view.symbols; }
  });

  // Les images 3D de la fin du dossier (docs/adr/0054-images-3d-dans-le-dossier.md) : dessinées ici quand le cœur les attend
  // (`View.album_due`), à l'étape Dossier ou pour un PDF, et rendues au cœur, qui les écarte dès que l'installation change.
  // Une fois commencées, elles continuent sur les autres étapes, un toast le dit ; une modification les arrête, et elles
  // reprennent à la prochaine visite du Dossier.
  let album = $state<{ done: number; total: number } | 'failed' | null>(null);
  let albumRun: Promise<void> | null = null;
  const albumWanted = () => pdfBusy || shown === 'dossier';
  /** Ce que le toast annonce une fois le travail fini, quelques secondes. */
  let albumNews = $state<'done' | 'failed' | null>(null);
  let albumTimer = 0;
  function tellAlbum(news: 'done' | 'failed' | null) {
    clearTimeout(albumTimer);
    albumNews = news;
    if (news) albumTimer = window.setTimeout(() => (albumNews = null), news === 'done' ? 4000 : 8000);
  }
  /** L'installation est encore celle de `from` : ce que montrent les images n'a pas bougé. Relu seulement quand la vue change. */
  function unchanged(from: View['document']) {
    const key = (d: View['document']) => JSON.stringify([d.floors, d.circuits, d.boards]), was = key(from);
    let last = from, same = true;
    return () => { const now = view?.document; if (now && now !== last) { last = now; same = key(now) === was; } return !!now && same; };
  }
  async function drawAlbum() {
    const { canDraw, shoot } = await import('./lib/album');
    try {
      while (bridge && view?.album_due && album !== 'failed' && albumWanted() && canDraw()) {
        const still = unchanged(view.document), plans = (await bridge.send({ op: 'album_plans' })).plans ?? [];
        // Une case décochée, une modification, l'accueil ou un autre projet arrêtent le travail ; changer d'étape, non.
        const shots = await shoot(plans, view.document, (done, total) => { if (!done) tellAlbum(null); album = { done, total }; }, () => !view?.album_due || !(pdfBusy || screen === 'project') || !still(), () => pdfBusy);
        if (!shots) continue;
        const mine = ++sent, reply = await bridge.send({ op: 'set_album', shots });
        if (!reply.ok) throw new Error(reply.error?.code);
        if (mine === sent && reply.view) view = keep(reply.view);
        // Encore attendues : l'installation a changé pendant le dessin.
        if (!reply.view?.album_due) { if (shots.length) tellAlbum('done'); break; }
      }
      if (album !== 'failed') album = null;
    } catch {
      // Échoué pendant qu'on était ailleurs : la prochaine visite du Dossier réessaie.
      album = albumWanted() ? 'failed' : null;
      tellAlbum('failed');
    }
  }
  const makeAlbum = () => (albumRun ??= drawAlbum().finally(() => (albumRun = null)));
  $effect(() => {
    const here = shown === 'dossier', due = view?.album_due;
    if (here && due) untrack(makeAlbum);
    // On réessaie à la prochaine visite, ou quand la case est recochée.
    else if (!due || !pdfBusy) untrack(() => { if (album === 'failed') album = null; });
  });

  async function exportPdf() {
    if (!bridge || pdfBusy) return;
    pdfBusy = true;
    pdfNotice = '';
    message = '';
    try {
      // Le PDF attend ses images ; si elles ne se dessinent pas, il sort sans elles et l'écran le dit.
      if (view?.album_due) await makeAlbum();
      const name = await bridge.exportPdf(fileName ?? (view?.address || defaultName()));
      if (name) pdfNotice = t('dossier.pdfSaved', { name });
    } catch (e) {
      message = fileError(e);
    } finally {
      pdfBusy = false;
    }
  }

  /** L'image de la vue 3D ; répond ce que la barre d'état en dit, rien si l'utilisateur a renoncé. */
  async function saveImage(image: Blob): Promise<string> {
    if (!bridge) return '';
    try {
      const name = await bridge.saveImage((fileName ?? (view?.address || defaultName())) + ' - ' + t('house.button'), image);
      return name ? t('house.saved', { name }) : '';
    } catch (e) {
      return fileError(e);
    }
  }

  /** La date et l'heure locales, avec leur décalage, comme Trikker les écrit (« 2026-11-30T18:45:00+01:00 »). */
  function localStamp(d = new Date()): string {
    const p = (n: number) => String(Math.abs(n)).padStart(2, '0');
    const off = -d.getTimezoneOffset();
    return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}${off < 0 ? '-' : '+'}${p(Math.trunc(off / 60))}:${p(off % 60)}`;
  }

  async function exportTrikker() {
    if (!bridge || pdfBusy) return;
    pdfBusy = true;
    pdfNotice = '';
    message = '';
    try {
      const done = await bridge.exportTrikker(fileName ?? (view?.address || defaultName()), localStamp(), locale.code);
      if (done) {
        trikkerReport = done.report;
        pdfNotice = done.name ? t('dossier.trikkerSaved', { name: done.name }) : t('dossier.trikkerDownloaded');
      }
    } catch (e) {
      message = fileError(e);
    } finally {
      pdfBusy = false;
    }
  }

  const doc = $derived(view?.document ?? null);
  const selCircuit = $derived(selected?.t === 'circuit' && doc ? doc.circuits.find((c) => c.id === selected!.id) ?? null : null);
  const selDiff = $derived(selected?.t === 'differential' && doc ? doc.differentials.find((d) => d.id === selected!.id) ?? null : null);
  const selBoard = $derived(selected?.t === 'board' && doc ? doc.boards.find((b) => b.id === selected!.id) ?? null : null);
  /** Le nom d'un tableau tel qu'on l'affiche : le principal sans nom garde son nom par défaut. */
  const boardName = (id: number) => { const b = doc?.boards.find((x) => x.id === id); return b?.name || t('board.main'); };
  const isBoard = (id: number) => !!doc?.boards.some((b) => b.id === id);
  const fedBoard = (circuit: number) => doc?.boards.find((b) => b.feed === circuit) ?? null;
  /** « Supprimer », au pied de la fiche : ce que ferait la touche Suppr (`removeSelected`). Le compteur ne se supprime
   * pas ; un tableau seulement vide ; le départ d'un sous-tableau passe par son tableau. */
  const canRemove = $derived.by(() => {
    const s = selected;
    if (!s || !doc) return false;
    if (s.t === 'point') return !!selPoint;
    if (s.t === 'branch') return !!selBranch;
    if (s.t === 'device') return !!selDevice;
    if (s.t === 'circuit') return !!selCircuit && !fedBoard(s.id);
    if (s.t === 'differential') return !!selDiff;
    if (s.t === 'surge') return doc.surge;
    if (s.t === 'board') { const b = selBoard; return !!b && b.feed !== null && !doc.circuits.some((c) => c.differential === b.id) && !doc.differentials.some((d) => d.board === b.id); }
    return false;
  });
  /** Un élément (point ou commande), sa dérivation, son circuit, et sa place sur la dérivation (`i`) et dans le circuit (`j`). */
  function findItem(id: number): { c: Circuit; b: Branch; j: number; i: number; p: Point } | null {
    for (const c of doc?.circuits ?? []) {
      for (let j = 0; j < c.branches.length; j++) {
        const i = c.branches[j].items.findIndex((p) => p.id === id);
        if (i >= 0) return { c, b: c.branches[j], j, i, p: c.branches[j].items[i] };
      }
    }
    return null;
  }
  /** Une dérivation, son circuit et sa place dans le circuit. */
  function findBranch(id: number): { c: Circuit; b: Branch; j: number } | null {
    for (const c of doc?.circuits ?? []) {
      const j = c.branches.findIndex((b) => b.id === id);
      if (j >= 0) return { c, b: c.branches[j], j };
    }
    return null;
  }
  const selPoint = $derived(selected?.t === 'point' && doc ? findItem(selected.id) : null);
  const selBranch = $derived(selected?.t === 'branch' && doc ? findBranch(selected.id) : null);
  /** L'appareil de tableau choisi : celui de sa dérivation, tant qu'elle en porte un. */
  const selDevice = $derived.by(() => { if (selected?.t !== 'device' || !doc) return null; const f = findBranch(selected.id); return f?.b.device ? f : null; });
  /** Le volet de réglages ne s'ouvre que pour un élément choisi : sinon, tout l'écran va au schéma. */
  const fiche = $derived(!!selected && !findingsOpen && selected !== quiet && (instView !== 'list' || listMore) && (selected.t === 'meter' || selected.t === 'earth' || (selected.t === 'surge' && !!doc?.surge) || !!selDiff || !!selBoard || !!selCircuit || !!selBranch || !!selDevice || !!selPoint));
  /** Le panneau de droite : l'assistant IA quand il est ouvert, sinon la fiche de l'élément choisi. */
  // --- Essai de l'installation (docs/adr/0052-essai-de-l-installation.md). L'état vit dans le cœur, hors du document :
  // ici, seulement les clics, le délai de la minuterie et ce qu'on empêche pendant l'essai (aucune modification).
  const trial = $derived(step === 'installation' ? view?.trial ?? null : null);
  /** Bouton « Mettre sous tension » caché tant que l'essai n'est pas fini (demande de l'utilisateur, 23 et 27 décembre 2026).
   * Une construction de contrôle le montre : `VITE_TRIAL=1`. */
  const TRIAL_SHOWN: boolean = import.meta.env.VITE_TRIAL === '1';
  /** Secondes avant que la minuterie s'éteigne seule : le cœur n'a pas d'horloge. */
  const TIMER_S = 5;
  const timerOff = new Map<number, ReturnType<typeof setTimeout>>();
  /** Secondes avant qu'un disjoncteur en forte surcharge s'ouvre. En vrai, cela peut prendre jusqu'à une heure : le panneau
   * dit que le temps est accéléré. */
  const OVERLOAD_S = 5;
  const overloads = new Map<number, ReturnType<typeof setTimeout>>();
  $effect(() => {
    const hot = new Set(trial?.flows.filter((f) => f.strain === 'trips').map((f) => f.id));
    for (const [id, h] of overloads) if (!hot.has(id)) { clearTimeout(h); overloads.delete(id); }
    for (const id of hot) if (!overloads.has(id)) overloads.set(id, setTimeout(() => { overloads.delete(id); flip({ t: 'overload', circuit: id }); }, OVERLOAD_S * 1000));
  });
  function clearTimers() { for (const m of [timerOff, overloads]) { for (const h of m.values()) clearTimeout(h); m.clear(); } }
  async function startTrial() {
    popover = null; drag = null; move = null; picked = []; ctx = null; pastePick = false; findingsOpen = false; helpOpen = false; aiOpen = false;
    selected = null;
    clearTimers();
    await bridge?.send({ op: 'trial_start' }).then((r) => { if (r.view) view = keep(r.view); message = errorText(r); });
  }
  async function stopTrial() {
    clearTimers();
    if (!view?.trial || !bridge) return;
    const r = await bridge.send({ op: 'trial_end' });
    if (r.view) view = keep(r.view);
    selected = null;
  }
  /** L'éclairage pendant la visite 3D (docs/adr/0053-vue-3d.md) : le même état que l'essai, sans son panneau ni ses interdits. */
  let lighting = false;
  async function light(on: boolean) {
    if (!bridge || lighting === on) return;
    lighting = on;
    clearTimers();
    const r = await bridge.send({ op: on ? 'trial_start' : 'trial_end' });
    if (r.view && view) view = { ...view, trial: r.view.trial };
  }
  /** La protection qu'on vient de réarmer et qui s'est rouverte aussitôt : son défaut est toujours là. */
  let againId = $state<number | null>(null);
  /** `timeout` : la minuterie qui s'éteint seule, pas un appui. */
  async function flip(part: Part, timeout = false) {
    if (!bridge || !view?.trial) return;
    const arming = part.t === 'protection' && view.trial.open.includes(part.id) ? part.id : null;
    const r = await bridge.send({ op: 'trial_flip', part });
    // Actionner ne change rien d'autre : le plan et le schéma gardent leurs objets, rien ne se redessine.
    if (r.view) view = { ...view, trial: r.view.trial };
    if (part.t !== 'overload' && !timeout) againId = arming !== null && r.view?.trial?.open.includes(arming) ? arming : null;
    message = errorText(r);
    // La minuterie s'allume à l'appui puis s'éteint seule ; un nouvel appui relance le délai.
    if (part.t === 'device' && !timeout) {
      const b = r.view?.document.circuits.flatMap((c) => c.branches).find((x) => x.id === part.branch);
      const on = r.view?.trial?.devices.find((d) => d.branch === part.branch)?.on;
      clearTimeout(timerOff.get(part.branch));
      timerOff.delete(part.branch);
      if (b?.device === 'timer' && on) timerOff.set(part.branch, setTimeout(() => { timerOff.delete(part.branch); if (view?.trial?.devices.find((d) => d.branch === part.branch)?.on) flip(part, true); }, TIMER_S * 1000));
      else if (b?.device === 'timer' && !on) flip(part); // un appui sur une minuterie allumée la garde allumée
    }
  }
  /** Ce qu'un clic fait pendant l'essai : il choisit toujours l'élément (le panneau le montre) et bascule tout de suite
   * ce qui n'a qu'une manœuvre : une commande à un contact, un disjoncteur, un différentiel, un appareil de tableau. */
  function trialClick(target: Target | null) {
    selected = target;
    if (!target || !doc) return;
    if (target.t === 'circuit' || target.t === 'differential') flip({ t: 'protection', id: target.id });
    else if (target.t === 'device') flip({ t: 'device', branch: target.id });
    else if (target.t === 'point') {
      const c = view?.trial?.controls.find((x) => x.point === target.id);
      if (c && c.flipped.length === 1) flip({ t: 'way', point: target.id, way: 0 });
    }
  }
  /** Sur le tableau, un clic sur un appareil le montre dans le panneau, et son levier l'actionne (`trialClick`). Le coffret
   * nomme un appareil de dérivation par sa dérivation, l'essai par l'appareil lui-même. */
  const onBoard = (target: Target | null): Target | null => (target?.t === 'branch' ? { t: 'device', id: target.id } : target);
  /** La barre du bas : ce qui surcharge, ce qui est coupé, puis les défauts simulés. */
  const trialState = $derived.by(() => {
    if (!trial) return '';
    const over = strained(trial).length, open = trial.open.length, faults = trial.faults.length;
    return [over ? t(over > 1 ? 'trial.overN' : 'trial.over1', { n: over }) : '', open ? t(open > 1 ? 'trial.statusN' : 'trial.status', { n: open }) : '', faults ? t(faults > 1 ? 'trial.faultN' : 'trial.fault1', { n: faults }) : ''].filter(Boolean).join(' · ') || t('trial.statusOk');
  });
  const trialDiffName = (id: number) => {
    const d = doc?.differentials.find((x) => x.id === id);
    return d ? t('trial.differentialName', { n: boardDiffs(d.board).findIndex((x) => x.id === d.id) + 1, ma: d.sensitivity_ma }) + (doc!.boards.length > 1 ? `, ${boardName(d.board)}` : '') : '';
  };
  /** Ce que le schéma dessine de l'essai, en ensembles. */
  const trialMarks = $derived.by((): TrialMarks | null => {
    if (!trial || !view) return null;
    const lightKinds = new Set(view.catalog.filter((k) => k.light).map((k) => k.key));
    const kindOf = new Map<number, string>();
    for (const c of view.document.circuits) for (const b of c.branches) for (const p of b.items) kindOf.set(p.id, p.kind);
    const lit = new Set<number>(), live = new Set<number>();
    for (const id of trial.on) (lightKinds.has(kindOf.get(id) ?? '') ? lit : live).add(id);
    // Voilé : seulement ce qu'une protection coupe. Un télérupteur au repos laisse la lampe éteinte, pas hors tension.
    const upstream = (t: string) => t === 'differential' || t === 'tested' || ['differential', 'tested', 'breaker', 'overload', 'leak', 'short'].includes(t);
    return {
      lit, live,
      deadPoints: new Set(trial.off.filter((o) => upstream(o.cause.t)).map((o) => o.point)),
      deadCircuits: new Set(view.document.circuits.filter((c) => !trial.circuits.includes(c.id)).map((c) => c.id)),
      open: new Set(trial.open),
      contacts: new Map(trial.controls.map((c) => [c.point, c.flipped.length === 1 ? c.flipped[0] : null])),
    };
  });
  // L'essai ne vit que sur les vues Schéma et Tableau de l'étape Installation.
  $effect(() => { if (view?.trial && !lighting && (screen !== 'project' || step !== 'installation' || instView === 'list')) untrack(() => stopTrial()); });

  const panelOpen = $derived(aiOpen || findingsOpen || fiche || !!trial);
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  /** Ce qui s'ajoute comme élément : les genres du catalogue et les raccourcis de prise (« Prise étanche »…). */
  const addable = $derived(view ? [...view.catalog.map((k) => k.key), ...view.presets.map((p) => p.key)] : []);
  /** Les éléments d'une famille ; les raccourcis de prise suivent la prise. */
  function catKeys(cat: string): string[] {
    if (!view) return [];
    const keys = view.catalog.filter((k) => k.category === cat).map((k) => k.key);
    if (cat === 'sockets') keys.splice(1, 0, ...view.presets.map((p) => p.key));
    return keys;
  }
  /** Le genre d'un élément ajouté par `key` : la prise d'un raccourci, sinon `key`. */
  const baseKind = (key: string) => view?.presets.find((p) => p.key === key)?.kind ?? key;
  /** « Sous-tableau » : seulement sur un circuit vide ; rare, donc après les éléments courants. */
  const popBoard = $derived(!!popover && popover.at === undefined && accepts(popover.target, 'board'));
  const popHits = $derived(popQuery.trim() ? [...addable, ...(popBoard ? ['board'] : [])].filter((key) => norm(t('kind.' + key)).includes(norm(popQuery.trim()))) : []);
  const popRecent = $derived(recent.filter((key) => addable.includes(key)));
  const popCommon = $derived(COMMON.filter((key) => !popRecent.includes(key)));
  // Le menu d'un circuit suit son bouton, qui descend à chaque ajout ; les autres restent où on les a ouverts.
  const popPos = $derived.by(() => {
    if (!popover) return null;
    const z = uiZoom(), W = 360, H = popH || 460, target = popover.target;
    let x = popover.x / z, y = popover.y / z;
    const at = popover.at;
    const p = target.t === 'circuit'
      ? (at !== undefined ? view?.scene.inserts.find((q) => q.circuit === target.id && q.at === at) : view?.scene.plus.find((q) => q.target.t === 'circuit' && q.target.id === target.id))
      : target.t === 'branch'
        ? (at !== undefined ? view?.scene.item_inserts.find((q) => q.branch === target.id && q.at === at) : view?.scene.plus.find((q) => q.target.t === 'branch' && q.target.id === target.id))
        : undefined;
    // À droite de l'endroit où l'élément arrivera, pour le voir arriver.
    if (p && cam && vpRect) {
      x = vpRect.left / z + cam.x + (p.x + 84) * cam.k; y = vpRect.top / z + cam.y + p.y * cam.k;
      // Sans place avant la fiche ou le bord, le menu d'un circuit passe à gauche de son bouton au lieu de le couvrir ; celui
      // d'une dérivation cacherait alors la ligne qu'on prolonge : il reste à droite.
      const left = vpRect.left / z + cam.x + p.x * cam.k - 32 - W;
      if (target.t === 'circuit' && x + W + 8 > vpRect.right / z - (panelOpen ? PANEL_W : 0) && left >= vpRect.left / z) x = left;
    }
    return { left: Math.max(8, Math.min(x, window.innerWidth / z - W - 8)), top: Math.max(8, Math.min(y - 28, window.innerHeight / z - H - 8)) };
  });
  const grid = $derived(cam ? 24 * cam.k * (cam.k < 0.6 ? 2 : 1) : 24);
  // Un seul compte partout (accueil, onglet, barre d'état, dossier) : « à corriger » ne compte que ce qui bloque
  // le contrôle ; ce qui est seulement à vérifier se dit à part.
  const { toFix, toCheck } = $derived(countFindings(view?.findings ?? []));
  /** Le même compte, réparti sur l'étape où chaque constat se corrige. */
  /** Le volet « Fichier et modèle » de l'étape Projet, ouvert aussi par le nom du projet dans la barre. */
  let projectFile = $state(false);
  const stepCounts = $derived(Object.fromEntries(STEPS.map((s) => [s, countFindings((view?.findings ?? []).filter((f) => stepOf(f) === s))])) as Record<ProjectStep, FindingCount>);
  // Projet neuf : tant qu'aucun circuit n'existe, l'onglet ne porte pas de compte et la barre d'état se tait.
  // Les constats ne manquent que de ce qui n'a pas encore été saisi ; ils restent dans la liste et à l'étape Dossier.
  const started = $derived((view?.document.circuits.length ?? 0) > 0);
  const worst = $derived(toFix ? 'bad' : toCheck ? 'warn' : 'ok');
  const countText = ({ toFix, toCheck }: FindingCount) => [
    toFix ? t(toFix > 1 ? 'home.toFixN' : 'home.toFix', { n: toFix }) : '',
    toCheck ? t(toFix ? 'status.toCheckShort' : toCheck > 1 ? 'status.toCheckN' : 'status.toCheck', { n: toCheck }) : '',
  ].filter(Boolean).join(' · ');
  const findingsText = $derived(countText({ toFix, toCheck }) || t('findings.none'));
  const focusIn = (node: HTMLElement) => { node.focus({ preventScroll: true }); };
  const kindOf = (key: string): Kind | undefined => view?.catalog.find((k) => k.key === key);
  const letterOf = (id: number | null) => (view && id !== null ? view.labels.circuits[String(id)] ?? '' : '');
  const pointLabel = (id: number) => view?.labels.points[String(id)] ?? '';
  const circuitOf = (point: number) => findItem(point)?.c;
  /** Le circuit d'un endroit du schéma : lui-même, celui d'une dérivation ou d'un élément. */
  const circuitOfTarget = (x: Target | null) => (x?.t === 'circuit' ? x.id : x?.t === 'branch' || x?.t === 'device' ? findBranch(x.id)?.c.id : x?.t === 'point' ? circuitOf(x.id)?.id : undefined);
  /** Les repères des charges d'une dérivation (« A1, A2 ») ; un appareil branché porte celui de sa prise. */
  const branchLabels = (b: Branch) => [...new Set(b.items.filter((p) => !kindOf(p.kind)?.switch).map((p) => pointLabel(p.id)).filter(Boolean))].join(', ');
  /** Ce qu'on lit d'un élément : son repère et son nom. Une commande n'a pas de numéro (3.1.2.1 a) : son nom seul, le
   * repère qu'elle porte étant celui des lampes qu'elle commande (« Commande : A2 » dans sa fiche). */
  const itemName = (p: Point) => (kindOf(p.kind)?.switch ? t('kind.' + p.kind) : [pointLabel(p.id), t('kind.' + p.kind)].filter(Boolean).join(' · '));
  /** Les commandes, dans l'ordre du catalogue : interrupteur simple, bipolaire, double allumage, va-et-vient… */
  const switchKinds = $derived(view ? view.catalog.filter((k) => k.switch).map((k) => k.key) : []);
  /** Ce qui porte des circuits : un différentiel, ou un sous-tableau pour ceux posés sur son arrivée. */
  const holderBoard = (holder: number) => doc?.differentials.find((d) => d.id === holder)?.board ?? holder;
  const holderCircuits = (holder: number) => doc?.circuits.filter((c) => c.differential === holder) ?? [];
  /** Les endroits d'un tableau où un circuit peut se ranger, dans l'ordre du schéma. */
  function holdersOf(board: number): { id: number; label: string }[] {
    if (!doc) return [];
    const out: { id: number; label: string }[] = [];
    if (doc.boards.find((b) => b.id === board)?.feed != null) out.push({ id: board, label: t('move.onFeed', { name: boardName(board) }) });
    for (const d of boardDiffs(board)) out.push({ id: d.id, label: diffLabel(d) });
    return out;
  }
  /** Les différentiels d'un tableau dans l'ordre du schéma : chaque tête, puis ceux qui sont dessous. */
  function boardDiffs(board: number): Differential[] {
    const diffs = doc?.differentials.filter((d) => d.board === board) ?? [];
    const visit = (d: Differential): Differential[] => [d, ...diffs.filter((x) => x.parent === d.id).flatMap(visit)];
    return diffs.filter((d) => d.parent === null).flatMap(visit);
  }
  /** Niveaux de différentiels dans un tableau : `MAX_DIFFERENTIAL_DEPTH` du cœur. */
  const MAX_DIFF_DEPTH = 3;
  /** Niveau d'un différentiel dans son tableau : 1 pour une tête, 0 s'il n'existe pas. */
  function diffDepth(id: number | null): number {
    let n = 0;
    let d = doc?.differentials.find((x) => x.id === id);
    while (d && n <= MAX_DIFF_DEPTH) {
      n++;
      const parent: number | null = d.parent;
      d = parent === null ? undefined : doc?.differentials.find((x) => x.id === parent);
    }
    return n;
  }
  /** Si `id` est, à n'importe quel niveau, sous le différentiel `above`. */
  function diffUnder(id: number, above: number): boolean {
    let d = doc?.differentials.find((x) => x.id === id);
    for (let n = 0; d && d.parent !== null && n <= MAX_DIFF_DEPTH; n++) {
      if (d.parent === above) return true;
      const parent: number = d.parent;
      d = doc?.differentials.find((x) => x.id === parent);
    }
    return false;
  }
  /** Combien de niveaux de différentiels pendent sous `id`. */
  function diffLevelsBelow(id: number): number {
    const base = diffDepth(id);
    return Math.max(0, ...(doc?.differentials.filter((x) => diffUnder(x.id, id)).map((x) => diffDepth(x.id) - base) ?? []));
  }
  const diffLabel = (d: Differential) => t(d.parent === null ? 'move.diffHead' : 'move.diffChild', { n: boardDiffs(d.board).findIndex((x) => x.id === d.id) + 1, ma: d.sensitivity_ma, a: d.rating_a });
  /** Ceux qui sont au même niveau : les têtes du tableau, ou ceux qui sont sous le même différentiel. */
  const diffSiblings = (d: { board: number; parent: number | null }) => doc?.differentials.filter((x) => x.board === d.board && x.parent === d.parent) ?? [];
  /** Les circuits qui peuvent recevoir une dérivation, par ordre des lettres. */
  const pointHolders = $derived(doc ? doc.circuits.filter((c) => !doc!.boards.some((b) => b.feed === c.id)).sort((a, b) => letterOf(a.id).length - letterOf(b.id).length || letterOf(a.id).localeCompare(letterOf(b.id))) : []);
  const moveLabel = $derived.by(() => {
    if (!move) return '';
    if (move.what.t === 'circuit') return t('circuit.title', { letter: letterOf(move.what.id) });
    if (move.what.t === 'differential') { const d = doc?.differentials.find((x) => x.id === move!.what.id); return d ? diffLabel(d) : ''; }
    if (move.what.t === 'branch') { const b = findBranch(move.what.id)?.b; return b ? t('branch.title', { labels: branchLabels(b) }).trim() : ''; }
    const p = findItem(move.what.id)?.p;
    return p ? itemName(p) : '';
  });
  const section = (x10: number) => String(x10 / 10).replace('.', ',') + ' mm²';
  /** Le titre d'un groupe de la liste des circuits : son différentiel, ou l'arrivée de son sous-tableau. */
  const holderTitle = (holder: number) => {
    const d = doc?.differentials.find((x) => x.id === holder);
    return d ? { name: t('detail.diffTitle', { n: boardDiffs(d.board).findIndex((x) => x.id === d.id) + 1 }), detail: t('list.holderDetail', { ma: d.sensitivity_ma, a: d.rating_a }) }
      : { name: t('move.onFeed', { name: boardName(holder) }), detail: '' };
  };
  async function showInstallation(v: InstallationView) {
    instView = v;
    setInstallationView(v);
    listMore = false;
    popover = null;
    findingsOpen = false;
    helpOpen = false;
    // De retour sur le schéma, l'élément choisi dans la liste est ramené dans la partie visible.
    if (v === 'schema') { await tick(); if (selected) ensureVisible(selected); }
  }
  $effect(() => { if (!selected) listMore = false; });
  // Le menu d'ajout d'une dérivation qui n'existe plus (supprimée, annulée) se ferme : il ajouterait dans le vide.
  $effect(() => { if (popover?.target.t === 'branch' && view && !findBranch(popover.target.id)) popover = null; });
  $effect(() => { if (!popover) popHover = null; });

  // Ce qui se branche à l'endroit d'un « + » : la même logique que dans la maquette.
  const popDiff = $derived(popover?.target.t === 'differential' && doc ? doc.differentials.find((d) => d.id === popover!.target.id) ?? null : null);
  /** Le titre du menu d'ajout d'un circuit (nouvelle dérivation) ou d'une dérivation (élément à la suite, ou inséré). */
  const popHead = $derived.by(() => {
    if (!popover) return '';
    const { target, at } = popover;
    if (target.t === 'branch') {
      const f = findBranch(target.id);
      const p = at !== undefined ? f?.b.items[at] : undefined;
      return p ? t('pop.insertItem', { name: itemName(p) }) : t('pop.branch', { letter: letterOf(f?.c.id ?? null) });
    }
    const letter = letterOf(target.id);
    return at === 0 ? t('pop.insertFirst', { letter }) : at !== undefined ? t('pop.insert', { b: at + 1, letter }) : t('pop.circuit', { letter });
  });

  // Ce qui se branche où : un différentiel après le compteur ou sous un différentiel des deux premiers niveaux, un circuit sous un
  // différentiel, un appareil de tableau sur une dérivation, tout élément (commandes comprises) sur une dérivation ou
  // dans un circuit, où il ouvre une nouvelle dérivation.
  function accepts(target: Target, key: string): boolean {
    if (!doc) return false;
    if (key === 'differential') return target.t === 'meter' || target.t === 'board' || (target.t === 'differential' && diffDepth(target.id) > 0 && diffDepth(target.id) < MAX_DIFF_DEPTH);
    if (key === 'circuit') return target.t === 'differential' || target.t === 'board';
    if (key === 'board') return target.t === 'circuit' && !fedBoard(target.id) && !!doc.circuits.find((c) => c.id === target.id && c.branches.length === 0);
    if (key === 'surge_arrester') return target.t === 'meter';
    if (key.startsWith('device_')) {
      if (target.t !== 'branch') return false;
      const b = findBranch(target.id)?.b;
      return !!b && (b.items.some((p) => kindOf(p.kind)?.light) || !view!.devices.find((d) => 'device_' + d.key === key)?.light_only);
    }
    if (target.t === 'branch') return (findBranch(target.id)?.b.items.length ?? 8) < 8;
    return target.t === 'circuit' && !fedBoard(target.id);
  }
  // Remonte de l'endroit visé vers sa dérivation, son circuit puis son différentiel : lâcher une lampe sur un
  // interrupteur l'ajoute à sa dérivation, lâcher un circuit sur une prise l'ajoute sous son différentiel.
  function resolve(target: Target | null, key: string): Target | null {
    if (key === 'surge_arrester') return { t: 'meter', id: 0 }; // il protège tout le tableau : où qu'on le lâche
    if (!target || !doc) return null;
    const chain: Target[] = [target];
    if (target.t === 'point') {
      const f = findItem(target.id);
      if (f) chain.push({ t: 'branch', id: f.b.id });
    }
    const branch = chain.find((x) => x.t === 'branch');
    if (branch) {
      const c = findBranch(branch.id)?.c;
      if (c) chain.push({ t: 'circuit', id: c.id });
    }
    const circuit = chain.find((x) => x.t === 'circuit');
    const owner = circuit ? doc.circuits.find((x) => x.id === circuit.id) : undefined;
    if (owner) chain.push({ t: isBoard(owner.differential) ? 'board' : 'differential', id: owner.differential });
    return chain.find((x) => accepts(x, key)) ?? null;
  }
  /** Un symbole de la bibliothèque qui devient un élément d'une dérivation (commandes comprises). */
  const isPointKind = (key: string) => !['differential', 'circuit', 'board', 'surge_arrester'].includes(key) && !key.startsWith('device_');
  function where(key: string) {
    if (key === 'differential' || key === 'circuit') return t('where.' + key);
    if (key === 'board') return t('board.addHelp');
    if (key.startsWith('device_')) return t(view?.devices.find((d) => 'device_' + d.key === key)?.light_only ? 'where.deviceLight' : 'where.device');
    return t('where.point');
  }

  /** Ce qu'une commande peut commander : un luminaire ou un appareil fixe (une hotte après son interrupteur), jamais
   * une prise, un élément passif ni une autre commande (`Branch::switchable` du cœur). */
  const switchable = (p: Point) => { const k = kindOf(p.kind); return !!k && (k.light || !(k.socket || k.passive || k.switch || k.source)); };
  /** Ce que commande une commande : après elle et les commandes qui la suivent, les luminaires et appareils fixes à la
   * suite (une prise, un élément passif, une source ou une autre commande ferme le groupe, docs/adr/0024-interrupteurs-sur-le-fil.md).
   * Pour montrer les deux sorties d'un double allumage ; le cœur fait le même calcul pour le dessin et les repères. */
  function lightsAfter(b: Branch, i: number): Point[] {
    let k = i + 1;
    while (k < b.items.length && kindOf(b.items[k].kind)?.switch) k++;
    const out: Point[] = [];
    while (k < b.items.length && switchable(b.items[k])) out.push(b.items[k++]);
    return out;
  }
  /** Ce qu'emporte une commande glissée (`move_group`, `detach_group`) : les commandes en série avec elle, de `start`,
   * et ce qu'elles commandent, jusqu'à `end` (exclu) ; le même calcul que le cœur (`Branch::span_of_control`). Dans ce
   * groupe, aucun appareil n'est branché sur une prise : il suit une commande ou un élément commandé. `null` pour un
   * élément qui n'est pas une commande. */
  function groupSpan(point: number) {
    const f = findItem(point);
    if (!f || !kindOf(f.p.kind)?.switch) return null;
    const items = f.b.items, control = (i: number) => !!kindOf(items[i].kind)?.switch;
    let start = f.i, end = f.i;
    while (start > 0 && control(start - 1)) start--;
    while (end < items.length && control(end)) end++;
    while (end < items.length && switchable(items[end])) end++;
    return { f, start, end };
  }
  /** Une commande glissée emporte quelque chose : une autre commande en série, ou ce qu'elle commande. */
  const carries = (what: Target) => { const g = what.t === 'point' ? groupSpan(what.id) : null; return !!g && g.end - g.start > 1; };
  /** Les éléments qui « s'éclairent » sur le schéma (20 novembre 2026) : ce que commanderait la commande qu'on s'apprête
   * à poser là (`Scene.item_inserts[].would_control`), pendant son glisser depuis la bibliothèque sur un repère d'une
   * dérivation, ou au survol de sa tuile dans le menu ouvert depuis un repère « Insérer ici » ; et ce qu'emporte une
   * commande du schéma qu'on glisse. Jamais pour un autre élément. Une chaîne, pour que le schéma ne se redessine pas
   * à chaque mouvement du pointeur quand rien ne change. */
  const litIds = $derived.by(() => {
    if (!view) return '';
    const would = (branch: number, at: number) => view!.scene.item_inserts.find((m) => m.branch === branch && m.at === at)?.would_control ?? [];
    let ids: number[] = [];
    if (drag?.active) {
      if (kindOf(drag.key)?.switch && drag.over?.t === 'branch' && drag.at !== undefined) ids = would(drag.over.id, drag.at);
    } else if (move?.active && move.many) {
      ids = pickedRun(move.many).filter((id) => id !== move!.what.id);
    } else if (move?.active) {
      const g = move.what.t === 'point' ? groupSpan(move.what.id) : null;
      if (g) ids = g.f.b.items.slice(g.start, g.end).map((p) => p.id).filter((id) => id !== move!.what.id);
    } else if (popover?.target.t === 'branch' && popover.at !== undefined && popHover && kindOf(popHover)?.switch) {
      ids = would(popover.target.id, popover.at);
    }
    return ids.join(',');
  });
  const lit = $derived(litIds ? new Set(litIds.split(',').map(Number)) : null);
  /** Pendant qu'un glisser se termine (`settle`), l'éclair attend : la carte rejoint d'abord l'élément arrivé. */
  let landing = false;
  let landed: Target | null = null;
  function flashOn(target: Target, short = false) {
    if (landing) landed = target;
    else flash = { target, n: (flash?.n ?? 0) + 1, short };
  }

  /** Ajoute `key` à l'endroit visé. `keepOpen` : le menu d'ajout reste ouvert pour enchaîner : ce qui suit s'ajoute à la
   * suite, sur la même dérivation (« interrupteur ─ lampe »). */
  async function addTo(target: Target, key: string, keepOpen = false, at?: number) {
    if (!doc) return;
    if (!keepOpen) popover = null;
    // Menu ouvert : l'élément ajouté est choisi sans ouvrir sa fiche.
    const pick = (added: Target) => { selected = added; if (keepOpen) quiet = selected; };
    if (key === 'differential') {
      const before = new Set(doc.differentials.map((d) => d.id));
      if (await run({ type: 'add_differential', parent: target.t === 'differential' ? target.id : null, board: target.t === 'board' ? target.id : null })) {
        const added = view!.document.differentials.find((d) => !before.has(d.id));
        if (added) { pick({ t: 'differential', id: added.id }); flashOn({ t: 'differential', id: added.id }); }
      }
    } else if (key === 'circuit') {
      const before = new Set(doc.circuits.map((c) => c.id));
      if (await run({ type: 'add_circuit', differential: target.id })) {
        const added = view!.document.circuits.find((c) => !before.has(c.id));
        if (added) { pick({ t: 'circuit', id: added.id }); flashOn({ t: 'circuit', id: added.id }); }
      }
    } else if (key === 'board') {
      await addBoard(target.id);
    } else if (key === 'surge_arrester') {
      if (await run({ type: 'set_surge', on: true })) { selected = { t: 'surge', id: 0 }; flashOn(selected); }
    } else if (key.startsWith('device_')) {
      if (target.t === 'branch' && await run({ type: 'set_device', branch: target.id, device: key.slice('device_'.length) })) { pick({ t: 'device', id: target.id }); flashOn({ t: 'device', id: target.id }); }
    } else if (target.t === 'circuit' || target.t === 'branch') {
      const before = new Set(doc.circuits.flatMap((c) => c.branches.flatMap((b) => [b.id, ...b.items.map((p) => p.id)])));
      const command: Command = target.t === 'circuit'
        ? (at === undefined ? { type: 'add_branch', circuit: target.id, kind: key } : { type: 'insert_branch', circuit: target.id, kind: key, at })
        : (at === undefined ? { type: 'add_item', branch: target.id, kind: key } : { type: 'insert_item', branch: target.id, kind: key, at });
      if (await run(command)) {
        const branches = view!.document.circuits.flatMap((c) => c.branches);
        const added = branches.flatMap((b) => b.items).find((p) => !before.has(p.id));
        const fresh = branches.find((b) => !before.has(b.id));
        if (added) pick({ t: 'point', id: added.id });
        // La suite s'ajoute après lui, sur la même dérivation : on garde l'ordre dans lequel on les ajoute.
        if (keepOpen && popover) {
          if (fresh) popover = { ...popover, target: { t: 'branch', id: fresh.id }, at: undefined };
          else if (at !== undefined) popover = { ...popover, at: at + 1 };
        }
        pushRecentKind(key);
        recent = recentKinds();
        const letter = letterOf(circuitOfTarget(target) ?? null);
        if (keepOpen) popAdded = t('pop.added', { letter, kind: t('kind.' + key) });
        if (added) {
          flashOn({ t: 'point', id: added.id });
          await tick();
          if (!autoFit) ensureVisible({ t: 'point', id: added.id });
        }
      }
    }
  }
  /** La place libre de la vue « Tableau ». Le circuit est choisi sans ouvrir sa fiche, pour en ajouter d'autres à la suite. */
  async function addOnBoard(holder: number): Promise<number | null> {
    if (!doc || trial) return null;
    const before = new Set(doc.circuits.map((c) => c.id));
    if (!(await run({ type: 'add_circuit', differential: holder }))) return null;
    const added = view!.document.circuits.find((c) => !before.has(c.id));
    if (!added) return null;
    selected = { t: 'circuit', id: added.id };
    quiet = selected;
    return added.id;
  }
  /** Fait d'un circuit vide le départ d'un nouveau sous-tableau, nommé « Sous-tableau n » (à renommer). */
  async function addBoard(circuit: number) {
    if (!doc) return;
    popover = null;
    const taken = new Set(doc.boards.map((b) => b.name.toLowerCase()));
    let n = doc.boards.length;
    while (taken.has(t('board.defaultName', { n }).toLowerCase())) n++;
    if (await run({ type: 'add_board', circuit, name: t('board.defaultName', { n }) })) {
      const added = view!.document.boards.find((b) => b.feed === circuit);
      if (added) { selected = { t: 'board', id: added.id }; flashOn(selected); }
    }
  }
  const addHere = (key: string) => { if (popover) addTo(popover.target, key, popover.target.t === 'circuit' || popover.target.t === 'branch', popover.at); };

  /** Ouvre le menu d'ajout d'un bouton du schéma ; un second clic le referme. */
  function openAdd(target: Target, anchor: DOMRect, at?: number) {
    if (swallowClick) return;
    if (popover && popover.target.t === target.t && popover.target.id === target.id && popover.at === at) { popover = null; return; }
    selected = target;
    quiet = selected;
    findingsOpen = false; aiOpen = false;
    helpOpen = false;
    popQuery = '';
    popAll = false;
    popAdded = '';
    popover = { target, x: anchor.left + 44, y: anchor.top + anchor.height / 2, at };
  }

  // --- boutons d'ajout : libellé, et quand l'ouvrir
  function branchIs(x: Target | null, slot: Target) {
    if (!x || !doc) return false;
    if (x.t === slot.t && x.id === slot.id) return true;
    if (slot.t === 'circuit') return (x.t === 'point' || x.t === 'branch' || x.t === 'device') && circuitOfTarget(x) === slot.id;
    return slot.t === 'branch' && ((x.t === 'point' && findItem(x.id)?.b.id === slot.id) || (x.t === 'device' && x.id === slot.id));
  }
  /** Une branche encore vide : son bouton est la suite évidente. */
  function emptyBranch(slot: Target): boolean {
    if (!doc) return false;
    if (slot.t === 'meter') return doc.differentials.length === 0;
    if (slot.t === 'differential') return !doc.circuits.some((c) => c.differential === slot.id) && !doc.differentials.some((d) => d.parent === slot.id);
    if (slot.t === 'board') return !doc.circuits.some((c) => c.differential === slot.id) && !doc.differentials.some((d) => d.board === slot.id);
    return slot.t === 'circuit' && doc.circuits.some((c) => c.id === slot.id && c.branches.length === 0);
  }
  /** Le seul bouton d'ajout dont le libellé est ouvert : sinon les libellés de branches voisines se recouvrent. La
   * branche survolée d'abord, puis la branche choisie, puis la première branche encore vide. Un différentiel sans
   * circuit a deux boutons (bout du rail, colonne vide) : c'est le dernier qui s'ouvre. */
  const openSlot = $derived.by(() => {
    if (!doc || !view || drag?.active || move?.active) return -1;
    const plus = view.scene.plus;
    const lastOf = (ok: (slot: Target) => boolean) => {
      for (let i = plus.length - 1; i >= 0; i--) if (ok(plus[i].target)) return i;
      return -1;
    };
    // Sur un élément ou une dérivation, le « + » de sa dérivation (« Ajouter à la suite ») passe avant celui du circuit.
    for (const x of [hover, selected]) {
      let i = lastOf((slot) => slot.t === 'branch' && branchIs(x, slot));
      if (i < 0) i = lastOf((slot) => branchIs(x, slot));
      if (i >= 0) return i;
    }
    // Projet sans circuit : le bouton « Ajouter un circuit » est déjà à la place du premier circuit.
    if (startDiff) return -1;
    // Une branche vide ne s'ouvre d'elle-même que si son libellé ne couvre rien du schéma voisin.
    for (let i = 0; i < plus.length; i++) {
      const target = plus[i].target;
      if (!emptyBranch(target)) continue;
      const last = lastOf((slot) => slot.t === target.t && slot.id === target.id);
      if (labelFits(last)) return last;
    }
    return -1;
  });
  /** Le libellé ouvert du bouton `i` (rond de 40 px, puis le texte vers la droite) ne recouvre aucune zone du schéma
   * hors de sa branche. Lecture des zones que donne le cœur, rien n'est placé ici. */
  function labelFits(i: number): boolean {
    const p = view?.scene.plus[i];
    if (!p || !cam || !view) return false;
    const k = cam.k, w = (48 + slotShort(p.target).length * 7.5) / k;
    const [x1, x2, y1, y2] = [p.x - 20 / k, p.x - 20 / k + w, p.y - 20 / k, p.y + 20 / k];
    const r = 20 / k; // un autre bouton « + » : un rond de 40 px
    return !view.scene.hits.some((h) => !branchIs(h.target, p.target) && h.x < x2 && h.x + h.w > x1 && h.y < y2 && h.y + h.h > y1)
      && !view.scene.plus.some((q, j) => j !== i && !branchIs(q.target, p.target) && q.x - r < x2 && q.x + r > x1 && q.y - r < y2 && q.y + r > y1);
  }
  const slotOpen = (_slot: Target, index: number) => index === openSlot;
  /** Le « + » au bout d'une dérivation ne s'affiche que sur son circuit survolé ou choisi (ou pendant un glisser depuis
   * la bibliothèque) : un rond par dérivation couvrait tout le schéma. Les autres « + » restent toujours visibles. */
  /** Les « + » du rail (nouveau circuit, nouveau différentiel) : ils apparaissent aussi quand la souris s'en approche. */
  const railSlot = (slot: Target) => slot.t === 'meter' || slot.t === 'board' || slot.t === 'differential';
  /** Un « + » se montre en petit nœud sur son circuit survolé ou choisi (ou son différentiel, pour le rail), sur une
   * branche encore vide, et pendant un glisser ; ailleurs, rien (17 novembre 2026 : des ronds partout chargeaient le
   * schéma). Le nœud le plus proche de la souris grandit en « + » (`AddSlots`). */
  const slotShown = (slot: Target, index: number) => {
    if (drag?.active || index === openSlot || emptyBranch(slot)) return true;
    if (railSlot(slot)) return [hover, selected].some((x) => branchIs(x, slot));
    const circuit = slot.t === 'circuit' ? slot.id : circuitOfTarget(slot);
    return [hover, selected].some((x) => !!x && circuitOfTarget(x) === circuit);
  };
  /** Une branche encore vide s'ouvre d'elle-même : sa place se montre aussi, sans survol. */
  const slotPreview = (slot: Target, index: number) => index === openSlot && emptyBranch(slot);
  /** Texte visible du bouton : un verbe et un nom, sans le lieu, que montre le cadre de sa place. Le lecteur d'écran
   * garde la phrase complète (`slotLabel`). */
  const slotShort = (slot: Target) =>
    slot.t === 'meter' ? t('tip.differential') : slot.t === 'circuit' ? t('tip.branch') : slot.t === 'branch' ? t('tip.item') : t('tip.circuit');
  const slotLabel = (slot: Target) =>
    slot.t === 'meter' ? t('add.differential') : slot.t === 'board' ? t('add.inBoard', { name: boardName(slot.id) }) : slot.t === 'differential' ? t('add.circuit')
    : slot.t === 'branch' ? t('add.toBranch', { letter: letterOf(circuitOfTarget(slot) ?? null) }) : t('add.toCircuit', { letter: letterOf(slot.id) });
  // Projet sans circuit : le tableau de départ est en place, il manque le premier circuit.
  const startDiff = $derived(doc && doc.circuits.length === 0 ? (doc.differentials.find((d) => d.parent !== null) ?? doc.differentials[0] ?? null) : null);
  /** Où se posera le premier circuit, donné par le cœur : le « + » au bout du fil du différentiel (le dernier). */
  const startAt = $derived(startDiff ? view?.scene.plus.filter((q) => q.target.t === 'differential' && q.target.id === startDiff.id).at(-1) ?? null : null);
  /** Ajoute le premier circuit, puis ouvre tout de suite son menu d'ajout, sans la fiche. */
  async function firstCircuit() {
    if (!startDiff) return;
    await addTo({ t: 'differential', id: startDiff.id }, 'circuit', true);
    const c = view?.document.circuits[0];
    if (!c || !vpRect) return;
    await tick();
    openAdd({ t: 'circuit', id: c.id }, new DOMRect(vpRect.left, vpRect.top, 40, 40));
  }
  /** Le premier circuit depuis la liste vide : il y apparaît, choisi, sans quitter la liste. */
  async function firstCircuitInList() {
    if (startDiff) await addTo({ t: 'differential', id: startDiff.id }, 'circuit');
  }
  /** Les repères entre les dérivations d'un circuit : sur le circuit ou l'une de ses dérivations survolés ou choisis
   * (pas sur un élément : ce sont alors ceux de sa dérivation qui s'affichent, le schéma reste lisible). */
  const showInserts = (circuit: number) => !drag?.active && [hover, selected].some((x) => (x?.t === 'circuit' || x?.t === 'branch') && circuitOfTarget(x) === circuit);
  /** Les repères entre les éléments d'une dérivation : sur la dérivation ou l'un de ses éléments choisis, pas au survol.
   * Posés entre deux symboles serrés, ils apparaissaient sous le pointeur et prenaient le clic destiné au symbole. */
  const showItemInserts = (branch: number) => !drag?.active && branchIs(selected, { t: 'branch', id: branch });
  function insertLabel(circuit: number, at: number) {
    const n = doc?.circuits.find((c) => c.id === circuit)?.branches.length ?? 0;
    if (at === 0) return t('add.insertFirst', { letter: letterOf(circuit) });
    if (at >= n) return t('add.insertLast', { letter: letterOf(circuit) });
    return t('add.insertBetween', { b: at + 1, letter: letterOf(circuit) });
  }
  function itemInsertLabel(branch: number, at: number) {
    const f = findBranch(branch);
    const p = f?.b.items[at];
    return p ? t('add.insertItem', { name: itemName(p) }) : t('add.toBranch', { letter: letterOf(f?.c.id ?? null) });
  }
  /** Ce que montre un repère entre deux dérivations : la place visée pendant un glisser, sinon « Insérer ici ». */
  function lineMark(m: Scene['inserts'][number]): Mark {
    if (pastePick && clip && (clip.t === 'branch' || clip.t === 'point')) {
      return fedBoard(m.circuit) ? 'hidden' : 'shown';
    }
    if (move?.active) {
      const d = move.drop;
      return (d?.t === 'detach' || d?.t === 'branch') && d.circuit === m.circuit ? (d.at === m.at && (!d.stay || move.copy) ? 'target' : 'shown') : 'hidden';
    }
    if (drag?.active) return drag.over?.t === 'circuit' && drag.over.id === m.circuit && drag.at !== undefined ? (drag.at === m.at ? 'target' : 'shown') : 'hidden';
    if (popover?.target.t === 'circuit' && popover.target.id === m.circuit && popover.at === m.at) return 'target';
    return !m.end && showInserts(m.circuit) ? 'shown' : 'hidden';
  }
  /** Ce que montre un repère entre deux éléments d'une dérivation. */
  function itemMark(m: Scene['item_inserts'][number]): Mark {
    if (pastePick && clip && clip.t === 'point') return 'shown';
    if (move?.active) {
      const d = move.drop;
      return d?.t === 'item' && d.branch === m.branch ? (d.at === m.at && (!d.stay || move.copy) ? 'target' : 'shown') : 'hidden';
    }
    if (drag?.active) return drag.over?.t === 'branch' && drag.over.id === m.branch && drag.at !== undefined ? (drag.at === m.at ? 'target' : 'shown') : 'hidden';
    if (popover?.target.t === 'branch' && popover.target.id === m.branch && popover.at === m.at) return 'target';
    return !m.end && showItemInserts(m.branch) ? 'shown' : 'hidden';
  }
  /** Les repères entre les circuits d'un différentiel : sur le différentiel ou l'un de ses circuits survolé ou choisi. */
  // Sur le différentiel (ou le sous-tableau) survolé ou choisi seulement : un circuit choisi montre déjà les repères
  // de ses points, ceux du rail en plus chargeraient le schéma.
  const showBays = (holder: number) => [hover, selected].some((x) => !!x && (x.t === 'differential' || x.t === 'board') && x.id === holder);
  function circuitMark(m: Scene['circuit_inserts'][number]): Mark {
    if (pastePick && clip && clip.t === 'circuit') return 'shown';
    if (move?.active) {
      const c = move.what.t === 'circuit' ? doc?.circuits.find((x) => x.id === move!.what.id) : undefined;
      if (!c || (!move.copy && holderBoard(c.differential) !== m.board)) return 'hidden';
      const d = move.drop;
      return d?.t === 'circuit' && d.holder === m.holder && d.at === m.at && (!d.stay || move.copy) ? 'target' : 'shown';
    }
    if (drag?.active || popover || m.end) return 'hidden';
    return showBays(m.holder) ? 'shown' : 'hidden';
  }
  /** Les repères des différentiels : sur un différentiel, le compteur ou un tableau survolé ou choisi ; pendant le
   * glisser d'un différentiel, ceux de son tableau où il peut aller. */
  function diffMark(m: Scene['differential_inserts'][number]): Mark {
    if (move?.active) {
      if (move.what.t !== 'differential' || !diffAllowed(move.what.id, m)) return 'hidden';
      const d = move.drop;
      return d?.t === 'differential' && d.parent === m.parent && d.at === m.at && !d.stay ? 'target' : 'shown';
    }
    if (drag?.active || popover || m.end) return 'hidden';
    return [hover, selected].some((x) => {
      if (!x || !doc) return false;
      if (x.t === 'meter') return m.parent === null && m.board === doc.boards[0]?.id;
      if (x.t === 'board') return m.parent === null && m.board === x.id;
      if (x.t !== 'differential') return false;
      const d = doc.differentials.find((y) => y.id === x.id);
      if (!d) return false;
      return (d.parent === null ? m.parent === null && m.board === d.board : m.parent === d.parent) || m.parent === d.id;
    }) ? 'shown' : 'hidden';
  }
  /** Où un différentiel peut aller : dans son tableau, jamais sous lui-même ni sous ce qu'il porte, trois niveaux au plus avec ce qu'il porte. */
  function diffAllowed(id: number, m: Scene['differential_inserts'][number]) {
    const d = doc?.differentials.find((x) => x.id === id);
    if (!d || m.board !== d.board) return false;
    return m.parent === null || (m.parent !== id && !diffUnder(m.parent, id) && diffDepth(m.parent) + 1 + diffLevelsBelow(id) <= MAX_DIFF_DEPTH);
  }
  async function insertDifferential(m: Scene['differential_inserts'][number]) {
    if (!doc || swallowClick) return;
    popover = null;
    const before = new Set(doc.differentials.map((d) => d.id));
    if (await run({ type: 'insert_differential', parent: m.parent, board: m.board, at: m.at })) {
      const added = view!.document.differentials.find((d) => !before.has(d.id));
      if (added) { selected = { t: 'differential', id: added.id }; flashOn(selected); }
    }
  }
  function circuitInsertLabel(holder: number, at: number) {
    const list = holderCircuits(holder);
    const [a, b] = [list[at - 1], list[at]];
    if (a && b) return t('add.circuitBetween', { a: letterOf(a.id), b: letterOf(b.id) });
    if (b) return t('add.circuitBefore', { letter: letterOf(b.id) });
    if (a) return t('add.circuitAfter', { letter: letterOf(a.id) });
    return t('add.circuit');
  }
  /** Un nouveau circuit à cette place du rail, choisi pour qu'on y ajoute aussitôt ses points. */
  async function insertCircuit(holder: number, at: number) {
    if (!doc || swallowClick) return;
    popover = null;
    const before = new Set(doc.circuits.map((c) => c.id));
    if (await run({ type: 'insert_circuit', differential: holder, at })) {
      const added = view!.document.circuits.find((c) => !before.has(c.id));
      if (added) { selected = { t: 'circuit', id: added.id }; flashOn(selected); }
    }
  }
  /** La branche d'un repère posé sur le schéma : en le survolant, c'est elle qui est survolée. Ses repères restent
   * donc visibles, et une autre branche ne garde pas son bouton ouvert. */
  const holderBranch = (holder: number): Target => ({ t: isBoard(holder) ? 'board' : 'differential', id: holder });
  const diffBranch = (m: Scene['differential_inserts'][number]): Target =>
    m.parent !== null ? { t: 'differential', id: m.parent } : m.board === doc?.boards[0]?.id ? { t: 'meter', id: 0 } : { t: 'board', id: m.board };
  function hoverBranch(target: Target | null) {
    if (pan || camGesturing || move?.active || drag?.active) return;
    clearTimeout(hoverTimer);
    if (target) hover = target;
    else hoverTimer = setTimeout(() => (hover = null), 300);
  }

  // Clic dans la bibliothèque : ajoute à l'endroit sélectionné s'il convient, sinon explique où le symbole se branche.
  function pick(key: string) {
    if (swallowClick) return;
    const target = resolve(selected, key);
    if (target) addTo(target, key); else message = where(key);
  }

  // Cible déplacée stable tant que `move.what` ne change pas : changer `move.drop` ne redessine plus `Unifilaire`.
  const movedTarget = $derived.by(() => (move?.active ? move.what : null));
  const moveCarries = $derived(movedTarget ? carries(movedTarget) : false);

  // --- la carte du glisser (docs/04-ux.md, « Mouvement », glisser-déposer) : ce qu'on tient, et si le lâcher serait
  // accepté. Des valeurs simples : la carte ne se redessine pas à chaque mouvement du pointeur.
  /** Le dessin de ce qu'on tient : le symbole glissé ; pour une dérivation, celui de son premier élément. */
  const heldDrawing = $derived.by(() => {
    if (drag?.active) return symbolSvg(drag.key);
    if (!movedTarget) return '';
    if (movedTarget.t === 'circuit' || movedTarget.t === 'differential') return symbolSvg(movedTarget.t);
    const p = movedTarget.t === 'branch' ? findBranch(movedTarget.id)?.b.items[0] : findItem(movedTarget.id)?.p;
    return p ? symbolSvg(p.kind) : '';
  });
  const heldLabel = $derived(drag?.active ? t('kind.' + drag.key) : move?.active && move.many ? t('move.many', { n: pickedRun(move.many).length }) : move?.active ? (moveCarries && !move.copy ? t('move.withControlled', { name: moveLabel }) : moveLabel) : '');
  const holding = $derived(!!drag?.active || !!move?.active);
  const held = $derived(holding ? { drawing: heldDrawing, label: heldLabel } : null);
  /** Le lâcher changerait quelque chose : une cible pour le symbole glissé, une autre place pour l'élément déplacé. */
  const heldOk = $derived(drag?.active ? drag.ok : move?.active ? !!move.drop && (!move.drop.stay || move.copy) : false);
  const heldAdds = $derived(!!drag?.active || (!!move?.active && move.copy));
  /** L'élément tenu, en fantôme à l'endroit où il tomberait : la place vient du repère visé (`ghost`), ses symboles de
   * son type (`Scene.stands`), tous deux calculés par le cœur. Pour un élément d'une dérivation ou une dérivation ; un
   * circuit, un différentiel ou un appareil de tableau n'ont que leur repère. Un élément qu'on déplace garde le dessin
   * d'un élément neuf de son type (une prise double y paraît simple). */
  const phantom = $derived.by(() => {
    if (!view) return null;
    const s = view.scene;
    const item = (branch: number, at?: number) => s.item_inserts.find((m) => m.branch === branch && (at === undefined ? m.end : m.at === at))?.ghost;
    const line = (circuit: number, at?: number) => s.inserts.find((m) => m.circuit === circuit && (at === undefined ? m.end : m.at === at))?.ghost;
    let kind: string | undefined, ghost: Scene['inserts'][number]['ghost'] | undefined;
    if (drag?.active) {
      if (!drag.over || !isPointKind(drag.key)) return null;
      kind = baseKind(drag.key);
      ghost = drag.over.t === 'branch' ? item(drag.over.id, drag.at) : drag.over.t === 'circuit' ? line(drag.over.id, drag.at) : undefined;
    } else if (move?.active && move.drop && !move.many && (!move.drop.stay || move.copy)) {
      const d = move.drop, w = move.what;
      kind = w.t === 'point' ? findItem(w.id)?.p.kind : w.t === 'branch' ? findBranch(w.id)?.b.items[0]?.kind : undefined;
      ghost = d.t === 'item' ? item(d.branch, d.at) : d.t === 'detach' || d.t === 'branch' ? line(d.circuit, d.at) : undefined;
    }
    const stand = kind ? s.stands.find((x) => x.kind === kind) : undefined;
    return ghost && stand ? { x: ghost.x, y: ghost.y, lines: ghost.lines ?? [], symbols: stand.symbols } : null;
  });
  /** Où un élément est dessiné à l'écran : sa zone du schéma (donnée par le cœur), vue par la caméra vers laquelle on
   * va. `null` s'il n'est pas dans la partie visible. */
  function screenBox(target: Target): Box | null {
    const hit = view?.scene.hits.find((h) => h.target.t === target.t && h.target.id === target.id);
    const c = camGoal ?? cam;
    if (!hit || !c || !vpRect) return null;
    const z = uiZoom(), k = c.k * z;
    const box = { x: vpRect.left + c.x * z + hit.x * k, y: vpRect.top + c.y * z + hit.y * k, w: hit.w * k, h: hit.h * k };
    return insideViewport(box.x + box.w / 2, box.y + box.h / 2) ? box : null;
  }
  /** Fin d'un glisser qui change le projet. Pendant que le cœur répond, la carte reste où on l'a lâchée ; elle rejoint
   * ensuite l'élément arrivé, à la place que le cœur lui donne, puis l'éclair, plus court. Si rien n'est arrivé
   * (commande refusée), elle retourne d'où elle vient (`back`). */
  async function settle(action: () => Promise<unknown>, back: () => Box | null) {
    landing = true;
    landed = null;
    let failed = true;
    try { await action(); failed = false; } finally { landing = false; if (failed) { flyKey = null; card?.hide(); } }
    const target = landed;
    landed = null;
    // La vue a pu partir vers l'élément (« Tout voir », volet ouvert) : on vise là où il sera.
    await tick();
    const done = () => { flyKey = null; if (target) flashOn(target, true); };
    if (card) card.land(target ? screenBox(target) : back(), done); else done();
  }

  let pointerRaf = 0;
  let pendingPointer: { x: number; y: number } | null = null;
  function queuePointer(e: PointerEvent) {
    if (!vpRect || e.pointerType === 'touch' || pan || camGesturing || move?.active || drag?.active) return;
    const z = uiZoom();
    pendingPointer = { x: (e.clientX - vpRect.left) / z, y: (e.clientY - vpRect.top) / z };
    if (!pointerRaf) {
      pointerRaf = requestAnimationFrame(() => {
        pointerRaf = 0;
        pointer = pendingPointer;
      });
    }
  }
  function clearPointer() {
    if (pointerRaf) { cancelAnimationFrame(pointerRaf); pointerRaf = 0; }
    pendingPointer = null;
    pointer = null;
  }

  function insideViewport(x: number, y: number): boolean {
    if (!vpRect) return false;
    return x >= vpRect.left && x <= vpRect.left + roomW() * uiZoom() && y >= vpRect.top && y <= vpRect.bottom;
  }

  /** Hit-test géométrique sur `scene.hits` (et `scene.plus` hors déplacement d'élément) sans `elementFromPoint`,
   * afin d'éviter tout recalcul synchrone de style/mise en page pendant un glisser. */
  function targetAt(x: number, y: number): Target | null {
    if (!view || !cam || !vpRect || !insideViewport(x, y)) return null;
    if (!move?.active) {
      const z = uiZoom(), lx = (x - vpRect.left) / z, ly = (y - vpRect.top) / z;
      const plus = view.scene.plus;
      for (let i = plus.length - 1; i >= 0; i--) {
        const p = plus[i];
        const dx = cam.x + p.x * cam.k - lx, dy = cam.y + p.y * cam.k - ly;
        if (dx * dx + dy * dy <= 400) return p.target;
      }
    }
    const s = scenePoint(x, y, vpRect, cam, uiZoom());
    const hits = view.scene.hits;
    for (let i = hits.length - 1; i >= 0; i--) {
      const h = hits[i];
      if (s.x >= h.x && s.x <= h.x + h.w && s.y >= h.y && s.y <= h.y + h.h) return h.target;
    }
    return null;
  }

  // --- vue : zoom et déplacement
  const reducedMotion = () => window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  const WHEEL_COMMIT_MS = 110;
  function clearWheelTimers() {
    if (wheelRaf) { cancelAnimationFrame(wheelRaf); wheelRaf = 0; }
    clearTimeout(wheelCommitTimer);
    wheelCommitTimer = undefined;
    pendingWheel = null;
  }
  /** Applique immédiatement une caméra sur `.sheet` pendant un geste continu : Svelte ne met à jour que la mini-carte. */
  function applyLiveCam(next: Camera) {
    liveCam = next;
    miniCam = next;
    if (!camGesturing) camGesturing = true;
    if (sheetEl) sheetEl.style.transform = `translate3d(${next.x}px, ${next.y}px, 0) scale(${next.k})`;
  }
  /** Reporte la caméra gestuelle dans l'état réactif `cam` (dessin, grille, mini-carte et boutons `+` synchronisés). */
  function commitLiveCam() {
    clearWheelTimers();
    if (liveCam) {
      const next = liveCam;
      liveCam = null;
      cam = next;
    }
    miniCam = null;
    if (camGesturing) camGesturing = false;
  }
  /** Va vers une vue : en glissant doucement, sauf pour un geste direct ou si le système limite les animations. */
  function moveTo(next: { x: number; y: number; k: number }, animate = true) {
    commitLiveCam();
    cancelAnimationFrame(camAnim);
    if (!cam || !animate || reducedMotion()) { cam = next; camGoal = null; return; }
    camGoal = next;
    const from = cam, t0 = performance.now(), duration = 240;
    const frame = (now: number) => {
      const p = Math.min(1, (now - t0) / duration), e = 1 - (1 - p) ** 3;
      cam = { x: from.x + (next.x - from.x) * e, y: from.y + (next.y - from.y) * e, k: from.k + (next.k - from.k) * e };
      if (p < 1) camAnim = requestAnimationFrame(frame); else camGoal = null;
    };
    camAnim = requestAnimationFrame(frame);
  }
  /** Un geste de l'utilisateur (molette, glisser, zoom) : la vue est désormais la sienne. */
  function takeView() { cancelAnimationFrame(camAnim); camGoal = null; autoFit = false; }
  /** Largeur visible du schéma : le volet de réglages, qui flotte dessus, en cache la droite. La bibliothèque est une
   * colonne à côté du schéma (22 novembre 2026) : elle ne cache rien. */
  /** Le menu d'ajout, large comme la fiche, demande la même place. */
  const roomW = () => Math.max(0, (vpRect ? vpRect.width / uiZoom() : viewport?.clientWidth ?? 0) - (panelOpen || popover ? PANEL_W : 0));
  const roomH = () => (vpRect ? vpRect.height / uiZoom() : viewport?.clientHeight ?? 0);
  const currentMinZoom = () => view && viewport
    ? minZoom(view.scene, { width: roomW(), height: roomH() }, FIT_PAD)
    : 0.25;
  const currentZoom = () => liveCam?.k ?? camGoal?.k ?? cam?.k ?? 1;
  const boundedCamera = (camera: Camera) => view && viewport
    ? clampCamera(camera, view.scene, { width: roomW(), height: roomH() })
    : camera;
  /** « Tout voir ». */
  function fit(animate = true) {
    if (!viewport || !view) return;
    const { width: w, height: h } = view.scene;
    const W = roomW(), H = roomH();
    autoFit = 'all';
    moveTo(fitCamera({ width: w, height: h }, { width: W, height: H }, FIT_MAX, FIT_PAD), animate);
  }
  /** La vue de départ : tout le schéma s'il reste lisible, sinon le compteur et ce qui l'entoure. */
  const startCamera = () => {
    const meter = view!.scene.hits.find((h) => h.target.t === 'meter');
    return openCamera(view!.scene, { width: roomW(), height: roomH() }, FIT_MAX, FIT_PAD, meter ? { x: meter.x + meter.w / 2, y: meter.y + meter.h / 2 } : { x: 0, y: 0 });
  };
  /** Recadre tout seul, dans le mode en cours. */
  function refit(animate = true) {
    if (!viewport || !view) return;
    if (autoFit === 'all') fit(animate); else moveTo(startCamera(), animate);
  }
  /** Le schéma a grandi. S'il ne tient plus à une taille lisible, la vue reste où elle est : on ne quitte pas ce qu'on dessine. */
  function follow() {
    if (!viewport || !view) return;
    if (autoFit === 'read' && fitCamera(view.scene, { width: roomW(), height: roomH() }, FIT_MAX, FIT_PAD).k < ZOOM_READ) autoFit = false;
    else refit();
  }
  /** Zoome autour du milieu de la partie visible. */
  function zoomAt(factor: number, animate = false) {
    if (!viewport || !cam) return;
    commitLiveCam();
    const base = camGoal ?? cam;
    takeView();
    moveTo(boundedCamera(zoomCameraAt(base, factor, roomW() / 2, roomH() / 2, currentMinZoom(), ZOOM_MAX)), animate);
  }
  /** Amène un élément dans la partie visible (hors du volet de réglages), sans changer le zoom. */
  function ensureVisible(target: Target) {
    if (!viewport || !view || !cam) return;
    const hit = view.scene.hits.find((h) => h.target.t === target.t && h.target.id === target.id);
    if (!hit) return;
    const c = camGoal ?? cam, m = 24, W = roomW(), H = viewport.clientHeight;
    const x1 = c.x + hit.x * c.k, y1 = c.y + hit.y * c.k, y2 = y1 + hit.h * c.k;
    // Un circuit, l'une de ses dérivations ou l'un de ses éléments : son bouton « Ajouter… », qui s'ouvre vers la droite,
    // reste visible aussi.
    const circuit = circuitOfTarget(target);
    const slot = circuit === undefined ? undefined : view.scene.plus.find((p) => p.target.t === 'circuit' && p.target.id === circuit);
    const x2 = Math.max(x1 + hit.w * c.k, slot ? c.x + slot.x * c.k + 190 : 0);
    let dx = 0, dy = 0;
    if (x2 > W - m) dx = W - m - x2;
    if (x1 + dx < m) dx = m - x1;
    if (y2 > H - m) dy = H - m - y2;
    if (y1 + dy < m) dy = m - y1;
    if (!dx && !dy) return;
    autoFit = false;
    moveTo(boundedCamera({ ...c, x: c.x + dx, y: c.y + dy }));
  }
  // À l'arrivée sur le schéma (depuis le plan ou une autre étape), la vue de départ, puis l'élément choisi ramené à la vue.
  $effect(() => { if (viewport && view && view.scene.width > 0 && !cam) { refit(false); untrack(() => { if (selected) ensureVisible(selected); }); } });
  // Le schéma change de taille (ajout, suppression) : « Tout voir » de nouveau, si la vue n'a pas été prise en main.
  let sceneSize = '';
  $effect(() => {
    const size = view && view.scene.width > 0 ? `${view.scene.width}x${view.scene.height}` : '';
    if (size === sceneSize) return;
    const first = !sceneSize;
    sceneSize = size;
    if (!first && size) untrack(() => { if (autoFit && cam) follow(); });
  });
  // La zone du schéma change de taille (fenêtre, bibliothèque repliée ou dépliée) : on recadre, ou on garde le centre.
  $effect(() => {
    const el = viewport;
    if (!el) return;
    let w = el.clientWidth;
    const ro = new ResizeObserver(() => {
      vpRect = el.getBoundingClientRect();
      const dw = el.clientWidth - w;
      w = el.clientWidth;
      untrack(() => { if (!cam) return; if (autoFit) refit(false); else if (dw) cam = boundedCamera({ ...cam, x: cam.x + dw / 2 }); });
    });
    ro.observe(el);
    return () => ro.disconnect();
  });
  // L'élément choisi ne reste pas caché sous le volet de réglages ou le menu d'ajout.
  const beside = $derived(panelOpen || !!popover);
  $effect(() => { const s = selected; if (s && beside) untrack(() => ensureVisible(s)); });
  // La caméra du schéma reste mémorisée tant que le projet est ouvert ; seuls les gestes passagers s'effacent.
  $effect(() => { if (step !== 'installation') { commitLiveCam(); popover = null; drag = null; move = null; notice = null; flyKey = null; } });
  $effect(() => {
    // La molette doit pouvoir empêcher le défilement de la page : écouteur non passif.
    // Les deltas sont additionnés et appliqués une fois par image (`requestAnimationFrame`) sur `.sheet` ;
    // la caméra réactive est reportée une fois le geste arrêté.
    const el = viewport; if (!el) return;
    const flushWheel = () => {
      wheelRaf = 0;
      const w = pendingWheel;
      pendingWheel = null;
      if (!w || !cam) return;
      takeView();
      const z = uiZoom();
      let next = liveCam ?? cam;
      if (w.dx || w.dy) next = boundedCamera({ ...next, x: next.x - w.dx / z, y: next.y - w.dy / z });
      if (w.zoomLog) {
        const r = vpRect ?? el.getBoundingClientRect();
        const px = (w.cx - r.left) / z, py = (w.cy - r.top) / z;
        next = boundedCamera(zoomCameraAt(next, Math.exp(w.zoomLog), px, py, currentMinZoom(), ZOOM_MAX));
      }
      applyLiveCam(next);
      clearTimeout(wheelCommitTimer);
      wheelCommitTimer = setTimeout(commitLiveCam, WHEEL_COMMIT_MS);
    };
    const onwheel = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      if (popover) popover = null;
      if (ctx) ctx = null;
      if (!pendingWheel) pendingWheel = { dx: 0, dy: 0, zoomLog: 0, cx: e.clientX, cy: e.clientY };
      if (e.ctrlKey || e.metaKey) {
        const k = (liveCam ?? cam).k;
        const speed = zoomSpeed(k, currentMinZoom());
        pendingWheel.zoomLog += -e.deltaY * 0.002 * speed;
        pendingWheel.cx = e.clientX;
        pendingWheel.cy = e.clientY;
      } else {
        pendingWheel.dx += e.shiftKey ? e.deltaY : e.deltaX;
        pendingWheel.dy += e.shiftKey ? 0 : e.deltaY;
      }
      if (!wheelRaf) wheelRaf = requestAnimationFrame(flushWheel);
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => { el.removeEventListener('wheel', onwheel); clearWheelTimers(); };
  });

  function viewportDown(e: PointerEvent) {
    if (!cam) return;
    const onElement = (e.target as Element).closest('[data-t], .first, .toast, .remind');
    // Ctrl (Cmd sur Mac) + clic choisit plusieurs éléments (15 décembre 2026) : il ne déplace plus la vue.
    if (e.button === 1 || (e.button === 0 && (spaceHeld || !onElement))) {
      commitLiveCam();
      pan = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false, pointerId: e.pointerId };
      try { viewport?.setPointerCapture(e.pointerId); } catch {}
      e.preventDefault();
      return;
    }
    // Un différentiel, un circuit, une dérivation ou un élément du schéma se déplace en le glissant ; Alt + glisser dépose une copie.
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    const kind = hit?.dataset.t;
    if (e.button === 0 && hit && !trial && (kind === 'circuit' || kind === 'branch' || kind === 'point' || kind === 'differential')) {
      const target: Target = { t: kind, id: Number(hit.dataset.id) };
      // Un des éléments choisis ensemble emmène tout le lot ; un lot ne se copie pas.
      const many = kind === 'point' && picked.length > 1 && picked.includes(target.id) ? [...picked] : null;
      const copy = !many && e.altKey && canCopyTarget(target);
      movePos = { x: e.clientX, y: e.clientY };
      move = { what: target, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, copy, drop: null, many };
      commitLiveCam();
      e.preventDefault(); // pas de sélection de texte pendant le geste
      return;
    }
    commitLiveCam();
  }

  // --- glisser : où tombe un élément ou une dérivation, où se range un circuit. Seulement le choix du repère le plus
  // proche parmi ceux que le cœur a placés ; aucune position n'est calculée ici.
  const toScene = (cx: number, cy: number) => (cam && vpRect ? scenePoint(cx, cy, vpRect, cam, uiZoom()) : null);
  /** Une place dans les circuits : entre deux éléments d'une dérivation (`item`), ou entre deux dérivations (`line`). */
  type Place = { t: 'item'; branch: number; at: number } | { t: 'line'; circuit: number; at: number };
  /** Le repère le plus proche du pointeur : sur la dérivation survolée (ou celle de l'élément survolé), dans le circuit
   * survolé, sinon le plus proche à moins de 60 px. `items` faux : seulement entre deux dérivations (une dérivation glissée). */
  function placeAt(cx: number, cy: number, under: Target | null, items = true): Place | null {
    const s = toScene(cx, cy);
    if (!s || !view || !cam) return null;
    const branch = under?.t === 'branch' ? under.id : under?.t === 'point' ? findItem(under.id)?.b.id : undefined;
    const circuit = under?.t === 'circuit' ? under.id : branch !== undefined && !items ? findBranch(branch)?.c.id : undefined;
    const marks: { x: number; y: number; place: Place }[] = [];
    if (items && branch !== undefined) {
      for (const m of view.scene.item_inserts) if (m.branch === branch) marks.push({ x: m.x, y: m.y, place: { t: 'item', branch: m.branch, at: m.at } });
    } else {
      for (const m of view.scene.inserts) if (circuit === undefined || m.circuit === circuit) marks.push({ x: m.x, y: m.y, place: { t: 'line', circuit: m.circuit, at: m.at } });
      if (items && circuit === undefined) for (const m of view.scene.item_inserts) marks.push({ x: m.x, y: m.y, place: { t: 'item', branch: m.branch, at: m.at } });
    }
    let best: Place | null = null, dist = Infinity;
    for (const m of marks) {
      const d = Math.hypot(m.x - s.x, m.y - s.y);
      if (d < dist) { best = m.place; dist = d; }
    }
    // Sur une dérivation ou un circuit survolé, toujours une place ; ailleurs, seulement tout près d'un repère.
    return best && (branch !== undefined || circuit !== undefined || dist * cam.k <= 60) ? best : null;
  }
  /** La place d'un circuit glissé, dans son tableau (ou tout tableau lors d'un Alt + glisser). */
  function circuitDrop(cx: number, cy: number, circuit: number, anyBoard = false): { holder: number; at: number } | null {
    const s = toScene(cx, cy);
    const c = doc?.circuits.find((x) => x.id === circuit);
    if (!s || !view || !cam || !c) return null;
    const board = holderBoard(c.differential);
    const under = targetAt(cx, cy);
    const underId = circuitOfTarget(under);
    const underCircuit = underId === undefined ? undefined : doc!.circuits.find((x) => x.id === underId);
    const holder = underCircuit?.differential ?? (under?.t === 'differential' || under?.t === 'board' ? under.id : undefined);
    const mine = anyBoard ? view.scene.circuit_inserts : view.scene.circuit_inserts.filter((m) => m.board === board);
    const pool = mine.filter((m) => m.holder === holder);
    let best: Scene['circuit_inserts'][number] | null = null, dist = Infinity;
    for (const m of pool.length ? pool : mine) {
      const d = pool.length ? Math.abs(m.x - s.x) : Math.hypot(m.x - s.x, m.y - s.y);
      if (d < dist) { best = m; dist = d; }
    }
    if (!best || (!pool.length && dist * cam.k > 80)) return null;
    return { holder: best.holder, at: best.at };
  }
  /** La place d'un différentiel glissé : le repère permis le plus proche, à moins de 120 px. */
  function diffDrop(cx: number, cy: number, id: number): Drop | null {
    const s = toScene(cx, cy);
    if (!s || !view || !cam) return null;
    let best: Scene['differential_inserts'][number] | null = null, dist = Infinity;
    for (const m of view.scene.differential_inserts) {
      if (!diffAllowed(id, m)) continue;
      const d = Math.hypot(m.x - s.x, m.y - s.y);
      if (d < dist) { best = m; dist = d; }
    }
    if (!best || dist * cam.k > 120) return null;
    const i = diffSiblings(best).findIndex((x) => x.id === id);
    return { t: 'differential', parent: best.parent, at: best.at, stay: i >= 0 && (best.at === i || best.at === i + 1) };
  }
  function moveDrop(what: Target, cx: number, cy: number, copying = false, many: number[] | null = null): Drop | null {
    if (many) return manyDrop(many, cx, cy);
    if (what.t === 'differential') return diffDrop(cx, cy, what.id);
    if (what.t === 'circuit') {
      const d = circuitDrop(cx, cy, what.id, copying);
      if (!d) return null;
      const i = holderCircuits(d.holder).findIndex((x) => x.id === what.id);
      return { t: 'circuit', ...d, stay: i >= 0 && (d.at === i || d.at === i + 1) };
    }
    if (what.t === 'branch') {
      const d = placeAt(cx, cy, targetAt(cx, cy), false);
      const f = findBranch(what.id);
      if (!d || d.t !== 'line' || !f) return null;
      return { t: 'branch', circuit: d.circuit, at: d.at, stay: f.c.id === d.circuit && (d.at === f.j || d.at === f.j + 1) };
    }
    const d = placeAt(cx, cy, targetAt(cx, cy));
    const f = findItem(what.id);
    if (!d || !f) return null;
    // Une commande part avec son groupe : lâchée dans son propre groupe, ou seule sur sa dérivation juste à côté, rien ne bouge.
    const g = groupSpan(what.id);
    if (g) {
      if (d.t === 'item') return { t: 'item', branch: d.branch, at: d.at, stay: f.b.id === d.branch && d.at >= g.start && d.at <= g.end };
      return { t: 'detach', circuit: d.circuit, at: d.at, stay: g.start === 0 && g.end === f.b.items.length && f.c.id === d.circuit && (d.at === f.j || d.at === f.j + 1) };
    }
    if (d.t === 'item') return { t: 'item', branch: d.branch, at: d.at, stay: f.b.id === d.branch && (d.at === f.i || d.at === f.i + 1) };
    // Seul sur sa dérivation, il ne bouge pas s'il est lâché juste avant ou juste après elle.
    return { t: 'detach', circuit: d.circuit, at: d.at, stay: f.b.items.length === 1 && f.c.id === d.circuit && (d.at === f.j || d.at === f.j + 1) };
  }
  /** Ce qu'emportent les éléments choisis ensemble : chacun, une commande avec son groupe (`groupSpan`), chacun une
   * fois ; le même calcul que le cœur (`picked_runs`). */
  function pickedRun(points: number[]): number[] {
    const take = new Set<number>();
    for (const id of points) {
      const g = groupSpan(id);
      if (g) for (const p of g.f.b.items.slice(g.start, g.end)) take.add(p.id);
      else if (findItem(id)) take.add(id);
    }
    // L'ordre du document suffit ici : seul compte celui des éléments d'une même dérivation.
    const out: number[] = [];
    for (const c of doc?.circuits ?? []) for (const b of c.branches) for (const p of b.items) if (take.has(p.id)) out.push(p.id);
    return out;
  }
  /** La place des éléments choisis ensemble : sur une dérivation, ou une nouvelle dérivation. `stay` : ils s'y
   * suivent déjà, sur cette dérivation, autour de ce repère. */
  function manyDrop(points: number[], cx: number, cy: number): Drop | null {
    const d = placeAt(cx, cy, targetAt(cx, cy));
    if (!d) return null;
    const run = pickedRun(points);
    const first = run.length ? findItem(run[0]) : null;
    const together = !!first && run.every((id, k) => first.b.items[first.i + k]?.id === id);
    if (d.t === 'item') return { t: 'item', branch: d.branch, at: d.at, stay: together && first!.b.id === d.branch && d.at >= first!.i && d.at <= first!.i + run.length };
    const whole = together && first!.i === 0 && first!.b.items.length === run.length;
    return { t: 'detach', circuit: d.circuit, at: d.at, stay: whole && first!.c.id === d.circuit && (d.at === first!.j || d.at === first!.j + 1) };
  }
  /** Déplace les éléments choisis ensemble en une étape (`move_items`, `detach_items`) et le dit. */
  async function applyMoveMany(points: number[], drop: Drop) {
    if (drop.stay || (drop.t !== 'item' && drop.t !== 'detach')) return;
    const n = pickedRun(points).length;
    const command: Command = drop.t === 'item'
      ? { type: 'move_items', points, branch: drop.branch, at: drop.at }
      : { type: 'detach_items', points, circuit: drop.circuit, at: drop.at };
    if (!(await run(command))) return;
    const lead = selected;
    if (lead) { flashOn(lead); await tick(); ensureVisible(lead); }
    say(t('notice.manyMoved', { n }));
  }
  /** Ctrl ou Cmd + clic : ajoute l'élément au choix, ou l'en retire. Autre chose qu'un élément se choisit seul. */
  function togglePick(target: Target) {
    if (target.t !== 'point') { picked = []; selected = target; return; }
    const now = picked.length ? picked : selected?.t === 'point' ? [selected.id] : [];
    const next = now.includes(target.id) ? now.filter((id) => id !== target.id) : [...now, target.id];
    picked = next.length > 1 ? next : [];
    selected = next.length ? { t: 'point', id: next.includes(target.id) ? target.id : next[next.length - 1] } : null;
  }
  // Le choix multiple ne vaut que sur le schéma, tant que l'un de ses éléments est l'élément choisi ; un élément
  // supprimé en sort.
  $effect(() => {
    const s = selected, d = doc, here = screen === 'project' && step === 'installation' && instView === 'schema';
    untrack(() => {
      if (!picked.length) return;
      const live = d && here ? picked.filter((id) => findItem(id)) : [];
      if (s?.t !== 'point' || !live.includes(s.id) || live.length < 2) picked = [];
      else if (live.length !== picked.length) picked = live;
    });
  });
  const pickedSet = $derived(picked.length > 1 ? new Set(picked) : null);
  /** La fiche du choix multiple : chaque élément, avec son circuit et sa dérivation. */
  const pickedItems = $derived.by(() => {
    if (picked.length < 2 || !doc) return null;
    return picked.flatMap((id) => {
      const f = findItem(id);
      return f ? [{ id, name: itemName(f.p), where: `${t('circuit.title', { letter: letterOf(f.c.id) })} · ${t('detail.branchNum', { n: f.j + 1 })}` }] : [];
    });
  });
  const say = (text: string) => {
    clearTimeout(noticeTimer);
    notice = { text, n: (notice?.n ?? 0) + 1 };
    noticeTimer = setTimeout(() => (notice = null), NOTICE_MS);
  };
  /** Déplace un élément, une dérivation, un circuit ou un différentiel (glisser, boutons du volet) et dit son nouveau
   * repère s'il a changé. `group` : une commande glissée emporte ses commandes en série et ce qu'elle commande
   * (`move_group`, `detach_group`) ; les boutons « Avant / Après » et Alt + flèches la déplacent seule. */
  async function applyMove(what: Target, drop: Drop, group = false) {
    if (drop.stay) return;
    const carried = group && carries(what);
    const name = () => {
      if (what.t === 'circuit') return letterOf(what.id);
      if (what.t === 'branch') { const b = findBranch(what.id)?.b; return b ? t('branch.title', { labels: branchLabels(b) }).trim() : ''; }
      const p = findItem(what.id)?.p;
      return p ? itemName(p) : '';
    };
    const before = name();
    const letters = JSON.stringify(view?.labels.circuits);
    const command: Command =
      drop.t === 'differential' ? { type: 'move_differential', differential: what.id, parent: drop.parent, at: drop.at }
      : drop.t === 'circuit' ? { type: 'move_circuit', circuit: what.id, holder: drop.holder, at: drop.at }
      : drop.t === 'branch' ? { type: 'move_branch', branch: what.id, circuit: drop.circuit, at: drop.at }
      : drop.t === 'item' ? { type: group ? 'move_group' : 'move_item', point: what.id, branch: drop.branch, at: drop.at }
      : { type: group ? 'detach_group' : 'detach_item', point: what.id, circuit: drop.circuit, at: drop.at };
    if (!(await run(command))) return;
    selected = what;
    flashOn(what);
    // Il a pu changer de place sur le schéma : la vue le suit, en glissant (sauf si le système limite les animations).
    await tick();
    ensureVisible(what);
    if (drop.t === 'differential') { say(t(JSON.stringify(view?.labels.circuits) !== letters ? 'notice.diffMovedLetters' : 'notice.diffMoved')); return; }
    const after = name();
    say(carried ? t('notice.groupMoved', { name: after }) : after !== before ? t('notice.movedAs', { before, after }) : t('notice.moved', { label: after }));
  }
  /** Copie d'un circuit, posée juste après lui. */
  async function duplicate(circuit: number) {
    if (!doc) return;
    const before = new Set(doc.circuits.map((c) => c.id));
    if (await run({ type: 'duplicate_circuit', circuit })) {
      const added = view!.document.circuits.find((c) => !before.has(c.id));
      if (added) {
        selected = { t: 'circuit', id: added.id };
        flashOn(selected);
        say(t(added.branches.length ? 'notice.duplicated' : 'notice.duplicatedEmpty', { letter: letterOf(added.id), from: letterOf(circuit) }));
      }
    }
  }
  /** Copie d'une dérivation, posée juste après elle, et choisie. */
  async function duplicateBranch(branch: number) {
    const f = findBranch(branch);
    if (!f || !(await run({ type: 'duplicate_branch', branch }))) return;
    const copy = view!.document.circuits.find((c) => c.id === f.c.id)?.branches[f.j + 1];
    if (copy) { selected = { t: 'branch', id: copy.id }; flashOn(selected); }
    say(t('notice.branchDuplicated'));
  }
  /** Un élément part seul sur une nouvelle dérivation, juste après la sienne. */
  async function detach(point: number) {
    const f = findItem(point);
    if (!f || !(await run({ type: 'detach_item', point, circuit: f.c.id, at: f.j + 1 }))) return;
    selected = { t: 'point', id: point };
    flashOn(selected);
    say(t('notice.detached'));
  }

  // --- Copier / Couper / Coller (Ctrl + C / X / V, menu contextuel, Alt + glisser) ---
  function canCopyTarget(target: Target | null): boolean {
    if (!target || !doc) return false;
    if (target.t === 'circuit') return !fedBoard(target.id);
    return target.t === 'branch' || target.t === 'point';
  }
  function canPasteOn(target: Target | null): boolean {
    if (!clip || !target || !doc) return false;
    if (clip.t === 'circuit') return target.t === 'circuit' || target.t === 'differential' || target.t === 'board';
    if (clip.t === 'branch') return (target.t === 'circuit' && !fedBoard(target.id)) || target.t === 'branch' || target.t === 'point';
    if (clip.t === 'point') return target.t === 'point' || target.t === 'branch' || (target.t === 'circuit' && !fedBoard(target.id));
    return false;
  }
  function copyTarget(target: Target | null, mode: 'copy' | 'cut') {
    if (!target || !doc || !canCopyTarget(target)) return;
    pastePick = false;
    if (target.t === 'circuit') {
      const c = doc.circuits.find((x) => x.id === target.id);
      if (!c) return;
      const label = t('circuit.title', { letter: letterOf(c.id) });
      clip = { mode, t: 'circuit', sourceId: c.id, docToken, data: structuredClone(c), label };
      say(t(mode === 'cut' ? 'clip.cut' : 'clip.copied', { what: label }));
      return;
    }
    if (target.t === 'branch') {
      const f = findBranch(target.id);
      if (!f) return;
      const label = t('detail.branchHeading', { n: f.j + 1 });
      clip = { mode, t: 'branch', sourceId: f.b.id, docToken, data: structuredClone(f.b), label };
      say(t(mode === 'cut' ? 'clip.cut' : 'clip.copied', { what: label }));
      return;
    }
    if (target.t === 'point') {
      const f = findItem(target.id);
      if (!f) return;
      const label = itemName(f.p);
      clip = { mode, t: 'point', sourceId: f.p.id, docToken, data: structuredClone(f.p), label };
      say(t(mode === 'cut' ? 'clip.cut' : 'clip.copied', { what: label }));
    }
  }
  async function pasteCircuitAt(data: Circuit, holder: number, at: number, isCut: boolean, sourceId?: number) {
    if (!doc) return;
    if (isCut && sourceId !== undefined) {
      const src = doc.circuits.find((c) => c.id === sourceId);
      if (src && holderBoard(src.differential) === holderBoard(holder)) {
        const sib = holderCircuits(src.differential);
        const i = sib.findIndex((c) => c.id === sourceId);
        const stay = src.differential === holder && (at === i || at === i + 1);
        clip = null;
        if (!stay) await applyMove({ t: 'circuit', id: sourceId }, { t: 'circuit', holder, at, stay: false });
        return;
      }
    }
    const before = new Set(doc.circuits.map((c) => c.id));
    if (!(await run({ type: 'paste_circuit', holder, at, circuit: structuredClone(data) }))) return;
    const added = view!.document.circuits.find((c) => !before.has(c.id));
    if (added) {
      selected = { t: 'circuit', id: added.id };
      flashOn(selected);
      await tick();
      ensureVisible(selected);
      const count = added.branches.reduce((n, b) => n + b.items.length, 0);
      say(count > 0
        ? t('clip.pastedCircuitPlan', { letter: letterOf(added.id), n: count })
        : t('clip.pastedCircuit', { letter: letterOf(added.id) }));
    }
    if (isCut) clip = null;
  }
  async function pasteBranchAt(data: Branch, circuitId: number, at: number, isCut: boolean, sourceId?: number) {
    if (!doc || fedBoard(circuitId)) return;
    if (isCut && sourceId !== undefined && findBranch(sourceId)) {
      const f = findBranch(sourceId)!;
      const stay = f.c.id === circuitId && (at === f.j || at === f.j + 1);
      clip = null;
      if (!stay) await applyMove({ t: 'branch', id: sourceId }, { t: 'branch', circuit: circuitId, at, stay: false });
      return;
    }
    const before = new Set(doc.circuits.find((c) => c.id === circuitId)?.branches.map((b) => b.id) ?? []);
    if (!(await run({ type: 'paste_branch', circuit: circuitId, at, branch: structuredClone(data) }))) return;
    const added = view!.document.circuits.find((c) => c.id === circuitId)?.branches.find((b) => !before.has(b.id));
    if (added) {
      selected = { t: 'branch', id: added.id };
      flashOn(selected);
      await tick();
      ensureVisible(selected);
      say(t('clip.pastedBranch', { n: added.items.length }));
    }
    if (isCut) clip = null;
  }
  async function pasteItemAt(data: Point, branchId: number, at: number, isCut: boolean, sourceId?: number) {
    if (!doc) return;
    if (isCut && sourceId !== undefined && findItem(sourceId)) {
      const f = findItem(sourceId)!;
      const stay = f.b.id === branchId && (at === f.i || at === f.i + 1);
      clip = null;
      if (!stay) await applyMove({ t: 'point', id: sourceId }, { t: 'item', branch: branchId, at, stay: false });
      return;
    }
    const before = new Set(findBranch(branchId)?.b.items.map((p) => p.id) ?? []);
    if (!(await run({ type: 'paste_item', branch: branchId, at, point: structuredClone(data) }))) return;
    const added = findBranch(branchId)?.b.items.find((p) => !before.has(p.id));
    if (added) {
      selected = { t: 'point', id: added.id };
      flashOn(selected);
      await tick();
      ensureVisible(selected);
      say(t('clip.pastedItem', { name: itemName(added) }));
    }
    if (isCut) clip = null;
  }
  async function pasteItemAsBranchAt(data: Point, circuitId: number, at: number, isCut: boolean, sourceId?: number) {
    if (!doc || fedBoard(circuitId)) return;
    if (isCut && sourceId !== undefined && findItem(sourceId)) {
      const f = findItem(sourceId)!;
      const stay = f.b.items.length === 1 && f.c.id === circuitId && (at === f.j || at === f.j + 1);
      clip = null;
      if (!stay) await applyMove({ t: 'point', id: sourceId }, { t: 'detach', circuit: circuitId, at, stay: false });
      return;
    }
    const singleBranch: Branch = { id: 0, items: [structuredClone(data)], segment: null, device: null, buttons: 0 };
    const before = new Set(doc.circuits.find((c) => c.id === circuitId)?.branches.map((b) => b.id) ?? []);
    if (!(await run({ type: 'paste_branch', circuit: circuitId, at, branch: singleBranch }))) return;
    const addedBranch = view!.document.circuits.find((c) => c.id === circuitId)?.branches.find((b) => !before.has(b.id));
    const added = addedBranch?.items[0];
    if (added) {
      selected = { t: 'point', id: added.id };
      flashOn(selected);
      await tick();
      ensureVisible(selected);
      say(t('clip.pastedItem', { name: itemName(added) }));
    }
    if (isCut) clip = null;
  }
  async function pasteOnTarget(target: Target | null) {
    if (!clip || !doc) return;
    const isCut = clip.mode === 'cut' && clip.docToken === docToken;
    if (clip.t === 'circuit') {
      if (target?.t === 'circuit') {
        const c = doc.circuits.find((x) => x.id === target.id);
        if (c) {
          const sib = holderCircuits(c.differential);
          const idx = sib.findIndex((x) => x.id === c.id);
          await pasteCircuitAt(clip.data, c.differential, idx + 1, isCut, clip.sourceId);
          return;
        }
      } else if (target?.t === 'differential' || target?.t === 'board') {
        await pasteCircuitAt(clip.data, target.id, holderCircuits(target.id).length, isCut, clip.sourceId);
        return;
      }
    } else if (clip.t === 'branch') {
      if (target?.t === 'branch') {
        const f = findBranch(target.id);
        if (f && !fedBoard(f.c.id)) { await pasteBranchAt(clip.data, f.c.id, f.j + 1, isCut, clip.sourceId); return; }
      } else if (target?.t === 'point') {
        const f = findItem(target.id);
        if (f && !fedBoard(f.c.id)) { await pasteBranchAt(clip.data, f.c.id, f.j + 1, isCut, clip.sourceId); return; }
      } else if (target?.t === 'circuit' && !fedBoard(target.id)) {
        const c = doc.circuits.find((x) => x.id === target.id);
        if (c) { await pasteBranchAt(clip.data, c.id, c.branches.length, isCut, clip.sourceId); return; }
      }
    } else if (clip.t === 'point') {
      if (target?.t === 'point') {
        const f = findItem(target.id);
        if (f) { await pasteItemAt(clip.data, f.b.id, f.i + 1, isCut, clip.sourceId); return; }
      } else if (target?.t === 'branch') {
        const f = findBranch(target.id);
        if (f) { await pasteItemAt(clip.data, f.b.id, f.b.items.length, isCut, clip.sourceId); return; }
      } else if (target?.t === 'circuit' && !fedBoard(target.id)) {
        const c = doc.circuits.find((x) => x.id === target.id);
        if (c) { await pasteItemAsBranchAt(clip.data, c.id, c.branches.length, isCut, clip.sourceId); return; }
      }
    }
    // Aucune cible compatible sélectionnée : on montre les zones bleues « Coller ici » sur le schéma.
    pastePick = true;
    popover = null;
    say(t('clip.pickWhere', { what: clip.label }));
  }
  async function pasteAtPick(where: { t: 'circuit'; holder: number; at: number } | { t: 'line'; circuit: number; at: number } | { t: 'item'; branch: number; at: number }) {
    if (!clip) { pastePick = false; return; }
    const current = clip;
    const isCut = current.mode === 'cut' && current.docToken === docToken;
    pastePick = false;
    if (where.t === 'circuit' && current.t === 'circuit') {
      await pasteCircuitAt(current.data, where.holder, where.at, isCut, current.sourceId);
    } else if (where.t === 'line' && current.t === 'branch') {
      await pasteBranchAt(current.data, where.circuit, where.at, isCut, current.sourceId);
    } else if (where.t === 'line' && current.t === 'point') {
      await pasteItemAsBranchAt(current.data, where.circuit, where.at, isCut, current.sourceId);
    } else if (where.t === 'item' && current.t === 'point') {
      await pasteItemAt(current.data, where.branch, where.at, isCut, current.sourceId);
    }
  }
  async function applyCopyDrop(what: Target, drop: Drop) {
    if (!doc) return;
    if (what.t === 'circuit' && drop.t === 'circuit') {
      const c = doc.circuits.find((x) => x.id === what.id);
      if (c && !fedBoard(c.id)) await pasteCircuitAt(c, drop.holder, drop.at, false);
    } else if (what.t === 'branch' && drop.t === 'branch') {
      const f = findBranch(what.id);
      if (f) await pasteBranchAt(f.b, drop.circuit, drop.at, false);
    } else if (what.t === 'point') {
      const f = findItem(what.id);
      if (!f) return;
      if (drop.t === 'item') await pasteItemAt(f.p, drop.branch, drop.at, false);
      else if (drop.t === 'detach') await pasteItemAsBranchAt(f.p, drop.circuit, drop.at, false);
    }
  }
  /** Monter (-1) ou descendre (+1) l'élément choisi parmi ses voisins : les boutons du volet, Alt + flèche, le menu.
   * Un élément recule (-1) ou avance (+1) sur sa dérivation. */
  function nudgeDrop(target: Target, dir: -1 | 1): Drop | null {
    if (!doc) return null;
    const step = (i: number, n: number) => (i < 0 || i + dir < 0 || i + dir >= n ? null : dir < 0 ? i - 1 : i + 2);
    if (target.t === 'point') {
      const f = findItem(target.id);
      const at = f ? step(f.i, f.b.items.length) : null;
      return f && at !== null ? { t: 'item', branch: f.b.id, at, stay: false } : null;
    }
    if (target.t === 'branch') {
      const f = findBranch(target.id);
      const at = f ? step(f.j, f.c.branches.length) : null;
      return f && at !== null ? { t: 'branch', circuit: f.c.id, at, stay: false } : null;
    }
    if (target.t === 'circuit') {
      const c = doc.circuits.find((x) => x.id === target.id);
      const sib = c ? holderCircuits(c.differential) : [];
      const at = c ? step(sib.findIndex((x) => x.id === c.id), sib.length) : null;
      return c && at !== null ? { t: 'circuit', holder: c.differential, at, stay: false } : null;
    }
    if (target.t === 'differential') {
      const d = doc.differentials.find((x) => x.id === target.id);
      const sib = d ? diffSiblings(d) : [];
      const at = d ? step(sib.findIndex((x) => x.id === d.id), sib.length) : null;
      return d && at !== null ? { t: 'differential', parent: d.parent, at, stay: false } : null;
    }
    return null;
  }
  function nudge(target: Target | null, dir: -1 | 1) {
    const d = target && nudgeDrop(target, dir);
    if (target && d) applyMove(target, d);
  }

  // Clic droit sur un différentiel, un circuit, une dérivation ou un élément : ses actions, à l'endroit du clic. Jamais
  // nécessaire : les mêmes sont dans le volet (docs/04-ux.md).
  let ctx = $state<{ target: Target; x: number; y: number } | null>(null);
  function openContext(e: MouseEvent) {
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    const kind = hit?.dataset.t;
    if (!hit || (kind !== 'circuit' && kind !== 'branch' && kind !== 'point' && kind !== 'differential' && kind !== 'device')) return;
    e.preventDefault();
    const target: Target = { t: kind, id: Number(hit.dataset.id) };
    // Sur l'un des éléments choisis ensemble, le menu vaut pour tout le lot ; ailleurs, l'élément est choisi seul.
    if (!(target.t === 'point' && picked.includes(target.id))) picked = [];
    selected = target;
    popover = null;
    const z = uiZoom();
    ctx = { target, x: Math.min(e.clientX, window.innerWidth - 228 * z) / z, y: Math.min(e.clientY, window.innerHeight - 256 * z) / z };
  }
  /** Ferme le menu, puis agit sur l'élément qu'il visait (lu avant de fermer : le menu fermé ne le connaît plus). */
  function ctxRun(action: (target: Target) => void) {
    const target = ctx?.target;
    ctx = null;
    if (target) action(target);
  }

  function undoNotice() {
    clearTimeout(noticeTimer);
    send({ op: 'undo' });
  }
  function sameDrop(a: Drop | null, b: Drop | null): boolean {
    if (a === b) return true;
    if (!a || !b || a.t !== b.t || a.at !== b.at || a.stay !== b.stay) return false;
    if (a.t === 'item' && b.t === 'item') return a.branch === b.branch;
    if ((a.t === 'detach' || a.t === 'branch') && (b.t === 'detach' || b.t === 'branch')) return a.circuit === b.circuit;
    if (a.t === 'circuit' && b.t === 'circuit') return a.holder === b.holder;
    if (a.t === 'differential' && b.t === 'differential') return a.parent === b.parent;
    return false;
  }
  const sameTarget = (a: Target | null, b: Target | null) => a === b || (!!a && !!b && a.t === b.t && a.id === b.id);

  function flushPointerMove() {
    ptrMoveRaf = 0;
    const pt = pendingPtr;
    pendingPtr = null;
    if (!pt) return;
    if (pan && cam) {
      const dx = pt.x - pan.x, dy = pt.y - pan.y;
      if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
      if (pan.moved) {
        takeView();
        applyLiveCam(boundedCamera({ ...(liveCam ?? cam), x: pan.cx + dx / uiZoom(), y: pan.cy + dy / uiZoom() }));
      }
      return;
    }
    if (move) {
      const active = move.active || Math.hypot(pt.x - move.x0, pt.y - move.y0) >= 6;
      if (active && !move.active) { popover = null; pastePick = false; clearTimeout(hoverTimer); hover = null; }
      movePos = { x: pt.x, y: pt.y };
      card?.move(pt.x, pt.y);
      const nextDrop = active ? moveDrop(move.what, pt.x, pt.y, move.copy, move.many) : null;
      if (active !== move.active || !sameDrop(move.drop, nextDrop)) {
        move = { ...move, x: pt.x, y: pt.y, active, drop: nextDrop };
      }
      if (active) edgeScroll();
      return;
    }
    if (!drag) return;
    const active = drag.active || Math.hypot(pt.x - drag.x0, pt.y - drag.y0) >= 6;
    if (active && !drag.active) popover = null;
    dragPos = { x: pt.x, y: pt.y };
    card?.move(pt.x, pt.y);
    if (active !== drag.active) drag = { ...drag, x: pt.x, y: pt.y, active };
    if (active) { dragTarget(pt.x, pt.y); edgeScroll(); }
  }
  function pointerMove(e: PointerEvent) {
    if (!pan && !move && !drag) return;
    pendingPtr = { x: e.clientX, y: e.clientY };
    if (!ptrMoveRaf) ptrMoveRaf = requestAnimationFrame(flushPointerMove);
  }
  /** Où se brancherait le symbole glissé depuis la bibliothèque, à l'endroit du pointeur. */
  function dragTarget(x = dragPos.x, y = dragPos.y) {
    if (!drag?.active) return;
    // Encore au-dessus de la bibliothèque, à gauche du schéma : rien n'est visé.
    const r = vpRect ?? viewport?.getBoundingClientRect();
    if (r && x < r.left) {
      if (drag.over !== null || drag.at !== undefined || drag.ok) drag = { ...drag, over: null, at: undefined, ok: false };
      return;
    }
    const under = targetAt(x, y);
    let over = resolve(under, drag.key);
    // Un élément lâché sur une dérivation prend la place du repère le plus proche entre ses éléments ; sur un circuit,
    // une nouvelle dérivation à la place du repère le plus proche ; lâché hors de toute zone, celle du repère tout proche.
    let at: number | undefined;
    if (isPointKind(drag.key)) {
      const d = over?.t === 'branch' || over?.t === 'circuit' ? placeAt(x, y, over) : over ? null : placeAt(x, y, null);
      if (d?.t === 'item' && accepts({ t: 'branch', id: d.branch }, drag.key)) { over = { t: 'branch', id: d.branch }; at = d.at; }
      else if (d?.t === 'line') { over = { t: 'circuit', id: d.circuit }; at = d.at; }
    }
    // Ce que ferait le lâcher (`pointerUp`) : sur la cible, sinon à l'endroit par défaut du symbole.
    const ok = !!(over ?? (insideViewport(x, y) ? resolve(null, drag.key) : null));
    if (!sameTarget(drag.over, over) || drag.at !== at || drag.ok !== ok) drag = { ...drag, over, at, ok };
  }

  // Pendant un glisser, le pointeur près d'un bord du schéma fait défiler la vue : on peut emmener un élément vers
  // une partie hors de l'écran. Plus le pointeur est près du bord, plus ça va vite.
  const EDGE = 56, EDGE_SPEED = 10;
  let edgeAnim = 0;
  function edgeScroll() {
    if (!edgeAnim) edgeAnim = requestAnimationFrame(edgeTick);
  }
  function stopEdgeScroll() {
    cancelAnimationFrame(edgeAnim);
    edgeAnim = 0;
  }
  function edgeTick() {
    edgeAnim = 0;
    const p = move?.active ? movePos : drag?.active ? dragPos : null;
    if (!p || !cam || !viewport) return;
    const r = vpRect ?? viewport.getBoundingClientRect(), left = r.left, right = left + roomW() * uiZoom();
    // Seulement dans la partie visible du schéma : pas depuis la bibliothèque ni au-dessus du volet de réglages.
    if (p.x < left || p.x > right || p.y < r.top || p.y > r.bottom) return;
    const push = (d: number) => (d < EDGE ? EDGE_SPEED * (1 - d / EDGE) : 0);
    let dx = push(p.x - left) - push(right - p.x), dy = push(p.y - r.top) - push(r.bottom - p.y);
    if (!dx && !dy) return;
    const next = boundedCamera({ ...cam, x: cam.x + dx, y: cam.y + dy });
    if (next.x === cam.x && next.y === cam.y) return;
    takeView();
    cam = next;
    // La vue a bougé sous le pointeur immobile : l'endroit visé change.
    if (move?.active) {
      const nextDrop = moveDrop(move.what, p.x, p.y, move.copy, move.many);
      if (!sameDrop(move.drop, nextDrop)) move = { ...move, drop: nextDrop };
    } else dragTarget(p.x, p.y);
    edgeAnim = requestAnimationFrame(edgeTick);
  }
  function pointerUp(e: PointerEvent) {
    if (ptrMoveRaf) { cancelAnimationFrame(ptrMoveRaf); ptrMoveRaf = 0; }
    if (pendingPtr) {
      const last = pendingPtr;
      pendingPtr = null;
      if (pan && cam) {
        const dx = last.x - pan.x, dy = last.y - pan.y;
        if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
        if (pan.moved) applyLiveCam(boundedCamera({ ...(liveCam ?? cam), x: pan.cx + dx / uiZoom(), y: pan.cy + dy / uiZoom() }));
      }
    }
    if (pan) {
      if (pan.pointerId !== undefined) { try { viewport?.releasePointerCapture(pan.pointerId); } catch {} }
      commitLiveCam();
      if (pan.moved) { swallowClick = true; setTimeout(() => (swallowClick = false), 0); }
      pan = null;
      return;
    }
    stopEdgeScroll();
    if (move) {
      const m = move;
      const copy = !m.many && (m.copy || (e.altKey && canCopyTarget(m.what)));
      const finalDrop = m.active ? moveDrop(m.what, e.clientX, e.clientY, copy, m.many) : null;
      // La carte reste à l'écran après le glisser, le temps de rejoindre l'élément.
      if (m.active) card?.keep();
      move = null;
      if (!m.active) return; // simple clic : la sélection
      swallowClick = true; setTimeout(() => (swallowClick = false), 0);
      const home = () => screenBox(m.what);
      if (finalDrop && m.many && !finalDrop.stay) { const many = m.many; settle(() => applyMoveMany(many, finalDrop), home); }
      else if (finalDrop && copy) settle(() => applyCopyDrop(m.what, finalDrop), home);
      else if (finalDrop && !finalDrop.stay) settle(() => applyMove(m.what, finalDrop, m.what.t === 'point' && !!groupSpan(m.what.id)), home);
      // Rien ne change : la carte retourne à l'élément.
      else card?.land(home());
      return;
    }
    if (!drag) return;
    const d = drag;
    if (d.active) card?.keep();
    drag = null;
    if (!d.active) return; // simple clic : géré par `pick`
    swallowClick = true; setTimeout(() => (swallowClick = false), 0);
    const inside = insideViewport(e.clientX, e.clientY);
    const target = d.over ?? (inside ? resolve(null, d.key) : null);
    // La ligne de la bibliothèque d'où vient le symbole, si elle est encore à l'écran.
    const row = dragSource;
    const home = (): Box | null => {
      const r = row?.isConnected ? row.getBoundingClientRect() : null;
      return r && r.width > 0 ? { x: r.left, y: r.top, w: r.width, h: r.height } : null;
    };
    flyKey = d.key;
    if (target) settle(() => addTo(target, d.key, false, target === d.over ? d.at : undefined), home);
    else {
      if (inside) message = where(d.key);
      // Rien n'est ajouté : la carte retourne à sa ligne.
      if (card) card.land(home(), () => (flyKey = null)); else flyKey = null;
    }
  }

  /** Supprime sans demander ni message : « Annuler » de la barre du projet (ou Ctrl + Z) le défait (demande de
   * l'utilisateur du 15 décembre 2026 : le message « Circuit A supprimé. » bouchait la vue ; docs/04-ux.md). */
  async function remove(command: Command) {
    if (await run(command)) selected = null;
  }
  /** Touche Suppr : ce que ferait le bouton « Supprimer » du volet. L'appareil de tableau d'une dérivation se choisit et
   * se retire seul, la dérivation reste (15 décembre 2026 : l'interrupteur horaire supprimé emportait la dérivation). */
  function removeSelected() {
    const s = selected;
    if (!s || !doc) return;
    if (picked.length > 1) { remove({ type: 'remove_items', points: [...picked] }); return; }
    const device = s.t === 'device' ? findBranch(s.id)?.b.device : null;
    if (device) remove({ type: 'set_device', branch: s.id, device: null });
    else if (s.t === 'point') remove({ type: 'remove_item', point: s.id });
    else if (s.t === 'branch') remove({ type: 'remove_branch', branch: s.id });
    else if (s.t === 'circuit') remove({ type: 'remove_circuit', circuit: s.id });
    else if (s.t === 'differential') remove({ type: 'remove_differential', differential: s.id });
    else if (s.t === 'board' && doc.boards.find((b) => b.id === s.id)?.feed != null) remove({ type: 'remove_board', board: s.id });
    else if (s.t === 'surge' && doc.surge) remove({ type: 'set_surge', on: false });
  }

  function onkey(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === 'Alt' && move && !move.many && canCopyTarget(move.what) && !move.copy) {
      move = { ...move, copy: true, drop: move.active ? moveDrop(move.what, movePos.x, movePos.y, true) : null };
    }
    if (e.key === 'Escape') {
      // Du plus passager au plus durable : menu, mode coller, listes du bas, puis la sélection.
      if (ctx) ctx = null;
      else if (pastePick) pastePick = false;
      else if (popover || drag || move) { popover = null; drag = null; move = null; stopEdgeScroll(); }
      else if (findingsOpen && !helpOpen && !aiOpen) closeChecks();
      else if (aiOpen && !helpOpen) closeAi();
      else if (helpOpen) helpOpen = false;
      else if (trial && !typing(e)) { if (selected) selected = null; else stopTrial(); }
      else if (screen === 'project' && step === 'installation' && !touring && !typing(e)) { if (instView === 'list' && listMore) listMore = false; else selected = null; }
      return;
    }
    // Pendant l'essai, le dessin ne change pas : ni annuler, ni supprimer, ni copier. La vue se déplace toujours.
    if (trial && screen === 'project') {
      if (e.code === 'Space' && !typing(e) && !onControl(e)) { spaceHeld = true; e.preventDefault(); }
      if (e.shiftKey && e.code === 'Digit1') fit();
      return;
    }
    // Raccourcis habituels, jamais nécessaires : Ctrl/Cmd + S enregistre (télécharge sur le web), Ctrl/Cmd + O ouvre.
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 's' || e.key === 'o' || e.key === 'n')) {
      e.preventDefault();
      if (demo) return; // la démonstration ne s'enregistre pas et n'est remplacée que depuis l'accueil
      if (e.key === 'o') openProject();
      else if (e.key === 'n') { if (screen === 'home') newProject(); }
      else if (screen === 'project') saveNow();
      else if (bridge?.target === 'desktop') flush();
      else saveCopy();
      return;
    }
    if (typing(e)) return;
    // Annuler, rétablir : Ctrl/Cmd + Z, Ctrl/Cmd + Maj + Z ou Ctrl + Y.
    if (screen === 'project' && (e.ctrlKey || e.metaKey) && !e.altKey && (e.key.toLowerCase() === 'z' || e.key === 'y')) {
      e.preventDefault();
      const redo = e.key === 'y' || e.shiftKey;
      if (redo ? view?.can_redo : view?.can_undo) send({ op: redo ? 'redo' : 'undo' });
      return;
    }
    // Dans la liste des circuits et la vue du tableau, ces gestes restent ceux du schéma : une touche ne doit pas y supprimer un circuit.
    if (screen === 'project' && step === 'installation' && instView !== 'schema') {
      if (instView === 'board' && e.shiftKey && e.code === 'Digit1') boardRef?.fit();
      return;
    }
    if (screen === 'project' && step === 'installation' && !touring) {
      // Suppr : supprime l'élément choisi. Ctrl/Cmd + D : duplique le circuit choisi.
      if ((e.key === 'Delete' || e.key === 'Backspace') && selected && !popover) { e.preventDefault(); removeSelected(); return; }
      // Alt + ↑ / ↓ : monter ou descendre l'élément choisi, comme les boutons du volet ; Alt + ← / → : un élément
      // recule ou avance sur sa dérivation (↑ et ↓ font de même pour lui).
      // Plusieurs éléments choisis : seuls Suppr et le glisser valent pour le lot.
      if (picked.length > 1) { if (e.altKey || e.ctrlKey || e.metaKey) return; }
      else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown' || ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && selected?.t === 'point')) && selected) {
        e.preventDefault();
        nudge(selected, e.key === 'ArrowUp' || e.key === 'ArrowLeft' ? -1 : 1);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && !e.altKey) {
        const k = e.key.toLowerCase();
        if (k === 'c' && !window.getSelection()?.toString() && canCopyTarget(selected)) {
          e.preventDefault();
          copyTarget(selected, 'copy');
          return;
        }
        if (k === 'x' && !window.getSelection()?.toString() && canCopyTarget(selected)) {
          e.preventDefault();
          copyTarget(selected, 'cut');
          return;
        }
        if (k === 'v' && clip) {
          e.preventDefault();
          pasteOnTarget(selected);
          return;
        }
        if (k === 'd') {
          e.preventDefault();
          if (selected?.t === 'circuit' && !fedBoard(selected.id)) duplicate(selected.id);
          else if (selected?.t === 'branch') duplicateBranch(selected.id);
          // Un élément choisi : sa dérivation entière (« interrupteur ─ lampe »), qu'on choisit rarement en tant que telle.
          else if (selected?.t === 'point') { const f = findItem(selected.id); if (f) duplicateBranch(f.b.id); }
          return;
        }
      }
    }
    if (e.code === 'Space' && !onControl(e)) { spaceHeld = true; e.preventDefault(); }
    if (e.shiftKey && e.code === 'Digit1') fit();
  }
  function onkeyup(e: KeyboardEvent) {
    if (e.code === 'Space') spaceHeld = false;
    if (e.key === 'Alt' && move?.copy) {
      move = { ...move, copy: false, drop: move.active ? moveDrop(move.what, movePos.x, movePos.y, false) : null };
    }
  }
</script>

<svelte:window onkeydown={onkey} onkeyup={onkeyup} onpointermove={pointerMove} onpointerup={pointerUp}
  onpointerdown={(e) => { if (ctx && !(e.target as Element).closest('.ctx')) ctx = null; }}
  ondragover={dragOver} ondragleave={(e) => { if (!e.relatedTarget) dropping = false; }} ondrop={drop} />

{#snippet tile(key: string, perBox = 1)}
  <button class="tile" onclick={() => addHere(key)} onpointerenter={() => (popHover = key)} onpointerleave={() => { if (popHover === key) popHover = null; }}
    onfocus={() => (popHover = key)} onblur={() => { if (popHover === key) popHover = null; }}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key, perBox)}</g></svg>
    <span>{t('kind.' + key)}</span>
  </button>
{/snippet}

{#if booted && screen === 'project'}
  <ProjectHeader
    step={step}
    fileName={fileName}
    address={view?.address ?? ''}
    fileStatus={fileStatus}
    saveFailed={saveFailed}
    notKept={notKept}
    saving={saving}
    dirty={!!view?.dirty}
    web={bridge?.target === 'web'}
    demo={demo}
    savedFlash={savedFlash}
    canUndo={!!view?.can_undo}
    canRedo={!!view?.can_redo}
    started={started}
    counts={stepCounts}
    countText={countText}
    onhome={() => goHome()}
    onfile={() => { step = 'project'; projectFile = true; }}
    onstep={openStep}
    onundo={() => send({ op: 'undo' })}
    onredo={() => send({ op: 'redo' })}
    onsave={saveNow}
  />
{/if}

{#if screen === 'project' && (albumNews || (album && album !== 'failed'))}
  <AlbumToast progress={album === 'failed' ? null : album} news={albumNews} pdf={pdfBusy} onclose={() => tellAlbum(null)} />
{/if}

<!-- Toujours présent (vide le plus souvent) : le rappel du web s'insère sans décaler la page. -->
<!-- Posé par-dessus le haut de l'étape, sans rien décaler : il apparaît après une modification, parfois en plein geste.
     À l'étape Installation, il se pose sur le schéma, à gauche du volet de réglages. Au Plan et au Dossier, dont les
     boutons sont en haut, il se pose en bas. -->
<div class="remindwrap">
  {#if remind && screen === 'project' && step !== 'installation'}
    <WebReminder style={step === 'plan' ? 'position: fixed; top: auto; bottom: 156px; left: calc(50% + 148px); max-width: min(640px, calc(100vw - 344px))' : step === 'dossier' ? 'position: fixed; top: auto; bottom: 20px' : ''}
      ondownload={saveCopy} onlater={() => { remind = false; remindQuietUntil = Date.now() + REMIND_AFTER_MS; }} />
  {/if}
</div>

{#if importReport && screen === 'project'}
  <!-- Après l'ouverture d'un fichier Trikker : ce que le fichier disait autrement, une fois, jusqu'à « Fermer ». -->
  <section class="import glass" aria-labelledby="import-report" in:pop={{ y: -6, scale: 0.98, duration: 170 }} out:pop={{ y: -4, scale: 0.98, duration: 110, exit: true }}>
    <div class="ihead">
      <h2 id="import-report">{t(importReport.length ? 'trikkerImport.title' : 'trikkerImport.none')}</h2>
      <button class="link" onclick={() => (importReport = null)}>{t('trikker.close')}</button>
    </div>
    {#if importReport.length}
      <p>{t('trikkerImport.intro')}</p>
      <ul>
        {#each importReport as n (n.code)}
          <li>{t('trikkerImport.' + n.code)}{#if n.items.length}<span class="items"> · {n.items.join(', ')}</span>{/if}</li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<div class="content" class:proj={screen === 'project'}>
{#if !booted || !view || !doc || !bridge}
  <!-- Couvert par l'écran de démarrage (Splash) pendant la lecture locale. -->
{:else if screen === 'home'}
  <Home {bridge} {view} {recents} {message} {unclean} {recovery} bind:section={homeSection} actions={homeActions} />
{:else if step === 'project'}
  <Project meta={doc.meta} address={view?.address ?? ""} {run} missing={stepCounts.project.toFix} {recents} getProfile={() => bridge!.getProfile()} bind:fileOpen={projectFile} onnext={() => (step = 'installation')} target={bridge.target} {fileName} {message} {demo} onsavecopy={saveCopy} ondownload={saveNow} onsavetemplate={saveTemplate}
    onlogo={async (data) => { await send({ op: 'logo', data }); }}
    picture={async (key) => (await bridge!.send({ op: 'picture', key })).file ?? ''}
    scrollY={scrollMemory.get('project') ?? 0} onscroll={(y) => scrollMemory.set('project', y)} />
{:else if step === 'plan'}
  {#if PlanComp}
    <PlanComp {view} {run} {message} onlight={light} onact={(part) => flip(part)} onimage={saveImage} onundo={() => send({ op: 'undo' })} bind:floorId={planFloor} cameras={planCameras} selected={selected?.t === 'device' ? { t: 'branch', id: selected.id } : selected} onselect={(target) => (selected = target)} onshow={showInSchema}
      arrive={planPlace} onplaced={() => (planPlace = null)} onadded={(key) => { pushRecentKind(key); recent = recentKinds(); }}
      background={(floor, data) => send({ op: 'background', floor, data })}
      image={(floor, data, x, y) => send({ op: 'image', floor, data, x, y })}
      picture={async (key) => (await bridge!.send({ op: 'picture', key })).file ?? ''} />
  {/if}
{:else if step === 'dossier'}
  {#if DossierComp}
    <DossierComp {view} busy={pdfBusy} notice={pdfNotice} {message} onpdf={exportPdf} ontrikker={demo ? undefined : exportTrikker} report={trikkerReport}
      onclosereport={() => (trikkerReport = null)}
      onpaper={(a3) => { pdfNotice = ''; run({ type: 'set_paper', a3 }); }}
      onunit={(on) => { pdfNotice = ''; run({ type: 'set_milliamps', on }); }}
      onboards={(on) => { pdfNotice = ''; run({ type: 'set_dossier_boards', on }); }}
      onlabels={(on) => { pdfNotice = ''; run({ type: 'set_dossier_labels', on }); }}
      onsplit={(on) => { pdfNotice = ''; run({ type: 'set_dossier_split_lights', on }); }}
      onpictures={(on) => { pdfNotice = ''; run({ type: 'set_dossier_pictures', on }); }} {album}
      picture={async (key) => (await bridge!.send({ op: 'picture', key })).file ?? ''}
      onfix={() => { openStep('installation'); openChecks(); }}
      scrollY={scrollMemory.get('dossier') ?? 0} onscroll={(y) => scrollMemory.set('dossier', y)} />
  {/if}
{:else}
  <main class:withlib={instView === 'schema' && !trial} bind:clientWidth={mainW}>
    {#if instView !== 'schema'}
      <!-- La liste et le tableau prennent toute la largeur : la bibliothèque sert au schéma. -->
    {:else if trial}
      <!-- Pendant l'essai, rien ne s'ajoute : la bibliothèque s'efface. -->
    {:else if libShown}
      <aside class="lib">
        <Library catalog={view.catalog} presets={view.presets} devices={view.devices} onpick={pick} oncollapse={foldLibrary}
          held={drag?.active ? drag.key : flyKey}
          ondragstart={(key, e) => { dragPos = { x: e.clientX, y: e.clientY }; dragSource = e.currentTarget as HTMLElement; drag = { key, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, over: null, ok: false }; }} />
      </aside>
    {:else}
      <aside class="lib folded">
        <button class="unfold" title={t('library.show')} aria-label={t('library.show')} onclick={unfoldLibrary}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg><span>{t('library.title')}</span>
        </button>
      </aside>
    {/if}

    <div class="work" class:wide={instView !== 'schema' || !!trial}>
      <div class="viewbar">
        <div class="seg" role="group" aria-label={t('installation.view')} use:slidingPill>
          <button class:on={instView === 'schema'} aria-pressed={instView === 'schema'} onclick={() => showInstallation('schema')}>{t('installation.schema')}</button>
          <button class:on={instView === 'list'} aria-pressed={instView === 'list'} onclick={() => showInstallation('list')}>{t('installation.list')}</button>
          <button class:on={instView === 'board'} aria-pressed={instView === 'board'} onclick={() => showInstallation('board')}>{t('installation.board')}</button>
        </div>
        {#if instView === 'board' && boardFace}
          {@const face = boardFace}
          <div class="boardtools">
            {#if view.boards.length > 1}
              <select class="which" aria-label={t('boardview.which')} value={face.board} onchange={(e) => { const id = Number(e.currentTarget.value); boardPicked = id; boardRef?.show(id); }}>
                {#each view.boards as f (f.board)}<option value={f.board}>{boardName(f.board)}</option>{/each}
              </select>
            {/if}
            <label title={t('boardview.widthTip')}><span>{t('boardview.width')}</span>
              <select data-width aria-label={t('boardview.widthOf', { name: boardName(face.board) })} value={face.row_modules} disabled={!!trial} onchange={(e) => { boardRef?.show(face.board); run({ type: 'set_board_width', board: face.board, modules: Number(e.currentTarget.value) }); }}>
                {#each ROW_WIDTHS as n (n)}<option value={n}>{n}</option>{/each}
              </select>
            </label>
            <button data-cover onclick={() => (boardOpen = !boardOpen)}>{t(boardOpen ? 'boardview.close' : 'boardview.open')}</button>
          </div>
        {/if}
        {#if TRIAL_SHOWN && instView !== 'list' && view.document.circuits.length}
          <button class="trialbtn" class:primary={!trial} data-trial onclick={() => (trial ? stopTrial() : startTrial())}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.6 10.8c.6.5 1.1 1.3 1.1 2.2h5c0-.9.5-1.7 1.1-2.2A6 6 0 0 0 12 3z" /></svg>
            {trial ? t('trial.stop') : t('trial.start')}
          </button>
        {/if}
        {#if instView === 'list' && view.rows.length}
          <span class="count">{t(view.rows.length > 1 ? 'list.countN' : 'list.count', { n: view.rows.length })}</span>
          <span class="hint">{t('list.hint')}</span>
        {/if}
      </div>
      <div class="stage">
        {#if instView === 'board'}
          <div class="listwrap boardwrap">
            {#if BoardViewComp}
              <BoardViewComp bind:this={boardRef} bind:zoom={boardZoom} memory={boardMemory} covered={panelOpen ? PANEL_W : 0} bind:picked={boardPicked} open={boardOpen} onadd={addOnBoard} {view} {selected} {boardName} {trial} ontest={(id) => { selected = { t: doc?.differentials.some((d) => d.id === id) ? 'differential' : 'circuit', id }; flip({ t: 'test', id }); }}
                onflip={(target) => trialClick(onBoard(target))}
                onselect={(target) => { if (trial) { selected = onBoard(target); return; } selected = target; popover = null; findingsOpen = false; helpOpen = false; }} />
            {/if}
          </div>
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if notice}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); max-width: min(560px, calc(100% - {(panelOpen ? PANEL_W : 0) + 24}px)); bottom: 24px" in:pop={{ y: 8, scale: 0.98, duration: 160 }} out:pop={{ y: 6, scale: 0.98, duration: 110, exit: true }}>
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={undoNotice}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        {:else if instView === 'list'}
          <div class="listwrap" use:keepScroll={'installation:list'} style="right: {panelOpen ? PANEL_W : 0}px">
            {#if CircuitTableComp}
              <CircuitTableComp {view} {selected} breakers={BREAKERS} sections={SECTIONS} {section} {boardName} {holderTitle} {run}
                oncheck={openChecks}
                onselect={(id) => { selected = { t: 'circuit', id }; }} onmore={(id) => { findingsOpen = false; aiOpen = false; selected = { t: 'circuit', id }; quiet = null; listMore = true; }} onschema={() => showInstallation('schema')}
                onfirst={startDiff ? firstCircuitInList : null} ontemplate={() => goHome('templates')} />
            {/if}
          </div>
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if notice}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); max-width: min(560px, calc(100% - {(panelOpen ? PANEL_W : 0) + 24}px)); bottom: 24px" in:pop={{ y: 8, scale: 0.98, duration: 160 }} out:pop={{ y: 6, scale: 0.98, duration: 110, exit: true }}>
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={undoNotice}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        {:else}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <section class="canvas" class:dragging={drag?.active || move?.active} class:copying={!!move?.active && move.copy} oncontextmenu={openContext} bind:this={viewport} onpointerdown={viewportDown}
          onpointermove={queuePointer} onpointerleave={clearPointer}
          style="background-position: {cam?.x ?? 0}px {cam?.y ?? 0}px; background-size: {grid}px {grid}px"
          onclick={(e) => { ctx = null; if (swallowClick) return; findingsOpen = false; helpOpen = false; if (!(e.target as Element).closest('[data-t]')) { selected = null; popover = null; pastePick = false; } }}>
          {#if cam}
            <div class="sheet" class:gesturing={camGesturing} bind:this={sheetEl} style="transform: translate3d({cam.x}px, {cam.y}px, 0) scale({cam.k})">
              <Unifilaire scene={view.scene} {selected} {flash} over={drag?.over ?? null} ghost={phantom} moved={movedTarget} {lit} also={pickedSet} trial={trialMarks}
                onselect={(target, add) => { if (swallowClick) return; if (trial) { trialClick(target); return; } pastePick = false; if (add && target) togglePick(target); else { picked = []; selected = target; } popover = null; findingsOpen = false; helpOpen = false; }} onhover={hoverBranch} />
            </div>
            {#if !trial}
            <AddSlots scene={view.scene} {cam} {pointer} gesturing={camGesturing} rail={railSlot} open={slotOpen} shown={slotShown} preview={slotPreview} label={slotLabel} short={slotShort} over={drag?.over ?? null} active={popover?.at === undefined ? popover?.target ?? null : null}
              moving={!!drag?.active || !!move?.active} ghosted={!!phantom} pasting={pastePick} hidePlus={!!move?.active || pastePick} {lineMark} {insertLabel} {itemMark} {itemInsertLabel} {circuitMark} {circuitInsertLabel} {diffMark} oninsertdiff={insertDifferential} {holderBranch} {diffBranch} onhover={hoverBranch} room={(vpRect?.width ?? 0) - (panelOpen ? PANEL_W : 0)} roomH={roomH()} onadd={openAdd} oninsertcircuit={insertCircuit} onpaste={pasteAtPick} />
            {/if}
            {#if viewport && (view.scene.width * cam.k > roomW() + 1 || view.scene.height * cam.k > roomH() + 1)}
              <Minimap scene={view.scene} camera={miniCam ?? cam} roomWidth={roomW()} roomHeight={roomH()} label={t('minimap.label')}
                hidden={!!drag?.active || !!move?.active || !!popover}
                onmove={(next) => { commitLiveCam(); takeView(); cam = boundedCamera(next); }} />
            {/if}
          {/if}
          {#if cam && startAt && !drag?.active && !move?.active && !camGesturing && !popover}
            <div class="first" style="left: clamp(110px, {cam.x + startAt.x * cam.k}px, calc(100% - 110px)); top: min({cam.y + startAt.y * cam.k}px, calc(100% - 84px))">
              <button class="primary" onclick={(e) => { e.stopPropagation(); firstCircuit(); }}>{t('add.circuit')}</button>
              <button class="quiet" onclick={(e) => { e.stopPropagation(); goHome('templates'); }}>{t('empty.template')}</button>
            </div>
          {/if}
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if remind && !drag?.active && !move?.active}
            <WebReminder style={`left: calc(50% - ${(panelOpen ? PANEL_W : 0) / 2}px); max-width: min(640px, calc(100% - ${(panelOpen ? PANEL_W : 0) + 32}px))`}
              ondownload={saveCopy} onlater={() => { remind = false; remindQuietUntil = Date.now() + REMIND_AFTER_MS; }} />
          {/if}
          {#if notice && !drag?.active && !move?.active}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); max-width: min(560px, calc(100% - {(panelOpen ? PANEL_W : 0) + 24}px)); bottom: 24px" in:pop={{ y: 8, scale: 0.98, duration: 160 }} out:pop={{ y: 6, scale: 0.98, duration: 110, exit: true }}>
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={(e) => { e.stopPropagation(); undoNotice(); }}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        </section>
        {/if}

        <!-- L'assistant IA, l'autre onglet de la vérification ; il reste monté pour garder la réponse collée quand on le ferme. -->
        {#if AiPanelComp}
        <AiPanelComp open={aiOpen} request={aiRequest} prepare={forAi} read={readAi} apply={applyAi} onchecks={started ? () => openChecks() : undefined} onclose={closeAi}
          onselect={(target) => { picked = []; selected = target; quiet = selected; }} />
        {/if}
        {#if trial}
          <TrialPanel {view} {trial} {selected} diffName={trialDiffName} board={instView === 'board'} timerSeconds={TIMER_S} again={againId} onflip={flip} onreset={startTrial}
            onselect={(target) => { selected = target; }} />
        {:else if findingsOpen && !aiOpen}
          <CheckPanel {view} bind:open={checkKey} {letterOf} {placeOf} {section} onshow={showFinding} ongo={goToFinding} onfix={applyQuickFix}
            openSource={(url) => bridge!.openSource(url)} onask={openAi} onclose={closeChecks} />
        {:else if fiche && !aiOpen && selected}
          <DetailPanel
            {view}
            {doc}
            {selected}
            {canRemove}
            many={pickedItems}
            onclose={() => { if (instView === 'list') listMore = false; else { selected = null; popover = null; } }}
            onselect={(target) => { picked = []; selected = target; popover = null; }}
            onrun={run}
            onremove={removeSelected}
            ondetach={detach}
            onshowonplan={showOnPlan}
            onaddboard={addBoard}
            onquickfix={applyQuickFix}
          />
        {/if}
      </div>

      <!-- Barre d'état : la vérification à gauche, la vue à droite (docs/04-ux.md, « Structure de l'interface »). -->
      <footer class="status">
        <div class="left">
        <!-- Rien sur un projet neuf ; sans constat, un simple texte : il n'y a rien à ouvrir. -->
        {#if trial}
          <span class="checks calm" role="status" class:warn={trialState !== t('trial.statusOk')} data-trial-state><i></i>{trialState}</span>
        {:else if started && view.findings.length}
          <button class="checks {worst}" data-checks aria-expanded={findingsOpen} title={t('status.findings')} onclick={() => (findingsOpen ? closeChecks() : openChecks())}><i></i>{findingsText}</button>
        {:else if started}
          <span class="checks calm ok"><i></i>{findingsText}</span>
        {/if}
        {#if !trial}
        <button class="checks ai" data-ai-toggle aria-expanded={aiOpen} title={t('ai.openTitle')} onclick={() => (aiOpen ? closeAi() : openAi())}>
          <svg class="spark" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z" /></svg>{t('ai.open')}
        </button>
        {/if}
        </div>
        {#if instView === 'board'}
        {#if boardFace}
          <div class="room">
            {#if !trial}<span data-room>{t(boardFace.free > 1 ? 'boardview.roomN' : 'boardview.room', { n: boardFace.free, all: boardFace.rows * boardFace.row_modules })}</span>{/if}
            <details class="about"><summary>{t('boardview.about')}</summary><p>{t('boardview.hint')}</p></details>
          </div>
        {/if}
        <div class="tools">
          <div class="zoom">
            <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={!boardRef} onclick={() => boardRef?.zoomBy(-1)}>−</button>
            <button title={t('zoom.reset')} disabled={!boardRef} onclick={() => boardRef?.zoomBy(null)}>{Math.round(boardZoom * 100)} %</button>
            <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={!boardRef} onclick={() => boardRef?.zoomBy(1)}>+</button>
            <button title={t('boardview.fitTitle')} disabled={!boardRef} onclick={() => boardRef?.fit()}>{t('zoom.fit')}</button>
          </div>
        </div>
        {:else if instView === 'schema'}
        <div class="tools">
          <div class="zoom">
            <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={!cam} onclick={() => zoomAt(1 / 1.25 ** zoomSpeed(currentZoom(), currentMinZoom()), true)}>−</button>
            <button title={t('zoom.reset')} disabled={!cam} onclick={() => zoomAt(1 / cam!.k, true)}>{Math.round((cam?.k ?? 1) * 100)} %</button>
            <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={!cam} onclick={() => zoomAt(1.25 ** zoomSpeed(currentZoom(), currentMinZoom()), true)}>+</button>
            <button title={t('zoom.fitTitle')} disabled={!cam} onclick={() => fit()}>{t('zoom.fit')}</button>
          </div>
          <div class="pin">
            <button class="help" aria-expanded={helpOpen} title={t('help.label')} aria-label={t('help.label')} onclick={() => { helpOpen = !helpOpen; findingsOpen = false; }}>?</button>
            {#if helpOpen}
              <div class="bubble" role="note" in:pop={{ y: 6, scale: 0.96, duration: 150 }} out:pop={{ y: 4, scale: 0.98, duration: 100, exit: true }}>
                <b>{t('help.label')}</b>
                <ul><li>{t('help.wheel')}</li><li>{t('help.zoom')}</li><li>{t('help.pan')}</li><li>{t('help.fit')}</li><li>{t('help.move')}</li><li>{t('help.pick')}</li><li>{t('help.altDrag')}</li><li>{t('help.copy')}</li><li>{t('help.delete')}</li><li>{t('help.duplicate')}</li><li>{t('help.undo')}</li><li>{t('help.nudge')}</li><li>{t('help.context')}</li></ul>
              </div>
            {/if}
          </div>
        </div>
        {/if}
      </footer>
    </div>
  </main>

  <DragCard bind:this={card} {held} ok={heldOk} adds={heldAdds} />

  {#if ctx}
    <ContextMenu
      target={ctx.target}
      x={ctx.x}
      y={ctx.y}
      canCopy={canCopyTarget(ctx.target)}
      canPaste={canPasteOn(ctx.target)}
      canDuplicateCircuit={ctx.target.t === 'circuit' && !fedBoard(ctx.target.id)}
      canDetach={ctx.target.t === 'point' && (findItem(ctx.target.id)?.b.items.length ?? 0) > 1}
      canMoveUp={!!nudgeDrop(ctx.target, -1)}
      canMoveDown={!!nudgeDrop(ctx.target, 1)}
      onCopy={() => ctxRun((target) => copyTarget(target, 'copy'))}
      onCut={() => ctxRun((target) => copyTarget(target, 'cut'))}
      onPaste={() => ctxRun((target) => pasteOnTarget(target))}
      onDuplicateCircuit={() => ctxRun((target) => duplicate(target.id))}
      onDuplicateBranch={() => ctxRun((target) => duplicateBranch(target.id))}
      onNudge={(direction) => ctxRun((target) => nudge(target, direction))}
      onDetach={() => ctxRun((target) => detach(target.id))}
      onRemove={() => ctxRun(() => removeSelected())}
      many={ctx.target.t === 'point' && picked.includes(ctx.target.id) ? picked.length : 0}
    />
  {/if}

  {#if popover && popPos}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="pop" role="dialog" tabindex="-1" aria-label={t('action.addHere')} bind:clientHeight={popH} style="left: {popPos.left}px; top: {popPos.top}px" onclick={(e) => e.stopPropagation()} in:pop={{ y: -4, scale: 0.96, duration: 150 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
      <div class="pophead">
        <b>{popover.target.t === 'meter' ? t('pop.meter') : popover.target.t === 'board' ? t('pop.board', { name: boardName(popover.target.id) }) : popover.target.t === 'differential' ? t('pop.differential') : popHead}</b>
        <button class="quiet" aria-label={t('action.close')} onclick={() => (popover = null)}>✕</button>
      </div>
      {#if popover.target.t === 'meter'}
        <div class="tiles">{@render tile('differential')}{#if !doc.surge}{@render tile('surge_arrester')}{/if}</div>
      {:else if popover.target.t === 'differential'}
        <div class="tiles">{@render tile('circuit')}{#if popDiff && diffDepth(popDiff.id) < MAX_DIFF_DEPTH}{@render tile('differential')}{/if}</div>
      {:else if popover.target.t === 'board'}
        <div class="tiles">{@render tile('circuit')}{@render tile('differential')}</div>
      {:else}
        <input class="popsearch" type="search" bind:value={popQuery} use:focusIn placeholder={t('pop.search')} aria-label={t('pop.search')}
          onkeydown={(e) => { if (e.key === 'Enter' && popHits.length) { e.preventDefault(); addHere(popHits[0]); popQuery = ''; } }} />
        {#if popAdded}{#key popAdded}<p class="added" role="status"><svg viewBox="0 0 24 24" aria-hidden="true"><path class="check" pathLength="1" d="M5 12.5l4.5 4.5L19 7.5" /></svg><span>{popAdded}<small>{t('pop.keepHint')}</small></span></p>{/key}{/if}
        {#if popQuery.trim()}
          {#if popHits.length}<div class="tiles">{#each popHits as key (key)}{@render tile(key)}{/each}</div>{:else}<p class="muted">{t('library.none')}</p>{/if}
        {:else}
          {#if popRecent.length}
            <h3>{t('pop.recent')}</h3>
            <div class="tiles">{#each popRecent as key (key)}{@render tile(key)}{/each}</div>
          {/if}
          <h3>{t('pop.common')}</h3>
          <div class="tiles">{#each popCommon as key (key)}{@render tile(key)}{/each}</div>
          <!-- Les commandes, toujours à portée : on les pose avant la lampe, sur la même dérivation. -->
          <h3>{t('category.switches')}</h3>
          <div class="tiles">{#each switchKinds as key (key)}{@render tile(key)}{/each}</div>
          {#if popBoard}
            <h3>{t('target.board')}</h3>
            <div class="tiles">{@render tile('board')}</div>
          {/if}
          {#if popAll}
            {#each CATEGORIES as cat}
              <h3>{t('category.' + cat)}</h3>
              <div class="tiles">{#each catKeys(cat) as key (key)}{@render tile(key)}{/each}</div>
            {/each}
          {:else}
            <button class="more" onclick={() => (popAll = true)}>{t('pop.all')}</button>
          {/if}
        {/if}
      {/if}
    </div>
  {/if}
{/if}
</div>

{#if touring && TourComp}<TourComp onclose={() => (touring = false)} />{/if}
{#if dropping}<div class="dropzone" aria-hidden="true" in:pop={{ y: 0, scale: 0.99, duration: 140 }} out:pop={{ y: 0, scale: 0.99, duration: 100, exit: true }}><span>{t('home.drop')}</span></div>{/if}
{#if splashVisible}
  <Splash label={t(bootStage === 'starting' ? 'loading.starting' : 'loading.local')} leaving={splashLeaving} />
{/if}
{#if busyLabel}
  <LoadingPill label={busyLabel} />
{/if}

<style>
  /* Écrans d'un projet, sur le système visuel de l'accueil (app.css, docs/adr/0005-accueil.md). */
  /* `--text-zoom` : la taille du texte sur le web (zoom CSS, `bridge.ts`), qui agrandit aussi `100vh`. */
  /* `app` : la largeur de la fenêtre en pixels de mise en page, que le texte agrandi réduit aussi sur le web (le zoom CSS
     ne déclenche pas les `@media`). Les points de rupture de la barre du projet et de l’étape Projet la suivent. */
  :global(#app) { height: calc(100vh / var(--text-zoom, 1)); display: flex; flex-direction: column; container: app / inline-size; }
  .content { flex: 1; min-height: 0; display: grid; }
  .content.proj { padding: var(--gap); }
  .remindwrap { position: relative; z-index: 25; height: 0; }
  .import { position: fixed; z-index: 30; top: calc(var(--bar) + 2 * var(--gap)); left: 50%; transform: translateX(-50%); width: min(560px, calc(100vw - 32px)); max-height: 60vh; overflow: auto; padding: 12px 16px 16px; border-radius: var(--radius-lg); }
  .import .ihead { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
  .import h2 { margin: 0 0 8px; font-size: 14px; font-weight: 600; }
  .import p { margin: 0 0 8px; font-size: 14px; color: var(--text-2); }
  .import ul { margin: 0; padding-left: 18px; display: grid; gap: 4px; font-size: 14px; color: var(--text-2); }
  .import .items { color: var(--muted); }
  .import .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 14px; font-weight: 600; }
  .import .link:hover { background: transparent; text-decoration: underline; }
  .dropzone { position: fixed; inset: 8px; z-index: 70; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: 8px; background: rgba(231, 238, 252, .88); pointer-events: none; }
  .dropzone span { font-size: 18px; font-weight: 600; color: var(--accent); }
  @media print { :global(#app), .content { display: block; height: auto; } :global(body) { background: #fff; } }
  .muted { margin: 4px 0; font-size: 14px; color: var(--muted); }

  /* Installation : bibliothèque, schéma, réglages. Trois colonnes séparées par des filets. */
  /* Installation : la bibliothèque (repliable), puis le schéma sur toute la place restante, la barre d'état dessous.
     Le volet de réglages se pose sur la droite du schéma quand un élément est choisi. */
  /* La bibliothèque est une colonne à gauche, sur sa propre feuille, de la largeur de la colonne de l'étape Plan ; le
     schéma commence après elle et n'est jamais caché dessous (22 novembre 2026). Repliée, elle laisse un rail étroit
     et le schéma reprend la place. La fiche de réglages, elle, flotte sur la droite du schéma. */
  main { position: relative; display: grid; grid-template-columns: minmax(0, 1fr); min-height: 0; }
  main.withlib { grid-template-columns: auto minmax(0, 1fr); column-gap: var(--gap); }
  .work { display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr) auto; min-width: 0; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .work.wide { grid-column: 1; }
  /* Schéma ou liste des circuits : même barre et même bascule que les outils de l'étape Plan. */
  .viewbar { display: flex; align-items: center; gap: 16px; min-height: 48px; padding: 6px 24px 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  /* Mêmes onglets qu'à l'accueil (Réglages, Apprendre, RGIE) et dans les deux étapes : une pastille blanche sur le gris
     (17 novembre 2026 ; avant, noir à l'étape Installation et bleu pâle au Plan). */
  .seg { flex: none; display: flex; gap: 2px; padding: 2px; border-radius: var(--radius); background: var(--fill); }
  .seg button { flex: none; min-height: 30px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 8px; background: transparent; font-size: 14px; color: var(--muted); font-weight: 540; }
  .seg button:hover { background: transparent; color: var(--text); }
  .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  /* L'essai de l'installation : une commande comme les autres, poussée à droite ; en cours, elle passe à l'encre. */
  .trialbtn { flex: none; display: inline-flex; align-items: center; gap: 6px; min-height: 36px; margin-left: auto; padding: 0 12px; white-space: nowrap; font-size: 14px; font-weight: 560; }
  .trialbtn svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .boardtools + .trialbtn { margin-left: 0; }
  .boardtools { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; margin-left: auto; font-size: 14px; }
  .boardtools label { display: flex; align-items: center; gap: 8px; color: var(--text-2); }
  .boardtools select { min-height: 36px; font-size: 14px; }
  .boardtools .which { max-width: 220px; text-overflow: ellipsis; }
  .boardtools button { min-height: 36px; white-space: nowrap; font-size: 14px; }
  .room { display: flex; flex-wrap: wrap; align-items: center; gap: 0 14px; margin-right: auto; padding-left: 12px; border-left: 1px solid var(--line); font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  .room + .tools { margin-left: auto; }
  .about { position: relative; }
  .about summary { cursor: pointer; min-height: 36px; display: flex; align-items: center; text-decoration: underline; text-underline-offset: 3px; }
  .about p { position: absolute; z-index: 5; left: 0; bottom: 100%; width: min(420px, 60cqw); max-height: 220px; overflow-y: auto; margin: 0 0 6px; padding: 12px 14px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--panel); line-height: 1.45; box-shadow: 0 12px 32px -16px rgba(20, 22, 40, .4); }
  .viewbar .count { flex: none; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .viewbar .hint { min-width: 0; font-size: 14px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .listwrap { position: absolute; top: 0; left: 0; bottom: 0; overflow: auto; background: var(--panel); }
  .stage { position: relative; min-height: 0; overflow: hidden; }
  /* Un plan de travail blanc, une grille de points qui suit la vue : le schéma y est posé, sans cadre. */
  .boardwrap { right: 0; container: boardwrap / size; display: flex; flex-direction: column; overflow: hidden; }
  .canvas { position: absolute; inset: 0; overflow: hidden; touch-action: none; background-color: #fff; background-image: radial-gradient(circle, #dde1e7 1px, transparent 1.2px); }
  .sheet { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .sheet.gesturing { will-change: transform; }
  .canvas.dragging { cursor: grabbing; }
  .canvas.dragging .sheet { pointer-events: none; }
  /* Barre d'état. */
  /* Texte agrandi : ses deux groupes passent l’un sous l’autre plutôt que de couper leurs libellés. */
  .status { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 12px; min-height: 48px; padding: 6px 12px; border-top: 1px solid var(--line); background: var(--panel); }
  .pin { position: relative; }
  .status .left { display: flex; align-items: center; gap: 4px; }
  .checks.ai .spark { width: 16px; height: 16px; fill: var(--accent); }
  .checks[aria-expanded='true'] { background: var(--hover); }
  .checks { display: inline-flex; align-items: center; gap: 8px; white-space: nowrap; min-height: 36px; padding: 0 10px; border-color: transparent; background: transparent; font-size: 14px; font-weight: 500; color: var(--text); }
  .checks i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); transition: background-color .18s var(--ease); }
  .checks.warn i { background: var(--warn-dot); }
  .checks.calm { color: var(--text-2); }
  .checks.bad i { background: var(--err); }
  .tools { display: flex; align-items: center; gap: 8px; }
  .zoom { display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; white-space: nowrap; border: 0; border-radius: 0; background: transparent; font-size: 14px; font-variant-numeric: tabular-nums; transition: background-color .12s var(--ease); }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--hover); }
  .help { width: 32px; min-height: 32px; padding: 0; border-radius: 50%; font-size: 14px; font-weight: 600; color: var(--text-2); transition: background-color .14s var(--ease), border-color .14s var(--ease); }
  .bubble { position: absolute; right: 0; bottom: calc(100% + 10px); z-index: 15; width: 320px; padding: 12px 16px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .96); box-shadow: var(--glass-shadow); font-size: 14px; transform-origin: bottom right; }
  .bubble ul { margin: 6px 0 0; padding-left: 18px; color: var(--text-2); }
  .bubble li + li { margin-top: 4px; }
  aside.lib { position: relative; width: 318px; min-height: 0; display: flex; flex-direction: column; padding: 0; border: 0; border-radius: var(--radius-lg);
    background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  aside.lib.folded { width: 48px; align-items: center; padding-top: 8px; }
  .unfold { display: flex; flex-direction: column; align-items: center; gap: 10px; width: 40px; min-height: 0; padding: 10px 0; border-color: transparent; background: transparent; color: var(--text-2); font-size: 14px; font-weight: 600; }
  .unfold span { writing-mode: vertical-rl; }
  .unfold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  h2 { margin: 0 0 4px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  /* Après une suppression, un déplacement ou une copie : une ligne et « Annuler », sans boîte de confirmation. */
  .toast { position: absolute; z-index: 9; display: flex; align-items: center; gap: 12px; width: max-content; padding: 6px 6px 6px 16px; transform: translateX(-50%); border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); color: var(--text); font-size: 14px; }
  .toast button { flex: none; min-height: 32px; padding: 0 12px; font-weight: 600; color: var(--accent); }
  /* Alt + glisser dépose une copie : le curseur le dit, avec le « + » de la carte du glisser. */
  .canvas.copying { cursor: copy; }
  /* Projet vide : une carte en bas du schéma, qui dit quoi faire et offre le bouton pour le faire (docs/04-ux.md). */
  /* Projet neuf : le premier bouton, au bout du fil où se posera le premier circuit. Il couvre le « + » de cet
     endroit. */
  .first { position: absolute; z-index: 5; display: flex; flex-direction: column; align-items: center; gap: 4px; transform: translate(-50%, -12px); white-space: nowrap; }
  .msg { position: absolute; left: 16px; top: 16px; max-width: 520px; margin: 0; padding: 10px 12px; border: 1px solid #f0c4c0; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .note { margin-top: 16px; }
  /* Ce qu'on ajoute à l'endroit d'un « + » : un menu flottant, seul élément ombré. */
  .pop { position: fixed; z-index: 20; width: 360px; max-height: 460px; padding: 8px 12px 8px; border: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: var(--glass-shadow); overflow: auto; transform-origin: top left; }
  .pophead { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .pophead button { min-height: 32px; padding: 0 8px; }
  .pop h3 { margin: 8px 0 4px; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .popsearch { display: block; width: 100%; min-height: 36px; margin: 4px 0 4px; }
  .added { display: flex; gap: 8px; margin: 8px 0 4px; padding: 8px 10px; border-radius: var(--radius); background: var(--ok-bg); color: var(--ok); font-size: 14px; font-weight: 600; animation: added-in .16s var(--ease); }
  .added svg { flex: none; width: 16px; height: 16px; margin-top: 1px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .added .check { stroke-dasharray: 1.05; stroke-dashoffset: 1.05; animation: added-check .2s var(--ease) forwards; }
  @keyframes added-in { from { opacity: 0; transform: translateY(-3px); } }
  @keyframes added-check { to { stroke-dashoffset: 0; } }
  @media (prefers-reduced-motion: reduce) { .added, .added .check { animation: none; } .added .check { stroke-dashoffset: 0; } }
  .added small { display: block; font-weight: 400; color: var(--text-2); }
  .more { width: 100%; min-height: 36px; margin-top: 4px; border-color: var(--line); font-size: 14px; color: var(--accent); }
  .tiles { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; padding-bottom: 6px; }
  .tile { display: flex; flex-direction: column; align-items: center; gap: 4px; min-height: 84px; padding: 8px 2px; border-color: transparent; background: transparent; font-size: 14px; font-weight: 400; line-height: 1.2; text-align: center; transition: background-color .12s var(--ease); }
  .tile:hover { background: var(--hover); border-color: transparent; }
  .tile svg { width: 40px; height: 40px; flex: none; }
  .tile .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tile .sy :global(.fill) { fill: currentColor; }
  .tile .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
  /* Fenêtre étroite ou texte agrandi : l'aide de la barre passe à la ligne au lieu d'être coupée. */
  @container app (max-width: 820px) {
    .viewbar { flex-wrap: wrap; row-gap: 4px; }
    .viewbar .hint { flex-basis: 100%; white-space: normal; }
  }
</style>
