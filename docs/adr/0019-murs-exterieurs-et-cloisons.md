# ADR 0019 — Deux sortes de murs, extérieur (30 cm) et cloison (10 cm), et le bâti en gris

- Date : 12 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). Non vérifié : l'application desktop à l'écran, le PDF ouvert dans un lecteur ou imprimé en noir et blanc, Windows et Linux.
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md) (murs du plan), [ADR 0013](0013-ouvertures-et-symboles-au-mur.md) (ouvertures et collage au mur), [ADR 0003](0003-fichier-unifil.md) (format 14).

## Modification du 23 décembre 2026

L'utilisateur a jugé les murs extérieurs « très épais ». Ce qui suit remplace les valeurs et le dessin décrits plus bas :

- **Épaisseur** : un mur extérieur fait 20 cm au lieu de 30 ; une cloison reste à 10 cm.
- **Dessin** : deux traits fins et un intérieur gris clair (`#e3e7ec`), au lieu d'un gris plein, à l'écran comme sur la feuille. Les contours sont tracés avant les intérieurs, pour que deux murs s'ouvrent l'un dans l'autre.
- **Fichier, format 30** : à l'ouverture d'un fichier plus ancien (`plan::to_30`), ce qui était collé à un mur extérieur avance de 5 cm pour le toucher encore. Des prises « côte à côte » déjà placées une à une repassent en « x4 », pour n'en perdre aucune.
- **Conséquence** : une version d'Unifil antérieure refuse un fichier de format 30.

## Contexte

Le 12 novembre 2026, l'utilisateur a jugé le noir des murs et des portes « trop fort », et voulu un mur intérieur plus fin qu'un mur extérieur.

Jusqu'ici, tous les murs étaient dessinés à 15 cm, en `#1b2330`, la couleur des symboles électriques. Le mur n'avait ni type ni épaisseur (`Wall { id, x1, y1, x2, y2 }`). Les distances de collage au mur (`plan::mount`) supposaient 15 cm.

Le RGIE ne dit rien de l'épaisseur ni de la couleur des murs ; la figure 3.2 les trace en trait simple (`docs/06-symboles-rgie.md`).

Réponses de l'utilisateur :
- la teinte grise vaut à l'écran et sur le dossier ;
- deux outils, « Mur extérieur » et « Cloison » ;
- deux épaisseurs fixes, 30 et 10 cm ;
- les murs déjà tracés deviennent des cloisons.

## Décision

**Teinte.**
- Murs, portes, fenêtres, portes de garage et escaliers passent en gris `#5d6878`, à l'écran (`Plan.svelte`) comme sur la feuille du dossier (`BUILDING` dans `dossier.rs`). Ce gris est celui des légendes ; son contraste sur blanc est d'environ 5,6:1.
- Les meubles s'éclaircissent encore (`#9aa3b0`).
- Les symboles électriques et leurs repères restent en `#1b2330`. Le mur choisi reste à la couleur d'accent.

**Type de mur** (`WallKind`, `Wall.kind`) :
- `exterior` : 30 cm ;
- `partition` : 10 cm, et c'est la valeur par défaut.

L'épaisseur n'est qu'un repère dessiné ; rien n'est contrôlé contre elle.

**Commandes** :
- `AddWall` reçoit `kind` ;
- `SetWallKind { wall, kind }` change le type en un pas annulable. L'axe du mur ne bouge pas.

« Reprendre les murs » d'un nouveau niveau recopie aussi leur type.

**Dessin** :
- Le mur se trace sur son axe, à l'épaisseur de son type, prolongé d'une demi-épaisseur à chaque bout pour fermer les coins. Une cloison qui finit dans un mur extérieur y disparaît.
- Les tableaux d'une ouverture et la largeur de mur effacée suivent l'épaisseur du mur qui la porte (`OpeningView.wall_cm`).
- Les mesures restent prises sur l'axe (ADR 0009).

