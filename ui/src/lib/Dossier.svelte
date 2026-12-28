<script lang="ts">
  // Étape « Dossier » : à gauche, ce que contient le dossier (chaque partie mène à sa première feuille, les facultatives
  // ont un interrupteur) ; à droite, l'aperçu des feuilles composées par le cœur (cadre, titre, légende, cartouche).
  // Le PDF est produit par le cœur à partir des mêmes feuilles : ce qu'on voit ici est ce qui sera imprimé.
  import { tick } from 'svelte';
  import { t } from './i18n';
  import { symbolMarkup, symbolName } from './symbols.svelte';
  import Unifilaire from './Unifilaire.svelte';
  import { canDraw } from './album';
  import { uiZoom } from './camera';
  import { pop, slidingPill } from './motion';
  import type { SheetPart, TrikkerNote, View } from './types';

  let { view, busy, notice, message, onpaper, onunit, onlabels, onsplit, onpictures, album, picture, onfix, onpdf, onlabelspdf, ontrikker, onfile, report, onclosereport, scrollY = 0, onscroll }: {
    view: View;
    /** Le PDF est en préparation. */
    busy: boolean;
    /** Confirmation après l'enregistrement du PDF (desktop). */
    notice: string;
    message: string;
    onpaper: (a3: boolean) => void;
    /** Sensibilités des différentiels écrites en mA (`true`) ou en A, sur le schéma et les feuilles (format 21). */
    onunit: (milliamps: boolean) => void;
    onlabels: (on: boolean) => Promise<unknown>;
    onsplit: (on: boolean) => Promise<unknown>;
    onpictures: (on: boolean) => void;
    /** Les images 3D en préparation (pièces faites, pièces en tout), `failed` si elles n'ont pas pu être dessinées. */
    album: { done: number; total: number } | 'failed' | null;
    picture: (key: string) => Promise<string>;
    onfix: () => void;
    onpdf: () => void;
    /** Un PDF des seules feuilles « Tableau et étiquettes ». */
    onlabelspdf: () => void;
    /** Produit le fichier Trikker (docs/adr/0029-export-trikker.md), ou une copie du projet. Absents pour le projet de
     * démonstration, qui ne sort pas d'Unifil. */
    ontrikker?: () => void;
    onfile?: () => void;
    /** Ce que le dernier fichier Trikker dit autrement que le projet ; `null` : rien à montrer. */
    report: TrikkerNote[] | null;
    onclosereport: () => void;
    scrollY?: number;
    onscroll?: (y: number) => void;
  } = $props();
  let pagesEl: HTMLElement;
  function rememberScroll(node: HTMLElement) {
    if (scrollY > 0) requestAnimationFrame(() => { node.scrollTop = scrollY; });
    const save = () => { onscroll?.(node.scrollTop); follow(); };
    node.addEventListener('scroll', save, { passive: true });
    return { destroy: () => { save(); node.removeEventListener('scroll', save); } };
  }

  const drawable = canDraw();
  const pictures = $derived(!!view.document.meta.dossier_pictures);
  /** Ce que la case des images 3D a à dire ; leur avancement est dans le toast (`AlbumToast.svelte`). */
  const albumNote = $derived(
    !drawable ? t('dossier.picturesUnable')
    : !pictures ? ''
    : !view.document.floors.some((f) => f.walls.length) ? t('dossier.picturesNoWalls')
    : album === 'failed' ? t('dossier.picturesFailed') : '');
  const errors = $derived(view.findings.filter((f) => f.severity === 'error').length);
  // Mutualise les dessins uniques de chaque feuille dans `<defs>` pour limiter le DOM SVG de l'aperçu dossier.
  const sheetSymbolDefs = $derived.by(() =>
    view.sheets.map((sheet, si) => {
      const index = new Map<string, string>();
      const list: { id: string; svg: string }[] = [];
      for (const item of sheet.items) {
        if (item.t !== 'symbol') continue;
        const name = symbolName(item.key);
        if (index.has(name)) continue;
        const id = `ds${si}-${list.length}`;
        index.set(name, `#${id}`);
        list.push({ id, svg: symbolMarkup(name) });
      }
      return { list, index };
    }),
  );
  /** La feuille qu'on lit (à partir de 0) : la dernière dont le haut a passé le tiers de la zone. */
  let current = $state(0);
  function follow() {
    if (!pagesEl) return;
    const box = pagesEl.getBoundingClientRect();
    const line = box.top + box.height * 0.35;
    let at = 0;
    [...pagesEl.children].forEach((p, i) => { if (p.getBoundingClientRect().top <= line) at = i; });
    current = at;
  }
  $effect(() => { void view.sheets; void zoom; tick().then(follow); });

  type Row = { part: SheetPart; label: string; first: number; count: number };
  const rows = $derived((['diagram', 'list', 'plan', 'boards', 'pictures'] as SheetPart[]).map((part): Row => ({
    part,
    label: t(({ diagram: 'dossier.diagram', list: 'dossier.list', plan: 'dossier.plan', boards: 'dossier.board', pictures: 'dossier.pictures' })[part]),
    first: view.sheets.findIndex((s) => s.part === part),
    count: view.sheets.filter((s) => s.part === part).length,
  })));
  const herePart = $derived(view.sheets[Math.min(current, view.sheets.length - 1)]?.part);
  const labelsOn = $derived(!!(view.document.meta.dossier_boards || view.document.meta.dossier_labels));

  /** Mène à une feuille. Les feuilles pas encore dessinées n'ont qu'une hauteur supposée : on vise plusieurs fois. */
  function goTo(i: number) {
    let left = 4;
    const aim = () => {
      const p = pagesEl?.children[i];
      if (!p) return;
      pagesEl.scrollTop += (p.getBoundingClientRect().top - pagesEl.getBoundingClientRect().top) / uiZoom() - 16;
      if (--left) requestAnimationFrame(aim);
    };
    aim();
  }
  /** Une feuille ajoutée se montre tout de suite. */
  async function turn(part: SheetPart, done: Promise<unknown>, on: boolean) {
    await done;
    await tick();
    const i = view.sheets.findIndex((s) => s.part === part);
    if (on && i >= 0) goTo(i);
  }

  /** Taille des feuilles à l'écran, 1 : la largeur de la zone. La feuille lue reste en place. */
  let zoom = $state(1);
  async function zoomBy(step: number) {
    const at = current;
    zoom = Math.min(2, Math.max(0.5, zoom + step));
    await tick();
    goTo(at);
  }

  let menuOpen = $state(false);
  let menuEl = $state<HTMLElement>();
  function menuKeys(node: HTMLElement) {
    const lines = () => [...node.querySelectorAll<HTMLElement>('button')];
    lines()[0]?.focus({ preventScroll: true });
    const onkey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault(); e.stopPropagation();
        menuOpen = false;
        menuEl?.querySelector<HTMLElement>(':scope > button')?.focus();
      } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault(); e.stopPropagation();
        const all = lines(), at = all.indexOf(e.target as HTMLElement);
        all[(at + (e.key === 'ArrowDown' ? 1 : -1) + all.length) % all.length]?.focus();
      }
    };
    node.addEventListener('keydown', onkey);
    return { destroy: () => node.removeEventListener('keydown', onkey) };
  }
  let picUrls = $state<Record<string, string>>({});
  $effect(() => {
    const keys = new Set<string>();
    for (const s of view.sheets) {
      for (const it of s.items) {
        if (it.t === 'image') keys.add(it.picture);
      }
    }
    for (const key of keys) {
      if (picUrls[key]) continue;
      picture(key).then((url) => {
        if (url) picUrls = { ...picUrls, [key]: url };
      });
    }
  });
