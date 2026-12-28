# Unifil

Schéma unifilaire et plan de position d'une installation électrique belge (RGIE, Livre 1), avec export d'un dossier pour le contrôle. Une seule base de code, deux cibles : **application desktop** (Windows, macOS, Linux) et **version web**. Gratuit pour tous, sans offre payante ni licence commerciale (`docs/adr/0027-gratuit-sans-licence.md`). Le code source original est ouvert sous double licence MIT ou Apache-2.0 (`docs/adr/0037-licence-code-source.md`).

Contexte, règles métier et décisions : `CLAUDE.md` et le dossier `docs/`. Maquette interactive qui a servi à valider le parcours : `maquette/`.

## Organisation

| Dossier | Rôle |
|---|---|
| `crates/core-model` | Cœur métier en Rust : modèle unique, commandes annulables, repérage, règles RGIE. Aucune dépendance à Tauri ni au navigateur |
| `crates/core-wasm` | Enveloppe web : le même cœur compilé en WebAssembly |
| `src-tauri` | Enveloppe desktop (Tauri 2) : fenêtre, fichiers `.unifil` et enregistrement du PDF |
| `ui` | Interface Svelte 5 + TypeScript, identique sur les deux cibles |
| `site` | Site vitrine : une page statique, sans dépendance, faite de captures réelles de la version web (`docs/adr/0020-site-vitrine.md`). Construit en local, non publié |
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
| `pnpm check:ui` | Vérification TypeScript et Svelte (`svelte-check`) |
| `pnpm wasm` | Compile le cœur en WebAssembly dans `ui/src/lib/core-wasm` (généré, non versionné) |
| `pnpm dev:web` | Version web sur http://localhost:5173 |
| `pnpm notices` | Récrit la liste des licences tierces (`ui/src/lib/notices.gen.txt`), après un changement de dépendance |
| `pnpm build:web` | Site statique dans `ui/dist` ; échoue si la liste des licences est périmée |
| `pnpm e2e` | Parcours navigateur (après `pnpm build:web`, Chrome requis) |
| `pnpm perf:budget` | Vérifie en mode release les budgets du cœur sur le projet de référence |
| `pnpm dev:desktop` | Application desktop en développement |
| `pnpm build:desktop` | Installeur de l'application |
| `pnpm site:shots` | Refait les captures du site vitrine depuis la version web locale (`pnpm dev:web` doit tourner) |
| `pnpm site:build` | Site vitrine dans `site/dist` |
| `pnpm site:check` | Vérifie le site vitrine dans un navigateur sans fenêtre (`site/dist` servi sur `127.0.0.1:4175`) |

## État du prototype

État au 11 novembre 2026.

Ce que le prototype fait, sur les deux cibles avec le même cœur et la même interface :

