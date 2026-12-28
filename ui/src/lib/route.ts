// Routes locales par `#` : l'adresse reflète l'écran courant pour Retour, Avancer et le rechargement,
// sans jamais contenir d'identifiant ni de chemin de projet (cible web mono-projet, desktop sans chemin côté UI).
import type { InstallationView } from './prefs';

export type HomeSection = 'projects' | 'templates' | 'trash' | 'learn' | 'rgie' | 'settings' | 'about';

export type AppRoute =
  | { screen: 'home'; section: HomeSection }
  | { screen: 'project'; step: 'project' }
  | { screen: 'project'; step: 'installation'; view: InstallationView }
  | { screen: 'project'; step: 'plan'; floor: number | null }
  | { screen: 'project'; step: 'dossier' };

export const HOME_ROUTE: AppRoute = { screen: 'home', section: 'projects' };

const SECTION_TO_SLUG: Record<HomeSection, string> = {
  projects: '',
  templates: 'modeles',
  trash: 'corbeille',
  learn: 'apprendre',
  rgie: 'rgie',
  settings: 'reglages',
  about: 'a-propos',
};

const SLUG_TO_SECTION: Record<string, HomeSection> = {
  '': 'projects',
  projets: 'projects',
  modeles: 'templates',
  corbeille: 'trash',
  apprendre: 'learn',
  rgie: 'rgie',
  reglages: 'settings',
  'a-propos': 'about',
};

const VIEW_TO_SLUG: Record<InstallationView, string> = {
  schema: '',
  list: 'liste',
  board: 'tableau',
};

const SLUG_TO_VIEW: Record<string, InstallationView> = {
  '': 'schema',
  schema: 'schema',
  liste: 'list',
  tableau: 'board',
};

/** Écrit la route dans la forme canonique, sans fragment. */
export function formatRoute(route: AppRoute): string {
  if (route.screen === 'home') {
    const slug = SECTION_TO_SLUG[route.section];
    return slug ? `/accueil/${slug}` : '/';
  }
  if (route.step === 'project') return '/projet';
  if (route.step === 'dossier') return '/dossier';
  if (route.step === 'installation') {
    const slug = VIEW_TO_SLUG[route.view];
    return slug ? `/installation/${slug}` : '/installation';
  }
  if (route.floor !== null && Number.isInteger(route.floor) && route.floor >= 0) {
    return `/plan?niveau=${route.floor}`;
  }
  return '/plan';
}

/** Lit un chemin de l'application en route typée. Les anciens fragments `#/...` restent acceptés pour migration. */
export function parseRoute(address: string): AppRoute {
  if (typeof address !== 'string' || address.length > 256) return HOME_ROUTE;
  let raw = address.trim();
  if (raw.startsWith('#')) raw = raw.slice(1);
  if (!raw || raw === '/') return HOME_ROUTE;
  if (!raw.startsWith('/')) return HOME_ROUTE;

  const qIndex = raw.indexOf('?');
  const pathPart = (qIndex >= 0 ? raw.slice(0, qIndex) : raw).toLowerCase();
  const queryPart = qIndex >= 0 ? raw.slice(qIndex + 1) : '';
  const segments = pathPart.split('/').filter(Boolean);
  if (segments.length === 0) return HOME_ROUTE;

  const [first, second, ...rest] = segments;
  if (rest.length > 0) return HOME_ROUTE;

  if (first === 'accueil') {
    const section = SLUG_TO_SECTION[second ?? ''];
    return section ? { screen: 'home', section } : HOME_ROUTE;
  }
  if (first === 'projet' && !second) return { screen: 'project', step: 'project' };
  if (first === 'dossier' && !second) return { screen: 'project', step: 'dossier' };
  if (first === 'installation') {
    const view = SLUG_TO_VIEW[second ?? ''];
    return view ? { screen: 'project', step: 'installation', view } : HOME_ROUTE;
  }
  if (first === 'plan' && !second) {
    let floor: number | null = null;
    if (queryPart) {
      const params = new URLSearchParams(queryPart);
      const rawFloor = params.get('niveau');
      if (rawFloor !== null && /^\d{1,9}$/.test(rawFloor)) {
        const n = Number(rawFloor);
        if (Number.isSafeInteger(n) && n >= 0) floor = n;
      }
    }
    return { screen: 'project', step: 'plan', floor };
  }
  return HOME_ROUTE;
}

export function sameRoute(a: AppRoute, b: AppRoute): boolean {
  if (a.screen !== b.screen) return false;
  if (a.screen === 'home' && b.screen === 'home') return a.section === b.section;
  if (a.screen === 'project' && b.screen === 'project') {
    if (a.step !== b.step) return false;
    if (a.step === 'installation' && b.step === 'installation') return a.view === b.view;
    if (a.step === 'plan' && b.step === 'plan') return a.floor === b.floor;
    return true;
  }
  return false;
}

/** Retient le niveau demandé s'il existe encore dans le projet, sinon le premier niveau. */
export function resolveFloor(requested: number | null, floors: readonly { id: number }[]): number | null {
  if (requested !== null && floors.some((f) => f.id === requested)) return requested;
  return floors[0]?.id ?? null;
}
