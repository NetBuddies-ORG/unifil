<script lang="ts">
  // Panneau « Vérification » : les constats du cœur, « À corriger » puis « À vérifier », un seul déplié à la fois. Il prend la
  // place de la fiche, à droite. Rien n'est jugé ici : les textes viennent d'i18n, les corrections de `findings.ts`.
  import { tick } from 'svelte';
  import { reference, t } from './i18n';
  import { articleOf, findingText, fixChange, groupChanges, noArticleKey, quickFix, solutionKey, sortFindings, stepOf, targetOf } from './findings';
  import type { Command, Finding, View } from './types';

  interface Props {
    view: View;
    /** Le constat déplié (`KeyedFinding.key`). */
    open: string | null;
    letterOf: (circuit: number | null) => string;
    /** Où se trouve ce que le constat vise : le nom du circuit, un différentiel, une étape. */
    placeOf: (finding: Finding) => string;
    section: (x10: number) => string;
    /** Montre dans la vue ce que le constat vise. */
    onshow: (finding: Finding) => void;
    /** Mène à l'endroit où le constat se corrige : une fiche ou une étape. */
    ongo: (finding: Finding) => void;
    onfix: (command: Command, action: string) => Promise<unknown>;
    openSource: (url: string) => Promise<void>;
    onclose: () => void;
  }
  let { view, open = $bindable(), letterOf, placeOf, section, onshow, ongo, onfix, openSource, onclose }: Props = $props();

  const items = $derived(sortFindings(view.findings));
  /** Rang du dernier constat ouvert : une fois corrigé, c'est le suivant qui se déplie. */
  let rank = 0;
  const current = $derived(items.find((x) => x.key === open)?.key ?? items[Math.min(rank, items.length - 1)]?.key ?? null);
  const groups = $derived([
    { key: 'list.toFix', warn: false, list: items.filter((x) => x.finding.severity !== 'warning') },
    { key: 'list.toCheck', warn: true, list: items.filter((x) => x.finding.severity === 'warning') },
  ].filter((g) => g.list.length));

  /** Ampérages et sections à corriger d'un coup ; à partir de deux valeurs, sinon le bouton du constat suffit. */
  const together = $derived(groupChanges(view.rating_fixes, view.document, section));
  const fixAll = () => fix({ type: 'set_ratings', ratings: view.rating_fixes },
    together.length > 3 ? t('fix.values', { n: together.length }) : together.map((x) => `${letterOf(x.circuit)} ${x.to}`).join(', '));

  let panel = $state<HTMLElement | null>(null);
  let failed = $state<string | null>(null);
  let number = $state('');
  const focusCurrent = () => (panel?.querySelector<HTMLElement>('.head[aria-expanded="true"]') ?? panel?.querySelector<HTMLElement>('.close'))?.focus({ preventScroll: true });
  $effect(() => { if (panel) focusCurrent(); });
  $effect(() => { const id = current; if (id && panel) tick().then(() => panel?.querySelector('.item.on')?.scrollIntoView({ block: 'nearest' })); });

  function pick(key: string, finding: Finding) {
    open = key;
    rank = items.findIndex((x) => x.key === key);
    failed = null;
    onshow(finding);
  }
  /** Corrige, puis passe au suivant. La vue reste sur ce qui vient de changer. */
  async function fix(command: Command, action: string) {
    rank = Math.max(0, items.findIndex((x) => x.key === current));
    open = current;
    await onfix(command, action);
    await tick();
    focusCurrent();
  }
  function follow(e: MouseEvent, url: string) {
    e.preventDefault();
    failed = null;
    openSource(url).catch(() => (failed = url));
  }
</script>

