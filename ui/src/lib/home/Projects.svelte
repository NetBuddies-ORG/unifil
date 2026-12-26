<script lang="ts">
  // Section « Projets » de l'accueil : les projets en cartes ou en liste, au choix (docs/adr/0046-plusieurs-projets-sur-le-web.md).
  // Desktop : les projets récents ; web : les projets gardés par le navigateur. Regroupés par période, menu par
  // projet, clavier. Sans aucun projet : un salut et les façons de commencer. Mise en page : docs/adr/0005-accueil.md.
  import { onMount, tick } from 'svelte';
  import { uiZoom } from '../camera';
  import { t } from '../i18n';
  import { pop } from '../motion';
  import { menuKeys } from '../menu';
  import { FileError, type CoreBridge, type Recent } from '../bridge';
  import type { Preview } from '../types';
  import { listView, setListView, type ListView } from '../prefs';
  import type { HomeActions } from '../Home.svelte';
  import Board from './Board.svelte';

  let { bridge, recents, message, unclean, recovery, actions, ontemplates, onprofile }: {
    bridge: CoreBridge;
    recents: Recent[];
    message: string;
    unclean: { path: string; name: string } | null;
    recovery: string | null;
    actions: HomeActions;
    /** Ouvre la section « Modèles » de l'accueil. */
    ontemplates: () => void;
    /** Ouvre « Mes informations », dans les réglages. */
    onprofile: () => void;
  } = $props();

  /** Dès le premier projet, un champ de recherche : adresse (donc la ville), client, nom du fichier, dossier, numéro.
   * Il n'apparaissait qu'à partir de six projets ; l'utilisateur l'a demandé visible (13 novembre 2026). */
  const SEARCH_FROM = 1;
  let query = $state('');
  let search = $state<HTMLInputElement | null>(null);
  let list = $state<HTMLElement | null>(null);
  // `up` : le menu s'ouvre au-dessus du bouton quand la place manque en dessous. `opener` et `keyboard` : le bouton
  // qui l'a ouvert, et s'il l'a été au clavier, pour lui rendre le focus (`menuKeys`).
  type MenuAt = { x: number; y: number; up: boolean; room: number; opener: HTMLElement; keyboard: boolean };
  let menu = $state<({ r: Recent } & MenuAt) | null>(null);
  let renaming = $state<{ path: string; value: string } | null>(null);
  let localError = $state('');
  /** Le dernier projet mis à la corbeille, pour « Annuler » (docs/adr/0034-corbeille-des-projets.md). */
  let undo = $state<{ id: string; name: string } | null>(null);

  const locale = $derived(t('app.locale'));
  const web = $derived(bridge.target === 'web');
  /** Aucun projet encore : l'accueil offre de commencer, avec un salut et la planche de l'exemple. Dès le premier
   * projet, la liste des projets prend sa place, sur le web comme sur desktop (15 décembre 2026). */
  const start = $derived(recents.length === 0);
  /** Des cartes ou une liste : le choix est retenu par l'appareil (`prefs.ts`). */
  let layout = $state<ListView>(listView());
  const setLayout = (v: ListView) => { layout = v; setListView(v); };
  const fileError = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);

  /** Les dessins de l'exemple et les arrêts de sa visite, pour la planche : la démonstration sur le web, le modèle
   * `example` sur desktop (c'est ce que « Ouvrir l'exemple » ouvre). Demandés seulement quand la planche les montre. */
  let example = $state.raw<Preview | null>(null);
  /** « Ouvrir l'exemple » : la démonstration sur le web, un projet depuis le modèle `example` sur desktop. */
  const openExample = () => {
    if (web) actions.openDemo(); else actions.create('example');
  };
  $effect(() => {
    if (!start || example) return;
    bridge.examplePreview().then((p) => (example = p)).catch(() => {});
  });
  /** La ligne de la liste et la planche qui ouvrent la même chose se répondent : survoler l'une encadre l'autre. */
  let rowHover = $state(false);
  let boardHover = $state(false);
  const overRow = (on: boolean) => (e: PointerEvent) => {
    if (e.pointerType === 'mouse') rowHover = on;
  };

  /** « Mes informations » sont vides : l'accueil dit à quoi elles servent, tant qu'elles le restent. */
  let profileEmpty = $state(false);
  onMount(async () => {
    try {
      profileEmpty = Object.values(await bridge.getProfile()).every((v) => !String(v ?? '').trim());
    } catch {
      // Profil illisible : pas d'invitation.
    }
  });

  const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const daysAgo = (seconds: number) => Math.round((day(new Date()) - day(new Date(seconds * 1000))) / 86_400_000);
  function when(seconds: number | null): string {
    if (seconds === null) return '';
    const d = new Date(seconds * 1000);
    const time = d.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });
    const n = daysAgo(seconds);
    if (n === 0) return t('home.today', { time });
    if (n === 1) return t('home.yesterday', { time });
    return d.toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric' });
  }
  const title = (r: Recent) => r.address || r.name || t('home.untitled');
  /** Sous le titre : le n° de dossier et la version, sinon le nom du fichier (desktop). Web : pas de fichier, mais
   * « Pas encore téléchargé » tant que le projet n'a pas été téléchargé depuis sa dernière modification. */
  const sub = (r: Recent) => [
    r.number && t('home.numberShort', { n: r.number }),
    r.number && r.version && t('home.versionShort', { v: r.version }),
    web && !r.downloaded && t('home.notDownloaded'),
  ].filter(Boolean).join(' · ') || (web ? '' : r.name + '.unifil');

  const shown = $derived.by(() => {
    const q = query.trim().toLocaleLowerCase(locale);
    return q ? recents.filter((r) => [r.address, r.client, r.name, r.folder, r.number].some((x) => x.toLocaleLowerCase(locale).includes(q))) : recents;
  });
  /** Minuit du lundi de la semaine en cours : en Belgique, la semaine commence le lundi. */
  function weekStart(): number {
    const now = new Date();
    return new Date(now.getFullYear(), now.getMonth(), now.getDate() - ((now.getDay() + 6) % 7)).getTime();
  }
  // Épinglés, aujourd'hui, cette semaine, plus anciens (la liste arrive déjà dans cet ordre). « Cette semaine » est la
  // semaine du calendrier, depuis lundi, pas les sept derniers jours : un jeudi de la semaine passée n'y est pas
  // (signalé par l'utilisateur le 17 novembre 2026).
  const groups = $derived.by(() => {
    const monday = weekStart();
    const of = (r: Recent) => (r.pinned ? 'pinned' : r.modified === null || !r.exists ? 'older' : daysAgo(r.modified) === 0 ? 'today' : day(new Date(r.modified * 1000)) >= monday ? 'week' : 'older');
    return ['pinned', 'today', 'week', 'older'].map((key) => ({ key, items: shown.filter((r) => of(r) === key) })).filter((g) => g.items.length);
  });

  function placeMenu(e: MouseEvent, height = 360): MenuAt {
    const opener = e.currentTarget as HTMLElement;
    // Pixels de mise en page : le texte agrandi du web est un zoom (`uiZoom`).
    const z = uiZoom(), b = opener.getBoundingClientRect(), top = b.top / z, bottom = b.bottom / z, h = window.innerHeight / z;
    // Vers le haut quand il ne tient pas dessous et qu'il y a plus de place au-dessus ; il défile s'il manque encore.
    const up = bottom + height > h && top > h - bottom;
    return { x: Math.min(b.right, window.innerWidth - 8 * z) / z, y: up ? top - 4 : bottom + 4, up, room: (up ? top : h - bottom) - 12, opener, keyboard: e.detail === 0 };
  }
  function openMenu(r: Recent, e: MouseEvent) {
    menu = { r, ...placeMenu(e) };
  }
  async function act(run: () => Promise<unknown> | void) {
    localError = '';
    try {
      // Lancer l'action avant de fermer le menu : elle lit le projet visé (`{@const r = menu.r}`) au clic. Fermé
      // d'abord, le menu valait `null` à cette lecture, et chaque action finissait en « Cette action n'a pas pu être
      // faite » (signalé sur « Retirer de la liste », 17 novembre 2026).
      const running = run();
      menu = null;
      await running;
    } catch (e) {
      menu = null;
      localError = fileError(e);
    }
  }
  // Mettre à la corbeille, sans question : le message qui suit offre « Annuler » (docs/04-ux.md, principe 4).
  const toTrash = (r: Recent) => act(async () => {
    const id = await bridge.trashRecent!(r.path);
    undo = { id, name: title(r) };
    await actions.refresh();
  });
  const undoTrash = () => act(async () => {
    if (!undo) return;
    await bridge.restoreTrash(undo.id);
    undo = null;
    await actions.refresh();
  });
  /** Web : le fichier d'un projet, sans l'ouvrir ; sa carte ne dit plus « Pas encore téléchargé ». */
  const downloadRecent = (r: Recent) => act(async () => {
    await bridge.downloadRecent!(r.path, title(r));
    await actions.refresh();
  });
  const locate = (r: Recent) => act(async () => { if (await bridge.locateRecent?.(r.path)) await actions.refresh(); });
  async function startRename(r: Recent) {
    renaming = { path: r.path, value: r.name };
    await tick();
    const input = document.querySelector<HTMLInputElement>('.rename input');
    input?.focus();
    input?.select();
  }
  async function submitRename() {
    if (!renaming) return;
    const { path, value } = renaming;
    await act(async () => {
      if (value.trim()) await bridge.renameRecent?.(path, value);
      renaming = null;
      await actions.refresh();
    });
  }

  // Clavier : taper cherche, ↑ ↓ passent d'un projet à l'autre, Entrée ouvre (le bouton a le focus). Seulement quand
  // le focus est dans la liste ou dans son champ de recherche : ailleurs, les flèches et les lettres gardent leur
  // usage (défiler la page, une liste déroulante), et Espace ne fait plus partir le focus vers la recherche
  // (WCAG 2.1.1 et 2.1.4, docs/accessibilite/audit-2026-12-15.md, 4.1). Espace sur un bouton reste arrêté plus haut,
  // par le raccourci « main » d'`App.svelte` (`e.code === 'Space'`), même constat de l'audit : pas encore corrigé.
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape' && menu) { menu = null; return; }
    if (renaming || menu || e.ctrlKey || e.metaKey || e.altKey) return;
    const target = e.target as HTMLElement;
    const inList = !!list?.contains(target);
    if (!inList && target !== search) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || (layout === 'grid' && inList && (e.key === 'ArrowRight' || e.key === 'ArrowLeft'))) {
      const items = [...(list?.querySelectorAll<HTMLElement>('[data-open]') ?? [])];
      if (!items.length) return;
      const i = items.indexOf(target);
      const next = e.key === 'ArrowDown' || e.key === 'ArrowRight' ? (i < 0 ? 0 : Math.min(items.length - 1, i + 1)) : i <= 0 ? -1 : i - 1;
      e.preventDefault();
      if (next < 0) search?.focus(); else items[next].focus();
      return;
    }
    if (inList && e.key.length === 1 && e.key !== ' ' && search) search.focus();
  }
