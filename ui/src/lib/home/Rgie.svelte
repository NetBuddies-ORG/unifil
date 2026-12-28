<script lang="ts">
  // Page « RGIE » de l'accueil : les règles qu'Unifil applique (rules::REFERENCE), rangées par thème, chacune avec son
  // article et son statut ; ce qui a changé récemment (rules::CHANGES), le règlement avant Unifil ; et le texte officiel.
  // Rien n'est chargé en ligne : les liens ouvrent le texte officiel dans le navigateur, et seulement quand on clique.
  import { reference, t } from '../i18n';
  import SectionPage from './SectionPage.svelte';
  import TwoPane from './TwoPane.svelte';
  import type { View } from '../types';

  let { view, tab = $bindable('rules'), unseen, openSource }: {
    view: View;
    tab: 'news' | 'rules';
    /** La dernière nouveauté n'a pas été lue. */
    unseen: boolean;
    openSource: (url: string) => Promise<void>;
  } = $props();

  const book = $derived(view.reference);
  // Le PDF s'ouvre à la page de l'article (`#page=`, compris par les lecteurs PDF des navigateurs).
  const articleUrl = (page: number) => `${book.url}#page=${page + book.pdf_page_offset}`;
  let failed = $state<string | null>(null);
  // Desktop : la passerelle ouvre le navigateur. Web : le lien s'ouvre de lui-même dans un nouvel onglet.
  function follow(e: MouseEvent, url: string) {
    e.preventDefault();
    failed = null;
    openSource(url).catch(() => (failed = url));
  }

  // « 1er novembre » : le premier du mois s'écrit avec « er » en français.
  const fmt = (iso: string) => new Date(iso + 'T00:00:00').toLocaleDateString(t('app.locale'), { day: 'numeric', month: 'long', year: 'numeric' }).replace(/^1 /, t('date.first') + ' ');
  // « Nouvelle » : une règle ajoutée ou changée après le premier jeu de règles, depuis moins de 30 jours.
  const firstSet = $derived(book.rules.reduce((min, r) => (r.since < min ? r.since : min), '9999-12-31'));
  const recent = (iso: string) => iso > firstSet && Date.now() - new Date(iso + 'T00:00:00').getTime() < 30 * 86_400_000;

  // Une valeur et son unité restent sur la même ligne.
  const title = (code: string) => t('rule.' + code).replace(/ (?=(?:Ω|mA|mm²|A|W)(?:\s|$))/g, '\u00a0');

  const ALL = 'all';
  let theme = $state<string>(ALL);
  let query = $state('');
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  /** Les thèmes, dans l'ordre où le cœur les donne. */
  const themes = $derived(book.themes.map((key) => ({ key, title: t('rgie.theme.' + key), rules: book.rules.filter((r) => r.theme === key) })));
  const shown = $derived.by(() => {
    const q = norm(query.trim());
    return themes
      .filter((x) => theme === ALL || x.key === theme)
      .map((x) => ({ ...x, rules: q ? x.rules.filter((r) => norm(`${t('rule.' + r.code)} ${reference(r.reference)}`).includes(q)) : x.rules }))
      .filter((x) => x.rules.length);
  });
  const toVerify = $derived(book.rules.filter((r) => !r.verified).length);

  const news = $derived((['rgie', 'unifil'] as const).map((kind) => ({
    title: t('news.kind.' + kind),
    items: book.changes.filter((c) => c.kind === kind).map((c) => ({ key: c.key, title: t('change.' + c.key), sub: fmt(c.date) })),
  })));
  let picked = $state<string | null>(null);
  const change = $derived(book.changes.find((c) => c.key === (picked ?? news[0].items[0]?.key)) ?? book.changes[0]);
</script>

