<script lang="ts" module>
  import type { Recent } from './bridge';

  /** Ce que l'accueil demande à l'application : tout ce qui ouvre ou crée un projet passe par elle. */
  export interface HomeActions {
    create(template: string | null): void;
    /** Un projet à partir d'un modèle personnel (son identifiant dans l'enveloppe, son nom). */
    createPersonal(id: string, name: string): void;
    open(): void;
    /** Un nouveau projet à partir du fichier d'un autre logiciel : Trikker seulement pour l'instant
     * (docs/adr/0030-import-trikker.md). D'autres formats s'ajouteront derrière ce même bouton « Importer… ». */
    importFile(): void;
    openRecent(path: string): void;
    duplicate(r: Recent, mode: 'version' | 'client'): void;
    pdf(r: Recent): void;
    tour(): void;
    refresh(): Promise<void>;
    /** Web : ouvre le projet de démonstration, sans toucher au projet du navigateur. */
    openDemo(): void;
    dismissUnclean(): void;
    /** Desktop : reprendre, ou non, le travail de la copie de secours (docs/adr/0021-copie-de-secours.md). */
    resumeRecovery(): Promise<void>;
    discardRecovery(): Promise<void>;
  }
</script>

<script lang="ts">
  // Écran d'accueil, au lancement et par « Mes projets ». Une colonne de verre à gauche : le travail (Projets,
  // Modèles), puis la connaissance (Apprendre, RGIE), Réglages tout en bas ; et la page de la section choisie
  // (docs/adr/0005-accueil.md, docs/adr/0023-le-fil.md).
  import { reference, t } from './i18n';
  import type { CoreBridge } from './bridge';
  import type { View } from './types';
  import Projects from './home/Projects.svelte';
  import Templates from './home/Templates.svelte';
  import Learn from './home/Learn.svelte';
  import Rgie from './home/Rgie.svelte';
  import Settings from './home/Settings.svelte';
  import Trash from './home/Trash.svelte';
  import { seenNews, setSeenNews } from './prefs';
  import type { HomeSection } from './route';
  import { AUTHOR, BETA } from './about';

  let { bridge, view, recents, message, unclean, recovery = null, section = $bindable<HomeSection>('projects'), actions }: {
    bridge: CoreBridge;
    view: View;
    recents: Recent[];
    message: string;
    /** Projet ouvert quand Unifil s'est arrêté sans se fermer normalement. */
    unclean: { path: string; name: string } | null;
    /** Projet dont les dernières modifications n'ont pas pu être écrites et attendent dans la copie de secours. */
    recovery?: string | null;
    /** Section ouverte de l'accueil, synchronisée avec la route `/accueil/...`. */
    section?: HomeSection;
    actions: HomeActions;
  } = $props();

  type Section = HomeSection;
  // N'anime pas le premier affichage (docs/04-ux.md : aucune animation à l'ouverture d'un écran),
  // uniquement les changements de section déclenchés ensuite.
  let switched = $state(false);
  let settingsTab = $state<'profile' | 'display' | 'about'>('profile');
  let learnTab = $state<'prepare' | 'symbols' | 'glossary'>('prepare');
  let rgieTab = $state<'news' | 'rules'>('news');

  // Une pastille discrète sur « RGIE » tant que la dernière nouveauté n'a pas été lue.
  const newest = $derived(view.reference.changes[0] ?? null);
  let seen = $state(seenNews());
  const unseen = $derived(!!newest && newest.date > seen);
  $effect(() => {
    if (section === 'rgie' && rgieTab === 'news' && newest && newest.date > seen) {
      seen = newest.date;
      setSeenNews(newest.date);
    }
  });

  const ICON: Record<Section, string> = {
    projects: 'M4 6.5h6l1.5 2H20v9.75H4z',
    templates: 'M4.5 4.5h6.5v6.5H4.5zM13 4.5h6.5v6.5H13zM4.5 13h6.5v6.5H4.5zM13 13h6.5v6.5H13z',
    trash: 'M4.5 6.5h15M9.5 6.5V4h5v2.5M6.5 6.5l1 13.5h9l1-13.5M10.25 10v6.5M13.75 10v6.5',
    learn: 'M3.5 6.5 12 3l8.5 3.5L12 10zM6.5 8v5c0 1.6 2.5 3 5.5 3s5.5-1.4 5.5-3V8M20.5 6.5V12',
    rgie: 'M6 3.5h9l3 3v14H6zM9 9h6M9 12.5h6M9 16h4',
    // Une roue dentée à huit dents et son moyeu (13 novembre 2026) : l'ancien soleil se lisait comme de l'éclairage.
    settings: 'M10.56 5.76L10.69 3.7L13.31 3.7L13.44 5.76A6.4 6.4 0 0 1 15.39 6.57L16.94 5.2L18.8 7.06L17.43 8.61A6.4 6.4 0 0 1 18.24 10.56L20.3 10.69L20.3 13.31L18.24 13.44A6.4 6.4 0 0 1 17.43 15.39L18.8 16.94L16.94 18.8L15.39 17.43A6.4 6.4 0 0 1 13.44 18.24L13.31 20.3L10.69 20.3L10.56 18.24A6.4 6.4 0 0 1 8.61 17.43L7.06 18.8L5.2 16.94L6.57 15.39A6.4 6.4 0 0 1 5.76 13.44L3.7 13.31L3.7 10.69L5.76 10.56A6.4 6.4 0 0 1 6.57 8.61L5.2 7.06L7.06 5.2L8.61 6.57A6.4 6.4 0 0 1 10.56 5.76ZM9.4 12a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0 -5.2 0',
  };
  const TITLE: Record<Section, string> = { projects: 'home.projects', templates: 'templates.title', trash: 'trash.title', learn: 'learn.title', rgie: 'home.nav.rgie', settings: 'settings.title' };
  // Deux groupes séparés par un filet : le travail, puis la connaissance. Réglages tout en bas.
  const GROUPS: Section[][] = [['projects', 'templates', 'trash'], ['learn', 'rgie']];

  function go(s: Section, tab?: 'news' | 'rules') {
    if (tab) rgieTab = tab;
    if (s !== section) switched = true;
    section = s;
  }