</script>

<svelte:window onkeydown={onkey} />

{#snippet fileIcon(missing = false)}
  <svg class="ficon" class:missing viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 2.75h8.5L19.25 7.5v13.75H6z" /><path d="M14.25 2.75V7.75h5" />
    {#if !missing}<path class="mark" d="M9.5 12.5h6M9.5 15.5h6M9.5 18.5h3.5" />{/if}
  </svg>
{/snippet}

{#snippet thumb(svg: string | null, missing = false)}
  <span class="thumb" class:missing>
    {#if svg && !missing}<img src={picture(svg)} alt="" />{:else}{@render fileIcon(missing)}{/if}
  </span>
{/snippet}

<!-- L'état du contrôle : un point de couleur et un texte, jamais la couleur seule (docs/04-ux.md). -->
{#snippet status(r: Recent)}
  {#if !r.exists}<span class="state"><i></i>{t('home.missingShort')}</span>
  {:else if r.errors === 0}<span class="state ok"><i></i>{t('home.ready')}</span>
  {:else}<span class="state warn"><i></i>{t(r.errors > 1 ? 'home.toFixN' : 'home.toFix', { n: r.errors })}</span>{/if}
{/snippet}

{#snippet menuButton(r: Recent)}
  <button class="more" aria-label={t('menu.label')} aria-haspopup="menu" aria-expanded={menu?.r.path === r.path} onclick={(e) => { e.stopPropagation(); openMenu(r, e); }}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="6" cy="12" r="1.5" /><circle cx="12" cy="12" r="1.5" /><circle cx="18" cy="12" r="1.5" /></svg>
  </button>
{/snippet}

<div class="projects">
  <section class="main">
    <header class="topbar">
      <h1>{t('home.projects')}</h1>
      <button class="quiet" onclick={actions.open}>{t('file.open')}</button>
      <!-- Un fichier d'un autre logiciel devient un nouveau projet. Trikker seulement pour l'instant
           (docs/adr/0030-import-trikker.md). -->
      <button class="quiet" title={t('home.importDesc')} onclick={actions.importFile}>{t('file.import')}</button>
      <!-- Une seule action pleine par écran : sans projet, c'est la première ligne de « Que voulez-vous faire ? ». -->
      {#if !start}<button class="primary" onclick={() => actions.create(null)}>{t('file.new')}</button>{/if}
    </header>

    {#if recents.length >= SEARCH_FROM}
      <div class="tools">
        <label class="filter">
          <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6" /><path d="M15 15l5 5" /></svg>
          <input type="search" bind:this={search} bind:value={query} placeholder={t('home.search')} aria-label={t('home.search')} />
        </label>
        <!-- Cartes ou liste : deux boutons à bascule, le choix est retenu par l'appareil. -->
        <div class="layout" role="group" aria-label={t('home.layout')}>
          <button class:on={layout === 'grid'} aria-pressed={layout === 'grid'} title={t('home.layoutCards')} onclick={() => setLayout('grid')}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="4" width="7" height="7" rx="1.5" /><rect x="13" y="4" width="7" height="7" rx="1.5" /><rect x="4" y="13" width="7" height="7" rx="1.5" /><rect x="13" y="13" width="7" height="7" rx="1.5" /></svg>
            <span>{t('home.layoutCards')}</span>
          </button>
          <button class:on={layout === 'list'} aria-pressed={layout === 'list'} title={t('home.layoutList')} onclick={() => setLayout('list')}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.5h11M9 12h11M9 17.5h11" /><circle cx="5" cy="6.5" r="1" /><circle cx="5" cy="12" r="1" /><circle cx="5" cy="17.5" r="1" /></svg>
            <span>{t('home.layoutList')}</span>
          </button>
        </div>
      </div>
    {/if}

    <div class="scroll">
      {#if message || localError}<p class="msg" role="alert">{localError || message}</p>{/if}
      {#if undo}
        <div class="banner" role="status">
          <span>{t('trash.done', { name: undo.name })}</span>
          <button onclick={undoTrash}>{t('action.undo')}</button>
          <button class="quiet" aria-label={t('action.dismiss')} onclick={() => (undo = null)}>✕</button>
        </div>
      {/if}

      {#if recovery}
        <div class="banner" role="status">
          <span>{t('home.recovery', { name: recovery })}</span>
          <button onclick={actions.resumeRecovery}>{t('home.resumeRecovery')}</button>
          <button class="quiet" onclick={actions.discardRecovery}>{t('home.discardRecovery')}</button>
        </div>
      {/if}

      {#if unclean}
        <div class="banner" role="status">
          <span>{t('home.unclean', { name: unclean.name })}</span>
          <button onclick={() => actions.openRecent(unclean.path)}>{t('home.reopen')}</button>
          <button class="quiet" aria-label={t('action.dismiss')} onclick={actions.dismissUnclean}>✕</button>
        </div>
      {/if}

      {#if start}
        <!-- Aucun projet encore : un salut, les façons de commencer en liste et, à côté, une planche avec le dessin de
             l'exemple (docs/04-ux.md, « Vide » ; maquette A, docs/propositions/2026-12-15-accueil.html). -->
        <div class="start">
          <div class="hello">
            <h2>{t('home.hello')}</h2>
            <p>{t('home.helloSub')}</p>
          </div>
          <div class="startcols">
            <ul class="choices">
              <li>
                <button class="choice lead" onclick={() => actions.create(null)}>
                  <span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg></span>
                  <span class="who"><span class="title">{t('file.new')}</span><span class="sub">{t('home.firstBlankDesc')}</span></span>
                  <span class="chev" aria-hidden="true">›</span>
                </button>
              </li>
              <li>
                <button class="choice" class:linked={boardHover} onpointerenter={overRow(true)} onpointerleave={overRow(false)} onclick={openExample}>
                  <span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3.5h8L18 8v12.5H6z" /><path d="M9.5 13h5M9.5 16h5" /></svg></span>
                  <span class="who"><span class="title">{t('home.openExample')}</span><span class="sub">{t('home.exampleDesc')}</span></span>
                  <span class="chev" aria-hidden="true">›</span>
                </button>
              </li>
              <li>
                <button class="choice" onclick={actions.tour}>
                  <span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8" /><path d="M10.5 9.2 15 12l-4.5 2.8z" /></svg></span>
                  <span class="who"><span class="title">{t('home.tour')}</span><span class="sub">{t('home.tourDesc')}</span></span>
                  <span class="chev" aria-hidden="true">›</span>
                </button>
              </li>
              <!-- Le secondaire, après un filet épais : plus petit, sans sous-titre. -->
              <li class="split">
                <button class="choice soft" onclick={ontemplates}>
                  <span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="4" width="7" height="7" rx="1.5" /><rect x="13" y="4" width="7" height="7" rx="1.5" /><rect x="4" y="13" width="7" height="7" rx="1.5" /><rect x="13" y="13" width="7" height="7" rx="1.5" /></svg></span>
                  <span class="who"><span class="title">{t('home.firstTemplate')}</span></span>
                  <span class="chev" aria-hidden="true">›</span>
                </button>
              </li>
              <li>
                <button class="choice soft" title={t('home.importDesc')} onclick={actions.importFile}>
                  <span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19h14" /></svg></span>
                  <span class="who"><span class="title">{t('home.import')}</span></span>
                  <span class="chev" aria-hidden="true">›</span>
                </button>
              </li>
            </ul>
            <!-- Le vrai schéma de l'exemple, posé sur une planche à points comme à l'étape Installation (variante 2 de
                 docs/propositions/2026-12-15-accueil-v3.html). Toute la planche l'ouvre, et elle joue sa visite
                 (docs/adr/0047-visite-de-l-exemple.md). -->
            <Board preview={example} title={t('demo.title')} sub={t('demo.short')} action={t('home.openExample')} onopen={openExample} visit lit={rowHover} bind:hovered={boardHover} />
          </div>
          <!-- Un lien de texte, pas un bouton : l'écran garde une seule action pleine. -->
          {#if profileEmpty}<p class="note">{t('home.profileHint')} <button class="link" onclick={onprofile}>{t('home.profileFill')}</button></p>{/if}
        </div>
      {:else}
        <div class="collection" class:cards={layout === 'grid'} bind:this={list}>
          {#if layout === 'list'}
            <div class="thead">
              <span class="c-project">{t('col.project')}</span>
              <span class="c-client">{t('meta.client')}</span>
              <span class="c-status">{t('col.status')}</span>
              <span class="c-date">{t('col.modified')}</span>
            </div>
          {/if}
          {#each groups as g (g.key)}
            <h2 class="group">{t('home.group.' + g.key)}<span class="count">{g.items.length}</span></h2>
            {#if layout === 'grid'}
              <!-- Cartes : la miniature en grand, le titre, le client, l'état et la date. Toute la carte ouvre le projet ;
                   le menu « ⋯ » est dans son coin. -->
              <ul class="grid">
                {#each g.items as r (r.path)}
                  <li class="card" class:missing={!r.exists}>
                    {#if renaming?.path === r.path}
                      <form class="rename card-rename" onsubmit={(e) => { e.preventDefault(); submitRename(); }}>
                        <input aria-label={t('home.renameLabel')} bind:value={renaming.value} onkeydown={(e) => { if (e.key === 'Escape') renaming = null; }} />
                        <span class="ext">.unifil</span>
                        <span class="rename-actions">
                          <button type="submit" class="primary">{t('action.save')}</button>
                          <button type="button" onclick={() => (renaming = null)}>{t('action.cancel')}</button>
                        </span>
                      </form>
                    {:else}
                      {#snippet face(missing: boolean)}
                        <span class="shot">
                          {#if r.thumbnail && !missing}<img src={picture(r.thumbnail)} alt="" />{:else}{@render fileIcon(missing)}{/if}
                        </span>
                        <span class="body">
                          <span class="title">{title(r)}</span>
                          <span class="sub">{missing ? `${r.name}.unifil · ${r.folder}` : [r.client, sub(r)].filter(Boolean).join(' · ') || ' '}</span>
                          <span class="foot">{@render status(r)}<span class="c-date">{when(r.modified)}</span></span>
                        </span>
                      {/snippet}
                      {#if r.exists}
                        <button class="open" data-open title={web ? undefined : r.path} onclick={() => actions.openRecent(r.path)}>{@render face(false)}</button>
                      {:else}
                        <div class="open">{@render face(true)}</div>
                        <button class="textbtn locate" onclick={() => locate(r)}>{t('menu.locate')}</button>
                      {/if}
                      {@render menuButton(r)}
                    {/if}
                  </li>
                {/each}
              </ul>
            {:else}
              <ul class="rows">
                {#each g.items as r (r.path)}
                  <li class="row" class:missing={!r.exists}>
                    {#if renaming?.path === r.path}
                      <form class="rename" onsubmit={(e) => { e.preventDefault(); submitRename(); }}>
                        {@render thumb(r.thumbnail)}
                        <input aria-label={t('home.renameLabel')} bind:value={renaming.value} onkeydown={(e) => { if (e.key === 'Escape') renaming = null; }} />
                        <span class="ext">.unifil</span>
                        <button type="submit" class="primary">{t('action.save')}</button>
                        <button type="button" onclick={() => (renaming = null)}>{t('action.cancel')}</button>
                      </form>
                    {:else if r.exists}
                      <button class="open" data-open title={web ? undefined : r.path} onclick={() => actions.openRecent(r.path)}>
                        <span class="c-project">
                          {@render thumb(r.thumbnail)}
                          <span class="who">
                            <span class="title">{title(r)}</span>
                            <span class="sub">{#if r.client}<span class="inline-client">{r.client}{#if sub(r)}&nbsp;·&nbsp;{/if}</span>{/if}{sub(r)}</span>
                          </span>
                        </span>
                        <span class="c-client">{r.client}</span>
                        <span class="c-status">{@render status(r)}</span>
                        <span class="c-date">{when(r.modified)}</span>
                      </button>
                      {@render menuButton(r)}
                    {:else}
                      <div class="open">
                        <span class="c-project">
                          {@render thumb(null, true)}
                          <span class="who">
                            <span class="title">{title(r)}</span>
                            <span class="sub">{r.name}.unifil · {r.folder}</span>
                          </span>
                        </span>
                        <span class="c-client">{r.client}</span>
                        <span class="c-status">{@render status(r)}</span>
                        <span class="c-date"><button class="textbtn" onclick={() => locate(r)}>{t('menu.locate')}</button></span>
                      </div>
                      {@render menuButton(r)}
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}
          {:else}
            <p class="nomatch">{t('home.noMatch')}</p>
          {/each}
        </div>
        <!-- Web : les projets ne vivent que dans ce navigateur ; dit une fois, sous la liste (docs/04-ux.md). -->
        {#if web}<p class="note">{t('home.webKept')}</p>{/if}
        {#if profileEmpty}<p class="note">{t('home.profileHint')} <button class="link" onclick={onprofile}>{t('home.profileFill')}</button></p>{/if}
      {/if}
    </div>
  </section>

</div>

{#if menu}
  {@const r = menu.r}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" onclick={() => (menu = null)}></div>
  <div class="menu" class:up={menu.up} role="menu" aria-label={t('menu.label')} use:menuKeys={{ close: () => (menu = null), opener: menu.opener, keyboard: menu.keyboard }} style="left: {menu.x}px; top: {menu.y}px; max-height: {menu.room}px" in:pop={{ y: menu.up ? 4 : -4, duration: 140 }} out:pop={{ y: menu?.up ? 2 : -2, scale: 0.98, duration: 90, exit: true }}>
    {#if web}
      <!-- Web : pas de nom de fichier (le titre est l'adresse) ni de dossier ; retirer de la liste serait la corbeille. -->
      <button role="menuitem" onclick={() => act(() => actions.openRecent(r.path))}>{t('menu.open')}</button>
      <button role="menuitem" onclick={() => downloadRecent(r)}>{t('file.download')}</button>
      <hr />
      <button role="menuitem" onclick={() => act(() => actions.duplicate(r, 'version'))}>{t('menu.newVersion')}</button>
      <button role="menuitem" onclick={() => act(() => actions.duplicate(r, 'client'))}>{t('menu.newClient')}</button>
      <button role="menuitem" onclick={() => act(async () => { await bridge.pinRecent?.(r.path, !r.pinned); await actions.refresh(); })}>{t(r.pinned ? 'menu.unpin' : 'menu.pin')}</button>
      <hr />
      <button role="menuitem" class="danger" onclick={() => toTrash(r)}>{t('trash.put')}</button>
    {:else}
      {#if r.exists}
        <button role="menuitem" onclick={() => act(() => actions.openRecent(r.path))}>{t('menu.open')}</button>
        <button role="menuitem" onclick={() => act(() => actions.pdf(r))}>{t('menu.pdf')}</button>
        <hr />
        <button role="menuitem" onclick={() => act(() => actions.duplicate(r, 'version'))}>{t('menu.newVersion')}</button>
        <button role="menuitem" onclick={() => act(() => actions.duplicate(r, 'client'))}>{t('menu.newClient')}</button>
        <button role="menuitem" onclick={() => act(() => startRename(r))}>{t('menu.rename')}</button>
        <button role="menuitem" onclick={() => act(() => bridge.revealRecent?.(r.path))}>{t('menu.reveal')}</button>
        <hr />
        <button role="menuitem" class="danger" onclick={() => toTrash(r)}>{t('trash.put')}</button>
      {:else}
        <button role="menuitem" onclick={() => locate(r)}>{t('menu.locate')}</button>
      {/if}
      <button role="menuitem" onclick={() => act(async () => { await bridge.pinRecent?.(r.path, !r.pinned); await actions.refresh(); })}>{t(r.pinned ? 'menu.unpin' : 'menu.pin')}</button>
      <button role="menuitem" class="danger" onclick={() => act(async () => { await bridge.forgetRecent?.(r.path); await actions.refresh(); })}>{t('menu.forget')}</button>
    {/if}
  </div>
{/if}

<style>
  .projects { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); }
  .main { display: flex; flex-direction: column; min-width: 0; min-height: 0; container-type: inline-size; }
  .scroll { flex: 1; min-height: 0; overflow: auto; padding: 0 32px 32px; }

  /* En-tête */
  /* Recherche : une ligne pleine largeur sous l'en-tête, sans cadre, comme un filtre de tableau. */
  .tools { flex: none; display: flex; align-items: center; gap: 12px; margin: 0 32px 12px; }
  .filter { flex: 1; display: flex; align-items: center; gap: 10px; height: 40px; max-width: 480px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); transition: border-color .12s, box-shadow .12s; }
  .filter svg { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; }
  .filter input { flex: 1; min-width: 0; min-height: 0; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  .filter input:focus-visible { outline: none; box-shadow: none; }
  /* Un champ comme les autres : blanc, bord fin ; en écrivant, le bord passe au bleu (2 px), sans double anneau (demande de l'utilisateur, 17 novembre 2026). */
  .filter:focus-within { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 0 0 4px var(--volt); }
  /* Messages */
  .msg { margin: 0 0 12px; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .banner { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; padding: 8px 8px 8px 16px; border-radius: var(--radius-lg); background: var(--accent-bg); }
  .banner span { flex: 1; }
  .note { margin: 12px 4px; color: var(--muted); }

  /* Cartes ou liste (docs/adr/0046-plusieurs-projets-sur-le-web.md) : deux boutons à bascule à droite de la recherche,
     celui qui est choisi en encre. */
  .layout { flex: none; display: flex; margin-left: auto; padding: 2px; border-radius: var(--radius); background: var(--hover); }
  .layout button { display: inline-flex; align-items: center; gap: 6px; min-height: 36px; padding: 0 12px; border: 0; border-radius: 8px; background: transparent; color: var(--text-2); font-weight: 500; transition: background-color .14s var(--ease), color .14s var(--ease); }
  .layout button:hover { color: var(--text); }
  .layout button.on { background: var(--panel); color: var(--text); box-shadow: 0 0 0 1px var(--line); }
  .layout svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  @container (max-width: 640px) { .layout span { display: none; } }

  /* Liste : une feuille blanche, des colonnes communes à l'en-tête et aux lignes, des filets. */
  .collection:not(.cards) { border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; --cols: minmax(0, 1fr) minmax(0, 220px) 184px 136px; }
  /* Page étroite : le client passe sous le titre, pour laisser l'adresse lisible. */
  @container (max-width: 1040px) {
    .collection:not(.cards) { --cols: minmax(0, 1fr) 184px 136px; }
    .c-client { display: none; }
    .inline-client { display: inline !important; }
  }
  .thead, .row .open { display: grid; grid-template-columns: var(--cols); column-gap: 16px; align-items: center; }
  .thead { height: 36px; padding: 0 64px 0 16px; border-bottom: 1px solid var(--line); font-size: var(--label); font-weight: 600; letter-spacing: .04em; text-transform: uppercase; color: var(--muted); }
  .group { display: flex; align-items: center; gap: 8px; height: 32px; margin: 0; padding: 0 16px; border-bottom: 1px solid var(--line); background: rgba(12, 13, 16, .025); font-size: 14px; font-weight: 600; color: var(--text-2); }
  .count { font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .rows { list-style: none; margin: 0; padding: 0; }
  .row { position: relative; display: flex; align-items: center; padding-right: 12px; border-bottom: 1px solid var(--line); transition: background .12s; }
  .rows:last-child .row:last-child { border-bottom: 0; }
  .row:hover, .row:focus-within { background: rgba(12, 13, 16, .035); }
  /* Pas de trait coloré au survol : le fond gris suffit (retiré à la demande de l'utilisateur, 17 novembre 2026). */
  .row .open { flex: 1; min-width: 0; height: 60px; min-height: 0; padding: 0 12px 0 16px; border: 0; border-radius: 0; background: transparent; font-weight: 400; text-align: left; }
  .c-project { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .thumb { flex: none; width: 48px; height: 34px; display: grid; place-items: center; border: 1px solid var(--line); border-radius: 6px; background: #fff; overflow: hidden; }
  .thumb img { width: 100%; height: 100%; object-fit: contain; }
  .thumb.missing { background: var(--paper); }
  .ficon { width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.4; stroke-linejoin: round; }
  .ficon .mark { stroke: var(--accent); stroke-linecap: round; }
  .ficon.missing { opacity: .5; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .title { font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub { font-size: 14px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .inline-client { display: none; }
  .c-client { color: var(--text-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .c-date { font: 500 14px var(--mono); letter-spacing: 0; color: var(--muted); white-space: nowrap; }
  .row.missing .title { color: var(--muted); }

  /* État : un point et un texte. */
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 500; color: var(--text-2); white-space: nowrap; }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--idle-dot); }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: var(--warn-dot); }

  .more { flex: none; width: 40px; height: 40px; min-height: 0; padding: 0; border: 0; background: transparent; display: grid; place-items: center; opacity: 0; transition: opacity .14s var(--ease), background-color .14s var(--ease); }
  .row:hover .more, .more:focus-visible, .row:focus-within .more { opacity: 1; }
  .more:hover { background: rgba(12, 13, 16, .08); }
  .more svg { width: 18px; height: 18px; fill: var(--muted); }
  .textbtn { min-height: 32px; padding: 0 8px; margin: 0 -8px; border: 0; background: transparent; color: var(--accent); font-size: 14px; font-weight: 600; }
  .textbtn:hover { background: var(--accent-bg); }
  .rename { flex: 1; display: flex; align-items: center; gap: 8px; height: 60px; padding: 0 12px 0 16px; }
  .rename input { flex: 1; min-width: 0; }
  .ext { color: var(--muted); }
  .nomatch { padding: 20px 24px; color: var(--muted); }

  /* Cartes : par période, comme la liste ; titres de groupe sans fond, au-dessus de chaque grille. */
  .cards .group { height: auto; margin: 20px 4px 10px; padding: 0; border: 0; background: transparent; }
  .cards .group:first-child { margin-top: 4px; }
  .cards .nomatch { padding: 20px 4px; }
  .grid { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(232px, 1fr)); gap: 16px; }
  .card { position: relative; min-width: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); transition: box-shadow .16s var(--ease), transform .16s var(--ease); }
  .card:hover, .card:focus-within { box-shadow: 0 0 0 1px var(--line-strong), 0 6px 20px rgba(12, 13, 16, .07); }
  .card .open { display: flex; flex-direction: column; width: 100%; height: auto; min-height: 0; padding: 0; border: 0; border-radius: var(--radius-lg); background: transparent; font-weight: 400; text-align: left; overflow: hidden; }
  /* Le schéma en grand, sur la planche à points de l'étape Installation. */
  .shot { position: relative; display: grid; place-items: center; aspect-ratio: 16 / 10; width: 100%; overflow: hidden; border-bottom: 1px solid var(--line); background: radial-gradient(circle, rgba(12, 13, 16, .09) 1px, transparent 1.2px) 0 0 / 14px 14px, var(--paper); }
  /* Hors du flux : une miniature haute n'agrandit pas sa carte. */
  .shot img { position: absolute; inset: 0; width: 100%; height: 100%; padding: 12px; object-fit: contain; }
  .shot .ficon { width: 32px; height: 32px; }
  .body { display: flex; flex-direction: column; gap: 2px; min-width: 0; padding: 12px 14px 12px; }
  .body .title { padding-right: 32px; }
  .foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 8px; margin-top: 8px; }
  .foot .c-date { font-size: 14px; }
  .card.missing .title { color: var(--muted); }
  .card .more { position: absolute; right: 6px; bottom: 50px; width: 36px; height: 36px; }
  .card:hover .more, .card:focus-within .more { opacity: 1; }
  .locate { position: absolute; left: 14px; top: 12px; margin: 0; background: var(--panel); }
  .card-rename { flex-direction: column; align-items: stretch; height: auto; padding: 14px; }
  .card-rename .ext { font-size: 14px; }
  .rename-actions { display: flex; gap: 8px; }
  /* Sans survol (écran tactile), le menu reste visible. */
  @media (hover: none) { .more { opacity: 1; } }

  /* Premier lancement */
  /* Centré dans la page, un peu au-dessus du milieu : c'est là qu'on regarde. */
  /* Premier lancement (variante 2 de docs/propositions/2026-12-15-accueil-v3.html) */
  .start { max-width: 1040px; padding-top: 8px; }
  .hello { margin: 0 0 24px; }
  .hello h2 { margin: 0 0 4px; font-size: 24px; font-weight: 650; letter-spacing: -0.025em; }
  .hello p { margin: 0; max-width: 560px; color: var(--muted); }
  .startcols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(280px, 1fr); gap: 16px; align-items: stretch; }
  @container (max-width: 720px) { .startcols { grid-template-columns: minmax(0, 1fr); } }
  .choices { align-self: start; margin: 0; padding: 0; list-style: none; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius-lg); overflow: hidden; }
  .choices li + li { border-top: 1px solid var(--line); }
  .choice { width: 100%; height: auto; min-height: 64px; display: flex; align-items: center; gap: 12px; padding: 12px 16px; border: 0; border-radius: 0; background: transparent; text-align: left; font-weight: 400; transition: background-color .14s var(--ease); }
  /* `.linked` : la planche qui ouvre la même chose est survolée ; la ligne répond comme si on la survolait. */
  .choice:hover:not(:disabled), .choice.linked { background: var(--hover); }
  .choice .ic { width: 36px; height: 36px; flex: none; display: grid; place-items: center; border-radius: 8px; background: var(--hover); transition: background-color .14s var(--ease); }
  .choice:hover:not(:disabled) .ic, .choice.linked .ic { background: var(--panel); }
  .choice .ic svg { width: 18px; height: 18px; fill: none; stroke: var(--text); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .choice.lead .ic, .choice.lead:hover:not(:disabled) .ic { background: var(--accent); }
  .choice.lead .ic svg { stroke: #fff; }
  .choice .who { flex: 1; }
  .chev { color: var(--line-strong); font-size: 20px; line-height: 1; transition: transform .16s var(--ease), color .16s var(--ease); }
  .choice:hover:not(:disabled) .chev, .choice.linked .chev { transform: translateX(3px); color: var(--text-2); }
  .choices li.split { border-top: 0; }
  .choices li.split::before { content: ""; display: block; height: 8px; background: var(--paper); border-block: 1px solid var(--line); }
  .choice.soft { min-height: 48px; padding: 8px 16px; }
  .choice.soft .ic { width: 30px; height: 30px; background: transparent; box-shadow: inset 0 0 0 1px var(--line); }
  .choice.soft .ic svg { width: 16px; height: 16px; stroke: var(--text-2); }
  .choice.soft .title { font-weight: 500; }
  /* Un lien de texte, pas un bouton : l'écran ne garde qu'une action principale. Souligné, pour ne pas se
     reconnaître à la couleur seule ; 24 px de haut au moins (WCAG 2.5.8). */
  .link { min-height: 24px; height: auto; padding: 0; border: 0; background: transparent; color: var(--accent); font-weight: 500; text-decoration: underline; text-decoration-color: var(--line-strong); text-underline-offset: 3px; }
  .link:hover { background: transparent; text-decoration-color: currentColor; }

  /* Menu d'un projet */
  .scrim { position: fixed; inset: 0; z-index: 40; }
  .menu { position: fixed; z-index: 41; overflow-y: auto; transform: translateX(-100%); transform-origin: top right; min-width: 264px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .96); box-shadow: var(--glass-shadow); }
  .menu.up { transform: translate(-100%, -100%); transform-origin: bottom right; }
  .menu button { display: block; width: 100%; min-height: 36px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent; font-weight: 400; text-align: left; transition: background-color .1s var(--ease); }
  .menu button:hover, .menu button:focus-visible { background: var(--hover); }
  .menu .danger { color: var(--err); }
  .menu hr { border: 0; border-top: 1px solid var(--line); margin: 4px 0; }
</style>
