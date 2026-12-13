<script lang="ts">
  // Section « Corbeille » de l'accueil (docs/adr/0034-corbeille-des-projets.md) : les projets supprimés, gardés
  // 30 jours. Restaurer les remet à leur place ; effacer pour de bon demande une confirmation dans la ligne, seule
  // suppression sans retour.
  import { onMount } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge, type Trashed } from '../bridge';
  import type { HomeActions } from '../Home.svelte';

  let { bridge, canNew, actions }: { bridge: CoreBridge; canNew: boolean; actions: HomeActions } = $props();

  const DAYS = 30;
  let items = $state<Trashed[] | null>(null);
  let error = $state('');
  let notice = $state('');
  /** Le projet dont on confirme l'effacement, ou `'all'` pour vider la corbeille. */
  let confirming = $state<string | null>(null);

  const web = $derived(bridge.target === 'web');
  const locale = $derived(t('app.locale'));
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  const title = (x: Trashed) => x.address || x.name || t('home.untitled');
  const sub = (x: Trashed) => [x.client, x.folder].filter(Boolean).join(' · ');
  const left = (x: Trashed) => Math.max(1, Math.ceil(DAYS - (Date.now() / 1000 - x.deleted) / 86_400));
  const when = (x: Trashed) => new Date(x.deleted * 1000).toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric' });

  async function load() {
    try {
      items = await bridge.trash();
    } catch (e) {
      items = [];
      error = t('error.' + (e instanceof FileError ? e.code : 'generic'));
    }
  }
  onMount(load);

  async function run(action: () => Promise<void>) {
    error = '';
    notice = '';
    try {
      await action();
    } catch (e) {
      error = t('error.' + (e instanceof FileError ? e.code : 'generic'));
    }
    confirming = null;
    await load();
  }
  const restore = (x: Trashed) => run(async () => {
    const project = await bridge.restoreTrash(x.id);
    if (project) actions.adopt(project);
    await actions.refresh();
    notice = t(web ? 'trash.restoredWeb' : 'trash.restored', { name: title(x) });
  });
  const purge = (id: string | null) => run(() => bridge.purgeTrash(id));
</script>

<div class="page">
  <p class="sub">{t('trash.intro', { days: DAYS })}</p>
  {#if error}<p class="msg" role="alert">{error}</p>{/if}
  {#if notice}<p class="ok" role="status">{notice}</p>{/if}

  {#if items && items.length === 0}
    <p class="empty">{t('trash.empty')}</p>
  {:else if items}
    <ul class="list">
      {#each items as x (x.id)}
        <li>
          <div class="row">
            <span class="thumb">{#if x.thumbnail}<img src={picture(x.thumbnail)} alt="" />{/if}</span>
            <span class="who">
              <span class="title">{title(x)}</span>
              {#if sub(x)}<span class="desc">{sub(x)}</span>{/if}
            </span>
            <span class="date">{t('trash.deleted', { date: when(x) })}<br /><span class="muted">{t(left(x) > 1 ? 'trash.leftN' : 'trash.left', { n: left(x) })}</span></span>
          </div>
          {#if confirming === x.id}
            <div class="tools confirm" role="alertdialog" aria-labelledby={'purge-' + x.id}>
              <p id={'purge-' + x.id}>{t('trash.purgeConfirm', { name: title(x) })}</p>
              <button class="danger" onclick={() => purge(x.id)}>{t('trash.purgeYes')}</button>
              <button class="link" onclick={() => (confirming = null)}>{t('action.cancel')}</button>
            </div>
          {:else}
            <div class="tools">
              <!-- Web : un seul projet dans le navigateur ; on ne remplace pas un travail qui n'est pas téléchargé. -->
              <button class="quiet" disabled={web && !canNew} title={web && !canNew ? t('home.webNewHint') : undefined} onclick={() => restore(x)}>{t('trash.restore')}</button>
              <button class="link" onclick={() => (confirming = x.id)}>{t('trash.purge')}</button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {#if confirming === 'all'}
      <div class="tools confirm end" role="alertdialog" aria-labelledby="purge-all">
        <p id="purge-all">{t(items.length === 1 ? 'trash.emptyConfirmOne' : 'trash.emptyConfirm', { n: items.length })}</p>
        <button class="danger" onclick={() => purge(null)}>{t('trash.emptyYes')}</button>
        <button class="link" onclick={() => (confirming = null)}>{t('action.cancel')}</button>
      </div>
    {:else}
      <p class="end"><button class="link" onclick={() => (confirming = 'all')}>{t('trash.emptyAll')}</button></p>
    {/if}
  {/if}
</div>

<style>
  .page { max-width: 1120px; padding: 0 32px 40px; }
  .sub { color: var(--muted); max-width: 720px; margin: 0 0 16px; }
  .msg { margin: 0 0 16px; background: var(--err-bg); color: var(--err); border-radius: var(--radius); padding: 10px 12px; }
  .ok { margin: 0 0 16px; color: var(--text-2); }
  .empty { color: var(--muted); margin: 24px 0; }
  /* Une liste, jamais une grille, comme les projets et les modèles. */
  .list { list-style: none; margin: 0; padding: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  .list > li + li { border-top: 1px solid var(--line); }
  .row { display: grid; grid-template-columns: 72px minmax(0, 1fr) auto; column-gap: 16px; align-items: center; padding: 10px 16px 4px; }
  .thumb { position: relative; display: block; width: 72px; height: 48px; border: 1px solid var(--line); border-radius: 6px; background: #fff; overflow: hidden; }
  .thumb img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; padding: 4px; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .title { font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
  .desc { font-size: 13px; color: var(--muted); overflow-wrap: anywhere; }
  .date { font-size: 13px; color: var(--text-2); text-align: right; white-space: nowrap; }
  .muted { color: var(--muted); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; padding: 0 16px 10px 104px; }
  .tools button { min-height: 32px; font-size: 13px; }
  .tools .danger { padding: 0 12px; }
  .link { padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; }
  .link:hover { text-decoration: underline; }
  .confirm p { flex-basis: 100%; margin: 0 0 4px; font-size: 13px; color: var(--text-2); }
  .danger { border-color: var(--err); background: var(--err); color: #fff; }
  .end { margin: 12px 0 0; padding: 0; }
  .confirm.end { padding: 0; }
</style>
