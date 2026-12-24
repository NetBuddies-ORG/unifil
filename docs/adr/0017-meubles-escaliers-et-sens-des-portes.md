# ADR 0017 — Le plan reçoit des meubles d'une liste fixe, des escaliers en angle et en colimaçon, et deux gestes pour une porte

- Date : 12 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). Non vérifié : la fenêtre desktop à l'écran, le PDF ouvert dans un lecteur, Windows et Linux.
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md) (plan de position), [ADR 0013](0013-ouvertures-et-symboles-au-mur.md) (ouvertures et escaliers, dont il lève « escaliers tournants »), [ADR 0003](0003-fichier-unifil.md) (format 12), [ADR 0004](0004-pdf-vectoriel.md) (feuille du plan). Complété par [ADR 0044](0044-salle-de-bain-deduite-du-plan.md) : la baignoire et la douche comptent dans les règles de la salle de bain. Complété par [ADR 0049](0049-marches-tournantes-et-escaliers-de-toute-taille.md) : une forme « Marches tournantes » et des limites de taille abaissées (volée droite dès 0,10 m, volées d'un escalier qui tourne dès 0, largeur dès 0,20 m, colimaçon dès 0,50 m).

## Contexte

Le 12 novembre 2026, l'utilisateur a demandé quatre choses pour le plan de position :
- choisir une porte pour « l'inverser ou la retourner » ;
- une porte de garage ;
- des meubles ;
- un escalier en colimaçon ou en angle.

Ce qui existait :
- **Le sens d'une porte.** `Opening.flip` portait déjà les quatre sens d'une porte, mais un seul bouton les faisait défiler. Pour seulement « retourner » une porte, il fallait deux clics, en passant par une position non voulue. On ne choisissait une porte qu'en cliquant sur sa largeur dans le mur.
- **La porte de garage.** Elle existait, mais n'était qu'un trait interrompu dans l'axe du mur, qui se lisait mal comme une porte.
- **Les escaliers.** Seule la volée droite existait.
- **Les meubles.** Rien n'existait. Lave-linge, sèche-linge, lave-vaisselle, four, frigo et chauffe-eau sont déjà des points de l'installation (`catalog.rs`).

Réponses de l'utilisateur du 12 novembre 2026 :
- meubles d'une liste fixe, pas de formes libres ;
- meubles imprimés en trait fin dans le dossier ;
- un dessin plus parlant pour la porte de garage ;
- escalier en angle avec deux volées et un palier ;
- colimaçon d'un diamètre réglable, 1,40 m par défaut.

## Décision

**Porte.** `FlipOpening { opening, side }` :
- sans `side`, une porte met ses gonds à l'autre bord (« Inverser », bit 0) ;
- avec `side`, une porte ou une porte de garage ouvre de l'autre côté du mur (« Retourner », bit 1) ;
- tout autre cas est refusé (`invalid_value`) : une fenêtre ne se retourne pas, une porte de garage n'a pas de gonds.

Une porte se choisit aussi en cliquant sur son battant ou son arc.

**Porte de garage.** Elle se dessine ainsi :
- un trait fin à travers l'ouverture : la porte fermée ;
- en pointillé, côté garage, la porte relevée sous le plafond, sur 0,8 fois sa largeur (entre 0,60 et 2,20 m).

« Retourner » change ce côté.

**Escaliers.** `Stair.shape` vaut `straight`, `quarter` ou `spiral`.
- **En angle** : une volée de `length_cm`, un palier carré, puis une volée de `length2_cm` à angle droit. Elle tourne à droite, ou à gauche avec `mirror`.
- **Colimaçon** : des marches autour d'un poteau, sur 300°, dans un cercle de `width_cm` de diamètre. Il tourne dans le sens horaire, ou dans l'autre avec `mirror`.

`SetStairShape` change la forme et donne aux mesures nouvelles leur valeur habituelle :
- 1,50 m pour la seconde volée ;
- 1,40 m de diamètre pour le colimaçon ;
- 0,90 m de largeur en quittant le colimaçon.

Limites (`plan::stair_ok`) :
- volée : 0,50 à 3 m de large, 0,50 à 10 m de long ;
- colimaçon : 1 à 3 m de diamètre ;
- une forme sans seconde volée en a une de 0.

Le point `x`, `y` est le centre de ce que l'escalier couvre.

**Meubles.**
- **Liste fixe** (`plan::FURNITURE`) de douze meubles et sanitaires : lit simple, lit double, canapé, table et chaises, armoire, meubles de cuisine, évier, baignoire, douche, WC, lavabo, voiture.
- **Meuble télé et télévision** (24 décembre 2026, demande et réponses du porteur, format 31) :
  - Les deux sont du décor : jamais sur le schéma, sans repère ni alerte.
  - Le meuble télé (1,60 × 0,40 m) se pose au sol, comme les autres.
  - La télévision (1,25 × 0,10 m, soit 55 pouces ; 0,40 à 3 m de large, 0,05 à 0,40 m de profondeur) se colle au mur à moins de 50 cm, posée ou glissée, comme une prise. `Maj` la laisse libre.
  - Son centre est à 1,10 m du sol ; au-dessus d'un meuble télé, elle repose dessus (`plan::furniture_height`). Ces hauteurs sont des usages, pas des règles.
  - Sa fiche règle cette hauteur, de 0 à 2,50 m (`Furniture.height_cm`, commande `SetFurnitureHeight`). Elle ne sert qu'à la vue 3D.
  - Un fichier de format 30 ou moins qui en contient est refusé comme abîmé.
- **Jamais un appareil électrique** : un appareil est un point de l'installation, placé comme symbole. Un test vérifie qu'aucune clé de la liste n'est une clé du catalogue.
- **Données** : un meuble (`Floor.furniture`) porte sa clé, son centre, sa largeur et sa profondeur (0,20 à 10 m), et son angle.
- **Commandes** : `AddFurniture` (taille habituelle, dos vers le haut), `MoveFurniture` (avec l'angle), `SetFurnitureSize`, `RemoveFurniture`. Au plus 300 meubles par niveau.
- **Dessin** : le cœur trace ses traits (`FurnitureView.lines`, son emprise dans `outline`) et ceux de la liste dans une boîte de 40 × 40 (`PlanScene.furniture_choices`). L'interface ne dessine aucun meuble elle-même.
- **Écran** : en gris fin, sous tout le reste.
- **Dossier** : imprimé en trait fin gris (0,5 pt), sans entrée dans la légende. Ce n'est qu'un repère, sans rôle réglementaire : le RGIE 3.1.2.3 a) ne demande que les éléments électriques.
- **Niveaux et modèles** : un meuble n'est pas recopié par « reprendre les murs » d'un nouveau niveau, ni gardé par un modèle personnel (`file::blank_plan`).

**Fichier.** Format 12.
- Un fichier de format 4 à 11 s'ouvre avec des escaliers droits et sans meuble.
- Un bit de sens qu'une ouverture ne dessinait pas est effacé (`file::upgrade`) : aucun pour une fenêtre, le côté seulement pour une porte de garage.
- `plan::valid` refuse ce qu'aucune commande ne produirait : forme ou mesure hors limites, meuble inconnu, bit de sens impossible.

**Interface** (`docs/04-ux.md`, « Écran Plan ») :
- une section « Meubles et sanitaires » dans la colonne de gauche : un clic sur une ligne, un clic sur le plan, et le meuble posé est choisi ;
- une fiche par élément : largeur et profondeur, « Tourner d'un quart de tour », « Retirer du plan » ;
- la forme de l'escalier se choisit dans sa fiche (« Droit | En angle | Colimaçon »), pas dans trois outils.

## Alternatives écartées

- **Rectangle libre à tracer** : une seconde exception au principe « on décrit, on ne dessine pas » (`docs/04-ux.md`), que l'utilisateur n'a pas choisie.
- **Lave-linge, frigo, four… en meubles** : un second dessin d'un point de l'installation, contraire à la règle 1 d'`AGENTS.md`.
- **Meubles à l'écran seulement, ou au choix** : sur papier, « la prise derrière le lit » se retrouve d'un coup d'œil ; une case à cocher ajoutait un réglage pour peu de gain.
- **Garder un bouton qui fait défiler les quatre sens d'une porte** : deux clics et une position non voulue pour seulement retourner une porte.
- **Escalier en angle à marches tournantes, escalier en U** : non demandés. La forme reste un choix de la fiche, et une autre peut s'ajouter plus tard.
- **Trois outils d'escalier** : la forme se change après la pose, sans retirer l'escalier.

## Vérification

Vérifié en local le 12 novembre 2026, sous macOS :

- **`pnpm test` (147 tests)**, dont :
  - `a_garage_door_shows_its_lifted_door_on_the_garage_side` ;
  - `a_staircase_turns_a_quarter_or_winds_around_a_post` ;
  - `furniture_is_put_moved_sized_and_never_an_appliance` ;
  - le test des ouvertures (Inverser, Retourner, fenêtre refusée) ;
  - `a_format_11_file_opens_with_straight_stairs_no_furniture_and_tidy_openings` ;
  - `furniture_and_shaped_stairs_are_written_and_checked` ;
  - la feuille du plan, où le meuble est imprimé en trait gris fin et hors de la légende.
- **Builds et autres tests** : `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop -p unifil-perf -p core-license -p license-tool`, et les types TypeScript (`tsc --noEmit`).
- **Version web dans le navigateur** :
  - pièce tracée ;
  - porte choisie par son battant, puis « Inverser » et « Retourner » ;
  - porte de garage posée puis retournée ;
  - escalier passé en angle puis en colimaçon ;
  - lit double posé ;
  - feuille « Plan de position » de l'aperçu du dossier, avec le lit en gris fin.

Non vérifié :
- le PDF ouvert dans un lecteur ;
- la fenêtre desktop à l'écran ;
- Windows et Linux ;
- le coût d'un niveau chargé de meubles sur le projet de référence.

## Conséquences

- **Contrat du cœur.** `Command` gagne `set_stair_shape`, `add_furniture`, `move_furniture`, `set_furniture_size` et `remove_furniture`. `flip_opening` reçoit `side` et `set_stair` reçoit `length2_cm` et `mirror`. `PlanScene` gagne `furniture` et `furniture_choices`. `ui/src/lib/types.ts` suit.
- **Agents.** La règle « un meuble n'est jamais un appareil électrique » est reportée dans `crates/AGENTS.md`.
- **Langues.** Les textes ajoutés (`furniture.*`, `plan.stairShape.*`, `plan.flip*`) n'existent qu'en français, comme le reste de l'interface à ce jour.
- **Reste ouvert** :
  - déplacer un meuble ou un escalier avec rotation libre à la souris ;
  - portes coulissantes et doubles, escalier en U ;
  - coller un meuble contre un mur (fait pour la télévision seulement) ;
  - lien entre les escaliers de deux niveaux.
