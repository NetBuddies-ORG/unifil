<script lang="ts">
  // Mini-carte du plan de position, alignée sur `Minimap.svelte` de l'étape Installation (« Le fil »).
  // Affiche les zones, murs, escaliers, symboles et la fenêtre visible ; un clic ou glisser recentre la vue.
  import type { PlanCamera } from './plan-snap';
  import type { PlanScene } from './types';

  let {
    plan,
    camera,
    roomWidth,
    roomHeight,
    label,
    hidden = false,
    selectedItemId = null,
    highlightedItemIds = null,
    onmove,
  }: {
    plan: PlanScene;
    camera: PlanCamera;
    roomWidth: number;
    roomHeight: number;
    label: string;
    hidden?: boolean;
    selectedItemId?: number | null;
    highlightedItemIds?: ReadonlySet<number> | null;
    onmove: (camera: PlanCamera) => void;
  } = $props();

  let dragging = false;
  let activePointer: number | null = null;
  const wallPaths = $derived.by(() => {
    const int: string[] = [], ext: string[] = [];
    for (const w of plan.walls) (w.kind === 'exterior' ? ext : int).push(`M${w.x1} ${w.y1}L${w.x2} ${w.y2}`);
    return { int: int.join(''), ext: ext.join('') };
  });

  const box = $derived.by(() => {
    const b = plan.bounds;
    return {
      x: b.x,
      y: b.y,
      w: Math.max(100, b.w),
      h: Math.max(100, b.h),
    };
  });

  const size = $derived.by(() => {
    const scale = Math.min(176 / box.w, 132 / box.h);
    return {
      width: Math.max(48, box.w * scale),
      height: Math.max(36, box.h * scale),
      dotR: Math.max(12, Math.min(28, 3.2 / Math.max(scale, 0.01))),
    };
  });

  const visible = $derived.by(() => {
    const visW = roomWidth / camera.k;
    const visH = roomHeight / camera.k;
    const x1 = Math.max(box.x, Math.min(box.x + box.w, camera.x));
    const y1 = Math.max(box.y, Math.min(box.y + box.h, camera.y));
    const x2 = Math.max(box.x, Math.min(box.x + box.w, camera.x + visW));
    const y2 = Math.max(box.y, Math.min(box.y + box.h, camera.y + visH));
    return {
      x: x1,
      y: y1,
      width: Math.max(0, x2 - x1),
      height: Math.max(0, y2 - y1),
    };
  });

  function moveToPointer(event: PointerEvent) {
    const svg = (event.currentTarget as HTMLButtonElement).querySelector('svg');
    if (!svg) return;
    const rect = svg.getBoundingClientRect();
    const rx = Math.max(0, Math.min(1, (event.clientX - rect.left) / Math.max(1, rect.width)));
    const ry = Math.max(0, Math.min(1, (event.clientY - rect.top) / Math.max(1, rect.height)));
    const wx = box.x + rx * box.w;
    const wy = box.y + ry * box.h;
    onmove({
      k: camera.k,
      x: wx - roomWidth / (2 * camera.k),
      y: wy - roomHeight / (2 * camera.k),
    });
  }

  function pointerDown(event: PointerEvent) {
    event.preventDefault();
    event.stopPropagation();
    dragging = true;
    activePointer = event.pointerId;
    (event.currentTarget as HTMLButtonElement).setPointerCapture(event.pointerId);
    moveToPointer(event);
  }

  function pointerMove(event: PointerEvent) {
    event.stopPropagation();
    if (dragging && event.pointerId === activePointer) moveToPointer(event);
  }

  function pointerUp(event: PointerEvent) {
    event.stopPropagation();
    if (event.pointerId === activePointer) {
      dragging = false;
      activePointer = null;
    }
  }

  function keyMove(event: KeyboardEvent) {
    const step = (Math.min(roomWidth, roomHeight) * 0.2) / camera.k;
    let x = camera.x, y = camera.y;
    if (event.key === 'ArrowLeft') x -= step;
    else if (event.key === 'ArrowRight') x += step;
    else if (event.key === 'ArrowUp') y -= step;
    else if (event.key === 'ArrowDown') y += step;
    else return;
    event.preventDefault();
    event.stopPropagation();
    onmove({ k: camera.k, x, y });
  }