</script>

<div class="home">
  <!-- Une colonne de verre à gauche, comme un outil de bureau (demande de l'utilisateur, 17 novembre 2026) :
       chaque section avec son icône et son nom, jamais l'icône seule (docs/04-ux.md). -->
  <aside class="rail glass">
    <div class="brand">
      <svg class="logo" viewBox="0 0 32 32" aria-hidden="true">
        <!-- Même dessin que l'icône de l'application (src-tauri/icons/source/icon.svg), à l'encre ; le contact est « sous tension ». -->
        <rect width="32" height="32" rx="7" />
        <path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" />
        <circle cx="9.4" cy="10.3" r="2.6" />
      </svg>
      <span class="name">Unifil</span>
    </div>

    {#snippet item(key: Section)}
      <button class="nav" class:on={section === key} aria-current={section === key ? 'page' : undefined}
        onclick={() => go(key, key === 'rgie' && unseen ? 'news' : undefined)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICON[key]} /></svg>
        <span class="label">{t('home.nav.' + key)}</span>
        {#if key === 'projects' && recents.length}<span class="n" aria-hidden="true">{recents.length}</span>{/if}
        {#if key === 'rgie' && unseen}<span class="dot" title={t('news.unseen')} aria-label={t('news.unseen')}></span>{/if}
      </button>
    {/snippet}

    <nav>
      {#each GROUPS as group, i}
        {#if i > 0}<hr />{/if}
        {#each group as key}{@render item(key)}{/each}
      {/each}
      <span class="grow"></span>
      {@render item('settings')}
    </nav>
    <!-- Version, phase et auteur, en petit (17 novembre 2026). -->
    <p class="ver"><span class="mono">{__APP_VERSION__}</span>{#if BETA}{' · '}{t('home.beta')}{/if}{' · '}{t('home.free')}<br />{t('home.author', { name: AUTHOR })}</p>
  </aside>

  <main class="body">
    {#key section}
      <div class="section-view" class:enter={switched}>
        {#if section === 'projects'}
          <Projects {bridge} {recents} {message} {unclean} {recovery} {actions} ontemplates={() => go('templates')} onprofile={() => { settingsTab = 'profile'; go('settings'); }} />
        {:else}
          <header class="topbar">
            <h1>{t(TITLE[section])}</h1>
            {#if section === 'learn'}<button class="quiet" onclick={actions.tour}>{t('home.tour')}</button>{/if}
            {#if section === 'rgie'}<span class="aside">{t('rgie.book', { book: reference(view.reference.book), version: view.reference.version, date: view.reference.date.split('-').reverse().join('/') })}</span>{/if}
          </header>
          <div class="scroll">
            {#if section === 'templates'}
              <Templates {bridge} {message} {actions} />
            {:else if section === 'trash'}
              <Trash {bridge} {actions} onprojects={() => go('projects')} />
            {:else if section === 'learn'}
              <Learn {view} bind:tab={learnTab} />
            {:else if section === 'rgie'}
              <Rgie {view} bind:tab={rgieTab} openSource={(url) => bridge.openSource(url)} />
            {:else}
              <Settings {bridge} {view} bind:tab={settingsTab} />
            {/if}
          </div>
        {/if}
      </div>
    {/key}
  </main>
</div>

<style>
  /* Une colonne de verre à gauche (logo, sections, réglages), détachée du bord comme la bibliothèque, puis la page. */
  .home { flex: 1; display: flex; min-height: 0; }
  /* Texte agrandi : la colonne défile plutôt que de faire chevaucher ses lignes. */
  .rail { flex: none; display: flex; flex-direction: column; width: 208px; margin: var(--gap) 0 var(--gap) var(--gap); padding: 12px 8px 8px; overflow-y: auto; }
  .brand { flex: none; display: flex; align-items: center; gap: 9px; height: 32px; margin: 0 0 16px; padding: 0 8px; }
  .logo { width: 26px; height: 26px; flex: none; }
  .logo rect { fill: var(--accent); }
  .logo path { fill: none; stroke: #fff; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .logo circle { fill: var(--volt); }
  .name { font-size: 15px; font-weight: 660; letter-spacing: -0.03em; }
  nav { flex: 1 0 auto; display: flex; flex-direction: column; gap: 2px; }
  nav hr { width: calc(100% - 16px); margin: 8px auto; border: 0; border-top: 1px solid var(--line); }
  .grow { flex: 1; }
  .nav { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 40px; padding: 0 10px; border: 0; border-radius: var(--radius); background: transparent; color: var(--muted); font-weight: 540; text-align: left; transition: background-color .14s var(--ease), color .14s var(--ease); }
  .nav .label { min-width: 0; overflow-wrap: anywhere; }
  .nav .n { margin-left: auto; color: var(--muted); font-size: 14px; font-weight: 500; font-variant-numeric: tabular-nums; }
  .nav svg { width: 18px; height: 18px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .nav:hover { background: rgba(12, 13, 16, .03); color: var(--text); }
  .nav.on { background: rgba(12, 13, 16, .06); color: var(--text); font-weight: 600; }
  :global([data-contrast="more"]) .nav.on { box-shadow: inset 0 0 0 2px var(--text); }
  .dot { flex: none; width: 7px; height: 7px; border-radius: 50%; background: var(--volt); box-shadow: 0 0 0 1.5px var(--accent); }
  .ver { margin: 0; padding: 6px 10px 2px; color: var(--muted); font-size: var(--label); line-height: 1.5; }
  .body { flex: 1; display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .section-view { flex: 1; display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .section-view.enter { animation: section-in .15s var(--ease); }
  @keyframes section-in { from { opacity: 0; transform: translateY(4px); } }
  @media (prefers-reduced-motion: reduce) { .section-view.enter { animation: none; } }
  .scroll { flex: 1; min-height: 0; overflow: auto; }
</style>
