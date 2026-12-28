<script lang="ts">
  // Section « Réglages » : une seule page. « Mes informations » (cadre de chaque nouveau projet) s'enregistre toute seule,
  // après une courte pause, en quittant la case et en quittant la page ; « Affichage » s'applique tout de suite.
  // Rien ici n'est une modification du projet (docs/adr/0005-accueil.md, « Réglages »).
  import { onDestroy, onMount } from 'svelte';
  import { loadLanguage, t } from '../i18n';
  import { pop, slidingPill } from '../motion';
  import { FileError, type CoreBridge } from '../bridge';
  import { emptyProfile, type Profile } from '../types';
  import { CONTRAST_PREFS, TEXT_SIZES, contrastPref, setContrastPref, setTextSize, textSize, type ContrastPref } from '../prefs';
  import { applyContrast } from '../theme';
  import { locale, setLanguage, type Lang } from '../locale.svelte';
  import { placeLine, readPlace } from '../place';
  import { offerKnown, offerPlace, type Localities } from '../suggest';
  import Suggest from '../Suggest.svelte';
  import SectionPage from './SectionPage.svelte';

  let { bridge }: { bridge: CoreBridge } = $props();

  /** `null` tant que rien n'est lu : une case vide ne doit pas écraser ce qui est gardé. */
  let profile = $state<Profile | null>(null);
  let localities = $state.raw<Localities>({});
  onMount(async () => {
    profile = { ...emptyProfile(), ...(await bridge.getProfile().catch(() => null)) };
    localities = (await import('../localities.gen.json')).default as Localities;
  });

  const PAUSE = 600;
  let saved = $state(false);
  let error = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  // Les écritures se suivent : une ancienne ne passe jamais après une nouvelle.
  let writing: Promise<void> = Promise.resolve();
  /** La localité en cours de frappe : elle tient dans deux champs, lus ensemble. */
  let place: string | null = null;

  function changed() {
    saved = false;
    clearTimeout(timer);
    timer = setTimeout(save, PAUSE);
  }
  function save() {
    clearTimeout(timer);
    timer = undefined;
    if (!profile) return;
    const all = { ...profile, ...(place === null ? {} : readPlace(place)) };
    const clean = Object.fromEntries(Object.entries(all).map(([k, v]) => [k, v.trim()])) as unknown as Profile;
    writing = writing.then(async () => {
      try {
        await bridge.setProfile(clean);
        error = '';
        if (timer === undefined) saved = true;
      } catch (err) {
        error = t('error.' + (err instanceof FileError ? err.code : 'generic'));
      }
    });
  }
  const flush = () => { if (timer !== undefined) save(); };
  onDestroy(flush);

  function keepPlace(line: string) {
    place = null;
    const read = readPlace(line);
    Object.assign(profile!, read);
    save();
    return placeLine(read);
  }
  function keepCountry(country: string) {
    profile!.country = country;
    save();
    return country.trim();
  }

  const language = (code: Lang) => loadLanguage(code).then(() => setLanguage(code));
  let size = $state(textSize());
  async function resize(v: number) {
    size = v;
    setTextSize(v);
    await bridge.setZoom(v / 100);
  }
  let contrast = $state<ContrastPref>(contrastPref());
  const CONTRAST_LABEL: Record<ContrastPref, string> = { auto: 'settings.contrastAuto', more: 'settings.contrastMore', normal: 'settings.contrastNormal' };
  function setContrast(v: ContrastPref) {
    contrast = v;
    setContrastPref(v);
    applyContrast();
  }
</script>

<!-- La fenêtre qui se ferme ou passe derrière : ce qui attend s'écrit. -->
<svelte:window onpagehide={flush} onblur={flush} />

