<script lang="ts">
  // Section « Modèles » : la liste à gauche ; à droite, ce que contient le modèle choisi (schéma, plan, circuits) avant
  // de s'en servir (maquette retenue du lot 2, 24 décembre 2026). Une installation type (templates.rs), le projet
  // d'exemple ou un modèle personnel (docs/adr/0007-modeles-personnels.md), qui se renomme et se supprime ici : il n'est
  // pas relu comme ceux d'Unifil, et l'écran le dit, avec les points que les règles y relèvent.
  import { onMount, tick } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge } from '../bridge';
  import type { Reply, Row, TemplateContent, TemplateInfo } from '../types';
  import type { HomeActions } from '../Home.svelte';
  import Unifilaire from '../Unifilaire.svelte';

  let { bridge, message, actions }: { bridge: CoreBridge; message: string; actions: HomeActions } = $props();

  let templates = $state.raw<TemplateInfo[]>([]);
  let local = $state('');
  let page = $state<HTMLElement>();
  let panel = $state<HTMLElement>();

  const errorOf = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));
  const replyError = (r: Reply) => (r.ok ? '' : t('error.' + (r.error?.code ?? 'generic')));
  async function load() {
    try {
      templates = await bridge.templates();
    } catch (e) {
      local = errorOf(e);
    }
  }
  onMount(load);

  const isExample = (tp: TemplateInfo) => !tp.personal && tp.key === 'example';
  const nameOf = (tp: TemplateInfo) => (tp.personal ? tp.personal.name || t('templates.unreadable') : isExample(tp) ? t('templates.example') : t('template.' + tp.key));
  const descOf = (tp: TemplateInfo) => (tp.personal ? '' : isExample(tp) ? t('templates.exampleDesc') : t(`template.${tp.key}.desc`));
  const count = (tp: TemplateInfo) => [t(tp.circuits === 1 ? 'templates.circuitOne' : 'templates.circuitN', { n: tp.circuits }), t(tp.points === 1 ? 'templates.pointOne' : 'templates.pointN', { n: tp.points })].join(' · ');

  // Recherche (13 novembre 2026) : sur le nom et la description, sans tenir compte des accents ni de la casse. Elle
  // apparaît avec le premier modèle personnel : sans lui, toute la liste se voit d'un coup d'œil.
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  let query = $state('');
  const allMine = $derived(templates.filter((x) => x.personal));
  const q = $derived(allMine.length ? norm(query.trim()) : '');
  const found = $derived(templates.filter((x) => !q || norm(`${nameOf(x)} ${descOf(x)}`).includes(q)));
  const mine = $derived(found.filter((x) => x.personal));
  const builtin = $derived(found.filter((x) => !x.personal));

  // Le modèle montré : celui qu'on a choisi, sinon le premier de la liste.
  let chosen = $state<string | null>(null);
  const shown = $derived(found.find((x) => x.key === chosen) ?? mine[0] ?? builtin[0] ?? null);
  async function choose(key: string) {
    chosen = key;
    renaming = null; deleting = false; local = '';
    // Fenêtre étroite : le modèle est sous la liste.
    await tick();
    if (panel && page && panel.offsetTop > page.offsetTop + 8) panel.scrollIntoView({ block: 'start' });
  }

  // Ce que contient le modèle, demandé au cœur une fois.
  const known = new Map<string, TemplateContent>();
  let content = $state.raw<{ key: string; data: TemplateContent | null } | null>(null);
  $effect(() => {
    const tp = shown;
    if (!tp || content?.key === tp.key) return;
    const key = tp.key;
    if (tp.personal?.error) { content = { key, data: null }; return; }
    const had = known.get(key);
    if (had) { content = { key, data: had }; return; }
    bridge.viewTemplate(key, !!tp.personal).then((data) => {
      if (data) known.set(key, data);
      if (shown?.key === key) content = { key, data };
    }).catch((e) => { if (shown?.key === key) { content = { key, data: null }; local = errorOf(e); } });
  });
  const data = $derived(content && content.key === shown?.key ? content.data : null);

  type Tab = 'diagram' | 'plan' | 'circuits';
  let wanted = $state<Tab>('diagram');
  const tabs = $derived<Tab[]>(data?.plan ? ['diagram', 'plan', 'circuits'] : ['diagram', 'circuits']);
  const tab = $derived(tabs.includes(wanted) ? wanted : 'diagram');
  function onarrow(e: KeyboardEvent) {
    const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    wanted = tabs[(tabs.indexOf(tab) + step + tabs.length) % tabs.length];
    tick().then(() => page?.querySelector<HTMLElement>('[role=tab][aria-selected=true]')?.focus());
  }

  // Le schéma entier s'il reste lisible, sinon il défile.
  const SMALLEST = 0.7;
  let room = $state({ w: 0, h: 0 });
  const box = $derived.by(() => {
    const s = data?.scene;
    if (!s || !room.w) return null;
    const k = Math.max(SMALLEST, Math.min(1, (room.w - 48) / s.width, (room.h - 48) / s.height));
    return { x: 0, y: 0, w: s.width * k, h: s.height * k };
  });
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  const devices = (row: Row) => (row.feeds ? t('list.feeds', { board: row.feeds })
    : row.content.filter(([key]) => key !== 'junction_box').map(([key, n]) => (n > 1 ? `${n} × ` : '') + t('kind.' + key)).join(', ') || t('list.empty'));

  /** L'exemple : la démonstration sur le web (jamais gardée), un nouveau projet tiré d'elle sur desktop. */
  function use(tp: TemplateInfo) {
    if (tp.personal) actions.createPersonal(tp.key, tp.personal.name);
    else if (isExample(tp) && bridge.target === 'web') actions.openDemo();
    else actions.create(tp.key);
  }

  let renaming = $state<string | null>(null);
  let deleting = $state(false);
  const focus = (selector: string) => tick().then(() => page?.querySelector<HTMLElement>(selector)?.focus());
  function startRename(name: string) {
    deleting = false; local = ''; renaming = name;
    tick().then(() => page?.querySelector<HTMLInputElement>('.rename input')?.select());
  }
  function stopRename() { renaming = null; focus('[data-rename]'); }
  async function submitRename(id: string) {
    const value = renaming?.trim();
    if (!value) return stopRename();
    try {
      local = replyError(await bridge.renameTemplate(id, value));
    } catch (e) {
      local = errorOf(e);
    }
    chosen = id;
    await load();
    stopRename();
  }
  async function remove(id: string) {
    deleting = false;
    try {
      await bridge.deleteTemplate(id);
      local = '';
      chosen = null;
    } catch (e) {
      local = errorOf(e);
    }
    await load();
    focus('.item[aria-current=true]');
  }
