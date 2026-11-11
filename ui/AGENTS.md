# AGENTS.md — Interface (`ui/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/04-ux.md](../docs/04-ux.md). Ce guide complète la racine pour ce dossier.

## Stack

- Svelte 5.57 (runes : `$state`, `$derived`, `$props`, `$effect`), TypeScript 7, Vite 8, `@sveltejs/vite-plugin-svelte` 7.
- `@tauri-apps/api` 2.12, utilisé uniquement dans `src/lib/bridge.ts`.
- Node 24, pnpm 11.

## Frontières

- `src/lib/bridge.ts` : seul endroit où desktop et web diffèrent, et seul fichier qui parle au cœur (`invoke` côté Tauri, module WebAssembly et `localStorage` côté web). Il porte aussi le fichier `.unifil` : démarrer, nouveau, ouvrir, enregistrer, enregistrer une copie ou télécharger (`docs/adr/0003-fichier-unifil.md`).
- Enregistrement automatique (desktop) : `App.svelte` demande l'écriture 400 ms après chaque réponse `dirty` ; aucune question « enregistrer ? » (`docs/04-ux.md`).
- `src/lib/types.ts` : miroir des types du cœur (`Command`, `View`, `Scene`).
- `src/lib/i18n.ts` : tous les textes, envoyés aussi au cœur au démarrage pour écrire le dossier imprimé (`dictionary()`).
- `src/lib/symbols.svelte.ts` : retrouve par nom les dessins des symboles reçus du cœur (`View.symbols`). Aucun dessin ici : un symbole se dessine dans `crates/core-model/src/symbols.rs`.
- `src/lib/Dossier.svelte` : dessine les feuilles composées par le cœur (`View.sheets`), sans rien calculer ; « Enregistrer le PDF » demande le PDF au cœur par la passerelle.
- `src/App.svelte` : étapes Projet, Installation, Dossier. Composants dans `src/lib/*.svelte`.
- `src/lib/core-wasm/` : généré par `pnpm wasm`, ignoré par git, jamais modifié à la main.

## Règles

- L'interface ne modifie jamais le document : elle envoie une commande par la passerelle et affiche la vue renvoyée.
- Aucun texte en dur : passer par `t(clé, paramètres)`. Les codes du cœur se traduisent ici (`finding.*`, `kind.*`, `laying.*`).
- Aucune position recalculée : le schéma se dessine à partir de la `Scene` du cœur.
- `{@html …}` uniquement pour les dessins de symboles venus du cœur (`View.symbols`), choisis par une clé du catalogue ; jamais pour un texte saisi par l'utilisateur ou lu dans un document. Les textes des feuilles du dossier s'écrivent comme texte, jamais comme HTML.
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
