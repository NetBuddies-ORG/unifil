<script lang="ts">
  // L'application : l'écran d'accueil (projets récents), puis les étapes d'un projet. Écran « Installation » :
  // l'unifilaire dessiné par le cœur, les boutons + pour ajouter, un panneau de réglages et la vérification.
  // Même code sur le desktop et sur le web.
  import { onMount, tick, untrack } from 'svelte';
  import { createBridge, FileError, type CoreBridge, type Project as OpenProject, type Recent } from './lib/bridge';
  import { dictionary, t } from './lib/i18n';
  import { drawings, layingIcon, symbolSvg } from './lib/symbols.svelte';
  import Home, { type HomeActions } from './lib/Home.svelte';
  import Tour from './lib/Tour.svelte';
  import { lastDownload, libraryOpen, pushRecentKind, recentKinds, setLastDownload, setLibraryOpen, textSize } from './lib/prefs';
  import Library from './lib/Library.svelte';
  import Project from './lib/Project.svelte';
  import Dossier from './lib/Dossier.svelte';
  import Plan from './lib/Plan.svelte';
  import Unifilaire from './lib/Unifilaire.svelte';
  import AddSlots from './lib/AddSlots.svelte';
  import type { Command, Kind, Network, Reply, Target, View, SocketOption } from './lib/types';

  const BREAKERS = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
  const SECTIONS = [15, 25, 40, 60, 100, 160, 250, 350];
  // Arrivée : câble du compteur au tableau principal et disjoncteur du gestionnaire de réseau (command.rs).
  const SUPPLY_SECTIONS = [60, 100, 160, 250, 350];
  const METER_A = [25, 32, 40, 50, 63];
  const SENSITIVITIES = [30, 100, 300];
  const RATINGS = [25, 40, 63];
  const NETWORKS: Network[] = ['mono230', 'tri230', 'tri400_n'];
  const CATEGORIES = ['sockets', 'lighting', 'kitchen', 'heating', 'energy', 'other'];
  const SOCKET_OPTIONS: SocketOption[] = ['earth', 'child_safe', 'waterproof', 'switched'];
  // Lettres des options dans le nom d'un dessin de prise, dans l'ordre du cœur (`Point::socket_flags`).
  const SOCKET_LETTER: Record<SocketOption, string> = { earth: 'e', child_safe: 'c', waterproof: 'w', switched: 's' };

  const STEPS = ['project', 'installation', 'plan', 'dossier'] as const;
  let step = $state<(typeof STEPS)[number]>('installation');
  // Au lancement, l'accueil : on choisit son projet avant de travailler.
  let screen = $state<'home' | 'project'>('home');
  let recents = $state<Recent[]>([]);
  let bridge = $state<CoreBridge | null>(null);
  let view = $state<View | null>(null);
  let message = $state('');
  let selected = $state<Target | null>(null);
  // `at` : le menu insère entre deux points du circuit, à cette position.
  let popover = $state<{ target: Target; x: number; y: number; at?: number } | null>(null);
  // Glisser un symbole depuis la bibliothèque : `over` est l'endroit du schéma où il se brancherait.
  let drag = $state<{ key: string; x0: number; y0: number; x: number; y: number; active: boolean; over: Target | null } | null>(null);
  // Vue du schéma : position et zoom, comme dans les outils de dessin.
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let viewport = $state<HTMLElement | null>(null);
  let pan: { x: number; y: number; cx: number; cy: number; moved: boolean } | null = null;
  let spaceHeld = false;
  let swallowClick = false;
  // Cadrage : « Tout voir » se refait tout seul (schéma agrandi, fenêtre redimensionnée) tant que
  // l'utilisateur n'a pas déplacé la vue lui-même.
  const FIT_MAX = 1.6;
  const FIT_PAD = 40;
  /** Largeur du volet de réglages, posé sur le schéma quand quelque chose est choisi. */
  const PANEL_W = 320;
  let autoFit = true;
  let camGoal: { x: number; y: number; k: number } | null = null;
  let camAnim = 0;
  let vpRect = $state<DOMRect | null>(null);
  // Branche survolée : son bouton d'ajout s'ouvre. Un court délai évite qu'il se referme quand on va vers lui.
  let hover = $state<Target | null>(null);
  let hoverTimer: ReturnType<typeof setTimeout> | undefined;
  // Élément qui vient d'être ajouté : un bref éclair sur le schéma.
  let flash = $state<{ target: Target; n: number } | null>(null);
  let libOpen = $state(libraryOpen());
  let findingsOpen = $state(false);
  let helpOpen = $state(false);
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
  // Fermeture anormale signalée par l'enveloppe au lancement (desktop).
  let unclean = $state<{ path: string; name: string } | null>(null);
  let touring = $state(false);
  // Un fichier glissé au-dessus de la fenêtre (web : on l'ouvre nous-mêmes ; desktop : l'enveloppe s'en charge).
  let dropping = $state(false);
  // Web : rappel de télécharger quand le travail n'est gardé que par le navigateur depuis un moment.
  const REMIND_AFTER_MS = 15 * 60 * 1000;
  let remind = $state(false);

  onMount(async () => {
    bridge = await createBridge();
    // D'abord reprendre le projet gardé (web), puis seulement le reste.
    await bridge.init(today());
    // Le cœur écrit le dossier imprimé avec nos traductions : il ne contient aucun texte lui-même.
    view = (await bridge.send({ op: 'texts', texts: dictionary() })).view;
    if (textSize() !== 100) bridge.setZoom(textSize() / 100).catch(() => {});
    if (bridge.target === 'web' && !lastDownload()) setLastDownload(Date.now());
    await bridge.onExternalOpen?.((e) => {
      if (e.opened) { show(e.opened); if (e.opened.reply.ok) afterOpen(enter('installation')); }
      else if (e.error) message = t('error.' + e.error);
    });
    const start = await bridge.startup();
    if (start.unclean && start.unclean_name) unclean = { path: start.unclean, name: start.unclean_name };
    if (start.opened) { show(start.opened); if (start.opened.reply.ok) afterOpen(enter('installation')); }
    await loadRecents();
  });

  async function loadRecents() {
    if (!bridge) return;
    try {
      recents = await bridge.recent();
    } catch {
      recents = []; // liste illisible : l'accueil reste utilisable
    }
  }

  /** Retour à l'accueil : le projet en cours est d'abord écrit dans son fichier, puis refermé. */
  /** Section de l'accueil à l'arrivée : « Mes projets », ou les modèles depuis la carte d'un projet vide. */
  let homeStart = $state<'projects' | 'templates' | 'settings'>('projects');
  async function goHome(start: 'projects' | 'templates' | 'settings' = 'projects') {
    homeStart = start;
    await flush();
    await bridge?.home().catch(() => {});
    touring = false;
    popover = null;
    drag = null;
    findingsOpen = false;
    message = '';
    pdfNotice = '';
    screen = 'home';
    await loadRecents();
  }

  // Web : un seul projet, gardé par le navigateur. On n'en commence un autre que si celui-ci est dans un fichier
  // ou encore vide, pour ne rien perdre (docs/04-ux.md).
  const canNew = $derived.by(() => {
    if (bridge?.target !== 'web' || !view) return true;
    const m = view.document.meta;
    const blank = view.document.circuits.length === 0 && !m.address && !m.client && !m.responsible && !m.number;
    return !view.dirty || blank;
  });

  const errorText = (reply: Reply) => (reply.ok ? '' : t('error.' + (reply.error?.code ?? 'generic')));
  const fileError = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));

  async function send(request: Parameters<CoreBridge['send']>[0]) {
    if (!bridge) return false;
    const reply = await bridge.send(request);
    view = reply.view;
    message = errorText(reply);
    if (bridge.target === 'desktop' && reply.view.dirty) {
      clearTimeout(saveTimer);
      saveTimer = setTimeout(flush, SAVE_DELAY_MS);
    }
    // Pas de minuterie (processeur au repos) : le rappel se décide à chaque modification.
    if (bridge.target === 'web') remind = reply.view.dirty && reply.view.document.circuits.length > 0 && Date.now() - lastDownload() > REMIND_AFTER_MS;
    return reply.ok;
  }
  const run = (command: Command) => send({ op: 'apply', command });

  function show(project: OpenProject) {
    view = project.reply.view;
    fileName = project.name;
    message = errorText(project.reply);
  }

  /** Écrit tout de suite ce qui attend d'être enregistré (desktop). */
  async function flush() {
    clearTimeout(saveTimer);
    if (!bridge || bridge.target !== 'desktop' || !view?.dirty) return;
    saving = true;
    try {
      const project = await bridge.save();
      view = project.reply.view;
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
  async function fileAction(action: (b: CoreBridge) => Promise<OpenProject | null>, then?: () => void) {
    if (!bridge) return;
    await flush();
    try {
      const project = await action(bridge);
      if (!project) return;
      show(project);
      if (project.reply.ok) afterOpen(then);
    } catch (e) {
      message = fileError(e);
    }
  }
  function afterOpen(then?: () => void) {
    saveFailed = false;
    selected = null;
    popover = null;
    cam = null;
    autoFit = true;
    findingsOpen = false;
    unclean = null;
    then?.();
  }
  const enter = (first: (typeof STEPS)[number]) => () => { screen = 'project'; step = first; };
  const newProject = (template: string | null = null) => {
    const stem = template === 'example' ? t('templates.example') : template ? `${t('template.' + template)} ${today()}` : defaultName();
    return fileAction((b) => b.newProject(today(), stem, template), enter(template ? 'installation' : 'project'));
  };
  /** Un projet à partir d'un modèle personnel : son nom et la date pour le fichier, comme un modèle d'Unifil. */
  const newFromPersonal = (id: string, name: string) =>
    fileAction((b) => b.newProject(today(), `${name} ${today()}`, null, id), enter('installation'));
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
  const openRecent = (path: string) => fileAction((b) => b.openRecent!(path), enter('installation'));
  const saveCopy = () => fileAction((b) => b.saveAs(fileName ?? (doc?.meta.address || defaultName())), () => { if (bridge?.target === 'web') { setLastDownload(Date.now()); remind = false; } });

  const homeActions: HomeActions = {
    create: (template) => newProject(template),
    createPersonal: newFromPersonal,
    open: openProject,
    openRecent,
    duplicate: (r, mode) => {
      const v = Number(r.version) || 1;
      const stem = mode === 'version' ? t('home.versionStem', { name: r.name, v: v + 1 }) : t('home.clientStem', { name: r.name });
      fileAction((b) => b.duplicateRecent!(r.path, mode, today(), stem), enter(mode === 'version' ? 'project' : 'project'));
    },
    // Le PDF d'un projet récent, sans quitter l'accueil : on l'ouvre, on enregistre le PDF, on le referme.
    pdf: async (r) => {
      await fileAction((b) => b.openRecent!(r.path));
      if (!message) await exportPdf();
      await bridge?.home().catch(() => {});
      await loadRecents();
    },
    resume: enter('installation'),
    download: saveCopy,
    // Desktop : la visite se fait sur le projet d'exemple. Web : sur le projet du navigateur (on ne remplace pas le
    // travail gardé).
    tour: async () => {
      if (bridge?.target === 'web') enter('installation')();
      else await newProject('example');
      if (screen === 'project') { step = 'installation'; libOpen = true; touring = true; }
    },
    refresh: loadRecents,
    dismissUnclean: () => (unclean = null),
    offerChanged: async () => {
      if (bridge) view = (await bridge.send({ op: 'get' })).view;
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
    if (file && bridge?.openFile) await fileAction((b) => b.openFile!(file), enter('installation'));
  }
  const fileStatus = $derived(
    bridge?.target === 'web' ? t('file.browser') : saveFailed ? t('file.failed') : saving || view?.dirty ? t('file.saving') : t('file.saved'),
  );

  // Les dessins des symboles viennent du cœur avec la vue. La table ne change que quand une prise prend des
  // options qu'aucune autre n'avait (le cœur n'envoie que les variantes utilisées).
  let drawingNames = '';
  $effect(() => {
    if (!view) return;
    const names = Object.keys(view.symbols).join();
    if (names !== drawingNames) { drawingNames = names; drawings.map = view.symbols; }
  });

  async function exportPdf() {
    if (!bridge || pdfBusy) return;
    pdfBusy = true;
    pdfNotice = '';
    message = '';
    try {
      const name = await bridge.exportPdf(fileName ?? (doc?.meta.address || defaultName()));
      if (name) pdfNotice = t('dossier.pdfSaved', { name });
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
  const selPoint = $derived.by(() => {
    if (selected?.t !== 'point' || !doc) return null;
    for (const c of doc.circuits) { const p = c.points.find((x) => x.id === selected!.id); if (p) return { c, p }; }
    return null;
  });
  /** Le volet de réglages ne s'ouvre que pour un élément choisi : sinon, tout l'écran va au schéma. */
  const panelOpen = $derived(!!selected && (selected.t === 'meter' || (selected.t === 'surge' && !!doc?.surge) || !!selDiff || !!selBoard || !!selCircuit || !!selPoint));
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const popHits = $derived(popQuery.trim() && view ? view.catalog.map((k) => k.key).filter((key) => norm(t('kind.' + key)).includes(norm(popQuery.trim()))) : []);
  const popRecent = $derived(view ? recent.filter((key) => view!.catalog.some((k) => k.key === key)) : []);
  const popCommon = $derived(COMMON.filter((key) => !popRecent.includes(key)));
  // Le menu d'un circuit suit son bouton, qui descend à chaque ajout ; les autres restent où on les a ouverts.
  const popPos = $derived.by(() => {
    if (!popover) return null;
    const W = 360, H = popH || 460, target = popover.target;
    let x = popover.x, y = popover.y;
    const at = popover.at;
    const p = target.t !== 'circuit' ? undefined
      : at !== undefined ? view?.scene.inserts.find((q) => q.circuit === target.id && q.at === at)
      : view?.scene.plus.find((q) => q.target.t === 'circuit' && q.target.id === target.id);
    // À droite des symboles du circuit, pour voir arriver ce qu'on ajoute.
    if (p && cam && vpRect) { x = vpRect.left + cam.x + (p.x + 84) * cam.k; y = vpRect.top + cam.y + p.y * cam.k; }
    return { left: Math.max(8, Math.min(x, window.innerWidth - W - 8)), top: Math.max(8, Math.min(y - 28, window.innerHeight - H - 8)) };
  });
  const grid = $derived(cam ? 24 * cam.k * (cam.k < 0.6 ? 2 : 1) : 24);
  const worst = $derived(view?.findings.some((f) => f.severity !== 'warning') ? 'bad' : view?.findings.length ? 'warn' : 'ok');
  const focusIn = (node: HTMLElement) => { node.focus({ preventScroll: true }); };
  const kindOf = (key: string): Kind | undefined => view?.catalog.find((k) => k.key === key);
  const letterOf = (id: number | null) => (view && id !== null ? view.labels.circuits[String(id)] ?? '' : '');
  const section = (x10: number) => String(x10 / 10).replace('.', ',') + ' mm²';

  // Ce qui se branche à l'endroit d'un « + » : la même logique que dans la maquette.
  const popDiff = $derived(popover?.target.t === 'differential' && doc ? doc.differentials.find((d) => d.id === popover!.target.id) ?? null : null);

  // Ce qui se branche où : un différentiel après le compteur ou sous un différentiel de tête,
  // un circuit sous un différentiel, tout le reste dans un circuit.
  function accepts(target: Target, key: string): boolean {
    if (!doc) return false;
    if (key === 'differential') return target.t === 'meter' || target.t === 'board' || (target.t === 'differential' && doc.differentials.find((d) => d.id === target.id)?.parent === null);
    if (key === 'circuit') return target.t === 'differential' || target.t === 'board';
    if (key === 'board') return target.t === 'circuit' && !fedBoard(target.id) && !!doc.circuits.find((c) => c.id === target.id && c.points.length === 0);
    if (key === 'surge_arrester') return target.t === 'meter';
    if (key.startsWith('control_') || key.startsWith('device_')) {
      if (target.t !== 'point') return false;
      const p = doc.circuits.flatMap((c) => c.points).find((x) => x.id === target.id);
      const light = !!p && !!kindOf(p.kind)?.light;
      if (key.startsWith('control_')) return light;
      return !!p && (light || !view!.devices.find((d) => 'device_' + d.key === key)?.light_only);
    }
    return target.t === 'circuit';
  }
  // Remonte de l'endroit visé vers son circuit puis son différentiel : lâcher une prise sur une prise l'ajoute à son circuit.
  function resolve(target: Target | null, key: string): Target | null {
    if (key === 'surge_arrester') return { t: 'meter', id: 0 }; // il protège tout le tableau : où qu'on le lâche
    if (!target || !doc) return null;
    const chain: Target[] = [target];
    if (target.t === 'point') {
      const c = doc.circuits.find((x) => x.points.some((p) => p.id === target.id));
      if (c) chain.push({ t: 'circuit', id: c.id });
    }
    const circuit = chain.find((x) => x.t === 'circuit');
    const owner = circuit ? doc.circuits.find((x) => x.id === circuit.id) : undefined;
    if (owner) chain.push({ t: isBoard(owner.differential) ? 'board' : 'differential', id: owner.differential });
    return chain.find((x) => accepts(x, key)) ?? null;
  }
  function where(key: string) {
    if (key === 'differential' || key === 'circuit') return t('where.' + key);
    if (key === 'board') return t('board.addHelp');
    if (key.startsWith('control_')) return t('where.control');
    if (key.startsWith('device_')) return t(view?.devices.find((d) => 'device_' + d.key === key)?.light_only ? 'where.deviceLight' : 'where.device');
    return t('where.point');
  }

  const flashOn = (target: Target) => (flash = { target, n: (flash?.n ?? 0) + 1 });

  /** Ajoute `key` à l'endroit visé. `keepOpen` : le menu d'ajout reste ouvert pour enchaîner (points d'un circuit). */
  async function addTo(target: Target, key: string, keepOpen = false, at?: number) {
    if (!doc) return;
    if (!keepOpen) popover = null;
    if (key === 'differential') {
      const before = new Set(doc.differentials.map((d) => d.id));
      if (await run({ type: 'add_differential', parent: target.t === 'differential' ? target.id : null, board: target.t === 'board' ? target.id : null })) {
        const added = view!.document.differentials.find((d) => !before.has(d.id));
        if (added) { selected = { t: 'differential', id: added.id }; flashOn(selected); }
      }
    } else if (key === 'circuit') {
      const before = new Set(doc.circuits.map((c) => c.id));
      if (await run({ type: 'add_circuit', differential: target.id })) {
        const added = view!.document.circuits.find((c) => !before.has(c.id));
        if (added) { selected = { t: 'circuit', id: added.id }; flashOn(selected); }
      }
    } else if (key === 'board') {
      await addBoard(target.id);
    } else if (key === 'surge_arrester') {
      if (await run({ type: 'set_surge', on: true })) { selected = { t: 'surge', id: 0 }; flashOn(selected); }
    } else if (key.startsWith('control_')) {
      if (await run({ type: 'set_control', point: target.id, control: key.slice('control_'.length) })) { selected = target; flashOn(target); }
    } else if (key.startsWith('device_')) {
      if (await run({ type: 'set_device', point: target.id, device: key.slice('device_'.length) })) { selected = target; flashOn(target); }
    } else {
      const before = new Set(doc.circuits.flatMap((c) => c.points.map((p) => p.id)));
      const command: Command = at === undefined ? { type: 'add_point', circuit: target.id, kind: key } : { type: 'insert_point', circuit: target.id, kind: key, at };
      if (await run(command)) {
        selected = { t: 'circuit', id: target.id };
        // Le suivant s'insère après celui-ci : on garde l'ordre dans lequel on les ajoute.
        if (keepOpen && at !== undefined && popover) popover = { ...popover, at: at + 1 };
        pushRecentKind(key);
        recent = recentKinds();
        if (keepOpen) popAdded = t('pop.added', { letter: letterOf(target.id), kind: t('kind.' + key) });
        const added = view!.document.circuits.flatMap((c) => c.points).find((p) => !before.has(p.id));
        if (added) {
          flashOn({ t: 'point', id: added.id });
          await tick();
          if (!autoFit) ensureVisible({ t: 'point', id: added.id });
        }
      }
    }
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
  const addHere = (key: string) => { if (popover) addTo(popover.target, key, popover.target.t === 'circuit', popover.at); };

  /** Ouvre le menu d'ajout d'un bouton du schéma ; un second clic le referme. */
  function openAdd(target: Target, anchor: DOMRect, at?: number) {
    if (swallowClick) return;
    if (popover && popover.target.t === target.t && popover.target.id === target.id && popover.at === at) { popover = null; return; }
    selected = target;
    findingsOpen = false;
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
    return slot.t === 'circuit' && x.t === 'point' && doc.circuits.some((c) => c.id === slot.id && c.points.some((p) => p.id === x.id));
  }
  function slotOpen(slot: Target, index: number): boolean {
    if (!doc || !view || drag?.active) return false;
    // Un différentiel sans circuit a deux boutons (bout du rail, colonne vide) : seul le dernier s'ouvre.
    if (view.scene.plus.some((p, i) => i > index && p.target.t === slot.t && p.target.id === slot.id)) return false;
    if (branchIs(hover, slot) || branchIs(selected, slot)) return true;
    // Une branche encore vide garde son bouton ouvert : c'est la suite évidente.
    if (slot.t === 'meter') return doc.differentials.length === 0;
    if (slot.t === 'differential') return !doc.circuits.some((c) => c.differential === slot.id) && !doc.differentials.some((d) => d.parent === slot.id);
    if (slot.t === 'board') return !doc.circuits.some((c) => c.differential === slot.id) && !doc.differentials.some((d) => d.board === slot.id);
    return slot.t === 'circuit' && doc.circuits.some((c) => c.id === slot.id && c.points.length === 0);
  }
  const slotLabel = (slot: Target) =>
    slot.t === 'meter' ? t('add.differential') : slot.t === 'board' ? t('add.inBoard', { name: boardName(slot.id) }) : slot.t === 'differential' ? t('add.circuit') : t('add.toCircuit', { letter: letterOf(slot.id) });
  // Projet sans circuit : le tableau de départ est en place, il manque le premier circuit.
  const startDiff = $derived(doc && doc.circuits.length === 0 ? (doc.differentials.find((d) => d.parent !== null) ?? doc.differentials[0] ?? null) : null);
  /** Ajoute le premier circuit, puis ouvre tout de suite son menu d'ajout. */
  async function firstCircuit() {
    if (!startDiff) return;
    await addTo({ t: 'differential', id: startDiff.id }, 'circuit');
    const c = view?.document.circuits[0];
    if (!c || !vpRect) return;
    await tick();
    openAdd({ t: 'circuit', id: c.id }, new DOMRect(vpRect.left, vpRect.top, 40, 40));
  }
  /** Les repères d'insertion d'un circuit n'apparaissent que sur la branche survolée ou choisie. */
  const showInserts = (circuit: number) => !drag?.active && (branchIs(hover, { t: 'circuit', id: circuit }) || branchIs(selected, { t: 'circuit', id: circuit }));
  const insertLabel = (circuit: number, at: number) => t('add.insertBetween', { a: at, b: at + 1, letter: letterOf(circuit) });
  function hoverBranch(target: Target | null) {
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

  function targetAt(x: number, y: number): Target | null {
    const el = document.elementFromPoint(x, y)?.closest('[data-t]') as HTMLElement | SVGElement | null;
    return el && viewport?.contains(el) ? { t: el.dataset.t as Target['t'], id: Number(el.dataset.id) } : null;
  }

  // --- vue : zoom et déplacement
  const reducedMotion = () => window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  /** Va vers une vue : en glissant doucement, sauf pour un geste direct ou si le système limite les animations. */
  function moveTo(next: { x: number; y: number; k: number }, animate = true) {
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
  /** Largeur visible du schéma : le volet de réglages en cache la droite. */
  const roomW = () => (viewport?.clientWidth ?? 0) - (panelOpen ? PANEL_W : 0);
  function fit(animate = true) {
    if (!viewport || !view) return;
    const { width: w, height: h } = view.scene;
    const W = roomW(), H = viewport.clientHeight;
    const k = Math.max(0.25, Math.min(FIT_MAX, (W - 2 * FIT_PAD) / w, (H - 2 * FIT_PAD) / h));
    autoFit = true;
    // Un peu au-dessus du centre : l'œil place le milieu d'une page plus haut que son milieu exact.
    moveTo({ k, x: Math.max(FIT_PAD / 2, (W - w * k) / 2), y: Math.max(FIT_PAD / 2, (H - h * k) * 0.45) }, animate);
  }
  function zoomAt(factor: number, cx?: number, cy?: number, animate = false) {
    if (!viewport || !cam) return;
    const base = camGoal ?? cam;
    takeView();
    const r = viewport.getBoundingClientRect();
    const px = (cx ?? r.left + roomW() / 2) - r.left, py = (cy ?? r.top + r.height / 2) - r.top;
    const k = Math.max(0.25, Math.min(3, base.k * factor));
    moveTo({ k, x: px - (px - base.x) * k / base.k, y: py - (py - base.y) * k / base.k }, animate);
  }
  /** Amène un élément dans la partie visible (hors du volet de réglages), sans changer le zoom. */
  function ensureVisible(target: Target) {
    if (!viewport || !view || !cam) return;
    const hit = view.scene.hits.find((h) => h.target.t === target.t && h.target.id === target.id);
    if (!hit) return;
    const c = camGoal ?? cam, m = 24, W = roomW(), H = viewport.clientHeight;
    const x1 = c.x + hit.x * c.k, y1 = c.y + hit.y * c.k, y2 = y1 + hit.h * c.k;
    // Un circuit, ou l'un de ses points : son bouton « Ajouter au circuit… », qui s'ouvre vers la droite, reste visible aussi.
    const circuit = target.t === 'circuit' ? target.id : target.t === 'point' ? doc?.circuits.find((x) => x.points.some((p) => p.id === target.id))?.id : undefined;
    const slot = circuit === undefined ? undefined : view.scene.plus.find((p) => p.target.t === 'circuit' && p.target.id === circuit);
    const x2 = Math.max(x1 + hit.w * c.k, slot ? c.x + slot.x * c.k + 190 : 0);
    let dx = 0, dy = 0;
    if (x2 > W - m) dx = W - m - x2;
    if (x1 + dx < m) dx = m - x1;
    if (y2 > H - m) dy = H - m - y2;
    if (y1 + dy < m) dy = m - y1;
    if (!dx && !dy) return;
    autoFit = false;
    moveTo({ ...c, x: c.x + dx, y: c.y + dy });
  }
  $effect(() => { if (viewport && view && !cam) fit(false); });
  // Le schéma change de taille (ajout, suppression) : « Tout voir » de nouveau, si la vue n'a pas été prise en main.
  let sceneSize = '';
  $effect(() => {
    const size = view ? `${view.scene.width}x${view.scene.height}` : '';
    if (size === sceneSize) return;
    const first = !sceneSize;
    sceneSize = size;
    if (!first) untrack(() => { if (autoFit && cam) fit(); });
  });
  // La zone du schéma change de taille (fenêtre, bibliothèque repliée) : on recadre, ou on garde le centre.
  $effect(() => {
    const el = viewport;
    if (!el) return;
    let w = el.clientWidth;
    const ro = new ResizeObserver(() => {
      vpRect = el.getBoundingClientRect();
      const dw = el.clientWidth - w;
      w = el.clientWidth;
      untrack(() => { if (!cam) return; if (autoFit) fit(false); else if (dw) cam = { ...cam, x: cam.x + dw / 2 }; });
    });
    ro.observe(el);
    return () => ro.disconnect();
  });
  // L'élément choisi ne reste pas caché sous le volet de réglages.
  $effect(() => { const s = selected; if (s && panelOpen) untrack(() => ensureVisible(s)); });
  $effect(() => { if (step !== 'installation') { cam = null; popover = null; drag = null; } });
  $effect(() => {
    // La molette doit pouvoir empêcher le défilement de la page : écouteur non passif.
    const el = viewport; if (!el) return;
    const onwheel = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      popover = null;
      if (e.ctrlKey || e.metaKey) zoomAt(Math.exp(-e.deltaY * 0.002), e.clientX, e.clientY);
      else { takeView(); cam = { ...cam, x: cam.x - (e.shiftKey ? e.deltaY : e.deltaX), y: cam.y - (e.shiftKey ? 0 : e.deltaY) }; }
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  function viewportDown(e: PointerEvent) {
    if (!cam) return;
    const onElement = (e.target as Element).closest('[data-t], .empty');
    if (e.button === 1 || (e.button === 0 && (spaceHeld || e.ctrlKey || !onElement))) {
      pan = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false };
      e.preventDefault();
    }
  }
  function pointerMove(e: PointerEvent) {
    if (pan && cam) {
      const dx = e.clientX - pan.x, dy = e.clientY - pan.y;
      if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
      if (pan.moved) { takeView(); cam = { ...cam, x: pan.cx + dx, y: pan.cy + dy }; }
      return;
    }
    if (!drag) return;
    const active = drag.active || Math.hypot(e.clientX - drag.x0, e.clientY - drag.y0) >= 6;
    if (active && !drag.active) popover = null;
    drag = { ...drag, x: e.clientX, y: e.clientY, active, over: active ? resolve(targetAt(e.clientX, e.clientY), drag.key) : null };
  }
  function pointerUp(e: PointerEvent) {
    if (pan) {
      if (pan.moved) { swallowClick = true; setTimeout(() => (swallowClick = false), 0); }
      pan = null;
      return;
    }
    if (!drag) return;
    const d = drag;
    drag = null;
    if (!d.active) return; // simple clic : géré par `pick`
    swallowClick = true; setTimeout(() => (swallowClick = false), 0);
    const inside = viewport?.contains(document.elementFromPoint(e.clientX, e.clientY));
    const target = d.over ?? (inside ? resolve(null, d.key) : null);
    if (target) addTo(target, d.key); else if (inside) message = where(d.key);
  }

  async function remove(command: Command) {
    if (await run(command)) selected = null;
  }

  const typing = (e: KeyboardEvent) => /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName);
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      // Du plus passager au plus durable : menu, listes du bas, puis la sélection.
      if (popover || drag) { popover = null; drag = null; }
      else if (findingsOpen || helpOpen) { findingsOpen = false; helpOpen = false; }
      else if (screen === 'project' && step === 'installation' && !touring && !typing(e)) selected = null;
      return;
    }
    // Raccourcis habituels, jamais nécessaires : Ctrl/Cmd + S enregistre (télécharge sur le web), Ctrl/Cmd + O ouvre.
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 's' || e.key === 'o' || e.key === 'n')) {
      e.preventDefault();
      if (e.key === 'o') openProject();
      else if (e.key === 'n') { if (screen === 'home' && canNew) newProject(); }
      else if (bridge?.target === 'desktop') flush();
      else saveCopy();
      return;
    }
    if (typing(e)) return;
    if (e.code === 'Space') { spaceHeld = true; e.preventDefault(); }
    if (e.shiftKey && e.code === 'Digit1') fit();
  }
  function onkeyup(e: KeyboardEvent) {
    if (e.code === 'Space') spaceHeld = false;
  }
</script>

<svelte:window onkeydown={onkey} onkeyup={onkeyup} onpointermove={pointerMove} onpointerup={pointerUp}
  ondragover={dragOver} ondragleave={(e) => { if (!e.relatedTarget) dropping = false; }} ondrop={drop} />

{#snippet tile(key: string, perBox = 1)}
  <button class="tile" onclick={() => addHere(key)}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key, perBox)}</g></svg>
    <span>{t('kind.' + key)}</span>
  </button>
{/snippet}

{#if screen === 'project'}
<header class="bar topbar">
  <div class="left">
    <button class="quiet back" onclick={() => goHome()}>‹ {t('home.back')}</button>
    <span class="sepv" aria-hidden="true"></span>
    <button class="quiet file" title={t('file.show')} onclick={() => (step = 'project')}>
      <span class="fname">{fileName ?? (doc?.meta.address || t('home.untitled'))}</span>
      <span class="fstate" class:failed={saveFailed} class:busy={!saveFailed && (bridge?.target === 'web' || saving || !!view?.dirty)}><i></i>{fileStatus}</span>
    </button>
  </div>
  <nav class="steps">
    {#each STEPS as name, i}
      <button class:on={step === name} aria-current={step === name ? 'step' : undefined} onclick={() => (step = name)}>
        <span class="n">{i + 1}</span>{t('step.' + name)}{#if name === 'installation' && view?.findings.length}<span class="badge">{view.findings.length}</span>{/if}
      </button>
    {/each}
  </nav>
  <div class="right">
    <button class="quiet" disabled={!view?.can_undo} onclick={() => send({ op: 'undo' })}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.5 4.5 11 9 15.5M5 11h9.5a4.5 4.5 0 0 1 0 9H11" /></svg>{t('action.undo')}
    </button>
    <button class="quiet" disabled={!view?.can_redo} onclick={() => send({ op: 'redo' })}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6.5 19.5 11 15 15.5M19 11H9.5a4.5 4.5 0 0 0 0 9H13" /></svg>{t('action.redo')}
    </button>
  </div>
</header>
{/if}

<!-- Toujours présent (vide le plus souvent) : le rappel du web s'insère sans décaler la page. -->
<div>{#if remind && screen === 'project'}<div class="remind" role="status">{t('web.reminder')} <button onclick={saveCopy}>{t('file.download')}</button></div>{/if}</div>

<div class="content">
{#if !view || !doc || !bridge}
  <p class="loading">{t('loading')}</p>
{:else if screen === 'home'}
  <Home {bridge} {view} {recents} {canNew} {message} {unclean} start={homeStart} actions={homeActions} />
{:else if step === 'project'}
  <Project meta={doc.meta} {run} onnext={() => (step = 'installation')} target={bridge.target} {fileName} {message} onsavecopy={saveCopy} onsavetemplate={saveTemplate} />
{:else if step === 'plan'}
  <Plan {view} {run} {message} />
{:else if step === 'dossier'}
  <Dossier {view} busy={pdfBusy} notice={pdfNotice} {message} onpdf={exportPdf}
    onlicence={bridge.target === 'desktop' ? () => goHome('settings') : undefined}
    onpaper={(a3) => { pdfNotice = ''; run({ type: 'set_paper', a3 }); }} onfix={() => (step = 'installation')} />
{:else}
  <main>
    {#if libOpen}
      <aside class="lib">
        <Library catalog={view.catalog} controls={view.controls} devices={view.devices} onpick={pick} oncollapse={() => { libOpen = false; setLibraryOpen(false); }}
          ondragstart={(key, e) => { drag = { key, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, over: null }; }} />
      </aside>
    {:else}
      <aside class="lib folded">
        <button class="unfold" title={t('library.show')} aria-label={t('library.show')} onclick={() => { libOpen = true; setLibraryOpen(true); }}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg><span>{t('library.title')}</span>
        </button>
      </aside>
    {/if}

    <div class="work">
      <div class="stage">
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <section class="canvas" class:dragging={drag?.active} bind:this={viewport} onpointerdown={viewportDown}
          style="background-position: {cam?.x ?? 0}px {cam?.y ?? 0}px; background-size: {grid}px {grid}px"
          onclick={(e) => { if (swallowClick) return; findingsOpen = false; helpOpen = false; if (!(e.target as Element).closest('[data-t]')) { selected = null; popover = null; } }}>
          {#if cam}
            <div class="sheet" style="transform: translate({cam.x}px, {cam.y}px) scale({cam.k})">
              <Unifilaire scene={view.scene} {selected} {flash} droppable={drag?.active ? (target) => accepts(target, drag!.key) : null} over={drag?.over ?? null}
                onselect={(target) => { if (swallowClick) return; selected = target; popover = null; }} onhover={hoverBranch} />
            </div>
            <AddSlots scene={view.scene} {cam} open={slotOpen} label={slotLabel} over={drag?.over ?? null} active={popover?.at === undefined ? popover?.target ?? null : null}
              inserts={showInserts} {insertLabel} activeInsert={popover?.at !== undefined ? { circuit: popover.target.id, at: popover.at } : null} onadd={openAdd} />
          {/if}
          {#if cam && startDiff && !drag?.active}
            <div class="empty" role="note">
              <b>{t('empty.title')}</b>
              <p>{t('empty.text')}</p>
              <div class="emptyactions">
                <button class="primary" onclick={(e) => { e.stopPropagation(); firstCircuit(); }}>{t('add.circuit')}</button>
                <button onclick={(e) => { e.stopPropagation(); goHome('templates'); }}>{t('empty.template')}</button>
              </div>
            </div>
          {/if}
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
        </section>

        {#if panelOpen}
          <aside class="panel">
            <button class="quiet close" title={t('panel.close')} aria-label={t('panel.close')} onclick={() => { selected = null; popover = null; }}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
            </button>
          {#if selected?.t === 'meter'}
            <h2>{t('target.meter')}</h2>
            <label class="f">{t('network.label')}
              <select value={doc.network} onchange={(e) => run({ type: 'set_network', network: e.currentTarget.value as Network })}>
                {#each NETWORKS as n}<option value={n}>{t('network.' + n)}</option>{/each}
              </select>
            </label>
            <label class="chk"><input type="checkbox" checked={doc.surge} onchange={(e) => run({ type: 'set_surge', on: e.currentTarget.checked })} /> {t('surge.add')}</label>
            {@const sp = doc.supply}
            <h3>{t('supply.title')}</h3>
            <label class="f">{t('supply.cable')}
              <select value={sp.cable} onchange={(e) => run({ type: 'set_supply', cable: e.currentTarget.value, section_x10: sp.section_x10, laying: sp.laying, meter_a: sp.meter_a })}>
                {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.section')}
              <select value={sp.section_x10} onchange={(e) => run({ type: 'set_supply', cable: sp.cable, section_x10: +e.currentTarget.value, laying: sp.laying, meter_a: sp.meter_a })}>
                {#each SUPPLY_SECTIONS as x}<option value={x}>{section(x)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.laying')}
              <select value={sp.laying} onchange={(e) => run({ type: 'set_supply', cable: sp.cable, section_x10: sp.section_x10, laying: e.currentTarget.value, meter_a: sp.meter_a })}>
                {#each view.layings as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.meter')}
              <select value={sp.meter_a ?? ''} onchange={(e) => run({ type: 'set_supply', cable: sp.cable, section_x10: sp.section_x10, laying: sp.laying, meter_a: e.currentTarget.value ? +e.currentTarget.value : null })}>
                <option value="">{t('supply.meterUnknown')}</option>
                {#each METER_A as a}<option value={a}>{a} A</option>{/each}
              </select>
            </label>
            <p class="muted">{t('supply.help')}</p>
          {:else if selected?.t === 'surge' && doc.surge}
            <h2>{t('target.surge')}</h2>
            <p class="muted">{t('surge.where')}</p>
            <p class="muted">{t('point.legend')}</p>
            <button class="danger" onclick={() => remove({ type: 'set_surge', on: false })}>{t('action.remove')}</button>
          {:else if selDiff}
            {@const d = selDiff}
            <h2>{t('target.differential')}</h2>
            <p class="muted">{d.parent === null ? t('differential.head') : t('differential.child')}{#if d.board !== doc.boards[0]?.id} · {boardName(d.board)}{/if}</p>
            <label class="f">{t('differential.sensitivity')}
              <select value={d.sensitivity_ma} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: +e.currentTarget.value, kind: d.kind, rating_a: d.rating_a })}>
                {#each SENSITIVITIES as s}<option value={s}>{s} mA</option>{/each}
              </select>
            </label>
            <label class="f">{t('differential.type')}
              <select value={d.kind} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: e.currentTarget.value as 'A' | 'B', rating_a: d.rating_a })}>
                <option value="A">Type A</option><option value="B">Type B</option>
              </select>
            </label>
            <label class="f">{t('differential.rating')}
              <select value={d.rating_a} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: d.kind, rating_a: +e.currentTarget.value })}>
                {#each RATINGS as a}<option value={a}>{a} A</option>{/each}
              </select>
            </label>
            <button class="danger" onclick={() => remove({ type: 'remove_differential', differential: d.id })}>{t('action.remove')}</button>
          {:else if selBoard}
            {@const b = selBoard}
            <h2>{t('target.board')}</h2>
            <label class="f">{t('board.name')}
              <input value={b.name} placeholder={b.feed === null ? t('board.main') : ''} maxlength="40" onchange={(e) => run({ type: 'rename_board', board: b.id, name: e.currentTarget.value })} />
            </label>
            {#if b.feed !== null}
              {@const feed = b.feed}
              <p class="muted">{t('board.fedBy', { letter: letterOf(feed) })}</p>
              <button onclick={() => { selected = { t: 'circuit', id: feed }; }}>{t('board.openFeed', { letter: letterOf(feed) })}</button>
              <p class="muted">{t('board.covered')}</p>
              <button onclick={() => addTo({ t: 'board', id: b.id }, 'differential')}>{t('board.differential')}</button>
              {#if doc.circuits.some((c) => c.differential === b.id) || doc.differentials.some((d) => d.board === b.id)}
                <p class="muted">{t('board.removeHelp')}</p>
              {:else}
                <button class="danger" onclick={() => remove({ type: 'remove_board', board: b.id })}>{t('action.remove')}</button>
              {/if}
            {/if}
          {:else if selCircuit}
            {@const c = selCircuit}
            <h2>{t('circuit.title', { letter: letterOf(c.id) })}</h2>
            <label class="f">{t('circuit.name')}
              <input value={c.name} onchange={(e) => run({ type: 'rename_circuit', circuit: c.id, name: e.currentTarget.value })} />
            </label>
            <label class="f">{t('circuit.breaker')}
              <select value={c.breaker_a} onchange={(e) => run({ type: 'set_breaker', circuit: c.id, amps: +e.currentTarget.value })}>
                {#each BREAKERS as a}<option value={a}>{a} A</option>{/each}
              </select>
            </label>
            <label class="f">{t('circuit.section')}
              <select value={c.section_x10} onchange={(e) => run({ type: 'set_section', circuit: c.id, section_x10: +e.currentTarget.value })}>
                {#each SECTIONS as s}<option value={s}>{section(s)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('circuit.cable')}
              <select value={c.cable} onchange={(e) => run({ type: 'set_cable', circuit: c.id, cable: e.currentTarget.value })}>
                {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
              </select>
            </label>
            <div class="f">{t('circuit.laying')}
              <div class="layings">
                {#each view.layings as l (l.key)}
                  <button class:on={c.laying === l.key} aria-pressed={c.laying === l.key} onclick={() => run({ type: 'set_laying', circuit: c.id, laying: l.key })}>
                    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html layingIcon(l.key)}</g></svg><span>{t('laying.' + l.key)}</span>
                  </button>
                {/each}
              </div>
            </div>
            {#if doc.network !== 'mono230'}
              <label class="chk"><input type="checkbox" checked={c.three_phase} onchange={(e) => run({ type: 'set_three_phase', circuit: c.id, on: e.currentTarget.checked })} /> {t('circuit.threePhase')}</label>
            {/if}
            {@const fed = fedBoard(c.id)}
            {#if fed}
              <p class="muted">{t('board.feeds', { name: fed.name })}</p>
              <button onclick={() => { selected = { t: 'board', id: fed.id }; }}>{t('board.open')}</button>
            {:else}
              {#if c.points.length === 0}
                <p class="muted">{t('board.addHelp')}</p>
                <button onclick={() => addBoard(c.id)}>{t('board.add')}</button>
              {/if}
              <button class="danger" onclick={() => remove({ type: 'remove_circuit', circuit: c.id })}>{t('action.remove')}</button>
            {/if}
          {:else if selPoint}
            {@const p = selPoint.p}
            <h2>{view.labels.points[String(p.id)]} · {t('kind.' + p.kind)}</h2>
            <p class="muted">{t('circuit.title', { letter: letterOf(selPoint.c.id) })}</p>
            {#if kindOf(p.kind)?.socket}
              <label class="f">{t('point.perBox')}
                <select value={p.per_box} onchange={(e) => run({ type: 'set_per_box', point: p.id, per_box: +e.currentTarget.value })}>
                  {#each [1, 2, 3, 4] as n}<option value={n}>{t('point.perBox.' + n)}</option>{/each}
                </select>
              </label>
              <fieldset class="opts">
                <legend>{t('socket.options')}</legend>
                {#each SOCKET_OPTIONS as option}
                  <label class="chk"><input type="checkbox" checked={p[option]} onchange={(e) => run({ type: 'set_socket_option', point: p.id, option, on: e.currentTarget.checked })} /> {t('socket.' + option)}</label>
                {/each}
              </fieldset>
            {/if}
            {#if !kindOf(p.kind)?.dedicated}
              <label class="f">{kindOf(p.kind)?.socket ? t('point.boxes') : t('point.quantity')}
                <select value={p.quantity} onchange={(e) => run({ type: 'set_quantity', point: p.id, quantity: +e.currentTarget.value })}>
                  {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}<option value={n}>x{n}</option>{/each}
                </select>
              </label>
              {#if p.quantity > 1}
                <label class="chk"><input type="checkbox" checked={p.side_by_side} onchange={(e) => run({ type: 'set_side_by_side', point: p.id, on: e.currentTarget.checked })} /> {t('point.sideBySide')}</label>
              {/if}
            {/if}
            {#if kindOf(p.kind)?.light}
              <label class="f">{t('point.control')}
                <select value={p.control ?? ''} onchange={(e) => run({ type: 'set_control', point: p.id, control: e.currentTarget.value || null })}>
                  <option value="">{t('point.noControl')}</option>
                  {#each view.controls as k}<option value={k.key}>{t('kind.control_' + k.key)}</option>{/each}
                </select>
              </label>
              {#if p.control === 'pushbutton'}
                <label class="f">{t('point.buttons')}
                  <select value={p.buttons} onchange={(e) => run({ type: 'set_buttons', point: p.id, buttons: +e.currentTarget.value })}>
                    {#each [1, 2, 3, 4, 5, 6] as n}<option value={n}>{n}</option>{/each}
                  </select>
                </label>
              {/if}
            {/if}
            <label class="f">{t('point.device')}
              <select value={p.device ?? ''} onchange={(e) => run({ type: 'set_device', point: p.id, device: e.currentTarget.value || null })}>
                <option value="">{t('point.noDevice')}</option>
                {#each view.devices.filter((d) => !d.light_only || kindOf(p.kind)?.light) as d}<option value={d.key}>{t('kind.device_' + d.key)}</option>{/each}
              </select>
            </label>
            {#if kindOf(p.kind)?.official === null || (p.device && view.devices.find((d) => d.key === p.device)?.official === null) || (kindOf(p.kind)?.socket && view.scene.legend.includes('socket/1:' + SOCKET_OPTIONS.filter((o) => p[o]).map((o) => SOCKET_LETTER[o]).join('')))}<p class="muted">{t('point.legend')}</p>{/if}
            <button class="danger" onclick={() => remove({ type: 'remove_point', point: p.id })}>{t('action.remove')}</button>
          {/if}
          </aside>
        {/if}
      </div>

      <!-- Barre d'état : la vérification à gauche, la vue à droite (docs/04-ux.md, « Structure de l'interface »). -->
      <footer class="status">
        <div class="pin">
          <button class="checks {worst}" aria-expanded={findingsOpen} title={t('status.findings')} onclick={() => { findingsOpen = !findingsOpen; helpOpen = false; }}>
            <i></i>{view.findings.length ? t(view.findings.length > 1 ? 'home.toFixN' : 'home.toFix', { n: view.findings.length }) : t('findings.none')}
            <svg class="chev" class:open={findingsOpen} viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6" /></svg>
          </button>
          {#if findingsOpen}
            <div class="drawer" role="region" aria-label={t('findings.title')}>
              <h2>{t('findings.title')}</h2>
              {#each view.findings as f}
                <button class="finding" class:warn={f.severity === 'warning'} onclick={() => { findingsOpen = false; if (f.code.startsWith('missing_')) step = 'project'; else if (f.code === 'points_to_place') step = 'plan'; selected = f.circuit !== null ? { t: 'circuit', id: f.circuit } : f.differential !== null ? { t: 'differential', id: f.differential } : null; }}>
                  <span>{t('finding.' + f.code, { letter: letterOf(f.circuit), value: f.value, limit: f.limit })}</span>
                  <small>{f.reference ? t('findings.reference', { ref: f.reference }) : t('findings.consistency')}</small>
                </button>
              {:else}
                <p class="ok">{t('findings.none')}</p>
              {/each}
              {#if view.entitlements.watermark}<p class="muted note">{t('offer.watermark')}</p>{/if}
            </div>
          {/if}
        </div>
        <div class="tools">
          <div class="zoom">
            <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={!cam} onclick={() => zoomAt(0.8, undefined, undefined, true)}>−</button>
            <button title={t('zoom.reset')} disabled={!cam} onclick={() => zoomAt(1 / cam!.k, undefined, undefined, true)}>{Math.round((cam?.k ?? 1) * 100)} %</button>
            <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={!cam} onclick={() => zoomAt(1.25, undefined, undefined, true)}>+</button>
            <button title={t('zoom.fitTitle')} disabled={!cam} onclick={() => fit()}>{t('zoom.fit')}</button>
          </div>
          <div class="pin">
            <button class="help" aria-expanded={helpOpen} title={t('help.label')} aria-label={t('help.label')} onclick={() => { helpOpen = !helpOpen; findingsOpen = false; }}>?</button>
            {#if helpOpen}
              <div class="bubble" role="note">
                <b>{t('help.label')}</b>
                <ul><li>{t('help.wheel')}</li><li>{t('help.zoom')}</li><li>{t('help.pan')}</li><li>{t('help.fit')}</li></ul>
              </div>
            {/if}
          </div>
        </div>
      </footer>
    </div>
  </main>

  {#if drag?.active}
    <div class="ghost" style="left: {drag.x}px; top: {drag.y}px"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(drag.key)}</g></svg></div>
  {/if}

  {#if popover && popPos}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="pop" role="dialog" tabindex="-1" aria-label={t('action.addHere')} bind:clientHeight={popH} style="left: {popPos.left}px; top: {popPos.top}px" onclick={(e) => e.stopPropagation()}>
      <div class="pophead">
        <b>{popover.target.t === 'meter' ? t('pop.meter') : popover.target.t === 'board' ? t('pop.board', { name: boardName(popover.target.id) }) : popover.target.t === 'differential' ? t('pop.differential') : popover.at !== undefined ? t('pop.insert', { a: popover.at, b: popover.at + 1, letter: letterOf(popover.target.id) }) : t('pop.circuit', { letter: letterOf(popover.target.id) })}</b>
        <button class="quiet" aria-label={t('action.close')} onclick={() => (popover = null)}>✕</button>
      </div>
      {#if popover.target.t === 'meter'}
        <div class="tiles">{@render tile('differential')}{#if !doc.surge}{@render tile('surge_arrester')}{/if}</div>
      {:else if popover.target.t === 'differential'}
        <div class="tiles">{@render tile('circuit')}{#if popDiff?.parent === null}{@render tile('differential')}{/if}</div>
      {:else if popover.target.t === 'board'}
        <div class="tiles">{@render tile('circuit')}{@render tile('differential')}</div>
      {:else}
        {#if popover.at === undefined && accepts(popover.target, 'board')}<div class="tiles">{@render tile('board')}</div>{/if}
        <input class="popsearch" type="search" bind:value={popQuery} use:focusIn placeholder={t('pop.search')} aria-label={t('pop.search')}
          onkeydown={(e) => { if (e.key === 'Enter' && popHits.length) { e.preventDefault(); addHere(popHits[0]); popQuery = ''; } }} />
        {#if popAdded}<p class="added" role="status"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg><span>{popAdded}<small>{t('pop.keepHint')}</small></span></p>{/if}
        {#if popQuery.trim()}
          {#if popHits.length}<div class="tiles">{#each popHits as key (key)}{@render tile(key)}{/each}</div>{:else}<p class="muted">{t('library.none')}</p>{/if}
        {:else}
          {#if popRecent.length}
            <h3>{t('pop.recent')}</h3>
            <div class="tiles">{#each popRecent as key (key)}{@render tile(key)}{/each}</div>
          {/if}
          <h3>{t('pop.common')}</h3>
          <div class="tiles">{#each popCommon as key (key)}{@render tile(key)}{/each}</div>
          {#if popAll}
            {#each CATEGORIES as cat}
              <h3>{t('category.' + cat)}</h3>
              <div class="tiles">{#each view.catalog.filter((k) => k.category === cat) as k (k.key)}{@render tile(k.key)}{/each}</div>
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

{#if touring}<Tour onclose={() => (touring = false)} />{/if}
{#if dropping}<div class="dropzone" aria-hidden="true"><span>{t('home.drop')}</span></div>{/if}

<style>
  /* Écrans d'un projet, sur le système visuel de l'accueil (app.css, docs/adr/0005-accueil.md). */
  :global(#app) { height: 100vh; display: flex; flex-direction: column; }
  .content { flex: 1; min-height: 0; display: grid; }

  /* Barre du projet : retour et fichier à gauche, étapes au centre, annuler et rétablir à droite. */
  .bar { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); gap: 16px; padding: 0 12px 0 8px; }
  .left, .right { display: flex; align-items: center; gap: 4px; min-width: 0; }
  .right { justify-content: flex-end; }
  .right svg { width: 16px; height: 16px; margin-right: 6px; vertical-align: -3px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .back { color: var(--text-2); }
  .sepv { flex: none; width: 1px; height: 20px; margin: 0 4px; background: var(--line); }
  /* Quatre étapes au centre : sur une fenêtre étroite, le nom et l'état du fichier se coupent au lieu de passer dessous. */
  .file { flex: 0 1 auto; display: flex; align-items: center; gap: 10px; min-width: 0; overflow: hidden; }
  .fname { font-size: 15px; font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .fstate { flex: 0 1 auto; min-width: 0; display: inline-flex; align-items: center; gap: 6px; color: var(--muted); white-space: nowrap; overflow: hidden; }
  .fstate i { flex: none; width: 6px; height: 6px; border-radius: 50%; background: var(--ok); }
  .fstate.busy i { background: #9aa3af; }
  .fstate.failed { color: var(--err); font-weight: 600; }
  .fstate.failed i { background: var(--err); }
  /* Étapes : des onglets posés sur le filet de la barre. */
  .steps { align-self: stretch; display: flex; }
  .steps button { display: flex; align-items: center; gap: 8px; height: 100%; min-height: 0; padding: 2px 14px 0; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; color: var(--muted); font-size: 15px; font-weight: 500; }
  .steps button:hover { background: transparent; color: var(--text); }
  .steps button.on { border-bottom-color: var(--accent); color: var(--text); font-weight: 600; }
  .steps .n { font-size: 13px; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .steps .badge { display: inline-flex; align-items: center; gap: 5px; font-size: 13px; font-weight: 600; color: var(--err); font-variant-numeric: tabular-nums; }
  .steps .badge::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--err); }
  .remind { display: flex; align-items: center; justify-content: center; gap: 12px; padding: 6px 16px; border-bottom: 1px solid #ecd9a8; background: #fdf6e3; color: #5c3d00; font-size: 13px; }
  .remind button { min-height: 28px; padding: 0 10px; font-size: 13px; }
  .dropzone { position: fixed; inset: 8px; z-index: 70; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: 8px; background: rgba(231, 238, 252, .88); pointer-events: none; }
  .dropzone span { font-size: 18px; font-weight: 600; color: var(--accent); }
  @media print { .bar { display: none; } :global(#app), .content { display: block; height: auto; } :global(body) { background: #fff; } }
  .muted { margin: 4px 0; font-size: 13px; color: var(--muted); }
  .loading { padding: 24px; color: var(--muted); }

  /* Installation : bibliothèque, schéma, réglages. Trois colonnes séparées par des filets. */
  /* Installation : la bibliothèque (repliable), puis le schéma sur toute la place restante, la barre d'état dessous.
     Le volet de réglages se pose sur la droite du schéma quand un élément est choisi. */
  main { display: grid; grid-template-columns: auto minmax(0, 1fr); min-height: 0; }
  .work { display: grid; grid-template-rows: minmax(0, 1fr) auto; min-width: 0; min-height: 0; }
  .stage { position: relative; min-height: 0; overflow: hidden; }
  /* Un plan de travail blanc, une grille de points qui suit la vue : le schéma y est posé, sans cadre. */
  .canvas { position: absolute; inset: 0; overflow: hidden; touch-action: none; background-color: #fff; background-image: radial-gradient(circle, #dde1e7 1px, transparent 1.2px); }
  .sheet { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .canvas.dragging, .canvas.dragging :global(*) { cursor: grabbing !important; }
  /* Barre d'état. */
  .status { display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 48px; padding: 0 12px; border-top: 1px solid var(--line); background: var(--panel); }
  .pin { position: relative; }
  .checks { display: inline-flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 10px; border-color: transparent; background: transparent; font-size: 14px; font-weight: 500; color: var(--text); }
  .checks i { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .checks.warn i { background: #d97706; }
  .checks.bad i { background: var(--err); }
  .checks .chev { width: 14px; height: 14px; fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform .12s ease; }
  .checks .chev.open { transform: rotate(180deg); }
  .drawer { position: absolute; left: -4px; bottom: calc(100% + 10px); z-index: 15; width: 420px; max-height: min(60vh, 480px); overflow: auto; padding: 12px 20px 8px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); box-shadow: 0 8px 24px rgba(17, 24, 39, .12); }
  .drawer h2 { margin-bottom: 4px; font-size: 13px; font-weight: 600; letter-spacing: 0; color: var(--text-2); }
  .tools { display: flex; align-items: center; gap: 8px; }
  .zoom { display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 13px; font-variant-numeric: tabular-nums; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--hover); }
  .help { width: 32px; min-height: 32px; padding: 0; border-radius: 50%; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .bubble { position: absolute; right: 0; bottom: calc(100% + 10px); z-index: 15; width: 320px; padding: 12px 16px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); box-shadow: 0 8px 24px rgba(17, 24, 39, .12); font-size: 13px; }
  .bubble ul { margin: 6px 0 0; padding-left: 18px; color: var(--text-2); }
  .bubble li + li { margin-top: 4px; }
  .ghost { position: fixed; z-index: 30; width: 52px; height: 52px; margin: -26px 0 0 -26px; padding: 8px; border: 1.5px solid var(--accent); border-radius: var(--radius); background: #fff; box-shadow: 0 4px 12px rgba(17, 24, 39, .12); pointer-events: none; }
  .ghost svg { width: 100%; height: 100%; display: block; }
  .ghost .sy { fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .ghost .sy :global(.fill) { fill: var(--text); }
  .ghost .sy :global(text) { fill: var(--text); stroke: none; font-family: var(--font); }
  aside { padding: 16px 20px; border-left: 1px solid var(--line); background: var(--panel); overflow: auto; }
  aside.lib { width: 288px; display: flex; flex-direction: column; padding: 0; border-left: 0; border-right: 1px solid var(--line); overflow: hidden; }
  aside.lib.folded { width: 48px; align-items: center; padding-top: 8px; }
  .unfold { display: flex; flex-direction: column; align-items: center; gap: 10px; width: 40px; min-height: 0; padding: 10px 0; border-color: transparent; background: transparent; color: var(--text-2); font-size: 13px; font-weight: 600; }
  .unfold span { writing-mode: vertical-rl; }
  .unfold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  aside.panel { position: absolute; top: 0; right: 0; bottom: 0; z-index: 10; width: 320px; padding: 16px 20px 24px; animation: slidein .16s ease-out; }
  @keyframes slidein { from { transform: translateX(16px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  .panel .close { position: absolute; top: 10px; right: 10px; display: grid; place-items: center; width: 32px; min-height: 32px; padding: 0; }
  .panel .close svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .panel h2 { padding-right: 32px; }
  h2 { margin: 0 0 4px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  label.f, div.f { display: block; margin: 12px 0; font-size: 13px; font-weight: 500; color: var(--muted); }
  label.f :global(select), label.f :global(input) { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; font-weight: 400; color: var(--text); }
  .chk { display: flex; align-items: center; gap: 8px; min-height: 36px; }
  .opts { margin: 12px 0; padding: 0; border: 0; }
  .opts legend { padding: 0; margin-bottom: 2px; font-size: 13px; font-weight: 500; color: var(--muted); }
  .opts .chk { min-height: 32px; }
  .chk input { width: 16px; height: 16px; min-height: 0; accent-color: var(--accent); }
  .danger { min-height: 36px; margin-top: 12px; color: var(--err); }
  /* Vérification : une liste, un point de couleur par ligne, pas de bloc coloré. */
  .finding { position: relative; display: block; width: calc(100% + 40px); height: auto; margin: 0 -20px; padding: 10px 20px 10px 40px; border: 0; border-bottom: 1px solid var(--line); border-radius: 0; background: transparent; font-weight: 400; text-align: left; color: var(--text); }
  .finding::before { content: ""; position: absolute; left: 20px; top: 17px; width: 8px; height: 8px; border-radius: 50%; background: var(--err); }
  .finding.warn::before { background: #d97706; }
  .finding:hover { background: var(--hover); }
  .finding small { display: block; margin-top: 2px; font-size: 13px; color: var(--muted); }
  .ok { position: relative; margin: 0; padding: 8px 0 8px 20px; color: var(--text-2); }
  .ok::before { content: ""; position: absolute; left: 0; top: 15px; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .layings { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 4px; }
  .layings button { display: flex; flex-direction: column; align-items: center; min-height: 64px; padding: 2px; border-color: var(--line); font-size: 13px; font-weight: 400; line-height: 1.15; color: var(--text); }
  .layings button.on { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); font-weight: 600; }
  .layings svg { width: 38px; height: 34px; flex: none; }
  .layings .sy { fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  /* Projet vide : une carte en bas du schéma, qui dit quoi faire et offre le bouton pour le faire (docs/04-ux.md). */
  .empty { position: absolute; left: 50%; bottom: 24px; z-index: 5; width: min(440px, calc(100% - 32px)); transform: translateX(-50%); padding: 16px 20px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); text-align: center; animation: appear-up .2s ease-out; }
  .empty b { font-size: 16px; font-weight: 650; }
  .empty p { margin: 4px 0 12px; color: var(--text-2); }
  .emptyactions { display: flex; justify-content: center; gap: 8px; flex-wrap: wrap; }
  @keyframes appear-up { from { opacity: 0; transform: translate(-50%, 8px); } }
  @media (prefers-reduced-motion: reduce) { .empty { animation: none; } }
  .msg { position: absolute; left: 16px; top: 16px; max-width: 520px; margin: 0; padding: 10px 12px; border: 1px solid #f0c4c0; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .note { margin-top: 16px; }
  /* Ce qu'on ajoute à l'endroit d'un « + » : un menu flottant, seul élément ombré. */
  .pop { position: fixed; z-index: 20; width: 360px; max-height: 460px; padding: 8px 12px 8px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); box-shadow: 0 8px 24px rgba(17, 24, 39, .12); overflow: auto; }
  .pophead { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .pophead button { min-height: 32px; padding: 0 8px; }
  .pop h3 { margin: 8px 0 4px; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .popsearch { display: block; width: 100%; min-height: 36px; margin: 4px 0 4px; }
  .added { display: flex; gap: 8px; margin: 8px 0 4px; padding: 8px 10px; border-radius: var(--radius); background: var(--ok-bg); color: var(--ok); font-size: 13px; font-weight: 600; }
  .added svg { flex: none; width: 16px; height: 16px; margin-top: 1px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .added small { display: block; font-weight: 400; color: var(--text-2); }
  .more { width: 100%; min-height: 36px; margin-top: 4px; border-color: var(--line); font-size: 13px; color: var(--accent); }
  .tiles { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; padding-bottom: 6px; }
  .tile { display: flex; flex-direction: column; align-items: center; gap: 4px; min-height: 84px; padding: 8px 2px; border-color: transparent; background: transparent; font-size: 13px; font-weight: 400; line-height: 1.2; text-align: center; }
  .tile:hover { background: var(--hover); border-color: transparent; }
  .tile svg { width: 40px; height: 40px; flex: none; }
  .tile .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tile .sy :global(.fill) { fill: currentColor; }
  .tile .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
</style>