{#snippet out(url: string, text: string, cls: string, label?: string)}
  <a class={cls} href={url} target="_blank" rel="noopener noreferrer" onclick={(e) => follow(e, url)} aria-label={label}>{text}&nbsp;<span aria-hidden="true">↗</span></a>
{/snippet}

<SectionPage title={t('home.nav.rgie')} bind:tab
  tabs={[{ key: 'rules', label: t('learn.rules') }, { key: 'news', label: t('learn.news'), dot: unseen ? t('news.unseen') : undefined }]}
  foot={tab === 'rules' ? `${t('rgie.count', { ok: book.rules.length - toVerify, left: toVerify })} ${t('rgie.disclaimer')}` : ''}>
  {#snippet actions()}
    <!-- Chercher porte sur toutes les règles, quel que soit le thème ouvert. -->
    {#if tab === 'rules'}<input type="search" bind:value={query} oninput={() => (theme = ALL)} placeholder={t('rgie.search')} aria-label={t('rgie.search')} />{/if}
    {@render out(book.url, t('rgie.official', { version: book.version }), 'btn', t('rgie.officialLabel', { version: book.version, date: fmt(book.date) }))}
  {/snippet}

  {#if failed}<p class="failed" role="alert">{t('rgie.openFailed')} <span class="url">{failed}</span></p>{/if}
  {#if tab === 'rules'}
    <TwoPane label={t('learn.rules')} slim searching={!!query.trim()} current={theme} onpick={(key) => { theme = key; query = ''; }}
      groups={[{ items: [{ key: ALL, title: t('rgie.all'), count: book.rules.length }, ...themes.map((x) => ({ key: x.key, title: x.title, count: x.rules.length }))] }]}>
      <div class="rules">
        {#each shown as x (x.key)}
          <section aria-label={x.title}>
            <h2>{x.title}</h2>
            <ul>
              {#each x.rules as r (r.code)}
                <li>
                  <span class="what">{title(r.code)}{#if recent(r.since)}{' '}<i class="tag">{t('learn.newRule')}</i>{/if}{#if !r.verified}{' '}<i class="tag warn">{t('learn.toVerify')}</i>{/if}</span>
                  <span class="ref">{t('rgie.article', { ref: reference(r.reference) })}</span>
                  {@render out(articleUrl(r.page), t('rgie.page', { page: r.page }), 'page', t('rgie.readArticleLabel', { ref: reference(r.reference), page: r.page }))}
                </li>
              {/each}
            </ul>
          </section>
        {:else}
          <p class="none">{t('rgie.none')}</p>
        {/each}
      </div>
    </TwoPane>
  {:else}
    <TwoPane label={t('learn.news')} groups={news} current={change.key} onpick={(key) => (picked = key)}>
      <article>
        <p class="when"><time datetime={change.date}>{fmt(change.date)}</time></p>
        <h2>{t('change.' + change.key)}</h2>
        <p class="body">{t('change.' + change.key + '.text')}</p>
        <dl>
          {#if change.reference}<dt>{t('rgie.reference')}</dt><dd>{reference(change.reference)}</dd>{/if}
          {#if change.in_force}<dt>{t('rgie.inForce')}</dt><dd>{fmt(change.in_force)}</dd>{/if}
          {#if change.rule}<dt>{t('rgie.rule')}</dt><dd>{title(change.rule)}</dd>{/if}
          {#if change.url}<dt>{t('rgie.source')}</dt><dd>{reference(change.source)}</dd>{/if}
          <dt>{t('rgie.status')}</dt><dd>{#if change.verified}<span class="ok">✓ {t('learn.verified')}</span>{:else}<i class="tag warn">{t('learn.toVerify')}</i>{/if}</dd>
        </dl>
        {#if change.url}{@render out(change.url, t('news.openSource'), 'btn')}{/if}
      </article>
    </TwoPane>
  {/if}
</SectionPage>

<style>
  .btn { display: inline-flex; align-items: center; min-height: 40px; padding: 0 14px; border: 1px solid var(--line-strong); border-radius: var(--radius); background: var(--panel); color: var(--text); font-size: 14px; font-weight: 540; text-decoration: none; white-space: nowrap; }
  .btn:hover { background: var(--hover); }
  .failed { flex: none; margin: 0; padding: 12px 20px; border-bottom: 1px solid var(--line); background: var(--err-bg); color: var(--err); font-size: 14px; }
  .url { user-select: all; word-break: break-all; }

  .rules { flex: 1; min-height: 0; overflow: auto; padding-bottom: 24px; }
  .rules h2 { position: sticky; top: 0; z-index: 1; margin: 0; padding: 18px 20px 8px; border-bottom: 1px solid var(--line); background: var(--panel); font-size: 15px; font-weight: 650; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) 230px 76px; align-items: center; gap: 4px 16px; min-height: 46px; padding: 4px 20px; border-bottom: 1px solid var(--line); line-height: 1.35; }
  li:hover { background: var(--hover); }
  .ref { font-size: 14px; color: var(--muted); }
  .page { display: inline-flex; align-items: center; min-height: 40px; color: var(--text); text-underline-offset: 3px; white-space: nowrap; }
  .tag { display: inline-block; margin-right: 4px; padding: 1px 8px; border-radius: 6px; background: var(--accent-bg); font-size: 14px; font-style: normal; font-weight: 600; white-space: nowrap; }
  /* `#8a5a00` sur ce fond : 5,3:1. */
  .tag.warn { background: #fff1d6; color: #7a4e00; }
  .none { padding: 24px 20px; color: var(--muted); }

  article { flex: 1; min-height: 0; overflow: auto; padding: 48px 40px 40px; }
  article > * { max-width: 640px; }
  .when { margin: 0; font-size: 15px; color: var(--muted); }
  article h2 { margin: 8px 0 12px; font-size: 28px; font-weight: 680; letter-spacing: -0.03em; line-height: 1.2; text-wrap: balance; }
  .body { margin: 0 0 20px; font-size: 17px; line-height: 1.55; }
  dl { display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 10px 16px; margin: 0 0 20px; padding-top: 18px; border-top: 1px solid var(--line); }
  dt { color: var(--muted); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .ok { color: var(--ok); font-weight: 600; }

  @container app (max-width: 1100px) {
    li { grid-template-columns: minmax(0, 1fr) 160px 76px; }
    article { padding: 32px 24px; }
  }
  @container app (max-width: 800px) {
    .rules, article { flex: none; overflow: visible; }
    .rules h2 { position: static; }
    li { grid-template-columns: minmax(0, 1fr) auto; padding-top: 8px; }
    .what { grid-column: 1 / -1; }
    article h2 { font-size: 24px; }
    dl { grid-template-columns: minmax(0, 1fr); gap: 2px; }
    dd { margin-bottom: 8px; }
  }
</style>
