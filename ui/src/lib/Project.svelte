<script lang="ts">
  // Étape « Projet » : les mentions du cadre imprimé en bas de chaque feuille (RGIE 3.1.2.1 a).
  import { t } from './i18n';
  import { FileError } from './bridge';
  import { shrink } from './picture';
  import type { Command, Meta } from './types';

  let { meta, address, run, onnext, target, fileName, message, demo = false, onsavecopy, onsavetemplate, onlogo, picture, scrollY = 0, onscroll }: {
    meta: Meta;
    /** L'adresse sur une ligne, composée par le cœur (`View.address`). */
    address: string;
    run: (command: Command) => void;
    onnext: () => void;
    target: 'desktop' | 'web';
    fileName: string | null;
    message: string;
    /** Projet de démonstration (web) : ni fichier ni modèle. */
    demo?: boolean;
    onsavecopy: () => void;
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
  const set = (field: Field) => (e: Event) => run({ type: 'set_meta', field, value: (e.currentTarget as HTMLInputElement).value });
</script>

{#snippet field(name: Field, required = false, type = 'text', cls = '', label: string = name)}
  <label class="f {cls}">
    <span>{t('meta.' + label)}{#if required}<em> ({t('meta.required')})</em>{/if}</span>
    <input {type} value={meta[name]} maxlength="120" autocomplete="off" onchange={set(name)} />
  </label>
{/snippet}

<!-- Une adresse comme sur une enveloppe ; `prefix` : '' (installation), 'client_' ou 'responsible_'. -->
{#snippet addressFields(prefix: '' | 'client_' | 'responsible_', legend: string, required = false)}
  <fieldset class="address">
    <legend>{t(legend)}</legend>
    {@render field(`${prefix}street`, required, 'text', '', 'street')}
    {@render field(`${prefix}house`, false, 'text', '', 'house')}
    {@render field(`${prefix}postcode`, required, 'text', '', 'postcode')}
    {@render field(`${prefix}city`, required, 'text', '', 'city')}
    {@render field(`${prefix}country`, false, 'text', '', 'country')}
  </fieldset>
{/snippet}

<!-- Une section par bloc du cadre : son titre à gauche, ses cases à droite (15 décembre 2026). Sur un écran étroit,
     le titre repasse au-dessus des cases. -->
<div class="page">
<div class="scroll" use:rememberScroll>
  <div class="form">
    <header class="top">
      <h1>{t('project.title')}</h1>
      <p class="sub">{t('project.sub')}</p>
      {#if message}<p class="msg" role="alert">{message}</p>{/if}
    </header>

    <section class="sec">
      <h2>{t('project.installation')}</h2>
      <div class="body">
        {@render addressFields('', 'meta.address', true)}
        {@render field('client')}
        <label class="check"><input type="checkbox" checked={clientOther} onchange={toggleClient} /> {t('meta.clientOther')}</label>
        {#if clientOther}{@render addressFields('client_', 'meta.clientAddress')}{/if}
      </div>
    </section>

    <section class="sec">
      <h2>{t('project.responsible')}</h2>
      <div class="body">
        <div class="grid">
          {@render field('responsible', true)}
          {@render field('quality', true)}
          {@render field('vat')}
        </div>
        {@render addressFields('responsible_', 'meta.responsibleAddress')}
        <div class="logo-row">
          <span class="logo-lbl">{t('meta.logo')}</span>
          <div class="logo-acts">
            {#if logoUrl}<img class="logo-prev" src={logoUrl} alt="" />{/if}
            <input class="hidden-file" type="file" accept="image/jpeg,image/png" bind:this={logoInput} onchange={pickLogo} />
            <button type="button" disabled={logoBusy} onclick={() => logoInput?.click()}>{t('meta.logoChoose')}</button>
            {#if meta.logo}<button type="button" disabled={logoBusy} onclick={() => onlogo(null)}>{t('meta.logoRemove')}</button>{/if}
          </div>
          <p class="hint">{t('meta.logoHint')}</p>
          {#if logoError}<p class="msg" role="alert">{logoError}</p>{/if}
        </div>
      </div>
    </section>

    <section class="sec">
      <h2>{t('project.document')}</h2>
      <div class="body">
        <div class="grid">
          {@render field('number', true)}
          {@render field('version', true)}
          {@render field('date', true, 'date')}
          {@render field('organism')}
        </div>
      </div>
    </section>

    <!-- Après ce qu'on vient remplir : le fichier, puis le modèle (13 novembre 2026). Sur le web, le bouton
         « Télécharger le fichier » est celui de la barre du projet ; il n'est pas répété ici. -->
    <section class="sec">
      <h2 id="project-file">{t('project.file')}</h2>
      <div class="body">
        {#if demo}
          <p class="where">{t('demo.where')}</p>
        {:else if target === 'web'}
          <p class="where">{t('file.where.web')}</p>
        {:else}
          {#if fileName}<p class="where">{t('file.where.desktop', { name: fileName })}</p>{/if}
          <div class="actions">
            <button onclick={onsavecopy}>{t('file.saveAs')}</button>
          </div>
        {/if}
      </div>
    </section>

    {#if !demo}
    <section class="sec">
      <h2>{t('project.template')}</h2>
      <div class="body">
        <p class="where">{t('project.templateSub')}</p>
        <form class="tpl" onsubmit={saveTemplate}>
          <label class="f">
            <span>{t('project.templateName')}</span>
            <input bind:value={templateName} placeholder={suggested} maxlength="60" oninput={() => { templateDone = ''; templateError = ''; }} />
          </label>
          <button type="submit" disabled={templateBusy}>{t('project.templateSave')}</button>
        </form>
        {#if templateDone}<p class="done" role="status">{templateDone}</p>{/if}
        {#if templateError}<p class="msg" role="alert">{templateError}</p>{/if}
      </div>
    </section>
    {/if}
  </div>
</div>
<!-- Hors de la zone qui défile : toujours visible, sans jamais couvrir une case (24 décembre 2026). -->
<footer class="end">
  <div><button class="primary" onclick={onnext}>{t('project.next')}</button></div>
</footer>
</div>

<style>
  /* Une page blanche, des sections séparées par des filets, pas de carte. Le formulaire est au milieu de la page
     (13 novembre 2026) ; sur un grand écran, le titre de chaque section est à gauche de ses cases, comme une page de
     réglages, pour que la page ne soit plus une longue colonne de cases (15 décembre 2026). */
  /* `relative` : sans lui, le champ de fichier caché du logo (absolu) sort de la zone et allonge toute la page. */
  .page { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; background: var(--panel); border-radius: var(--radius-lg); box-shadow: 0 0 0 1px var(--line); }
  .scroll { position: relative; flex: 1; min-height: 0; overflow: auto; scrollbar-gutter: stable; }
  .form { max-width: 920px; margin: 0 auto; padding: 32px 32px 48px; }
  .top { padding-bottom: 24px; }
  h1 { margin: 0 0 4px; font-size: 20px; font-weight: 650; letter-spacing: -0.015em; }
  .sub { margin: 0; color: var(--muted); }
  .sec { display: grid; grid-template-columns: 220px minmax(0, 1fr); gap: 0 40px; padding: 24px 0; border-top: 1px solid var(--line); }
  h2 { scroll-margin-top: 8px; margin: 0; padding-top: 2px; font-size: 15px; font-weight: 600; letter-spacing: -0.005em; color: var(--text); }
  .body { min-width: 0; }
  .body > :first-child, .body > .grid:first-child > :first-child, .body > .grid:first-child > :nth-child(2) { margin-top: 0; }
  @container app (max-width: 860px) {
    .sec { grid-template-columns: minmax(0, 1fr); }
    h2 { margin-bottom: 12px; }
  }
  .grid { display: grid; grid-template-columns: 1fr 1fr; align-items: end; gap: 0 16px; }
  .f { display: block; margin: 12px 0; font-size: 14px; font-weight: 500; color: var(--muted); }
  .f em { margin-left: 4px; font-style: normal; font-weight: 400; color: var(--err); }
  .f input { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; font-weight: 400; color: var(--text); }
  /* L'adresse comme sur une enveloppe : rue et numéro, puis code postal, localité et pays, sur deux lignes. */
  .address { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); align-items: end; gap: 0 16px; min-width: 0; margin: 20px 0 0; padding: 0; border: 0; }
  .body > .address:first-child { margin-top: 0; }
  .address legend { padding: 0; margin-bottom: 4px; font-size: var(--label); font-weight: 600; color: var(--text-2); text-transform: uppercase; letter-spacing: 0.04em; }
  .address .f { min-width: 0; margin: 8px 0; }
  .address .f { grid-column: span 2; }
  .address .f:nth-of-type(1) { grid-column: span 4; }
  @container app (max-width: 520px) { .address, .grid { grid-template-columns: 1fr; } .address .f:nth-of-type(n) { grid-column: auto; } }
  .check { display: flex; align-items: center; gap: 8px; margin: 4px 0 0; font-size: 14px; color: var(--text); }
  .where { margin: 0 0 12px; color: var(--text-2); }
  .body > .where:last-child { margin-bottom: 0; }
  .hint { margin: 8px 0 0; font-size: 14px; color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .actions button { min-height: 32px; padding: 0 12px; font-size: 14px; }
  .tpl { display: flex; align-items: flex-end; gap: 8px; }
  .tpl .f { flex: 1; margin: 0; }
  .tpl button { min-height: 36px; padding: 0 12px; font-size: 14px; white-space: nowrap; }
  .done { margin: 12px 0 0; color: var(--text-2); }
  .done::before { content: ''; display: inline-block; width: 6px; height: 6px; margin-right: 8px; border-radius: 50%; background: var(--ok); vertical-align: middle; }
  .msg { margin: 12px 0 0; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
  .logo-row { margin: 20px 0 0; }
  .logo-lbl { display: block; margin-bottom: 8px; font-size: 14px; font-weight: 500; color: var(--muted); }
  .logo-acts { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .logo-acts button { min-height: 32px; padding: 0 12px; font-size: 14px; }
  .logo-prev { max-height: 44px; max-width: 120px; border: 1px solid var(--line); border-radius: 6px; padding: 2px; background: #fff; }
  .hidden-file { position: absolute; width: 0; height: 0; opacity: 0; pointer-events: none; }
  /* La même gouttière que la zone qui défile : le bouton reste aligné sur les cases. */
  .end { flex: none; overflow: hidden; scrollbar-gutter: stable; border-top: 1px solid var(--line); }
  .end > div { display: flex; justify-content: flex-end; max-width: 920px; margin: 0 auto; padding: 12px 32px; }
  button.primary { min-height: 36px; padding: 0 16px; }
</style>
