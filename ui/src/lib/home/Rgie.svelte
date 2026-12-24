<script lang="ts">
  // Page « RGIE » de l'accueil : le texte de référence, ce qui a changé récemment (rules::CHANGES) et les règles
  // qu'Unifil applique (rules::REFERENCE), chacune avec son article et son statut. Rien n'est chargé en ligne :
  // les liens ouvrent le texte officiel dans le navigateur, et seulement quand l'utilisateur clique.
  import { reference, t } from '../i18n';
  import { slidingPill } from '../motion';
  import type { View } from '../types';

  let { view, tab = $bindable('news'), openSource }: { view: View; tab: 'news' | 'rules'; openSource: (url: string) => Promise<void> } = $props();

  // Le PDF s'ouvre à la page de l'article (`#page=`, compris par les lecteurs PDF des navigateurs).
  const articleUrl = (page: number) => `${view.reference.url}#page=${page + view.reference.pdf_page_offset}`;
  let failed = $state<string | null>(null);
  // Desktop : la passerelle ouvre le navigateur. Web : le lien s'ouvre de lui-même dans un nouvel onglet.
  function follow(e: MouseEvent, url: string) {
    e.preventDefault();
    failed = null;
    openSource(url).catch(() => (failed = url));
  }

  const TABS = ['news', 'rules'] as const;
  const TAB_LABEL = { news: 'learn.news', rules: 'learn.rules' };
  // « 1er novembre » : le premier du mois s'écrit avec « er » en français.
  const fmt = (iso: string) => new Date(iso + 'T00:00:00').toLocaleDateString(t('app.locale'), { day: 'numeric', month: 'long', year: 'numeric' }).replace(/^1 /, t('date.first') + ' ');
  // « Nouvelle » : une règle ajoutée ou changée après le premier jeu de règles, depuis moins de 30 jours.
  const firstSet = $derived(view.reference.rules.reduce((min, r) => (r.since < min ? r.since : min), '9999-12-31'));
  const recent = (iso: string) => iso > firstSet && Date.now() - new Date(iso + 'T00:00:00').getTime() < 30 * 86_400_000;
</script>

