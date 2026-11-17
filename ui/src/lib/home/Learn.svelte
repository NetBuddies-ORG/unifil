<script lang="ts">
  // Section « Apprendre », consultable hors ligne : préparer le contrôle, les symboles et le glossaire
  // (le référentiel, ses nouveautés et les règles appliquées sont sur la page « RGIE »). Contenu relu contre docs/01-domaine-rgie.md (agent expert-rgie, 11 novembre 2026) :
  // chaque étape cite son article ; ce qui est d'usage sans être exigé est dit comme tel.
  import { reference, t } from '../i18n';
  import { layingIcon, symbolSvg } from '../symbols.svelte';
  import type { View } from '../types';

  let { view, tab = $bindable('prepare') }: { view: View; tab: 'prepare' | 'symbols' | 'glossary' } = $props();

  const TABS = ['prepare', 'symbols', 'glossary'] as const;
  const TAB_LABEL = { prepare: 'learn.prepare', symbols: 'learn.symbols', glossary: 'learn.glossary' };
  // Articles du RGIE Livre 1 (version 07), tous vérifiés sur le texte selon docs/01-domaine-rgie.md.
  const STEPS: string[][] = [['3.1.2.1 a'], ['3.1.2.2 a'], ['2.12', '3.1.2.3 a'], ['3.1.2.1 a'], ['3.1.2', '3.1.2.1 a'], ['3.1.2.1 a', '6.4.6.4 b.6'], ['3.1.2.1 a', '3.1.2.1 d']];
  const CHECKS: string[] = ['4.2.4.3 b', '4.2.4.3 b', '4.2.4.3 b', '5.3.5.2 b', 'tableau 4.11', '3.1.3.3 a'];
  const GLOSSARY = ['unifilaire', 'plan', 'board', 'circuit', 'point', 'light', 'socket', 'differential', 'breaker', 'rating', 'section', 'laying', 'dedicated', 'organism', 'titleblock'];

  let query = $state('');
  type Sym = { key: string; name: string; official: string | null; svg: string };
  const symbols = $derived.by((): Sym[] => {
    const all: Sym[] = [
      ...view.catalog.map((k) => ({ key: k.key, name: t('kind.' + k.key), official: k.official, svg: symbolSvg(k.key) })),
      // L'interrupteur intermédiaire (E9) n'est pas un élément à poser : il vient avec un va-et-vient.
      { key: 'control_intermediate', name: t('kind.control_intermediate'), official: 'E9', svg: symbolSvg('control_intermediate') },
      ...view.devices.map((d) => ({ key: 'device_' + d.key, name: t('kind.device_' + d.key), official: d.official, svg: symbolSvg('device_' + d.key) })),
      ...view.layings.map((l) => ({ key: 'laying_' + l.key, name: t('laying.' + l.key), official: l.official, svg: layingIcon(l.key) })),
    ];
    const q = query.trim().toLocaleLowerCase(t('app.locale'));
    return q ? all.filter((s) => s.name.toLocaleLowerCase(t('app.locale')).includes(q) || (s.official ?? '').toLocaleLowerCase().includes(q)) : all;
  });
</script>

