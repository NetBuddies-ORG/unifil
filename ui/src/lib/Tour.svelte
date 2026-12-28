<script lang="ts">
  // La visite guidée : huit arrêts sur des images des vrais écrans (maquette retenue du lot 5, docs/adr/0058-visite-guidee-en-images.md).
  // Elle s'ouvre seulement quand on la demande, ne crée ni n'ouvre aucun projet, et se quitte à tout moment.
  // Images et places : `pnpm tour:shots` (tools/tour/shots.mjs), à relancer quand un écran montré change.
  import { onMount, tick } from 'svelte';
  import { t } from './i18n';
  import { locale } from './locale.svelte';
  import spots from './tour/spots.gen.json';

  let { onclose, oncreate, onexample }: { onclose: () => void; oncreate: () => void; onexample: () => void } = $props();

  const IMAGES = import.meta.glob<string>('./tour/*.webp', { eager: true, query: '?url&no-inline', import: 'default' });
  const STOPS = [
    { chapter: 'project', image: 'project', spot: 'project' },
    { chapter: 'installation', image: 'schema', spot: 'library' },
    { chapter: 'installation', image: 'schema', spot: 'schema' },
    { chapter: 'installation', image: 'check', spot: 'check' },
    { chapter: 'installation', image: 'board', spot: 'board' },
    { chapter: 'plan', image: 'plan', spot: 'plan' },
    { chapter: 'plan', image: 'visit', spot: 'visit' },
    { chapter: 'dossier', image: 'dossier', spot: 'dossier' },
  ] as const;
  const CHAPTERS = ['project', 'installation', 'plan', 'dossier'] as const;
  const src = (image: string) => IMAGES[`./tour/${image}-${locale.code}.webp`];

  let i = $state(0);
  const over = $derived(i >= STOPS.length);
  const stop = $derived(STOPS[Math.min(i, STOPS.length - 1)]);
  const spot = $derived(spots[locale.code][stop.spot]);

  let dialog = $state<HTMLDialogElement>();
  let nextButton = $state<HTMLButtonElement>();
  let createButton = $state<HTMLButtonElement>();
  onMount(() => {
    dialog!.showModal();
    nextButton?.focus();
    // Les images suivantes arrivent pendant qu'on lit la première.
    for (const s of STOPS) new Image().src = src(s.image);
  });

  async function go(to: number) {
    const held = document.activeElement;
    const was = over;
    i = Math.max(0, Math.min(STOPS.length, to));
    await tick();
    // Le bouton qui vient de s'éteindre, ou de partir, passe le focus au suivant.
    if (over) createButton?.focus();
    else if (was || (held instanceof HTMLButtonElement && held.disabled)) nextButton?.focus();
  }
  function onkey(e: KeyboardEvent) {
    if (over || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === 'ArrowRight') go(i + 1);
    else if (e.key === 'ArrowLeft') go(i - 1);
    else return;
    e.preventDefault();
  }
  /** Fermée d'abord : le focus revient au bouton qui l'a ouverte, puis l'écran suivant le prend. */
  function leave(then?: () => void) {
    dialog!.close();
    then?.();
  }
</script>

