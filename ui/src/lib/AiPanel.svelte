<script lang="ts">
  // L'assistant IA (docs/adr/0038-echange-avec-une-ia.md), un panneau à droite qui prend la place de la fiche et laisse
  // le schéma visible. Deux gestes, rien sur le réseau :
  // 1. copier un texte que l'utilisateur colle chez l'IA de son choix (le cœur l'écrit sans aucune donnée du cartouche) ;
  // 2. coller la réponse de l'IA : le cœur dit ce que ferait chaque changement et ce qu'il change à la vérification ;
  //    l'utilisateur coche, « Appliquer » fait les changements cochés en une seule étape annulable.
  // Un changement qui crée une erreur de la vérification n'est pas coché d'office. Cliquer un changement choisit son
  // élément sur le schéma. L'explication de l'IA s'affiche comme texte, jamais en HTML. Le composant reste monté quand
  // le panneau est fermé : la réponse collée et la relecture ne se perdent pas.
  import { reference, t } from './i18n';
  import type { AiProposal, Target } from './types';

  let { open, prepare, read, apply, onclose, onselect }: {
    open: boolean;
    /** Le texte pour l'IA, écrit par le cœur (`for_ai`), avec ce que l'utilisateur cherche. */
    prepare: (goal: string, question: string) => Promise<string>;
    /** Ce que ferait chaque changement de la réponse (`read_ai`), ou la clé du message d'erreur. */
    read: (text: string) => Promise<AiProposal[] | string>;
    /** Applique les changements cochés (`apply_ai`) et rend ce qu'il est advenu de chacun, ou la clé d'erreur. */
    apply: (text: string, accepted: number[]) => Promise<AiProposal[] | string>;
    onclose: () => void;
    /** Choisit l'élément d'un changement sur le schéma. */
    onselect: (target: Target) => void;
  } = $props();

  /** Ce que l'on peut demander en priorité : les mêmes clés que `ai::GOALS` dans le cœur, la première par défaut. */
  const GOALS = ['review', 'control', 'simplify', 'extend'] as const;
  let goal = $state<string>(GOALS[0]);
  let question = $state('');

  let status = $state<'idle' | 'busy' | 'copied' | 'failed'>('idle');
  /** Gardé quand la copie automatique échoue, pour que l'utilisateur le copie lui-même. */
  let fallback = $state('');
  let area = $state<HTMLTextAreaElement | null>(null);

  // Réponse de l'IA : collée, puis lue (relecture), puis appliquée (résultat).
  let answer = $state('');
  let proposals = $state<AiProposal[] | null>(null);
  let ticked = $state<Set<number>>(new Set());
  let applied = $state(false);
  let answerError = $state('');
  let working = $state(false);

  const appliedCount = $derived(proposals?.filter((p) => p.status === 'applied').length ?? 0);
  /** Les changements par circuit (`AiProposal.group`), dans l'ordre de leur première apparition ; ceux qui ne touchent
   * aucun élément connu à la fin. L'ordre d'application reste celui de la réponse. */
  const groups = $derived.by(() => {
    const byName = new Map<string, AiProposal[]>();
    for (const p of proposals ?? []) {
      const list = byName.get(p.group);
      if (list) list.push(p); else byName.set(p.group, [p]);
    }
    return [...byName].sort(([a], [b]) => Number(a === '') - Number(b === '')).map(([name, items]) => ({ name, items }));
  });
  const readyIndexes = $derived((proposals ?? []).filter((p) => p.status === 'ready').map((p) => p.index));
  const allTicked = $derived(readyIndexes.length > 0 && readyIndexes.every((i) => ticked.has(i)));
  /** « Tout cocher » prend aussi ce qui crée une erreur : c'est un choix de l'utilisateur. */
  function tickAll() { ticked = allTicked ? new Set() : new Set(readyIndexes); }
  /** Ce qui n'a pas pu être lu ni accepté dit quelle commande l'IA a écrite : elle sait alors quoi corriger. */
  const SHOW_KIND = new Set(['not_allowed', 'unreadable', 'missing_ref', 'refused']);
  const bringsError = (p: AiProposal) => p.effects.some((e) => e.added && e.severity === 'error');

  /** Un clic hors du panneau le ferme, sauf sur le bouton qui l'ouvre et, pendant une relecture, sur le schéma : on y
   * regarde l'élément d'un changement. */
  let panel = $state<HTMLElement | null>(null);
  function outside(e: PointerEvent) {
    if (!open || !panel) return;
    const el = e.target as Element;
    if (panel.contains(el) || el.closest?.('[data-ai-toggle]')) return;
    if (proposals && el.closest?.('[data-t]')) return;
    onclose();
  }

  async function copy() {
    status = 'busy';
    let text = '';
    try {
      text = await prepare(goal, question);
      await navigator.clipboard.writeText(text);
      status = 'copied';
      fallback = '';
    } catch {
      status = 'failed';
      fallback = text;
      queueMicrotask(() => { area?.focus(); area?.select(); });
    }
  }

  async function review() {
    working = true;
    answerError = '';
    const r = await read(answer);
    working = false;
    nudgeStatus = 'idle';
    if (typeof r === 'string') { answerError = r; return; }
    proposals = r;
    applied = false;
    ticked = new Set(r.filter((p) => p.status === 'ready' && !bringsError(p)).map((p) => p.index));
  }

  function tick(index: number, on: boolean) {
    const next = new Set(ticked);
    if (on) next.add(index); else next.delete(index);
    ticked = next;
  }

  async function confirm() {
    working = true;
    const r = await apply(answer, [...ticked]);
    working = false;
    if (typeof r === 'string') { answerError = r; return; }
    proposals = r;
    applied = true;
  }

  // La relance, quand l'IA n'a pas rendu ses changements dans le bloc attendu : un texte de l'interface, copié tel quel.
  let nudgeStatus = $state<'idle' | 'copied' | 'failed'>('idle');
  let nudgeArea = $state<HTMLTextAreaElement | null>(null);
  async function copyNudge() {
    try {
      await navigator.clipboard.writeText(t('ai.nudge'));
      nudgeStatus = 'copied';
    } catch {
      nudgeStatus = 'failed';
      queueMicrotask(() => { nudgeArea?.focus(); nudgeArea?.select(); });
    }
  }
  /** Un nouveau texte à copier après un changement du but ou de la question. */
  function asked() { if (status === 'copied') status = 'idle'; }

  function restart() {
    nudgeStatus = 'idle';
    answer = '';
    proposals = null;
    applied = false;
    answerError = '';
    status = 'idle';
  }
