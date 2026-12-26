<script lang="ts">
  // Section « Corbeille » de l'accueil (docs/adr/0034-corbeille-des-projets.md) : les projets supprimés, gardés
  // 30 jours, en tableau. Des cases à cocher pour en restaurer ou en effacer plusieurs ; effacer pour de bon demande
  // une confirmation dans la barre du bas, seule suppression sans retour.
  import { onMount, tick } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge, type Trashed } from '../bridge';
  import type { HomeActions } from '../Home.svelte';
  import BulkBar from './BulkBar.svelte';

  let { bridge, actions, onprojects }: { bridge: CoreBridge; actions: HomeActions; onprojects: () => void } = $props();

  const DAYS = 30;
  /** En dessous, le délai est mis en avant. */
  const SOON = 7;
  let items = $state.raw<Trashed[] | null>(null);
  let error = $state('');
  let notice = $state('');
  let busy = $state(false);
  let picked = $state.raw<ReadonlySet<string>>(new Set());
  /** Ce dont on confirme l'effacement : les projets choisis, ou toute la corbeille. */
  let confirming = $state<'picked' | 'all' | null>(null);
  let page = $state<HTMLElement | null>(null);

  const locale = $derived(t('app.locale'));
  const picture = (svg: string) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  const title = (x: Trashed) => x.address || x.name || t('home.untitled');
  const sub = (x: Trashed) => [x.client, x.folder].filter(Boolean).join(' · ');
  const left = (x: Trashed) => Math.max(1, Math.ceil(DAYS - (Date.now() / 1000 - x.deleted) / 86_400));
  const when = (x: Trashed) => new Date(x.deleted * 1000).toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric' });
  const chosen = $derived((items ?? []).filter((x) => picked.has(x.id)));
  const all = $derived(!!items?.length && chosen.length === items.length);
  const question = $derived.by(() => {
    if (confirming === 'all') return items?.length === 1 ? t('trash.emptyConfirmOne') : t('trash.emptyConfirm', { n: items?.length ?? 0 });
    if (confirming === 'picked') return chosen.length === 1 ? t('trash.purgeConfirm', { name: title(chosen[0]) }) : t('trash.purgeConfirmN', { n: chosen.length });
    return '';
  });

  const reason = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));
  async function load() {
    try {
      items = await bridge.trash();
    } catch (e) {
      items = [];
      error = reason(e);
    }
  }
  onMount(load);

  function toggle(id: string) {
    const next = new Set(picked);
    if (!next.delete(id)) next.add(id);
    picked = next;
    confirming = null;
  }
  const focus = (selector: string) => tick().then(() => page?.querySelector<HTMLElement>(selector)?.focus());
  /** Pose la question ; le clavier va sur « Annuler », la réponse sans danger. */
  function ask(what: 'picked' | 'all') { confirming = what; notice = ''; focus('.cancel'); }
  function clear() { picked = new Set(); confirming = null; }

  /** Un projet après l'autre ; au premier refus on s'arrête et on le dit, le reste demeure dans la corbeille. */
  async function each(list: Trashed[], action: (x: Trashed) => Promise<unknown>): Promise<number> {
    busy = true;
    error = '';
    notice = '';
    let done = 0;
    try {
      for (const x of list) { await action(x); done += 1; }
    } catch (e) {
      error = reason(e);
    }
    clear();
    await load();
    busy = false;
    focus(items?.length ? '.head input' : '.void button');
    return done;
  }
  async function restore(list: Trashed[]) {
    const done = await each(list, (x) => bridge.restoreTrash(x.id));
    if (!done) return;
    await actions.refresh();
    notice = done === 1 ? t('trash.restored', { name: title(list[0]) }) : t('trash.restoredN', { n: done });
  }
  const purge = () => (confirming === 'all' ? each([items![0]], () => bridge.purgeTrash(null)) : each(chosen, (x) => bridge.purgeTrash(x.id)));

  function onkey(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.defaultPrevented || busy) return;
    if (confirming) confirming = null; else if (picked.size) clear();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="page" bind:this={page}>
  {#if error}<p class="msg" role="alert">{error}</p>{/if}
  {#if notice}<p class="ok" role="status">{notice}</p>{/if}

  {#if items && items.length === 0}
    <div class="void">
      <!-- Un projet sorti de la prise, au repos : le dessin ne bouge pas (docs/03-architecture.md, processeur au repos). -->
      <svg viewBox="0 0 260 150" aria-hidden="true"><path class="ground" d="M20 140H240" /><path d="M130 0V44M124 72V82M136 72V82" /><path class="body" d="M118 44H142V60A12 12 0 0 1 118 60Z" /><rect class="body" x="98" y="100" width="64" height="40" rx="10" /><circle cx="121" cy="120" r="3.4" /><circle cx="139" cy="120" r="3.4" /></svg>
      <h2>{t('trash.empty')}</h2>
      <p>{t('trash.emptyHint', { days: DAYS })}</p>
      <button onclick={onprojects}>{t('trash.toProjects')}</button>
    </div>
  {:else if items}
    <div class="intro">
      <p>{t('trash.intro', { days: DAYS })}</p>
      <button disabled={busy} onclick={() => ask('all')}>{t('trash.emptyAll')}</button>
    </div>
    <table>
      <thead>
        <tr class="head">
          <th class="tick" scope="col"><label><input type="checkbox" aria-label={t('bulk.all')} checked={all} indeterminate={chosen.length > 0 && !all} disabled={busy} onchange={() => { picked = all ? new Set() : new Set(items!.map((x) => x.id)); confirming = null; }} /></label></th>
          <th scope="col">{t('trash.colProject')}</th>
          <th class="date" scope="col">{t('trash.colDeleted')}</th>
          <th class="left" scope="col">{t('trash.colLeft')}</th>
          <th class="act"><span class="hidden">{t('trash.restore')}</span></th>
        </tr>
      </thead>
      <tbody>
        {#each items as x (x.id)}
          <tr class:on={picked.has(x.id)}>
            <td class="tick"><label><input type="checkbox" aria-label={t('bulk.pick', { name: title(x) })} checked={picked.has(x.id)} disabled={busy} onchange={() => toggle(x.id)} /></label></td>
            <th scope="row">
              <div class="project">
                <span class="thumb">{#if x.thumbnail}<img src={picture(x.thumbnail)} alt="" />{/if}</span>
                <span class="who">
                  <span class="title">{title(x)}</span>
                  {#if sub(x)}<span class="desc">{sub(x)}</span>{/if}
                  <span class="desc narrow">{t('trash.deleted', { date: when(x) })}</span>
                </span>
              </div>
            </th>
            <td class="date">{when(x)}</td>
            <td class="left" class:soon={left(x) < SOON}>{t(left(x) > 1 ? 'trash.days' : 'trash.day', { n: left(x) })}</td>
            <td class="act"><button disabled={busy} onclick={() => restore([x])}>{t('trash.restore')}</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if chosen.length || confirming}
      <BulkBar label={t(chosen.length === 1 ? 'bulk.one' : 'bulk.many', { n: chosen.length })} {question} onclear={() => { clear(); focus('.head input'); }}>
        {#if confirming}
          <button class="danger" disabled={busy} onclick={purge}>{t('trash.purgeYes')}</button>
          <button class="cancel" disabled={busy} onclick={() => { confirming = null; focus('.head input'); }}>{t('action.cancel')}</button>
        {:else}
          <button disabled={busy} onclick={() => restore(chosen)}>{t('trash.restore')}</button>
          <button disabled={busy} onclick={() => ask('picked')}>{t('trash.purge')}</button>
        {/if}
      </BulkBar>
    {/if}
  {/if}
</div>

<style>
  .page { min-height: 100%; display: flex; flex-direction: column; padding: 0 32px 40px; container-type: inline-size; }
  .msg { margin: 0 0 16px; background: var(--err-bg); color: var(--err); border-radius: var(--radius); padding: 10px 12px; }
  .ok { margin: 0 0 16px; color: var(--text-2); }
  .intro { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 24px; margin-bottom: 12px; }
  .intro p { flex: 1 1 320px; max-width: 720px; margin: 0; color: var(--muted); }

  table { width: 100%; border-collapse: collapse; table-layout: fixed; }
  thead th { height: 40px; font-size: 14px; font-weight: 500; color: var(--muted); }
  th, td { padding: 0 12px; border-bottom: 1px solid var(--line); text-align: left; font-weight: 400; }
  tbody th, tbody td { height: 68px; }
  tbody tr:hover { background: var(--hover); }
  tbody tr.on { background: var(--accent-bg); }
  .tick { width: 48px; padding: 0; }
  /* Toute la zone de 40 px coche, pas seulement le carré. */
  .tick label { display: grid; place-items: center; width: 40px; height: 40px; cursor: pointer; }
  .tick input { width: 18px; height: 18px; min-height: 0; margin: 0; accent-color: var(--accent); }
  .date { width: 170px; }
  .left { width: 130px; }
  .act { width: 130px; text-align: right; }
  .soon { font-weight: 600; color: var(--warn); }
  .project { display: flex; align-items: center; gap: 14px; padding: 8px 0; min-width: 0; }
  .thumb { flex: none; display: block; width: 64px; height: 44px; border: 1px solid var(--line); border-radius: 6px; background: #fff; overflow: hidden; }
  .thumb img { width: 100%; height: 100%; object-fit: contain; padding: 3px; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .title { font-weight: 600; overflow-wrap: anywhere; }
  .desc { font-size: 14px; color: var(--muted); overflow-wrap: anywhere; }
  .narrow { display: none; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  @container (max-width: 760px) {
    td.date, th.date { display: none; }
    .narrow { display: inline; }
    .left { width: 100px; }
  }
  @container (max-width: 520px) { .thumb { display: none; } .act { padding: 0; } }

  .void { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 24px 0; text-align: center; }
  .void svg { width: 260px; max-width: 100%; height: 150px; margin-bottom: 8px; fill: none; stroke: var(--text); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .void .ground { stroke: var(--line-strong); }
  .void .body { fill: var(--panel); }
  .void circle { fill: var(--text); stroke: none; }
  .void h2 { margin: 0; font-size: 18px; font-weight: 650; }
  .void p { margin: 0 0 8px; color: var(--muted); }
</style>
