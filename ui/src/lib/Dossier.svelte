<script lang="ts">
  // Étape « Dossier » : l'aperçu des feuilles composées par le cœur (cadre, titre, légende, liste, cartouche).
  // Le PDF est produit par le cœur à partir des mêmes feuilles : ce qu'on voit ici est ce qui sera imprimé.
  import { t } from './i18n';
  import { symbolMarkup, symbolName } from './symbols.svelte';
  import Unifilaire from './Unifilaire.svelte';
  import { canDraw } from './album';
  import type { TrikkerNote, View } from './types';

  let { view, busy, notice, message, onpaper, onunit, onboards, onlabels, onsplit, onpictures, album, picture, onfix, onpdf, ontrikker, report, onclosereport, scrollY = 0, onscroll }: {
    view: View;
    /** Le PDF est en préparation. */
    busy: boolean;
    /** Confirmation après l'enregistrement du PDF (desktop). */
    notice: string;
    message: string;
    onpaper: (a3: boolean) => void;
    /** Sensibilités des différentiels écrites en mA (`true`) ou en A, sur le schéma et les feuilles (format 21). */
    onunit: (milliamps: boolean) => void;
    onboards: (on: boolean) => void;
    onlabels: (on: boolean) => void;
    onsplit: (on: boolean) => void;
    onpictures: (on: boolean) => void;
    /** Les images 3D en préparation (pièces faites, pièces en tout), `failed` si elles n'ont pas pu être dessinées. */
    album: { done: number; total: number } | 'failed' | null;
    picture: (key: string) => Promise<string>;
    onfix: () => void;
    onpdf: () => void;
    /** Produit le fichier Trikker (docs/adr/0029-export-trikker.md). */
    /** Absent pour le projet de démonstration, qui ne sort pas d'Unifil. */
    ontrikker?: () => void;
    /** Ce que le dernier fichier Trikker dit autrement que le projet ; `null` : rien à montrer. */
    report: TrikkerNote[] | null;
    onclosereport: () => void;
    scrollY?: number;
    onscroll?: (y: number) => void;
  } = $props();
  function rememberScroll(node: HTMLElement) {
    if (scrollY > 0) requestAnimationFrame(() => { node.scrollTop = scrollY; });
    const save = () => onscroll?.(node.scrollTop);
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

<div class="wrap">
  <div class="bar">
    <div class="status">
    {#if errors}
      <span class="state err"><i></i>{t(errors > 1 ? 'dossier.errors' : 'dossier.error', { n: errors })}</span>
      <button class="link" onclick={onfix}>{t('dossier.see')}</button>
    {:else}
      <span class="state ok"><i></i>{t('dossier.ready')}</span>
    {/if}
    {#if message}<span class="state err" role="alert"><i></i>{message}</span>{:else if notice}<span class="state ok" role="status"><i></i>{notice}</span>{/if}
    </div>
    <div class="acts">
      {#if ontrikker}<button disabled={busy} onclick={ontrikker}>{t('dossier.trikker')}</button>{/if}
      <button class="primary" disabled={busy} onclick={onpdf}>{busy ? t('dossier.pdfBusy') : t('dossier.pdf')}</button>
    </div>
    <div class="opts">
    <label>{t('dossier.paper')}
      <select value={view.document.meta.a3 ? 'A3' : 'A4'} onchange={(e) => onpaper(e.currentTarget.value === 'A3')}><option>A4</option><option>A3</option></select>
    </label>
    <label>{t('dossier.sensitivity')}
      <select value={view.document.meta.milliamps ? 'mA' : 'A'} onchange={(e) => onunit(e.currentTarget.value === 'mA')}>
        <option value="A">{t('dossier.sensitivityA')}</option><option value="mA">{t('dossier.sensitivityMa')}</option>
      </select>
    </label>
    <label class="chk"><input type="checkbox" checked={view.document.meta.dossier_boards} onchange={(e) => onboards(e.currentTarget.checked)} /> {t('dossier.includeBoards')}</label>
    <label class="chk"><input type="checkbox" checked={view.document.meta.dossier_labels} onchange={(e) => onlabels(e.currentTarget.checked)} /> {t('dossier.includeLabels')}</label>
    <label class="chk" title={t('dossier.splitLightsTip')}><input type="checkbox" checked={view.document.meta.dossier_split_lights} onchange={(e) => onsplit(e.currentTarget.checked)} /> {t('dossier.splitLights')}</label>
    <!-- Sans WebGL 2, la case ne se coche pas ; cochée sur un autre ordinateur, elle se décoche toujours. -->
    <label class="chk" title={t('dossier.picturesTip')}><input type="checkbox" checked={pictures} disabled={!drawable && !pictures} aria-describedby={albumNote ? 'album-note' : undefined} onchange={(e) => onpictures(e.currentTarget.checked)} /> {t('dossier.pictures')}</label>
    {#if albumNote}<span class="note" id="album-note">{albumNote}</span>{/if}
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

  <div class="pages" use:rememberScroll>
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
</div>

<style>
  .wrap { display: flex; flex-direction: column; min-height: 0; border-radius: var(--radius-lg); background: var(--panel); box-shadow: 0 0 0 1px var(--line); overflow: hidden; }
  /* Barre d'outils du dossier : l'état à gauche et l'unique action pleine à droite, toujours sur la première ligne ; les
     options dessous, seules à passer à la ligne quand la place manque. */
  .bar { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 8px 16px; min-height: 48px; padding: 6px 24px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .status { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 16px; min-width: 0; }
  .acts { display: flex; gap: 8px; }
  .opts { grid-column: 1 / -1; display: flex; align-items: center; flex-wrap: wrap; gap: 4px 20px; }
  .bar label.chk { gap: 6px; cursor: pointer; }
  .bar label { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--muted); }
  .note { font-size: 13px; color: var(--muted); }
  .bar select { min-height: 32px; font-size: 13px; }
  .bar button { min-height: 32px; padding: 0 12px; font-size: 13px; }
  .report { padding: 12px 24px 16px; border-bottom: 1px solid var(--line); background: var(--panel); max-height: 40vh; overflow: auto; }
  .rhead { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; }
  .report h2 { margin: 0 0 8px; font-size: 14px; font-weight: 600; }
  .report ul { margin: 0; padding-left: 18px; display: grid; gap: 4px; font-size: 13px; color: var(--text-2); }
  .report .items { color: var(--muted); }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .state i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }
  .state.err i { background: var(--err); }
  .link { min-height: 0; padding: 0; border: 0; background: transparent; color: var(--accent); font-size: 13px; font-weight: 600; }
  .link:hover { background: transparent; text-decoration: underline; }
  .pages { flex: 1; min-height: 0; overflow: auto; padding: 24px; }
  .page { display: block; margin: 0 auto 20px; width: min(1000px, 100%); height: auto; aspect-ratio: 1123 / 794; background: #fff; border: 1px solid var(--line-strong); box-shadow: 0 1px 3px rgba(17, 24, 39, .06); content-visibility: auto; contain-intrinsic-size: auto 700px; }
  .page.upright { width: min(707px, 100%); aspect-ratio: 794 / 1123; contain-intrinsic-size: auto 1000px; }
  /* Même police que le PDF (Helvetica, ou ses équivalents métriques), pour que l'aperçu ne mente pas. */
  .page :global(svg text), .page text { font-family: Helvetica, Arial, "Liberation Sans", sans-serif; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy-def :global(.fill) { fill: #1b2330; }
  .sy-def :global(text) { fill: #1b2330; stroke: none; }
</style>
