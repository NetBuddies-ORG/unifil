<script lang="ts">
  // Section « Réglages », en onglets comme Apprendre et RGIE : « Mes informations » (cadre de chaque nouveau projet),
  // « Affichage » (langue, taille du texte) et « À propos ». Les informations sont gardées par l'enveloppe (fichier de
  // configuration ou navigateur). Disposition décidée le 13 novembre 2026 (docs/adr/0005-accueil.md, « Réglages »).
  import { onMount } from 'svelte';
  import { reference, t } from '../i18n';
  import { FileError, type CoreBridge } from '../bridge';
  import { emptyProfile, type Profile, type View } from '../types';
  import { TEXT_SIZES, setTextSize, textSize } from '../prefs';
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
  async function resize(v: number) {
    size = v;
    setTextSize(v);
    await bridge.setZoom(v / 100);
  }
</script>

<div class="page">
  <div class="tabs" role="tablist" aria-label={t('settings.tabs')}>
    {#each TABS as name}
      <button role="tab" aria-selected={tab === name} class:on={tab === name} onclick={() => (tab = name)}>{t(TAB_LABEL[name])}</button>
    {/each}
  </div>

  {#if tab === 'profile'}
    <section>
      <p class="sub">{t('settings.profileSub')}</p>
      <form onsubmit={save} oninput={() => (saved = false)}>
        <label>{t('meta.responsible')}<input bind:value={profile.responsible} maxlength="120" /></label>
        <label>{t('meta.quality')}<input bind:value={profile.quality} maxlength="120" /></label>
        <label>{t('meta.vat')}<input bind:value={profile.vat} maxlength="120" /></label>
        <fieldset class="address">
          <legend>{t('meta.myAddress')}</legend>
          <label class="wide">{t('meta.street')}<input bind:value={profile.street} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.house')}<input bind:value={profile.house} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.postcode')}<input bind:value={profile.postcode} maxlength="120" autocomplete="off" /></label>
          <label class="wide">{t('meta.city')}<input bind:value={profile.city} maxlength="120" autocomplete="off" /></label>
          <label>{t('meta.country')}<input bind:value={profile.country} maxlength="120" autocomplete="off" /></label>
        </fieldset>
        <div class="actions">
          <button class="primary" type="submit">{t('settings.saveProfile')}</button>
          {#if saved}<span class="ok" role="status">✓ {t('settings.saved')}</span>{/if}
          {#if error}<span class="err" role="alert">{error}</span>{/if}
        </div>
      </form>
    </section>
  {:else if tab === 'display'}
    <!-- Deux réglages de l'appareil qui s'appliquent tout de suite, séparés par un filet ; aucun n'est une modification du projet. -->
    <section>
      <h2>{t('settings.language')}</h2>
      <p class="sub">{t('settings.languageSub')}</p>
      <div class="seg" role="radiogroup" aria-label={t('settings.language')}>
        {#each LANGS as code}
          <button role="radio" lang={code} aria-checked={locale.code === code} class:on={locale.code === code} onclick={() => setLanguage(code)}>{t(code === 'fr' ? 'settings.languageFr' : 'settings.languageNl')}</button>
        {/each}
      </div>
      {#if locale.code === 'nl'}<p class="note">{t('settings.languageTest')}</p>{/if}
    </section>
    <section>
      <h2>{t('settings.textSize')}</h2>
      <p class="sub">{t('settings.textSizeSub')}</p>
      <div class="seg" role="radiogroup" aria-label={t('settings.textSize')}>
        {#each TEXT_SIZES as v}
          <button role="radio" aria-checked={size === v} class:on={size === v} onclick={() => resize(v)}>{v} %</button>
        {/each}
      </div>
    </section>
  {:else if tab === 'about'}
    <section>
      <p>Unifil · {t('home.version', { v: __APP_VERSION__ })} · {t('target.' + bridge.target)}</p>
      {#if BETA}<p>{t('about.beta')}</p>{/if}
      <!-- Le site s'ouvre dans le navigateur du système ; l'application n'envoie aucune requête. -->
      <p>{t('about.author', { name: AUTHOR })} <button type="button" class="link" onclick={() => bridge.openAuthorSite()}>{AUTHOR_SITE_LABEL}</button></p>
      <p class="sub">{t('rgie.book', { book: reference(view.reference.book), version: view.reference.version, date: view.reference.date.split('-').reverse().join('/') })}</p>
    </section>
  {/if}
</div>

<style>
  .page { max-width: 960px; padding: 0 32px 40px; }
  /* Mêmes onglets qu'Apprendre et RGIE. */
  /* Onglets en bascule (docs/adr/0023-le-fil.md) : l'onglet ouvert est une pastille blanche posée sur le gris. */
  .tabs { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: rgba(12, 13, 16, .055); }
  .tabs button { min-height: 34px !important; padding: 0 14px !important; border: 0 !important; border-radius: 8px !important; background: transparent; color: var(--muted); font-size: 14px !important; font-weight: 540; }
  .tabs button:hover { background: transparent; color: var(--text); }
  .tabs button.on { background: #fff !important; color: var(--text) !important; font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .tabs button { min-height: 42px; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; color: var(--muted); font-size: 15px; padding: 0 14px; margin-bottom: -1px; }
  .tabs button.on { color: var(--accent); border-bottom-color: var(--accent); font-weight: 600; }
  /* Pas de carte : des rubriques séparées par un filet, sur une colonne lisible (docs/adr/0005-accueil.md). */
  section { max-width: 720px; padding: 20px 0; }
  section + section { border-top: 1px solid var(--line); }
  h2 { font-size: 15px; font-weight: 600; margin: 0; }
  .sub { color: var(--muted); margin: 4px 0 12px; }
  section > p { margin: 0; }
  section > p.sub { margin: 4px 0 12px; }
  .note { color: var(--muted); font-size: 13px; margin: 12px 0 0 !important; }
  form { display: grid; gap: 12px; }
  label { display: grid; gap: 4px; color: var(--muted); font-size: 15px; }
  label input { color: var(--text); }
  .address { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 12px 16px; min-width: 0; margin: 4px 0 0; padding: 0; border: 0; }
  .address legend { padding: 0 0 8px; font-size: 15px; font-weight: 500; color: var(--text); }
  .address .wide { grid-column: span 2; }
  .address label { min-width: 0; }
  .address input { width: 100%; }
  @media (max-width: 520px) { .address { grid-template-columns: 1fr; } .address .wide { grid-column: auto; } }
  .link { min-height: 0; padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; }
  .link:hover { text-decoration: underline; }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin-top: 4px; }
  .ok { color: var(--ok); font-weight: 600; }
  .err { color: var(--err); font-weight: 600; }
  .seg { display: inline-flex; flex-wrap: wrap; border: 1px solid var(--line); border-radius: var(--radius); overflow: hidden; }
  .seg button { border: 0; border-radius: 0; min-width: 76px; background: var(--panel); }
  .seg button + button { border-left: 1px solid var(--line); }
  .seg button.on { background: var(--accent); color: #fff; font-weight: 600; }
</style>
