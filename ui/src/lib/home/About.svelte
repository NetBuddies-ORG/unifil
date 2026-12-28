<script lang="ts">
  // Section « À propos » : ce qu'est Unifil, sa version à copier pour un message d'aide, et ce qu'il faut savoir ; puis les
  // logiciels tiers, chacun avec le texte de sa licence, lus sans quitter l'application.
  import { tick } from 'svelte';
  import { longDate, reference, t } from '../i18n';
  import type { CoreBridge } from '../bridge';
  import type { View } from '../types';
  import type { Software } from '../licences';
  import { AUTHOR, AUTHOR_SITE_LABEL, BETA } from '../about';
  import SectionPage from './SectionPage.svelte';

  let { bridge, view }: { bridge: CoreBridge; view: View } = $props();

  const version = $derived([t('about.version', { version: __APP_VERSION__ }), ...(BETA ? [t('home.beta')] : []), t('target.' + bridge.target)].join(' · '));
  /** Ce qui aide à comprendre un problème : la version, puis le navigateur et le système tels qu'ils se présentent. */
  const details = $derived(`Unifil · ${version}\n${navigator.userAgent}`);
  let copied = $state<'no' | 'yes' | 'failed'>('no');
  async function copy() {
    copied = await navigator.clipboard.writeText(details).then(() => 'yes' as const, () => 'failed' as const);
  }

  // Chargés seulement quand on les ouvre.
  let all = $state.raw<Software[] | null>(null);
  let failed = $state(false);
  let reading = $state.raw<Software | null>(null);
  let query = $state('');
  let openButton = $state<HTMLButtonElement>();
  let back = $state<HTMLButtonElement>();
  let table = $state<HTMLElement>();
  const found = $derived(all?.filter((s) => `${s.name} ${s.licence}`.toLowerCase().includes(query.trim().toLowerCase())) ?? []);

  async function openAll() {
    failed = false;
    try {
      const [{ readNotices }, file] = await Promise.all([import('../licences'), import('../notices.gen.txt?raw')]);
      all = readNotices(file.default);
      await tick();
      back?.focus();
    } catch {
      failed = true;
    }
  }
  async function read(s: Software) {
    reading = s;
    await tick();
    back?.focus();
  }
  /** Un pas en arrière : du texte à la liste, sur le logiciel qu'on lisait ; de la liste à la page. */
  async function goBack() {
    const was = reading;
    if (was) reading = null; else { all = null; query = ''; }
    await tick();
    if (!was) openButton?.focus();
    else [...(table?.querySelectorAll('button') ?? [])].find((b) => b.dataset.title === was.title)?.focus();
  }
</script>

