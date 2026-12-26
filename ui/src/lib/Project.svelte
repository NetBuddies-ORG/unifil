<script lang="ts">
  // Étape « Projet » : les mentions du cadre imprimé en bas de chaque feuille (RGIE 3.1.2.1 a), sur une seule page.
  // Chaque valeur se modifie sur place (maquette retenue du lot 2, 24 décembre 2026) ; le fichier et le modèle sont
  // dans un volet, au pied de la page.
  import { onDestroy, onMount, tick } from 'svelte';
  import { t } from './i18n';
  import { FileError, type Recent } from './bridge';
  import { shrink } from './picture';
  import { locale } from './locale.svelte';
  import { placeLine, readPlace } from './place';
  import Suggest from './Suggest.svelte';
  import { NOTHING, nextNumber, offerKnown, offerPlace, streetOf, type Localities, type Offer } from './suggest';
  import type { Command, Meta, Profile } from './types';

  let { meta, address, run, missing, recents, getProfile, fileOpen = $bindable(false), onnext, target, fileName, message, demo = false, onsavecopy, ondownload, onsavetemplate, onlogo, picture, scrollY = 0, onscroll }: {
    meta: Meta;
    /** L'adresse sur une ligne, composée par le cœur (`View.address`). */
    address: string;
    run: (command: Command) => void;
    /** Les mentions obligatoires qui manquent, comptées par la vérification (une adresse incomplète compte une fois). */
    missing: number;
    /** Les projets de l'accueil : leurs rues, leurs clients et le dernier numéro sont proposés à la frappe. */
    recents: Recent[];
    /** « Mes informations », gardées sur l'appareil. */
    getProfile: () => Promise<Profile>;
    /** Le volet « Fichier et modèle » est ouvert ; le nom du projet, dans la barre du haut, l'ouvre aussi. */
    fileOpen?: boolean;
    onnext: () => void;
    target: 'desktop' | 'web';
    fileName: string | null;
    message: string;
    /** Projet de démonstration (web) : ni fichier ni modèle. */
    demo?: boolean;
    onsavecopy: () => void;
    /** Web : télécharge le fichier du projet. */
    ondownload: () => void;
    /** Garde l'installation comme modèle personnel ; `text` : le refus traduit, vide si tout va bien. */
    onsavetemplate: (name: string) => Promise<{ ok: boolean; text: string }>;
    /** Définit ou retire le logo d'entreprise du cartouche (JPEG base64, ou `null` pour retirer). */
    onlogo: (data: string | null) => Promise<void>;
    picture: (key: string) => Promise<string>;
    scrollY?: number;
    onscroll?: (y: number) => void;
  } = $props();
  function rememberScroll(node: HTMLElement) {
    if (scrollY > 0) requestAnimationFrame(() => { node.scrollTop = scrollY; });
    const save = () => onscroll?.(node.scrollTop);
    node.addEventListener('scroll', save, { passive: true });
    return { destroy: () => { save(); node.removeEventListener('scroll', save); } };
  }

  // Nom proposé : celui du fichier, sinon l'adresse, sinon « Mon modèle ». L'utilisateur le change avant d'enregistrer.
  let templateName = $state('');
  let templateDone = $state('');
  let templateError = $state('');
  let templateBusy = $state(false);
  const suggested = $derived(fileName || address || t('project.templateDefault'));
  async function saveTemplate(e: SubmitEvent) {
    e.preventDefault();
    if (templateBusy) return;
    templateBusy = true;
    const name = (templateName.trim() || suggested).trim();
    const result = await onsavetemplate(name);
    templateBusy = false;
    templateDone = result.ok ? t('project.templateSaved', { name }) : '';
    templateError = result.ok ? '' : result.text;
  }

  type Field = Exclude<keyof Meta, 'a3' | 'milliamps' | 'logo' | 'dossier_boards' | 'dossier_labels' | 'dossier_split_lights' | 'dossier_pictures'>;
  let logoUrl = $state('');
  let logoError = $state('');
  let logoBusy = $state(false);
  let logoInput = $state<HTMLInputElement>();
  $effect(() => {
    const key = meta.logo?.picture ?? '';
    if (!key) { logoUrl = ''; return; }
    let live = true;
    picture(key).then((url) => { if (live) logoUrl = url; });
    return () => { live = false; };
  });
  async function pickLogo(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    logoError = ''; logoBusy = true;
    try {
      const data = await shrink(file, 600);
      await onlogo(data);
    } catch (err) {
      logoError = t('error.' + (err instanceof FileError ? err.code : 'picture_not_supported'));
    } finally {
      logoBusy = false;
    }
  }
  // Les cases du client restent repliées tant qu'il habite à l'adresse de l'installation : vides = même adresse.
  const CLIENT = ['client_street', 'client_house', 'client_postcode', 'client_city', 'client_country'] as const;
  const clientFilled = $derived(CLIENT.some((f) => meta[f] !== ''));
  let clientOpened = $state(false);
  const clientOther = $derived(clientFilled || clientOpened);
  function toggleClient(e: Event) {
    clientOpened = (e.currentTarget as HTMLInputElement).checked;
    if (!clientOpened && clientFilled) run({ type: 'clear_client_address' });
  }
  type Prefix = '' | 'client_' | 'responsible_';
  const set = (field: Field) => (e: Event) => {
    const input = e.currentTarget as HTMLInputElement;
    run({ type: 'set_meta', field, value: input.value });
  };
  const placeOf = (p: Prefix) => placeLine({ postcode: meta[`${p}postcode`], city: meta[`${p}city`] });
  /** Une case, deux champs : une seule étape à annuler. */
  const setPlace = (p: Prefix) => (text: string) => {
    const { postcode, city } = readPlace(text);
    run({ type: 'set_meta_fields', values: [{ field: `${p}postcode`, value: postcode }, { field: `${p}city`, value: city }] });
    return placeLine({ postcode, city });
  };

  /** « Mes informations », lues à l'ouverture de l'étape. */
  let profile = $state.raw<Profile | null>(null);
  onMount(async () => { profile = await getProfile().catch(() => null); });

  // Les suggestions (docs/adr/0056-localites-belges.md) : proposées, jamais écrites d'office.
  let localities = $state.raw<Localities>({});
  onMount(async () => { localities = (await import('./localities.gen.json')).default as Localities; });
  const newest = $derived([...recents].sort((a, b) => (b.modified ?? 0) - (a.modified ?? 0)));
  const streets = $derived([profile?.street ?? '', ...newest.map((r) => streetOf(r.address))]);
  const next = $derived(nextNumber(newest.find((r) => r.number)?.number ?? ''));
  /** Ce que propose une case ; `null` : une case ordinaire. */
  function offerFor(name: Field): ((typed: string) => Offer) | null {
    if (name.endsWith('street')) return (typed) => offerKnown(streets, typed);
    if (name.endsWith('country')) return (typed) => offerKnown([t('meta.belgium')], typed, true);
    if (name === 'client') return (typed) => offerKnown(newest.map((r) => r.client), typed);
    if (name === 'responsible') return (typed) => offerKnown([profile?.responsible ?? ''], typed, true);
    if (name === 'quality') return (typed) => offerKnown([profile?.quality ?? ''], typed, true);
    if (name === 'number') return (typed) => (typed ? NOTHING : offerKnown([next], '', true));
    return null;
  }

  /** « Reprendre mes informations » : proposé quand elles existent et que le responsable écrit ici est différent. */
  const mine = $derived.by(() => {
    if (!profile) return [];
    const p = profile;
    const of = (field: Field, value: string) => ({ field, value: value ?? '' });
    return [of('responsible', p.responsible), of('quality', p.quality), of('vat', p.vat), of('responsible_street', p.street), of('responsible_house', p.house),
      of('responsible_postcode', p.postcode), of('responsible_city', p.city), of('responsible_country', p.country)];
  });
  const offerMine = $derived(mine.some((v) => v.value.trim()) && mine.some((v) => v.value.trim() !== meta[v.field]));

  /** Entrée valide la valeur et passe à la suivante ; après la dernière, à « Continuer ». */
  function onenter(e: KeyboardEvent) {
    const from = e.target as HTMLInputElement;
    if (e.key !== 'Enter' || e.isComposing || !from.matches('input.value')) return;
    e.preventDefault();
    const inputs = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLInputElement>('input.value')];
    (inputs[inputs.indexOf(from) + 1] ?? nextButton)?.focus();
  }
  let nextButton = $state<HTMLButtonElement>();

  const heading = $derived([meta.street, meta.house].filter(Boolean).join(' ') || t('file.new'));

  // Le volet « Fichier et modèle » : Échap ou un clic à côté le ferme.
  let sheet = $state<HTMLElement>();
  let fileButton = $state<HTMLButtonElement>();
  $effect(() => { if (fileOpen) tick().then(() => sheet?.focus()); });
  onDestroy(() => { fileOpen = false; });
  function closeFile() { fileOpen = false; fileButton?.focus(); }
  function outside(e: PointerEvent) {
    const at = e.target as Element;
    if (fileOpen && !sheet?.contains(at) && !fileButton?.contains(at) && !at.closest?.('[data-project-file]')) fileOpen = false;
  }
  function onkey(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !fileOpen) return;
    e.stopPropagation();
    closeFile();
  }
