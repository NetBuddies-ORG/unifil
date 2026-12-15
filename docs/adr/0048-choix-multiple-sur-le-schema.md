# ADR 0048 — Plusieurs éléments choisis ensemble sur le schéma se déplacent ou se suppriment en une commande

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local (web, macOS).
- Remplace : rien.
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md) (une commande emmène son groupe), [ADR 0043](0043-un-numero-par-derivation.md) (numéros par dérivation).

## Contexte

Demande de l'utilisateur, 15 décembre 2026 : choisir plusieurs éléments par Ctrl + clic pour les glisser ensemble, par exemple une prise et l'appareil qui la suit, ou deux points d'un circuit à passer sur un autre. Jusqu'ici, la sélection était un seul `Target` (`ui/src/App.svelte`, `selected`). Glisser un élément envoyait `MoveItem` ou `DetachItem`, qui ne prennent qu'une suite d'éléments qui se touchent sur une seule dérivation (`command/tree.rs`, `run_of`). Déplacer deux points pris dans deux circuits demandait donc deux gestes et deux étapes d'annulation. Ctrl + clic gauche servait à déplacer la vue du schéma, comme Espace + glisser, la molette ou un glisser sur le fond.

Les questions ont été posées et tranchées avec l'utilisateur le 15 décembre 2026 (analyse préalable, `CLAUDE.md`).

## Décision

- **Geste.** Sur le schéma (étape Installation, vue Schéma), Ctrl + clic, ou Cmd + clic sur Mac, ajoute un élément au choix ou l'en retire. Ctrl ne déplace plus la vue : Espace + glisser, la molette (bouton du milieu) et le glisser sur le fond restent. Un clic simple revient à un seul élément. Échap vide le choix.
- **Ce qui se choisit ensemble.** Seulement des éléments (`Point`), de n'importe quelles dérivations et de n'importe quels circuits. Ctrl + clic sur une dérivation, un circuit, un différentiel ou un autre objet le choisit seul.
- **Un choix du moment.** Rien n'est enregistré dans le projet ; le format du fichier ne change pas. Le choix vit dans l'interface (`picked`), à côté de `selected`, qui reste l'un des éléments du lot, le dernier cliqué.
- **Une commande par geste.** Trois commandes du cœur, chacune une seule étape annulable, tout ou rien :
  - `MoveItems { points, branch, at }` : les éléments arrivent côte à côte sur `branch`, avant l'élément qui y est à `at`, dans l'ordre du schéma (`Document::ordered_circuits`). Refus `BranchFull` si la dérivation dépasse `MAX_ITEMS`.
  - `DetachItems { points, circuit, at }` : ils forment une nouvelle dérivation à la place `at` du circuit (places comptées avant le déplacement). Refus `BoardInUse` sur le départ d'un sous-tableau, `BranchFull` au-delà de `MAX_ITEMS` éléments, `CircuitFull` au-delà de `MAX_BRANCHES` dérivations.
  - `RemoveItems { points }` : chaque élément part seul ; une commande ne retire pas ce qu'elle commande.
  - `points` compte de 1 à `MAX_PICKED` (64) éléments ; un élément nommé deux fois compte une fois. Dans `MoveItems` et `DetachItems`, une commande (interrupteur, détecteur…) emmène son groupe, comme `MoveGroup` (`Branch::span_of_control`). Une dérivation vidée disparaît dans la même étape. Le code est dans `crates/core-model/src/command/tree.rs` (`picked_runs`, `move_picked`, `detach_picked`, `remove_picked`).
- **Écran.** Chaque élément choisi porte le contour de la sélection. Glisser l'un d'eux emporte le lot : la carte du glisser dit « N éléments », ce qui part s'éclaire, et il n'y a pas de fantôme (la scène n'en calcule qu'un, pour un seul élément). La fiche de droite dit « N éléments choisis », liste chacun avec son circuit et sa dérivation (un clic l'ouvre seul) et ne propose que « Supprimer ». Le menu du clic droit sur un élément du lot ne propose que « Supprimer ». Suppr retire le lot, avec « Annuler » dans le message. Copier, couper, coller, dupliquer et Alt + flèches ne font rien sur un lot. Un lot ne se copie pas par Alt + glisser.
- **Hors du schéma.** Le plan de position, la liste des circuits et la vue Tableau gardent un seul choix ; en les ouvrant, le lot se vide et l'élément choisi reste.

## Alternatives écartées

- Envoyer une suite de `MoveItem` : plusieurs étapes d'annulation, et un refus au milieu laisserait la moitié du lot déplacée.
- Un groupe gardé dans le document, qui bougerait toujours ensemble : changement de format pour un besoin qui n'est pas demandé. Une commande emmène déjà ce qu'elle commande, et une dérivation se déplace déjà d'un bloc.
- Maj + clic : moins habituel que Ctrl/Cmd + clic ; il reste libre pour choisir une plage plus tard.
- Laisser chaque élément sur sa propre dérivation à l'arrivée : moins prévisible que le même résultat qu'un élément seul, côte à côte.

## Vérification

Vérifié en local sur macOS le 15 décembre 2026 :

- `pnpm test` : `elements_chosen_together_move_side_by_side_in_reading_order`, `elements_chosen_together_are_refused_all_or_nothing`, `a_chosen_switch_brings_what_it_switches`, `elements_chosen_together_make_one_new_branch` (`command/tests.rs`). Les trois commandes entrent aussi dans le test de suites au hasard (`engine.rs`), qui vérifie que le document reste valide et que l'annulation est exacte.
- `pnpm check:ui`, `pnpm build:web`, `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- `pnpm e2e` : sur le projet d'exemple, Cmd + clic (Ctrl hors macOS) sur deux éléments de deux circuits, glisser du lot sur l'autre circuit, une seule annulation, puis Suppr.
- À l'écran (version web construite, macOS) : contour des éléments choisis, fiche, menu réduit, message et « Annuler ».

Pas vérifié : la cible desktop à l'écran, Windows et Linux (Ctrl + clic).

## Conséquences

- Contrat du cœur : trois variantes de `Command`, dans `ui/src/lib/core.gen.ts` régénéré. L'IA (`ai.rs`) ne les propose pas.
- Ctrl + glisser ne déplace plus la vue du schéma : à dire dans les notes de version.
- Même comportement sur le desktop et le web ; rien ne dépend du réseau.
- Reste ouvert : choix multiple sur le plan de position, Maj + clic pour une plage, choix au lasso, fantôme d'un lot.
