# ADR 0035 — La vue « Tableau » est la face avant de chaque tableau, calculée par le cœur, en SVG

- Date : 13 décembre 2026.
- Statut : étape 1 réalisée et vérifiée en local (cœur, version web dans le navigateur sous macOS) ; feuille « Tableau » et étiquettes 1:1 du dossier réalisées le 13 décembre 2026 (format 22). La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : rien.
- Complète : [ADR 0010](0010-tableaux.md) (tableaux), [ADR 0015](0015-vue-par-ecran.md) (vue par écran), [ADR 0002](0002-cible-web.md) (budgets).

## Modification du 27 décembre 2026

Le dessin est refait d'après la maquette du lot 3 (`docs/propositions/2026-12-24-lot3-tableau.html`), choisie par l'utilisateur le 24 décembre 2026. Le cœur et le fichier ne changent pas.

- **Capot.** La vue s'ouvre sur un coffret fermé. « Retirer le capot » montre rails, goulottes, peignes, fils et bornier de terre. C'est un réglage de vue : ni commande, ni donnée du projet ; il est oublié à la fermeture.
- **Chemin du courant.** Capot retiré, le circuit choisi est relié à l'arrivée par les goulottes, à travers ses différentiels (`chain` et `route`, `ui/src/lib/boardDraw.ts`).
- **Phases.** La maquette colorait trois phases à tour de rôle. Le modèle ne connaît pas la phase d'un circuit : le fil d'un circuit monophasé reste brun. Brun, noir et gris ne servent qu'aux appareils qui portent toutes les phases.
- **Barres.** La largeur des rangées passe dans la barre des vues, la place libre et la phrase « à titre indicatif » dans celle du bas. La section du câble n'est plus sur l'étiquette : elle est dans la fiche et l'infobulle.

## Contexte

Demande de l'utilisateur du 13 décembre 2026, inspirée d'une fonction vue dans un autre logiciel : un troisième onglet de l'étape Installation, à côté de « Schéma » et « Liste des circuits ». Il montre le tableau qu'on construit (compteur, différentiels, disjoncteurs, câbles) et la place qu'il prend. Analyse et avis de l'agent `expert-rgie` : `docs/propositions/2026-12-13-vue-tableau.html`.

Le même jour, l'utilisateur a accepté les cinq réponses proposées par l'analyse :

1. une vue de face en SVG plutôt qu'une vraie 3D ;
2. une table fixe de largeurs, et plus tard un seul réglage global « disjoncteurs 1P+N en 2 modules » ;
3. une réserve de 20 % proposée, réglable plus tard, signalée par un simple conseil ;
4. une feuille « Tableau » facultative dans le dossier, décochée par défaut (étape 4) ;
5. un groupe « différentiel et ses circuits » n'est pas coupé entre deux rangées s'il tient sur une rangée neuve.

Le Livre 1 n'impose ni réserve de place, ni ordre sur le rail, ni taille de coffret (avis de l'agent `expert-rgie`, 13 décembre 2026). Il exige le repérage des appareils et des tableaux (3.1.3.1, 3.1.3.3 a).

## Décision

- **Un seul modèle.** `board_view::faces` calcule la face de chaque tableau à partir du document. On n'enregistre rien. Les appareils sont les différentiels, les disjoncteurs des circuits (avec la fonction différentielle et les départs vers un sous-tableau), les appareils de dérivation (`Branch.device`) et le parafoudre. L'ordre sur le rail est celui du schéma (`Document::board_circuits`) : un second ordre n'entrera jamais dans le document. Réordonner depuis cette vue passera par `MoveCircuit` et `MoveDifferential`.
- **Groupes.** Chaque tableau se découpe en groupes, dans cet ordre :
  - les circuits sur l'arrivée d'un sous-tableau ;
  - chaque différentiel suivi de ses circuits ;
  - le parafoudre, après la première tête du tableau principal.

  Les appareils d'une dérivation suivent le disjoncteur de leur circuit.