</script>

<button
  type="button"
  class="minimap"
  class:hidden
  aria-hidden={hidden || undefined}
  tabindex={hidden ? -1 : undefined}
  aria-label={label}
  title={label}
  onpointerdown={pointerDown}
  onpointermove={pointerMove}
  onpointerup={pointerUp}
  onpointercancel={pointerUp}
  onclick={(event) => event.stopPropagation()}
  onkeydown={keyMove}
>
  <svg
    aria-hidden="true"
    viewBox={`${box.x} ${box.y} ${box.w} ${box.h}`}
    width={size.width}
    height={size.height}
  >
    {#each plan.zones as z (z.id)}
      <polygon class="mzone" fill={z.fill} points={z.corners.map((c) => c.join(',')).join(' ')} />
    {/each}
    {#each plan.stairs as s (s.id)}
      <polygon class="mstair" points={s.outline.map((c) => c.join(',')).join(' ')} />
    {/each}
    {#if wallPaths.int}
      <path class="mwall" d={wallPaths.int} vector-effect="non-scaling-stroke" />
    {/if}
    {#if wallPaths.ext}
      <path class="mwall ext" d={wallPaths.ext} vector-effect="non-scaling-stroke" />
    {/if}
    {#each plan.items as it (it.id)}
      {@const isSel = it.id === selectedItemId}
      {@const isHl = highlightedItemIds ? highlightedItemIds.has(it.id) : false}
      {@const isDim = highlightedItemIds ? !isHl : false}
      <circle
        class="mitem"
        class:sel={isSel}
        class:hl={isHl}
        class:dim={isDim}
        cx={it.x}
        cy={it.y}
        r={isSel || isHl ? size.dotR * 1.35 : size.dotR}
      />
    {/each}
    <rect
      class="visible"
      x={visible.x}
      y={visible.y}
      width={visible.width}
      height={visible.height}
      vector-effect="non-scaling-stroke"
    />
  </svg>
</button>

<style>
  .minimap { position: absolute; z-index: 8; left: 16px; bottom: 16px; display: grid; place-items: center; min-height: 0; padding: 8px; border: 1px solid var(--line); border-radius: var(--radius); background: rgba(255, 255, 255, .95); box-shadow: var(--glass-shadow); cursor: crosshair; opacity: 1; transform: none; transition: opacity .16s var(--ease), transform .16s var(--ease), visibility 0s linear 0s; animation: minimap-in .16s var(--ease); }
  .minimap.hidden { opacity: 0; transform: translateY(6px) scale(.97); visibility: hidden; pointer-events: none; transition: opacity .14s var(--ease), transform .14s var(--ease), visibility 0s linear .14s; }
  @keyframes minimap-in { from { opacity: 0; transform: translateY(6px) scale(.97); } }
  @media (prefers-reduced-motion: reduce) { .minimap { animation: none; transition: none; } .minimap.hidden { transform: none; } }
  svg { display: block; max-width: 176px; max-height: 132px; overflow: hidden; touch-action: none; cursor: crosshair; }
  .mzone { fill-opacity: .42; stroke: none; }
  .mstair { fill: #e6ebf2; stroke: var(--mini); stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .mwall { fill: none; stroke: var(--mini); stroke-width: 1.2px; stroke-linecap: round; }
  .mwall.ext { stroke: #4b5565; stroke-width: 2px; }
  .mitem { fill: #1b2330; }
  .mitem.dim { opacity: .22; }
  .mitem.hl { fill: #2563eb; }
  .mitem.sel { fill: var(--volt); stroke: var(--accent); stroke-width: 1.2px; vector-effect: non-scaling-stroke; }
  .visible { fill: rgba(55, 105, 190, .14); stroke: #3769be; stroke-width: 1.5px; }
</style>