</script>

{#snippet item(tp: TemplateInfo)}
  <li>
    <button class="item" class:on={shown?.key === tp.key} aria-current={shown?.key === tp.key ? 'true' : undefined} onclick={() => choose(tp.key)}>
      <b>{nameOf(tp)}</b>
      {#if !tp.personal?.error}<span>{count(tp)}</span>{/if}
    </button>
  </li>
{/snippet}

{#snippet personal()}
  <section aria-labelledby="tpl-mine">
    <h2 id="tpl-mine">{t('templates.mine')}</h2>
    {#if allMine.length}<ul>{#each mine as tp (tp.key)}{@render item(tp)}{/each}</ul>
    {:else}<p class="sub">{t('templates.mineEmpty')}</p>{/if}
  </section>
{/snippet}

<div class="page" bind:this={page}>
  <div class="list">
    {#if allMine.length}
      <label class="filter">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6" /><path d="M15 15l5 5" /></svg>
        <input type="search" bind:value={query} placeholder={t('templates.search')} aria-label={t('templates.search')} />
      </label>
      {#if !found.length}<p class="sub" role="status">{t('templates.noMatch')}</p>{/if}
    {/if}
    <!-- Les modèles personnels d'abord dès qu'il y en a : c'est d'eux qu'un installateur repart le plus souvent. -->
    {#if mine.length}{@render personal()}{/if}
    {#if builtin.length}
      <section aria-labelledby="tpl-builtin">
        <h2 id="tpl-builtin">{t('templates.builtin')}</h2>
        <ul>{#each builtin as tp (tp.key)}{@render item(tp)}{/each}</ul>
        <p class="sub">{t('templates.sub')}</p>
      </section>
    {/if}
    {#if templates.length && !allMine.length}{@render personal()}{/if}
  </div>

  <div class="panel" bind:this={panel}>
    {#if message}<p class="msg" role="alert">{message}</p>{/if}
    {#if local}<p class="msg" role="alert">{local}</p>{/if}
    {#if shown}
      {@const p = shown.personal}
      <header>
        <div class="title">
          {#if p && renaming !== null}
            <form class="rename" onsubmit={(e) => { e.preventDefault(); submitRename(shown.key); }}>
              <input aria-label={t('templates.renameLabel')} maxlength="60" bind:value={renaming} onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); stopRename(); } }} />
              <button type="submit">{t('templates.renameSave')}</button>
              <button type="button" class="quiet" onclick={stopRename}>{t('templates.cancel')}</button>
            </form>
          {:else}
            <h2>{nameOf(shown)}</h2>
            <p>{p ? (p.error ? t('templates.damaged') : count(shown)) : descOf(shown)}</p>
          {/if}
        </div>
        {#if !p?.error}
          <!-- svelte-ignore a11y_interactive_supports_focus -->
          <div class="tabs" role="tablist" aria-label={t('templates.views')} onkeydown={onarrow}>
            {#each tabs as name (name)}
              <button role="tab" id={`tpl-tab-${name}`} aria-controls="tpl-view" aria-selected={tab === name} tabindex={tab === name ? 0 : -1} class:on={tab === name} onclick={() => (wanted = name)}>{t(`templates.${name}`)}</button>
            {/each}
          </div>
          <button class="primary" data-use onclick={() => use(shown)}>{t(isExample(shown) && bridge.target === 'web' ? 'home.openExample' : 'templates.use')}</button>
        {/if}
      </header>

      {#if shown.to_verify}<div class="band"><span class="state warn"><i></i>{t('templates.toVerify')}</span></div>{/if}
      {#if p}
        <div class="band">
          {#if deleting}
            <p id="tpl-delete">{p.error ? t('templates.deleteDamaged') : t('templates.deleteConfirm', { name: p.name })}</p>
            <span class="answers"><button class="cancel" aria-describedby="tpl-delete" onclick={() => { deleting = false; focus('[data-delete]'); }}>{t('templates.cancel')}</button>
            <button class="danger" onclick={() => remove(shown.key)}>{t('templates.deleteYes')}</button></span>
          {:else}
            {#if !p.error}
              <span class="state" class:ok={!p.errors && !p.warnings} class:warn={p.errors + p.warnings > 0}><i></i>{p.errors > 0 ? t(p.errors === 1 ? 'templates.errorsOne' : 'templates.errors', { n: p.errors }) : p.warnings > 0 ? t(p.warnings === 1 ? 'templates.warningsOne' : 'templates.warnings', { n: p.warnings }) : t('templates.ready')}</span>
              <span class="own" title={t('templates.personalTitle')}>{t('templates.personal')}</span>
              <button class="quiet" data-rename onclick={() => startRename(p.name)}>{t('templates.rename')}</button>
            {/if}
            <button class="quiet" data-delete onclick={() => { renaming = null; deleting = true; focus('.cancel'); }}>{t('templates.delete')}</button>
          {/if}
        </div>
      {/if}

      {#if !p?.error}
        <!-- Ce qui défile se parcourt au clavier. -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="view" class:dots={tab === 'diagram'} id="tpl-view" role="tabpanel" aria-labelledby={`tpl-tab-${tab}`} aria-busy={!data} tabindex="0" bind:clientWidth={room.w} bind:clientHeight={room.h}>
          {#if data && tab === 'plan' && data.plan}
            <img src={picture(data.plan.svg)} alt={t('templates.planOf', { name: nameOf(shown) })} />
          {:else if data && tab === 'circuits'}
            <table>
              <thead><tr><th class="letter">{t('list.letter')}</th><th>{t('list.circuit')}</th><th class="short">{t('list.breaker')}</th><th class="cable">{t('list.cable')}</th><th>{t('list.devices')}</th></tr></thead>
              <tbody>
                {#each data.rows as row (row.circuit)}
                  <tr><th scope="row"><span class="badge">{row.letter}</span></th><td>{row.name}</td><td>{row.breaker_a} A</td><td>{row.cable}</td><td class="soft">{devices(row)}</td></tr>
                {/each}
              </tbody>
            </table>
          {:else if data && box}
            <div class="sheet" style="width:{box.w}px;height:{box.h}px"><Unifilaire scene={data.scene} symbols={data.symbols} interactive={false} {box} /></div>
          {/if}
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .page { display: grid; grid-template-columns: minmax(260px, 320px) minmax(0, 1fr); height: calc(100% - var(--gap)); margin: 0 var(--gap) var(--gap); overflow: hidden; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  .list { min-height: 0; overflow: auto; padding: 12px 10px; border-right: 1px solid var(--line); }
  section + section { margin-top: 20px; }
  .list h2 { margin: 0; padding: 4px 12px 6px; font-size: 14px; font-weight: 600; color: var(--muted); }
  .sub { margin: 0; padding: 4px 12px; font-size: 14px; color: var(--muted); }
  ul { list-style: none; margin: 0; padding: 0; }
  .item { display: block; width: 100%; min-height: 52px; padding: 8px 12px; border: 0; border-radius: var(--radius); background: transparent; text-align: left; font-weight: 400; }
  .item:hover { background: var(--hover); }
  /* Le modèle montré : un fond et un trait, jamais la couleur seule. */
  .item.on { background: var(--hover); box-shadow: inset 3px 0 0 var(--accent); }
  .item b { display: block; font-weight: 600; overflow-wrap: anywhere; }
  .item span { font-size: 14px; color: var(--muted); }
  .filter { display: flex; align-items: center; gap: 10px; height: 40px; margin: 0 2px 12px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); }
  .filter svg { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; }
  .filter input { flex: 1; min-width: 0; min-height: 0; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  .filter input:focus-visible { outline: none; box-shadow: none; }
  .filter:focus-within { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 0 0 4px var(--volt); }

  .panel { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  header { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; padding: 14px 20px; }
  .title { flex: 1 1 240px; min-width: 0; }
  .title h2 { margin: 0; font-size: 18px; font-weight: 650; letter-spacing: -0.01em; overflow-wrap: anywhere; }
  .title p { margin: 2px 0 0; font-size: 14px; color: var(--muted); }
  header button, .band button { min-height: 40px; }
  .rename { display: flex; flex-wrap: wrap; gap: 8px; }
  .rename input { flex: 1 1 200px; min-width: 0; }
  .tabs { display: inline-flex; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .tabs button { padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; }
  .tabs button:hover { color: var(--text); }
  .tabs button.on { background: var(--panel); color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .band { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; min-height: 48px; padding: 4px 20px; border-top: 1px solid var(--line); font-size: 14px; }
  .band p { flex: 1 1 260px; margin: 0; }
  .answers { display: flex; flex-wrap: wrap; gap: 8px; }
  .band .own { flex: 1 1 200px; color: var(--muted); }
  .band button { font-size: 14px; }
  .state { display: inline-flex; align-items: center; gap: 8px; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--idle-dot); }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: var(--warn-dot); }
  .danger { border-color: var(--err); background: var(--err); color: #fff; }
  .msg { flex: none; margin: 12px 20px 0; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }

  /* `contain` : le schéma défile ici et n'élargit jamais la page, même sous la liste. */
  .view { flex: 1; min-height: 0; overflow: auto; contain: inline-size; border-top: 1px solid var(--line); }
  .view:focus-visible { outline-offset: -3px; }
  .dots { background: radial-gradient(circle, #dde1e7 1px, transparent 1.2px) 0 0 / 20px 20px #fff; }
  .sheet { margin: 24px; }
  .view img { display: block; width: 100%; height: 100%; padding: 16px; object-fit: contain; }
  table { width: 100%; border-collapse: collapse; }
  th, td { padding: 8px 12px; border-bottom: 1px solid var(--line); text-align: left; vertical-align: top; }
  thead th { position: sticky; top: 0; background: var(--panel); font-size: 14px; font-weight: 600; color: var(--muted); }
  th:first-child { padding-left: 20px; }
  .letter { width: 90px; } .short { width: 120px; } .cable { width: 140px; }
  .badge { display: inline-grid; place-items: center; min-width: 28px; height: 28px; padding: 0 5px; border-radius: 8px; background: var(--fill); font-size: 14px; font-weight: 650; }
  .soft { font-size: 14px; color: var(--muted); }

  /* Peu de place : le modèle passe sous la liste, et toute la page défile. */
  @container app (max-width: 900px) {
    .page { display: block; height: auto; }
    .list { overflow: visible; border-right: 0; border-bottom: 1px solid var(--line); }
    .view { flex: none; height: 440px; }
  }
</style>
