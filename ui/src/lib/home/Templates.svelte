<script lang="ts">
  // Section « Modèles » : commencer un projet à partir d'une installation type (templates.rs), du projet d'exemple
  // ou d'un modèle personnel (« Mes modèles », docs/adr/0007-modeles-personnels.md). Chaque modèle montre la
  // miniature de son schéma, produite par le cœur. Un modèle personnel se renomme et se supprime ici ; il n'est pas
  // relu comme ceux d'Unifil, et la carte le dit, avec les points que les règles y relèvent.
  import { onMount } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge } from '../bridge';
  import type { PersonalTemplate, Reply, TemplateInfo } from '../types';
  import type { HomeActions } from '../Home.svelte';

  let { bridge, message, actions }: { bridge: CoreBridge; message: string; actions: HomeActions } = $props();

  let templates = $state<TemplateInfo[]>([]);
  let local = $state('');
  let renaming = $state<{ id: string; value: string } | null>(null);
  let deleting = $state<string | null>(null);

  async function load() {
    try {
      templates = await bridge.templates();
    } catch (e) {
      local = errorOf(e);
    }
  }
  onMount(load);

  const errorOf = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));
  const replyError = (r: Reply) => (r.ok ? '' : t('error.' + (r.error?.code ?? 'generic')));
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  const count = (tp: TemplateInfo) => t(tp.circuits === 1 ? 'templates.countOne' : 'templates.count', { c: tp.circuits, p: tp.points });
  // Recherche (13 novembre 2026) : sur le nom et la description, sans tenir compte des accents ni de la casse.
  // Un modèle ne garde ni client ni adresse (docs/adr/0007-modeles-personnels.md) : on ne cherche que ce qu'il porte.
  let query = $state('');
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const q = $derived(norm(query.trim()));
  const has = (...texts: string[]) => !q || texts.some((x) => norm(x).includes(q));
  // L'exemple (la démonstration, docs/adr/0036-projet-de-demonstration.md) a sa propre carte, en tête.
  const allBuiltin = $derived(templates.filter((x) => !x.personal && x.key !== 'example'));
  const allMine = $derived(templates.filter((x) => x.personal));
  const builtin = $derived(allBuiltin.filter((x) => has(t('template.' + x.key), t('template.' + x.key + '.desc'))));
  const mine = $derived(allMine.filter((x) => has(x.personal!.name)));
  const exampleOf = $derived(templates.find((x) => !x.personal && x.key === 'example'));
  /** La démonstration sur le web (jamais gardée), un nouveau projet tiré d'elle sur desktop. */
  const openExample = () => (bridge.target === 'web' ? actions.openDemo() : actions.create('example'));
  const house = $derived(exampleOf && has(t('templates.example'), t('templates.exampleDesc')) ? exampleOf : undefined);
  const nothing = $derived(!!q && !mine.length && !builtin.length && !house);

  function startRename(tp: TemplateInfo, p: PersonalTemplate) {
    deleting = null;
    local = '';
    renaming = { id: tp.key, value: p.name };
    queueMicrotask(() => document.querySelector<HTMLInputElement>('.tpl-rename input')?.select());
  }
  async function submitRename() {
    if (!renaming) return;
    const { id, value } = renaming;
    renaming = null;
    if (!value.trim()) return;
    try {
      local = replyError(await bridge.renameTemplate(id, value));
    } catch (e) {
      local = errorOf(e);
    }
    await load();
  }
  async function remove(id: string) {
    deleting = null;
    try {
      await bridge.deleteTemplate(id);
      local = '';
    } catch (e) {
      local = errorOf(e);
    }
    await load();
  }
</script>

