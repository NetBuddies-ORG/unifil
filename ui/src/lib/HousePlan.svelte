<script lang="ts">
  // Le petit plan de la vue 3D (docs/adr/0053-vue-3d.md) : les pièces du niveau, tournées comme l'image. Le seul objet
  // posé dessus : un clic sur une pièce y entre, les flèches tournent la vue.
  import type { Box, Floor } from './house';
  import { roomBox } from './house';
  import { t } from './i18n';
  import type { PlanScene } from './types';

  let { plan, floors, turn, eye = null, here = '', moves, current = null, onenter }: {
    plan: PlanScene;
    floors: Floor[];
    /** D'où l'on regarde (radians) : le petit plan tourne avec la maison. */
    turn: number;
    /** Pendant la visite : où l'on est, où l'on regarde et la moitié de ce qu'on embrasse (cm, radians). */
    eye?: { x: number; y: number; yaw: number; spread: number } | null;
    /** Le nom de l'endroit où l'on est. */
    here?: string;
    /** Les flèches ; `onpress` : elle se tient enfoncée. */
    moves: { icon: string; name: Parameters<typeof t>[0]; onclick: (e: MouseEvent) => void; onpress?: () => void }[];
    /** La pièce cadrée, ou celle où l'on est. */
    current?: number | null;
    onenter: (room: number) => void;
  } = $props();

  let pointed = $state<number | null>(null);
  const box = $derived.by((): Box => {
    const xs = plan.walls.flatMap((w) => [w.x1, w.x2]).concat(plan.rooms.map((r) => r.x)), ys = plan.walls.flatMap((w) => [w.y1, w.y2]).concat(plan.rooms.map((r) => r.y));
    return { x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
  });
  const cx = $derived((box.x0 + box.x1) / 2), cy = $derived((box.y0 + box.y1) / 2);
  /** Un carré où le niveau tient, de quelque côté qu'on le tourne ; pendant la visite, il ne tourne pas. */
  const half = $derived(Math.max(100, (eye ? Math.max(box.x1 - box.x0, box.y1 - box.y0) : Math.hypot(box.x1 - box.x0, box.y1 - box.y0)) / 2 + 15));
  /** Une pièce que des murs ne ferment pas n'a pas de sol : une pastille à son nom la remplace. */
  const shapes = $derived(plan.rooms.map((r) => {
    const floor = floors.find((f) => f.room === r.id);
    if (floor) return { ...r, d: floor.rects.map(([x0, y0, x1, y1]) => `M${x0} ${y0}H${x1}V${y1}H${x0}Z`).join('') };
    const b = roomBox(r, plan.walls), R = Math.min(half / 6, (b.x1 - b.x0) / 2, (b.y1 - b.y0) / 2);
    return { ...r, d: `M${r.x - R} ${r.y}a${R} ${R} 0 1 0 ${R * 2} 0a${R} ${R} 0 1 0 ${-R * 2} 0Z` };
  }));
  const walls = $derived(plan.walls.map((w) => `M${w.x1} ${w.y1}L${w.x2} ${w.y2}`).join(''));
  const named = $derived(plan.rooms.find((r) => r.id === pointed)?.name);
  /** Ce qu'on a devant les yeux : un secteur depuis l'endroit où l'on est. */
  const cone = $derived.by(() => {
    if (!eye) return '';
    const R = half * 0.42, at = (a: number) => `${(eye.x + Math.cos(a) * R).toFixed(1)} ${(eye.y + Math.sin(a) * R).toFixed(1)}`;
    return `M${eye.x} ${eye.y}L${at(eye.yaw - eye.spread)}A${R} ${R} 0 0 1 ${at(eye.yaw + eye.spread)}Z`;
  });
</script>

<b class="name">{named || here || t(plan.rooms.length ? 'house.enter' : 'house.insideNone')}</b>
<svg class="map" viewBox="{cx - half} {cy - half} {half * 2} {half * 2}" role="group" aria-label={t('house.map')}>
  <g transform="rotate({(turn * 180) / Math.PI} {cx} {cy})">
    {#each shapes as r (r.id)}
      <path class="room" class:on={r.id === current} d={r.d} data-room={r.id} role="button" tabindex="0" aria-label={t('house.goTo', { name: r.name })}
        onpointerenter={() => (pointed = r.id)} onpointerleave={() => { if (pointed === r.id) pointed = null; }} onfocus={() => (pointed = r.id)} onblur={() => (pointed = null)}
        onclick={() => onenter(r.id)} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); e.stopPropagation(); onenter(r.id); } }} />
    {/each}
    {#if eye}<path class="cone" d={cone} />{/if}
    <path class="wall" d={walls} stroke-width={half / 45} />
    {#if eye}<circle class="eye" cx={eye.x} cy={eye.y} r={half / 18} />{/if}
  </g>
</svg>
<div class="turns" role="group" aria-label={t('house.label')}>
  {#each moves as m, i (i)}<button title={t(m.name)} aria-label={t(m.name)} onpointerdown={m.onpress} onclick={m.onclick}><svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={m.icon} /></svg></button>{/each}
</div>

<style>
  .name { grid-area: name; min-height: 20px; overflow: hidden; text-overflow: ellipsis; font-size: 14px; font-weight: 600; line-height: 20px; text-align: center; }
  .map { grid-area: map; display: block; width: 100%; height: 100%; min-height: 0; }
  .room { fill: var(--panel); stroke: none; cursor: pointer; outline: none; }
  .room.on { fill: var(--accent-bg); }
  .room:hover, .room:focus-visible { fill: #a9cffc; }
  .room:focus-visible { stroke: var(--accent); stroke-width: 3px; vector-effect: non-scaling-stroke; }
  .wall { fill: none; stroke: var(--text); stroke-linecap: square; pointer-events: none; }
  .cone { fill: var(--volt); fill-opacity: .4; pointer-events: none; }
  .eye { fill: var(--volt); stroke: #fff; stroke-width: 2px; vector-effect: non-scaling-stroke; pointer-events: none; }
  .turns { grid-area: turns; display: flex; justify-content: space-between; }
  .turns button { display: grid; place-items: center; width: 40px; min-height: 40px; padding: 0; border-color: transparent; background: transparent; }
  .turns button:hover { background: var(--hover); }
  .icon { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  @container (width < 300px) or (height < 400px) { .turns { flex-wrap: wrap; align-content: center; width: 80px; } }
</style>
