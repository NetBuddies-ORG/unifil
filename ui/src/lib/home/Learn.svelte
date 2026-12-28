<script lang="ts">
  // Section « Apprendre », consultable hors ligne : préparer le contrôle, les mots et les symboles (le référentiel, ses
  // nouveautés et les règles appliquées sont sur la page « RGIE »). Chaque étape et chaque mot se montre sur une vraie
  // feuille du projet d'exemple, composée par le cœur dans la langue de l'écran (`Request::Lesson`) ; le projet ouvert
  // n'y est pour rien. Contenu relu contre docs/01-domaine-rgie.md (agent expert-rgie, 11 novembre 2026) : chaque étape
  // cite son article ; ce qui est d'usage sans être exigé est dit comme tel.
  import { onMount, tick } from 'svelte';
  import { reference, t } from '../i18n';
  import { slidingPill } from '../motion';
  import { layingIcon, symbolSvg } from '../symbols.svelte';
  import SheetLook from './SheetLook.svelte';
  import type { CoreBridge } from '../bridge';
  import type { Lesson, View } from '../types';

  let { bridge, view, tab = $bindable('prepare'), ontour }: { bridge: CoreBridge; view: View; tab: 'prepare' | 'symbols' | 'glossary'; ontour: () => void } = $props();

  const TABS = ['prepare', 'glossary', 'symbols'] as const;
  const TAB_LABEL = { prepare: 'learn.prepare', symbols: 'learn.symbols', glossary: 'learn.glossary' };
  // Articles du RGIE Livre 1 (version 07), tous vérifiés sur le texte selon docs/01-domaine-rgie.md.
  const STEPS: string[][] = [['3.1.2.1 a'], ['3.1.2.2 a'], ['2.12', '3.1.2.3 a'], ['3.1.2.1 a'], ['3.1.2', '3.1.2.1 a'], ['3.1.2.1 a', '6.4.6.4 b.6'], ['3.1.2.1 a', '3.1.2.1 d']];
  const CHECKS: string[] = ['4.2.4.3 b', '4.2.4.3 b', '4.2.4.3 b', '5.3.5.2 b', 'tableau 4.11', '3.1.3.3 a'];
  const GLOSSARY = ['unifilaire', 'plan', 'board', 'circuit', 'point', 'light', 'socket', 'differential', 'breaker', 'rating', 'section', 'laying', 'dedicated', 'organism', 'titleblock'];
  /** Les lignes de « Préparer le contrôle » : les étapes, puis la vérification du tableau. Aussi les clés des cadres. */
  const PREPARE = [...STEPS.map((_, i) => `step.${i + 1}`), 'check'];

  // Les feuilles s'ajoutent aux textes : sans elles (cœur qui ne répond pas), la section se lit toujours.
  let lesson = $state.raw<Lesson | null>(null);
  onMount(() => { bridge.lesson().then((l) => (lesson = l)).catch(() => {}); });

  let step = $state(PREPARE[0]);
  let word = $state(GLOSSARY[0]);
  const list = $derived(tab === 'prepare' ? PREPARE : GLOSSARY);
  const current = $derived(tab === 'prepare' ? step : word);
  const at = $derived(list.indexOf(current));
  const frames = $derived(lesson?.frames.filter((f) => f.key === current) ?? []);
  const title = $derived(tab === 'glossary' ? t(`glossary.${word}`) : step === 'check' ? t('learn.checkBoard') : t(`learn.${step}`));
  const SHEET = { diagram: 'dossier.diagram', list: 'dossier.list', plan: 'dossier.plan', boards: 'dossier.board', pictures: 'dossier.pictures' };

  function pick(key: string) {
    if (tab === 'prepare') step = key; else word = key;
  }
  let listEl = $state<HTMLElement>();
  let shownEl = $state<HTMLElement>();
  /** La feuille est sous la liste (fenêtre étroite, texte agrandi) : ce qu'on vient de choisir n'est pas à l'écran. */
  const stacked = () => !!shownEl && !!listEl && shownEl.offsetTop >= listEl.offsetTop + listEl.offsetHeight;
  function choose(key: string) {
    pick(key);
    if (stacked()) shownEl!.scrollIntoView({ block: 'start', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
  }
  function onkeydown(e: KeyboardEvent) {
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: list.length - 1 }[e.key];
    if (to === undefined || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    const key = list[Math.min(list.length - 1, Math.max(0, to))];
    pick(key);
    listEl?.querySelector<HTMLElement>(`[data-key="${key}"]`)?.focus();
  }
  let moves = $state<HTMLElement>();
  /** « Précédent » et « Suivant » : au bout, le bouton s'éteint et l'autre reçoit le focus. La liste suit. */
  async function go(by: number) {
    const held = document.activeElement;
    pick(list[at + by]);
    await tick();
    if (!stacked()) listEl?.querySelector(`[data-key="${current}"]`)?.scrollIntoView({ block: 'nearest' });
    if (held instanceof HTMLButtonElement && held.disabled) moves?.querySelector<HTMLElement>('button:not(:disabled)')?.focus();
  }

  let query = $state('');
  const norm = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  type Sym = { key: string; name: string; official: string | null; svg: string };
  const FAMILIES = ['sockets', 'lighting', 'switches', 'kitchen', 'heating', 'energy', 'security', 'intercom', 'other'];
  const families = $derived.by((): { title: string; symbols: Sym[] }[] => {
    const all = FAMILIES.map((family) => ({
      title: t('category.' + family),
      symbols: view.catalog.filter((k) => k.category === family).map((k): Sym => ({ key: k.key, name: t('kind.' + k.key), official: k.official, svg: symbolSvg(k.key) })),
    }));
    // L'interrupteur intermédiaire (E9) n'est pas un élément à poser : il vient avec un va-et-vient.
    all[FAMILIES.indexOf('switches')].symbols.push({ key: 'control_intermediate', name: t('kind.control_intermediate'), official: 'E9', svg: symbolSvg('control_intermediate') });
    all.push({ title: t('category.board'), symbols: view.devices.map((d) => ({ key: 'device_' + d.key, name: t('kind.device_' + d.key), official: d.official, svg: symbolSvg('device_' + d.key) })) });
    all.push({ title: t('glossary.laying'), symbols: view.layings.map((l) => ({ key: 'laying_' + l.key, name: t('laying.' + l.key), official: l.official, svg: layingIcon(l.key) })) });
    const q = norm(query.trim());
    return all
      .map((f) => ({ ...f, symbols: q ? f.symbols.filter((s) => norm(s.name).includes(q) || norm(s.official ?? '').includes(q)) : f.symbols }))
      .filter((f) => f.symbols.length);
  });
</script>

{#snippet refs(all: string[])}
  <p class="refs">{all.map((r) => t('learn.ref', { ref: reference(r) })).join(' · ')}<span class="ok">✓ {t('learn.verified')}</span></p>
{/snippet}

<header>
  <h1>{t('learn.title')}</h1>
  <div class="seg" role="tablist" aria-label={t('learn.title')} use:slidingPill>
    {#each TABS as key}
      <button role="tab" aria-selected={tab === key} class:on={tab === key} onclick={() => (tab = key)}>{t(TAB_LABEL[key])}</button>
    {/each}
  </div>
  {#if tab === 'symbols'}<input type="search" bind:value={query} placeholder={t('learn.symbolsSearch')} aria-label={t('learn.symbolsSearch')} />{/if}
  <button class="tour" onclick={ontour}>{t('home.tour')}</button>
</header>

<div class="panel">
  {#if tab === 'symbols'}
    <div class="symbols">
      {#each families as f (f.title)}
        <section>
          <h2>{f.title}</h2>
          <ul>
            {#each f.symbols as s (s.key)}
              <li>
                <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html s.svg}</g></svg>
                <span>{s.name}</span>
                <small>{s.official ?? t('learn.inLegend')}</small>
              </li>
            {/each}
          </ul>
        </section>
      {:else}
        <p class="none">{t('library.none')}</p>
      {/each}
    </div>
    <p class="foot">{t('learn.symbolsFoot')}</p>
  {:else}
    <div class="two">
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <nav class="list" aria-label={t(TAB_LABEL[tab])} bind:this={listEl} {onkeydown}>
        {#if tab === 'prepare'}<h2>{t('learn.theDossier')}</h2>{/if}
        {#each list as key, i (key)}
          {#if key === 'check'}<h2>{t('learn.beforeVisit')}</h2>{/if}
          <button class="item" data-key={key} class:on={current === key} aria-current={current === key ? 'true' : undefined} onclick={() => choose(key)}>
            {#if tab === 'prepare'}<em aria-hidden="true">{key === 'check' ? '✓' : i + 1}</em>{/if}
            <span>{tab === 'glossary' ? t(`glossary.${key}`) : key === 'check' ? t('learn.checkBoard') : t(`learn.${key}`)}</span>
          </button>
        {/each}
        {#if tab === 'prepare'}<p class="usual">{t('learn.unsourced')}</p>{/if}
      </nav>
      <div class="shown" bind:this={shownEl}>
        <div class="looks" class:both={frames.length > 1}>
          {#if lesson}
            {#each frames as frame, i (i)}
              <SheetLook {lesson} {frame} label={t(SHEET[lesson.sheets[frame.sheet].part])} />
            {/each}
          {/if}
        </div>
        <div class="said">
          <div class="words" aria-live="polite">
            <h2>{title}</h2>
            {#if tab === 'glossary'}
              <p>{t(`glossary.${word}.def`)}</p>
            {:else if step === 'check'}
              <ul>
                {#each CHECKS as r, i}<li>{t(`learn.check.${i + 1}`)} <span class="ref">{t('learn.ref', { ref: reference(r) })}</span></li>{/each}
              </ul>
            {:else}
              <p>{t(`learn.${step}.text`)}</p>
              {@render refs(STEPS[at])}
            {/if}
          </div>
          {#if tab === 'prepare'}
            <div class="moves" bind:this={moves}>
              <button disabled={at === 0} onclick={() => go(-1)}>{t('learn.previous')}</button>
              <button class="primary" disabled={at === list.length - 1} onclick={() => go(1)}>{t('tour.next')}</button>
            </div>
          {/if}
        </div>
      </div>
    </div>
    {#if tab === 'prepare'}<p class="foot">{t('learn.decides')}</p>{/if}
  {/if}
</div>

<style>
  header { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; min-height: 72px; padding: 8px 12px 8px 32px; }
  h1 { margin: 0; font-size: 26px; font-weight: 680; letter-spacing: -0.035em; }
  .seg { display: flex; flex-wrap: wrap; gap: 2px; padding: 3px; border-radius: var(--radius); background: var(--fill); }
  .seg button { min-height: 40px; padding: 0 14px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 540; }
  .seg button:hover { color: var(--text); }
  .seg button.on { color: var(--text); font-weight: 620; }
  header input { flex: 1 1 110px; min-width: 0; max-width: 320px; margin-left: auto; }
  header input + .tour { margin-left: 0; }
  .tour { margin-left: auto; min-height: 40px; padding: 0 14px; border-color: transparent; background: transparent; font-size: 14px; color: var(--text-2); }
  .tour:hover { background: var(--hover); }

  .panel { flex: 1; min-height: 0; display: flex; flex-direction: column; margin: 0 var(--gap) var(--gap); overflow: hidden; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  .foot { flex: none; margin: 0; padding: 13px 20px; border-top: 1px solid var(--line); font-size: 14px; color: var(--muted); }
  .two { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(280px, 340px) minmax(0, 1fr); }
  .list { min-height: 0; overflow: auto; padding: 10px; border-right: 1px solid var(--line); }
  .list h2 { margin: 0; padding: 8px 12px 6px; font-size: 14px; font-weight: 600; color: var(--muted); }
  .list h2:not(:first-child) { margin-top: 12px; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 44px; padding: 8px 12px; border: 0; border-radius: var(--radius); background: transparent; text-align: left; white-space: normal; font-weight: 500; line-height: 1.3; }
  .item:hover { background: var(--hover); }
  .item.on { background: var(--accent-bg); font-weight: 600; }
  :global([data-contrast="more"]) .item.on { box-shadow: inset 0 0 0 2px var(--text); }
  .item em { flex: none; min-width: 18px; font-style: normal; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .item span { min-width: 0; overflow-wrap: anywhere; }
  .usual { margin: 16px 0 4px; padding: 0 12px; font-size: 14px; color: var(--muted); }

  .shown { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  /* Une feuille est du papier : blanche, quel que soit le réglage. */
  .looks { flex: 1; display: flex; min-height: 0; overflow: hidden; background: #fff; }
  .said { flex: none; display: flex; align-items: flex-end; gap: 12px 24px; max-height: 55%; overflow: auto; padding: 18px 24px 20px; border-top: 1px solid var(--line); }
  .words { flex: 1; min-width: 0; }
  .words h2 { margin: 0 0 4px; font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .words p, .words ul { max-width: 72ch; margin: 0; color: var(--text-2); }
  .words ul { padding: 0; list-style: none; }
  .words li { padding: 3px 0; }
  .refs, .ref { font-size: 14px; color: var(--muted); }
  .words .refs { margin-top: 6px; }
  .ref { margin-left: 6px; }
  .ok { margin-left: 12px; color: var(--ok); font-weight: 600; white-space: nowrap; }
  .moves { flex: none; display: flex; gap: 8px; }
  .moves button { min-height: 40px; padding: 0 16px; }

  .symbols { flex: 1; min-height: 0; overflow: auto; padding: 0 20px 24px; }
  .symbols h2 { position: sticky; top: 0; z-index: 1; margin: 0; padding: 18px 0 6px; background: var(--panel); font-size: 15px; font-weight: 650; }
  .symbols ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 270px), 1fr)); gap: 0 20px; margin: 0; padding: 0; list-style: none; }
  .symbols li { display: grid; grid-template-columns: 48px minmax(0, 1fr) auto; gap: 14px; align-items: center; min-height: 60px; border-bottom: 1px solid var(--line); line-height: 1.3; }
  .symbols svg { width: 48px; height: 48px; }
  .symbols small { font-size: 14px; color: var(--muted); }
  .sy { fill: none; stroke: var(--text); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: var(--text); }
  .sy :global(text) { fill: var(--text); stroke: none; font-family: system-ui, sans-serif; }
  .none { padding: 24px 0; color: var(--muted); }

  /* Moins de place, ou texte agrandi : la colonne se resserre, les boutons passent sous le texte ; puis la feuille passe
     sous la liste, et tout le panneau défile. */
  @container app (max-width: 1100px) {
    .two { grid-template-columns: 250px minmax(0, 1fr); }
    .said { flex-direction: column; align-items: stretch; }
    .moves { align-self: flex-end; }
  }
  @container app (max-width: 800px) {
    header { padding-left: 16px; }
    .seg button { padding: 0 10px; }
    .panel { overflow: auto; }
    .two { flex: none; display: block; }
    .list { overflow: visible; border-right: 0; border-bottom: 1px solid var(--line); }
    .looks { flex: none; height: 240px; }
    .said { max-height: none; }
    .symbols { flex: none; overflow: visible; }
    .symbols h2 { position: static; }
  }
</style>