- interface et dossier en français et en néerlandais (« testversie » jusqu'à la relecture par des électriciens flamands), langue devinée au premier lancement et changée dans Réglages ;
- étapes Projet (mentions du cartouche), Installation, Plan et Dossier ;
- schéma unifilaire dessiné à partir de la mise en page calculée par le cœur, sur un plan de travail sans cadre, avec zoom, déplacement et « Tout voir » automatique ;
- bibliothèque de symboles repliable, ajout par les boutons « Ajouter » du schéma (menu avec recherche, symboles récents et courants, ajouts en série), insertion d'un point ou d'un circuit entre deux autres, ou par glisser-déposer ;
- différentiels, circuits et points déplacés en les glissant (ou par « Monter », « Descendre », « Placé sous », « Protégé par », « Circuit » dans le volet), différentiel ou circuit inséré entre deux autres, circuit dupliqué, suppression suivie d'un message « Annuler » ;
- compteur (réseau), arrivée complète facultative (câble de la rue, disjoncteur de branchement et compteur dans un cadre en tirets, classe feu du câble d'arrivée, résistance de terre), parafoudre, terre reliée par son sectionneur, différentiel général dessiné sur la ligne du compteur quand il est seul en tête, différentiels, circuits, points, interrupteurs, appareils de tableau, type de câble et mode de pose ;
- repérage automatique, annulation et rétablissement ;
- règles RGIE référencées, affichées dans la barre d'état sous le schéma ;
- options d'une prise (contact de terre, sécurité enfant, étanche, interrupteur intégré) : le symbole suit à l'écran et dans le PDF, une prise sans terre est signalée, une combinaison hors tableau officiel passe en légende ;
- plan de position (`docs/adr/0009-plan-de-position.md`) : un niveau, murs tracés segment par segment avec leur mesure, noms de pièces, liste « À placer » tenue par le cœur (tableau, points, interrupteurs), mêmes repères que l'unifilaire, signalement de ce qui reste à placer, sélection croisée avec l'unifilaire (« Voir sur le plan », « Voir dans le schéma ») ;
- dossier paginé (A4 ou A3) : feuilles du schéma, légende, liste des circuits, plan de position à une échelle ronde, cartouche ; composé par le cœur et exporté en PDF vectoriel par le cœur, identique à l'aperçu (`docs/adr/0004-pdf-vectoriel.md`) ;
- sous-tableaux alimentés par un circuit d'un autre tableau, sur trois niveaux, une feuille par tableau dans le dossier, et câble d'arrivée du compteur au tableau principal (`docs/adr/0010-tableaux.md`) ;
- détail de la protection et du câble d'un circuit (courbe, pouvoir de coupure, disjoncteur différentiel, conducteurs, conducteur de protection, classe feu, longueur) et câble propre à un point (`docs/adr/0011-cable-et-protection.md`) ;
- une lampe commandée par l'interrupteur d'une autre lampe (« A2, A3 »), va-et-vient avec 0 à 4 interrupteurs intermédiaires dessinés un par un (`docs/adr/0012-interrupteurs.md`) ;
- essai de l'installation (bouton caché depuis le 23 décembre 2026), facultatif, sur le schéma et la vue Tableau : armer, couper ou tester les différentiels et les disjoncteurs, actionner les interrupteurs et voir ce qui s'allume et pourquoi le reste est éteint, allumer des appareils, simuler un défaut, mesurer, chercher une panne, sans rien enregistrer et sans vérifier la conformité (`docs/adr/0052-essai-de-l-installation.md`) ;
- vue 3D d'un niveau, prototype du 23 décembre 2026, à l'étape Plan : murs, ouvertures, escaliers, meubles et points électriques, à des hauteurs indicatives (`docs/adr/0053-vue-3d.md`) ; en option, ses images à la fin du dossier, de jour et de nuit (`docs/adr/0054-images-3d-dans-le-dossier.md`) ;
- fichier `.unifil` (`docs/adr/0003-fichier-unifil.md`) : sur desktop, chaque projet est un fichier enregistré automatiquement (par défaut dans `Documents/Unifil`) ; au lancement, un écran d'accueil (`docs/adr/0005-accueil.md`) : projets récents avec miniature et état du contrôle, modèles de départ (intégrés, et modèles personnels enregistrés depuis un projet, `docs/adr/0007-modeles-personnels.md`), section « Apprendre » (préparer le contrôle, symboles, règles, glossaire), « Mes informations » pour le cadre, visite guidée ; sur le web, le navigateur garde le travail, et le même fichier se télécharge et s'ouvre.

Vérifié : version web manipulée dans le navigateur ; version desktop compilée et lancée sous Windows, sans manipulation complète de la fenêtre. Le 11 novembre 2026, sous macOS : version web, PDF produit par le cœur et rendu par l'aperçu de macOS, démarrage du desktop. Non vérifié : Linux, impression sur papier, enregistrement du PDF et du projet depuis la fenêtre desktop.

Ce qui reste à porter depuis la maquette (liste revue le 14 décembre 2026 ; depuis le 11 novembre, la prise commandée par un interrupteur séparé, `docs/adr/0028-minuterie-et-prise-commandee.md`, le texte libre, `docs/adr/0026-transformateur-et-texte-libre.md`, et quatre circuits tout faits, `CircuitPreset` dans `crates/core-model/src/command.rs`, sont faits) :

- polices embarquées dans le PDF (PDF/A), dossier dans une autre langue que l'interface ;
- réglages rapides ;
- signatures, version automatique, saut de page manuel ;
- domotique (unités de commande de la section J du tableau 2.23 ; l'alarme, la parlophonie et les raccourcis de bibliothèque « Prise étanche »… sont faits le 15 décembre 2026, `docs/adr/0050-raccourcis-de-bibliotheque.md`, `docs/06-symboles-rgie.md`) ;
- traduction DE ; relecture du néerlandais par des électriciens flamands.
