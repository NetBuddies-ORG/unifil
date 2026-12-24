<script lang="ts">
  // Bibliothèque latérale (docs/adr/0023-le-fil.md) : un rail de familles, chacune avec son premier symbole et un nom court,
  // et la liste de la famille choisie ; une recherche sans accents porte sur toutes les familles.
  // Un symbole se glisse sur le schéma ; un clic l'ajoute à l'endroit sélectionné.
  import { t } from './i18n';
  import { symbolSvg } from './symbols.svelte';
  import type { Device, Kind, Preset } from './types';

  let { catalog, presets = [], devices, held = null, onpick, ondragstart, oncollapse }: {
    catalog: Kind[];
    /** Raccourcis (« Prise étanche »…) : une prise posée avec ses options déjà réglées, rangée après les prises. */
    presets?: Preset[];
    devices: Device[];
    /** Le symbole qu'on est en train de glisser : sa ligne pâlit et reste en place, on voit d'où il vient. */
    held?: string | null;
    onpick: (key: string) => void;
    ondragstart: (key: string, event: PointerEvent) => void;
    /** Replie la bibliothèque pour laisser la place au schéma. */
    oncollapse: () => void;
  } = $props();

  const CATEGORIES = ['protection', 'sockets', 'lighting', 'switches', 'kitchen', 'heating', 'energy', 'security', 'intercom', 'board', 'other'];
  let query = $state('');
  /** La famille affichée : toujours une, jamais toutes repliées. */
  let open = $state('sockets');

  /** Le nom complet, précédé du nom court s'il ne le contient pas : on peut dire à voix haute ce qu'on lit à l'écran. */
  function spoken(category: string): string {
    const short = t('category.short.' + category), full = t('category.' + category);
    return norm(full).includes(norm(short)) ? full : `${short} : ${full}`;
  }

  const norm = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  // Les commandes (interrupteurs…) sont des éléments du catalogue (catégorie `switches`) ; les appareils de tableau
  // portent le préfixe de leur symbole.
  function keysOf(category: string): string[] {
    if (category === 'protection') return ['differential', 'circuit', 'surge_arrester'];
    if (category === 'board') return devices.map((d) => 'device_' + d.key);
    const keys = catalog.filter((k) => k.category === category).map((k) => k.key);
    if (category === 'sockets') keys.splice(1, 0, ...presets.map((p) => p.key));
    return keys;
  }
  const NOTES: Record<string, string> = { switches: 'library.noteControls', board: 'library.noteBoard' };
  const all = $derived(CATEGORIES.flatMap(keysOf));
  const hits = $derived(query.trim() ? all.filter((key) => norm(t('kind.' + key)).includes(norm(query.trim()))) : []);
</script>

{#snippet item(key: string)}
  <button class="item" class:held={held === key} data-kind={key} onclick={() => onpick(key)} onpointerdown={(e) => { if (e.button === 0) ondragstart(key, e); }}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key)}</g></svg>
    <span>{t('kind.' + key)}</span>
  </button>
{/snippet}

<div class="shell">
  <!-- Le rail : une icône par famille (son premier symbole) et son nom court ; le nom complet au survol et pour le lecteur d'écran. -->
  <nav class="rail" aria-label={t('library.title')}>
    {#each CATEGORIES as category}
      {@const first = keysOf(category)[0]}
      <button class="fam" class:on={!query.trim() && open === category} aria-pressed={!query.trim() && open === category}
        title={t('category.' + category)} aria-label={spoken(category)} onclick={() => { query = ''; open = category; }}>
        {#if first}<svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(first)}</g></svg>{/if}
        <span class="famname">{t('category.short.' + category)}</span>
      </button>
    {/each}
  </nav>
  <div class="col">
    <div class="head">
      <h2>{query.trim() ? t('library.title') : t('category.' + open)}</h2>
      <button class="quiet fold" title={t('library.hide')} aria-label={t('library.hide')} onclick={oncollapse}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
      </button>
    </div>
    <input type="search" bind:value={query} placeholder={t('library.search')} aria-label={t('library.search')} />
    <div class="body">
      {#if query.trim()}
        {#each hits as key (key)}{@render item(key)}{:else}<p class="hint">{t('library.none')}</p>{/each}
      {:else}
        {#if NOTES[open]}<p class="hint note">{t(NOTES[open])}</p>{/if}
        {#each keysOf(open) as key (key)}{@render item(key)}{/each}
      {/if}
    </div>
  </div>
</div>

<style>
  /* Le rail à gauche, la liste à droite ; la colonne garde toute la hauteur du panneau. */
  .shell { flex: 1; min-height: 0; display: grid; grid-template-columns: 82px minmax(0, 1fr); }
  .rail { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 8px 0; border-right: 1px solid var(--line); overflow: hidden auto; scrollbar-width: thin; }
  .fam { position: relative; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px; width: 74px; max-width: 100%; height: 50px; min-height: 0; padding: 0; border: 0; border-radius: var(--radius); background: transparent; color: var(--text); transition: background-color .14s var(--ease), color .14s var(--ease); }
  .fam:hover { background: rgba(12, 13, 16, .06); }
  .fam svg { width: 26px; height: 26px; }
  /* Comme le rail du Plan. */
  .famname { font-size: var(--label); font-weight: 560; line-height: 14px; white-space: nowrap; }
  /* La famille choisie : à l'encre, avec un repère volt sur le bord. */
  .fam::after { content: ""; position: absolute; left: -4px; top: 17px; width: 3px; height: 16px; border-radius: 2px; background: var(--volt); box-shadow: 0 0 0 1px var(--accent); opacity: 0; transform: scaleY(.3); transition: opacity .16s var(--ease), transform .18s var(--ease); pointer-events: none; }
  .fam.on { background: var(--accent); color: #fff; }
  .fam.on::after { opacity: 1; transform: scaleY(1); }
  .col { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 44px; padding: 0 6px 0 14px; }
  h2 { margin: 0; font-size: 14px; font-weight: 620; letter-spacing: -0.015em; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .fold { display: grid; place-items: center; width: 32px; min-height: 32px; padding: 0; transition: background-color .14s var(--ease), color .14s var(--ease); }
  .fold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  input { flex: none; margin: 0 10px 8px; min-height: 36px; border: 1px solid var(--line-strong); background: var(--panel); }
  .hint { margin: 8px 0 0; font-size: 14px; color: var(--muted); }
  .body { flex: 1; overflow: auto; padding: 0 6px 12px; }
  .body > .hint { padding: 0 8px; }
  .note { margin: 0 8px 6px; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 40px; padding: 2px 8px; border-color: transparent; border-radius: var(--radius); background: transparent; font-weight: 400; text-align: left; cursor: grab; user-select: none; touch-action: none; transition: background-color .12s var(--ease), opacity .15s var(--ease); }
  .item:hover { background: rgba(12, 13, 16, .055); border-color: transparent; }
  .item.held { opacity: .35; }
  .item svg { width: 28px; height: 28px; flex: none; }
  /* Deux lignes au plus : les noms longs (projecteurs, chauffage à accumulation) restent distincts. */
  .item span { min-width: 0; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; line-height: 1.25; }
  .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: currentColor; }
  .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
</style>