{#snippet sign(warn: boolean)}
  <!-- Rond ou triangle : la gravité ne tient pas qu'à la couleur. -->
  <svg class="sign" class:warn viewBox="0 0 24 24" aria-hidden="true">
    {#if warn}<path class="shape" d="M12 3 1.5 21h21z" /><path class="mark" d="M12 10v5m0 3v.1" />{:else}<circle class="shape" cx="12" cy="12" r="11" /><path class="mark" d="M12 6v7m0 4v.1" />{/if}
  </svg>
{/snippet}

<aside class="panel" aria-label={t('findings.title')} bind:this={panel}>
  <header>
    <h2>{t('findings.title')}</h2>
    <button class="quiet close" title={t('findings.close')} aria-label={t('findings.close')} onclick={onclose}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
    </button>
  </header>
  <div class="body">
    {#each groups as g (g.key)}
      <h3>{@render sign(g.warn)}{t(g.key)} ({g.list.length})</h3>
      {#each g.list as { key, finding: f } (key)}
        {@const on = key === current}
        {@const letter = letterOf(f.circuit)}
        <div class="item" class:on>
          <button class="head" aria-expanded={on} onclick={() => pick(key, f)}>
            <span class="badge">
              {#if letter}{letter}{:else}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h8l4 4v14H6zM9 12h6M9 16h6" /></svg>{/if}
            </span>
            <span class="what"><b>{findingText(f, letter, t)}</b><span class="place">{placeOf(f)}</span></span>
          </button>
          {#if on}
            {@const quick = quickFix(f, view.document)}
            {@const change = quick && fixChange(quick.command, view.document, section)}
            {@const art = articleOf(f, view.reference)}
            {@const step = stepOf(f)}
            <div class="more">
              <p>{t(solutionKey(f), { value: f.value, limit: f.limit })}</p>
              {#if change}<p class="change"><s>{change.from}</s> → <strong>{change.to}</strong></p>{/if}
              {#if f.code === 'missing_number'}
                <form onsubmit={(e) => { e.preventDefault(); const value = number.trim(); if (value) fix({ type: 'set_meta', field: 'number', value }, t('meta.number')); }}>
                  <input bind:value={number} maxlength="120" autocomplete="off" aria-label={t('meta.number')} placeholder={t('meta.number')} />
                  <button class="primary" disabled={!number.trim()}>{t('action.save')}</button>
                </form>
              {:else}
                <div class="acts">
                  {#if quick}
                    {@const label = t(quick.labelKey, quick.params)}
                    <button class="primary" onclick={() => fix(quick.command, label)}>{label}</button>
                  {/if}
                  {#if step !== 'installation'}
                    <button class="primary" onclick={() => ongo(f)}>{t(step === 'plan' ? 'findings.openPlan' : 'findings.openProject')}</button>
                  {:else if targetOf(f)}
                    <button onclick={() => ongo(f)}>{t('findings.openSettings')}</button>
                  {/if}
                </div>
              {/if}
              <p class="ref">
                {#if art}
                  <a href={art.url} target="_blank" rel="noopener noreferrer" onclick={(e) => follow(e, art.url)}
                    aria-label={t('rgie.readArticleLabel', { ref: reference(f.reference), page: art.page })}>{t('findings.reference', { ref: reference(f.reference) })} · {t('rgie.readArticle', { page: art.page })} ↗</a>
                {:else}{f.reference ? t('findings.reference', { ref: reference(f.reference) }) : t(noArticleKey(f))}{/if}
              </p>
              {#if failed}<p class="failed" role="alert">{t('rgie.openFailed')} <span class="url">{failed}</span></p>{/if}
            </div>
          {/if}
        </div>
      {/each}
      {#if !g.warn && together.length > 1}
        <section class="all" aria-label={t('fix.together')}>
          <h4>{t('fix.together')}</h4>
          <ul>
            {#each together as x}<li><b>{letterOf(x.circuit)}</b><span><s>{x.from}</s> → <strong>{x.to}</strong></span></li>{/each}
          </ul>
          <button onclick={fixAll}>{t('fix.all', { n: together.length })}</button>
        </section>
      {/if}
    {:else}
      <p class="none">{t('findings.none')}</p>
    {/each}
  </div>
</aside>

<style>
  aside.panel { position: absolute; top: var(--gap); right: var(--gap); bottom: var(--gap); z-index: 10; width: 352px; display: flex; flex-direction: column; border-radius: var(--radius-lg); overflow: hidden; background: var(--panel); box-shadow: var(--glass-shadow); animation: slidein .2s var(--ease); }
  @keyframes slidein { from { transform: translateX(20px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  header { flex: none; display: flex; align-items: center; min-height: 52px; padding: 6px 6px 6px 16px; }
  h2 { flex: 1; margin: 0; font-size: 17px; font-weight: 650; }
  .close { display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; }
  svg { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .close svg { width: 16px; height: 16px; }
  .body { flex: 1; min-height: 0; overflow: auto; padding: 0 16px 16px; }

  h3 { display: flex; align-items: center; gap: 8px; margin: 0; padding: 10px 0 6px; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .item + h3, .all + h3 { padding-top: 20px; }
  .sign { flex: none; width: 16px; height: 16px; }
  .sign .shape { fill: var(--err); stroke: none; }
  .sign.warn .shape { fill: var(--warn); }
  .sign .mark { stroke: #fff; stroke-width: 2.5; }

  .item { border-bottom: 1px solid var(--line); }
  .head { display: flex; align-items: flex-start; gap: 12px; width: calc(100% + 16px); height: auto; min-height: 56px; margin: 0 -8px; padding: 10px 8px; border: 0; background: transparent; text-align: left; font-weight: 400; white-space: normal; }
  .head:hover { background: var(--hover); }
  .head:focus-visible { outline-offset: -2px; box-shadow: none; }
  .badge { flex: none; display: grid; place-items: center; min-width: 28px; height: 28px; padding: 0 5px; border-radius: 8px; background: var(--fill); font-size: 14px; font-weight: 650; }
  .on .badge { background: var(--accent-bg); }
  .badge svg { width: 16px; height: 16px; }
  .what { flex: 1; min-width: 0; line-height: 1.35; overflow-wrap: anywhere; }
  .what b { display: block; font-weight: 550; text-wrap: pretty; }
  .on .what b { font-weight: 650; }
  .place { display: block; margin-top: 2px; font-size: 14px; color: var(--muted); }

  .more { padding: 0 0 16px 40px; }
  .more p { margin: 0 0 12px; line-height: 1.4; color: var(--text-2); text-wrap: pretty; }
  .more .change { color: var(--text); font-variant-numeric: tabular-nums; }
  s { color: var(--muted); }
  strong { font-weight: 650; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  form { display: flex; flex-wrap: wrap; gap: 8px; }
  form input { flex: 1 1 140px; min-width: 0; }
  .more .ref { margin: 12px 0 0; font-size: 14px; color: var(--muted); }
  .ref a { color: var(--accent); text-decoration: none; }
  .ref a:hover { text-decoration: underline; }
  .more .failed { margin: 8px 0 0; font-size: 14px; color: var(--warn); }
  .url { user-select: all; word-break: break-all; }
  .all { margin-top: 16px; padding: 12px 14px 14px; border-radius: var(--radius); background: var(--paper); }
  h4 { margin: 0 0 6px; font-size: 14px; font-weight: 600; color: var(--text-2); }
  .all ul { display: flex; flex-wrap: wrap; gap: 4px 20px; margin: 0 0 12px; padding: 0; list-style: none; font-size: 14px; font-variant-numeric: tabular-nums; }
  .all li b { margin-right: 6px; font-weight: 650; }
  .none { margin: 0; padding: 12px 0; color: var(--text-2); }
</style>
