<script lang="ts">
  // Étape « Projet » : les mentions du cadre imprimé en bas de chaque feuille (RGIE 3.1.2.1 a).
  import { t } from './i18n';
  import type { Command, Meta } from './types';

  let { meta, run, onnext, target, fileName, message, onnew, onopen, onsavecopy }: {
    meta: Meta;
    run: (command: Command) => void;
    onnext: () => void;
    target: 'desktop' | 'web';
    fileName: string | null;
    message: string;
    /** `null` sur le web : un seul projet à la fois, gardé par le navigateur. */
    onnew: (() => void) | null;
    onopen: () => void;
    onsavecopy: () => void;
  } = $props();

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
      {#if onnew}<button onclick={onnew}>{t('file.new')}</button>{/if}
      <button onclick={onopen}>{t('file.open')}</button>
      <button onclick={onsavecopy}>{target === 'desktop' ? t('file.saveAs') : t('file.download')}</button>
    </div>
    {#if message}<p class="msg" role="alert">{message}</p>{/if}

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
    <button class="primary" onclick={onnext}>{t('project.next')} →</button>
  </div>
</div>

<style>
  .scroll { overflow: auto; padding: 16px; }
  .form { max-width: 760px; margin: 8px auto 24px; background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 20px 24px; }
  h1 { font-size: 22px; margin: 0 0 4px; }
  h2 { font-size: 16px; margin: 22px 0 0; }
  .sub { color: var(--muted); margin: 0; }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 16px; }
  .f { display: block; margin: 10px 0; font-size: 14px; color: var(--muted); }
  .f em { font-style: normal; color: var(--err); font-size: 12px; }
  .f input { display: block; width: 100%; margin-top: 3px; color: var(--text); }
  button.primary { margin-top: 16px; }
  .where { margin: 6px 0 10px; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .msg { margin: 10px 0 0; background: var(--err-bg); color: var(--err); border-radius: 8px; padding: 8px 10px; }
</style>
