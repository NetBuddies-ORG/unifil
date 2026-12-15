import type { TransitionConfig } from 'svelte/transition';

// Primitives de mouvement partagées, fidèles à « Le fil » et aux règles de docs/04-ux.md :
// courbe rapide au départ qui ralentit sans rebond, sorties plus discrètes que les entrées,
// aucune animation au premier montage ni sous `prefers-reduced-motion: reduce`.

export function reducedMotion(): boolean {
  return typeof window !== 'undefined' && (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false);
}

/** Courbe de décélération rapide (proche de `--ease`), jamais `ease-in`. */
export function easeOut(t: number): number {
  const u = 1 - t;
  return 1 - u * u * u;
}

/** Glissement latéral court pour les fiches flottantes (entrée 200 ms, sortie plus discrète). */
export function panelSlide(
  node: Element,
  { x = 18, duration = 200, exit = false }: { x?: number; duration?: number; exit?: boolean } = {},
): TransitionConfig {
  if (reducedMotion()) return { duration: 0 };
  const base = getComputedStyle(node).transform;
  const prefix = base === 'none' ? '' : `${base} `;
  return {
    duration,
    easing: easeOut,
    css: (t, u) =>
      `transform: ${prefix}translate3d(${(x * u).toFixed(2)}px, 0, 0); opacity: ${t.toFixed(3)};${exit ? ' pointer-events: none;' : ''}`,
  };
}

/** Apparition originée pour menus, popovers, tiroirs et bulles : jamais depuis une taille nulle (≥ 96 %). */
export function pop(
  node: Element,
  { y = -4, scale = 0.96, duration = 150, exit = false }: { y?: number; scale?: number; duration?: number; exit?: boolean } = {},
): TransitionConfig {
  if (reducedMotion()) return { duration: 0 };
  const base = getComputedStyle(node).transform;
  const prefix = base === 'none' ? '' : `${base} `;
  const ds = 1 - scale;
  return {
    duration,
    easing: easeOut,
    css: (t, u) =>
      `transform: ${prefix}translate3d(0, ${(y * u).toFixed(2)}px, 0) scale(${(1 - ds * u).toFixed(4)}); opacity: ${t.toFixed(3)};${exit ? ' pointer-events: none;' : ''}`,
  };
}

/**
 * Pastille blanche glissante pour les contrôles segmentés (`.seg`, `.tabs`), sur le même principe que
 * la barre d'étapes (`ProjectHeader.svelte`). Ne glisse jamais au montage initial ni quand les animations
 * sont réduites ; suit les changements de langue, de taille de texte et l'ajout/suppression d'onglets.
 */
export function slidingPill(node: HTMLElement) {
  const thumb = document.createElement('span');
  thumb.className = 'seg-thumb';
  thumb.setAttribute('aria-hidden', 'true');
  node.classList.add('seg-live');
  node.prepend(thumb);

  let ready = false;
  let raf1 = 0;
  let raf2 = 0;

  function place() {
    const active = node.querySelector<HTMLElement>(':scope > button.on');
    if (!active || active.offsetWidth === 0) {
      thumb.style.opacity = '0';
      return;
    }
    thumb.style.opacity = '1';
    thumb.style.width = `${active.offsetWidth}px`;
    thumb.style.height = `${active.offsetHeight}px`;
    thumb.style.transform = `translate3d(${active.offsetLeft}px, ${active.offsetTop}px, 0)`;
    if (!ready) {
      ready = true;
      raf1 = requestAnimationFrame(() => {
        raf2 = requestAnimationFrame(() => node.classList.add('seg-ready'));
      });
    }
  }

  const ro = new ResizeObserver(place);
  function observeButtons() {
    ro.disconnect();
    ro.observe(node);
    for (const btn of node.querySelectorAll<HTMLElement>(':scope > button')) ro.observe(btn);
  }

  const mo = new MutationObserver((records) => {
    if (records.some((r) => r.type === 'childList')) observeButtons();
    place();
  });
  mo.observe(node, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });

  observeButtons();
  place();

  return {
    destroy() {
      cancelAnimationFrame(raf1);
      cancelAnimationFrame(raf2);
      mo.disconnect();
      ro.disconnect();
      thumb.remove();
      node.classList.remove('seg-live', 'seg-ready');
    },
  };
}
