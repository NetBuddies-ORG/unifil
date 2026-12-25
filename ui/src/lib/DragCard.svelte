<script lang="ts" module>
  /** Ce qu'on tient pendant un glisser : son dessin (venu du cœur, `View.symbols`) et son nom. */
  export type Held = { drawing: string; label: string };
  /** Un rectangle de l'écran, en pixels de la fenêtre. */
  export type Box = { x: number; y: number; w: number; h: number };
</script>

<script lang="ts">
  // La carte qui suit le pointeur pendant un glisser (docs/04-ux.md, « Mouvement », ligne « Glisser-déposer ») : la
  // même pour un symbole de la bibliothèque, un élément déplacé dans le schéma et un symbole à placer sur le plan.
  // Elle montre ce qu'on tient (dessin et nom), décalée du pointeur pour ne jamais cacher l'endroit visé, et dit si
  // le lâcher serait accepté. Au lâcher, elle rejoint la place réelle de l'élément, ou retourne d'où elle vient.
  // Seuls `transform` et `opacity` sont animés ; rien ne bouge si le système limite les animations.
  import { onDestroy, untrack } from 'svelte';
  import { uiZoom } from './camera';
  import { reducedMotion } from './motion';

  let { held, ok = false, adds = false }: {
    /** Ce qu'on tient, tant que le glisser dure ; `null` sinon. */
    held: Held | null;
    /** Le lâcher serait accepté ici. */
    ok?: boolean;
    /** Le lâcher ajouterait quelque chose (symbole de la bibliothèque, copie) : un « + » le dit. */
    adds?: boolean;
  } = $props();

  /** Écart entre le pointeur et le coin de la carte, en pixels. */
  const OFFSET = 14;
  const FLY_MS = 200;
  /** Sans suite donnée à `keep` (commande refusée, erreur), la carte ne reste pas à l'écran. */
  const KEEP_MS = 1500;

  /** Après le lâcher : ce que la carte montrait, gardé jusqu'à ce qu'elle ait rejoint sa place. */
  let kept = $state.raw<(Held & { ok: boolean; adds: boolean }) | null>(null);
  const shown = $derived(held ?? kept);
  const accepted = $derived(kept ? kept.ok : ok);
  const plus = $derived(kept ? kept.adds : adds);
  let el = $state<HTMLDivElement | null>(null);
  let at = { x: 0, y: 0 };
  let size = { w: 0, h: 0 };
  let flying = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let after: (() => void) | null = null;

  /** Sous le pointeur, à droite ; de l'autre côté si elle sortait de la fenêtre. */
  function place() {
    if (!el || flying) return;
    // La carte se place en pixels de mise en page ; le pointeur et la fenêtre sont ramenés à la même mesure.
    const z = uiZoom(), x = at.x / z, y = at.y / z;
    let left = x + OFFSET, top = y + OFFSET;
    if (left + size.w > window.innerWidth / z - 4) left = x - OFFSET - size.w;
    if (top + size.h > window.innerHeight / z - 4) top = y - OFFSET - size.h;
    el.style.transform = `translate3d(${left}px, ${top}px, 0)`;
  }
  /** La carte s'efface, et ce qui devait suivre son arrivée se fait. */
  function finish() {
    clearTimeout(timer);
    flying = false;
    kept = null;
    if (el) { el.style.transition = ''; el.style.opacity = ''; }
    const then = after;
    after = null;
    then?.();
  }
  // Mesurée une fois affichée, et quand ce qu'elle montre change : sa taille sert à la garder dans la fenêtre.
  $effect(() => {
    if (!el || !shown) return;
    void plus;
    size = { w: el.offsetWidth, h: el.offsetHeight };
    place();
  });
  // Un nouveau glisser commence pendant que la carte du précédent arrive : elle lui laisse la place.
  $effect.pre(() => { if (held) untrack(() => { if (kept) finish(); }); });
  onDestroy(() => clearTimeout(timer));

  /** Suit le pointeur (coordonnées de la fenêtre). */
  export function move(x: number, y: number) {
    at = { x, y };
    place();
  }
  /** Au lâcher, avant la fin du glisser : la carte reste où elle est, le temps de savoir où elle va (`land`, `hide`). */
  export function keep() {
    if (!held) return;
    clearTimeout(timer);
    kept = { ...held, ok, adds };
    timer = setTimeout(finish, KEEP_MS);
  }
  /** La carte rejoint `to` en s'effaçant, puis `then`. Sans `to`, ou si le système limite les animations : tout de suite. */
  export function land(to: Box | null, then?: () => void) {
    clearTimeout(timer);
    after = then ?? null;
    if (!el || !kept || !to || to.w <= 0 || to.h <= 0 || size.h <= 0 || reducedMotion()) { finish(); return; }
    flying = true;
    const z = uiZoom(), scale = Math.max(.5, Math.min(1, to.h / z / size.h));
    el.style.transition = `transform ${FLY_MS}ms var(--ease), opacity ${FLY_MS / 2}ms linear ${FLY_MS / 2}ms`;
    el.style.transform = `translate3d(${(to.x + to.w / 2) / z - size.w / 2}px, ${(to.y + to.h / 2) / z - size.h / 2}px, 0) scale(${scale})`;
    el.style.opacity = '0';
    timer = setTimeout(finish, FLY_MS + 30);
  }
  /** La carte disparaît tout de suite, sans suite (rien à rejoindre). */
  export function hide() {
    after = null;
    finish();
  }
</script>

{#if shown}
  <div class="card" class:ok={accepted} class:adds={plus} bind:this={el} aria-hidden="true">
    <svg class="symbol" viewBox="0 0 40 40"><g class="sy">{@html shown.drawing}</g></svg>
    <span class="name">{shown.label}</span>
    <svg class="plus" viewBox="0 0 16 16"><circle cx="8" cy="8" r="8" /><path d="M8 4.5v7M4.5 8h7" /></svg>
  </div>
{/if}

<style>
  /* Pâle tant que le lâcher ne serait pas accepté ; à l'encre, avec un halo volt, quand il le serait. */
  .card { position: fixed; left: 0; top: 0; z-index: 60; display: flex; align-items: center; gap: 8px; height: 40px; max-width: 280px; padding: 0 10px 0 6px; border-radius: var(--radius); background: #fff; box-shadow: 0 0 0 1px var(--line-strong), 0 12px 32px -16px rgba(20, 22, 40, .26); color: var(--text); font-size: 14px; font-weight: 560; white-space: nowrap; pointer-events: none; opacity: .6; will-change: transform; transition: opacity .12s var(--ease); animation: card-in .12s var(--ease); }
  .card.ok { opacity: 1; box-shadow: 0 0 0 1.5px var(--accent), 0 0 0 4.5px var(--volt), 0 12px 32px -16px rgba(20, 22, 40, .26); }
  @keyframes card-in { from { opacity: 0; } }
  .symbol { flex: none; width: 28px; height: 28px; }
  .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: currentColor; }
  .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }
  .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  /* Le « + » : de l'encre sur volt. Il garde sa place tant que le lâcher ajouterait quelque chose, pour que la carte
     ne change pas de largeur en passant sur une cible. */
  .plus { display: none; flex: none; width: 16px; height: 16px; visibility: hidden; }
  .card.adds .plus { display: block; }
  .card.adds.ok .plus { visibility: visible; }
  .plus circle { fill: var(--volt); }
  .plus path { fill: none; stroke: var(--accent); stroke-width: 1.8; stroke-linecap: round; }
</style>
