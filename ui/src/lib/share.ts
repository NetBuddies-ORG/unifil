// Partage de structure entre deux réponses du cœur : chaque partie de `next` égale (en valeur) à la même
// partie de `prev` est remplacée par l'objet de `prev`. Svelte compare par référence : un élément du schéma
// resté identique n'est alors ni réévalué ni redessiné (docs/performance/rapport-2026-11-12.md, § 13).
// `next` vient d'être lu (`JSON.parse`) et n'est encore partagé avec personne : il est modifié sur place.
// Ne calcule rien, ne déplace rien : les données rendues sont exactement celles du cœur.

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

/** `next`, ou `prev` s'ils sont égaux en valeur ; ses parties égales à celles de `prev` sont celles de `prev`. */
export function share<T>(prev: T | null | undefined, next: T): T {
  return reuse(prev as Json, next as Json) as T;
}

function reuse(prev: Json | undefined, next: Json): Json {
  if (prev === next || next === null || typeof next !== 'object' || prev === null || typeof prev !== 'object') {
    return prev === next ? prev : next;
  }
  if (Array.isArray(next)) {
    if (!Array.isArray(prev)) return next;
    let same = prev.length === next.length;
    for (let i = 0; i < next.length; i++) {
      const v = reuse(prev[i], next[i]);
      if (v !== prev[i]) same = false;
      next[i] = v;
    }
    return same ? prev : next;
  }
  if (Array.isArray(prev)) return next;
  let same = true;
  let count = 0;
  for (const key in next) {
    count++;
    const v = reuse(prev[key], next[key]);
    if (v !== prev[key]) same = false;
    next[key] = v;
  }
  if (same) for (const _ in prev) if (--count < 0) { same = false; break; }
  return same ? prev : next;
}
