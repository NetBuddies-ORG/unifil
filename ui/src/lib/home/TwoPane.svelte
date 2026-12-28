<script lang="ts" module>
  export interface Choice {
    key: string;
    title: string;
    /** Devant le titre : un numéro, une coche. */
    mark?: string;
    /** Sous le titre, en petit. */
    sub?: string;
    /** À droite du titre. */
    count?: number;
  }
</script>

<script lang="ts">
  // Une liste à gauche, ce qu'elle montre à droite. Les flèches du clavier parcourent la liste. Peu de place, ou texte
  // agrandi : la liste passe au-dessus, et ce qu'on vient de choisir vient à l'écran.
  import { untrack, type Snippet } from 'svelte';

  let { label, groups, current, onpick, note = '', slim = false, searching = false, children }: {
    label: string;
    groups: { title?: string; items: Choice[] }[];
    current: string;
    onpick: (key: string) => void;
    /** Un mot sous la liste. */
    note?: string;
    /** Des titres courts : une colonne plus étroite. */
    slim?: boolean;
    /** Une recherche est en cours : l'une sous l'autre, la liste laisse la place à ce qui est trouvé. */
    searching?: boolean;
    children: Snippet;
  } = $props();

  let listEl = $state<HTMLElement>();
  let shownEl = $state<HTMLElement>();
  const keys = $derived(groups.flatMap((g) => g.items.map((i) => i.key)));
  const row = (key: string) => listEl?.querySelector<HTMLElement>(`[data-key="${key}"]`);
  const stacked = () => !!shownEl && !!listEl && shownEl.offsetTop >= listEl.offsetTop + listEl.offsetHeight;

  // Choisi d'ailleurs (« Suivant ») : la liste suit.
  $effect(() => {
    const key = current;
    untrack(() => { if (!stacked()) row(key)?.scrollIntoView({ block: 'nearest' }); });
  });
  function choose(key: string) {
    onpick(key);
    if (stacked()) shownEl!.scrollIntoView({ block: 'start', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
  }
  function onkeydown(e: KeyboardEvent) {
    const at = keys.indexOf(current);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: keys.length - 1 }[e.key];
    if (to === undefined || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    const key = keys[Math.min(keys.length - 1, Math.max(0, to))];
    onpick(key);
    row(key)?.focus();
  }
</script>

<div class="two" class:slim class:searching>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <nav class="list" aria-label={label} bind:this={listEl} {onkeydown}>
    {#each groups as g, i (i)}
      {#if g.title}<h2>{g.title}</h2>{/if}
      {#each g.items as x (x.key)}
        <button class="item" data-key={x.key} class:on={current === x.key} aria-current={current === x.key ? 'true' : undefined} onclick={() => choose(x.key)}>
          {#if x.mark}<em aria-hidden="true">{x.mark}</em>{/if}
          <span class="t">{x.title}{#if x.sub}<small>{x.sub}</small>{/if}</span>
          {#if x.count !== undefined}<em class="count">{x.count}</em>{/if}
        </button>
      {/each}
    {/each}
    {#if note}<p>{note}</p>{/if}
  </nav>
  <div class="shown" bind:this={shownEl}>{@render children()}</div>
</div>

<style>
  .two { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(280px, 340px) minmax(0, 1fr); }
  .two.slim { grid-template-columns: 250px minmax(0, 1fr); }
  .list { min-height: 0; overflow: auto; padding: 10px; border-right: 1px solid var(--line); }
  h2 { margin: 0; padding: 8px 12px 6px; font-size: 14px; font-weight: 600; color: var(--muted); }
  h2:not(:first-child) { margin-top: 12px; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 44px; padding: 8px 12px; border: 0; border-radius: var(--radius); background: transparent; text-align: left; white-space: normal; font-weight: 500; line-height: 1.3; }
  .item:hover { background: var(--hover); }
  .item.on { background: var(--accent-bg); font-weight: 600; }
  :global([data-contrast="more"]) .item.on { box-shadow: inset 0 0 0 2px var(--text); }
  em { flex: none; min-width: 18px; font-style: normal; font-weight: 500; color: var(--muted); font-variant-numeric: tabular-nums; }
  .t { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .t small { display: block; margin-top: 2px; font-size: 14px; font-weight: 400; color: var(--muted); }
  .list p { margin: 16px 0 4px; padding: 0 12px; font-size: 14px; color: var(--muted); }
  .shown { display: flex; flex-direction: column; min-width: 0; min-height: 0; }

  @container app (max-width: 1100px) {
    .two { grid-template-columns: 250px minmax(0, 1fr); }
    .two.slim { grid-template-columns: 210px minmax(0, 1fr); }
  }
  @container app (max-width: 800px) {
    .two, .two.slim { flex: none; display: block; }
    .searching .list { display: none; }
    .list { overflow: visible; border-right: 0; border-bottom: 1px solid var(--line); }
  }
</style>
