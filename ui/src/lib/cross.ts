// Sélection croisée entre l'unifilaire et le plan de position : un seul élément choisi pour les deux étapes,
// tenu par `App.svelte`. Un point, un tableau et les boutons-poussoirs du télérupteur d'une dérivation existent dans
// les deux vues (docs/adr/0009-plan-de-position.md, docs/adr/0025-telerupteur-et-boutons-poussoirs.md).
import type { Floor, Placed, Target } from './types';

/** Ce qu'un symbole du plan représente dans l'unifilaire : un élément (une commande comprise), le va-et-vient d'un
 * interrupteur intermédiaire, ou la dérivation d'un bouton-poussoir (ses boutons sont dessinés au-dessus d'elle). */
export const placedTarget = (what: Placed): Target =>
  what.t === 'board' ? { t: 'board', id: what.board } : what.t === 'button' ? { t: 'branch', id: what.branch } : { t: 'point', id: what.point };

/** Vrai si le symbole du plan représente cet élément de l'unifilaire (lui-même, l'un des intermédiaires d'un
 * va-et-vient, ou l'un des boutons-poussoirs d'une dérivation). */
export function placedIs(what: Placed, target: Target | null): boolean {
  if (!target) return false;
  const of = placedTarget(what);
  return of.t === target.t && of.id === target.id;
}

/** Une clé stable par symbole à placer : un genre et ce qu'il représente. */
export const placedKey = (what: Placed): string =>
  what.t + ':' + (what.t === 'board' ? what.board : what.t === 'button' ? what.branch : what.point);

/** Les niveaux où l'élément est posé, dans l'ordre des onglets (du bas de la maison vers le haut). */
export const floorsOf = (floors: Floor[], target: Target | null): Floor[] =>
  !target || (target.t !== 'point' && target.t !== 'board' && target.t !== 'branch') ? [] : floors.filter((f) => f.placements.some((p) => placedIs(p.what, target)));
