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

État au 11 novembre 2026.

Ce que le prototype fait, sur les deux cibles avec le même cœur et la même interface :

- étapes Projet (mentions du cartouche), Installation et Dossier ;
- schéma unifilaire dessiné à partir de la mise en page calculée par le cœur, avec zoom et déplacement ;
- bibliothèque de symboles, ajout par les boutons « + » ou par glisser-déposer ;
- compteur (réseau), parafoudre, différentiels, circuits, points, interrupteurs, appareils de tableau, type de câble et mode de pose ;
- repérage automatique, annulation et rétablissement ;
- règles RGIE référencées, affichées dans le panneau de vérification ;
- dossier paginé (A4 ou A3) : feuilles du schéma, légende, liste des circuits, cartouche ;
- limite d'offre appliquée par le cœur (version web : 5 circuits et filigrane, valeurs provisoires).

Vérifié : version web manipulée dans le navigateur ; version desktop compilée et lancée sous Windows, sans manipulation complète de la fenêtre. Non vérifié : macOS, Linux, impression réelle en PDF.

Ce qui reste à porter depuis la maquette :

- PDF vectoriel produit par le cœur (aujourd'hui l'export passe par l'impression du navigateur) ;
- plan de position (murs, fond de plan, niveaux) ;
- fichier `.unifil` (aujourd'hui rien n'est enregistré côté desktop ; `localStorage` côté web) ;
- circuits tout faits et réglages rapides ;
- options de prise (sécurité enfant, étanche, interrupteur, terre masquée), texte libre ;
- signatures, version automatique, saut de page manuel ;
- bibliothèque élargie (alarme, parlophonie, domotique), plusieurs tableaux ;
- traductions NL et DE.
