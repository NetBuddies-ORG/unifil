<script lang="ts">
  // Section « Projets » de l'accueil : un tableau des projets récents (ou une grille).
  // Desktop : projets récents, regroupés par période, menu par projet, clavier. Web : le projet gardé par le
  // navigateur. Mise en page : docs/adr/0005-accueil.md, « Système visuel ».
  import { onMount, tick } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge, type Recent } from '../bridge';
  import { demoHidden, setDemoHidden } from '../prefs';
  import type { View } from '../types';
  import type { HomeActions } from '../Home.svelte';

  let { bridge, view, recents, canNew, message, unclean, recovery, actions, ontemplates }: {
    bridge: CoreBridge;
    view: View;
    recents: Recent[];
    canNew: boolean;
    message: string;
    unclean: { path: string; name: string } | null;
    recovery: string | null;
    actions: HomeActions;
    /** Ouvre la section « Modèles » de l'accueil. */
    ontemplates: () => void;
  } = $props();

  /** Dès le premier projet, un champ de recherche : adresse (donc la ville), client, nom du fichier, dossier, numéro.
   * Il n'apparaissait qu'à partir de six projets ; l'utilisateur l'a demandé visible (13 novembre 2026). */
  const SEARCH_FROM = 1;
  let query = $state('');
  let search = $state<HTMLInputElement | null>(null);
  let list = $state<HTMLElement | null>(null);
  // `up` : le menu s'ouvre au-dessus du bouton quand la place manque en dessous.
  let menu = $state<{ r: Recent; x: number; y: number; up: boolean } | null>(null);
  /** Web : le menu « ⋯ » du projet du navigateur (télécharger, mettre à la corbeille), à la même place. */
  let webMenu = $state<{ x: number; y: number; up: boolean; demo: boolean } | null>(null);
  /** Web : le projet de démonstration est en tête de la liste, sauf si on l'a retiré (préférence de l'appareil,
   * docs/adr/0036-projet-de-demonstration.md). « Voir un exemple » ou « Afficher… » le remet. */
  let demoShown = $state(!demoHidden());
  const showDemo = (shown: boolean) => { setDemoHidden(!shown); demoShown = shown; };
  let renaming = $state<{ path: string; value: string } | null>(null);
  let localError = $state('');
  /** Le dernier projet mis à la corbeille, pour « Annuler » (docs/adr/0034-corbeille-des-projets.md). */
  let undo = $state<{ id: string; name: string } | null>(null);
  let webThumb = $state('');

  const locale = $derived(t('app.locale'));
  const web = $derived(bridge.target === 'web');
  // Rien n'a encore été commencé : aucun projet récent (desktop), ou le projet du navigateur est tel qu'à sa
  // création (web). L'accueil offre alors de commencer, au milieu de la page.
  const pristine = $derived(!view.dirty && !view.address && !view.document.meta.client && view.document.circuits.length === 0);
  const nothingYet = $derived(web ? pristine : recents.length === 0);
  const fileError = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);

  onMount(async () => {
    if (bridge.target === 'web') webThumb = await bridge.thumbnail();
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
  const title = (r: Recent) => r.address || r.name;
  /** Sous le titre : le n° de dossier et la version, sinon le nom du fichier. */
  const sub = (r: Recent) => [r.number && t('home.numberShort', { n: r.number }), r.number && r.version && t('home.versionShort', { v: r.version })].filter(Boolean).join(' · ') || r.name + '.unifil';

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

  function placeMenu(e: MouseEvent, height = 360) {
    const b = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const up = b.bottom + height > window.innerHeight && b.top > height;
    return { x: Math.min(b.right, window.innerWidth - 8), y: up ? b.top - 4 : b.bottom + 4, up };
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
      webMenu = null;
      await running;
    } catch (e) {
      menu = null;
      webMenu = null;
      localError = fileError(e);
    }
  }
  // Mettre à la corbeille, sans question : le message qui suit offre « Annuler » (docs/04-ux.md, principe 4).
  const toTrash = (r: Recent) => act(async () => {
    const id = await bridge.trashRecent!(r.path);
    undo = { id, name: title(r) };
    await actions.refresh();
  });
  const trashWeb = () => act(async () => {
    const name = view.address || t('home.untitled');
    const { id, project } = await bridge.trashCurrent!(new Date().toISOString().slice(0, 10));
    actions.adopt(project);
    undo = { id, name };
    webThumb = await bridge.thumbnail();
  });
  const undoTrash = () => act(async () => {
    if (!undo) return;
    const project = await bridge.restoreTrash(undo.id);
    undo = null;
    if (project) {
      actions.adopt(project);
      webThumb = await bridge.thumbnail();
    }
    await actions.refresh();
  });
  const locate = (r: Recent) => act(async () => { if (await bridge.locateRecent?.(r.path)) await actions.refresh(); });
  async function startRename(r: Recent) {
    renaming = { path: r.path, value: r.name };
    await tick();
    document.querySelector<HTMLInputElement>('.rename input')?.select();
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

  // Clavier : taper cherche, ↑ ↓ passent d'un projet à l'autre, Entrée ouvre (le bouton a le focus).
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape' && (menu || webMenu)) { menu = null; webMenu = null; return; }
    if (renaming || menu || e.ctrlKey || e.metaKey || e.altKey) return;
    const target = e.target as HTMLElement;
    const typing = /^(INPUT|SELECT|TEXTAREA)$/.test(target.tagName);
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      const items = [...(list?.querySelectorAll<HTMLElement>('[data-open]') ?? [])];
      if (!items.length) return;
      const i = items.indexOf(target);
      const next = e.key === 'ArrowDown' ? (i < 0 ? 0 : Math.min(items.length - 1, i + 1)) : i <= 0 ? -1 : i - 1;
      e.preventDefault();
      if (next < 0) search?.focus(); else items[next].focus();
      return;
    }
    if (!typing && e.key.length === 1 && search) search.focus();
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
  <button class="more" aria-label={t('menu.label')} aria-haspopup="menu" onclick={(e) => { e.stopPropagation(); openMenu(r, e); }}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="6" cy="12" r="1.5" /><circle cx="12" cy="12" r="1.5" /><circle cx="18" cy="12" r="1.5" /></svg>
  </button>
{/snippet}

<div class="projects">
  <section class="main">
    <header class="topbar">
      <h1>{t('home.projects')}</h1>
      <button class="quiet" onclick={actions.open}>{t('file.open')}</button>
      <!-- Toujours un nouveau projet : sur le web, seulement quand celui du navigateur est téléchargé ou vide. -->
      <button class="quiet" disabled={!canNew} title={canNew ? undefined : t('home.webNewHint')} onclick={actions.openTrikker}>{t('file.openTrikker')}</button>
      <!-- Une seule action pleine par écran : sans projet, c'est le bouton du milieu de la page. -->
      <button class:primary={!nothingYet} disabled={!canNew} title={canNew ? undefined : t('home.webNewHint')} onclick={() => actions.create(null)}>{t('file.new')}</button>
    </header>

    {#if !web && recents.length >= SEARCH_FROM}
      <label class="filter">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6" /><path d="M15 15l5 5" /></svg>
        <input type="search" bind:this={search} bind:value={query} placeholder={t('home.search')} aria-label={t('home.search')} />
      </label>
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

      {#if web && (demoShown || !nothingYet)}
        <div class="table web">
          <div class="thead"><span>{t('col.project')}</span></div>
          <ul class="rows">
            {#if demoShown}
              <!-- En tête, même sans projet : la démonstration s'ouvre sans remplacer le projet du navigateur
                   (docs/adr/0036-projet-de-demonstration.md). -->
              <li class="row">
                <button class="open" data-open onclick={actions.openDemo}>
                  <span class="c-project">
                    {@render thumb(null)}
                    <span class="who">
                      <span class="title">{t('demo.title')}</span>
                      <span class="sub">{t('demo.sub')}</span>
                    </span>
                  </span>
                  <span class="c-status"><span class="state"><i></i>{t('demo.badge')}</span></span>
                </button>
                <button class="more" aria-label={t('menu.label')} aria-haspopup="menu" onclick={(e) => { e.stopPropagation(); webMenu = { ...placeMenu(e, 120), demo: true }; }}>
                  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="6" cy="12" r="1.5" /><circle cx="12" cy="12" r="1.5" /><circle cx="18" cy="12" r="1.5" /></svg>
                </button>
              </li>
            {/if}
            {#if !nothingYet}
              <li class="row">
                <button class="open" data-open onclick={actions.resume}>
                  <span class="c-project">
                    {@render thumb(webThumb)}
                    <span class="who">
                      <span class="title">{view.address || t('home.untitled')}</span>
                      <span class="sub">{[view.document.meta.client, t(view.document.circuits.length === 1 ? 'home.circuit' : 'home.circuits', { n: view.document.circuits.length })].filter(Boolean).join(' · ')}</span>
                    </span>
                  </span>
                  <span class="c-status">{#if view.dirty && !canNew}<span class="state warn"><i></i>{t('home.notDownloadedShort')}</span>{:else}<span class="state"><i></i>{t('home.inBrowser')}</span>{/if}</span>
                </button>
                <button class="more" aria-label={t('menu.label')} aria-haspopup="menu" onclick={(e) => { e.stopPropagation(); webMenu = { ...placeMenu(e, 120), demo: false }; }}>
                  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="6" cy="12" r="1.5" /><circle cx="12" cy="12" r="1.5" /><circle cx="18" cy="12" r="1.5" /></svg>
                </button>
              </li>
            {/if}
          </ul>
        </div>
        {#if !nothingYet && view.dirty && !canNew}<p class="note">{t('home.notDownloaded')}</p>{/if}
      {/if}
      {#if web && !demoShown}
        <p class="note"><button class="link" onclick={() => showDemo(true)}>{t('demo.show')}</button></p>
      {/if}

      {#if nothingYet}
        <!-- Aucun projet encore : l'écran dit quoi faire et offre le bouton pour le faire, au milieu de la page
             (docs/04-ux.md, « Vide » ; docs/adr/0022-barre-du-projet.md). -->
        <div class="welcome">
          <svg class="mark" viewBox="0 0 48 48" aria-hidden="true">
            <path d="M13 5.5h15.5L37 14v28.5H13z" /><path d="M28.5 5.5V14H37" /><path d="M25 22v12M19 28h12" />
          </svg>
          <h2>{t('home.welcome')}</h2>
          <p>{t('home.welcomeSub')}</p>
          <button class="primary start" disabled={!canNew} onclick={() => actions.create(null)}>{t('file.new')}</button>
          <p class="emptylinks">
            <button class="link" onclick={() => { if (web) { showDemo(true); actions.openDemo(); } else actions.create('example'); }}>{t('home.example')}</button>
            <span aria-hidden="true">·</span>
            <button class="link" onclick={ontemplates}>{t('home.firstTemplate')}</button>
            <span aria-hidden="true">·</span>
            <button class="link" onclick={actions.tour}>{t('home.tour')}</button>
          </p>
        </div>
      {:else if !web}
        <div class="table" bind:this={list}>
          <div class="thead">
            <span class="c-project">{t('col.project')}</span>
            <span class="c-client">{t('meta.client')}</span>
            <span class="c-status">{t('col.status')}</span>
            <span class="c-date">{t('col.modified')}</span>
          </div>
          {#each groups as g (g.key)}
            <h2 class="group">{t('home.group.' + g.key)}<span class="count">{g.items.length}</span></h2>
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
                    <button class="open" data-open title={r.path} onclick={() => actions.openRecent(r.path)}>
                      <span class="c-project">
                        {@render thumb(r.thumbnail)}
                        <span class="who">
                          <span class="title">{title(r)}</span>
                          <span class="sub">{#if r.client}<span class="inline-client">{r.client}&nbsp;·&nbsp;</span>{/if}{sub(r)}</span>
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
          {:else}
            <p class="nomatch">{t('home.noMatch')}</p>
          {/each}
        </div>
      {/if}
    </div>
  </section>

</div>

{#if menu}
  {@const r = menu.r}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" onclick={() => (menu = null)}></div>
  <div class="menu" class:up={menu.up} role="menu" style="left: {menu.x}px; top: {menu.y}px">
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
  </div>
{/if}

{#if webMenu}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" onclick={() => (webMenu = null)}></div>
  <div class="menu" class:up={webMenu.up} role="menu" style="left: {webMenu.x}px; top: {webMenu.y}px">
    {#if webMenu.demo}
      <!-- La démonstration n'est pas un fichier : on la retire de la liste, « Afficher… » la remet. -->
      <button role="menuitem" onclick={() => act(actions.openDemo)}>{t('menu.open')}</button>
      <hr />
      <button role="menuitem" class="danger" onclick={() => act(() => showDemo(false))}>{t('demo.hide')}</button>
    {:else}
      <button role="menuitem" onclick={() => act(actions.download)}>{t('file.download')}</button>
      <hr />
      <button role="menuitem" class="danger" onclick={trashWeb}>{t('trash.put')}</button>
    {/if}
  </div>
{/if}

<style>
  .projects { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); }
  .main { display: flex; flex-direction: column; min-width: 0; min-height: 0; container-type: inline-size; }
  .scroll { flex: 1; min-height: 0; overflow: auto; padding: 0 32px 32px; }

  /* En-tête */
  /* Recherche : une ligne pleine largeur sous l'en-tête, sans cadre, comme un filtre de tableau. */
  .filter { flex: none; display: flex; align-items: center; gap: 10px; height: 40px; max-width: 480px; margin: 0 32px 12px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); transition: border-color .12s, box-shadow .12s; }
  .filter svg { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; }
  .filter input { flex: 1; min-width: 0; min-height: 0; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  .filter input:focus-visible { outline: none; box-shadow: none; }
  /* Un champ comme les autres : blanc, bord fin ; en écrivant, le bord passe au bleu (2 px), sans double anneau (demande de l'utilisateur, 17 novembre 2026). */
  .filter:focus-within { border-color: var(--volt); box-shadow: 0 0 0 1px var(--volt); }
  /* Messages */
  .msg { margin: 0 0 12px; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .banner { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; padding: 8px 8px 8px 16px; border-radius: var(--radius-lg); background: var(--accent-bg); }
  .banner span { flex: 1; }
  .note { margin: 12px 4px; color: var(--muted); }

  /* Une liste, jamais une grille (demande de l'utilisateur, 13 novembre 2026) : une feuille blanche, des colonnes
     communes à l'en-tête et aux lignes, des filets. */
  .table { border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; --cols: minmax(0, 1fr) minmax(0, 220px) 184px 136px; }
  /* Page étroite : le client passe sous le titre, pour laisser l'adresse lisible. */
  @container (max-width: 1040px) {
    .table { --cols: minmax(0, 1fr) 184px 136px; }
    .c-client { display: none; }
    .inline-client { display: inline !important; }
  }
  /* Le projet du navigateur : son nom et son état, puis ses deux boutons ; pas de colonnes client ni date. */
  .table.web { --cols: minmax(0, 1fr) auto; }
  .thead, .open { display: grid; grid-template-columns: var(--cols); column-gap: 16px; align-items: center; }
  .thead { height: 36px; padding: 0 64px 0 16px; border-bottom: 1px solid var(--line); font-size: 11.5px; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; color: var(--muted); }
  .group { display: flex; align-items: center; gap: 8px; height: 32px; margin: 0; padding: 0 16px; border-bottom: 1px solid var(--line); background: rgba(12, 13, 16, .025); font-size: 13px; font-weight: 600; color: var(--text-2); }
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
  .sub { font-size: 13px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .inline-client { display: none; }
  .c-client { color: var(--text-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .c-date { font: 500 12.5px var(--mono); letter-spacing: 0; color: var(--muted); white-space: nowrap; }
  .row.missing .title { color: var(--muted); }

  /* État : un point et un texte. */
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); white-space: nowrap; }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: #9aa3af; }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: #d97706; }

  .more { flex: none; width: 40px; height: 40px; min-height: 0; padding: 0; border: 0; background: transparent; display: grid; place-items: center; opacity: 0; }
  .row:hover .more, .more:focus-visible, .row:focus-within .more { opacity: 1; }
  .more:hover { background: rgba(12, 13, 16, .08); }
  .more svg { width: 18px; height: 18px; fill: var(--muted); }
  .textbtn { min-height: 32px; padding: 0 8px; margin: 0 -8px; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; }
  .textbtn:hover { background: var(--accent-bg); }
  .rename { flex: 1; display: flex; align-items: center; gap: 8px; height: 60px; padding: 0 12px 0 16px; }
  .rename input { flex: 1; min-width: 0; }
  .ext { color: var(--muted); }
  .nomatch { padding: 20px 24px; color: var(--muted); }

  /* Premier lancement */
  /* Centré dans la page, un peu au-dessus du milieu : c'est là qu'on regarde. */
  .welcome { min-height: 100%; max-width: 480px; margin: 0 auto; padding: 48px 24px 96px; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
  .welcome .mark { width: 48px; height: 48px; margin-bottom: 20px; fill: none; stroke: var(--line-strong); stroke-width: 1.5; stroke-linejoin: round; stroke-linecap: round; }
  .welcome .mark path:last-child { stroke: var(--accent); stroke-width: 2; }
  .welcome h2 { margin: 0 0 8px; font-size: 24px; font-weight: 650; letter-spacing: -0.02em; }
  .welcome p { margin: 0; color: var(--muted); }
  .welcome .start { min-height: 44px; margin-top: 28px; padding: 0 24px; font-size: 15px; }
  .emptylinks { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 4px 10px; margin-top: 20px !important; }
  /* Un lien de texte, pas un bouton : l'écran ne garde qu'une action principale. */
  .link { min-height: 0; height: auto; padding: 0; border: 0; background: transparent; color: var(--accent); font-weight: 500; }
  .link:hover { background: transparent; text-decoration: underline; }

  /* Menu d'un projet */
  .scrim { position: fixed; inset: 0; z-index: 40; }
  .menu { position: fixed; z-index: 41; transform: translateX(-100%); min-width: 264px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); }
  .menu.up { transform: translate(-100%, -100%); }
  .menu button { display: block; width: 100%; min-height: 36px; padding: 0 10px; border: 0; border-radius: 4px; background: transparent; font-weight: 400; text-align: left; }
  .menu button:hover, .menu button:focus-visible { background: var(--hover); }
  .menu .danger { color: var(--err); }
  .menu hr { border: 0; border-top: 1px solid var(--line); margin: 4px 0; }
</style>
