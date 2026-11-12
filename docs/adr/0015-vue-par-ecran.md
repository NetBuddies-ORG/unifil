# ADR 0015 — La vue du cœur ne porte que ce que l'écran affiché dessine

- Date : 12 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : rien.
- Complète : [ADR 0004](0004-pdf-vectoriel.md) (`View.sheets`), [ADR 0009](0009-plan-de-position.md) (`View.plans`), [ADR 0002](0002-cible-web.md) (budgets), [ADR 0014](0014-niveaux-du-plan.md) (niveaux du plan).
- Numérotation : écrite en parallèle des ADR 0013 et 0014 de `main` sous le numéro 0013, renumérotée 0015 à la fusion du 12 novembre 2026.

## Contexte

Mesures du 12 novembre 2026 (`docs/performance/rapport-2026-11-12.md`, projet de référence `perf/fixtures/reference.unifil` : 3 tableaux, 40 circuits, 400 points, 4 niveaux, Mac M4 Pro) : chaque réponse de `Engine::dispatch`, même à un simple clic, recalculait et renvoyait toute la vue.

- Taille : 1,18 Mo de JSON. Les feuilles du dossier (`sheets`) en faisaient 39 %, le schéma découpé pour l'impression (`pages`) 16 %, les plans des 4 niveaux (`plans`) 9 %.
- Calcul : `Engine::view()` prenait 5,6 ms, dont 3,4 ms pour `dossier::sheets` et 1,6 ms pour `plan::scenes`. La conversion en JSON prenait 3,1 ms.
- Un clic coûtait 9,0 ms en natif et 28,9 ms en WebAssembly avant tout affichage. À l'écran web, il fallait 37,5 ms à pleine vitesse et 106 ms avec un processeur émulé 4 fois plus lent, pour un budget de 50 ms.

Or seul `Dossier.svelte` lit `sheets` et `pages`, et seul `Plan.svelte` lit `plans`, et seulement le premier niveau.

## Décision

- L'interface annonce l'écran affiché par `Request::Show { screen, floor }`, en JSON `{"op":"show","screen":"dossier"}`. `screen` vaut `home`, `project`, `installation`, `plan` ou `dossier`. `floor` est facultatif et désigne le niveau du plan affiché. Un écran inconnu est refusé (`bad_request`) et ne change rien.
- L'`Engine` garde l'écran annoncé, y compris à l'ouverture, à la création d'un projet et à l'annulation. Au départ, l'écran est `home`.
- `View.sheets` et `View.pages` ne sont calculés et envoyés que sur l'écran `dossier`. Ailleurs, ce sont des listes vides.
- `View.plans` ne contient que le plan du niveau affiché, et seulement sur l'écran `plan`. Ailleurs, la liste est vide. Si le niveau est absent ou inconnu, c'est le premier niveau qui est envoyé. `remaining` et `to_place` comptent toujours tous les niveaux.
- `Show` n'est pas une `Command`. Elle ne crée pas d'étape d'annulation, ne rend pas le projet « à enregistrer » et ne fait pas écrire le stockage du navigateur. Le précédent est `Request::Texts`.
- `Request::Pdf` calcule ses feuilles lui-même : le PDF est identique quel que soit l'écran.
- Dans l'interface, un seul `$effect` de `App.svelte` envoie `show` à chaque changement d'écran ou d'étape, seulement après `init`, et par `bridge.send`, pas par `send()`. Aucun autre endroit ne l'envoie. Si une modification plus récente a déjà répondu, la réponse à `show` est ignorée.

## Alternatives écartées

- **Une requête « donne-moi le dossier » à part** : deux chemins pour la même donnée, et un dossier périmé dès qu'on modifie le cartouche, le papier ou qu'on annule depuis l'écran Dossier.
- **Des patchs, c'est-à-dire des différences de vue** : c'est ce que prévoit `docs/03-architecture.md`, mais c'est beaucoup plus lourd. On le garde pour plus tard, si les mesures le demandent encore.
- **Calculer le dossier en arrière-plan** : le cœur n'a pas de threads, puisqu'il doit compiler en WebAssembly.

## Vérification

Vérifié en local le 12 novembre 2026 sous macOS.

- Tests du cœur (`pnpm test`, 133 réussis) :
  - `the_view_carries_the_dossier_only_on_the_dossier_screen` : aucune feuille hors du Dossier, des feuilles identiques à `dossier::sheets`, et des feuilles à jour après le passage à l'A3, l'annulation, le rétablissement et une modification du cartouche ;
  - `the_pdf_is_the_same_whatever_the_screen` ;
  - `an_unknown_screen_is_refused_and_changes_nothing` ;
  - `the_plan_screen_gets_the_level_shown_alone_and_counts_every_level`.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop` (11 + 4) et `cargo test -p core-license -p license-tool` passent.
- À l'écran, dans la version web (navigateur intégré, macOS), avec le projet de référence :
  - réponse de 430 Ko sur Installation, de 457 Ko sur Plan et de 1,08 Mo sur Dossier ;
  - 12 feuilles affichées ;
  - passage à l'A3 (10 feuilles), puis annulation (12 feuilles) ;
  - retour à l'accueil, réouverture, et projet retrouvé après rechargement ;
  - aucune erreur dans la console.
- Mesures : `docs/performance/rapport-2026-11-12.md`, section 11. Un clic sur l'écran Installation coûte 1,9 ms en natif au lieu de 9,0, et 6,5 ms en WebAssembly au lieu de 28,9. À l'écran web, le clic passe de 37,5 à 22,5 ms à pleine vitesse, et de 106 à 71 ms avec un processeur 4 fois plus lent.
- Non vérifié : la fenêtre desktop à l'écran (WKWebView, WebView2, WebKitGTK).

## Conséquences

- **Contrat** : la variante `show` s'ajoute dans `ui/src/lib/types.ts`. `View.sheets`, `View.pages` et `View.plans` gardent leur forme, mais peuvent être vides.
- **Agents** : un écran qui lit une partie de la vue réservée à un écran doit être annoncé par `show` ; c'est une règle de `crates/AGENTS.md` et de `ui/AGENTS.md`. Une nouvelle donnée coûteuse de la vue suit la même règle.
- **Coût à l'entrée du Dossier** : une réponse complète, environ 24 ms en WebAssembly sur la machine de mesure. Chaque modification faite sur cet écran garde ce coût.
- **Ouverture** : elle compte désormais deux requêtes, `open` puis `show`. À l'écran web, l'ouverture mesurée ne s'est pas améliorée.
- **Plusieurs niveaux à l'écran** ([ADR 0014](0014-niveaux-du-plan.md), fusionné le 12 novembre 2026) : `App.svelte` garde le niveau affiché (`planFloor`, lié à `Plan.svelte`) et l'envoie dans `floor` avec l'écran ; `Plan.svelte` retrouve son plan par `PlanScene.floor`. Changer d'onglet coûte une requête `show`, sans commande.
- **Reste ouvert** : le budget de 50 ms reste dépassé avec un processeur ralenti 4 fois (71 ms). Les pistes sont dans le rapport : catalogues envoyés une fois, pas de vue pour les requêtes sans effet, IPC desktop sans double encodage, patchs.
