// Sélection croisée entre l'unifilaire et le plan de position : un seul élément choisi pour les deux étapes,
// tenu par `App.svelte`. Seuls un point et un tableau existent dans les deux vues (docs/adr/0009-plan-de-position.md).
import type { Floor, Placed, Target } from './types';

/** Ce qu'un symbole du plan représente dans l'unifilaire : un élément (une commande comprise), ou le va-et-vient
 * d'un interrupteur intermédiaire. */
export const placedTarget = (what: Placed): Target => (what.t === 'board' ? { t: 'board', id: what.board } : { t: 'point', id: what.point });

/** Vrai si le symbole du plan représente cet élément de l'unifilaire (lui-même, ou l'un des intermédiaires d'un va-et-vient). */
export function placedIs(what: Placed, target: Target | null): boolean {
  if (!target) return false;
  return what.t === 'board' ? target.t === 'board' && target.id === what.board : target.t === 'point' && target.id === what.point;
}

/** Les niveaux où l'élément est posé, dans l'ordre des onglets (du bas de la maison vers le haut). */
export const floorsOf = (floors: Floor[], target: Target | null): Floor[] =>
  !target || (target.t !== 'point' && target.t !== 'board') ? [] : floors.filter((f) => f.placements.some((p) => placedIs(p.what, target)));
