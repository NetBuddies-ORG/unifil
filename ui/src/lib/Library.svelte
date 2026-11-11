<script lang="ts">
  // Bibliothèque latérale : liste par catégories (une seule ouverte), recherche sans accents.
  // Un symbole se glisse sur le schéma ; un clic l'ajoute à l'endroit sélectionné.
  import { t } from './i18n';
  import { symbolSvg } from './symbols.svelte';
  import type { Control, Device, Kind } from './types';

  let { catalog, controls, devices, onpick, ondragstart, oncollapse }: {
    catalog: Kind[];
    controls: Control[];
    devices: Device[];
    onpick: (key: string) => void;
    ondragstart: (key: string, event: PointerEvent) => void;
    /** Replie la bibliothèque pour laisser la place au schéma. */
    oncollapse: () => void;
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
  <div class="title">
    <h2>{t('library.title')}</h2>
    <button class="quiet fold" title={t('library.hide')} aria-label={t('library.hide')} onclick={oncollapse}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
    </button>
  </div>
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
          <svg class="chev" class:open={open === category} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{t('category.' + category)}<span class="count">{keysOf(category).length}</span>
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
  .head { padding: 16px 16px 12px; border-bottom: 1px solid var(--line); }
  .title { display: flex; align-items: center; justify-content: space-between; margin: -6px -8px 6px 0; }
  h2 { margin: 0; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .fold { display: grid; place-items: center; width: 32px; min-height: 32px; padding: 0; }
  .fold svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  input { width: 100%; min-height: 36px; }
  .hint { margin: 8px 0 0; font-size: 13px; color: var(--muted); }
  .body { flex: 1; overflow: auto; padding: 0 8px 12px; }
  .body > .hint { padding: 8px; }
  .note { margin: 0 8px 6px; }
  section { border-bottom: 1px solid var(--line); }
  .cat { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; gap: 8px; width: 100%; min-height: 40px; padding: 0 8px; border: 0; border-radius: 0; background: var(--panel); font-weight: 600; text-align: left; color: var(--text-2); }
  .cat:hover { background: var(--panel); color: var(--text); }
  .cat.open { color: var(--text); }
  .chev { flex: none; width: 14px; height: 14px; fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform .12s ease; }
  .chev.open { transform: rotate(90deg); }
  .count { margin-left: auto; font-size: 13px; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 40px; padding: 2px 8px; border-color: transparent; background: transparent; font-weight: 400; text-align: left; cursor: grab; user-select: none; touch-action: none; }
  .item:hover { background: var(--hover); border-color: transparent; }
  .item svg { width: 28px; height: 28px; flex: none; }
  .item span { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: currentColor; }
  .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
</style>
