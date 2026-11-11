<script lang="ts">
  // Bibliothèque latérale : liste par catégories (une seule ouverte), recherche sans accents.
  // Un symbole se glisse sur le schéma ; un clic l'ajoute à l'endroit sélectionné.
  import { t } from './i18n';
  import { symbolSvg } from './symbols.svelte';
  import type { Control, Device, Kind } from './types';

  let { catalog, controls, devices, onpick, ondragstart }: {
    catalog: Kind[];
    controls: Control[];
    devices: Device[];
    onpick: (key: string) => void;
    ondragstart: (key: string, event: PointerEvent) => void;
  } = $props();

  const CATEGORIES = ['protection', 'sockets', 'lighting', 'controls', 'kitchen', 'heating', 'energy', 'board', 'other'];
  let query = $state('');
  let open = $state('sockets');

  const norm = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  // Les clés des commandes et des appareils de tableau portent un préfixe, comme leurs symboles.
  function keysOf(category: string): string[] {
    if (category === 'protection') return ['differential', 'circuit', 'surge_arrester'];
    if (category === 'controls') return controls.map((c) => 'control_' + c.key);
    if (category === 'board') return devices.map((d) => 'device_' + d.key);
    return catalog.filter((k) => k.category === category).map((k) => k.key);
  }
  const NOTES: Record<string, string> = { controls: 'library.noteControls', board: 'library.noteBoard' };
  const all = $derived(CATEGORIES.flatMap(keysOf));
  const hits = $derived(query.trim() ? all.filter((key) => norm(t('kind.' + key)).includes(norm(query.trim()))) : []);
</script>

{#snippet item(key: string)}
  <button class="item" data-kind={key} onclick={() => onpick(key)} onpointerdown={(e) => { if (e.button === 0) ondragstart(key, e); }}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key)}</g></svg>
    <span>{t('kind.' + key)}</span>
  </button>
{/snippet}

<div class="head">
  <h2>{t('library.title')}</h2>
  <input type="search" bind:value={query} placeholder={t('library.search')} aria-label={t('library.search')} />
  <p class="hint">{t('library.hint')}</p>
</div>
<div class="body">
  {#if query.trim()}
    {#each hits as key (key)}{@render item(key)}{:else}<p class="hint">{t('library.none')}</p>{/each}
  {:else}
    {#each CATEGORIES as category}
      <section>
        <button class="cat" class:open={open === category} aria-expanded={open === category} onclick={() => (open = open === category ? '' : category)}>
          <span class="chev">{open === category ? '▾' : '▸'}</span>{t('category.' + category)}<span class="count">{keysOf(category).length}</span>
        </button>
        {#if open === category}
          {#if NOTES[category]}<p class="hint note">{t(NOTES[category])}</p>{/if}
          {#each keysOf(category) as key (key)}{@render item(key)}{/each}
        {/if}
      </section>
    {/each}
  {/if}
</div>

<style>
  .head { padding: 12px 12px 8px; border-bottom: 1px solid var(--line); }
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: .08em; color: var(--muted); margin: 0 0 8px; }
  input { width: 100%; }
  .hint { color: var(--muted); font-size: 13px; margin: 8px 0 0; }
  .body { flex: 1; overflow: auto; padding: 0 12px 12px; }
  .body > .hint { padding: 8px 0; }
  .note { margin: 0 0 6px; }
  section { border-bottom: 1px solid var(--line); }
  .cat { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 44px; padding: 0; border: 0; background: var(--panel); font-weight: 600; text-align: left; position: sticky; top: 0; z-index: 1; }
  .cat.open { color: var(--accent); }
  .chev { width: 12px; color: var(--muted); }
  .count { margin-left: auto; font-weight: 400; font-size: 12px; color: var(--muted); }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 42px; padding: 2px 6px; border-color: transparent; background: transparent; font-size: 14.5px; text-align: left; cursor: grab; user-select: none; touch-action: none; }
  .item:hover { background: var(--accent-bg); border-color: transparent; }
  .item svg { width: 30px; height: 30px; flex: none; }
  .item span { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: currentColor; }
  .sy :global(text) { fill: currentColor; stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
</style>
