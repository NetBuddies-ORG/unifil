// Thème à contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : `data-contrast="more"` sur `<html>` active les couleurs
// renforcées de `app.css`. Posé avant le premier rendu (`main.ts`), puis suivi quand le système ou le réglage change.
import { contrastPref, highContrast } from './prefs';

const query = typeof matchMedia === 'function' ? matchMedia('(prefers-contrast: more)') : null;

/** Applique le réglage de l'appareil et la demande du système ; à rappeler après un changement de réglage. */
export function applyContrast() {
  const on = highContrast(contrastPref(), !!query?.matches);
  if (on) document.documentElement.dataset.contrast = 'more';
  else delete document.documentElement.dataset.contrast;
}

/** Suit le système : un changement de son réglage de contraste s'applique sans redémarrer. */
export function watchContrast() {
  applyContrast();
  query?.addEventListener('change', applyContrast);
}