- **Rangées.** Une rangée fait 13, 18 ou 24 modules, au choix pour chaque tableau (`Board::row_modules`, 13 par défaut ; commande `SetBoardWidth`, format 31, révisé le 24 décembre 2026). Un groupe qui ne tient pas dans ce qui reste de la rangée passe à la suivante. Un groupe plus large qu'une rangée entière est coupé.
- **Largeurs.** Ce sont des valeurs d'usage, en modules de 17,5 mm :
  - disjoncteur : autant de modules que de pôles, donc 2 pour un circuit monophasé (révisé le 23 décembre 2026, voir plus bas) ;
  - disjoncteur différentiel : 2 modules en monophasé, 4 en triphasé ;
  - différentiel : 2 modules en 2 pôles, 4 au-delà ;
  - parafoudre : autant de modules que de pôles ;
  - appareil de dérivation : 1 module, sauf le délesteur et le contacteur d'un circuit triphasé (2).

  Un test vérifie que chaque clé de `catalog::DEVICES` a sa largeur.
- **« 2P » partout (23 décembre 2026, décision de l'utilisateur).** Cette vue écrivait « 1P+N » et comptait 1 module, alors que le schéma écrivait « 2P ». `Document::breaker_poles` donne maintenant les pôles à toutes les vues.
  - Raison : dans un circuit monophasé domestique, la surintensité est détectée sur les deux conducteurs actifs, sauf derrière un disjoncteur différentiel qui coupe les deux (4.4.4.2, p. 119).
  - Largeur : 2 modules (Hager MWN220A, catalogue belge, lu le 23 décembre 2026). Des 2P compacts existent (Vynckier Unibis, annoncé moitié moins large) : on garde le plus large, pour ne pas proposer un coffret trop petit. Le réglage global prévu devient donc « disjoncteurs 2P en 1 module ».
- **Étiquettes.** Chaque place porte le nom écrit par l’utilisateur (`Slot.name`) et, pour un différentiel, son numéro dans le tableau (`Slot.number`), dans le même ordre que la fiche. L’interface coupe le nom pour le dessin ; le nom complet reste dans l’infobulle. L’ordre vient de `Document::board_holders`, partagé avec le schéma.
- **Fils et détails.** Chaque place dit ce qui l’alimente (`Slot.holder`), son calibre, sa sensibilité et la section de son câble. L’interface dessine bornes, levier, peignes et câbles à partir de là. Ce dessin est schématique : le modèle ne connaît pas la phase de chaque circuit, aucune répartition n’est affirmée.
- **Coffret proposé.** C'est le plus petit nombre de rangées qui tient après les retours à la ligne et qui laisse `RESERVE_PERCENT` = 20 % de place libre. On ne propose rien d'autre. La place libre est donnée rangée par rangée (`spare`), avec le nombre de bornes du bornier de terre (une par circuit, plus l'arrivée). Aucun constat n'en découle : le texte n'exige rien.
- **Écran.** `Screen::Board` (`"board"`) : `View.boards` n'est calculé que sur cet écran (ADR 0015). L'interface l'annonce quand l'étape Installation montre l'onglet « Tableau ».
- **Interface.** `ui/src/lib/BoardView.svelte` dessine `View.boards` en SVG, sans rien calculer d'autre que le passage des modules aux pixels. Le compteur et le câble d'arrivée sont dessinés hors du coffret.

  Un clic, ou Entrée, choisit ce que l'appareil représente : le circuit, le différentiel, la dérivation, le parafoudre ou le compteur. La fiche s'ouvre comme sur le schéma, et le choix reste d'une vue à l'autre. La bibliothèque s'efface. Suppr, Ctrl + D et Alt + flèches ne font rien dans cette vue, comme dans la liste.

  Une phrase sous les tableaux dit que le coffret est proposé à titre indicatif et que le RGIE n'impose ni réserve ni ordre.

## Alternatives écartées

- **Vraie 3D (WebGL)** : une bibliothèque de l'ordre de 120 à 180 Ko compressés pour un JavaScript de l'interface de 141 Ko sur 300. Il faudrait aussi un second dessin pour le PDF vectoriel. WebGL est fragile sous Linux, et une caméra se manie mal au pavé tactile (`docs/04-ux.md`).
- **Un ordre du rail enregistré à part** : deux ordres à tenir d'accord, contraire à la règle 1 de `AGENTS.md`.
- **Un catalogue de largeurs par fabricant** : fausse précision et maintenance lourde pour une aide indicative.
- **Un constat de réserve insuffisante** : aucun article ne le fonde (règle 4 de `AGENTS.md`).

## Vérification

Vérifié en local le 13 décembre 2026, sous macOS.

- `pnpm test` : 245 tests du cœur passent, dont 9 dans `board_view.rs` et `the_view_carries_the_boards_only_on_the_board_screen` dans `engine.rs`. Ils couvrent :
  - les largeurs selon le réseau, le triphasé et la fonction différentielle ;
  - le passage d'un groupe à la rangée suivante, et la coupure d'un groupe trop large ;
  - la réserve de 20 % et la place libre par rangée ;
  - le parafoudre, les appareils de dérivation et le catalogue complet ;
  - les sous-tableaux et leur départ, le tableau vide ;
  - l'envoi seulement sur l'écran `board`.
- `pnpm build:web` passe. Le module WebAssembly fait 556 Ko compressé (1 741 Ko brut) pour un budget de 1,5 Mo. Le JavaScript de l'interface fait 142,8 Ko compressé pour 300 Ko. Ces mesures comprennent les changements non commités d'autres sessions.
- `cargo build -p unifil-desktop` passe.
- À l'écran, version web construite (`ui/dist`, 1440 × 900), projet d'exemple :
  - 3 rangées de 13 modules, 31 utilisés, 8 libres (20 %) ;
  - un clic sur le disjoncteur F ouvre la fiche du circuit F ;
  - le circuit passé en triphasé donne 4 modules et un coffret de 4 rangées ;
  - l'annulation ramène 31 / 8, et F reste choisi ;
  - la console ne montre aucune erreur.
- Non vérifié : la fenêtre desktop, Windows, Linux, un projet à sous-tableaux à l'écran (couvert par un test du cœur), le temps d'un clic mesuré sur le projet de référence (`perf/`), la taille de texte à 150 %.

## Conséquences

- `ui/src/lib/types.ts` suit le contrat : `BoardFace`, `BoardSlot`, `View.boards`, l'écran `board` de `show`. `prefs.ts` garde la vue `board`.
- Étapes suivantes (`docs/propositions/2026-12-13-vue-tableau.html`, § 8) :
  - glisser pour réordonner, avec les commandes existantes ;
  - ~~la largeur des rangées~~ : faite le 24 décembre 2026, avec une vue qui se zoome comme le schéma (tableau entier à l'ouverture, lettre et calibre agrandis de loin, noms à l'horizontale), une feuille « Tableau » qui continue sur une autre au-delà de 6 rangées, et des étiquettes 1:1 coupées entre deux appareils quand la rangée dépasse le papier ;
  - une réserve et des sauts de rangée réglables, avec le réglage global des 2P compacts en 1 module (format de fichier + 1) ;
  - ~~la feuille « Tableau » facultative du dossier, et les étiquettes de repérage imprimées~~ : faites le 13 décembre 2026 (format 22) : `Meta::dossier_boards` ajoute une feuille par tableau, `Meta::dossier_labels` des bandes d'étiquettes à l'échelle 1:1 (1 module = 17,5 mm), décochées par défaut ; test `dossier::tests::board_and_label_sheets_and_old_part_and_presets_render_to_pdf` ;
    Depuis le 28 décembre 2026 (lot 5), il n'y a plus qu'une feuille, « Tableau et étiquettes » : chaque rangée est une bande à découper, à la taille réelle (17,5 mm par module, 15 mm de haut), avec le nom et les valeurs de chaque appareil et un trait qui doit mesurer 5 cm une fois imprimé. Une feuille porte huit rangées en A4, onze en A3 ; une rangée de plus de 14 modules en A4, de 21 en A3, est coupée entre deux appareils ; une rangée vide n'a pas de bande. Le format ne change pas : `SetDossierLabels` est la seule commande, et un ancien fichier qui demandait l'une ou l'autre feuille imprime celle-ci (`Meta::board_sheets`) ;
  - la nomenclature, qui reprendra le même comptage.
- Règles possibles plus tard, dans un lot à part avec `expert-rgie` : tableau dans les volumes 0 à 2 (7.1.5.2 a), différentiels d'une salle de bain dans son local (7.1.4.3), interrupteur-sectionneur général (5.3.5.1 b).