<div class="page">
  <div class="tabs" role="tablist">
    {#each TABS as key}
      <button role="tab" aria-selected={tab === key} class:on={tab === key} onclick={() => (tab = key)}>{t(TAB_LABEL[key])}</button>
    {/each}
  </div>

  {#if tab === 'prepare'}
    <p class="intro">{t('learn.prepareIntro')}</p>
    <ol class="steps">
      {#each STEPS as refs, i}
        <li>
          <span class="n">{i + 1}</span>
          <div>
            <h3>{t(`learn.step.${i + 1}`)}</h3>
            <p>{t(`learn.step.${i + 1}.text`)}</p>
            <p class="refs">{#each refs as r}<span class="ref">{t('learn.ref', { ref: reference(r) })}</span>{/each}<span class="ok">✓ {t('learn.verified')}</span></p>
          </div>
        </li>
      {/each}
    </ol>
    <section class="box">
      <h2>{t('learn.checkTitle')}</h2>
      <ul class="checks">
        {#each CHECKS as r, i}<li><span>{t(`learn.check.${i + 1}`)}</span><span class="ref">{t('learn.ref', { ref: reference(r) })}</span></li>{/each}
      </ul>
    </section>
    <p class="note">{t('learn.unsourced')}</p>
  {:else if tab === 'symbols'}
    <p class="intro">{t('learn.symbolsSub')}</p>
    <input class="search" type="search" bind:value={query} placeholder={t('learn.symbolsSearch')} aria-label={t('learn.symbolsSearch')} />
    <ul class="symbols">
      {#each symbols as s (s.key)}
        <li>
          <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html s.svg}</g></svg>
          <span class="sname">{s.name}</span>
          {#if s.official}<span class="code">{s.official}</span>{:else}<span class="code none">{t('learn.notOfficial')}</span>{/if}
        </li>
      {:else}
        <li class="none">{t('library.none')}</li>
      {/each}
    </ul>
  {:else}
    <dl class="glossary">
      {#each GLOSSARY as key}
        <div><dt>{t(`glossary.${key}`)}</dt><dd>{t(`glossary.${key}.def`)}</dd></div>
      {/each}
    </dl>
  {/if}
</div>

<style>
  .page { max-width: 960px; padding: 0 32px 40px; }
  /* Onglets en bascule (docs/adr/0023-le-fil.md) : l'onglet ouvert est une pastille blanche posée sur le gris. */
  .tabs { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: rgba(12, 13, 16, .055); }
  .tabs button { min-height: 34px !important; padding: 0 14px !important; border: 0 !important; border-radius: 8px !important; background: transparent; color: var(--muted); font-size: 14px !important; font-weight: 540; }
  .tabs button:hover { background: transparent; color: var(--text); }
  .tabs button.on { background: #fff !important; color: var(--text) !important; font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .tabs button { min-height: 42px; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; color: var(--muted); font-size: 15px; padding: 0 14px; margin-bottom: -1px; }
  .tabs button.on { color: var(--accent); border-bottom-color: var(--accent); font-weight: 600; }
  .intro { color: var(--muted); margin: 18px 0; max-width: 720px; }
  .steps { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  .steps li { display: flex; gap: 14px; padding: 14px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .n { flex: none; width: 30px; height: 30px; border-radius: 50%; background: var(--accent-bg); color: var(--accent); font-weight: 700; display: grid; place-items: center; }
  h3 { font-size: 16px; margin: 3px 0 4px; }
  .steps p { margin: 0; }
  .refs { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px !important; }
  .ref { font-size: 13px; color: var(--muted); background: var(--paper); border: 1px solid var(--line); border-radius: var(--radius); padding: 1px 8px; white-space: nowrap; }
  .ok { font-size: 13px; color: var(--ok); font-weight: 600; }
  .box { margin-top: 18px; padding: 16px; border-radius: var(--radius); background: var(--accent-bg); }
  .box h2 { font-size: 16px; margin: 0 0 8px; }
  .checks { margin: 0; padding: 0 0 0 18px; display: grid; gap: 6px; }
  .checks li { display: flex; justify-content: space-between; gap: 12px; }
  .note { color: var(--muted); font-size: 15px; margin-top: 16px; }
  .search { width: 100%; max-width: 420px; margin-bottom: 14px; }
  .symbols { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 8px; }
  .symbols li { display: flex; align-items: center; gap: 12px; padding: 8px 12px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .symbols svg { flex: none; width: 40px; height: 40px; }
  .sy { fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: var(--text); }
  .sy :global(text) { fill: var(--text); stroke: none; font-family: system-ui, sans-serif; }
  .sname { flex: 1; font-size: 15px; }
  .code { font-size: 13px; font-weight: 700; color: var(--accent); }
  .code.none { font-weight: 400; color: var(--muted); text-align: right; }
  .glossary { margin: 18px 0 0; display: grid; gap: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .glossary div { display: grid; grid-template-columns: 220px 1fr; gap: 16px; padding: 12px 16px; }
  .glossary div + div { border-top: 1px solid var(--line); }
  dt { font-weight: 600; }
  dd { margin: 0; }
</style>