{#snippet field(name: 'responsible' | 'quality' | 'vat' | 'street' | 'house', label: string, placeholder = '')}
  <label class="row"><span>{label}</span><input class="value" bind:value={profile![name]} maxlength="120" autocomplete="off" {placeholder} oninput={changed} onchange={flush} /></label>
{/snippet}

<SectionPage title={t('settings.title')}>
  {#snippet actions()}
    <span class="ok" role="status">{#if saved && !error}<span in:pop={{ y: -2, scale: 0.97, duration: 150 }}>✓ {t('settings.saved')}</span>{/if}</span>
    {#if error}<span class="err" role="alert">{error}</span>{/if}
  {/snippet}
  <div class="scroll">
    <section aria-labelledby="set-me">
      <div>
        <h2 id="set-me">{t('settings.profile')}</h2>
        <p>{t('settings.profileSub')}</p>
      </div>
      <div class="rows">
        {#if profile}
          {@render field('responsible', t('meta.responsible'))}
          {@render field('quality', t('meta.quality'))}
          {@render field('vat', t('meta.vat'), t('settings.optional'))}
          {@render field('street', t('meta.street'))}
          {@render field('house', t('meta.house'))}
          <label class="row" oninput={(e) => { place = (e.target as HTMLInputElement).value; changed(); }}>
            <span>{t('meta.place')}</span>
            <Suggest value={placeLine(profile)} label={t('meta.place')} placeholder="" offer={(typed) => offerPlace(localities, typed, locale.code, profile!.country)} onvalue={keepPlace} />
          </label>
          <label class="row">
            <span>{t('meta.country')}</span>
            <Suggest value={profile.country} label={t('meta.country')} placeholder="" offer={(typed) => offerKnown([t('meta.belgium')], typed, true)} onvalue={keepCountry} />
          </label>
        {/if}
      </div>
    </section>
    <section aria-labelledby="set-display">
      <div>
        <h2 id="set-display">{t('settings.display')}</h2>
        <p>{t('settings.displaySub')}</p>
      </div>
      <div class="rows">
        <div class="row">
          <label for="set-lang">{t('settings.language')}</label>
          <div>
            <select id="set-lang" class="value" value={locale.code} onchange={(e) => void language(e.currentTarget.value as Lang)}>
              <option value="fr" lang="fr">{t('settings.languageFr')}</option>
              <option value="nl" lang="nl">{t('settings.languageNl')}</option>
              <option value="de" disabled>{t('settings.languageDe')}</option>
            </select>
            <p>{t(locale.code === 'nl' ? 'settings.languageTest' : 'settings.languageSub')}</p>
          </div>
        </div>
        <div class="row">
          <span>{t('settings.textSize')}</span>
          <div class="seg" role="radiogroup" aria-label={t('settings.textSize')} use:slidingPill>
            {#each TEXT_SIZES as v}
              <button role="radio" aria-checked={size === v} class:on={size === v} onclick={() => resize(v)}>{v} %</button>
            {/each}
          </div>
        </div>
        <div class="row">
          <span>{t('settings.contrast')}</span>
          <div>
            <div class="seg" role="radiogroup" aria-label={t('settings.contrast')} use:slidingPill>
              {#each CONTRAST_PREFS as v}
                <button role="radio" aria-checked={contrast === v} class:on={contrast === v} onclick={() => setContrast(v)}>{t(CONTRAST_LABEL[v])}</button>
              {/each}
            </div>
            <p>{t('settings.contrastSub')}</p>
          </div>
        </div>
      </div>
    </section>
  </div>
</SectionPage>

<style>
  .scroll { flex: 1; min-height: 0; overflow: auto; padding: 4px 28px 40px; }
  section { display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 16px 24px; max-width: 920px; padding: 24px 0; }
  section + section { border-top: 1px solid var(--line); }
  h2 { margin: 8px 0 4px; font-size: 17px; font-weight: 650; letter-spacing: -0.015em; }
  p { margin: 0; font-size: 14px; line-height: 1.45; color: var(--muted); }
  .rows { display: grid; gap: 6px; min-width: 0; }
  .row { display: grid; grid-template-columns: 190px minmax(0, 1fr); align-items: center; gap: 4px 12px; min-height: 40px; }
  .row > :first-child { color: var(--muted); }
  .row p { margin: 6px 0 8px; }
  .row:has(p) { align-items: start; }
  .row:has(p) > :first-child { padding-top: 9px; }
  .rows :global(.value) { width: 100%; min-width: 0; min-height: 40px; padding: 0 10px; border-color: transparent; background: var(--hover); color: var(--text); font-weight: 500; }
  .rows :global(.value):hover { border-color: var(--line-strong); }
  .rows :global(.value):focus { background: var(--panel); border-color: var(--accent); }
  .rows :global(.value)::placeholder { color: var(--muted); font-weight: 400; opacity: 1; }
  :global([data-contrast="more"]) .rows :global(.value) { border-color: var(--line-strong); }

  .seg { display: inline-flex; flex-wrap: wrap; justify-self: start; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .seg button { min-height: 40px; padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; white-space: nowrap; }
  .seg button:hover { color: var(--text); }
  .seg button.on { color: var(--text); font-weight: 620; }
  .ok { font-size: 14px; font-weight: 560; color: var(--ok); }
  .err { min-width: 0; font-size: 14px; font-weight: 560; color: var(--err); }

  @container app (max-width: 1100px) {
    section { grid-template-columns: minmax(0, 1fr); gap: 12px; }
  }
  @container app (max-width: 800px) {
    .scroll { flex: none; overflow: visible; padding: 4px 20px 24px; }
    .row { grid-template-columns: minmax(0, 1fr); }
    .row:has(p) > :first-child { padding-top: 0; }
  }
</style>