{#if all}
  <SectionPage title={reading?.name ?? t('settings.licences')} foot={reading ? '' : t('about.licencesCount', { n: all.length })}>
    {#snippet before()}<button class="back" bind:this={back} onclick={goBack}>‹ {t(reading ? 'settings.licences' : 'settings.about')}</button>{/snippet}
    {#snippet actions()}
      {#if !reading}<input type="search" bind:value={query} placeholder={t('about.licencesSearch')} aria-label={t('about.licencesSearch')} />{/if}
    {/snippet}
    {#if reading}
      <div class="scroll text">
        <p class="sub">{[reading.version, reading.licence, reading.source].filter(Boolean).join(' · ')}</p>
        {#each reading.texts as text}<pre lang="en">{text}</pre>{/each}
      </div>
    {:else}
      <div class="scroll" bind:this={table}>
        <ul>
          {#each found as s (s.title)}
            <li><button class="link" data-title={s.title} onclick={() => read(s)}>{s.name}</button><span>{s.version}</span><span>{s.licence}</span></li>
          {:else}
            <li class="none">{t('about.licencesNone')}</li>
          {/each}
        </ul>
      </div>
    {/if}
  </SectionPage>
{:else}
  <SectionPage>
    <div class="scroll">
      <div class="about">
        <div class="id">
          <svg viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7" /><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" /><circle cx="9.4" cy="10.3" r="2.6" /></svg>
          <h1>Unifil</h1>
          <p>{t('about.what')}</p>
          <p class="sub">{version}</p>
          <button onclick={copy}>{t('about.copy')}</button>
          <p class="sub" role="status">{copied === 'yes' ? t('about.copied') : copied === 'failed' ? t('about.copyFailed') : ''}</p>
          {#if copied === 'failed'}<pre class="details">{details}</pre>{/if}
        </div>
        <dl>
          <div><dt>{t('home.free')}</dt><dd>{t('about.free')}</dd></div>
          <div><dt>{t('settings.privacy')}</dt><dd>{t('about.privacy.' + bridge.target)}</dd></div>
          <div><dt>{t('settings.rules')}</dt><dd>{t('rgie.book', { book: reference(view.reference.book), version: view.reference.version, date: longDate(view.reference.date) })}.</dd></div>
          <div><dt>{t('settings.liability')}</dt><dd>{t('about.liability')}</dd></div>
          <div>
            <dt>{t('settings.licence')}</dt>
            <dd>{t('about.licence')} <button class="link" data-licences bind:this={openButton} onclick={openAll}>{t('about.licencesOpen')}</button>
              {#if failed}<p class="err" role="alert">{t('about.licencesFailed')}</p>{/if}</dd>
          </div>
          <!-- Le site s'ouvre dans le navigateur du système ; l'application n'envoie aucune requête. -->
          <div><dt>{t('settings.author')}</dt><dd>{AUTHOR} · <button class="link" onclick={() => bridge.openAuthorSite()}>{AUTHOR_SITE_LABEL}</button></dd></div>
        </dl>
      </div>
    </div>
  </SectionPage>
{/if}

<style>
  .scroll { flex: 1; min-height: 0; overflow: auto; }
  .sub { font-size: 14px; color: var(--muted); }
  .link { min-height: 40px; padding: 0; border: 0; background: none; color: var(--text); font-weight: 500; text-align: left; text-decoration: underline; text-underline-offset: 3px; overflow-wrap: anywhere; }
  .link:hover { background: none; text-decoration-thickness: 2px; }
  .err { margin: 0; color: var(--err); }

  .about { display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 64px; max-width: 1040px; margin: 0 auto; padding: clamp(28px, 9vh, 88px) 32px 40px; }
  .id { display: flex; flex-direction: column; align-items: flex-start; gap: 10px; min-width: 0; }
  .id svg { width: 88px; height: 88px; }
  .id rect { fill: var(--accent); }
  .id path { fill: none; stroke: #fff; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .id circle { fill: var(--volt); }
  h1 { margin: 10px 0 0; font-size: 40px; font-weight: 680; letter-spacing: -0.035em; line-height: 1; }
  .id p { margin: 0; text-wrap: pretty; }
  .id p:not(.sub) { font-size: 17px; line-height: 1.45; color: var(--text-2); }
  .id button { min-height: 40px; margin-top: 6px; }
  dl { margin: 0; }
  dl > div { display: grid; grid-template-columns: 130px minmax(0, 1fr); gap: 4px 16px; padding: 16px 0; border-bottom: 1px solid var(--line); }
  dl > div:first-child { padding-top: 4px; }
  dl > div:last-child { border-bottom: 0; }
  dt { font-weight: 600; }
  dd { margin: 0; line-height: 1.5; color: var(--text-2); }
  /* Un lien au milieu d'une phrase garde sa cible de 40 px sans écarter les lignes. */
  dd .link { margin: -9px 0; }

  .back { min-height: 40px; border-color: transparent; background: transparent; }
  .back:hover { background: var(--hover); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) 140px 300px; align-items: center; gap: 0 16px; min-height: 46px; padding: 2px 20px; border-bottom: 1px solid var(--line); }
  li:hover { background: var(--hover); }
  li span { min-width: 0; font-size: 14px; color: var(--muted); overflow-wrap: anywhere; }
  li.none { display: block; padding: 24px 20px; color: var(--muted); }
  .text { padding: 20px 24px 40px; }
  .text .sub { margin: 0; overflow-wrap: anywhere; user-select: text; }
  pre { max-width: 90ch; margin: 20px 0 0; font-family: var(--mono); font-size: 14px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  pre + pre { padding-top: 20px; border-top: 1px solid var(--line); }
  pre.details { margin: 0; }

  @container app (max-width: 1100px) {
    .about { grid-template-columns: minmax(0, 1fr); gap: 28px; max-width: 680px; padding-top: 32px; }
    li { grid-template-columns: minmax(0, 1fr) 100px 180px; }
  }
  @container app (max-width: 800px) {
    .scroll { flex: none; overflow: visible; }
    .about { padding: 24px 20px; }
    dl > div { grid-template-columns: minmax(0, 1fr); }
    li { grid-template-columns: auto minmax(0, 1fr); gap: 0 12px; padding-bottom: 8px; }
    li .link { grid-column: 1 / -1; }
    li span:empty { display: none; }
  }
</style>
