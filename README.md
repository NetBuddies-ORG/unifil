# Unifil

Schéma unifilaire et plan de position d'une installation électrique belge (RGIE, Livre 1), avec export d'un dossier pour le contrôle. Une seule base de code, deux cibles : **application desktop** (Windows, macOS, Linux) et **version web** (offres gratuite et étudiante).

Contexte, règles métier et décisions : `CLAUDE.md` et le dossier `docs/`. Maquette interactive qui a servi à valider le parcours : `maquette/`.

## Organisation

| Dossier | Rôle |
|---|---|
| `crates/core-model` | Cœur métier en Rust : modèle unique, commandes annulables, repérage, règles RGIE. Aucune dépendance à Tauri ni au navigateur |
| `crates/core-wasm` | Enveloppe web : le même cœur compilé en WebAssembly |
| `src-tauri` | Enveloppe desktop (Tauri 2) : fenêtre et, plus tard, fichiers et impression |
| `ui` | Interface Svelte 5 + TypeScript, identique sur les deux cibles |
| `docs`, `maquette` | Documentation et maquette |

Les deux enveloppes n'exposent qu'une seule porte vers le cœur, `dispatch` (une requête JSON, une réponse JSON). L'interface passe par `ui/src/lib/bridge.ts`, seul endroit où les cibles diffèrent.

## Commandes

Prérequis : Rust (avec la cible `wasm32-unknown-unknown`), Node et pnpm.

```bash
pnpm install
```

```bash
pnpm test
```

```bash
pnpm dev:web
```

```bash
pnpm dev:desktop
```

| Commande | Effet |
|---|---|
| `pnpm test` | Tests du cœur |
| `pnpm wasm` | Compile le cœur en WebAssembly dans `ui/src/lib/core-wasm` (généré, non versionné) |
| `pnpm dev:web` | Version web sur http://localhost:5173 |
| `pnpm build:web` | Site statique dans `ui/dist` |
| `pnpm dev:desktop` | Application desktop en développement |
| `pnpm build:desktop` | Installeur de l'application |

## État du prototype

Ce que le squelette prouve : le même cœur et la même interface tournent sur les deux cibles, avec commandes annulables, repérage calculé, quatre règles RGIE référencées et une limite d'offre appliquée par le cœur.

Ce qu'il ne fait pas encore : le dessin de l'unifilaire et du plan, la bibliothèque de symboles, le format de fichier `.unifil`, l'export PDF. Tout cela existe dans la maquette et reste à porter.
