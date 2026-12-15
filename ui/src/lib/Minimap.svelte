<script lang="ts">
  import type { Camera } from './camera';
  import type { Scene } from './types';

  let {
    scene,
    camera,
    roomWidth,
    roomHeight,
    label,
    hidden = false,
    onmove,
  }: {
    scene: Scene;
    camera: Camera;
    roomWidth: number;
    roomHeight: number;
    label: string;
    hidden?: boolean;
    onmove: (camera: Camera) => void;
  } = $props();

  let dragging = false;
  let activePointer: number | null = null;
  const linePaths = $derived.by(() => {
    const byClass = new Map<string, string[]>();
    for (const l of scene.lines) {
      let arr = byClass.get(l.class);
      if (!arr) { arr = []; byClass.set(l.class, arr); }
      arr.push(`M${l.x1} ${l.y1}L${l.x2} ${l.y2}`);
    }
    return [...byClass.entries()].map(([cls, parts]) => ({ cls, d: parts.join('') }));
  });
  const size = $derived.by(() => {
    const width = Math.max(1, scene.width);
    const height = Math.max(1, scene.height);
    const scale = Math.min(180 / width, 180 / height);
    return { width: width * scale, height: height * scale };
  });
  const visible = $derived.by(() => {
    const left = -camera.x / camera.k;
    const top = -camera.y / camera.k;
    const x = Math.max(0, Math.min(scene.width, left));
    const y = Math.max(0, Math.min(scene.height, top));
    return {
      x,
      y,
      width: Math.max(0, Math.min(scene.width, left + roomWidth / camera.k) - x),
      height: Math.max(0, Math.min(scene.height, top + roomHeight / camera.k) - y),
    };
  });

  function moveToPointer(event: PointerEvent) {
    const rect = (event.currentTarget as HTMLButtonElement).querySelector('svg')!.getBoundingClientRect();
    const x = Math.max(0, Math.min(scene.width, ((event.clientX - rect.left) / rect.width) * scene.width));
    const y = Math.max(0, Math.min(scene.height, ((event.clientY - rect.top) / rect.height) * scene.height));
    onmove({
      k: camera.k,
      x: roomWidth / 2 - x * camera.k,
      y: roomHeight / 2 - y * camera.k,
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
    const distance = Math.min(roomWidth, roomHeight) * 0.2;
    let x = camera.x, y = camera.y;
    if (event.key === 'ArrowLeft') x += distance;
    else if (event.key === 'ArrowRight') x -= distance;
    else if (event.key === 'ArrowUp') y += distance;
    else if (event.key === 'ArrowDown') y -= distance;
    else return;
    event.preventDefault();
    event.stopPropagation();
    onmove({ ...camera, x, y });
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
    viewBox={`0 0 ${Math.max(1, scene.width)} ${Math.max(1, scene.height)}`}
    width={size.width}
    height={size.height}
  >
    {#each linePaths as lp (lp.cls)}
      <path class={lp.cls} d={lp.d} vector-effect="non-scaling-stroke" />
    {/each}
    <rect class="visible" x={visible.x} y={visible.y} width={visible.width} height={visible.height} />
  </svg>
</button>

<style>
  .minimap { position: absolute; z-index: 8; left: 16px; bottom: 16px; display: grid; place-items: center; min-height: 0; padding: 8px; border: 1px solid var(--line); border-radius: var(--radius); background: rgba(255, 255, 255, .95); box-shadow: var(--glass-shadow); cursor: crosshair; opacity: 1; transform: none; transition: opacity .16s var(--ease), transform .16s var(--ease), visibility 0s linear 0s; animation: minimap-in .16s var(--ease); }
  .minimap.hidden { opacity: 0; transform: translateY(6px) scale(.97); visibility: hidden; pointer-events: none; transition: opacity .14s var(--ease), transform .14s var(--ease), visibility 0s linear .14s; }
  @keyframes minimap-in { from { opacity: 0; transform: translateY(6px) scale(.97); } }
  @media (prefers-reduced-motion: reduce) { .minimap { animation: none; transition: none; } .minimap.hidden { transform: none; } }
  svg { display: block; max-width: 180px; max-height: 180px; overflow: hidden; touch-action: none; cursor: crosshair; }
  path { fill: none; stroke: var(--mini); stroke-width: 1; stroke-linecap: round; }
  path.bus { stroke: #687586; stroke-width: 1.4; }
  path.ghost { stroke: var(--mini-faint); stroke-dasharray: 2 3; }
  path.frame { stroke: var(--mini-faint); }
  .visible { fill: rgba(55, 105, 190, .12); stroke: #3769be; stroke-width: 1.5; }
</style>