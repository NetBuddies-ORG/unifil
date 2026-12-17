# ADR 0049 — Un escalier peut tourner sur des marches et prend la taille que le dessin demande

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). Non vérifié : la fenêtre desktop à l'écran, le PDF ouvert dans un lecteur, Windows et Linux.
- Remplace : rien.
- Complète : [ADR 0017](0017-meubles-escaliers-et-sens-des-portes.md) (formes d'escalier, dont il lève « escalier en angle à marches tournantes »), [ADR 0036](0036-projet-de-demonstration.md) (escaliers de la démonstration), [ADR 0003](0003-fichier-unifil.md) (format 29).

## Contexte

Le 15 décembre 2026, le porteur a demandé de retravailler l'escalier de la démonstration : « il est en angle et il ne fit vraiment pas bien à la pièce ».

Ce qu'on a relevé dans `demo.unifil` :
- l'import Trikker ([ADR 0030](0030-import-trikker.md)) fait de chaque `Trap` une volée droite ;
- au rez, l'escalier en angle du dessin d'origine était donc devenu deux volées. La première mesurait 0,50 × 0,77 m, la seconde 0,50 × 0,50 m, tournée de 103° ;
- les deux volées se chevauchaient, et la seconde entrait dans le mur extérieur ;
- à l'étage, c'était pareil : une volée de 0,60 × 2,50 m et une de 0,60 × 0,50 m, tournée de 256°, qui traversait le mur extérieur.

Les limites de l'ADR 0017 empêchaient aussi de dessiner ce que le porteur voulait. Une volée faisait au moins 0,50 m et la largeur au moins 0,50 m. Le porteur veut pouvoir faire « 10 cm si je veux pour la première volée ». Il veut un escalier « complètement adaptatif à mes besoins, même si incohérent en réel ». Il a aussi demandé des marches tournantes plutôt qu'un palier.

## Décision

**Forme.** `StairShape` reçoit une quatrième valeur, `winder`, « Marches tournantes » (« Met verdreven treden » en néerlandais).
- Elle a les mêmes mesures que l'escalier en angle :
  - `width_cm` ;
  - `length_cm` pour la première volée ;
  - `length2_cm` pour la seconde ;
  - `mirror` pour tourner à gauche.
- Elle couvre le même sol et garde les mêmes poignées.
- Le coin carré n'est plus un palier. Il est découpé en trois marches de 30° chacune, en éventail depuis le coin intérieur (`plan::quarter_stair`, paramètre `winders`).
- La fiche de l'escalier propose quatre formes, en deux lignes : « Droit | En angle », puis « Marches tournantes | Colimaçon ».
- `SetStairShape` vers `winder` agit comme vers `quarter` : une seconde volée de 1,50 m si elle n'en avait pas, et 0,90 m de largeur en quittant le colimaçon. Passer de « En angle » à « Marches tournantes » ne perd aucune mesure.

**Tailles** (`plan::stair_ok`, `STAIR_MIN_CM`, `SPIRAL_MIN_CM`). L'escalier suit le dessin, même si personne ne le construirait ainsi :
- volée droite : de 0,20 à 3 m de large, de 0,10 à 10 m de long ;
- escalier qui tourne (en angle, marches tournantes) : même largeur, et chaque volée de 0 à 10 m. Une volée de 0 cm fait commencer ou finir l'escalier sur son virage, pour une fin propre dans la continuité (demande du porteur, 15 décembre 2026). Les deux volées peuvent être à 0 : il ne reste que le virage ;
- colimaçon : de 0,50 à 3 m de diamètre ;
- les maximums ne changent pas ;
- l'interface suit ces mêmes limites (`STAIR_WIDTH_CM`, `STAIR_FLIGHT_CM` et `STAIR_SPIRAL_CM` dans `ui/src/lib/plan-snap.ts`), pour les poignées comme pour la fiche.

**Dessin d'une volée courte ou nulle.**
- Une volée compte autant de marches que sa longueur divisée par 25 cm, arrondi, avec au moins une marche (deux avant cet ADR).
- Une volée droite d'une seule marche n'a pas de trait de marche, et sa flèche la traverse d'un bord à l'autre.
- Une volée de 0 cm n'a aucune marche. Le contour ne garde que les vrais coins : le L devient un rectangle, ou un carré si les deux volées sont à 0. La flèche part du bord du virage, ou y finit.
- `SetStairShape` garde une volée de 0 cm entre « En angle » et « Marches tournantes ». Vers « Droit » ou « Colimaçon », une volée de moins de 0,10 m reprend la longueur habituelle de 3 m.
- Le cœur (`plan.rs`) et l'aperçu de l'interface (`stairPreview`) dessinent pareil.

**Fichier.** Format 29.
- Un fichier de format 28 s'ouvre tel qu'il était.
- Un fichier qui annonce un format inférieur à 29 et porte des marches tournantes est refusé comme abîmé (`file::upgrade`).
- Les petites tailles n'ont pas de garde : aucun ancien fichier valide n'en contient.

**Export Trikker.** Des marches tournantes s'écrivent comme un escalier en angle : deux `Trap`. Trikker n'a pas de forme à marches tournantes connue (`docs/08-export-trikker.md`).

**Démonstration.** `demo.unifil` a été corrigé par les commandes du cœur (`RemoveStair`, `AddStair`, `SetStairShape`, `SetStair`), jamais à la main. Il a un escalier par niveau :
- **rez :** des marches tournantes de 0,40 m de large. Une première volée de 0,75 m longe le mur extérieur vers la droite, l'escalier tourne à gauche, puis une volée de 1,74 m monte le long du salon. La largeur prévue de 0,50 m a été ramenée à 0,40 m : entre le bout de la cloison et le mur extérieur, il ne reste que 43 cm ;
- **étage :** une volée droite de 0,60 × 2,40 m, qui remplit le couloir à côté de la « Chambre 2 ».

## Alternatives écartées

- **Une option « Virage : Palier | Marches tournantes » de l'escalier en angle** : c'était la proposition. Le porteur a préféré une forme de plus, visible dans le menu.
- **Garder des minimums réalistes (0,50 m)** : le porteur veut que l'escalier suive son dessin, même incohérent en réel. Un escalier n'a aucun rôle réglementaire sur ce plan (ADR 0017).
- **Un minimum de 10 cm pour les deux volées d'un escalier qui tourne** : retenu d'abord, puis abaissé à 0 le même jour, à la demande du porteur.
- **Une volée droite de 0 cm** : un escalier droit sans longueur n'a rien à dessiner. Il garde 0,10 m au minimum.
- **Reconnaître deux `Trap` à angle droit comme un seul escalier à l'import Trikker** : non demandé. Ce n'est pas fait, et « deux `Trap` ne redeviennent pas un quart tournant » reste vrai.
- **Accrocher l'escalier aux murs** : non demandé. Les poignées et la fiche suffisent, maintenant que les tailles sont libres.

## Vérification

Vérifié en local le 15 décembre 2026, sous macOS :
- `cargo test -p core-model` (318 tests), dont :
  - `a_staircase_turns_on_winders_and_takes_any_size_the_drawing_needs` ;
  - `format_29_winders_are_written_read_and_refused_in_older_files` ;
  - `a_staircase_turns_a_quarter_or_winds_around_a_post` : une seconde volée de plus de 10 m est refusée ;
  - `the_demonstration_stairs_stay_inside_their_walls` : un escalier par niveau, et aucun point des murs, pris à 0,5 cm à l'intérieur de leurs faces, ne tombe dans l'emprise d'un escalier ;
  - `the_web_demonstration_project_opens_and_names_no_one` reste vert ;
- `cargo clippy -p core-model --all-targets -- -D warnings`, `pnpm check:ui` ;
- `node --test ui/e2e/plan-snap.test.mjs` : les tests de l'escalier passent. Un échec existait déjà, sans rapport avec ce changement : `estimatePrintScale` est absent de `plan-snap.ts` ;
- à l'écran, sur `pnpm dev:web`, dans la démonstration :
  - l'escalier du rez est dessiné en marches tournantes, dans ses murs ;
  - la fiche montre les quatre formes ;
  - une première volée de 0,10 m, puis de 0 m, est acceptée : à 0, l'escalier commence sur ses marches tournantes ;
  - l'étage montre une seule volée dans le couloir ;
  - la console ne montre aucune erreur.

Non vérifié : la feuille « Plan de position » du PDF ouverte dans un lecteur, la fenêtre desktop, Windows et Linux.

## Conséquences

- Le format passe à 29 : une version plus ancienne d'Unifil refuse un fichier écrit par celle-ci.
- Toute nouvelle règle qui touche aux formes d'escalier prend `quarter` et `winder` ensemble (`turns` dans `Plan.svelte`, `StairShape::Quarter | StairShape::Winder` dans le cœur).
- Au rez de la démonstration, l'escalier passe sous des symboles déjà posés dans cette pièce (G1, G2, P3, P4, un radiateur). Ils n'ont pas été déplacés.
- Restent ouverts : l'escalier en U, la rotation libre à la souris, l'accrochage aux murs, le lien entre les escaliers de deux niveaux, la reconnaissance d'un escalier en angle à l'import Trikker.
