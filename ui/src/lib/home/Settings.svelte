<script lang="ts">
  // Section « Réglages », en onglets comme Apprendre et RGIE : « Mes informations » (cadre de chaque nouveau projet),
  // « Affichage » (langue, taille du texte) et « À propos ». Les informations sont gardées par l'enveloppe (fichier de
  // configuration ou navigateur). Disposition décidée le 13 novembre 2026 (docs/adr/0005-accueil.md, « Réglages »).
  import { onMount, tick } from 'svelte';
  import { loadLanguage, reference, t } from '../i18n';
  import { pop, slidingPill } from '../motion';
  import { FileError, type CoreBridge } from '../bridge';
  import { emptyProfile, type Profile, type View } from '../types';
  import { CONTRAST_PREFS, TEXT_SIZES, contrastPref, setContrastPref, setTextSize, textSize, type ContrastPref } from '../prefs';
  import { applyContrast } from '../theme';
  import { LANGS, locale, setLanguage } from '../locale.svelte';
  import { AUTHOR, AUTHOR_SITE_LABEL, BETA } from '../about';

  type SettingsTab = 'profile' | 'display' | 'about';

  // `tab` : l'onglet ouvert à l'arrivée.
  let { bridge, view, tab = $bindable('profile') }: { bridge: CoreBridge; view: View; tab?: SettingsTab } = $props();

  const TABS: SettingsTab[] = ['profile', 'display', 'about'];
  const TAB_LABEL: Record<SettingsTab, string> = { profile: 'settings.profile', display: 'settings.display', about: 'settings.about' };

  let profile = $state<Profile>(emptyProfile());
  let saved = $state(false);
  let error = $state('');
  let size = $state(textSize());
  let contrast = $state<ContrastPref>(contrastPref());
  const CONTRAST_LABEL: Record<ContrastPref, string> = { auto: 'settings.contrastAuto', more: 'settings.contrastMore', normal: 'settings.contrastNormal' };
  function setContrast(v: ContrastPref) {
    contrast = v;
    setContrastPref(v);
    applyContrast();
  }

  onMount(async () => {
    profile = { ...emptyProfile(), ...(await bridge.getProfile()) };
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    error = '';
    try {
      await bridge.setProfile(Object.fromEntries(Object.entries(profile).map(([k, v]) => [k, v.trim()])) as unknown as Profile);
      saved = true;
    } catch (err) {
      error = t('error.' + (err instanceof FileError ? err.code : 'generic'));
    }
  }

  // Les licences des logiciels tiers (tools/notices/notices.mjs), chargées seulement quand on les ouvre.
  let licences = $state<string | null>(null);
  let licencesFailed = $state(false);
  let licencesOpen = $state<HTMLButtonElement | null>(null);
  let licencesBack = $state<HTMLButtonElement | null>(null);
  async function openLicences() {
    licencesFailed = false;
    try {
      licences = (await import('../notices.gen.txt?raw')).default;
      await tick();
      licencesBack?.focus();
    } catch {
      licencesFailed = true;
    }
  }
  async function closeLicences() {
    licences = null;
    await tick();
    licencesOpen?.focus();
  }

  async function resize(v: number) {
    size = v;
    setTextSize(v);
    await bridge.setZoom(v / 100);
  }
</script>

<div class="page">
  <div class="tabs" role="tablist" aria-label={t('settings.tabs')} use:slidingPill>
    {#each TABS as name}
      <button role="tab" aria-selected={tab === name} class:on={tab === name} onclick={() => { tab = name; licences = null; }}>{t(TAB_LABEL[name])}</button>
    {/each}
  </div>

  <!-- Une rubrique par ligne : son titre et son explication à gauche, ses réglages à droite ; un filet entre les
       rubriques, le tout sur une feuille blanche comme la liste des projets (docs/adr/0005-accueil.md, « Réglages »). Quand la page manque de place, les deux colonnes s'empilent. -->
  {#if tab === 'profile'}
    <form class="sheet" onsubmit={save} oninput={() => (saved = false)}>
      <section>
        <div class="head">
          <h2>{t('settings.identity')}</h2>
          <p class="sub">{t('settings.profileSub')}</p>
        </div>
        <div class="fields">
          <label class="full">{t('meta.responsible')}<input bind:value={profile.responsible} maxlength="120" /></label>
          <label class="half">{t('meta.quality')}<input bind:value={profile.quality} maxlength="120" /></label>
          <label class="half">{t('meta.vat')}<input bind:value={profile.vat} maxlength="120" /></label>
        </div>
      </section>
      <section>
        <div class="head">
          <h2>{t('meta.myAddress')}</h2>
          <p class="sub">{t('settings.addressSub')}</p>
        </div>
        <div class="fields">
          <label class="wide">{t('meta.street')}<input bind:value={profile.street} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.house')}<input bind:value={profile.house} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.postcode')}<input bind:value={profile.postcode} maxlength="120" autocomplete="off" /></label>
          <label class="wide">{t('meta.city')}<input bind:value={profile.city} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.country')}<input bind:value={profile.country} maxlength="120" autocomplete="off" /></label>
        </div>
      </section>
      <div class="actions">
        <button class="primary" type="submit">{t('settings.saveProfile')}</button>
        {#if saved}<span class="ok" role="status" in:pop={{ y: -2, scale: 0.97, duration: 150 }}><span class="dot" aria-hidden="true"></span>{t('settings.saved')}</span>{/if}
        {#if error}<span class="err" role="alert">{error}</span>{/if}
      </div>
    </form>
  {:else if tab === 'display'}
    <!-- Deux réglages de l'appareil qui s'appliquent tout de suite ; aucun n'est une modification du projet. -->
    <div class="sheet">
    <section>
      <div class="head">
        <h2>{t('settings.language')}</h2>
        <p class="sub">{t('settings.languageSub')}</p>
      </div>
      <div class="control">
        <div class="seg" role="radiogroup" aria-label={t('settings.language')} use:slidingPill>
          {#each LANGS as code}
            <button role="radio" lang={code} aria-checked={locale.code === code} class:on={locale.code === code} onclick={() => { void loadLanguage(code).then(() => setLanguage(code)); }}>{t(code === 'fr' ? 'settings.languageFr' : 'settings.languageNl')}</button>
          {/each}
        </div>
        {#if locale.code === 'nl'}<p class="note">{t('settings.languageTest')}</p>{/if}
      </div>
    </section>
    <section>
      <div class="head">
        <h2>{t('settings.textSize')}</h2>
        <p class="sub">{t('settings.textSizeSub')}</p>
      </div>
      <div class="control">
        <div class="seg" role="radiogroup" aria-label={t('settings.textSize')} use:slidingPill>
          {#each TEXT_SIZES as v}
            <button role="radio" aria-checked={size === v} class:on={size === v} onclick={() => resize(v)}>{v} %</button>
          {/each}
        </div>
      </div>
    </section>
    <section>
      <div class="head">
        <h2>{t('settings.contrast')}</h2>
        <p class="sub">{t('settings.contrastSub')}</p>
      </div>
      <div class="control">
        <div class="seg" role="radiogroup" aria-label={t('settings.contrast')} use:slidingPill>
          {#each CONTRAST_PREFS as v}
            <button role="radio" aria-checked={contrast === v} class:on={contrast === v} onclick={() => setContrast(v)}>{t(CONTRAST_LABEL[v])}</button>
          {/each}
        </div>
      </div>
    </section>
    </div>
  {:else if tab === 'about' && licences !== null}
    <div class="sheet licences">
      <button type="button" bind:this={licencesBack} onclick={closeLicences}>{t('about.licencesBack')}</button>
      <h2>{t('settings.licences')}</h2>
      <p class="sub">{t('about.licencesSub')}</p>
      <pre lang="en">{licences}</pre>
    </div>
  {:else if tab === 'about'}
    <dl class="sheet facts">
      <div>
        <dt>{t('settings.version')}</dt>
        <dd>Unifil {__APP_VERSION__}{#if BETA}<span class="muted"> · {t('about.beta')}</span>{/if}</dd>
      </div>
      <div>
        <dt>{t('settings.price')}</dt>
        <dd>{t('about.free')}</dd>
      </div>
      <div>
        <dt>{t('settings.edition')}</dt>
        <dd>{t('target.' + bridge.target)}</dd>
      </div>
      <div>
        <dt>{t('settings.author')}</dt>
        <!-- Le site s'ouvre dans le navigateur du système ; l'application n'envoie aucune requête. -->
        <dd>{AUTHOR} <span class="muted">·</span> <button type="button" class="link" onclick={() => bridge.openAuthorSite()}>{AUTHOR_SITE_LABEL}</button></dd>
      </div>
      <div>
        <dt>{t('settings.rules')}</dt>
        <dd>{t('rgie.book', { book: reference(view.reference.book), version: view.reference.version, date: view.reference.date.split('-').reverse().join('/') })}</dd>
      </div>
      <div>
        <dt>{t('settings.liability')}</dt>
        <dd>{t('about.liability')}</dd>
      </div>
      <div>
        <dt>{t('settings.privacy')}</dt>
        <dd>{t('about.privacy.' + bridge.target)}</dd>
      </div>
      <div>
        <dt>{t('settings.licences')}</dt>
        <dd>{t('about.licences')}
          <button type="button" class="link open" bind:this={licencesOpen} onclick={openLicences}>{t('about.licencesOpen')}</button>
          {#if licencesFailed}<p class="err" role="alert">{t('about.licencesFailed')}</p>{/if}
        </dd>
      </div>
    </dl>
  {/if}
</div>

<style>
  .page { max-width: 1000px; padding: 0 32px 48px; container-type: inline-size; }
  /* Onglets en bascule (docs/adr/0023-le-fil.md) : l'onglet ouvert est une pastille blanche posée sur le gris. Les
     choix de langue et de taille reprennent le même style, seul de l'application (`.seg`). */
  .tabs, .seg { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .tabs { margin-bottom: 8px; }
  .tabs button, .seg button { min-height: 34px; padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; }
  .tabs button:hover, .seg button:hover { background: transparent; color: var(--text); }
  .tabs button.on, .seg button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .seg button { min-width: 64px; white-space: nowrap; }

  /* La feuille : le même panneau blanc que la liste des projets, bordé d'un filet, sans ombre. */
  .sheet { display: block; margin: 16px 0 0; padding: 0 28px; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  section { display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 16px 48px; padding: 28px 0; }
  section + section { border-top: 1px solid var(--line); }
  h2 { margin: 0; font-size: 15px; font-weight: 620; letter-spacing: -0.012em; }
  .sub { margin: 4px 0 0; color: var(--muted); font-size: 13.5px; line-height: 1.5; }
  .control { display: grid; align-content: start; justify-items: start; gap: 12px; }
  .note { max-width: 440px; margin: 0; color: var(--muted); font-size: 13px; }

  form { display: block; }
  .fields { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 16px; max-width: 560px; }
  .fields label { grid-column: span 2; display: grid; gap: 6px; min-width: 0; color: var(--text-2); font-size: 13px; font-weight: 540; }
  .fields .wide { grid-column: span 4; }
  .fields .half { grid-column: span 3; }
  .fields .full { grid-column: 1 / -1; }
  .fields input { width: 100%; color: var(--text); font-size: 15px; font-weight: 400; }
  /* L'action se pose sous les champs, alignée sur leur colonne. */
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 16px; padding: 20px 0 24px 288px; border-top: 1px solid var(--line); }
  .ok { display: inline-flex; align-items: center; gap: 8px; color: var(--ok); font-size: 14px; font-weight: 560; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: currentColor; }
  .err { color: var(--err); font-size: 14px; font-weight: 560; }

  /* À propos : une liste de faits, une ligne par fait. */
  .facts { padding-top: 4px; padding-bottom: 4px; }
  .facts > div { display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 4px 48px; padding: 14px 0; }
  .facts > div + div { border-top: 1px solid var(--line); }
  dt { color: var(--muted); font-size: 14px; }
  dd { margin: 0; font-size: 15px; }
  dd { max-width: 62ch; line-height: 1.5; }
  .link.open { display: block; min-height: 40px; }
  .licences { padding-top: 20px; padding-bottom: 28px; }
  .licences h2 { margin-top: 20px; }
  .licences pre { margin: 20px 0 0; font-family: var(--mono); font-size: 13px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .muted { color: var(--muted); }
  .link { min-height: 0; padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; text-decoration: underline; text-decoration-color: var(--line-strong); text-underline-offset: 3px; }
  .link:hover { background: none; text-decoration-color: currentColor; }

  /* Selon la place de la page, pas de l'écran : le texte agrandi (jusqu'à 200 %) la réduit autant qu'une fenêtre étroite. */
  @container (max-width: 700px) {
    section, .facts > div { grid-template-columns: 1fr; }
    .actions { padding-left: 0; }
    .sheet { padding: 0 20px; }
  }
  @container (max-width: 480px) {
    .fields label, .fields .wide, .fields .half { grid-column: 1 / -1; }
  }
</style>
