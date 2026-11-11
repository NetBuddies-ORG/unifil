# Unifil

Schéma unifilaire et plan de position d'une installation électrique belge (RGIE, Livre 1), avec export d'un dossier pour le contrôle. Une seule base de code, deux cibles : **application desktop** (Windows, macOS, Linux) et **version web** (offres gratuite et étudiante).

Contexte, règles métier et décisions : `CLAUDE.md` et le dossier `docs/`. Maquette interactive qui a servi à valider le parcours : `maquette/`.

## Organisation

| Dossier | Rôle |
|---|---|
| `crates/core-model` | Cœur métier en Rust : modèle unique, commandes annulables, repérage, règles RGIE. Aucune dépendance à Tauri ni au navigateur |
| `crates/core-wasm` | Enveloppe web : le même cœur compilé en WebAssembly |
| `src-tauri` | Enveloppe desktop (Tauri 2) : fenêtre, fichiers `.unifil` et enregistrement du PDF |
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
- dossier paginé (A4 ou A3) : feuilles du schéma, légende, liste des circuits, cartouche ; composé par le cœur et exporté en PDF vectoriel par le cœur, identique à l'aperçu (`docs/adr/0004-pdf-vectoriel.md`) ;
- limite d'offre appliquée par le cœur (version web : 5 circuits et filigrane, valeurs provisoires) ;
- fichier `.unifil` (`docs/adr/0003-fichier-unifil.md`) : sur desktop, chaque projet est un fichier enregistré automatiquement (par défaut dans `Documents/Unifil`) et rouvert au lancement ; sur le web, le navigateur garde le travail, et le même fichier se télécharge et s'ouvre.

Vérifié : version web manipulée dans le navigateur ; version desktop compilée et lancée sous Windows, sans manipulation complète de la fenêtre. Le 11 novembre 2026, sous macOS : version web, PDF produit par le cœur et rendu par l'aperçu de macOS, démarrage du desktop. Non vérifié : Linux, impression sur papier, enregistrement du PDF et du projet depuis la fenêtre desktop.

Ce qui reste à porter depuis la maquette :

- polices embarquées dans le PDF (PDF/A), dossier dans une autre langue que l'interface ;
- plan de position (murs, fond de plan, niveaux) ;
- récupération après plantage (journal des commandes) ; IndexedDB et rappel d'exporter côté web ;
- circuits tout faits et réglages rapides ;
- options de prise (sécurité enfant, étanche, interrupteur, terre masquée), texte libre ;
- signatures, version automatique, saut de page manuel ;
- bibliothèque élargie (alarme, parlophonie, domotique), plusieurs tableaux ;
- traductions NL et DE.
