<script lang="ts">
  // Une feuille du projet d'exemple, approchée d'un endroit (« Apprendre ») : la vue glisse jusqu'au cadre, dont la place
  // vient du cœur (`LessonFrame`). Un cadre grand comme la feuille la montre entière, sans trait.
  import { untrack } from 'svelte';
  import SheetInk from '../SheetInk.svelte';
  import type { Lesson, LessonFrame } from '../types';

  let { lesson, frame, label }: { lesson: Lesson; frame: LessonFrame; label: string } = $props();

  const sheet = $derived(lesson.sheets[frame.sheet]);
  const whole = $derived(frame.w >= sheet.width && frame.h >= sheet.height);

  type Box = [number, number, number, number];
  const target = $derived.by((): Box => {
    if (whole) return [-8, -8, sheet.width + 16, sheet.height + 16];
    // De l'air autour, et jamais plus près que cette fenêtre : on voit encore où l'on est.
    const pad = Math.max(18, 0.28 * Math.max(frame.w, frame.h));
    const w = Math.max(250, frame.w + 2 * pad), h = Math.max(170, frame.h + 2 * pad);
    return [frame.x + frame.w / 2 - w / 2, frame.y + frame.h / 2 - h / 2, w, h];
  });

  const MS = 520;
  let box = $state.raw<Box>(untrack(() => target));
  let shown = untrack(() => frame.sheet);
  $effect(() => {
    const to = target, on = frame.sheet;
    const from = untrack(() => box);
    // Une autre feuille s'ouvre directement au bon endroit : on ne glisse que sur la même.
    if (on !== shown || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      shown = on;
      box = to;
      return;
    }
    const start = performance.now();
    let id = requestAnimationFrame(function step(now) {
      const p = Math.min(1, Math.max(0, (now - start) / MS));
      const e = 1 - (1 - p) ** 3;
      box = from.map((v, i) => v + (to[i] - v) * e) as Box;
      if (p < 1) id = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(id);
  });
</script>

<svg viewBox={box.join(' ')} role="img" aria-label={label} data-sheet={sheet.part}>
  <SheetInk {sheet} page={sheet.diagram ? lesson.pages[sheet.diagram.page] : null} symbols={lesson.symbols} />
  {#if !whole}<rect class="mark" x={frame.x} y={frame.y} width={frame.w} height={frame.h} rx="5" />{/if}
</svg>

<style>
  svg { display: block; flex: 1; min-width: 0; width: 100%; height: 100%; }
  svg + :global(svg) { border-left: 1px solid var(--line); }
  .mark { fill: var(--volt); fill-opacity: .1; stroke: var(--volt); stroke-width: 2px; vector-effect: non-scaling-stroke; }
</style>
