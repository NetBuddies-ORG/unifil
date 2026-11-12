<script lang="ts">
  // Section « Réglages » : « Ma licence » (desktop), « Mes informations » (cartouche de chaque nouveau projet),
  // taille du texte, langue, à propos. Les informations sont gardées par l'enveloppe (fichier de configuration ou
  // navigateur). La clé de licence est vérifiée par l'enveloppe, jamais ici (docs/adr/0008-licence.md).
  import { onMount } from 'svelte';
  import { t } from '../i18n';
  import { FileError, type CoreBridge } from '../bridge';
  import { emptyProfile, type LicenceInfo, type Profile, type View } from '../types';
  import { TEXT_SIZES, setTextSize, textSize } from '../prefs';

  let { bridge, view, onoffer }: { bridge: CoreBridge; view: View; onoffer: () => Promise<void> } = $props();

  let profile = $state<Profile>(emptyProfile());
  let saved = $state(false);
  let error = $state('');
  let size = $state(textSize());

  let licence = $state<LicenceInfo | null>(null);
  let key = $state('');
  let licenceNote = $state<{ ok: boolean; text: string } | null>(null);
  const day = (d: string | null) => (d ?? '').split('-').reverse().join('/');

  onMount(async () => {
    if (bridge.licence) licence = await bridge.licence().catch(() => null);
    profile = { ...emptyProfile(), ...(await bridge.getProfile()) };
  });

  async function useKey(e: SubmitEvent) {
    e.preventDefault();
    if (!bridge.setLicence || !key.trim()) return;
    try {
      licence = await bridge.setLicence(key);
      key = '';
      licenceNote = { ok: true, text: t(licence.state === 'pro' ? 'licence.saved' : 'licence.savedOld') };
      await onoffer();
    } catch (err) {
      const code = err instanceof FileError ? err.code : 'generic';
      licenceNote = { ok: false, text: t(code === 'licence_not_recognised' ? 'licence.notRecognised' : 'error.' + code) };
    }
  }
  async function removeKey() {
    if (!bridge.removeLicence) return;
    try {
      licence = await bridge.removeLicence();
      licenceNote = { ok: true, text: t('licence.removed') };
      await onoffer();
    } catch (err) {
      licenceNote = { ok: false, text: t('error.' + (err instanceof FileError ? err.code : 'generic')) };
    }
  }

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
  {#if licence}
    <section aria-labelledby="licence-title">
      <h2 id="licence-title">{t('licence.title')}</h2>
      {#if licence.state === 'pro'}
        <p class="state ok"><i></i>{t('licence.pro', { holder: licence.holder ?? '' })}</p>
        <p class="sub">{t('licence.proSub', { until: day(licence.updates_until) })}</p>
      {:else if licence.state === 'too_old'}
        <p class="state warn"><i></i>{t('licence.tooOld', { holder: licence.holder ?? '' })}</p>
        <p class="sub">{t('licence.tooOldSub', { until: day(licence.updates_until), release: day(licence.release) })}</p>
      {:else}
        <p class="state warn"><i></i>{t('licence.free')}</p>
        <p class="sub">{t('licence.freeSub')}</p>
      {/if}
      <form onsubmit={useKey} oninput={() => (licenceNote = null)}>
        <label>{t(licence.state === 'none' ? 'licence.paste' : 'licence.pasteNew')}
          <textarea bind:value={key} rows="3" spellcheck="false" autocomplete="off" placeholder="UNIFIL1-…"></textarea>
        </label>
        <div class="actions">
          <button class="primary" type="submit" disabled={!key.trim()}>{t('licence.use')}</button>
          {#if licence.state !== 'none'}<button type="button" class="link" onclick={removeKey}>{t('licence.remove')}</button>{/if}
        </div>
      </form>
      {#if licenceNote}<p class={licenceNote.ok ? 'ok' : 'err'} role={licenceNote.ok ? 'status' : 'alert'}>{licenceNote.text}</p>{/if}
    </section>
  {/if}

  <section>
    <h2>{t('settings.profile')}</h2>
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

  <section>
    <h2>{t('settings.textSize')}</h2>
    <p class="sub">{t('settings.textSizeSub')}</p>
    <div class="seg" role="radiogroup" aria-label={t('settings.textSize')}>
      {#each TEXT_SIZES as v}
        <button role="radio" aria-checked={size === v} class:on={size === v} onclick={() => resize(v)}>{v} %</button>
      {/each}
    </div>
  </section>

  <section>
    <h2>{t('settings.language')}</h2>
    <select disabled aria-label={t('settings.language')}><option>Français</option></select>
    <p class="sub">{t('settings.languageSoon')}</p>
  </section>

  <section>
    <h2>{t('settings.about')}</h2>
    <p>Unifil · {t('home.version', { v: __APP_VERSION__ })} · {t('target.' + bridge.target)}{#if bridge.target === 'desktop'} · {t(view.entitlements.watermark ? 'offer.free' : 'offer.pro')}{/if}</p>
    <p class="sub">{t('rgie.book', { book: view.reference.book, version: view.reference.version, date: view.reference.date.split('-').reverse().join('/') })}</p>
  </section>
</div>

<style>
  .page { max-width: 1040px; padding: 2px 24px 40px; }
  .page > * { max-width: 720px; }
  section { margin-top: 22px; padding: 18px 20px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  h2 { font-size: 17px; margin: 0; }
  .sub { color: var(--muted); margin: 4px 0 12px; }
  section > p { margin: 6px 0 0; }
  form { display: grid; gap: 10px; }
  label { display: grid; gap: 4px; color: var(--muted); font-size: 15px; }
  label input, label textarea { color: var(--text); }
  .address { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 10px 16px; min-width: 0; margin: 4px 0 0; padding: 0; border: 0; }
  .address legend { padding: 0 0 6px; font-size: 15px; font-weight: 500; color: var(--text); }
  .address .wide { grid-column: span 2; }
  .address label { min-width: 0; }
  .address input { width: 100%; }
  @media (max-width: 520px) { .address { grid-template-columns: 1fr; } .address .wide { grid-column: auto; } }
  textarea { font: 13px/1.5 ui-monospace, Menlo, Consolas, monospace; resize: vertical; word-break: break-all; }
  .state { display: flex; align-items: center; gap: 8px; margin: 10px 0 0; font-weight: 600; }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; }
  .state.ok, .state.warn { color: var(--text); }
  .state.ok i { background: var(--ok); }
  .state.warn i { background: #d97706; }
  .link { min-height: 0; padding: 0; border: 0; background: none; color: var(--accent); font-weight: 500; }
  .link:hover { text-decoration: underline; }
  p.ok, p.err { margin: 10px 0 0; }
  .actions { display: flex; align-items: center; gap: 12px; margin-top: 4px; }
  .ok { color: var(--ok); font-weight: 600; }
  .err { color: var(--err); font-weight: 600; }
  .seg { display: inline-flex; border: 1px solid var(--line); border-radius: var(--radius); overflow: hidden; }
  .seg button { border: 0; border-radius: 0; min-width: 76px; background: var(--panel); }
  .seg button + button { border-left: 1px solid var(--line); }
  .seg button.on { background: var(--accent); color: #fff; font-weight: 600; }
</style>
