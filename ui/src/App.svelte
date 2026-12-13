<script lang="ts">
  // L'application : l'écran d'accueil (projets récents), puis les étapes d'un projet. Écran « Installation » :
  // l'unifilaire dessiné par le cœur, les boutons + pour ajouter, un panneau de réglages et la vérification.
  // Même code sur le desktop et sur le web.
  import { onMount, tick, untrack } from 'svelte';
  import { share } from './lib/share';
  import { createBridge, FileError, type CoreBridge, type Project as OpenProject, type Recent } from './lib/bridge';
  import { dictionary, reference, t } from './lib/i18n';
  import { locale } from './lib/locale.svelte';
  import { drawings, layingIcon, symbolSvg } from './lib/symbols.svelte';
  import Home, { type HomeActions } from './lib/Home.svelte';
  import Tour from './lib/Tour.svelte';
  import { installationView, lastDownload, libraryOpen, pushRecentKind, recentKinds, setInstallationView, setLastDownload, setLibraryOpen, textSize, type InstallationView } from './lib/prefs';
  import Library from './lib/Library.svelte';
  import Project from './lib/Project.svelte';
  import Dossier from './lib/Dossier.svelte';
  import Plan from './lib/Plan.svelte';
  import Unifilaire from './lib/Unifilaire.svelte';
  import BoardView from './lib/BoardView.svelte';
  import CircuitTable from './lib/CircuitTable.svelte';
  import AddSlots, { type Mark } from './lib/AddSlots.svelte';
  import { MAX_DIFFERENTIAL_NAME, MAX_NOTE_CHARS } from './lib/types';
  import type { Branch, Circuit, Command, Curve, Differential, DifferentialType, Kind, Network, Placed, Point, Reply, Scene, Segment, Supply, Target, View, SocketOption, TrikkerNote } from './lib/types';
  import { floorsOf } from './lib/cross';

  const BREAKERS = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
  const SECTIONS = [15, 25, 40, 60, 100, 160, 250, 350];
  // Arrivée : câble du compteur au tableau principal et disjoncteur du gestionnaire de réseau (command.rs).
  const SUPPLY_SECTIONS = [60, 100, 160, 250, 350];
  const METER_A = [25, 32, 40, 50, 63];
  /** Pouvoirs de coupure du disjoncteur de branchement, en dixièmes de kA : 6000 A au moins (5.3.5.5 e). */
  const METER_BREAKING = [60, 100];
  /** L'arrivée, réglée d'un coup (`set_supply`) : une seule commande, une seule étape à annuler. */
  /** Une pose qui peut être dans un tube (toutes sauf aérien, catalog.rs). */
  const conduitOk = (laying: string) => !!view?.layings.find((l) => l.key === laying)?.conduit;
  /** Les marques dessinées pour une pose, dans un tube ou non. */
  const marksOf = (laying: string, inConduit: boolean | undefined) => (inConduit && view?.layings.find((l) => l.key === laying)?.conduit?.key) || laying;
  function setSupply(change: Partial<Supply>) {
    if (doc) run({ type: 'set_supply', supply: { ...doc.supply, ...change } });
  }
  /** Une résistance tapée, en dixièmes d'ohm (« 30,4 » donne 304), ou rien. */
  const ohmsX10 = (v: string) => { const n = Math.round(Number(v.replace(',', '.')) * 10); return v.trim() && n > 0 ? n : null; };
  // Protection et câble d'un circuit (command.rs, catalog.rs) : 3 kA au moins dans un logement (5.3.5.5 e).
  const CURVES: Curve[] = ['B', 'C', 'D'];
  const BREAKING = [30, 45, 60, 100];
  const RCBO_SENSITIVITIES = [10, 30, 100, 300];
  const RCD_TYPES: DifferentialType[] = ['A', 'B', 'F'];
  const CONDUCTORS = [2, 3, 4, 5];
  const FIRE_CLASSES = ['Aca', 'B1ca', 'B2ca', 'Cca', 'Dca', 'Eca', 'Fca'];
  /** Nombre de conducteurs que le cœur prend quand on suit le réseau (layout::conductors). */
  function autoConductors(c: Circuit): number {
    const withEarth = !c.three_phase ? 3 : doc?.network === 'tri230' ? 4 : 5;
    return c.protective ? withEarth : withEarth - 1;
  }
  const ka = (x10: number) => String(x10 / 10).replace('.', ',') + ' kA';
  /** Une longueur tapée : un nombre entier de mètres, ou rien. */
  const metres = (v: string) => { const n = Math.round(Number(v.replace(',', '.'))); return v.trim() && n > 0 ? n : null; };
  /** Le câble propre d'une dérivation : il part de celui du circuit, puis se règle case par case. */
  function setSegment(b: Branch, change: Partial<Segment> | null, c: Circuit) {
    const base: Segment = b.segment ?? { cable: c.cable, section_x10: c.section_x10, laying: c.laying, in_conduit: !!c.in_conduit, length_m: null };
    const next = { ...base, ...change };
    // Une pose aérienne n'est jamais dans un tube : la case se décoche avec elle.
    run({ type: 'set_segment', branch: b.id, segment: change === null ? null : { ...next, in_conduit: !!next.in_conduit && conduitOk(next.laying) } });
  }
  // Transformateur / alimentation (docs/adr/0026-transformateur-et-texte-libre.md) : valeurs courantes proposées ;
  // bornes du cœur (1 à 1000 V, 1 à 20 000 W).
  const VOLTS_OUT = [5, 12, 24];
  const VOLTS_MAX = 1000, POWER_MAX = 20000;
  /** Un nombre entier tapé, dans ses bornes, ou rien. */
  const whole = (v: string, max: number) => { const n = Number(v.trim().replace(',', '.')); return v.trim() && Number.isInteger(n) && n >= 1 && n <= max ? n : null; };
  /** Le champ du transformateur refusé (état de l'écran seulement) : un message lisible dit les limites. */
  let tfError = $state<{ point: number; field: 'in' | 'out' | 'power' } | null>(null);
  /** Un seul `set_transformer` par changement, avec les trois valeurs. */
  function setTransformer(p: Point, field: 'in' | 'out' | 'power', raw: string, input?: HTMLInputElement) {
    const n = whole(raw, field === 'power' ? POWER_MAX : VOLTS_MAX);
    // Refusé : le champ reprend la valeur du projet, et le message dit les limites.
    if (n === null) { tfError = { point: p.id, field }; if (input) input.value = String(field === 'in' ? p.volts_in ?? 230 : field === 'out' ? p.volts_out ?? 12 : p.power_w ?? 60); return; }
    tfError = null;
    const v = { volts_in: p.volts_in ?? 230, volts_out: p.volts_out ?? 12, power_w: p.power_w ?? 60 };
    run({ type: 'set_transformer', point: p.id, ...v, [field === 'in' ? 'volts_in' : field === 'out' ? 'volts_out' : 'power_w']: n });
  }
  const SENSITIVITIES = [10, 30, 100, 300];
  const RATINGS = [16, 25, 40, 63];
  const NETWORKS: Network[] = ['mono230', 'bi230', 'tri230', 'tri400_n'];
  // « Voir tous les symboles » du menu d'ajout ; les commandes (`switches`) y ont leur propre rangée, toujours visible.
  const CATEGORIES = ['sockets', 'lighting', 'kitchen', 'heating', 'energy', 'signal', 'other'];
  const SOCKET_OPTIONS: SocketOption[] = ['earth', 'child_safe', 'waterproof', 'switched'];
  // Lettres des options dans le nom d'un dessin de prise, dans l'ordre du cœur (`Point::socket_flags`).
  const SOCKET_LETTER: Record<SocketOption, string> = { earth: 'e', child_safe: 'c', waterproof: 'w', switched: 's' };

  const STEPS = ['project', 'installation', 'plan', 'dossier'] as const;
  let step = $state<(typeof STEPS)[number]>('installation');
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
    }
    return next;
  }
  let message = $state('');
  let selected = $state<Target | null>(null);
  // `at` : le menu insère à cette position, entre deux dérivations d'un circuit (cible `circuit`) ou entre deux
  // éléments d'une dérivation (cible `branch`).
  let popover = $state<{ target: Target; x: number; y: number; at?: number } | null>(null);
  /** La tuile du menu d'ajout survolée ou atteinte au clavier : une commande y montre ce qu'elle commanderait. */
  let popHover = $state<string | null>(null);
  // Glisser un symbole depuis la bibliothèque : `over` est l'endroit du schéma où il se brancherait.
  // `at` : pour un élément lâché sur un circuit ou une dérivation, sa place (repère du cœur le plus proche).
  let drag = $state<{ key: string; x0: number; y0: number; x: number; y: number; active: boolean; over: Target | null; at?: number } | null>(null);
  // Déplacer un élément, une dérivation, un circuit ou un différentiel du schéma en le glissant : `drop` est l'endroit
  // où il tomberait, un repère donné par le cœur (`Scene.item_inserts`, `inserts`, `circuit_inserts`,
  // `differential_inserts`). `item` : sur une dérivation ; `detach` : un élément qui part seul sur une nouvelle
  // dérivation ; `branch` : une dérivation entière. `stay` : c'est sa place actuelle, rien ne bougera.
  type Drop = ({ t: 'item'; branch: number } | { t: 'detach'; circuit: number } | { t: 'branch'; circuit: number } | { t: 'circuit'; holder: number } | { t: 'differential'; parent: number | null }) & { at: number; stay: boolean };
  let move = $state<{ what: Target; x0: number; y0: number; x: number; y: number; active: boolean; drop: Drop | null } | null>(null);
  // Après une suppression, un déplacement ou une copie : ce qui s'est passé, et « Annuler » (docs/04-ux.md, pas de
  // boîte de confirmation). Le message s'efface à la commande suivante.
  let notice = $state<{ text: string; n: number } | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const NOTICE_MS = 8000;
  // Vue du schéma : position et zoom, comme dans les outils de dessin.
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let viewport = $state<HTMLElement | null>(null);
  // Le fil des étapes : une pastille « sous tension » glisse jusqu'à l'étape en cours, et le trait noir la suit.
  // Sa place se mesure sur le bouton actif (libellés traduits, taille du texte réglable).
  let stepsEl = $state<HTMLElement | null>(null);
  let thumb = $state({ x: 0, w: 0 });
  // La pastille ne glisse qu'une fois posée : à l'ouverture d'un projet, elle apparaît à sa place, sans traverser la barre.
  let thumbReady = $state(false);
  function placeThumb() {
    const b = stepsEl?.querySelector<HTMLElement>('button.on');
    if (b && (b.offsetLeft !== thumb.x || b.offsetWidth !== thumb.w)) thumb = { x: b.offsetLeft, w: b.offsetWidth };
    if (b && !thumbReady) setTimeout(() => (thumbReady = true), 80);
  }
  $effect(() => { void step; void screen; if (stepsEl) tick().then(placeThumb); });
  $effect(() => {
    if (!stepsEl) { thumbReady = false; return; }
    const watch = new ResizeObserver(placeThumb);
    watch.observe(stepsEl);
    for (const b of stepsEl.querySelectorAll('button')) watch.observe(b);
    return () => watch.disconnect();
  });
  let pan: { x: number; y: number; cx: number; cy: number; moved: boolean } | null = null;
  let spaceHeld = false;
  let swallowClick = false;
  // Cadrage : « Tout voir » se refait tout seul (schéma agrandi, fenêtre redimensionnée) tant que
  // l'utilisateur n'a pas déplacé la vue lui-même.
  const FIT_MAX = 1.6;
  const FIT_PAD = 40;
  /** Largeur du volet de réglages, posé sur le schéma quand quelque chose est choisi. */
  const PANEL_W = 344;
  let autoFit = true;
  let camGoal: { x: number; y: number; k: number } | null = null;
  let camAnim = 0;
  let vpRect = $state<DOMRect | null>(null);
  // Branche survolée : son bouton d'ajout s'ouvre. Un court délai évite qu'il se referme quand on va vers lui.
  let hover = $state<Target | null>(null);
  /** La souris sur le schéma, depuis son coin haut gauche : les boutons d'ajout grandissent quand elle s'en approche. */
  let pointer = $state<{ x: number; y: number } | null>(null);
  let hoverTimer: ReturnType<typeof setTimeout> | undefined;
  // Élément qui vient d'être ajouté : un bref éclair sur le schéma.
  let flash = $state<{ target: Target; n: number } | null>(null);
  let libOpen = $state(libraryOpen());
  // Étape Installation : le schéma, ou la liste des circuits (CircuitTable.svelte). Dans la liste, le volet de
  // réglages ne s'ouvre que sur demande (« Plus de réglages »), pour ne pas couvrir les cases qu'on modifie.
  let instView = $state<InstallationView>(installationView());
  let listMore = $state(false);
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
    untrack(() => bridge!.send({ op: 'texts', texts: dictionary() })).then((reply) => { view = keep(reply.view); }).catch(() => {});
  });

  onMount(async () => {
    bridge = await createBridge();
    // D'abord reprendre le projet gardé (web), puis seulement le reste.
    await bridge.init(today());
    // Le cœur écrit le dossier imprimé avec nos traductions : il ne contient aucun texte lui-même.
    view = keep((await bridge.send({ op: 'texts', texts: dictionary() })).view);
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
    const back = await bridge?.home().catch(() => null);
    // En quittant la démonstration, le moteur reprend le projet du navigateur.
    if (back) { show(back); afterOpen(); }
    demo = false;
    touring = false;
    popover = null;
    drag = null;
    findingsOpen = false;
    message = '';
    pdfNotice = '';
    trikkerReport = null;
    importReport = null;
    screen = 'home';
    await loadRecents();
  }

  // Web : un seul projet, gardé par le navigateur. On n'en commence un autre que si celui-ci est dans un fichier
  // ou encore vide, pour ne rien perdre (docs/04-ux.md).
  const canNew = $derived.by(() => {
    if (bridge?.target !== 'web' || !view) return true;
    const m = view.document.meta;
    const blank = view.document.circuits.length === 0 && !view.address && !m.client && !m.responsible && !m.number;
    return !view.dirty || blank;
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
  /** Le niveau affiché par l'étape Plan (`Plan.svelte`) : un état de l'écran, annoncé avec lui. */
  let planFloor = $state<number | null>(null);
  $effect(() => {
    const s = shown;
    // En quittant le plan, on revient au premier niveau à la prochaine visite (docs/adr/0014-niveaux-du-plan.md).
    const floor = s === 'plan' ? planFloor : untrack(() => (planFloor = null));
    if (!ready || !bridge) return;
    const mine = ++sent;
    untrack(() => bridge!.send({ op: 'show', screen: s, ...(floor === null ? {} : { floor }) })).then((reply) => {
      if (mine === sent) view = keep(reply.view);
    }).catch(() => {});
  });

  // Sélection croisée : `selected` vaut pour les deux étapes. Vers le plan, on ouvre le niveau où l'élément choisi
  // est posé (le premier du bas vers le haut), sinon le premier niveau (docs/adr/0014-niveaux-du-plan.md).
  /** Ce que l'étape Plan doit prendre dans « À placer » en s'ouvrant (bouton « Placer sur le plan »). */
  let planPlace = $state<Placed | null>(null);
  function openStep(name: (typeof STEPS)[number]) {
    if (name === 'plan' && step !== 'plan') planFloor = view ? floorsOf(view.document.floors, selected)[0]?.id ?? null : null;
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
    notice = null;
    sent++;
    const reply = await bridge.send(request);
    view = keep(reply.view);
    message = errorText(reply);
    if (bridge.target === 'desktop' && reply.view.dirty) {
      clearTimeout(saveTimer);
      saveTimer = setTimeout(flush, SAVE_DELAY_MS);
    }
    // Pas de minuterie (processeur au repos) : le rappel se décide à chaque modification.
    if (bridge.target === 'web') remind = !demo && reply.view.dirty && reply.view.document.circuits.length > 0 && Date.now() - lastDownload() > REMIND_AFTER_MS && Date.now() > remindQuietUntil;
    return reply.ok;
  }
  const run = (command: Command) => send({ op: 'apply', command });

  function show(project: OpenProject) {
    view = keep(project.reply.view);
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
      view = keep(project.reply.view);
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
    planPlace = null;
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
  /** Un nouveau projet à partir d'un fichier Trikker, puis la liste de ce qu'il faut vérifier. */
  const openTrikker = () => fileAction(async (b) => {
    const project = await b.openTrikker(today());
    if (project?.reply.ok) importReport = project.reply.report ?? [];
    return project;
  }, enter('installation'));
  /** Web : le projet de démonstration, modifiable, jamais gardé ; le projet du navigateur ne change pas. */
  const openDemo = () => fileAction(async (b) => {
    const project = await b.openDemo!();
    if (project.reply.ok) demo = true;
    return project;
  }, enter('installation'));
  const openRecent = (path: string) => fileAction((b) => b.openRecent!(path), enter('installation'));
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
    openTrikker,
    openDemo,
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
      if (screen === 'project') { step = 'installation'; instView = 'schema'; libOpen = true; touring = true; }
    },
    refresh: loadRecents,
    // Web : le projet du navigateur mis à la corbeille ou restauré, sans quitter l'accueil
    // (docs/adr/0034-corbeille-des-projets.md).
    adopt: (project) => { show(project); if (project.reply.ok) afterOpen(); },
    dismissUnclean: () => (unclean = null),
    // Le fichier du projet, puis le travail repris en une étape (« Annuler » ramène la version du fichier), écrit
    // aussitôt dans le fichier. S'il ne peut pas l'être, la copie de secours reste et la barre le dit.
    resumeRecovery: async () => {
      await fileAction((b) => b.resumeRecovery!(), enter('installation'));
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
    if (file && bridge?.openFile) await fileAction((b) => b.openFile!(file), enter('installation'));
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

  async function exportPdf() {
    if (!bridge || pdfBusy) return;
    pdfBusy = true;
    pdfNotice = '';
    message = '';
    try {
      const name = await bridge.exportPdf(fileName ?? (view?.address || defaultName()));
      if (name) pdfNotice = t('dossier.pdfSaved', { name });
    } catch (e) {
      message = fileError(e);
    } finally {
      pdfBusy = false;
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
  /** Le volet de réglages ne s'ouvre que pour un élément choisi : sinon, tout l'écran va au schéma. */
  const panelOpen = $derived(!!selected && (instView !== 'list' || listMore) && (selected.t === 'meter' || (selected.t === 'surge' && !!doc?.surge) || !!selDiff || !!selBoard || !!selCircuit || !!selBranch || !!selPoint));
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
    const p = target.t === 'circuit'
      ? (at !== undefined ? view?.scene.inserts.find((q) => q.circuit === target.id && q.at === at) : view?.scene.plus.find((q) => q.target.t === 'circuit' && q.target.id === target.id))
      : target.t === 'branch'
        ? (at !== undefined ? view?.scene.item_inserts.find((q) => q.branch === target.id && q.at === at) : view?.scene.plus.find((q) => q.target.t === 'branch' && q.target.id === target.id))
        : undefined;
    // À droite de l'endroit où l'élément arrivera, pour le voir arriver.
    if (p && cam && vpRect) { x = vpRect.left + cam.x + (p.x + 84) * cam.k; y = vpRect.top + cam.y + p.y * cam.k; }
    return { left: Math.max(8, Math.min(x, window.innerWidth - W - 8)), top: Math.max(8, Math.min(y - 28, window.innerHeight - H - 8)) };
  });
  const grid = $derived(cam ? 24 * cam.k * (cam.k < 0.6 ? 2 : 1) : 24);
  // Un seul compte partout (accueil, onglet, barre d'état, dossier) : « à corriger » ne compte que ce qui bloque
  // le contrôle ; ce qui est seulement à vérifier se dit à part.
  const toFix = $derived(view?.findings.filter((f) => f.severity !== 'warning').length ?? 0);
  const toCheck = $derived((view?.findings.length ?? 0) - toFix);
  // Projet neuf : tant qu'aucun circuit n'existe, l'onglet ne porte pas de compte et la barre d'état reste neutre.
  // Les constats ne manquent que de ce qui n'a pas encore été saisi ; ils restent dans la liste et à l'étape Dossier.
  const started = $derived((view?.document.circuits.length ?? 0) > 0);
  const worst = $derived(!started ? 'idle' : toFix ? 'bad' : toCheck ? 'warn' : 'ok');
  const findingsText = $derived(!started ? t('status.notStarted') : [
    toFix ? t(toFix > 1 ? 'home.toFixN' : 'home.toFix', { n: toFix }) : '',
    toCheck ? t(toFix ? 'status.toCheckShort' : toCheck > 1 ? 'status.toCheckN' : 'status.toCheck', { n: toCheck }) : '',
  ].filter(Boolean).join(' · ') || t('findings.none'));
  const focusIn = (node: HTMLElement) => { node.focus({ preventScroll: true }); };
  const kindOf = (key: string): Kind | undefined => view?.catalog.find((k) => k.key === key);
  const letterOf = (id: number | null) => (view && id !== null ? view.labels.circuits[String(id)] ?? '' : '');
  const pointLabel = (id: number) => view?.labels.points[String(id)] ?? '';
  const circuitOf = (point: number) => findItem(point)?.c;
  /** Le circuit d'un endroit du schéma : lui-même, celui d'une dérivation ou d'un élément. */
  const circuitOfTarget = (x: Target | null) => (x?.t === 'circuit' ? x.id : x?.t === 'branch' ? findBranch(x.id)?.c.id : x?.t === 'point' ? circuitOf(x.id)?.id : undefined);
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
    return diffs.filter((d) => d.parent === null).flatMap((head) => [head, ...diffs.filter((x) => x.parent === head.id)]);
  }
  const diffLabel = (d: Differential) => t(d.parent === null ? 'move.diffHead' : 'move.diffChild', { n: boardDiffs(d.board).findIndex((x) => x.id === d.id) + 1, ma: d.sensitivity_ma, a: d.rating_a });
  /** Ceux qui sont au même niveau : les têtes du tableau, ou ceux qui sont sous la même tête. */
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
  const holderLabel = (holder: number) => { const d = doc?.differentials.find((x) => x.id === holder); return d ? diffLabel(d) : t('move.onFeed', { name: boardName(holder) }); };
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

  // Ce qui se branche où : un différentiel après le compteur ou sous un différentiel de tête, un circuit sous un
  // différentiel, un appareil de tableau sur une dérivation, tout élément (commandes comprises) sur une dérivation ou
  // dans un circuit, où il ouvre une nouvelle dérivation.
  function accepts(target: Target, key: string): boolean {
    if (!doc) return false;
    if (key === 'differential') return target.t === 'meter' || target.t === 'board' || (target.t === 'differential' && doc.differentials.find((d) => d.id === target.id)?.parent === null);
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
    } else if (move?.active) {
      const g = move.what.t === 'point' ? groupSpan(move.what.id) : null;
      if (g) ids = g.f.b.items.slice(g.start, g.end).map((p) => p.id).filter((id) => id !== move!.what.id);
    } else if (popover?.target.t === 'branch' && popover.at !== undefined && popHover && kindOf(popHover)?.switch) {
      ids = would(popover.target.id, popover.at);
    }
    return ids.join(',');
  });
  const lit = $derived(litIds ? new Set(litIds.split(',').map(Number)) : null);
  const flashOn = (target: Target) => (flash = { target, n: (flash?.n ?? 0) + 1 });

  /** Ajoute `key` à l'endroit visé. `keepOpen` : le menu d'ajout reste ouvert pour enchaîner : ce qui suit s'ajoute à la
   * suite, sur la même dérivation (« interrupteur ─ lampe »). */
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
    } else if (key.startsWith('device_')) {
      if (target.t === 'branch' && await run({ type: 'set_device', branch: target.id, device: key.slice('device_'.length) })) { selected = target; flashOn(target); }
    } else if (target.t === 'circuit' || target.t === 'branch') {
      const before = new Set(doc.circuits.flatMap((c) => c.branches.flatMap((b) => [b.id, ...b.items.map((p) => p.id)])));
      const command: Command = target.t === 'circuit'
        ? (at === undefined ? { type: 'add_branch', circuit: target.id, kind: key } : { type: 'insert_branch', circuit: target.id, kind: key, at })
        : (at === undefined ? { type: 'add_item', branch: target.id, kind: key } : { type: 'insert_item', branch: target.id, kind: key, at });
      if (await run(command)) {
        const branches = view!.document.circuits.flatMap((c) => c.branches);
        const added = branches.flatMap((b) => b.items).find((p) => !before.has(p.id));
        const fresh = branches.find((b) => !before.has(b.id));
        if (added) selected = { t: 'point', id: added.id };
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
    if (slot.t === 'circuit') return (x.t === 'point' || x.t === 'branch') && circuitOfTarget(x) === slot.id;
    return slot.t === 'branch' && x.t === 'point' && findItem(x.id)?.b.id === slot.id;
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
    // Projet sans circuit : la carte « Le tableau est prêt » offre déjà « Ajouter un circuit » ; le même libellé ne
    // s'ouvre pas en plus sur le schéma (il s'ouvre toujours au survol).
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
  /** Ajoute le premier circuit, puis ouvre tout de suite son menu d'ajout. */
  async function firstCircuit() {
    if (!startDiff) return;
    await addTo({ t: 'differential', id: startDiff.id }, 'circuit');
    const c = view?.document.circuits[0];
    if (!c || !vpRect) return;
    await tick();
    openAdd({ t: 'circuit', id: c.id }, new DOMRect(vpRect.left, vpRect.top, 40, 40));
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
    if (move?.active) {
      const d = move.drop;
      return (d?.t === 'detach' || d?.t === 'branch') && d.circuit === m.circuit ? (d.at === m.at && !d.stay ? 'target' : 'shown') : 'hidden';
    }
    if (drag?.active) return drag.over?.t === 'circuit' && drag.over.id === m.circuit && drag.at !== undefined ? (drag.at === m.at ? 'target' : 'shown') : 'hidden';
    if (popover?.target.t === 'circuit' && popover.target.id === m.circuit && popover.at === m.at) return 'target';
    return !m.end && showInserts(m.circuit) ? 'shown' : 'hidden';
  }
  /** Ce que montre un repère entre deux éléments d'une dérivation. */
  function itemMark(m: Scene['item_inserts'][number]): Mark {
    if (move?.active) {
      const d = move.drop;
      return d?.t === 'item' && d.branch === m.branch ? (d.at === m.at && !d.stay ? 'target' : 'shown') : 'hidden';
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
    if (move?.active) {
      const c = move.what.t === 'circuit' ? doc?.circuits.find((x) => x.id === move!.what.id) : undefined;
      if (!c || holderBoard(c.differential) !== m.board) return 'hidden';
      const d = move.drop;
      return d?.t === 'circuit' && d.holder === m.holder && d.at === m.at && !d.stay ? 'target' : 'shown';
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
      return d.parent === null ? (m.parent === null && m.board === d.board) || m.parent === d.id : m.parent === d.parent;
    }) ? 'shown' : 'hidden';
  }
  /** Où un différentiel peut aller : dans son tableau ; sous une tête seulement s'il n'a rien dessous, jamais sous lui-même. */
  function diffAllowed(id: number, m: Scene['differential_inserts'][number]) {
    const d = doc?.differentials.find((x) => x.id === id);
    if (!d || m.board !== d.board) return false;
    return m.parent === null || (m.parent !== id && !doc!.differentials.some((x) => x.parent === id));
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
  /** Largeur visible du schéma : le volet de réglages, qui flotte dessus, en cache la droite. La bibliothèque est une
   * colonne à côté du schéma (22 novembre 2026) : elle ne cache rien. */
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
    moveTo({ ...c, x: c.x + dx, y: c.y + dy });
  }
  // À l'arrivée sur le schéma (depuis le plan ou une autre étape), « Tout voir », puis l'élément choisi ramené à la vue.
  $effect(() => { if (viewport && view && !cam) { fit(false); untrack(() => { if (selected) ensureVisible(selected); }); } });
  // Le schéma change de taille (ajout, suppression) : « Tout voir » de nouveau, si la vue n'a pas été prise en main.
  let sceneSize = '';
  $effect(() => {
    const size = view ? `${view.scene.width}x${view.scene.height}` : '';
    if (size === sceneSize) return;
    const first = !sceneSize;
    sceneSize = size;
    if (!first) untrack(() => { if (autoFit && cam) fit(); });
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
      untrack(() => { if (!cam) return; if (autoFit) fit(false); else if (dw) cam = { ...cam, x: cam.x + dw / 2 }; });
    });
    ro.observe(el);
    return () => ro.disconnect();
  });
  // L'élément choisi ne reste pas caché sous le volet de réglages.
  $effect(() => { const s = selected; if (s && panelOpen) untrack(() => ensureVisible(s)); });
  $effect(() => { if (step !== 'installation') { cam = null; popover = null; drag = null; move = null; notice = null; } });
  $effect(() => {
    // La molette doit pouvoir empêcher le défilement de la page : écouteur non passif.
    const el = viewport; if (!el) return;
    const onwheel = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      popover = null;
      ctx = null;
      if (e.ctrlKey || e.metaKey) zoomAt(Math.exp(-e.deltaY * 0.002), e.clientX, e.clientY);
      else { takeView(); cam = { ...cam, x: cam.x - (e.shiftKey ? e.deltaY : e.deltaX), y: cam.y - (e.shiftKey ? 0 : e.deltaY) }; }
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  function viewportDown(e: PointerEvent) {
    if (!cam) return;
    const onElement = (e.target as Element).closest('[data-t], .empty, .toast, .remind');
    if (e.button === 1 || (e.button === 0 && (spaceHeld || e.ctrlKey || !onElement))) {
      pan = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false };
      e.preventDefault();
      return;
    }
    // Un différentiel, un circuit, une dérivation ou un élément du schéma se déplace en le glissant ; un simple clic le choisit.
    const hit = (e.target as Element).closest('.hit') as SVGElement | null;
    const kind = hit?.dataset.t;
    if (e.button === 0 && hit && (kind === 'circuit' || kind === 'branch' || kind === 'point' || kind === 'differential')) {
      move = { what: { t: kind, id: Number(hit.dataset.id) }, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, drop: null };
      e.preventDefault(); // pas de sélection de texte pendant le geste
    }
  }

  // --- glisser : où tombe un élément ou une dérivation, où se range un circuit. Seulement le choix du repère le plus
  // proche parmi ceux que le cœur a placés ; aucune position n'est calculée ici.
  const toScene = (cx: number, cy: number) => (cam && vpRect ? { x: (cx - vpRect.left - cam.x) / cam.k, y: (cy - vpRect.top - cam.y) / cam.k } : null);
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
  /** La place d'un circuit glissé, dans son tableau : entre les circuits de la branche survolée (au plus près en
   * largeur), sinon le repère le plus proche à moins de 80 px. */
  function circuitDrop(cx: number, cy: number, circuit: number): { holder: number; at: number } | null {
    const s = toScene(cx, cy);
    const c = doc?.circuits.find((x) => x.id === circuit);
    if (!s || !view || !cam || !c) return null;
    const board = holderBoard(c.differential);
    const under = targetAt(cx, cy);
    const underId = circuitOfTarget(under);
    const underCircuit = underId === undefined ? undefined : doc!.circuits.find((x) => x.id === underId);
    const holder = underCircuit?.differential ?? (under?.t === 'differential' || under?.t === 'board' ? under.id : undefined);
    const mine = view.scene.circuit_inserts.filter((m) => m.board === board);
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
  function moveDrop(what: Target, cx: number, cy: number): Drop | null {
    if (what.t === 'differential') return diffDrop(cx, cy, what.id);
    if (what.t === 'circuit') {
      const d = circuitDrop(cx, cy, what.id);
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
    if (!hit || (kind !== 'circuit' && kind !== 'branch' && kind !== 'point' && kind !== 'differential')) return;
    e.preventDefault();
    const target: Target = { t: kind, id: Number(hit.dataset.id) };
    selected = target;
    popover = null;
    ctx = { target, x: Math.min(e.clientX, window.innerWidth - 228), y: Math.min(e.clientY, window.innerHeight - 200) };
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
  function pointerMove(e: PointerEvent) {
    if (pan && cam) {
      const dx = e.clientX - pan.x, dy = e.clientY - pan.y;
      if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
      if (pan.moved) { takeView(); cam = { ...cam, x: pan.cx + dx, y: pan.cy + dy }; }
      return;
    }
    if (move) {
      const active = move.active || Math.hypot(e.clientX - move.x0, e.clientY - move.y0) >= 6;
      if (active && !move.active) popover = null;
      move = { ...move, x: e.clientX, y: e.clientY, active, drop: active ? moveDrop(move.what, e.clientX, e.clientY) : null };
      if (active) edgeScroll();
      return;
    }
    if (!drag) return;
    const active = drag.active || Math.hypot(e.clientX - drag.x0, e.clientY - drag.y0) >= 6;
    if (active && !drag.active) popover = null;
    drag = { ...drag, x: e.clientX, y: e.clientY, active };
    if (active) { dragTarget(); edgeScroll(); }
  }
  /** Où se brancherait le symbole glissé depuis la bibliothèque, à l'endroit du pointeur. */
  function dragTarget() {
    if (!drag?.active) return;
    // Encore au-dessus de la bibliothèque, à gauche du schéma : rien n'est visé.
    if (viewport && drag.x < viewport.getBoundingClientRect().left) { drag = { ...drag, over: null, at: undefined }; return; }
    const under = targetAt(drag.x, drag.y);
    let over = resolve(under, drag.key);
    // Un élément lâché sur une dérivation prend la place du repère le plus proche entre ses éléments ; sur un circuit,
    // une nouvelle dérivation à la place du repère le plus proche ; lâché hors de toute zone, celle du repère tout proche.
    let at: number | undefined;
    if (isPointKind(drag.key)) {
      const d = over?.t === 'branch' || over?.t === 'circuit' ? placeAt(drag.x, drag.y, over) : over ? null : placeAt(drag.x, drag.y, null);
      if (d?.t === 'item' && accepts({ t: 'branch', id: d.branch }, drag.key)) { over = { t: 'branch', id: d.branch }; at = d.at; }
      else if (d?.t === 'line') { over = { t: 'circuit', id: d.circuit }; at = d.at; }
    }
    drag = { ...drag, over, at };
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
    const p = move?.active ? move : drag?.active ? drag : null;
    if (!p || !cam || !viewport) return;
    const r = viewport.getBoundingClientRect(), left = r.left, right = left + roomW();
    // Seulement dans la partie visible du schéma : pas depuis la bibliothèque ni au-dessus du volet de réglages.
    if (p.x < left || p.x > right || p.y < r.top || p.y > r.bottom) return;
    const push = (d: number) => (d < EDGE ? EDGE_SPEED * (1 - d / EDGE) : 0);
    let dx = push(p.x - left) - push(right - p.x), dy = push(p.y - r.top) - push(r.bottom - p.y);
    // Pas plus loin que le bord du schéma : une fois son bord visible, la vue s'arrête.
    const w = (view?.scene.width ?? 0) * cam.k, h = (view?.scene.height ?? 0) * cam.k;
    if ((dx > 0 && cam.x >= FIT_PAD) || (dx < 0 && cam.x + w <= roomW() - FIT_PAD)) dx = 0;
    if ((dy > 0 && cam.y >= FIT_PAD) || (dy < 0 && cam.y + h <= r.height - FIT_PAD)) dy = 0;
    if (!dx && !dy) return;
    takeView();
    cam = { ...cam, x: cam.x + dx, y: cam.y + dy };
    // La vue a bougé sous le pointeur immobile : l'endroit visé change.
    if (move?.active) move = { ...move, drop: moveDrop(move.what, move.x, move.y) };
    else dragTarget();
    edgeAnim = requestAnimationFrame(edgeTick);
  }
  function pointerUp(e: PointerEvent) {
    if (pan) {
      if (pan.moved) { swallowClick = true; setTimeout(() => (swallowClick = false), 0); }
      pan = null;
      return;
    }
    stopEdgeScroll();
    if (move) {
      const m = move;
      move = null;
      if (!m.active) return; // simple clic : la sélection
      swallowClick = true; setTimeout(() => (swallowClick = false), 0);
      if (m.drop) applyMove(m.what, m.drop, m.what.t === 'point' && !!groupSpan(m.what.id));
      return;
    }
    if (!drag) return;
    const d = drag;
    drag = null;
    if (!d.active) return; // simple clic : géré par `pick`
    swallowClick = true; setTimeout(() => (swallowClick = false), 0);
    const inside = viewport?.contains(document.elementFromPoint(e.clientX, e.clientY));
    const target = d.over ?? (inside ? resolve(null, d.key) : null);
    if (target) addTo(target, d.key, false, target === d.over ? d.at : undefined); else if (inside) message = where(d.key);
  }

  /** Supprime sans demander : le message qui suit offre « Annuler » (docs/04-ux.md). */
  async function remove(command: Command, text = t('notice.removed')) {
    if (await run(command)) { selected = null; say(text); }
  }
  /** Touche Suppr : ce que ferait le bouton « Supprimer » du volet. */
  function removeSelected() {
    const s = selected;
    if (!s || !doc) return;
    if (s.t === 'point') { const p = findItem(s.id)?.p; remove({ type: 'remove_item', point: s.id }, t('notice.itemRemoved', { name: p ? itemName(p) : '' })); }
    else if (s.t === 'branch') remove({ type: 'remove_branch', branch: s.id }, t('notice.branchRemoved'));
    else if (s.t === 'circuit') remove({ type: 'remove_circuit', circuit: s.id }, t('notice.circuitRemoved', { letter: letterOf(s.id) }));
    else if (s.t === 'differential') remove({ type: 'remove_differential', differential: s.id });
    else if (s.t === 'board' && doc.boards.find((b) => b.id === s.id)?.feed != null) remove({ type: 'remove_board', board: s.id });
    else if (s.t === 'surge' && doc.surge) remove({ type: 'set_surge', on: false });
  }

  const typing = (e: KeyboardEvent) => /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName);
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      // Du plus passager au plus durable : menu, listes du bas, puis la sélection.
      if (ctx) ctx = null;
      else if (popover || drag || move) { popover = null; drag = null; move = null; stopEdgeScroll(); }
      else if (findingsOpen || helpOpen) { findingsOpen = false; helpOpen = false; }
      else if (screen === 'project' && step === 'installation' && !touring && !typing(e)) { if (instView === 'list' && listMore) listMore = false; else selected = null; }
      return;
    }
    // Raccourcis habituels, jamais nécessaires : Ctrl/Cmd + S enregistre (télécharge sur le web), Ctrl/Cmd + O ouvre.
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 's' || e.key === 'o' || e.key === 'n')) {
      e.preventDefault();
      if (demo) return; // la démonstration ne s'enregistre pas et n'est remplacée que depuis l'accueil
      if (e.key === 'o') openProject();
      else if (e.key === 'n') { if (screen === 'home' && canNew) newProject(); }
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
    if (screen === 'project' && step === 'installation' && instView !== 'schema') return;
    if (screen === 'project' && step === 'installation' && !touring) {
      // Suppr : supprime l'élément choisi. Ctrl/Cmd + D : duplique le circuit choisi.
      if ((e.key === 'Delete' || e.key === 'Backspace') && selected && !popover) { e.preventDefault(); removeSelected(); return; }
      // Alt + ↑ / ↓ : monter ou descendre l'élément choisi, comme les boutons du volet ; Alt + ← / → : un élément
      // recule ou avance sur sa dérivation (↑ et ↓ font de même pour lui).
      if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown' || ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && selected?.t === 'point')) && selected) {
        e.preventDefault();
        nudge(selected, e.key === 'ArrowUp' || e.key === 'ArrowLeft' ? -1 : 1);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'd') {
        e.preventDefault();
        if (selected?.t === 'circuit' && !fedBoard(selected.id)) duplicate(selected.id);
        else if (selected?.t === 'branch') duplicateBranch(selected.id);
        // Un élément choisi : sa dérivation entière (« interrupteur ─ lampe »), qu'on choisit rarement en tant que telle.
        else if (selected?.t === 'point') { const f = findItem(selected.id); if (f) duplicateBranch(f.b.id); }
        return;
      }
    }
    if (e.code === 'Space') { spaceHeld = true; e.preventDefault(); }
    if (e.shiftKey && e.code === 'Digit1') fit();
  }
  function onkeyup(e: KeyboardEvent) {
    if (e.code === 'Space') spaceHeld = false;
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

{#if screen === 'project'}
<header class="bar glass">
  <div class="left">
    <button class="quiet back" title={t('home.back')} aria-label={t('home.back')} onclick={() => goHome()}><svg class="logo" viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7" /><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" /><circle cx="9.4" cy="10.3" r="2.6" /></svg><span class="lbl">{t('home.back')}</span></button>
    <span class="sepv" aria-hidden="true"></span>
    <button class="quiet file" title="{fileName ?? (view?.address || t('home.untitled'))} · {fileStatus} — {t('file.show')}" onclick={async () => { step = 'project'; await tick(); document.getElementById('project-file')?.scrollIntoView({ block: 'start' }); }}>
      <span class="fname">{fileName ?? (view?.address || t('home.untitled'))}</span>
      <span class="fstate" class:failed={saveFailed || notKept} class:busy={!saveFailed && !notKept && (bridge?.target === 'web' || saving || !!view?.dirty)}><i></i><span>{fileStatus}</span></span>
    </button>
  </div>
  <nav class="steps" class:ready={thumbReady} bind:this={stepsEl}>
    <span class="thumb" style:left="{thumb.x}px" style:width="{thumb.w}px"></span>
    {#each STEPS as name, i}
      <button class:on={step === name} class:done={i < STEPS.indexOf(step)} aria-current={step === name ? 'step' : undefined} title={t('step.' + name)} aria-label={t('step.' + name)} onclick={() => openStep(name)}>
        <span class="node"></span><span class="lbl">{t('step.' + name)}</span>{#if name === 'installation' && started && (toFix || toCheck)}<span class="badge" class:warn={!toFix} title={findingsText}>{toFix || toCheck}</span>{/if}
      </button>
    {/each}
  </nav>
  <div class="right">
    <!-- Deux flèches sans texte : exception à « jamais une icône seule », décidée par l'utilisateur le 13 novembre 2026
         (docs/adr/0022-barre-du-projet.md). Le nom et le raccourci sont dans l'infobulle et pour le lecteur d'écran. -->
    <div class="history">
      <button class="quiet icon" disabled={!view?.can_undo} title={t('action.undoTip')} aria-label={t('action.undo')} onclick={() => send({ op: 'undo' })}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.5 4.5 11 9 15.5M5 11h9.5a4.5 4.5 0 0 1 0 9H11" /></svg>
      </button>
      <button class="quiet icon" disabled={!view?.can_redo} title={t('action.redoTip')} aria-label={t('action.redo')} onclick={() => send({ op: 'redo' })}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6.5 19.5 11 15 15.5M19 11H9.5a4.5 4.5 0 0 0 0 9H13" /></svg>
      </button>
    </div>
    <span class="sepv" aria-hidden="true"></span>
    {#if !demo}<button class="save" class:done={savedFlash} title={t(bridge?.target === 'web' ? 'file.downloadTip' : 'file.saveTip')} onclick={saveNow}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        {#if savedFlash}<path d="M5 12.5l4.5 4.5L19 7.5" />
        {:else if bridge?.target === 'web'}<path d="M12 4.5V15M7.5 10.5 12 15l4.5-4.5M5 19.5h14" />
        {:else}<path d="M5.5 4.5h10.5l3.5 3.5v11.5h-14zM8.5 4.5v4.5h6.5V4.5M8.5 19.5v-6h7v6" />{/if}
      </svg>{t(bridge?.target === 'web' ? 'file.downloadProject' : 'file.save')}
    </button>{/if}
    <span class="sr" role="status">{savedFlash ? t(bridge?.target === 'web' ? 'file.downloaded' : 'file.saved') : ''}</span>
  </div>
</header>
{/if}

<!-- Toujours présent (vide le plus souvent) : le rappel du web s'insère sans décaler la page. -->
{#snippet reminder(style = '')}
  <div class="remind" role="status" {style}>
    <span>{t('web.reminder')}</span>
    <button onclick={(e) => { e.stopPropagation(); saveCopy(); }}>{t('file.download')}</button>
    <button class="quiet" onclick={(e) => { e.stopPropagation(); remind = false; remindQuietUntil = Date.now() + REMIND_AFTER_MS; }}>{t('web.later')}</button>
  </div>
{/snippet}
<!-- Le câble propre et l'appareil de tableau d'une dérivation : dans sa fiche, et dans celle de chacun de ses éléments. -->
{#snippet branchSettings(b: Branch, c: Circuit)}
  <label class="chk"><input type="checkbox" checked={b.segment !== null} onchange={(e) => setSegment(b, e.currentTarget.checked ? {} : null, c)} /> {t('point.segment')}</label>
  {#if b.segment}
    {@const sg = b.segment}
    <p class="muted">{t('point.segmentHelp')}</p>
    <label class="f">{t('circuit.cable')}
      <select value={sg.cable} onchange={(e) => setSegment(b, { cable: e.currentTarget.value }, c)}>
        {#each view?.cables ?? [] as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
      </select>
    </label>
    <label class="f">{t('circuit.section')}
      <select value={sg.section_x10} onchange={(e) => setSegment(b, { section_x10: +e.currentTarget.value }, c)}>
        {#each SECTIONS as x}<option value={x}>{section(x)}</option>{/each}
      </select>
    </label>
    <label class="f">{t('circuit.laying')}
      <select value={sg.laying} onchange={(e) => setSegment(b, { laying: e.currentTarget.value }, c)}>
        {#each view?.layings ?? [] as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
      </select>
    </label>
    <label class="chk"><input type="checkbox" checked={!!sg.in_conduit} disabled={!conduitOk(sg.laying)} onchange={(e) => setSegment(b, { in_conduit: e.currentTarget.checked }, c)} /> {t('circuit.inConduit')}</label>
    <label class="f">{t('circuit.length')}
      <input type="number" min="1" max="1000" inputmode="numeric" value={sg.length_m ?? ''} onchange={(e) => setSegment(b, { length_m: metres(e.currentTarget.value) }, c)} />
    </label>
  {/if}
  <label class="f">{t('point.device')}
    <select value={b.device ?? ''} onchange={(e) => run({ type: 'set_device', branch: b.id, device: e.currentTarget.value || null })}>
      <option value="">{t('point.noDevice')}</option>
      {#each (view?.devices ?? []).filter((d) => !d.light_only || d.key === b.device || b.items.some(switchable)) as d}<option value={d.key}>{t('kind.device_' + d.key)}</option>{/each}
    </select>
  </label>
  {#if b.device === 'teleswitch' || b.device === 'timer'}
    <!-- Les boutons-poussoirs du télérupteur ou de la minuterie : un nombre réglé sur lui, dessinés en parallèle au-dessus
         de la dérivation et placés un à un sur le plan (docs/adr/0025-telerupteur-et-boutons-poussoirs.md,
         docs/adr/0028-minuterie-et-prise-commandee.md). Des boutons de 1 à 10, comme les intermédiaires du va-et-vient :
         on voit tous les choix, sans rien taper. Une minuterie peut n'en avoir aucun (0), comme avant le format 19. -->
    <fieldset class="opts">
      <legend>{t('branch.buttons')}</legend>
      <div class="choice five">
        {#each b.device === 'timer' ? [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] : [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] as n}<button class:on={b.buttons === n} aria-pressed={b.buttons === n} onclick={() => { if (b.buttons !== n) run({ type: 'set_buttons', branch: b.id, buttons: n }); }}>{n}</button>{/each}
      </div>
      <p class="muted">{t(b.device === 'timer' ? 'branch.buttonsHelpTimer' : 'branch.buttonsHelp')}</p>
    </fieldset>
  {/if}
{/snippet}
<!-- Un transformateur : trois réglages visibles d'emblée, des valeurs courantes proposées et des champs bornés avec leur unité. -->
{#snippet transformerSettings(p: Point)}
  {@const vin = p.volts_in ?? 230}
  {@const vout = p.volts_out ?? 12}
  {@const pw = p.power_w ?? 60}
  <h3>{t('transformer.title')}</h3>
  <label class="f">{t('transformer.in')}
    <span class="unit"><input inputmode="numeric" maxlength="4" value={vin} aria-invalid={tfError?.point === p.id && tfError.field === 'in'} onchange={(e) => setTransformer(p, 'in', e.currentTarget.value, e.currentTarget)} /><span>V</span></span>
  </label>
  <fieldset class="opts">
    <legend>{t('transformer.out')}</legend>
    <div class="choice">
      {#each VOLTS_OUT as v}<button class:on={vout === v} aria-pressed={vout === v} onclick={() => { if (vout !== v) setTransformer(p, 'out', String(v)); }}>{v} V</button>{/each}
    </div>
    <label class="f">{t('transformer.other')}
      <span class="unit"><input inputmode="numeric" maxlength="4" value={vout} aria-invalid={tfError?.point === p.id && tfError.field === 'out'} onchange={(e) => setTransformer(p, 'out', e.currentTarget.value, e.currentTarget)} /><span>V</span></span>
    </label>
  </fieldset>
  <label class="f">{t('transformer.power')}
    <span class="unit"><input inputmode="numeric" maxlength="5" value={pw} aria-invalid={tfError?.point === p.id && tfError.field === 'power'} onchange={(e) => setTransformer(p, 'power', e.currentTarget.value, e.currentTarget)} /><span>W</span></span>
  </label>
  {#if tfError?.point === p.id}
    <p class="bad" role="alert">{t(tfError.field === 'power' ? 'transformer.badPower' : 'transformer.badVolts', { max: tfError.field === 'power' ? POWER_MAX : VOLTS_MAX })}</p>
  {/if}
{/snippet}
<!-- La note libre d'un élément : une ligne, validée en quittant le champ ou à Entrée ; un seul `set_note` annulable. -->
{#snippet noteField(p: Point)}
  <label class="f note">{t('note.label')}
    <input value={p.note ?? ''} maxlength={MAX_NOTE_CHARS} placeholder={t('note.placeholder')} onchange={(e) => run({ type: 'set_note', point: p.id, note: e.currentTarget.value })}
      onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
  </label>
  <p class="muted">{t('note.help', { max: MAX_NOTE_CHARS })}</p>
{/snippet}
<!-- Sélection croisée : dans la fiche d'un point ou d'un tableau, le chemin vers son symbole sur le plan. -->
{#snippet onPlan(target: Target)}
  <button onclick={() => showOnPlan(target)}>{t(view && floorsOf(view.document.floors, target).length ? 'cross.showOnPlan' : 'cross.placeOnPlan')}</button>
{/snippet}
<!-- Sous la rangée des gestes : les niveaux où il est posé, quand la maison en a plusieurs. -->
{#snippet placedOn(target: Target)}
  {@const where = view ? floorsOf(view.document.floors, target) : []}
  {#if where.length && doc && doc.floors.length > 1}
    <p class="muted">{t('cross.placedOn')} {where.map((f) => f.name || t('floor.default')).join(', ')}</p>
  {/if}
{/snippet}
<!-- Posé par-dessus le haut de l'étape, sans rien décaler : il apparaît après une modification, parfois en plein geste.
     À l'étape Installation, il se pose sur le schéma, à gauche du volet de réglages. -->
<div class="remindwrap">{#if remind && screen === 'project' && step !== 'installation'}{@render reminder()}{/if}</div>

{#if importReport && screen === 'project'}
  <!-- Après l'ouverture d'un fichier Trikker : ce que le fichier disait autrement, une fois, jusqu'à « Fermer ». -->
  <section class="import glass" aria-labelledby="import-report">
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
{#if !view || !doc || !bridge}
  <p class="loading">{t('loading')}</p>
{:else if screen === 'home'}
  <Home {bridge} {view} {recents} {canNew} {message} {unclean} {recovery} start={homeStart} actions={homeActions} />
{:else if step === 'project'}
  <Project meta={doc.meta} address={view?.address ?? ""} {run} onnext={() => (step = 'installation')} target={bridge.target} {fileName} {message} {demo} onsavecopy={saveCopy} onsavetemplate={saveTemplate} />
{:else if step === 'plan'}
  <Plan {view} {run} {message} bind:floorId={planFloor} {selected} onselect={(target) => (selected = target)} onshow={showInSchema}
    arrive={planPlace} onplaced={() => (planPlace = null)} onadded={(key) => { pushRecentKind(key); recent = recentKinds(); }}
    background={(floor, data) => send({ op: 'background', floor, data })}
    image={(floor, data, x, y) => send({ op: 'image', floor, data, x, y })}
    picture={async (key) => (await bridge!.send({ op: 'picture', key })).file ?? ''} />
{:else if step === 'dossier'}
  <Dossier {view} busy={pdfBusy} notice={pdfNotice} {message} onpdf={exportPdf} ontrikker={demo ? undefined : exportTrikker} report={trikkerReport}
    onclosereport={() => (trikkerReport = null)}
    onpaper={(a3) => { pdfNotice = ''; run({ type: 'set_paper', a3 }); }}
    onunit={(on) => { pdfNotice = ''; run({ type: 'set_milliamps', on }); }} onfix={() => (step = 'installation')} />
{:else}
  <main class:withlib={instView === 'schema'}>
    {#if instView !== 'schema'}
      <!-- La liste et le tableau prennent toute la largeur : la bibliothèque sert au schéma. -->
    {:else if libOpen}
      <aside class="lib">
        <Library catalog={view.catalog} devices={view.devices} onpick={pick} oncollapse={() => { libOpen = false; setLibraryOpen(false); }}
          ondragstart={(key, e) => { drag = { key, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, over: null }; }} />
      </aside>
    {:else}
      <aside class="lib folded">
        <button class="unfold" title={t('library.show')} aria-label={t('library.show')} onclick={() => { libOpen = true; setLibraryOpen(true); }}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg><span>{t('library.title')}</span>
        </button>
      </aside>
    {/if}

    <div class="work" class:wide={instView !== 'schema'}>
      <div class="viewbar">
        <div class="seg" role="group" aria-label={t('installation.view')}>
          <button class:on={instView === 'schema'} aria-pressed={instView === 'schema'} onclick={() => showInstallation('schema')}>{t('installation.schema')}</button>
          <button class:on={instView === 'list'} aria-pressed={instView === 'list'} onclick={() => showInstallation('list')}>{t('installation.list')}</button>
          <button class:on={instView === 'board'} aria-pressed={instView === 'board'} onclick={() => showInstallation('board')}>{t('installation.board')}</button>
        </div>
        {#if instView === 'list' && view.rows.length}
          <span class="count">{t(view.rows.length > 1 ? 'list.countN' : 'list.count', { n: view.rows.length })}</span>
          <span class="hint">{t('list.hint')}</span>
        {/if}
      </div>
      <div class="stage">
        {#if instView === 'board'}
          <div class="listwrap" style="right: {panelOpen ? PANEL_W : 0}px">
            <BoardView {view} {selected} {boardName} onselect={(target) => { selected = target; popover = null; }} />
          </div>
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if notice}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); bottom: 24px">
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={undoNotice}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        {:else if instView === 'list'}
          <div class="listwrap" style="right: {panelOpen ? PANEL_W : 0}px">
            <CircuitTable {view} {selected} breakers={BREAKERS} sections={SECTIONS} {section} {boardName} {holderLabel} {run}
              onselect={(id) => { selected = { t: 'circuit', id }; }} onmore={(id) => { selected = { t: 'circuit', id }; listMore = true; }} onschema={() => showInstallation('schema')} />
          </div>
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if notice}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); bottom: 24px">
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={undoNotice}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        {:else}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <section class="canvas" class:dragging={drag?.active || move?.active} oncontextmenu={openContext} bind:this={viewport} onpointerdown={viewportDown}
          onpointermove={(e) => { if (vpRect && e.pointerType !== 'touch') pointer = { x: e.clientX - vpRect.left, y: e.clientY - vpRect.top }; }} onpointerleave={() => (pointer = null)}
          style="background-position: {cam?.x ?? 0}px {cam?.y ?? 0}px; background-size: {grid}px {grid}px"
          onclick={(e) => { ctx = null; if (swallowClick) return; findingsOpen = false; helpOpen = false; if (!(e.target as Element).closest('[data-t]')) { selected = null; popover = null; } }}>
          {#if cam}
            <div class="sheet" style="transform: translate({cam.x}px, {cam.y}px) scale({cam.k})">
              <Unifilaire scene={view.scene} {selected} {flash} droppable={drag?.active ? (target) => accepts(target, drag!.key) : null} over={drag?.over ?? null} moved={move?.active ? move.what : null} {lit}
                onselect={(target) => { if (swallowClick) return; selected = target; popover = null; }} onhover={hoverBranch} />
            </div>
            <AddSlots scene={view.scene} {cam} {pointer} rail={railSlot} open={slotOpen} shown={slotShown} preview={slotPreview} label={slotLabel} short={slotShort} over={drag?.over ?? null} active={popover?.at === undefined ? popover?.target ?? null : null}
              moving={!!drag?.active || !!move?.active} hidePlus={!!move?.active} {lineMark} {insertLabel} {itemMark} {itemInsertLabel} {circuitMark} {circuitInsertLabel} {diffMark} oninsertdiff={insertDifferential} {holderBranch} {diffBranch} onhover={hoverBranch} room={(vpRect?.width ?? 0) - (panelOpen ? PANEL_W : 0)} onadd={openAdd} oninsertcircuit={insertCircuit} />
          {/if}
          {#if cam && startDiff && !drag?.active}
            <div class="empty" role="note" style:left="calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px)">
              <b>{t('empty.title')}</b>
              <p>{t('empty.text')}</p>
              <div class="emptyactions">
                <button class="primary" onclick={(e) => { e.stopPropagation(); firstCircuit(); }}>{t('add.circuit')}</button>
                <button onclick={(e) => { e.stopPropagation(); goHome('templates'); }}>{t('empty.template')}</button>
              </div>
            </div>
          {/if}
          {#if message}<p class="msg" role="alert">{message}</p>{/if}
          {#if remind && !drag?.active && !move?.active}{@render reminder(`left: calc(50% - ${(panelOpen ? PANEL_W : 0) / 2}px); max-width: min(640px, calc(100% - ${(panelOpen ? PANEL_W : 0) + 32}px))`)}{/if}
          {#if notice && !drag?.active && !move?.active}
            <div class="toast" role="status" style="left: calc(50% - {(panelOpen ? PANEL_W : 0) / 2}px); bottom: {startDiff ? 160 : 24}px">
              <span>{notice.text}</span>
              {#if view.can_undo}<button onclick={(e) => { e.stopPropagation(); undoNotice(); }}>{t('action.undo')}</button>{/if}
            </div>
          {/if}
        </section>
        {/if}

        {#if panelOpen}
          <!-- La fiche : tout est visible, rangé en blocs titrés, sans repli (22 novembre 2026). Le corps défile ; les gestes
               sont une rangée fine sous le titre ; « Supprimer » reste au pied, toujours visible. -->
          <aside class="panel">
            <button class="quiet close" title={t('panel.close')} aria-label={t('panel.close')} onclick={() => { if (instView === 'list') listMore = false; else { selected = null; popover = null; } }}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
            </button>
          <div class="pbody">
          {#if selected?.t === 'meter'}
            <h2>{t('target.meter')}</h2>
            <label class="f">{t('network.label')}
              <select value={doc.network} onchange={(e) => run({ type: 'set_network', network: e.currentTarget.value as Network })}>
                {#each NETWORKS as n}<option value={n}>{t('network.' + n)}</option>{/each}
              </select>
            </label>
            <label class="chk"><input type="checkbox" checked={doc.surge} onchange={(e) => run({ type: 'set_surge', on: e.currentTarget.checked })} /> {t('surge.add')}</label>
            {@const sp = doc.supply}
            {@const live = doc.network === 'mono230' || doc.network === 'bi230' ? 2 : doc.network === 'tri230' ? 3 : 4}
            <h3>{t('supply.title')}</h3>
            <label class="f">{t('supply.cable')}
              <select value={sp.cable} onchange={(e) => setSupply({ cable: e.currentTarget.value })}>
                {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.section')}
              <select value={sp.section_x10} onchange={(e) => setSupply({ section_x10: +e.currentTarget.value })}>
                {#each SUPPLY_SECTIONS as x}<option value={x}>{section(x)}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.conductors')}
              <select value={sp.conductors ?? ''} onchange={(e) => setSupply({ conductors: e.currentTarget.value ? +e.currentTarget.value : null })}>
                <option value="">{t('circuit.conductorsAuto', { n: live })}</option>
                {#each CONDUCTORS.filter((n) => n >= live) as n}<option value={n}>{n}</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.laying')}
              <select value={sp.laying} onchange={(e) => setSupply({ laying: e.currentTarget.value, in_conduit: !!sp.in_conduit && conduitOk(e.currentTarget.value) })}>
                {#each view.layings as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
              </select>
            </label>
            <label class="chk"><input type="checkbox" checked={!!sp.in_conduit} disabled={!conduitOk(sp.laying)} onchange={(e) => setSupply({ in_conduit: e.currentTarget.checked })} /> {t('circuit.inConduit')}</label>
            <label class="f">{t('circuit.fire')}
              <select value={sp.fire_class ?? ''} onchange={(e) => setSupply({ fire_class: e.currentTarget.value || null })}>
                <option value="">{t('circuit.fireUnknown')}</option>
                {#each FIRE_CLASSES as f}<option value={f}>{f}</option>{/each}
              </select>
            </label>
            <h3>{t('supply.operator')}</h3>
            <label class="f">{t('supply.meter')}
              <select value={sp.meter_a ?? ''} onchange={(e) => setSupply({ meter_a: e.currentTarget.value ? +e.currentTarget.value : null })}>
                <option value="">{t('supply.meterUnknown')}</option>
                {#each METER_A as a}<option value={a}>{a} A</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.breaking')}
              <select value={sp.meter_breaking_ka_x10 ?? ''} onchange={(e) => setSupply({ meter_breaking_ka_x10: e.currentTarget.value ? +e.currentTarget.value : null })}>
                <option value="">{t('supply.meterUnknown')}</option>
                {#each METER_BREAKING as k}<option value={k}>{k * 100} A</option>{/each}
              </select>
            </label>
            <label class="f">{t('supply.street')}
              <select value={sp.street?.cable ?? ''} onchange={(e) => { const cable = e.currentTarget.value; setSupply({ street: cable ? { cable, section_x10: sp.street?.section_x10 ?? sp.section_x10, conductors: sp.street?.conductors ?? null, laying: sp.street?.laying ?? 'buried', in_conduit: !!sp.street?.in_conduit } : null }); }}>
                <option value="">{t('supply.meterUnknown')}</option>
                {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
              </select>
            </label>
            {#if sp.street}
              {@const st = sp.street}
              <label class="f">{t('supply.streetSection')}
                <select value={st.section_x10} onchange={(e) => setSupply({ street: { ...st, section_x10: +e.currentTarget.value } })}>
                  {#each SUPPLY_SECTIONS as x}<option value={x}>{section(x)}</option>{/each}
                </select>
              </label>
              <label class="f">{t('supply.streetConductors')}
                <select value={st.conductors ?? ''} onchange={(e) => setSupply({ street: { ...st, conductors: e.currentTarget.value ? +e.currentTarget.value : null } })}>
                  <option value="">{t('circuit.conductorsAuto', { n: live })}</option>
                  {#each CONDUCTORS.filter((n) => n >= live) as n}<option value={n}>{n}</option>{/each}
                </select>
              </label>
              <label class="f">{t('supply.streetLaying')}
                <select value={st.laying} onchange={(e) => setSupply({ street: { ...st, laying: e.currentTarget.value, in_conduit: !!st.in_conduit && conduitOk(e.currentTarget.value) } })}>
                  {#each view.layings as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
                </select>
              </label>
              <label class="chk"><input type="checkbox" checked={!!st.in_conduit} disabled={!conduitOk(st.laying)} onchange={(e) => setSupply({ street: { ...st, in_conduit: e.currentTarget.checked } })} /> {t('circuit.inConduit')}</label>
            {/if}
            <p class="muted">{t('supply.help')}</p>
            <h3>{t('supply.earthTitle')}</h3>
            <label class="f">{t('supply.earth')}
              <input type="text" inputmode="decimal" maxlength="6" placeholder={t('supply.earthUnknown')} value={sp.earth_ohm_x10 === null ? '' : String(sp.earth_ohm_x10 / 10).replace('.', ',')} onchange={(e) => setSupply({ earth_ohm_x10: ohmsX10(e.currentTarget.value) })} />
            </label>
            <p class="muted">{t('supply.earthHelp')}</p>
          {:else if selected?.t === 'surge' && doc.surge}
            <h2>{t('target.surge')}</h2>
            <p class="muted">{t('surge.where')}</p>
            <p class="muted">{t('point.legend')}</p>
          {:else if selDiff}
            {@const d = selDiff}
            <h2>{t('target.differential')}</h2>
            <p class="muted">{d.parent === null ? t('differential.head') : t('differential.child')}{#if d.board !== doc.boards[0]?.id} · {boardName(d.board)}{/if}</p>
            {@const sib = diffSiblings(d)}
            {@const idx = sib.findIndex((x) => x.id === d.id)}
            {@const me = { t: 'differential', id: d.id } as Target}
            {@const leads = doc.differentials.some((x) => x.parent === d.id)}
            <div class="acts">
              <button disabled={!nudgeDrop(me, -1)} onclick={() => nudge(me, -1)}>{t('move.up')}</button>
              <button disabled={!nudgeDrop(me, 1)} onclick={() => nudge(me, 1)}>{t('move.down')}</button>
            </div>
            <!-- Un nom libre (« Étage », « Salle de bain »), écrit à côté du différentiel ; jamais une majuscule seule,
                 qui se confondrait avec la lettre d'un circuit. -->
            <label class="f wide">{t('differential.name')}
              <input value={d.name ?? ''} maxlength={MAX_DIFFERENTIAL_NAME} placeholder={t('differential.namePlaceholder')}
                onchange={async (e) => { const el = e.currentTarget; if (!(await run({ type: 'rename_differential', differential: d.id, name: el.value }))) el.value = d.name ?? ''; }}
                onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur(); }} />
            </label>
            <p class="muted">{t('differential.nameHelp')}</p>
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
            {#if !leads}
              <label class="f wide">{t('move.placedUnder')}
                <select value={d.parent ?? ''} onchange={(e) => { const v = e.currentTarget.value; const parent = v ? +v : null; applyMove(me, { t: 'differential', parent, at: diffSiblings({ board: d.board, parent }).length, stay: false }); }}>
                  <option value="">{t('move.asHead')}</option>
                  {#each doc.differentials.filter((x) => x.board === d.board && x.parent === null && x.id !== d.id) as h (h.id)}<option value={h.id}>{diffLabel(h)}</option>{/each}
                </select>
              </label>
            {:else}
              <p class="muted">{t('move.leadsHelp')}</p>
            {/if}
          {:else if selBoard}
            {@const b = selBoard}
            <h2>{t('target.board')}</h2>
            <div class="acts">{@render onPlan({ t: 'board', id: b.id })}</div>
            {@render placedOn({ t: 'board', id: b.id })}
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
              {/if}
            {/if}
          {:else if selCircuit}
            {@const c = selCircuit}
            <h2>{t('circuit.title', { letter: letterOf(c.id) })}</h2>
            {@const fed = fedBoard(c.id)}
            {@const sib = holderCircuits(c.differential)}
            {@const idx = sib.findIndex((x) => x.id === c.id)}
            {@const me = { t: 'circuit', id: c.id } as Target}
            <div class="acts">
              {#if !fed}<button onclick={() => duplicate(c.id)} title={t('circuit.duplicateHelp')}>{t('circuit.duplicate')}</button>{/if}
              <button disabled={!nudgeDrop(me, -1)} onclick={() => nudge(me, -1)}>{t('move.up')}</button>
              <button disabled={!nudgeDrop(me, 1)} onclick={() => nudge(me, 1)}>{t('move.down')}</button>
            </div>
            <label class="f">{t('circuit.name')}
              <input value={c.name} onchange={(e) => run({ type: 'rename_circuit', circuit: c.id, name: e.currentTarget.value })} />
            </label>
            <!-- Dans l'ordre du schéma : la protection (du différentiel au disjoncteur), puis le câble, puis le sous-tableau. -->
            <h3>{t('circuit.protection')}</h3>
            <!-- Une liste déroulante sur toute la largeur, le libellé au-dessus : avec plusieurs différentiels (300, 30,
                 10 mA…), la liste de tous les choix devenait trop longue ; sur la largeur, le nom n'est plus coupé
                 (choix de l'utilisateur, 22 novembre 2026). -->
            <label class="f wide">{t('move.protectedBy')}
              <select value={c.differential} onchange={(e) => { const id = +e.currentTarget.value; if (id !== c.differential) applyMove(me, { t: 'circuit', holder: id, at: holderCircuits(id).length, stay: false }); }}>
                {#each holdersOf(holderBoard(c.differential)) as h (h.id)}<option value={h.id}>{h.label}</option>{/each}
              </select>
            </label>
            <!-- Courbe et calibre se lisent ensemble, comme sur le schéma : « C20 ». -->
            <div class="pair">
              <label>{t('circuit.curveShort')}
                <select value={c.curve} onchange={(e) => run({ type: 'set_curve', circuit: c.id, curve: e.currentTarget.value as Curve })}>
                  {#each CURVES as k}<option value={k}>{k}</option>{/each}
                </select>
              </label>
              <label>{t('circuit.breaker')}
                <select value={c.breaker_a} onchange={(e) => run({ type: 'set_breaker', circuit: c.id, amps: +e.currentTarget.value })}>
                  {#each BREAKERS as a}<option value={a}>{a} A</option>{/each}
                </select>
              </label>
            </div>
            <p class="muted">{t('circuit.curve.' + c.curve)}</p>
            <label class="f">{t('circuit.breaking')}
              <select value={c.breaking_ka_x10} onchange={(e) => run({ type: 'set_breaking_capacity', circuit: c.id, breaking_ka_x10: +e.currentTarget.value })}>
                {#each BREAKING as x}<option value={x}>{ka(x)}</option>{/each}
              </select>
            </label>
            {#if doc.network !== 'mono230' && doc.network !== 'bi230'}
              <label class="chk"><input type="checkbox" checked={c.three_phase} onchange={(e) => run({ type: 'set_three_phase', circuit: c.id, on: e.currentTarget.checked })} /> {t('circuit.threePhase')}</label>
            {/if}
            {#if !fed}
              <label class="chk"><input type="checkbox" checked={c.rcd !== null} onchange={(e) => run({ type: 'set_rcbo', circuit: c.id, rcd: e.currentTarget.checked ? { sensitivity_ma: 30, kind: 'A' } : null })} /> {t('circuit.rcbo')}</label>
              {#if c.rcd}
                {@const r = c.rcd}
                <div class="pair">
                  <label>{t('differential.sensitivity')}
                    <select value={r.sensitivity_ma} onchange={(e) => run({ type: 'set_rcbo', circuit: c.id, rcd: { ...r, sensitivity_ma: +e.currentTarget.value } })}>
                      {#each RCBO_SENSITIVITIES as x}<option value={x}>{x} mA</option>{/each}
                    </select>
                  </label>
                  <label>{t('differential.type')}
                    <select value={r.kind} onchange={(e) => run({ type: 'set_rcbo', circuit: c.id, rcd: { ...r, kind: e.currentTarget.value as DifferentialType } })}>
                      {#each RCD_TYPES as k}<option value={k}>Type {k}</option>{/each}
                    </select>
                  </label>
                </div>
              {/if}
            {/if}
            <h3>{t('circuit.cableTitle')}</h3>
            <label class="f">{t('circuit.cable')}
              <select value={c.cable} onchange={(e) => run({ type: 'set_cable', circuit: c.id, cable: e.currentTarget.value })}>
                {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
              </select>
            </label>
            <!-- Conducteurs et section se lisent ensemble, comme sur le schéma : « 3G2,5 ». -->
            <div class="pair">
              <label>{t('circuit.conductorsShort')}
                <select value={c.conductors ?? ''} onchange={(e) => run({ type: 'set_conductors', circuit: c.id, conductors: e.currentTarget.value ? +e.currentTarget.value : null })}>
                  <option value="">{t('circuit.conductorsDefault', { n: autoConductors(c) })}</option>
                  {#each CONDUCTORS as n}<option value={n}>{n}</option>{/each}
                </select>
              </label>
              <label>{t('circuit.sectionShort')}
                <select value={c.section_x10} onchange={(e) => run({ type: 'set_section', circuit: c.id, section_x10: +e.currentTarget.value })}>
                  {#each SECTIONS as x}<option value={x}>{section(x)}</option>{/each}
                </select>
              </label>
            </div>
            <label class="f">{t('circuit.laying')}
              <!-- Le symbole de la pose choisie, tel qu'il est dessiné sur le schéma, à côté de son nom. -->
              <span class="withicon">
                <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html layingIcon(marksOf(c.laying, c.in_conduit))}</g></svg>
                <select value={c.laying} onchange={(e) => run({ type: 'set_laying', circuit: c.id, laying: e.currentTarget.value })}>
                  {#each view.layings as l (l.key)}<option value={l.key}>{t('laying.' + l.key)}</option>{/each}
                </select>
              </span>
            </label>
            <!-- Dans un tube, quelle que soit la pose (format 21) ; jamais en aérien, la case est alors grisée. -->
            <label class="chk"><input type="checkbox" checked={!!c.in_conduit} disabled={!conduitOk(c.laying)} onchange={(e) => run({ type: 'set_in_conduit', circuit: c.id, on: e.currentTarget.checked })} /> {t('circuit.inConduit')}</label>
            <!-- Le matériau du tube, écrit devant le câble (« ICTA - XVB 3G2,5 ») : seulement pour un câble dans un tube. -->
            {#if c.in_conduit}
              <label class="f">{t('circuit.conduit')}
                <select value={c.conduit ?? ''} onchange={(e) => run({ type: 'set_conduit', circuit: c.id, conduit: e.currentTarget.value || null })}>
                  <option value="">{t('conduit.none')}</option>
                  {#each view.conduits as m (m.key)}<option value={m.key}>{t('conduit.' + m.key)}</option>{/each}
                </select>
              </label>
            {/if}
            <label class="chk"><input type="checkbox" checked={c.protective} onchange={(e) => run({ type: 'set_protective_conductor', circuit: c.id, on: e.currentTarget.checked })} /> {t('circuit.protective')}</label>
            <label class="f">{t('circuit.fire')}
              <select value={c.fire_class ?? ''} onchange={(e) => run({ type: 'set_fire_class', circuit: c.id, fire_class: e.currentTarget.value || null })}>
                <option value="">{t('circuit.fireUnknown')}</option>
                {#each FIRE_CLASSES as f}<option value={f}>{f}</option>{/each}
              </select>
            </label>
            <label class="f">{t('circuit.length')}
              <input type="number" min="1" max="1000" inputmode="numeric" value={c.length_m ?? ''} onchange={(e) => run({ type: 'set_length', circuit: c.id, length_m: metres(e.currentTarget.value) })} />
            </label>
            <p class="muted">{t('circuit.lengthHelp')}</p>
            {#if fed}
              <h3>{t('target.board')}</h3>
              <p class="muted">{t('board.feeds', { name: fed.name })}</p>
              <button onclick={() => { selected = { t: 'board', id: fed.id }; }}>{t('board.open')}</button>
            {:else if c.branches.length === 0}
              <h3>{t('target.board')}</h3>
              <p class="muted">{t('board.addHelp')}</p>
              <button onclick={() => addBoard(c.id)}>{t('board.add')}</button>
            {/if}
          {:else if selBranch}
            <!-- La fiche d'une dérivation : ses éléments dans l'ordre, ses gestes, son câble et son appareil de tableau. -->
            {@const { c: bc, b, j } = selBranch}
            {@const me = { t: 'branch', id: b.id } as Target}
            <h2>{t('branch.title', { labels: branchLabels(b) }).trim()}</h2>
            <p class="muted">{t('branch.where', { letter: letterOf(bc.id), n: j + 1 })}</p>
            <div class="acts">
              <button onclick={() => duplicateBranch(b.id)}>{t('circuit.duplicate')}</button>
              <button disabled={!nudgeDrop(me, -1)} onclick={() => nudge(me, -1)}>{t('move.up')}</button>
              <button disabled={!nudgeDrop(me, 1)} onclick={() => nudge(me, 1)}>{t('move.down')}</button>
            </div>
            <h3>{t('branch.items')}</h3>
            <ol class="items">
              {#each b.items as item (item.id)}
                <li><button onclick={() => (selected = { t: 'point', id: item.id })}>
                  <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(item.kind, item.per_box)}</g></svg>
                  <span>{itemName(item)}</span>
                </button></li>
              {/each}
            </ol>
            {#if b.items.length < 8}
              <button onclick={(e) => openAdd(me, e.currentTarget.getBoundingClientRect())}>{t('branch.addItem')}</button>
            {/if}
            {@render branchSettings(b, bc)}
            <label class="f">{t('move.inCircuit')}
              <select value={bc.id} onchange={(e) => { const to = +e.currentTarget.value; applyMove(me, { t: 'branch', circuit: to, at: doc.circuits.find((x) => x.id === to)?.branches.length ?? 0, stay: false }); }}>
                {#each pointHolders as x (x.id)}<option value={x.id}>{t('circuit.title', { letter: letterOf(x.id) })}{x.name ? ' · ' + x.name : ''}</option>{/each}
              </select>
            </label>
          {:else if selPoint}
            {@const { c: pc, b: pb, i: pi, j: pj, p } = selPoint}
            {@const k = kindOf(p.kind)}
            {@const me = { t: 'point', id: p.id } as Target}
            <h2>{itemName(p)}</h2>
            <p class="muted">{t('branch.where', { letter: letterOf(pc.id), n: pj + 1 })}</p>
            <div class="acts">
              <button disabled={!nudgeDrop(me, -1)} onclick={() => nudge(me, -1)}>{t('move.before')}</button>
              <button disabled={!nudgeDrop(me, 1)} onclick={() => nudge(me, 1)}>{t('move.after')}</button>
              {@render onPlan(me)}
            </div>
            {@render placedOn(me)}
            {#if k?.switch}
              <!-- Une commande : ce qu'elle commande se calcule (les lampes qui la suivent), ses réglages sont ici. -->
              <p class="muted">{pointLabel(p.id) ? t('switch.controls', { labels: pointLabel(p.id) }) : t('switch.controlsNothing')}</p>
              <fieldset class="opts">
                <legend>{t('switch.kind')}</legend>
                <div class="kinds">
                  {#each switchKinds as key (key)}
                    <button class:on={p.kind === key} aria-pressed={p.kind === key} onclick={() => { if (p.kind !== key) run({ type: 'set_switch_kind', point: p.id, kind: key }); }}>
                      <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key)}</g></svg><span>{t('kind.' + key)}</span>
                    </button>
                  {/each}
                </div>
              </fieldset>
              {#if p.kind === 'control_two_way'}
                <fieldset class="opts">
                  <legend>{t('point.intermediates')}</legend>
                  <div class="choice">
                    {#each [0, 1, 2, 3, 4] as n}<button class:on={p.intermediates === n} aria-pressed={p.intermediates === n} onclick={() => run({ type: 'set_intermediates', point: p.id, intermediates: n })}>{n}</button>{/each}
                  </div>
                  <p class="muted">{t('switch.total', { total: p.intermediates + 2 })}</p>
                </fieldset>
              {:else if p.kind === 'control_double'}
                {@const lights = lightsAfter(pb, pi)}
                {#if lights.length >= 2}
                  {@const split = Math.min(p.split, lights.length - 1)}
                  <fieldset class="opts">
                    <legend>{t('switch.split')}</legend>
                    <div class="choice">
                      {#each lights.slice(0, -1) as _, n}<button class:on={split === n + 1} aria-pressed={split === n + 1} onclick={() => run({ type: 'set_split', point: p.id, split: n + 1 })}>{n + 1}</button>{/each}
                    </div>
                    <p class="muted">{t('switch.outputs', { a: lights.slice(0, split).map((x) => pointLabel(x.id)).join(', '), b: lights.slice(split).map((x) => pointLabel(x.id)).join(', ') })}</p>
                  </fieldset>
                {:else}
                  <p class="muted">{t('switch.splitNeed')}</p>
                {/if}
              {/if}
            {:else}
              {#if p.kind === 'transformer'}{@render transformerSettings(p)}{/if}
              {#if pi > 0 && !k?.socket && !k?.light && kindOf(pb.items[pi - 1].kind)?.socket}
                <p class="muted">{t('point.plugged', { label: pointLabel(pb.items[pi - 1].id) })}</p>
              {/if}
              {#if k?.socket}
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
                  <!-- Commandée par l'interrupteur juste avant elle (prise extérieure derrière un interrupteur bipolaire) :
                       proposé seulement quand un interrupteur la précède (docs/adr/0028-minuterie-et-prise-commandee.md). -->
                  {#if pi > 0 && kindOf(pb.items[pi - 1].kind)?.switch || p.controlled}
                    <label class="chk"><input type="checkbox" checked={!!p.controlled} onchange={(e) => run({ type: 'set_socket_option', point: p.id, option: 'controlled', on: e.currentTarget.checked })} /> {t('socket.controlled')}</label>
                  {/if}
                </fieldset>
              {/if}
              <!-- Un luminaire étanche porte un « h » à côté de son symbole, expliqué en légende. -->
              {#if k?.light}
                <label class="chk"><input type="checkbox" checked={p.waterproof} onchange={(e) => run({ type: 'set_socket_option', point: p.id, option: 'waterproof', on: e.currentTarget.checked })} /> {t('light.waterproof')}</label>
              {/if}
              {#if !k?.dedicated}
                <label class="f">{k?.socket ? t('point.boxes') : t('point.quantity')}
                  <select value={p.quantity} onchange={(e) => run({ type: 'set_quantity', point: p.id, quantity: +e.currentTarget.value })}>
                    {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}<option value={n}>x{n}</option>{/each}
                  </select>
                </label>
                {#if p.quantity > 1}
                  <label class="chk"><input type="checkbox" checked={p.side_by_side} onchange={(e) => run({ type: 'set_side_by_side', point: p.id, on: e.currentTarget.checked })} /> {t('point.sideBySide')}</label>
                {/if}
              {/if}
            {/if}
            {@render noteField(p)}
            {#if k?.official === null || (k?.light && p.waterproof) || (pb.device && view.devices.find((d) => d.key === pb.device)?.official === null) || (k?.socket && view.scene.legend.includes('socket/1:' + SOCKET_OPTIONS.filter((o) => p[o]).map((o) => SOCKET_LETTER[o]).join('')))}<p class="muted">{t('point.legend')}</p>{/if}
            <!-- Le câble et l'appareil de tableau sont ceux de toute la dérivation : dit comme tel. -->
            <h3>{t('branch.settings')}</h3>
            {#if pb.items.length > 1}
              <p class="muted">{t('branch.settingsHelp')}</p>
              <button onclick={() => detach(p.id)}>{t('branch.detach')}</button>
            {/if}
            {@render branchSettings(pb, pc)}
            <label class="f">{t('move.inCircuit')}
              <select value={pc.id} onchange={(e) => { const to = +e.currentTarget.value; applyMove(me, { t: 'detach', circuit: to, at: doc.circuits.find((x) => x.id === to)?.branches.length ?? 0, stay: false }); }}>
                {#each pointHolders as x (x.id)}<option value={x.id}>{t('circuit.title', { letter: letterOf(x.id) })}{x.name ? ' · ' + x.name : ''}</option>{/each}
              </select>
            </label>
          {/if}
          </div>
          {#if canRemove}
            <div class="pfoot"><button class="danger" onclick={removeSelected}>{t('action.remove')}</button></div>
          {/if}
          </aside>
        {/if}
      </div>

      <!-- Barre d'état : la vérification à gauche, la vue à droite (docs/04-ux.md, « Structure de l'interface »). -->
      <footer class="status">
        <div class="pin">
          <button class="checks {worst}" aria-expanded={findingsOpen} title={t('status.findings')} onclick={() => { findingsOpen = !findingsOpen; helpOpen = false; }}>
            <i></i>{findingsText}
            <svg class="chev" class:open={findingsOpen} viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6" /></svg>
          </button>
          {#if findingsOpen}
            <div class="drawer" role="region" aria-label={t('findings.title')}>
              <h2>{t('findings.title')}</h2>
              {#each view.findings as f}
                <button class="finding" class:warn={f.severity === 'warning'} onclick={() => { findingsOpen = false; if (f.code.startsWith('missing_')) step = 'project'; else if (f.code === 'points_to_place') openStep('plan'); selected = f.circuit !== null ? { t: 'circuit', id: f.circuit } : f.differential !== null ? { t: 'differential', id: f.differential } : null; }}>
                  <span>{t('finding.' + f.code, { letter: letterOf(f.circuit), value: f.value, limit: f.limit })}</span>
                  <small>{f.reference ? t('findings.reference', { ref: reference(f.reference) }) : t('findings.consistency')}</small>
                </button>
              {:else}
                <p class="ok">{t('findings.none')}</p>
              {/each}
            </div>
          {/if}
        </div>
        {#if instView === 'schema'}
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
                <ul><li>{t('help.wheel')}</li><li>{t('help.zoom')}</li><li>{t('help.pan')}</li><li>{t('help.fit')}</li><li>{t('help.move')}</li><li>{t('help.delete')}</li><li>{t('help.duplicate')}</li><li>{t('help.undo')}</li><li>{t('help.nudge')}</li><li>{t('help.context')}</li></ul>
              </div>
            {/if}
          </div>
        </div>
        {/if}
      </footer>
    </div>
  </main>

  {#if drag?.active}
    <div class="ghost" style="left: {drag.x}px; top: {drag.y}px"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(drag.key)}</g></svg></div>
  {/if}
  {#if move?.active}
    <div class="tag" style="left: {move.x}px; top: {move.y}px">{carries(move.what) ? t('move.withControlled', { name: moveLabel }) : moveLabel}</div>
  {/if}

  {#if ctx}
    {@const c = ctx.target}
    <div class="ctx" role="menu" tabindex="-1" aria-label={t('ctx.label')} style="left: {ctx.x}px; top: {ctx.y}px" use:focusIn
      onkeydown={(e) => { const items = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button:not(:disabled)')]; const i = items.indexOf(document.activeElement as HTMLButtonElement); if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); items[(i + (e.key === 'ArrowDown' ? 1 : items.length - 1)) % items.length]?.focus(); } }}>
      {#if c.t === 'circuit' && !fedBoard(c.id)}<button role="menuitem" onclick={() => ctxRun((x) => duplicate(x.id))}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
      {#if c.t === 'branch'}<button role="menuitem" onclick={() => ctxRun((x) => duplicateBranch(x.id))}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
      {#if c.t === 'point'}
        <button role="menuitem" disabled={!nudgeDrop(c, -1)} onclick={() => ctxRun((x) => nudge(x, -1))}>{t('move.before')}<kbd>Alt ←</kbd></button>
        <button role="menuitem" disabled={!nudgeDrop(c, 1)} onclick={() => ctxRun((x) => nudge(x, 1))}>{t('move.after')}<kbd>Alt →</kbd></button>
        {#if (findItem(c.id)?.b.items.length ?? 0) > 1}<button role="menuitem" onclick={() => ctxRun((x) => detach(x.id))}>{t('branch.detach')}</button>{/if}
      {:else}
        <button role="menuitem" disabled={!nudgeDrop(c, -1)} onclick={() => ctxRun((x) => nudge(x, -1))}>{t('move.up')}<kbd>Alt ↑</kbd></button>
        <button role="menuitem" disabled={!nudgeDrop(c, 1)} onclick={() => ctxRun((x) => nudge(x, 1))}>{t('move.down')}<kbd>Alt ↓</kbd></button>
      {/if}
      <button role="menuitem" class="danger" onclick={() => ctxRun(() => removeSelected())}>{t('action.remove')}<kbd>Suppr</kbd></button>
    </div>
  {/if}

  {#if popover && popPos}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="pop" role="dialog" tabindex="-1" aria-label={t('action.addHere')} bind:clientHeight={popH} style="left: {popPos.left}px; top: {popPos.top}px" onclick={(e) => e.stopPropagation()}>
      <div class="pophead">
        <b>{popover.target.t === 'meter' ? t('pop.meter') : popover.target.t === 'board' ? t('pop.board', { name: boardName(popover.target.id) }) : popover.target.t === 'differential' ? t('pop.differential') : popHead}</b>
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
          <!-- Les commandes, toujours à portée : on les pose avant la lampe, sur la même dérivation. -->
          <h3>{t('category.switches')}</h3>
          <div class="tiles">{#each switchKinds as key (key)}{@render tile(key)}{/each}</div>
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
  /* `--text-zoom` : la taille du texte sur le web (zoom CSS, `bridge.ts`), qui agrandit aussi `100vh`. */
  :global(#app) { height: calc(100vh / var(--text-zoom, 1)); display: flex; flex-direction: column; }
  .content { flex: 1; min-height: 0; display: grid; }
  .content.proj { padding: var(--gap); }

  /* Barre du projet : retour et fichier à gauche, étapes au centre, annuler et rétablir à droite. */
  /* Sur un grand écran, les étapes sont au centre. En dessous, la droite se réduit à ses deux boutons et le nom du
     projet prend toute la place qui reste : c'est lui qu'on doit lire en entier. */
  .bar { flex: none; display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); align-items: center; gap: 24px; height: var(--bar); margin: var(--gap) var(--gap) 0; padding: 0 8px 0 6px; }
  /* Pas de `flex: none` ici : le nom du projet doit pouvoir céder la place (sinon il passe sous les étapes). */
  .bar :global(button) { min-height: 36px; padding: 0 12px; font-size: 14px; white-space: nowrap; }
  .bar :global(button.quiet) { color: var(--text-2); }
  @media (max-width: 1500px) { .bar { grid-template-columns: minmax(0, 1fr) auto auto; } }
  .left, .right { display: flex; align-items: center; gap: 4px; min-width: 0; }
  .right { justify-content: flex-end; gap: 8px; }
  .right svg { flex: none; width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  /* Annuler, rétablir : deux flèches seules, sur une cible de 40 px. */
  .history { display: flex; gap: 2px; }
  .right .icon { width: 40px; min-height: 40px; padding: 0; display: grid; place-items: center; color: var(--text); }
  .right .icon svg { width: 20px; height: 20px; }
  /* Enregistrer : un bouton à filet, jamais plein (une seule action pleine par écran). La coche verte confirme. */
  .right .save { display: inline-flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px 0 12px; background: transparent; }
  .right .save.done svg { stroke: var(--ok); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .back { flex: none; display: inline-flex; align-items: center; gap: 10px; padding-left: 6px !important; }
  .back .logo { width: 26px; height: 26px; margin: 0; }
  .back .logo rect { fill: var(--accent); stroke: none; }
  .back .logo path { fill: none; stroke: #fff; stroke-width: 2.4; }
  .back .logo circle { fill: var(--volt); stroke: none; }
  .sepv { flex: none; width: 1px; height: 20px; margin: 0 4px; background: var(--line); }
  /* Quatre étapes au centre : sur une fenêtre étroite, le nom et l'état du fichier se coupent au lieu de passer dessous. */
  .file { flex: 0 1 auto; display: flex; align-items: center; gap: 10px; min-width: 0; overflow: hidden; }
  .fname { font-size: 15px; font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  /* Le nom du projet passe avant l'état : faute de place, l'état cède d'abord et se réduit à son point (son texte
     passe à la ligne, hors de vue, plutôt que d'être coupé au milieu d'un mot) ; il reste dans l'infobulle. */
  /* Un poids énorme : l'état cède tout avant que le nom ne perde une fraction de pixel, qui suffirait à le couper. */
  .fstate { flex: 0 1000000 auto; min-width: 6px; height: 20px; display: inline-flex; flex-wrap: wrap; column-gap: 6px; color: var(--muted); line-height: 20px; white-space: nowrap; overflow: hidden; }
  .fstate span { flex: none; }
  .fstate i { flex: none; width: 6px; height: 6px; margin: 7px 0; border-radius: 50%; background: var(--ok); }
  .fstate.busy i { background: #9aa3af; }
  /* Un enregistrement raté ne se réduit jamais à un point : c'est alors le nom qui cède. */
  .fstate.failed { flex-shrink: 0; color: var(--err); font-weight: 600; }
  .fstate.failed i { background: var(--err); }
  /* Le fil : les étapes sont des nœuds sur un conducteur. Le trait noir va jusqu'à l'étape en cours, seule
     « sous tension » (docs/adr/0023-le-fil.md). */
  /* Pas de trait entre les étapes : essayé en continu puis en petits bouts, il se lisait comme un tiret perdu
     (retiré à la demande de l'utilisateur, 13 novembre 2026). Les nœuds pleins disent ce qui est fait. */
  .steps { position: relative; display: flex; align-items: center; gap: 4px; height: 36px; }
  /* La pastille glisse d'une étape à l'autre, sans ressort. Les boutons gardent la même graisse et le même fond dans
     tous les états : leur largeur ne bouge pas pendant le glissement (sinon la pastille visait une cible mouvante,
     13 novembre 2026). */
  /* Pastille bleu pâle, texte à l'encre : sur le bleu vif, le texte noir et le compteur rouge se lisaient mal
     (demande de l'utilisateur, 17 novembre 2026). Le rond de l'étape en cours garde le bleu vif. */
  .steps .thumb { position: absolute; top: 0; height: 36px; border-radius: 18px; background: var(--accent-bg); }
  .steps.ready .thumb { transition: left .26s var(--ease), width .26s var(--ease); }
  .steps button { position: relative; display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px; border: 0; border-radius: 18px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 560; transition: color .2s ease; }
  .steps button:hover { background: transparent; color: var(--text); }
  .steps button.done, .steps button.on { color: var(--text); }
  .steps .node { flex: none; width: 9px; height: 9px; border-radius: 50%; border: 2px solid currentColor; background: #fff; transition: background-color .2s ease; }
  .steps button.done .node, .steps button.on .node { background: var(--accent); border-color: var(--accent); }
  .steps button.on .node { background: var(--volt); border-color: var(--volt); }
  /* Fenêtre étroite ou écran vertical : « Mes projets » se réduit au logo, puis seule l'étape en cours garde son nom
     (les autres restent des nœuds sur le fil, avec leur nom au survol et pour le lecteur d'écran). */
  @media (max-width: 1180px) { .steps button { gap: 6px; padding: 0 9px; } .right .save { padding: 0 10px 0 8px; } .right { gap: 4px; } .bar { gap: 12px; } .back .lbl { display: none; } .back { padding: 0 6px !important; } }
  @media (max-width: 940px) { .steps button:not(.on) .lbl { display: none; } .steps button:not(.on) { padding: 0 8px; } }
  .steps .badge { display: inline-flex; align-items: center; gap: 5px; font-size: 13px; font-weight: 600; color: var(--err); font-variant-numeric: tabular-nums; }
  .steps .badge::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--err); }
  .steps .badge.warn { color: var(--warn); }
  .steps .badge.warn::before { background: #d97706; }
  .remindwrap { position: relative; z-index: 25; height: 0; }
  .import { position: fixed; z-index: 30; top: calc(var(--bar) + 2 * var(--gap)); left: 50%; transform: translateX(-50%); width: min(560px, calc(100vw - 32px)); max-height: 60vh; overflow: auto; padding: 12px 16px 16px; border-radius: var(--radius-lg); }
  .import .ihead { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
  .import h2 { margin: 0 0 8px; font-size: 14px; font-weight: 600; }
  .import p { margin: 0 0 8px; font-size: 13px; color: var(--text-2); }
  .import ul { margin: 0; padding-left: 18px; display: grid; gap: 4px; font-size: 13px; color: var(--text-2); }
  .import .items { color: var(--muted); }
  .import .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; }
  .import .link:hover { background: transparent; text-decoration: underline; }
  .remind { position: absolute; z-index: 7; top: 8px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 12px; padding: 4px 4px 4px 14px; border: 1px solid #ecd9a8; border-radius: var(--radius); background: #fdf6e3; color: #5c3d00; font-size: 13px; width: max-content; max-width: min(640px, calc(100vw - 32px)); animation: remind-in .2s ease-out; }
  @keyframes remind-in { from { opacity: 0; transform: translate(-50%, -6px); } }
  @media (prefers-reduced-motion: reduce) { .remind { animation: none; } }
  /* Étroit (bibliothèque et fiche ouvertes) : le texte garde sa largeur de lecture et les boutons passent dessous, au
     lieu d'un mot par ligne (vu le 18 novembre 2026). */
  .remind { flex-wrap: wrap; row-gap: 4px; }
  .remind span { flex: 1 1 16em; min-width: 0; }
  .remind button { flex: none; min-height: 28px; padding: 0 10px; font-size: 13px; }
  .remind button.quiet { color: #5c3d00; }
  .dropzone { position: fixed; inset: 8px; z-index: 70; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: 8px; background: rgba(231, 238, 252, .88); pointer-events: none; }
  .dropzone span { font-size: 18px; font-weight: 600; color: var(--accent); }
  @media print { .bar { display: none; } :global(#app), .content { display: block; height: auto; } :global(body) { background: #fff; } }
  .muted { margin: 4px 0; font-size: 13px; color: var(--muted); }
  .loading { padding: 24px; color: var(--muted); }

  /* Installation : bibliothèque, schéma, réglages. Trois colonnes séparées par des filets. */
  /* Installation : la bibliothèque (repliable), puis le schéma sur toute la place restante, la barre d'état dessous.
     Le volet de réglages se pose sur la droite du schéma quand un élément est choisi. */
  /* La bibliothèque est une colonne à gauche, sur sa propre feuille, de la largeur de la colonne de l'étape Plan ; le
     schéma commence après elle et n'est jamais caché dessous (22 novembre 2026). Repliée, elle laisse un rail étroit
     et le schéma reprend la place. La fiche de réglages, elle, flotte sur la droite du schéma. */
  main { position: relative; display: grid; grid-template-columns: minmax(0, 1fr); min-height: 0; }
  main.withlib { grid-template-columns: auto minmax(0, 1fr); column-gap: var(--gap); }
  .work { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; min-width: 0; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .work.wide { grid-column: 1; }
  /* Schéma ou liste des circuits : même barre et même bascule que les outils de l'étape Plan. */
  .viewbar { display: flex; align-items: center; gap: 16px; min-height: 48px; padding: 6px 24px 6px 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  /* Mêmes onglets qu'à l'accueil (Réglages, Apprendre, RGIE) et dans les deux étapes : une pastille blanche sur le gris
     (17 novembre 2026 ; avant, noir à l'étape Installation et bleu pâle au Plan). */
  .seg { flex: none; display: flex; gap: 2px; padding: 2px; border-radius: var(--radius); background: rgba(12, 13, 16, .055); }
  .seg button { flex: none; min-height: 30px; padding: 0 12px; white-space: nowrap; border: 0; border-radius: 8px; background: transparent; font-size: 13px; color: var(--muted); font-weight: 540; }
  .seg button:hover { background: transparent; color: var(--text); }
  .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .viewbar .count { flex: none; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .viewbar .hint { min-width: 0; font-size: 13px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .listwrap { position: absolute; top: 0; left: 0; bottom: 0; overflow: auto; background: var(--panel); }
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
  .checks.idle { color: var(--text-2); }
  .checks.idle i { background: #9aa3af; }
  .checks.bad i { background: var(--err); }
  .checks .chev { width: 14px; height: 14px; fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform .12s ease; }
  .checks .chev.open { transform: rotate(180deg); }
  .drawer { position: absolute; left: -4px; bottom: calc(100% + 10px); z-index: 15; width: 420px; max-height: min(60vh, 480px); overflow: auto; padding: 12px 20px 8px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); }
  .drawer h2 { margin-bottom: 4px; font-size: 13px; font-weight: 600; letter-spacing: 0; color: var(--text-2); }
  .tools { display: flex; align-items: center; gap: 8px; }
  .zoom { display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); overflow: hidden; }
  .zoom button { min-height: 32px; padding: 0 10px; border: 0; border-radius: 0; background: transparent; font-size: 13px; font-variant-numeric: tabular-nums; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--hover); }
  .help { width: 32px; min-height: 32px; padding: 0; border-radius: 50%; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .bubble { position: absolute; right: 0; bottom: calc(100% + 10px); z-index: 15; width: 320px; padding: 12px 16px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); font-size: 13px; }
  .bubble ul { margin: 6px 0 0; padding-left: 18px; color: var(--text-2); }
  .bubble li + li { margin-top: 4px; }
  .ghost { position: fixed; z-index: 30; width: 52px; height: 52px; margin: -26px 0 0 -26px; padding: 8px; border: 1.5px solid var(--accent); border-radius: var(--radius); background: #fff; box-shadow: 0 4px 12px rgba(17, 24, 39, .12); pointer-events: none; }
  .ghost svg { width: 100%; height: 100%; display: block; }
  .ghost .sy { fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .ghost .sy :global(.fill) { fill: var(--text); }
  .ghost .sy :global(text) { fill: var(--text); stroke: none; font-family: var(--font); }
  aside { padding: 16px 20px; border-left: 1px solid var(--line); background: var(--panel); overflow: auto; }
  aside.lib { position: relative; width: 288px; min-height: 0; display: flex; flex-direction: column; padding: 0; border: 0; border-radius: var(--radius-lg);
    background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  aside.lib.folded { width: 48px; align-items: center; padding-top: 8px; }
  .unfold { display: flex; flex-direction: column; align-items: center; gap: 10px; width: 40px; min-height: 0; padding: 10px 0; border-color: transparent; background: transparent; color: var(--text-2); font-size: 13px; font-weight: 600; }
  .unfold span { writing-mode: vertical-rl; }
  .unfold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  /* La fiche : un panneau de verre posé sur le schéma, détaché du bord. Avec son écart, elle occupe PANEL_W. */
  aside.panel { position: absolute; top: var(--gap); right: var(--gap); bottom: var(--gap); z-index: 10; width: 336px; display: flex; flex-direction: column; padding: 0; border: 0; border-radius: var(--radius-lg); overflow: hidden;
    /* Presque opaque : du texte de réglage sur les traits du schéma se lisait mal (22 novembre 2026). */
    background: rgba(255, 255, 255, .97); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); animation: slidein .22s var(--ease); }
  @keyframes slidein { from { transform: translateX(24px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  /* Il reste en place quand le corps défile : un fond, pour rester lisible sur ce qui passe dessous. */
  .panel .close { position: absolute; z-index: 1; top: 6px; right: 6px; display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; background: var(--panel); }
  .panel .close:hover { background: var(--hover); }
  .panel .close svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .panel h2 { padding-right: 36px; }
  /* Le corps de la fiche défile ; son pied (« Supprimer ») reste toujours visible. */
  .pbody { flex: 1; min-height: 0; overflow: auto; padding: 16px 16px 20px; }
  .pfoot { flex: none; padding: 8px 16px; border-top: 1px solid var(--line); }
  .pfoot .danger { width: 100%; min-height: 40px; margin: 0; background: transparent; color: var(--err); }
  .pfoot .danger:hover { background: var(--err-bg); }
  /* Deux réglages liés sur une ligne, chacun son nom au-dessus : « C » et « 20 A », « 3 » et « 2,5 mm² ». */
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin: 4px 0 8px; }
  .pair label { display: flex; flex-direction: column; gap: 2px; min-width: 0; font-size: 13px; font-weight: 500; line-height: 1.25; color: var(--muted); }
  .pair select { width: 100%; min-width: 0; font-size: 15px; font-weight: 400; color: var(--text); text-overflow: ellipsis; }
  h2 { margin: 0 0 4px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  /* Un réglage par ligne, comme dans un tableau : le libellé à gauche, la valeur à droite, toutes alignées. */
  label.f { display: grid; grid-template-columns: 112px minmax(0, 1fr); align-items: center; column-gap: 8px; min-height: 40px; margin: 4px 0; font-size: 13px; font-weight: 500; line-height: 1.25; color: var(--muted); }
  /* Libellé au-dessus, valeur sur toute la largeur : pour un nom long (« Différentiel 2 — 30 mA, 40 A »). */
  label.f.wide { grid-template-columns: minmax(0, 1fr); row-gap: 4px; }
  label.f :global(select), label.f :global(input) { display: block; width: 100%; min-width: 0; min-height: 36px; margin: 0; font-size: 15px; font-weight: 400; color: var(--text); text-overflow: ellipsis; }
  .withicon { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .withicon svg { width: 30px; height: 30px; flex: none; color: var(--text); }
  .withicon .sy { fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .chk { display: flex; align-items: center; gap: 8px; min-height: 36px; }
  .unit { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .unit input { width: 100%; min-width: 0; text-align: right; font-variant-numeric: tabular-nums; }
  .unit input[aria-invalid="true"] { border-color: var(--err); }
  .bad { margin: 4px 0 8px; padding: 8px 10px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); font-size: 14px; }
  .opts { margin: 12px 0; padding: 0; border: 0; }
  .opts legend { padding: 0; margin-bottom: 2px; font-size: 13px; font-weight: 500; color: var(--muted); }
  .opts .chk { min-height: 32px; }
  .chk input { width: 16px; height: 16px; min-height: 0; accent-color: var(--accent); }
  .danger { min-height: 36px; margin-top: 12px; color: var(--err); }
  /* Actions de l'élément choisi, sous son titre : visibles sans faire défiler le volet. Deux par ligne. */
  /* Les gestes : une rangée fine sous le titre, des boutons à texte sans fond (40 px de haut). */
  .acts { display: flex; flex-wrap: wrap; gap: 0 2px; margin: 4px 0 8px -8px; }
  .acts button { min-height: 40px; margin: 0; padding: 0 8px; border-color: transparent; background: transparent; font-size: 15px; font-weight: 500; color: var(--text); }
  .acts button:hover:not(:disabled) { background: var(--hover); }
  /* Choix d'une commande : une liste, chaque ligne son symbole et son nom ; le choix en cours à l'encre. */
  /* Genre de commande : des tuiles icône et nom sur deux colonnes, toutes visibles (pas de liste déroulante). */
  .kinds { display: grid; grid-template-columns: 1fr 1fr; gap: 2px; }
  .kinds button { line-height: 1.2; }
  .kinds button span { min-width: 0; }
  .kinds button, .items button { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 40px; padding: 2px 8px; border-color: transparent; background: transparent; font-size: 15px; font-weight: 400; text-align: left; color: var(--text); }
  .kinds button:hover, .items button:hover { background: var(--hover); }
  .kinds button.on { background: var(--accent); border-color: var(--accent); color: #fff; }
  .kinds svg, .items svg { width: 28px; height: 28px; flex: none; }
  .kinds .sy, .items .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .kinds .sy :global(.fill), .items .sy :global(.fill) { fill: currentColor; }
  .kinds .sy :global(text), .items .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
  /* Un nombre parmi quelques-uns (intermédiaires, boutons, sortie 1) : des boutons côte à côte, pas une liste déroulante. */
  .choice { display: flex; flex-wrap: wrap; gap: 4px; margin: 4px 0; }
  .choice button { min-width: 44px; min-height: 40px; padding: 0 12px; font-size: 15px; font-variant-numeric: tabular-nums; }
  /* Dix choix sur deux rangées égales, 1 à 5 puis 6 à 10. */
  .choice.five { display: grid; grid-template-columns: repeat(5, 1fr); }
  .choice button.on { background: var(--accent); border-color: var(--accent); color: #fff; }
  .items { margin: 4px 0 8px; padding: 0; list-style: none; }
  .panel h3 { margin: 16px 0 4px; }
  /* Après une suppression, un déplacement ou une copie : une ligne et « Annuler », sans boîte de confirmation. */
  .toast { position: absolute; z-index: 6; display: flex; align-items: center; gap: 12px; max-width: min(560px, calc(100% - 32px)); padding: 6px 6px 6px 16px; transform: translateX(-50%); border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); color: var(--text); font-size: 14px; animation: appear-up .16s ease-out; }
  .toast button { flex: none; min-height: 32px; padding: 0 12px; font-weight: 600; color: var(--accent); }
  @media (prefers-reduced-motion: reduce) { .toast { animation: none; } }
  /* Menu du clic droit : une courte liste, chaque action avec son raccourci. */
  .ctx { position: fixed; z-index: 40; width: 220px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); outline: none; }
  .ctx button { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 36px; margin: 0; padding: 0 10px; border: 0; background: transparent; font-size: 14px; font-weight: 500; text-align: left; color: var(--text); }
  .ctx button:hover:not(:disabled), .ctx button:focus-visible { background: var(--hover); }
  .ctx button.danger { color: var(--err); }
  .ctx kbd { font: inherit; font-size: 12px; font-weight: 400; color: var(--muted); }
  /* Ce qu'on déplace, sous le pointeur : son repère. */
  .tag { position: fixed; z-index: 30; margin: 14px 0 0 14px; padding: 4px 10px; border: 1.5px solid var(--accent); border-radius: var(--radius); background: #fff; font-size: 13px; font-weight: 600; white-space: nowrap; pointer-events: none; }
  /* Vérification : une liste, un point de couleur par ligne, pas de bloc coloré. */
  .finding { position: relative; display: block; width: calc(100% + 40px); height: auto; margin: 0 -20px; padding: 10px 20px 10px 40px; border: 0; border-bottom: 1px solid var(--line); border-radius: 0; background: transparent; font-weight: 400; text-align: left; color: var(--text); }
  .finding::before { content: ""; position: absolute; left: 20px; top: 17px; width: 8px; height: 8px; border-radius: 50%; background: var(--err); }
  .finding.warn::before { background: #d97706; }
  .finding:hover { background: var(--hover); }
  .finding small { display: block; margin-top: 2px; font-size: 13px; color: var(--muted); }
  .ok { position: relative; margin: 0; padding: 8px 0 8px 20px; color: var(--text-2); }
  .ok::before { content: ""; position: absolute; left: 0; top: 15px; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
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
  .pop { position: fixed; z-index: 20; width: 360px; max-height: 460px; padding: 8px 12px 8px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); overflow: auto; }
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
