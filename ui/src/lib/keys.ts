// Quand un raccourci de l'écran doit laisser la touche à l'élément qui a le focus.

/** On écrit dans un champ, ou on choisit dans une liste. */
export const typing = (e: KeyboardEvent): boolean => /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName);

const CONTROL = 'button, a[href], summary, [role="button"]';

// Le bouton qu'on vient de cliquer garde le focus : là, Espace doit toujours déplacer la vue, pas le redéclencher.
// `:focus-visible` ne le dit pas : Chromium le rend vrai dès qu'une touche est enfoncée.
let clicked: Element | null = null;
window.addEventListener('pointerdown', (e) => { clicked = (e.target as Element | null)?.closest?.(CONTROL) ?? null; }, true);
window.addEventListener('focusin', (e) => { if (e.target !== clicked) clicked = null; }, true);

/** Un bouton ou un lien atteint au clavier : Espace et Entrée l'actionnent, elles ne sont pas des raccourcis. */
export const onControl = (e: KeyboardEvent): boolean => {
  const el = e.target as Element;
  return el !== clicked && el.matches(CONTROL);
};
