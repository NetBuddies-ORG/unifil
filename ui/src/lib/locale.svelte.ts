// La langue de l'interface : une préférence de l'appareil, réactive. `t()` la lit, donc tout ce qui est affiché
// suit un changement de langue sans redémarrer. Le dossier imprimé sort dans la même langue (docs/04-ux.md, « Langue »).
import { languagePref, setLanguagePref } from './prefs';

export type Lang = 'fr' | 'nl';
export const LANGS: readonly Lang[] = ['fr', 'nl'];

/** Celle choisie dans Réglages ; sinon la première, française ou néerlandaise, des langues préférées de l'ordinateur. */
function initial(): Lang {
  const saved = languagePref();
  if (saved) return saved;
  try {
    const list = navigator.languages?.length ? navigator.languages : [navigator.language];
    for (const tag of list) {
      const l = (tag ?? '').toLowerCase();
      if (l.startsWith('nl')) return 'nl';
      if (l.startsWith('fr')) return 'fr';
    }
  } catch {
    /* pas de navigateur (tests) : français */
  }
  return 'fr';
}

export const locale = $state<{ code: Lang }>({ code: initial() });

export function setLanguage(code: Lang) {
  locale.code = code;
  setLanguagePref(code);
}
