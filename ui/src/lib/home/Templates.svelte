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

  let { bridge, canNew, message, actions }: { bridge: CoreBridge; canNew: boolean; message: string; actions: HomeActions } = $props();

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
  const builtin = $derived(templates.filter((x) => !x.personal));
  const mine = $derived(templates.filter((x) => x.personal));
  const house = $derived(builtin.find((x) => x.key === 'house'));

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
            <button class="card" disabled={!canNew || !!p.error} onclick={() => actions.createPersonal(tp.key, p.name)}>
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
  {#if !canNew}<p class="note">{t('home.webNewHint')}</p>{/if}
  {#if message}<p class="msg" role="alert">{message}</p>{/if}
  {#if local}<p class="msg" role="alert">{local}</p>{/if}

  <!-- Les modèles personnels d'abord dès qu'il y en a : c'est d'eux qu'un installateur repart le plus souvent. -->
  {#if mine.length > 0}{@render personal()}{/if}

  <section aria-labelledby="tpl-builtin">
    <h2 id="tpl-builtin">{t('templates.builtin')}</h2>
    <p class="sub">{t('templates.sub')}</p>
    <ul class="grid">
      {#if house}
        <li>
          <button class="card" disabled={!canNew} onclick={() => actions.create('example')}>
            <span class="big"><img src={picture(house.thumbnail)} alt="" /><span class="badge">{t('templates.example')}</span></span>
            <span class="name">{t('templates.example')}</span>
            <span class="desc">{t('templates.exampleDesc')}</span>
          </button>
        </li>
      {/if}
      {#each builtin as tp (tp.key)}
        <li>
          <button class="card" disabled={!canNew} onclick={() => actions.create(tp.key)}>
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

  {#if mine.length === 0 && templates.length > 0}{@render personal()}{/if}
</div>

<style>
  .page { max-width: 1120px; padding: 20px 24px 40px; }
  section + section { margin-top: 32px; padding-top: 20px; border-top: 1px solid var(--line); }
  h2 { display: flex; align-items: baseline; gap: 12px; margin: 0 0 4px; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .sub { color: var(--muted); max-width: 720px; margin: 0; }
  .note { color: var(--muted); margin: 0 0 16px; }
  .msg { margin: 0 0 16px; background: var(--err-bg); color: var(--err); border-radius: var(--radius); padding: 10px 12px; }
  .grid { list-style: none; margin: 16px 0 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 16px; }
  .card { display: flex; flex-direction: column; align-items: stretch; gap: 4px; width: 100%; height: 100%; padding: 0 0 14px; text-align: left; border-radius: var(--radius); overflow: hidden; background: var(--panel); }
  .card > :not(.big) { padding: 0 14px; }
  .card:hover:not(:disabled) { border-color: var(--accent); box-shadow: 0 6px 20px rgba(17, 24, 39, .08); }
  .card:hover:not(:disabled) .name { color: var(--accent); }
  .big { position: relative; display: grid; place-items: center; aspect-ratio: 16 / 10; margin-bottom: 10px; background: #fff; border-bottom: 1px solid var(--line); }
  .big img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; padding: 10px; }
  .badge { position: absolute; top: 8px; left: 8px; font-size: 12px; font-weight: 600; padding: 2px 8px; border-radius: var(--radius); background: var(--accent); color: #fff; }
  .name { font-size: 16px; font-weight: 600; overflow-wrap: anywhere; }
  .desc { font-size: 15px; color: var(--muted); }
  .count { font-size: 14px; color: var(--text); opacity: .75; margin-top: 4px; }
  .verify { font-size: 13px; color: #8a5a00; background: #fff4d6; margin: 6px 14px 0 !important; padding: 6px 8px !important; border-radius: 6px; }

  /* Un modèle personnel : la carte et sa ligne d'outils dans un même cadre. */
  .mine { display: flex; flex-direction: column; border: 1px solid var(--line); border-radius: var(--radius); overflow: hidden; background: var(--panel); }
  .mine:has(.card:hover:not(:disabled)) { border-color: var(--accent); }
  .mine .card { flex: 1; border: 0; border-radius: 0; box-shadow: none !important; }
  .state { display: inline-flex; align-items: center; gap: 8px; margin-top: 4px; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: #9aa3af; }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: #d97706; }
  .personal { font-size: 13px; color: var(--muted); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; padding: 8px 14px; border-top: 1px solid var(--line); }
  .tools input { flex: 1 0 100%; min-width: 0; min-height: 32px; }
  .tools button { min-height: 32px; font-size: 13px; }
  .tools .primary, .tools .danger { padding: 0 12px; }
  .link { padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; }
  .link:hover { text-decoration: underline; }
  .confirm p { flex-basis: 100%; margin: 0 0 4px; font-size: 13px; color: var(--text-2); }
  .danger { border-color: var(--err); background: var(--err); color: #fff; }
</style>