</script>

<svelte:window onpointerdown={outside} />

{#snippet nudge(help: string)}
  <div class="nudge">
    <p class="small">{help}</p>
    <button onclick={copyNudge}>{t('ai.nudgeCopy')}</button>
    {#if nudgeStatus === 'copied'}
      <p class="done" role="status">{t('ai.nudgeCopied')}</p>
    {:else if nudgeStatus === 'failed'}
      <p class="failed" role="alert">{t('ai.copyFailed')}</p>
      <textarea bind:this={nudgeArea} readonly rows="4" value={t('ai.nudge')}></textarea>
    {/if}
  </div>
{/snippet}

{#if open}
  <aside class="panel" bind:this={panel} aria-label={t('ai.panelTitle')}>
    <button class="quiet close" title={t('panel.close')} aria-label={t('panel.close')} onclick={onclose}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
    </button>
    <div class="pbody">
      <h2>{t('ai.panelTitle')}</h2>
      {#if proposals === null}
        <p class="small">{t('ai.panelIntro')}</p>
        <ol class="steps">
          <li class:copied={status === 'copied'}>
            <h3><span class="n" aria-hidden="true">1</span>{t('ai.step1')}</h3>
            <div class="goals" role="radiogroup" aria-label={t('ai.step1')}>
              {#each GOALS as g (g)}
                <label class="goal"><input type="radio" name="ai-goal" value={g} bind:group={goal} onchange={asked} />{t('ai.goal.' + g)}</label>
              {/each}
            </div>
            <label class="f">{t('ai.questionLabel')}
              <textarea bind:value={question} oninput={asked} rows="2" maxlength="1000" placeholder={t('ai.questionPlaceholder')}></textarea>
            </label>
            <p class="small">{t('ai.questionHelp')} {t('ai.panelPrivacy')}</p>
            <button class="primary" disabled={status === 'busy'} onclick={copy}>{t('ai.copy')}</button>
            {#if status === 'copied'}
              <p class="done" role="status">{t('ai.copied')}</p>
            {:else if status === 'failed'}
              <p class="failed" role="alert">{t('ai.copyFailed')}</p>
              {#if fallback}<textarea bind:this={area} readonly rows="6" value={fallback}></textarea>{/if}
            {/if}
          </li>
          <li>
            <h3><span class="n" aria-hidden="true">2</span>{t('ai.step2')}</h3>
            <p class="small">{t('ai.step2Help')}</p>
          </li>
          <li>
            <h3><span class="n" aria-hidden="true">3</span>{t('ai.step3')}</h3>
            <p class="small">{t('ai.pasteHelp')}</p>
            <textarea bind:value={answer} rows="6" placeholder={t('ai.pastePlaceholder')} aria-label={t('ai.paste')}></textarea>
            <!-- Sans bloc lisible, la relance dit déjà ce qui manque et quoi faire : pas de second message. -->
            {#if answerError === 'error.ai_answer_unreadable'}{@render nudge(t('ai.nudgeHelp'))}
            {:else if answerError}<p class="failed" role="alert">{t(answerError)}</p>{/if}
            <button disabled={!answer.trim() || working} onclick={review}>{t('ai.read')}</button>
          </li>
        </ol>
      {:else}
        {#if proposals.length === 0}
          <p>{t('ai.readNone')}</p>
          {@render nudge(t('ai.nudgeHelpNone'))}
        {:else if applied}
          <p class="done" role="status">{appliedCount > 0 ? t('ai.applied', { n: appliedCount }) : t('ai.appliedNone')}</p>
        {:else}
          <p class="small">{t('ai.reviewHelp')}</p>
        {/if}
        {#if !applied && readyIndexes.length > 1}
          <button class="link" onclick={tickAll}>{allTicked ? t('ai.untickAll') : t('ai.tickAll')}</button>
        {/if}
        {#each groups as g (g.name)}
          <section class="group">
            {#if groups.length > 1 || g.name}<h3>{g.name || t('ai.groupOther')}</h3>{/if}
            <ul class="changes">
              {#each g.items as p (p.index)}
                {@const ready = p.status === 'ready'}
                <li class:off={!ready && p.status !== 'applied'}>
                  <div class="head">
                    {#if !applied}
                      <input type="checkbox" aria-label={p.summary || t('aiChange.')} disabled={!ready} checked={ready && ticked.has(p.index)} onchange={(e) => tick(p.index, e.currentTarget.checked)} />
                    {/if}
                    {#if p.target}
                      {@const target = p.target}
                      <button class="what" title={t('ai.select')} onclick={() => onselect(target)}>{p.summary || t('aiChange.')}</button>
                    {:else}
                      <span class="what">{p.summary || t('aiChange.')}</span>
                    {/if}
                  </div>
                  {#if p.why}<span class="why">{p.why}</span>{/if}
                  {#each p.effects as f}
                    <span class="effect" class:bad={f.added && f.severity === 'error'} class:warn={f.added && f.severity === 'warning'} class:good={!f.added}>
                      {f.added ? t('ai.effectAdded', { text: f.sentence }) : t('ai.effectSolved', { text: f.sentence })}{#if f.reference}{' '}({t('findings.reference', { ref: reference(f.reference) })}){/if}
                    </span>
                  {/each}
                  {#if ready && !applied && bringsError(p) && !ticked.has(p.index)}
                    <span class="state">{t('ai.untickedError')}</span>
                  {/if}
                  {#if !ready}
                    <span class="state" class:ok={p.status === 'applied'}>{t('aiStatus.' + p.status)}{#if p.error} {t('error.' + p.error.code)}{/if}</span>
                  {/if}
                  {#if SHOW_KIND.has(p.status)}
                    <span class="kind">{p.kind ? t('ai.commandName', { name: p.kind }) : t('ai.commandNone')}</span>
                  {/if}
                </li>
              {/each}
            </ul>
          </section>
        {/each}
        {#if answerError}<p class="failed" role="alert">{t(answerError)}</p>{/if}
        <div class="row">
          {#if !applied && proposals.length > 0}
            <button class="primary" disabled={ticked.size === 0 || working} onclick={confirm}>{t('ai.apply', { n: ticked.size })}</button>
          {/if}
          <button onclick={restart}>{t('ai.back')}</button>
        </div>
      {/if}
      <p class="small warn">{t('ai.panelWarning')}</p>
    </div>
  </aside>
{/if}

<style>
  /* Comme la fiche (App.svelte) : un panneau de verre posé sur la droite du schéma, de la même largeur (PANEL_W). */
  aside.panel { position: absolute; top: var(--gap); right: var(--gap); bottom: var(--gap); z-index: 10; width: 336px; display: flex; flex-direction: column; border-radius: var(--radius-lg); overflow: hidden;
    background: rgba(255, 255, 255, .97); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); animation: slidein .22s var(--ease); }
  @keyframes slidein { from { transform: translateX(24px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  .close { position: absolute; z-index: 1; top: 6px; right: 6px; display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; background: var(--panel); }
  .close:hover { background: var(--hover); }
  .close svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .pbody { flex: 1; overflow: auto; padding: 16px 16px 12px; }
  h2 { margin: 4px 44px 8px 0; font-size: 16px; font-weight: 600; }
  h3 { margin: 20px 0 4px; font-size: 14px; font-weight: 600; }
  p { margin: 4px 0 8px; font-size: 14px; line-height: 1.45; color: var(--text); }
  .small { font-size: 13px; color: var(--text-2); }
  .primary { min-height: 40px; }
  .done { color: var(--ok); }
  .failed { color: var(--warn); }
  .warn { margin-top: 12px; }
  textarea { display: block; width: 100%; margin-bottom: 8px; font: 12px/1.4 var(--mono, ui-monospace, monospace); }
  .changes { list-style: none; margin: 4px 0 12px; padding: 0; }
  .changes li { display: grid; gap: 4px; padding: 10px 0; border-bottom: 1px solid var(--line); }
  .head { display: flex; align-items: flex-start; gap: 8px; }
  .head input { margin-top: 4px; }
  .what { flex: 1; min-height: 0; padding: 0; border: 0; background: transparent; font-size: 14px; font-weight: 500; line-height: 1.4; text-align: left; color: var(--text); }
  button.what:hover { text-decoration: underline; }
  li.off .what { color: var(--text-2); }
  .why, .effect, .state { padding-left: 24px; font-size: 13px; line-height: 1.4; color: var(--text-2); }
  .effect.bad { color: var(--err); }
  .effect.warn { color: #b45309; }
  .effect.good { color: var(--ok); }
  .state { color: var(--warn); }
  .state.ok { color: var(--ok); }
  .row { display: flex; gap: 8px; }
  .group h3 { margin: 12px 0 0; font-size: 13px; color: var(--text-2); }
  .group .changes { margin-top: 0; }
  .link { min-height: 32px; padding: 0; border: 0; background: transparent; font-size: 13px; color: var(--accent); text-decoration: underline; }
  .kind { padding-left: 24px; font: 12px/1.4 var(--mono, ui-monospace, monospace); color: var(--text-2); overflow-wrap: anywhere; }
  /* Trois étapes numérotées, dans l'ordre où on les fait ; la première se marque faite après la copie. */
  .steps { list-style: none; margin: 8px 0 0; padding: 0; }
  .steps > li { padding: 12px 0; border-top: 1px solid var(--line); }
  .steps h3 { display: flex; align-items: center; gap: 8px; margin: 0 0 8px; }
  .n { display: inline-grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; border: 1px solid var(--line); font-size: 12px; font-weight: 600; }
  .steps > li.copied .n { background: var(--accent); border-color: var(--accent); color: #fff; }
  .goals { display: grid; gap: 2px; margin-bottom: 8px; }
  .goal { display: flex; align-items: center; gap: 8px; min-height: 32px; font-size: 14px; }
  .f { display: grid; gap: 4px; font-size: 13px; color: var(--text-2); }
  .f textarea { margin-bottom: 0; font-family: var(--font); font-size: 14px; color: var(--text); }
  .nudge { margin: 4px 0 8px; padding: 8px 12px; border-radius: var(--radius); background: var(--hover); }
  .nudge p { margin-top: 0; }
</style>
