<script lang="ts">
  // Section « Projets » de l'accueil : un tableau des projets récents (ou une grille).
  // Desktop : projets récents, regroupés par période, menu par projet, clavier. Web : le projet gardé par le
  // navigateur. Mise en page : docs/adr/0005-accueil.md, « Système visuel ».
  import { onMount, tick } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge, type Recent } from '../bridge';
  import type { View } from '../types';
  import type { HomeActions } from '../Home.svelte';
  import { listView, setListView, type ListView } from '../prefs';

  let { bridge, view, recents, canNew, message, unclean, recovery, actions }: {
    bridge: CoreBridge;
    view: View;
    recents: Recent[];
    canNew: boolean;
    message: string;
    unclean: { path: string; name: string } | null;
    recovery: string | null;
    actions: HomeActions;
  } = $props();

  let mode = $state<ListView>(listView());
  /** Au-delà, un champ de recherche aide à retrouver un projet. */
  const SEARCH_FROM = 6;
  let query = $state('');
  let search = $state<HTMLInputElement | null>(null);
  let list = $state<HTMLElement | null>(null);
  // `up` : le menu s'ouvre au-dessus du bouton quand la place manque en dessous.
  let menu = $state<{ r: Recent; x: number; y: number; up: boolean } | null>(null);
  let renaming = $state<{ path: string; value: string } | null>(null);
  let localError = $state('');
  let webThumb = $state('');

  const locale = $derived(t('app.locale'));
  const web = $derived(bridge.target === 'web');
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
  // Épinglés, aujourd'hui, cette semaine, plus anciens (la liste arrive déjà dans cet ordre).
  // En grille, seulement épinglés puis les autres : des rangées pleines plutôt qu'une carte par période.
  const groups = $derived.by(() => {
    if (mode === 'grid') {
      const pinned = shown.filter((r) => r.pinned);
      return pinned.length ? [{ key: 'pinned', items: pinned }, { key: 'others', items: shown.filter((r) => !r.pinned) }].filter((g) => g.items.length) : [{ key: '', items: shown }];
    }
    const of = (r: Recent) => (r.pinned ? 'pinned' : r.modified === null || !r.exists ? 'older' : daysAgo(r.modified) === 0 ? 'today' : daysAgo(r.modified) < 7 ? 'week' : 'older');
    return ['pinned', 'today', 'week', 'older'].map((key) => ({ key, items: shown.filter((r) => of(r) === key) })).filter((g) => g.items.length);
  });

  function setMode(m: ListView) { mode = m; setListView(m); }

  function openMenu(r: Recent, e: MouseEvent) {
    const b = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const up = b.bottom + 360 > window.innerHeight && b.top > 360;
    menu = { r, x: Math.min(b.right, window.innerWidth - 8), y: up ? b.top - 4 : b.bottom + 4, up };
  }
  async function act(run: () => Promise<unknown> | void) {
    menu = null;
    localError = '';
    try {
      await run();
    } catch (e) {
      localError = fileError(e);
    }
  }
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
    if (e.key === 'Escape' && menu) { menu = null; return; }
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
      {#if !web && recents.length}
        <div class="toggle" role="group">
          <button class:on={mode === 'list'} aria-pressed={mode === 'list'} title={t('home.view.list')} aria-label={t('home.view.list')} onclick={() => setMode('list')}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6.5h16M4 12h16M4 17.5h16" /></svg>
          </button>
          <button class:on={mode === 'grid'} aria-pressed={mode === 'grid'} title={t('home.view.grid')} aria-label={t('home.view.grid')} onclick={() => setMode('grid')}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 4.5h6.5v6.5H4.5zM13 4.5h6.5v6.5H13zM4.5 13h6.5v6.5H4.5zM13 13h6.5v6.5H13z" /></svg>
          </button>
        </div>
      {/if}
      <button class="quiet" onclick={actions.open}>{t('file.open')}</button>
      <button class="primary" disabled={!canNew} title={canNew ? undefined : t('home.webNewHint')} onclick={() => actions.create(null)}>{t('file.new')}</button>
    </header>

    {#if !web && recents.length >= SEARCH_FROM}
      <label class="filter">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6" /><path d="M15 15l5 5" /></svg>
        <input type="search" bind:this={search} bind:value={query} placeholder={t('home.search')} aria-label={t('home.search')} />
      </label>
    {/if}

    <div class="scroll">
      {#if message || localError}<p class="msg" role="alert">{localError || message}</p>{/if}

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

      {#if web}
        <div class="table">
          <div class="thead"><span>{t('home.browser')}</span></div>
          <ul class="rows">
            <li class="row">
              <button class="open" data-open onclick={actions.resume}>
                <span class="c-project">
                  {@render thumb(webThumb)}
                  <span class="who">
                    <span class="title">{view.address || t('home.untitled')}</span>
                    <span class="sub">{[view.document.meta.client, t(view.document.circuits.length === 1 ? 'home.circuit' : 'home.circuits', { n: view.document.circuits.length })].filter(Boolean).join(' · ')}</span>
                  </span>
                </span>
                <span class="c-status">{#if view.dirty && !canNew}<span class="state warn"><i></i>{t('home.notDownloadedShort')}</span>{/if}</span>
              </button>
              <button class="textbtn" onclick={actions.download}>{t('file.download')}</button>
            </li>
          </ul>
        </div>
        {#if view.dirty && !canNew}<p class="note">{t('home.notDownloaded')}</p>{/if}
      {:else if recents.length === 0}
        <div class="empty">
          <p class="emptytitle">{t('home.noneTitle')}</p>
          <p>{t('home.none')}</p>
          <p class="emptylinks">
            <button class="link" onclick={() => actions.create('example')}>{t('home.example')}</button>
            <span aria-hidden="true">·</span>
            <button class="link" onclick={actions.tour}>{t('home.tour')}</button>
          </p>
        </div>
      {:else if mode === 'list'}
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
      {:else}
        <div class="cards" bind:this={list}>
          {#each groups as g (g.key)}
            {#if g.key}<h2 class="group">{t('home.group.' + g.key)}<span class="count">{g.items.length}</span></h2>{/if}
            <ul class="grid">
              {#each g.items as r (r.path)}
                <li class="card" class:missing={!r.exists}>
                  <button class="open" data-open title={r.path} disabled={!r.exists} onclick={() => actions.openRecent(r.path)}>
                    <span class="big">{#if r.thumbnail && r.exists}<img src={picture(r.thumbnail)} alt="" />{:else}{@render fileIcon(!r.exists)}{/if}</span>
                    <span class="title">{title(r)}</span>
                    <span class="sub">{[r.client, sub(r)].filter(Boolean).join(' · ')}</span>
                    <span class="cardfoot">{@render status(r)}<span class="c-date">{when(r.modified)}</span></span>
                  </button>
                  {@render menuButton(r)}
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
    {:else}
      <button role="menuitem" onclick={() => locate(r)}>{t('menu.locate')}</button>
    {/if}
    <button role="menuitem" onclick={() => act(async () => { await bridge.pinRecent?.(r.path, !r.pinned); await actions.refresh(); })}>{t(r.pinned ? 'menu.unpin' : 'menu.pin')}</button>
    <button role="menuitem" class="danger" onclick={() => act(async () => { await bridge.forgetRecent?.(r.path); await actions.refresh(); })}>{t('menu.forget')}</button>
  </div>
{/if}

<style>
  .projects { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); }
  .main { display: flex; flex-direction: column; min-width: 0; min-height: 0; container-type: inline-size; }
  .scroll { flex: 1; min-height: 0; overflow: auto; }

  /* En-tête */
  /* Recherche : une ligne pleine largeur sous l'en-tête, sans cadre, comme un filtre de tableau. */
  .filter { flex: none; display: flex; align-items: center; gap: 10px; height: 44px; padding: 0 24px; border-bottom: 1px solid var(--line); }
  .filter svg { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; }
  .filter input { flex: 1; min-width: 0; min-height: 0; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  .filter input:focus-visible { outline: none; }
  .filter:focus-within { box-shadow: inset 0 -2px 0 var(--accent); }
  .toggle { display: flex; margin-right: 4px; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .toggle button { width: 32px; min-height: 30px; padding: 0; border: 0; border-radius: 0; display: grid; place-items: center; }
  .toggle button + button { border-left: 1px solid var(--line-strong); }
  .toggle button.on { background: #e4e8ee; }
  .toggle svg { width: 16px; height: 16px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .toggle button.on svg { stroke: var(--text); }

  /* Messages */
  .msg { margin: 16px 24px 0; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .banner { display: flex; align-items: center; gap: 12px; padding: 10px 24px; border-bottom: 1px solid var(--line); background: var(--accent-bg); }
  .banner span { flex: 1; }
  .note { margin: 12px 24px; color: var(--muted); }

  /* Tableau : une grille de colonnes commune à l'en-tête et aux lignes, des filets, aucune carte. */
  .table { --cols: minmax(0, 1fr) minmax(0, 220px) 184px 136px; }
  /* Page étroite : le client passe sous le titre, pour laisser l'adresse lisible. */
  @container (max-width: 1040px) {
    .table { --cols: minmax(0, 1fr) 184px 136px; }
    .c-client { display: none; }
    .inline-client { display: inline !important; }
  }
  .thead, .open { display: grid; grid-template-columns: var(--cols); column-gap: 16px; align-items: center; }
  .thead { position: sticky; top: 0; z-index: 1; height: 36px; padding: 0 64px 0 24px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 13px; font-weight: 500; color: var(--muted); }
  .group { display: flex; align-items: center; gap: 8px; height: 32px; margin: 0; padding: 0 24px; border-bottom: 1px solid var(--line); background: var(--paper); font-size: 13px; font-weight: 600; color: var(--text-2); }
  .count { font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .rows { list-style: none; margin: 0; padding: 0; }
  .row { display: flex; align-items: center; padding-right: 12px; border-bottom: 1px solid var(--line); }
  .row:hover, .row:focus-within { background: var(--paper); }
  .row .open { flex: 1; min-width: 0; height: 60px; min-height: 0; padding: 0 12px 0 24px; border: 0; border-radius: 0; background: transparent; font-weight: 400; text-align: left; }
  .c-project { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .thumb { flex: none; width: 48px; height: 34px; display: grid; place-items: center; border: 1px solid var(--line); border-radius: 3px; background: #fff; overflow: hidden; }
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
  .c-date { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .row.missing .title { color: var(--muted); }

  /* État : un point et un texte. */
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); white-space: nowrap; }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: #9aa3af; }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: #d97706; }

  .more { flex: none; width: 40px; height: 40px; min-height: 0; padding: 0; border: 0; background: transparent; display: grid; place-items: center; opacity: 0; }
  .row:hover .more, .card:hover .more, .more:focus-visible, .row:focus-within .more { opacity: 1; }
  .more:hover { background: #e4e8ee; }
  .more svg { width: 18px; height: 18px; fill: var(--muted); }
  .textbtn { min-height: 32px; padding: 0 8px; margin: 0 -8px; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; }
  .textbtn:hover { background: var(--accent-bg); }
  .rename { flex: 1; display: flex; align-items: center; gap: 8px; height: 60px; padding: 0 12px 0 24px; }
  .rename input { flex: 1; min-width: 0; }
  .ext { color: var(--muted); }
  .nomatch { padding: 20px 24px; color: var(--muted); }

  /* Grille */
  .cards .group { margin-bottom: 16px; }
  .grid { list-style: none; margin: 0; padding: 16px 24px 24px; display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 16px; }
  .cards .group + .grid { padding-top: 0; }
  .card { position: relative; border: 1px solid var(--line); border-radius: var(--radius); overflow: hidden; }
  .card:hover { border-color: var(--line-strong); }
  .card .open { display: flex; flex-direction: column; align-items: stretch; width: 100%; height: auto; padding: 0 0 12px; border: 0; border-radius: 0; background: transparent; font-weight: 400; text-align: left; }
  .card .open:disabled { opacity: 1; cursor: default; }
  .card .open > :not(.big) { padding: 0 12px; }
  .big { position: relative; display: grid; place-items: center; aspect-ratio: 16 / 10; margin-bottom: 12px; border-bottom: 1px solid var(--line); background: #fff; }
  .big img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; padding: 8px; }
  .big .ficon { width: 28px; height: 28px; }
  .cardfoot { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 8px; margin-top: 8px; }
  .card .more { position: absolute; top: 4px; right: 4px; background: rgba(255, 255, 255, .92); }
  .card.missing .title { color: var(--muted); }

  /* Premier lancement */
  .empty { max-width: 520px; padding: 48px 24px; }
  .empty p { margin: 0; color: var(--muted); }
  .emptytitle { margin-bottom: 4px !important; font-size: 18px; font-weight: 650; letter-spacing: -0.015em; color: var(--text) !important; }
  .emptylinks { display: flex; align-items: center; gap: 8px; margin-top: 12px !important; }
  /* Un lien de texte, pas un bouton : l'écran ne garde qu'une action principale. */
  .link { min-height: 0; height: auto; padding: 0; border: 0; background: transparent; color: var(--accent); font-weight: 500; }
  .link:hover { background: transparent; text-decoration: underline; }

  /* Menu d'un projet */
  .scrim { position: fixed; inset: 0; z-index: 40; }
  .menu { position: fixed; z-index: 41; transform: translateX(-100%); min-width: 264px; padding: 4px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); box-shadow: 0 8px 24px rgba(17, 24, 39, .12); }
  .menu.up { transform: translate(-100%, -100%); }
  .menu button { display: block; width: 100%; min-height: 36px; padding: 0 10px; border: 0; border-radius: 4px; background: transparent; font-weight: 400; text-align: left; }
  .menu button:hover, .menu button:focus-visible { background: var(--hover); }
  .menu .danger { color: var(--err); }
  .menu hr { border: 0; border-top: 1px solid var(--line); margin: 4px 0; }
</style>
