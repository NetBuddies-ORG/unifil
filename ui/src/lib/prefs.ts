// Préférences de confort propres à cet appareil (taille du texte, vue de la liste, visite vue).
// Gardées dans le navigateur ou la webview : si le stockage manque, on revient aux valeurs par défaut.

function read(key: string): string | null {
  try {
    return localStorage.getItem('unifil-' + key);
  } catch {
    return null;
  }
}

function write(key: string, value: string) {
  try {
    localStorage.setItem('unifil-' + key, value);
  } catch {
    /* stockage indisponible : le réglage vaut pour cette session */
  }
}

/** Langue de l'interface choisie dans Réglages ; `null` tant qu'elle n'a jamais été choisie (elle est alors devinée). */
export const languagePref = (): 'fr' | 'nl' | null => { const v = read('language'); return v === 'fr' || v === 'nl' ? v : null; };
export const setLanguagePref = (v: 'fr' | 'nl') => write('language', v);

/** Taille du texte, jusqu'à 200 % (WCAG 1.4.4). Une valeur d'avant le 15 décembre 2026 (115, 130 %) prend le palier le
 *  plus proche ; une valeur illisible revient à 100 %. */
export const TEXT_SIZES = [100, 125, 150, 175, 200] as const;
export function nearestTextSize(v: number): number {
  if (!Number.isFinite(v) || v < 100) return 100;
  return TEXT_SIZES.reduce((best, s) => (Math.abs(s - v) < Math.abs(best - v) ? s : best), 100 as number);
}
export const textSize = () => nearestTextSize(Number(read('text-size')));
export const setTextSize = (v: number) => write('text-size', String(v));

/** Contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md) : comme le système (`auto`, par défaut), toujours ou jamais. */
export type ContrastPref = 'auto' | 'more' | 'normal';
export const CONTRAST_PREFS: readonly ContrastPref[] = ['auto', 'more', 'normal'];
export const contrastPref = (): ContrastPref => { const v = read('contrast'); return v === 'more' || v === 'normal' ? v : 'auto'; };
export const setContrastPref = (v: ContrastPref) => write('contrast', v);
/** Le thème à contraste élevé s'applique-t-il, d'après le réglage et la demande du système (`prefers-contrast: more`) ? */
export const highContrast = (pref: ContrastPref, systemMore: boolean) => pref === 'more' || (pref === 'auto' && systemMore);

/** Accueil, section Projets : des cartes (`grid`, par défaut) ou une liste (docs/adr/0046-plusieurs-projets-sur-le-web.md). */
export type ListView = 'list' | 'grid';
// Nouvelle clé : l'ancienne (`list-view`), sans effet depuis le retrait de la grille, ne doit pas cacher les cartes.
export const listView = (): ListView => (read('projects-view') === 'list' ? 'list' : 'grid');
export const setListView = (v: ListView) => write('projects-view', v);

export type Sort = 'date' | 'address' | 'client';
export const sortOrder = (): Sort => { const v = read('sort'); return v === 'address' || v === 'client' ? v : 'date'; };
export const setSortOrder = (v: Sort) => write('sort', v);

/** Date (ISO) de la dernière nouveauté vue : au-delà, « Apprendre » porte une pastille. */
export const seenNews = () => read('seen-news') ?? '';
export const setSeenNews = (date: string) => write('seen-news', date);

/** Dernier téléchargement du projet du navigateur (web), en millisecondes. */
export const lastDownload = () => Number(read('last-download')) || 0;
export const setLastDownload = (t: number) => write('last-download', String(t));

/** Bibliothèque de l'écran Installation dépliée ou repliée. */
export const libraryOpen = () => read('library') !== 'closed';
export const setLibraryOpen = (open: boolean) => write('library', open ? 'open' : 'closed');

/** Colonne « Éléments du plan » de l'étape Plan dépliée ou repliée. */
export const planListOpen = () => read('plan-list') !== 'closed';
export const setPlanListOpen = (open: boolean) => write('plan-list', open ? 'open' : 'closed');

/** Étape Installation : le schéma, ou la liste des circuits à régler ligne par ligne. */
export type InstallationView = 'schema' | 'list' | 'board';
export const installationView = (): InstallationView => { const v = read('installation-view'); return v === 'list' || v === 'board' ? v : 'schema'; };
export const setInstallationView = (v: InstallationView) => write('installation-view', v);

/** Symboles ajoutés récemment par le menu d'ajout ou la bibliothèque, du plus récent au plus ancien. */
const RECENT_MAX = 6;
export function recentKinds(): string[] {
  try {
    const v: unknown = JSON.parse(read('recent-kinds') ?? '[]');
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string').slice(0, RECENT_MAX) : [];
  } catch {
    return [];
  }
}
export const pushRecentKind = (key: string) => write('recent-kinds', JSON.stringify([key, ...recentKinds().filter((k) => k !== key)].slice(0, RECENT_MAX)));

/** Étape Plan : volumes de la salle de bain affichés autour des baignoires et douches (à l'écran seulement,
 *  docs/adr/0044-salle-de-bain-deduite-du-plan.md). Affichés tant que l'appareil ne les a pas cachés. */
export const showVolumes = () => read('bath-volumes') !== 'hidden';
export const setShowVolumes = (on: boolean) => write('bath-volumes', on ? 'shown' : 'hidden');
