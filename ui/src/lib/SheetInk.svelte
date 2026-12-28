<svelte:options namespace="svg" />

<script lang="ts">
  // Le contenu d'une feuille composée par le cœur (`Sheet`) : schéma, traits, textes, symboles, images. À poser dans un
  // `<svg>` aux unités de la feuille (étape « Dossier », section « Apprendre »). Rien n'est calculé ici.
  import { symbolMarkup, symbolName } from './symbols.svelte';
  import Unifilaire from './Unifilaire.svelte';
  import type { Scene, Sheet } from './types';

  let { sheet, page = null, symbols = null, pictures = {} }: {
    sheet: Sheet;
    /** Le schéma que porte la feuille (`sheet.diagram`). */
    page?: Scene | null;
    /** Les dessins d'un autre document que celui de la vue, venus du cœur avec ses feuilles. */
    symbols?: Record<string, string> | null;
    /** Les images de la feuille, par clé ; celle qui manque n'est pas dessinée. */
    pictures?: Record<string, string>;
  } = $props();

  const uid = $props.id();
  // Chaque dessin n'est écrit qu'une fois dans `<defs>`, pour alléger la page.
  const defs = $derived.by(() => {
    const index = new Map<string, string>();
    const list: { id: string; svg: string }[] = [];
    for (const item of sheet.items) {
      if (item.t !== 'symbol') continue;
      const name = symbolName(item.key);
      if (index.has(name)) continue;
      const id = `${uid}-${list.length}`;
      index.set(name, `#${id}`);
      list.push({ id, svg: symbols?.[name] ?? symbolMarkup(name) });
    }
    return { list, index };
  });
</script>

<g class="ink">
  {#if defs.list.length}
    <defs>
      {#each defs.list as d (d.id)}<g id={d.id} class="sy-def">{@html d.svg}</g>{/each}
    </defs>
  {/if}
  {#if sheet.diagram && page}
    <Unifilaire scene={page} {symbols} interactive={false} box={sheet.diagram} />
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
    {:else if item.t === 'zone'}
      <polygon points={item.points.map((p) => p.join(',')).join(' ')} fill={item.fill} fill-opacity="0.5" />
    {:else if item.t === 'symbol'}
      <g class="sy" transform="translate({item.x} {item.y}) scale({item.scale}){item.rotate ? ` rotate(${item.rotate} 20 20)` : ''}"><use href={defs.index.get(symbolName(item.key))} /></g>
    {:else if item.t === 'image' && pictures[item.picture]}
      <g transform="translate({item.x} {item.y}){item.rotate ? ` rotate(${item.rotate})` : ''}{item.mirror ? ' scale(-1 1)' : ''}">
        <image href={pictures[item.picture]} x={-item.w / 2} y={-item.h / 2} width={item.w} height={item.h} preserveAspectRatio="none" />
      </g>
    {/if}
  {/each}
</g>

<style>
  /* Même police que le PDF (Helvetica, ou ses équivalents métriques), pour que l'aperçu ne mente pas. */
  .ink :global(svg text), .ink text { font-family: Helvetica, Arial, "Liberation Sans", sans-serif; }
  .sy { fill: none; stroke: #1b2330; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sy-def :global(.fill) { fill: #1b2330; }
  .sy-def :global(text) { fill: #1b2330; stroke: none; }
</style>