<!-- Un vrai `<dialog>` : le reste de la page est hors de portée, et Échap ferme. -->
<dialog bind:this={dialog} aria-label={t('home.tour')} {onclose} onkeydown={onkey}>
  {#if over}
    <div class="end">
      <svg viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7" /><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" /><circle cx="9.4" cy="10.3" r="2.6" /></svg>
      <h2>{t('tour.end')}</h2>
      <p>{t('tour.end.text')}</p>
      <div class="acts">
        <button class="primary" bind:this={createButton} onclick={() => leave(oncreate)}>{t('tour.create')}</button>
        <button onclick={() => leave(onexample)}>{t('home.openExample')}</button>
        <button class="quiet" onclick={() => go(0)}>{t('tour.again')}</button>
        <button class="quiet" onclick={() => leave()}>{t('tour.close')}</button>
      </div>
    </div>
  {:else}
    <div class="stage">
      <div class="shot">
        <img src={src(stop.image)} alt="" />
        <div class="spot" style="left: {spot[0]}%; top: {spot[1]}%; width: {spot[2]}%; height: {spot[3]}%"></div>
      </div>
    </div>
    <div class="bar">
      <nav aria-label={t('tour.chapters')}>
        {#each CHAPTERS as c (c)}
          <button class:on={c === stop.chapter} aria-current={c === stop.chapter ? 'step' : undefined} onclick={() => go(STOPS.findIndex((s) => s.chapter === c))}>
            {t('step.' + c)}
            <span aria-hidden="true">{#each STOPS as s, n}{#if s.chapter === c}<i class:done={n <= i}></i>{/if}{/each}</span>
          </button>
        {/each}
      </nav>
      <div class="said" aria-live="polite">
        <span class="count">{t('tour.counter', { n: i + 1, total: STOPS.length })}</span>
        <h2>{t(`tour.${i + 1}`)}</h2>
        <p>{t(`tour.${i + 1}.text`)}</p>
      </div>
      <div class="acts">
        <button class="quiet" onclick={() => leave()}>{t('tour.quit')}</button>
        <button data-previous disabled={i === 0} onclick={() => go(i - 1)}>{t('learn.previous')}</button>
        <button class="primary" data-next bind:this={nextButton} onclick={() => go(i + 1)}>{i + 1 < STOPS.length ? t('tour.next') : t('tour.done')}</button>
      </div>
    </div>
  {/if}
</dialog>

<style>
  dialog { position: fixed; inset: 0; width: 100%; height: 100%; max-width: none; max-height: none; margin: 0; padding: var(--gap); border: 0; background: var(--paper); color: var(--text); overflow: auto; container-type: size; }
  dialog[open] { display: flex; flex-direction: column; gap: var(--gap); animation: come .18s var(--ease); }
  dialog::backdrop { background: var(--paper); }

  .stage { flex: 1; min-height: 160px; display: grid; place-items: center; overflow: hidden; border-radius: var(--radius-lg); background: #e4e4e1; container-type: size; }
  /* 16:9, aussi grande que la place le permet. */
  .shot { position: relative; overflow: hidden; width: min(100cqw, 177.78cqh); aspect-ratio: 16 / 9; background: #fff; }
  img { display: block; width: 100%; height: 100%; }
  .spot { position: absolute; border-radius: 12px; box-shadow: 0 0 0 3px var(--volt), 0 0 0 4000px rgba(12, 13, 16, .42); transition: left .3s var(--ease), top .3s var(--ease), width .3s var(--ease), height .3s var(--ease); }

  /* Les boutons ne bougent pas d'un arrêt à l'autre : le texte garde la place de deux lignes. */
  .bar { flex: none; display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 8px 28px; min-height: 92px; padding: 12px 16px; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  nav { display: flex; gap: 2px; }
  nav button { display: grid; align-content: center; justify-items: start; gap: 5px; min-height: 52px; padding: 0 10px; border: 0; background: transparent; color: var(--muted); font-weight: 500; }
  nav button:hover { background: var(--hover); }
  nav button.on { color: var(--text); font-weight: 650; }
  nav span { display: flex; gap: 3px; }
  i { width: 14px; height: 3px; border-radius: 2px; background: var(--line-strong); }
  i.done { background: var(--volt); }
  /* Contraste élevé : le gris devient noir ; un arrêt à venir se distingue par sa finesse. */
  :global([data-contrast='more']) i:not(.done) { height: 1px; margin-top: 1px; }
  .said { min-height: 68px; display: grid; align-content: center; }
  .count { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .said h2 { margin: 0; font-size: 18px; font-weight: 650; letter-spacing: -0.015em; }
  .said p { margin: 2px 0 0; line-height: 1.4; color: var(--text-2); }
  .acts { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; }
  .acts button { min-height: 40px; }
  .acts [data-next] { min-width: 116px; }

  .end { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 24px; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); text-align: center; }
  .end svg { width: 64px; height: 64px; }
  .end rect { fill: var(--accent); }
  .end path { fill: none; stroke: #fff; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .end circle { fill: var(--volt); }
  .end h2 { margin: 10px 0 0; font-size: 28px; font-weight: 680; letter-spacing: -0.025em; }
  .end p { margin: 0 0 12px; color: var(--text-2); }
  .end .acts { justify-content: center; }

  /* Peu de place, ou texte agrandi : le texte prend sa ligne. */
  @container (max-width: 1080px) {
    .bar { grid-template-columns: minmax(0, 1fr) auto; }
    .said { grid-column: 1 / -1; grid-row: 1; min-height: 72px; }
  }
  @container (max-width: 700px) {
    .bar { grid-template-columns: minmax(0, 1fr); gap: 6px; }
    nav { justify-content: space-between; }
    nav button { padding: 0 4px; min-height: 40px; }
  }
  @keyframes come { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { dialog[open] { animation: none; } .spot { transition: none; } }
</style>
