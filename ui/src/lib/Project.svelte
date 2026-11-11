<script lang="ts">
  // Étape « Projet » : les mentions du cadre imprimé en bas de chaque feuille (RGIE 3.1.2.1 a).
  import { t } from './i18n';
  import type { Command, Meta } from './types';

  let { meta, run, onnext, target, fileName, message, onsavecopy, onsavetemplate }: {
    meta: Meta;
    run: (command: Command) => void;
    onnext: () => void;
    target: 'desktop' | 'web';
    fileName: string | null;
    message: string;
    onsavecopy: () => void;
    /** Garde l'installation comme modèle personnel ; `text` : le refus traduit, vide si tout va bien. */
    onsavetemplate: (name: string) => Promise<{ ok: boolean; text: string }>;
  } = $props();

  // Nom proposé : celui du fichier, sinon l'adresse, sinon « Mon modèle ». L'utilisateur le change avant d'enregistrer.
  let templateName = $state('');
  let templateDone = $state('');
  let templateError = $state('');
  let templateBusy = $state(false);
  const suggested = $derived(fileName || meta.address || t('project.templateDefault'));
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

  type Field = Exclude<keyof Meta, 'a3'>;
  const set = (field: Field) => (e: Event) => run({ type: 'set_meta', field, value: (e.currentTarget as HTMLInputElement).value });
</script>

{#snippet field(name: Field, required = false, type = 'text')}
  <label class="f">
    <span>{t('meta.' + name)}{#if required}<em> ({t('meta.required')})</em>{/if}</span>
    <input {type} value={meta[name]} onchange={set(name)} />
  </label>
{/snippet}

<div class="scroll">
  <div class="form">
    <h1>{t('project.title')}</h1>
    <p class="sub">{t('project.sub')}</p>

    <h2>{t('project.file')}</h2>
    {#if target === 'web'}
      <p class="where">{t('file.where.web')}</p>
    {:else if fileName}
      <p class="where">{t('file.where.desktop', { name: fileName })}</p>
    {/if}
    <div class="actions">
      <button onclick={onsavecopy}>{target === 'desktop' ? t('file.saveAs') : t('file.download')}</button>
    </div>
    {#if message}<p class="msg" role="alert">{message}</p>{/if}

    <h2>{t('project.template')}</h2>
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

    <h2>{t('project.installation')}</h2>
    {@render field('address', true)}
    {@render field('client')}

    <h2>{t('project.responsible')}</h2>
    <div class="grid">
      {@render field('responsible', true)}
      {@render field('quality', true)}
      {@render field('vat')}
    </div>

    <h2>{t('project.document')}</h2>
    <div class="grid">
      {@render field('number', true)}
      {@render field('version', true)}
      {@render field('date', true, 'date')}
      {@render field('organism')}
    </div>
    <button class="primary" onclick={onnext}>{t('project.next')}</button>
  </div>
</div>

<style>
  /* Une page blanche, alignée à gauche sur la marge de 24 px : des sections séparées par des filets, pas de carte. */
  .scroll { overflow: auto; background: var(--panel); }
  .form { max-width: 720px; padding: 24px 24px 40px; }
  h1 { margin: 0 0 4px; font-size: 18px; font-weight: 650; letter-spacing: -0.015em; }
  h2 { margin: 24px 0 0; padding-top: 20px; border-top: 1px solid var(--line); font-size: 13px; font-weight: 600; color: var(--text-2); }
  .sub { margin: 0; color: var(--muted); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 16px; }
  .f { display: block; margin: 12px 0; font-size: 13px; font-weight: 500; color: var(--muted); }
  .f em { margin-left: 4px; font-style: normal; font-weight: 400; color: var(--err); }
  .f input { display: block; width: 100%; min-height: 36px; margin-top: 4px; font-size: 15px; font-weight: 400; color: var(--text); }
  button.primary { min-height: 36px; margin-top: 20px; }
  .where { margin: 8px 0 12px; color: var(--text-2); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .actions button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .tpl { display: flex; align-items: flex-end; gap: 8px; }
  .tpl .f { flex: 1; margin: 0; }
  .tpl button { min-height: 36px; padding: 0 12px; font-size: 13px; white-space: nowrap; }
  .done { margin: 12px 0 0; color: var(--text-2); }
  .done::before { content: ''; display: inline-block; width: 6px; height: 6px; margin-right: 8px; border-radius: 50%; background: var(--ok); vertical-align: middle; }
  .msg { margin: 12px 0 0; padding: 10px 12px; border-radius: var(--radius); background: var(--err-bg); color: var(--err); }
</style>
