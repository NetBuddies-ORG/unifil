# AGENTS.md — Interface (`ui/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/04-ux.md](../docs/04-ux.md). Ce guide complète la racine pour ce dossier.

## Stack

- Svelte 5.57 (runes : `$state`, `$derived`, `$props`, `$effect`), TypeScript 7, Vite 8, `@sveltejs/vite-plugin-svelte` 7.
- `@tauri-apps/api` 2.12, utilisé uniquement dans `src/lib/bridge.ts`.
- Node 24, pnpm 11.

## Frontières

- `src/lib/bridge.ts` : seul endroit où desktop et web diffèrent, et seul fichier qui parle au cœur (`invoke('dispatch')` côté Tauri, module WebAssembly et `localStorage` côté web).
- `src/lib/types.ts` : miroir des types du cœur (`Command`, `View`, `Scene`).
- `src/lib/i18n.ts` : tous les textes. `src/lib/symbols.ts` : dessin des symboles.
- `src/App.svelte` : étapes Projet, Installation, Dossier. Composants dans `src/lib/*.svelte`.
- `src/lib/core-wasm/` : généré par `pnpm wasm`, ignoré par git, jamais modifié à la main.

## Règles

- L'interface ne modifie jamais le document : elle envoie une commande par la passerelle et affiche la vue renvoyée.
- Aucun texte en dur : passer par `t(clé, paramètres)`. Les codes du cœur se traduisent ici (`finding.*`, `kind.*`, `laying.*`).
- Aucune position recalculée : le schéma se dessine à partir de la `Scene` du cœur.
- `{@html …}` uniquement pour du SVG produit par `symbols.ts` à partir d'une clé du catalogue, et pour la règle d'impression `@page` de `Dossier.svelte` (construite à partir d'un booléen) ; jamais pour un texte saisi par l'utilisateur ou lu dans un document.
- Style sobre : blanc, texte noir, bleu pour l'information (`docs/04-ux.md`).

## Commandes

Depuis la racine :

```bash
pnpm dev:web         # reconstruit le cœur en WebAssembly puis lance Vite sur http://localhost:5173
pnpm build:web       # site statique dans ui/dist
```

## Pièges connus

- **Erreurs « reading 'hits' » ou « reading 'map' » dans la console** : relancer `pnpm wasm` après tout changement de `View` ou `Scene` dans le cœur. Sinon l'interface rechargée à chaud lit un module WebAssembly périmé (vu sur l'étape Installation, 10 novembre 2026).
- **Une règle CSS l'emporte sur un attribut SVG** : pour déroger à `.sy { stroke-linecap: round }`, écrire `style="stroke-linecap:butt"` sur l'élément, pas l'attribut `stroke-linecap`. Sinon le trait garde ses bouts ronds (vu sur le dessin des prises, 10 novembre 2026).