<div class="page">
  <div class="tabs" role="tablist" use:slidingPill>
    {#each TABS as key}
      <button role="tab" aria-selected={tab === key} class:on={tab === key} onclick={() => (tab = key)}>{t(TAB_LABEL[key])}</button>
    {/each}
  </div>

  <div class="book">
    <div>
      <p class="btitle">{t('rgie.fullText')}</p>
      <p class="bsub">{t('rgie.fullTextSub', { version: view.reference.version, date: fmt(view.reference.date) })}</p>
    </div>
    <a class="open" href={view.reference.url} target="_blank" rel="noopener noreferrer" onclick={(e) => follow(e, view.reference.url)}>{t('rgie.openPdf')} ↗</a>
  </div>
  {#if failed}<p class="failed" role="alert">{t('rgie.openFailed')} <span class="url">{failed}</span></p>{/if}

  {#if tab === 'news'}
    <p class="intro">{t('learn.newsSub')}</p>
    <ol class="news">
      {#each view.reference.changes as c (c.key)}
        <li>
          <time datetime={c.date}>{fmt(c.date)}</time>
          <div class="entry">
            <p class="tags"><span class="kind" class:rgie={c.kind === 'rgie'}>{t('news.kind.' + c.kind)}</span>
              {#if c.verified}<span class="ok">✓ {t('learn.verified')}</span>{:else}<span class="warn">{t('learn.toVerify')}</span>{/if}</p>
            <h3>{t('change.' + c.key)}</h3>
            <p>{t('change.' + c.key + '.text')}</p>
            <p class="refs">
              {#if c.reference}<span class="ref">{reference(c.reference)}</span>{/if}
              {#if c.in_force}<span class="ref">{t('news.inForce', { date: fmt(c.in_force) })}</span>{/if}
              {#if c.rule}<span class="ref">{t('news.rule', { rule: t('rule.' + c.rule) })}</span>{/if}
            </p>
            {#if c.url}<p class="source">{t('news.source', { source: reference(c.source) })} — <a href={c.url} target="_blank" rel="noopener noreferrer" onclick={(e) => follow(e, c.url)}>{t('news.openSource')} ↗</a></p>{/if}
          </div>
        </li>
      {/each}
    </ol>
  {:else}
    <p class="intro">{t('learn.rulesSub')}</p>
    <ul class="rules">
      {#each view.reference.rules as r (r.code)}
        <li>
          <span class="rtitle">{t('rule.' + r.code)}{#if recent(r.since)}<span class="new">{t('learn.newRule')}</span>{/if}</span>
          <span class="ref">{t('learn.ref', { ref: reference(r.reference) })}</span>
          {#if r.verified}<span class="ok">✓ {t('learn.verified')}</span>{:else}<span class="warn">{t('learn.toVerify')}</span>{/if}
          <a class="read" href={articleUrl(r.page)} target="_blank" rel="noopener noreferrer" onclick={(e) => follow(e, articleUrl(r.page))}
            aria-label={t('rgie.readArticleLabel', { ref: reference(r.reference), page: r.page })}>{t('rgie.readArticle', { page: r.page })} ↗</a>
        </li>
      {/each}
    </ul>
    <p class="note">{t('rgie.disclaimer')}</p>
  {/if}
</div>

<style>
  .page { max-width: 960px; padding: 0 32px 40px; container-type: inline-size; }
  /* Onglets en bascule (docs/adr/0023-le-fil.md) : l'onglet ouvert est une pastille blanche posée sur le gris. */
  .tabs { display: inline-flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .tabs button { min-height: 34px; padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; }
  .tabs button:hover { background: transparent; color: var(--text); }
  .tabs button.on { background: #fff; color: var(--text); font-weight: 620; box-shadow: 0 0 0 1px var(--line), 0 2px 6px -2px rgba(12, 13, 16, .25); }
  .intro { color: var(--muted); margin: 18px 0; max-width: 720px; }
  h3 { font-size: 16px; margin: 3px 0 4px; }
  .refs { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px !important; }
  .ref { max-width: 100%; font-size: 14px; color: var(--muted); background: var(--paper); border: 1px solid var(--line); border-radius: var(--radius); padding: 1px 8px; overflow-wrap: anywhere; }
  .ok { font-size: 14px; color: var(--ok); font-weight: 600; }
  .warn { font-size: 14px; color: #8a5a00; font-weight: 600; }
  .note { color: var(--muted); font-size: 15px; margin-top: 16px; }
  .rules { list-style: none; margin: 0; padding: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .rules li { display: flex; align-items: center; gap: 12px; padding: 12px 16px; }
  .rules li + li { border-top: 1px solid var(--line); }
  .rtitle { flex: 1; font-size: 15px; }
  .news { list-style: none; margin: 0; padding: 0; display: grid; gap: 0; border-left: 2px solid var(--line); margin-left: 8px; }
  .news li { position: relative; display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 16px; padding: 4px 0 18px 20px; }
  .news li::before { content: ""; position: absolute; left: -7px; top: 9px; width: 12px; height: 12px; border-radius: 50%; background: var(--panel); border: 2px solid var(--accent); }
  .news time { font-size: 14px; font-weight: 600; color: var(--muted); padding-top: 3px; }
  .entry { padding: 12px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .entry p { margin: 0; }
  .tags { display: flex; align-items: center; gap: 10px; margin-bottom: 4px !important; }
  .kind { font-size: var(--label); font-weight: 600; padding: 1px 8px; border-radius: var(--radius); background: var(--paper); color: var(--muted); border: 1px solid var(--line); }
  .kind.rgie { background: var(--accent-bg); color: var(--accent); border-color: transparent; }
  .source { margin-top: 8px !important; font-size: 14px; color: var(--muted); }
  .url { user-select: all; word-break: break-all; }
  .book { display: flex; align-items: center; gap: 16px; margin: 20px 0 0; padding: 12px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--radius); }
  .book > div { flex: 1; }
  .book p { margin: 0; }
  .btitle { font-weight: 600; }
  .bsub { font-size: 14px; color: var(--muted); }
  .open, .read, .source a { color: var(--accent); }
  .open { white-space: nowrap; font-weight: 600; }
  .read { font-size: 14px; white-space: nowrap; }
  .failed { margin: 8px 0 0; font-size: 14px; color: var(--warn); }
  /* Page étroite (texte agrandi jusqu'à 200 %) : la date au-dessus de son entrée, le lien sous le livre. */
  @container (max-width: 560px) {
    .news li { grid-template-columns: minmax(0, 1fr); gap: 6px; }
    .book { flex-wrap: wrap; }
    .rules li { flex-wrap: wrap; }
  }
  .new { margin-left: 8px; font-size: var(--label); font-weight: 600; padding: 1px 8px; border-radius: var(--radius); background: var(--accent); color: #fff; vertical-align: 1px; }
</style>
