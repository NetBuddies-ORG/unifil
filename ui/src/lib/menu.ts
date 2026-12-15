// Clavier d'un menu (`role="menu"`) ouvert par un bouton : à l'ouverture le focus entre sur la première action ;
// ↑, ↓, Début et Fin passent de l'une à l'autre ; Échap et Tab ferment ; à la fermeture le focus revient au bouton
// qui a ouvert le menu (WAI-ARIA, « Menu Button » ; docs/accessibilite/audit-2026-12-15.md, 4.3).

export interface MenuKeys {
  close: () => void;
  /** Le bouton qui a ouvert le menu. */
  opener: HTMLElement | null;
  /** Le menu a été ouvert au clavier (`click` sans pointeur : `detail` vaut 0). */
  keyboard: boolean;
}

export function menuKeys(node: HTMLElement, { close, opener, keyboard }: MenuKeys) {
  const items = () => [...node.querySelectorAll<HTMLElement>('[role="menuitem"]:not(:disabled)')];
  items()[0]?.focus({ preventScroll: true });
  // Le focus ne revient au bouton que pour qui se sert du clavier : à la souris, il laisserait la ligne du projet
  // marquée comme survolée après la fermeture du menu.
  let keys = keyboard;

  function onkeydown(e: KeyboardEvent) {
    keys = true;
    const list = items();
    const i = list.indexOf(document.activeElement as HTMLElement);
    const to =
      e.key === 'ArrowDown' ? (i + 1) % list.length
      : e.key === 'ArrowUp' ? (Math.max(i, 0) + list.length - 1) % list.length
      : e.key === 'Home' ? 0
      : e.key === 'End' ? list.length - 1
      : -1;
    if (to >= 0) {
      e.preventDefault();
      e.stopPropagation();
      list[to]?.focus();
    } else if (e.key === 'Escape' || e.key === 'Tab') {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  }
  const onpointerdown = () => { keys = false; };
  node.addEventListener('keydown', onkeydown);
  document.addEventListener('pointerdown', onpointerdown, true);

  return {
    destroy() {
      node.removeEventListener('keydown', onkeydown);
      document.removeEventListener('pointerdown', onpointerdown, true);
      // Seulement si le focus n'est pas déjà parti ailleurs : une action du menu peut l'avoir placé (un champ de
      // renommage) ou avoir retiré le bouton de l'écran.
      const active = document.activeElement;
      if (keys && opener?.isConnected && (!active || active === document.body || node.contains(active))) opener.focus({ preventScroll: true });
    },
  };
}