**Collage au mur.** `Mount.offset_cm` se compte désormais depuis la face du mur, et non plus depuis son axe :
- prise 17 cm, prise réseau 21, applique 19, tableau 13, interrupteur 31 ;
- ce sont les distances d'avant, moins 7,5 cm (la demi-épaisseur d'un mur de 15 cm) ;
- l'interface ajoute la demi-épaisseur du mur proche.

Un symbole déjà posé ne bouge pas quand son mur change de type : « symboles qui suivent leur mur » reste ouvert (ADR 0013).

**Fichier.** Format 14. Un fichier de format 4 à 13 n'a pas de `kind` : ses murs sont des cloisons. Un type inconnu rend le fichier abîmé (`file_damaged`).

**Écran.**
- Dans « Murs et pièces », les outils « Mur extérieur » et « Cloison » remplacent « Mur ».
- La fiche d'un mur choisi propose « Mur extérieur | Cloison ».

## Alternatives écartées

- **Deviner le type par le contour de la maison** : se trompe dès qu'un contour n'est pas fermé, avec une annexe, un garage accolé ou un mur mitoyen, et l'utilisateur ne comprendrait pas l'erreur.
- **Épaisseur libre ou choisie dans une liste** : un réglage de plus, pour un dessin qui n'est qu'un repère (`docs/04-ux.md`, principe 2).
- **Anciens murs en murs extérieurs** : leurs prises déjà collées mordraient dans 30 cm de mur. En cloisons de 10 cm, elles restent hors du mur.
- **Un troisième type « non précisé » de 15 cm** : un état de plus dans le modèle et dans la fiche, pour une transition.
- **Gris à l'écran seulement** : le dossier sert justement à lire où sont les appareils, et l'écran et la feuille ne font qu'un seul dessin (ADR 0013).

## Vérification

Vérifié en local le 12 novembre 2026, sous macOS :

- **`pnpm test` (155 tests)**, dont `an_outside_wall_is_thicker_than_a_partition_and_its_openings_follow`. Il vérifie :
  - les épaisseurs ;
  - les tableaux d'une porte à travers 30 cm ;
  - le changement de type en un pas, sans déplacer l'axe ;
  - les types recopiés vers un nouveau niveau ;
  - un fichier de format 13 lu en cloisons, un type inconnu refusé.

  La feuille du plan trace ses murs en gris et aucun en noir ; les tests des portes et des portes de garage sont recalés sur 10 cm.
- **Builds et autres tests** : `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop -p unifil-perf -p core-license -p license-tool`, `tsc --noEmit`.
- **Version web dans le navigateur** :
  - pièce en murs extérieurs ;
  - mur central passé en cloison depuis sa fiche ;
  - cloison tracée avec l'outil ;
  - porte posée dans un mur de 30 cm ;
  - teinte relevée à l'écran, `rgb(93, 104, 120)`.
- **Corrigé au passage** : la section ouverte d'office de la colonne de gauche ne change plus dès qu'on prend un outil. Avant, tracer le premier mur d'un niveau vide refermait « Murs et pièces ».

Non vérifié :
- le PDF imprimé, en particulier en noir et blanc ;
- l'application desktop à l'écran ;
- la jonction d'une cloison avec le milieu d'un mur extérieur, vue de près sur papier ;
- la taille de texte à 150 %.

## Conséquences

- **Contrat du cœur.**
  - `Wall` gagne `kind`, `WallView` gagne `kind` et `thickness_cm`, `OpeningView` gagne `wall_cm`.
  - `AddWall` reçoit `kind`, et `SetWallKind` est nouvelle.
  - `Mount.offset_cm` change de sens : il se compte depuis la face du mur.
  - `ui/src/lib/types.ts` suit.
- **Agents.** La règle « une distance de collage se compte depuis la face du mur » est reportée dans `crates/AGENTS.md`.
- **Lisibilité.** Un mur extérieur de 30 cm en gris forme une masse notable : à revoir sur papier avant de figer les valeurs.
- **Reste ouvert** :
  - symboles qui suivent leur mur quand il change ;
  - épaisseur au choix ;
  - remplissage hachuré des murs extérieurs ;
  - thème à fort contraste.