</script>

<svelte:window onpointerdown={(e) => { if (menuOpen && !menuEl?.contains(e.target as Node)) menuOpen = false; }} />

{#snippet toggle(id: string, on: boolean, label: string, act: (on: boolean) => void, off = false)}
  <button class="sw" role="switch" data-switch={id} aria-checked={on} aria-label={label} disabled={off}
    aria-describedby={id === 'pictures' && albumNote ? 'album-note' : undefined} onclick={() => act(!on)}><i></i></button>
{/snippet}

<div class="wrap">
  <aside class="toc" aria-label={t('dossier.contents')}>
    <h2>{t('dossier.contents')}</h2>
    {#each rows as r (r.part)}
      {@const on = r.part === 'boards' ? labelsOn : r.part === 'pictures' ? pictures : true}
      {#snippet words()}
        <b>{r.label}</b>
        <span>
          {#if r.count}{t(r.count > 1 ? 'dossier.sheets' : 'dossier.sheet', { n: r.count })}
          {:else if r.part === 'plan'}{t('dossier.planNone')}
          {:else if r.part === 'boards'}{t('dossier.boardTip')}
          {:else if !on}{t('dossier.picturesTip')}
          {:else if !albumNote}{t('dossier.picturesBusy')}{/if}
        </span>
      {/snippet}
      <div class="row" class:here={r.count > 0 && herePart === r.part} class:off={!r.count}>
        {#if r.count}
          <button class="go" data-part={r.part} aria-current={herePart === r.part ? 'true' : undefined} onclick={() => goTo(r.first)}>{@render words()}</button>
        {:else}
          <div class="go">{@render words()}</div>
        {/if}
        {#if r.part === 'boards'}{@render toggle('labels', labelsOn, r.label, (v) => turn('boards', onlabels(v), v))}{/if}
        <!-- Sans WebGL 2, l'interrupteur ne s'active pas ; activé sur un autre ordinateur, il se coupe toujours. -->
        {#if r.part === 'pictures'}{@render toggle('pictures', pictures, r.label, onpictures, !drawable && !pictures)}{/if}
      </div>
      {#if r.part === 'plan' && r.count}
        <div class="sub" title={t('dossier.splitLightsTip')}><span>{t('dossier.splitLights')}</span>{@render toggle('split', !!view.document.meta.dossier_split_lights, t('dossier.splitLights'), (v) => turn('plan', onsplit(v), v))}</div>
      {:else if r.part === 'boards' && labelsOn}
        <button class="only" disabled={busy} onclick={onlabelspdf}>{t('dossier.labelsOnly')}</button>
      {:else if r.part === 'pictures' && albumNote}
        <p class="note" id="album-note">{albumNote}</p>
      {/if}
    {/each}

    <h2 class="next">{t('dossier.layout')}</h2>
    <div class="opt"><span id="opt-paper">{t('dossier.paper')}</span>
      <div class="seg" role="group" aria-labelledby="opt-paper" use:slidingPill>
        {#each [false, true] as a3 (a3)}<button class:on={!!view.document.meta.a3 === a3} aria-pressed={!!view.document.meta.a3 === a3} onclick={() => { if (!!view.document.meta.a3 !== a3) onpaper(a3); }}>{a3 ? 'A3' : 'A4'}</button>{/each}
      </div>
    </div>
    <div class="opt"><span id="opt-unit">{t('dossier.sensitivity')}</span>
      <div class="seg" role="group" aria-labelledby="opt-unit" use:slidingPill>
        {#each [false, true] as ma (ma)}<button class:on={!!view.document.meta.milliamps === ma} aria-pressed={!!view.document.meta.milliamps === ma} onclick={() => { if (!!view.document.meta.milliamps !== ma) onunit(ma); }}>{t(ma ? 'dossier.sensitivityMa' : 'dossier.sensitivityA')}</button>{/each}
      </div>
    </div>
  </aside>

  <div class="work">
  <div class="bar">
    <div class="states">
    {#if errors}
      <span class="state err"><i></i>{t(errors > 1 ? 'dossier.errors' : 'dossier.error', { n: errors })}</span>
      <button class="link" onclick={onfix}>{t('dossier.see')}</button>
    {:else}
      <span class="state ok"><i></i>{t('dossier.ready')}</span>
    {/if}
    {#if message}<span class="state err" role="alert"><i></i>{message}</span>{:else if notice}<span class="state ok" role="status"><i></i>{notice}</span>{/if}
    </div>
    <div class="acts">
      {#if ontrikker || onfile}
        <div class="menuwrap" bind:this={menuEl}>
          <button class="quiet" disabled={busy} aria-expanded={menuOpen} onclick={() => (menuOpen = !menuOpen)}>{t('dossier.formats')}</button>
          {#if menuOpen}
            <div class="menu glass" role="group" aria-label={t('dossier.formats')} use:menuKeys in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
              {#if ontrikker}<button onclick={() => { menuOpen = false; ontrikker(); }}>{t('dossier.trikker')}<small>{t('dossier.trikkerTip')}</small></button>{/if}
              {#if onfile}<button onclick={() => { menuOpen = false; onfile(); }}>{t('dossier.file')}<small>{t('dossier.fileTip')}</small></button>{/if}
            </div>
          {/if}
        </div>
      {/if}
      <button class="primary" disabled={busy} onclick={onpdf}>{busy ? t('dossier.pdfBusy') : t('dossier.pdf')}</button>
    </div>
  </div>

  {#if report}
    <!-- Ce qu'il faut vérifier dans Trikker : le format n'est pas publié, certaines choses y sont dites autrement. -->
    <section class="report" aria-labelledby="trikker-report">
      <div class="rhead">
        <h2 id="trikker-report">{t(report.length ? 'trikker.title' : 'trikker.none')}</h2>
        <button class="link" onclick={onclosereport}>{t('trikker.close')}</button>
      </div>
      {#if report.length}
        <ul>
          {#each report as n (n.code)}
            <li>{t('trikker.' + n.code)}{#if n.items.length}<span class="items"> · {n.items.join(', ')}</span>{/if}</li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}

  <div class="pages" style="--z: {zoom}" bind:this={pagesEl} use:rememberScroll>
    {#each view.sheets as sheet, i (i)}
      {@const defs = sheetSymbolDefs[i]}
      <svg viewBox="0 0 {sheet.width} {sheet.height}" class="page" class:upright={sheet.height > sheet.width} role="img" aria-label={t('block.page', { n: i + 1, total: view.sheets.length })}>
        {#if defs?.list.length}
          <defs>
            {#each defs.list as d (d.id)}<g id={d.id} class="sy-def">{@html d.svg}</g>{/each}
          </defs>
        {/if}
        {#if sheet.diagram && view.pages[sheet.diagram.page]}
          <Unifilaire scene={view.pages[sheet.diagram.page]} interactive={false} box={sheet.diagram} />
        {/if}
        {#each sheet.items as item}
          {#if item.t === 'rect'}
            <rect x={item.x} y={item.y} width={item.w} height={item.h} fill={item.fill ?? 'none'} stroke={item.stroke ?? 'none'} stroke-width={item.width} />
          {:else if item.t === 'line'}
            <line x1={item.x1} y1={item.y1} x2={item.x2} y2={item.y2} stroke={item.color} stroke-width={item.width} />
          {:else if item.t === 'text'}
            <text x={item.x} y={item.y} font-size={item.size} font-weight={item.bold ? 700 : 400} text-anchor={item.anchor} fill={item.color}
              transform={item.rotate ? `rotate(${item.rotate} ${item.x} ${item.y})` : undefined}>{item.text}</text>
          {:else if item.t === 'strokes'}
            <path d={item.lines.map((l) => 'M' + l.map((p) => p.join(' ')).join('L')).join('')} fill="none" stroke={item.color} stroke-width={item.width}
              stroke-dasharray={item.dashed ? '3 2.5' : undefined} stroke-linecap="round" stroke-linejoin="round" />
          {:else if item.t === 'symbol'}
            <g class="sy" transform="translate({item.x} {item.y}) scale({item.scale}){item.rotate ? ` rotate(${item.rotate} 20 20)` : ''}"><use href={defs?.index.get(symbolName(item.key))} /></g>
          {:else if item.t === 'image' && picUrls[item.picture]}
            <g transform="translate({item.x} {item.y}){item.rotate ? ` rotate(${item.rotate})` : ''}{item.mirror ? ' scale(-1 1)' : ''}">
              <image href={picUrls[item.picture]} x={-item.w / 2} y={-item.h / 2} width={item.w} height={item.h} preserveAspectRatio="none" />
            </g>
          {/if}
        {/each}
      </svg>
    {/each}
  </div>
  <div class="foot">
    <span class="count" role="status">{t('block.page', { n: Math.min(current + 1, view.sheets.length), total: view.sheets.length })}</span>
    <div class="zoom">
      <button title={t('zoom.out')} aria-label={t('zoom.out')} disabled={zoom <= 0.5} onclick={() => zoomBy(-0.25)}>−</button>
      <button title={t('zoom.in')} aria-label={t('zoom.in')} disabled={zoom >= 2} onclick={() => zoomBy(0.25)}>+</button>
    </div>
  </div>
  </div>
</div>

<style>
  .wrap { display: flex; gap: var(--gap); min-height: 0; }
  .toc, .work { min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); }
  .toc { flex: none; width: 320px; padding: 14px 10px; overflow: auto; }
  .toc h2 { margin: 0; padding: 0 10px 8px; font-size: 15px; font-weight: 650; }
  .toc h2.next { margin-top: 16px; padding-top: 16px; border-top: 1px solid var(--line); }
  .row { display: flex; align-items: center; gap: 8px; padding-right: 10px; border-radius: var(--radius); }
  .row.here { background: var(--accent-bg); }
  .go { display: block; flex: 1; min-width: 0; min-height: 54px; padding: 7px 10px; border: 0; border-radius: var(--radius); background: transparent; white-space: normal; text-align: left; font-size: 15px; font-weight: 400; line-height: 1.35; color: var(--text); }
  .row:not(.here) button.go:hover { background: var(--hover); }
  .row.here button.go:hover { background: transparent; }
  .go b { display: block; font-weight: 600; }
  .go span { font-size: 14px; color: var(--muted); }
  .off .go b { font-weight: 500; color: var(--text-2); }
  .sub { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 40px; padding: 0 10px; font-size: 14px; color: var(--text-2); }
  .only { min-height: 40px; padding: 0 10px; border: 0; background: transparent; font-size: 14px; text-decoration: underline; text-underline-offset: 3px; }
  .note { margin: 0; padding: 0 10px 8px; font-size: 14px; color: var(--muted); }
  .opt { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 4px 8px; min-height: 46px; padding: 4px 10px; }
  .seg { flex: none; display: flex; gap: 2px; padding: 2px; border-radius: var(--radius); background: var(--fill); }
  .seg button { min-height: 40px; padding: 0 12px; border: 0; border-radius: 8px; background: transparent; font-size: 14px; font-weight: 540; color: var(--muted); }
  .seg button.on { color: var(--text); font-weight: 620; }
  /* L'interrupteur se touche sur 40 px de haut ; son dessin en fait 26. */
  .sw { position: relative; flex: none; width: 42px; min-height: 40px; padding: 0; border: 0; background: transparent; }
  .sw:hover { background: transparent; }
  .sw::before { content: ''; position: absolute; inset: 7px 0; border: 1px solid var(--line-strong); border-radius: 99px; background: var(--panel); transition: background-color .15s var(--ease); }
  .sw i { position: absolute; left: 4px; top: 11px; width: 18px; height: 18px; border-radius: 50%; background: var(--line-strong); transition: transform .2s var(--ease); }
  .sw[aria-checked="true"]::before { border-color: var(--accent); background: var(--accent); }
  .sw[aria-checked="true"] i { background: #fff; transform: translateX(16px); }
  .sw:disabled { opacity: .4; }
  @media (prefers-reduced-motion: reduce) { .sw::before, .sw i { transition: none; } }
  @media (forced-colors: active) { .sw i { background: ButtonText; } .sw[aria-checked="true"]::before { background: Highlight; } .sw[aria-checked="true"] i { background: HighlightText; } }

  .work { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  /* L'état à gauche, l'unique action pleine à droite. */
  .bar { display: flex; align-items: center; gap: 8px 16px; min-height: 52px; padding: 6px 12px 6px 16px; border-bottom: 1px solid var(--line); }
  .states { flex: 1; display: flex; align-items: center; flex-wrap: wrap; gap: 4px 16px; min-width: 0; }
  .acts { flex: none; display: flex; gap: 8px; }
  .acts button { min-height: 40px; padding: 0 14px; font-size: 14px; }
  .quiet { border-color: transparent; background: transparent; }
  .quiet:hover:not(:disabled) { background: var(--hover); }
  .menuwrap { position: relative; }
  .menu { position: absolute; right: 0; top: calc(100% + 6px); z-index: 30; width: 260px; padding: 4px; background: #fff; transform-origin: top right; }
  .menu button { display: block; width: 100%; padding: 8px 10px; border: 0; border-radius: 8px; background: transparent; text-align: left; line-height: 1.35; font-weight: 600; }
  .menu button:hover { background: var(--hover); }
  .menu small { display: block; font-size: 14px; font-weight: 400; color: var(--muted); }
  .foot { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 48px; padding: 4px 12px 4px 16px; border-top: 1px solid var(--line); font-size: 14px; color: var(--text-2); }
  .zoom { flex: none; display: flex; border: 1px solid var(--line-strong); border-radius: var(--radius); overflow: hidden; }
  .zoom button { width: 40px; min-height: 38px; padding: 0; border: 0; border-radius: 0; background: transparent; font-size: 16px; }
  .zoom button:hover:not(:disabled) { background: var(--hover); }

  @container app (max-width: 1100px) { .toc { width: 272px; } }
  /* Fenêtre étroite, ou texte agrandi : le contenu se resserre, puis passe au-dessus des feuilles. */
  @container app (max-width: 800px) { .toc { width: 232px; padding: 14px 6px; } .bar { flex-wrap: wrap; } }
  @container app (max-width: 600px) {
    .wrap { flex-direction: column; }
    .toc { width: auto; max-height: 38%; }
    .work { flex: 1 1 0; }
  }
  .report { padding: 12px 24px 16px; border-bottom: 1px solid var(--line); background: var(--panel); max-height: 40vh; overflow: auto; }
  .rhead { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; }
  .report h2 { margin: 0 0 8px; font-size: 14px; font-weight: 600; }
  .report ul { margin: 0; padding-left: 18px; display: grid; gap: 4px; font-size: 14px; color: var(--text-2); }
  .report .items { color: var(--muted); }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .state.err i { background: var(--err); }
  .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 14px; font-weight: 600; }
  .link:hover { background: transparent; text-decoration: underline; }
  .pages { flex: 1; min-height: 0; overflow: auto; padding: 16px; background: var(--hover); }
  .page { display: block; margin: 0 auto 16px; width: calc(min(100%, 1120px) * var(--z)); height: auto; aspect-ratio: 1123 / 794; background: #fff; box-shadow: 0 0 0 1px var(--line), 0 1px 6px rgba(12, 13, 16, .12); content-visibility: auto; contain-intrinsic-size: auto 700px; }
  .page.upright { width: calc(min(70%, 760px) * var(--z)); aspect-ratio: 794 / 1123; contain-intrinsic-size: auto 1000px; }
  /* Même police que le PDF (Helvetica, ou ses équivalents métriques), pour que l'aperçu ne mente pas. */
  .page :global(svg text), .page text { font-family: Helvetica, Arial, "Liberation Sans", sans-serif; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy-def :global(.fill) { fill: #1b2330; }
  .sy-def :global(text) { fill: #1b2330; stroke: none; }
</style>