</script>

<svelte:window onpointerdown={outside} />

<!-- Une valeur : son nom à gauche, sa case à droite. Ce qui est obligatoire et vide porte un point, « À compléter » dans
     la case, et « obligatoire » pour le lecteur d'écran. -->
{#snippet label(text: string, required: boolean, empty: boolean)}
  <span class="name">{text}{#if required}<span class="hidden"> ({t('meta.required')})</span>{#if empty}<i></i>{/if}{/if}</span>
{/snippet}
{#snippet field(name: Field, required = false, type = 'text', text: string = name)}
  <label class="cell">
    {@render label(t('meta.' + text), required, !meta[name])}
    {#if offerFor(name)}
      <Suggest value={meta[name] ?? ''} label={t('meta.' + text)} need={required && !meta[name]} {required} placeholder={t(required ? 'project.toFill' : 'project.add')} offer={(typed) => offerFor(name)!(typed)}
        onvalue={(value) => { run({ type: 'set_meta', field: name, value }); return value.trim(); }} />
    {:else}
      <input class="value" class:need={required && !meta[name]} {type} value={meta[name]} maxlength="120" autocomplete="off" aria-required={required || undefined} placeholder={t(required ? 'project.toFill' : 'project.add')} onchange={set(name)} />
    {/if}
  </label>
{/snippet}
<!-- Une adresse sur deux lignes : rue et numéro, puis localité et pays. -->
{#snippet addressRows(p: Prefix, required = false)}
  {@const empty = !meta[`${p}postcode`] || !meta[`${p}city`]}
  <div class="two">
    {@render field(`${p}street`, required, 'text', 'street')}
    {@render field(`${p}house`, false, 'text', 'house')}
  </div>
  <div class="two">
    <label class="cell">
      {@render label(t('meta.place'), required, empty)}
      <Suggest value={placeOf(p)} label={t('meta.place')} need={required && empty} {required} placeholder={t(required ? 'project.toFill' : 'project.add')}
        offer={(typed) => offerPlace(localities, typed, locale.code, meta[`${p}country`])} onvalue={setPlace(p)} />
    </label>
    {@render field(`${p}country`, false, 'text', 'country')}
  </div>
{/snippet}

<div class="page">
<div class="mid">
<div class="scroll" use:rememberScroll>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="form" onkeydown={onenter}>
    <header class="top">
      <h1>{heading}</h1>
      <p class="sub">{t('project.sub')}</p>
      {#if message}<p class="msg" role="alert">{message}</p>{/if}
    </header>

    <section class="sec">
      <div class="side"><h2>{t('project.installation')}</h2></div>
      <div class="rows">
        {@render addressRows('', true)}
        <div class="two">{@render field('client')}</div>
        <label class="check"><input type="checkbox" checked={clientOther} onchange={toggleClient} /> {t('meta.clientOther')}</label>
        {#if clientOther}<div class="rows" role="group" aria-label={t('meta.clientAddress')}>{@render addressRows('client_')}</div>{/if}
      </div>
    </section>

    <section class="sec">
      <div class="side">
        <h2>{t('project.responsible')}</h2>
        {#if offerMine}<button class="quiet" data-mine onclick={() => run({ type: 'set_meta_fields', values: mine })}>{t('project.useMine')}</button>{/if}
        <input class="hidden-file" type="file" accept="image/jpeg,image/png" tabindex="-1" aria-hidden="true" bind:this={logoInput} onchange={pickLogo} />
        {#if logoUrl}<img class="logo" src={logoUrl} alt={t('meta.logo')} />{/if}
        <button class="quiet" title={t('meta.logoHint')} disabled={logoBusy} onclick={() => logoInput?.click()}>{t(meta.logo ? 'meta.logoChange' : 'meta.logoChoose')}</button>
        {#if meta.logo}<button class="quiet" disabled={logoBusy} onclick={() => onlogo(null)}>{t('meta.logoRemove')}</button>{/if}
        {#if logoError}<p class="msg" role="alert">{logoError}</p>{/if}
      </div>
      <div class="rows">
        <div class="two">{@render field('responsible', true)}</div>
        <div class="two">{@render field('quality', true)}{@render field('vat')}</div>
        {@render addressRows('responsible_')}
      </div>
    </section>

    <section class="sec">
      <div class="side"><h2>{t('project.document')}</h2></div>
      <div class="rows">
        <div class="two">{@render field('number', true)}{@render field('version', true)}</div>
        <div class="two">{@render field('organism')}{@render field('date', true, 'date')}</div>
      </div>
    </section>
  </div>
</div>

{#if fileOpen}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="sheet" id="project-file" role="dialog" aria-label={t('project.fileAndTemplate')} tabindex="-1" bind:this={sheet} onkeydown={onkey}>
    <section>
      <h2>{t('project.file')}</h2>
      {#if demo}
        <p>{t('demo.where')}</p>
      {:else if target === 'web'}
        <p>{t('file.where.web')}</p>
        <button onclick={ondownload}>{t('file.download')}</button>
      {:else}
        {#if fileName}<p>{t('file.where.desktop', { name: fileName })}</p>{/if}
        <button onclick={onsavecopy}>{t('file.saveAs')}</button>
      {/if}
    </section>
    {#if !demo}
      <section>
        <h2>{t('project.template')}</h2>
        <p>{t('project.templateSub')}</p>
        <form onsubmit={saveTemplate}>
          <label>{t('project.templateName')}
            <input bind:value={templateName} placeholder={suggested} maxlength="60" oninput={() => { templateDone = ''; templateError = ''; }} />
          </label>
          <button type="submit" disabled={templateBusy}>{t('project.templateSave')}</button>
        </form>
        {#if templateDone}<p class="done" role="status">{templateDone}</p>{/if}
        {#if templateError}<p class="msg" role="alert">{templateError}</p>{/if}
      </section>
    {/if}
  </div>
{/if}
</div>
<!-- Hors de la zone qui défile : toujours visible, sans jamais couvrir une case (24 décembre 2026). -->
<footer class="end">
  <span class="state" class:need={missing > 0} role="status"><i></i>{missing ? t('project.missing', { n: missing }) : t('project.complete')}</span>
  <button class="quiet" aria-haspopup="dialog" aria-expanded={fileOpen} bind:this={fileButton} onclick={() => (fileOpen = !fileOpen)}>{t('project.fileAndTemplate')}</button>
  <button class="primary" bind:this={nextButton} onclick={onnext}>{t('project.next')}</button>
</footer>
</div>

<style>
  /* Une page blanche, des sections séparées par des filets, pas de carte : le titre de chaque section à gauche, ses
     valeurs à droite, les courtes deux par deux. Tout tient sans défiler dans une fenêtre de bureau. */
  /* `relative` : sans lui, le champ de fichier caché du logo (absolu) sort de la zone et allonge toute la page. */
  .page { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; background: var(--panel); border-radius: var(--radius-lg); box-shadow: 0 0 0 1px var(--line); }
  .mid { position: relative; flex: 1; display: flex; flex-direction: column; min-height: 0; }
  .scroll { position: relative; flex: 1; min-height: 0; overflow: auto; }
  .form { max-width: 1080px; margin: 0 auto; padding: 24px 32px; }
  .top { padding-bottom: 16px; }
  h1 { margin: 0 0 2px; font-size: 26px; font-weight: 680; line-height: 1.2; letter-spacing: -0.03em; overflow-wrap: anywhere; }
  .sub { margin: 0; color: var(--muted); }
  .sec { display: grid; grid-template-columns: 220px minmax(0, 1fr); gap: 0 24px; padding: 14px 0; border-top: 1px solid var(--line); }
  h2 { margin: 0; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; color: var(--text); }
  .side { display: flex; flex-direction: column; align-items: flex-start; }
  .side h2 { padding: 9px 0; }
  .side .quiet { min-height: 40px; margin-left: -10px; padding: 0 10px; font-size: 14px; text-align: left; }
  .logo { max-width: 140px; max-height: 44px; margin: 4px 0; padding: 2px; border: 1px solid var(--line); border-radius: 6px; background: #fff; }
  .hidden-file { position: absolute; width: 0; height: 0; opacity: 0; pointer-events: none; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  .rows { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 4px 24px; }
  .two > :global(:only-child) { grid-column: 1 / -1; }
  .cell { position: relative; display: grid; grid-template-columns: 180px minmax(0, 1fr); align-items: center; gap: 0 8px; min-height: 40px; color: var(--muted); }
  .cell + .cell { grid-template-columns: 132px minmax(0, 1fr); }
  .name i, .state i { display: inline-block; width: 7px; height: 7px; margin-left: 7px; border-radius: 50%; background: var(--err); vertical-align: 1px; }
  /* Une valeur se lit comme du texte sur un fond gris léger, qui dit qu'elle se modifie ; blanche quand on l'écrit. */
  .form :global(.value) { width: 100%; min-width: 0; padding: 0 10px; border-color: transparent; background: var(--hover); color: var(--text); font-weight: 500; }
  .form :global(.value):hover { border-color: var(--line-strong); }
  .form :global(.value):focus { background: var(--panel); border-color: var(--accent); }
  .form :global(.value)::placeholder { color: var(--muted); font-weight: 400; opacity: 1; }
  .form :global(.value.need)::placeholder { color: var(--err); }
  :global([data-contrast="more"]) .form :global(.value) { border-color: var(--line-strong); }
  .check { display: flex; align-items: center; gap: 10px; min-height: 40px; margin-left: 188px; }
  .check input { width: 18px; height: 18px; min-height: 0; margin: 0; accent-color: var(--accent); }
  @container app (max-width: 1080px) {
    .sec { grid-template-columns: minmax(0, 1fr); }
    .side { flex-flow: row wrap; align-items: center; gap: 0 12px; }
    .side h2 { flex: 1 1 auto; }
    .side .quiet { margin-left: 0; }
  }
  @container app (max-width: 840px) {
    .two { grid-template-columns: minmax(0, 1fr); }
    .cell + .cell { grid-template-columns: 180px minmax(0, 1fr); }
  }
  @container app (max-width: 520px) {
    .form { padding: 20px 16px; }
    .cell, .cell + .cell { grid-template-columns: minmax(0, 1fr); padding-top: 4px; }
    .check { margin-left: 0; }
  }

  .msg { margin: 12px 0 0; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }

  /* Le volet du fichier et du modèle, posé au-dessus du pied de page. */
  .sheet { position: absolute; right: 16px; bottom: 8px; z-index: 5; width: min(420px, calc(100% - 32px)); max-height: calc(100% - 16px); overflow: auto; padding: 4px 20px; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line), 0 16px 40px -10px rgba(20, 22, 40, .35); }
  .sheet:focus { outline: none; }
  .sheet section { padding: 16px 0; }
  .sheet section + section { border-top: 1px solid var(--line); }
  .sheet p { margin: 4px 0 12px; color: var(--text-2); }
  .sheet label { display: block; margin-bottom: 8px; font-size: 14px; color: var(--muted); }
  .sheet label input { display: block; width: 100%; margin-top: 4px; font-size: 15px; color: var(--text); }
  .sheet .done { margin: 12px 0 0; }
  .sheet .msg { margin: 12px 0 0; color: var(--err); }

  .end { flex: none; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px 12px; padding: 10px 16px 10px 24px; border-top: 1px solid var(--line); }
  .state { flex: 1 1 auto; font-size: 14px; color: var(--text-2); }
  .state i { margin: 0 8px 0 0; background: var(--ok); }
  .state.need i { background: var(--err); }
  .end button { min-height: 40px; }
</style>