<!-- L'état d'un modèle personnel : un point de couleur et un texte, comme l'état du contrôle d'un projet. -->
{#snippet status(p: PersonalTemplate)}
  {#if p.errors > 0}<span class="state warn"><i></i>{t(p.errors === 1 ? 'templates.errorsOne' : 'templates.errors', { n: p.errors })}</span>
  {:else if p.warnings > 0}<span class="state warn"><i></i>{t(p.warnings === 1 ? 'templates.warningsOne' : 'templates.warnings', { n: p.warnings })}</span>
  {:else}<span class="state ok"><i></i>{t('templates.ready')}</span>{/if}
{/snippet}

{#snippet personal()}
  <section aria-labelledby="tpl-mine">
    <h2 id="tpl-mine">{t('templates.mine')}</h2>
    {#if mine.length === 0}
      <p class="sub">{t('templates.mineEmpty')}</p>
    {:else}
      <ul class="grid">
        {#each mine as tp (tp.key)}
          {@const p = tp.personal!}
          <li class="mine">
            <button class="card" disabled={!!p.error} onclick={() => actions.createPersonal(tp.key, p.name)}>
              <span class="big">{#if tp.thumbnail}<img src={picture(tp.thumbnail)} alt="" />{/if}</span>
              {#if p.error}
                <span class="desc">{t('templates.damaged')}</span>
              {:else}
                <span class="name">{p.name}</span>
                <span class="count">{count(tp)}</span>
                {@render status(p)}
                <span class="personal" title={t('templates.personalTitle')}>{t('templates.personal')}</span>
              {/if}
            </button>
            {#if renaming?.id === tp.key}
              <form class="tools tpl-rename" onsubmit={(e) => { e.preventDefault(); submitRename(); }}>
                <input aria-label={t('templates.renameLabel')} maxlength="60" bind:value={renaming.value} onkeydown={(e) => { if (e.key === 'Escape') renaming = null; }} />
                <button type="submit" class="primary">{t('templates.renameSave')}</button>
                <button type="button" class="link" onclick={() => (renaming = null)}>{t('templates.cancel')}</button>
              </form>
            {:else if deleting === tp.key}
              <div class="tools confirm" role="alertdialog" aria-labelledby={'del-' + tp.key}>
                <p id={'del-' + tp.key}>{p.error ? t('templates.deleteDamaged') : t('templates.deleteConfirm', { name: p.name })}</p>
                <button class="danger" onclick={() => remove(tp.key)}>{t('templates.deleteYes')}</button>
                <button class="link" onclick={() => (deleting = null)}>{t('templates.cancel')}</button>
              </div>
            {:else}
              <div class="tools">
                {#if !p.error}<button class="link" onclick={() => startRename(tp, p)}>{t('templates.rename')}</button>{/if}
                <button class="link" onclick={() => { renaming = null; deleting = tp.key; }}>{t('templates.delete')}</button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/snippet}

<div class="page">
  {#if message}<p class="msg" role="alert">{message}</p>{/if}
  {#if local}<p class="msg" role="alert">{local}</p>{/if}

  <label class="filter">
    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6" /><path d="M15 15l5 5" /></svg>
    <input type="search" bind:value={query} placeholder={t('templates.search')} aria-label={t('templates.search')} />
  </label>
  {#if nothing}<p class="sub">{t('templates.noMatch')}</p>{/if}

  <!-- Les modèles personnels d'abord dès qu'il y en a : c'est d'eux qu'un installateur repart le plus souvent. -->
  {#if mine.length > 0}{@render personal()}{/if}

  {#if !q || builtin.length || house}
  <section aria-labelledby="tpl-builtin">
    <h2 id="tpl-builtin">{t('templates.builtin')}</h2>
    <p class="sub">{t('templates.sub')}</p>
    <ul class="grid">
      {#if house}
        <li>
          <button class="card" onclick={openExample}>
            <span class="big"><img src={picture(house.thumbnail)} alt="" /><span class="badge">{t('templates.example')}</span></span>
            <span class="name">{t('templates.example')}</span>
            <span class="desc">{t('templates.exampleDesc')}</span>
          </button>
        </li>
      {/if}
      {#each builtin as tp (tp.key)}
        <li>
          <button class="card" onclick={() => actions.create(tp.key)}>
            <span class="big"><img src={picture(tp.thumbnail)} alt="" /></span>
            <span class="name">{t('template.' + tp.key)}</span>
            <span class="desc">{t('template.' + tp.key + '.desc')}</span>
            <span class="count">{count(tp)}</span>
            {#if tp.to_verify}<span class="verify">{t('templates.toVerify')}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  </section>
  {/if}

  {#if mine.length === 0 && templates.length > 0 && !q}{@render personal()}{/if}
</div>

<style>
  .page { max-width: 1120px; padding: 0 32px 40px; }
  /* Le même champ que sur la page Projets. */
  .filter { display: flex; align-items: center; gap: 10px; height: 40px; max-width: 480px; margin: 0 0 20px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); transition: border-color .12s, box-shadow .12s; }
  .filter svg { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; stroke-linecap: round; }
  .filter input { flex: 1; min-width: 0; min-height: 0; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  .filter input:focus-visible { outline: none; box-shadow: none; }
  /* Un champ comme les autres : blanc, bord fin ; en écrivant, le bord passe au bleu (2 px), sans double anneau (demande de l'utilisateur, 17 novembre 2026). */
  .filter:focus-within { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 0 0 4px var(--volt); }
  section + section { margin-top: 28px; }
  h2 { display: flex; align-items: baseline; gap: 12px; margin: 0 0 4px; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .sub { color: var(--muted); max-width: 720px; margin: 0; }
  .msg { margin: 0 0 16px; background: var(--err-bg); color: var(--err); border-radius: var(--radius); padding: 10px 12px; }
  /* Une liste, jamais une grille (demande de l'utilisateur, 13 novembre 2026) : une ligne par modèle, comme les projets. */
  .grid { list-style: none; margin: 12px 0 0; padding: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .grid > li { position: relative; }
  .grid > li + li { border-top: 1px solid var(--line); }
  .card { display: grid; grid-template-columns: 72px minmax(0, 1fr) auto; column-gap: 16px; row-gap: 2px; align-items: center; width: 100%; min-height: 0; padding: 10px 16px; border: 0; border-radius: 0; background: transparent; font-weight: 400; text-align: left; transition: background-color .12s var(--ease); }
  .card:hover:not(:disabled) { background: rgba(12, 13, 16, .035); }
  .big { grid-column: 1; grid-row: 1 / span 3; position: relative; display: grid; place-items: center; width: 72px; height: 48px; border: 1px solid var(--line); border-radius: 6px; background: #fff; overflow: hidden; }
  .big img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; padding: 4px; }
  .badge { display: none; }
  .name { grid-column: 2; font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
  .desc { grid-column: 2; font-size: 13px; color: var(--muted); }
  .count { grid-column: 3; grid-row: 1; justify-self: end; font: 500 12.5px var(--mono); letter-spacing: 0; color: var(--muted); white-space: nowrap; }
  .verify { grid-column: 3; justify-self: end; max-width: 280px; font-size: 12.5px; color: #8a5a00; background: #fff4d6; padding: 2px 8px; border-radius: 6px; text-align: right; }

  /* Un modèle personnel : la carte et sa ligne d'outils dans un même cadre. */
  .mine { display: flex; flex-direction: column; }
  .state { grid-column: 3; justify-self: end; display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); white-space: nowrap; }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--idle-dot); }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: var(--warn-dot); }
  .personal { grid-column: 2; font-size: 13px; color: var(--muted); }
  /* Les outils d'un modèle personnel, sous son texte. */
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; padding: 0 16px 10px 104px; }
  .tools input { flex: 1 0 100%; min-width: 0; min-height: 32px; }
  .tools button { min-height: 32px; font-size: 13px; }
  .tools .primary, .tools .danger { padding: 0 12px; }
  .link { padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; }
  .link:hover { text-decoration: underline; }
  .confirm p { flex-basis: 100%; margin: 0 0 4px; font-size: 13px; color: var(--text-2); }
  .danger { border-color: var(--err); background: var(--err); color: #fff; }
</style>
