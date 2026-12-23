# ADR 0009 — Le plan de position est une seconde vue du modèle : murs tracés, mesures facultatives, un niveau

- Date : 11 novembre 2026.
- Statut : réalisé (lot 1) ; vérifié en local sur la version web (macOS). La fenêtre desktop n'a pas été vérifiée à l'écran (voir « Vérification »).
- Remplace : rien.
- Complète : [ADR 0003](0003-fichier-unifil.md) (format 6), [ADR 0004](0004-pdf-vectoriel.md) (feuille du dossier), [ADR 0005](0005-accueil.md) (système visuel), [ADR 0007](0007-modeles-personnels.md) (un modèle ne garde pas le plan).

## Contexte

Le dossier remis au contrôle contient un schéma unifilaire et un plan de position (RGIE, Livre 1, 3.1.2). Le plan situe « à l'échelle » (chapitre 2.12, le texte ne fixe aucune échelle) les tableaux, boîtes, socles, points lumineux, interrupteurs, machines et appareils fixes cités sur l'unifilaire (3.1.2.3 a), avec le même repère (3.1.2.1 a). Unifil ne produisait que l'unifilaire.

Règle du produit : un point existe une fois, l'unifilaire et le plan n'en sont que deux vues.

L'analyse a posé quatre questions à l'utilisateur le 11 novembre 2026. Ses réponses :

1. dessiner le logement avec un **outil mur**, segment par segment (la réponse proposée était des pièces rectangulaires) ;
2. **mesures facultatives** : affichées en mètres pendant le tracé, corrigeables, jamais obligatoires ;
3. le PDF reste possible quand des points ne sont pas placés, **avec un signalement** ;
4. **un seul niveau** pour commencer.

## Décision

**Modèle.** `Document.floors` est une liste de niveaux ; chaque niveau porte ses murs (`Wall`), ses noms de pièces (`Room`) et ses symboles (`Placement`). Tout est en centimètres entiers, de 0 à 10 000 sur chaque axe. Un `Placement` ne copie rien du point : il dit ce qu'il représente (`Placed` : le tableau, un des éléments d'un point, un des interrupteurs d'une lampe) et où. Un document a toujours au moins un niveau ; l'interface n'en montre qu'un.

**Ce qui se place est calculé, jamais enregistré** (`plan::wanted`) : le tableau une fois, un point autant de fois que sa quantité, une lampe commandée autant d'interrupteurs que son mode de commande en dessine (`catalog::Control::symbols`). Les appareils de tableau et le parafoudre ne se placent pas. Retirer un point, baisser sa quantité ou retirer son interrupteur enlève les symboles en trop dans la même commande (`plan::prune`), donc dans le même pas d'annulation.

**Repères.** Un symbole du plan porte le repère calculé pour l'unifilaire ; un interrupteur porte celui de ce qu'il commande.

**Commandes.** `add_wall`, `set_wall_length`, `move_corner`, `remove_wall`, `add_room`, `rename_room`, `move_room`, `remove_room`, `place`, `move_placement`, `remove_placement`. `place` est refusée quand tout est déjà sur le plan (`already_placed`).

**Mesures.** La longueur d'un mur se lit pendant le tracé et se corrige ensuite. Corriger une mesure garde le départ et la direction du mur et pousse ce qui est construit au-delà (`push_walls`) : un mur qui repart du coin dans une autre direction est emporté entier, un mur dans la direction du déplacement s'allonge ou raccourcit. Une pièce rectangulaire reste rectangulaire. Glisser un coin déplace les murs qui s'y rejoignent.

**Signalement.** Règle `points_to_place` (avertissement, 3.1.2.3 a, vérifié) : nombre de symboles encore à placer, dès que l'installation a un point. Elle ne bloque rien.

**Dossier.** Une feuille « Plan de position » par niveau qui a au moins un symbole, après la liste des circuits. Le plan est imprimé à la plus grande échelle ronde qui tient dans la feuille (1 : 20 à 1 : 500), écrite sur la feuille ; l'A3 prend une échelle plus grande que l'A4. Les symboles gardent une taille lisible quelle que soit l'échelle. Les symboles hors tableau 2.23 sont repris en légende, comme sur l'unifilaire. Sans symbole placé, le dossier s'imprime comme avant.

**Murs alignés (23 décembre 2026, demandé par l'utilisateur).** Un mur tracé dans le prolongement d'un autre se réunit à lui (`join_aligned`) : 2 m puis 7,5 m font un seul mur de 9,5 m, avec une seule cote, en une étape d'annulation. Il faut deux murs du même type, bout à bout, alignés à 1 cm près, et aucun autre mur à leur jonction : ce coin sert encore à l'autre mur. Les portes et fenêtres restent en place. Les murs d'un fichier déjà enregistré ne sont pas réunis à l'ouverture.

**Fichier.** Format 6. Un fichier de format 4 ou 5 s'ouvre tel quel, avec un niveau vide : tout est à placer. `file::validate` refuse un plan qu'aucune commande ne produirait (coordonnées hors limites, mur trop court, nom de pièce vide, plus de symboles que l'installation n'en a).

**Modèles.** Un modèle personnel ne garde ni murs, ni noms de pièces, ni positions : ils décrivent un logement précis et peuvent nommer ses occupants (`file::blank_plan`).

**Interface.** Étape « Plan » entre Installation et Dossier : liste « À placer » (un clic arme un élément, chaque clic sur le plan en pose un, puis la liste passe au suivant ; le glisser fait la même chose), outils « Sélectionner », « Mur » et « Nom de pièce » (depuis le 12 novembre 2026, les outils sont des lignes de la colonne de gauche et « Sélectionner » est l'état par défaut : `docs/04-ux.md`, « Écran Plan »). Aimantation : coins existants, horizontale et verticale, grille de 10 cm ; depuis le 14 décembre 2026, repères d'alignement (axe, face, écarts égaux, même longueur) et un mur par geste (`docs/04-ux.md`, « Écran Plan »). L'écran ne calcule ni repère, ni liste, ni mesure : il dessine `View.plans` (depuis l'[ADR 0015](0015-vue-par-ecran.md), le seul niveau affiché, sur l'écran Plan).

## Écart assumé

`docs/04-ux.md`, principe 1, dit « aucun outil trait, aucune grille à régler ». L'outil mur en est un : c'est le choix de l'utilisateur, pour pouvoir dessiner un logement qui n'est pas fait de rectangles. Il est limité à un geste (cliquer, cliquer) et la grille ne se règle pas.

## Alternatives écartées

- Pièces rectangulaires posées et redimensionnées : plus simple, proposé par l'analyse, écarté par l'utilisateur.
- Enregistrer la liste « à placer » : elle divergerait de l'installation ; elle est calculée.
- Refuser le PDF tant que tout n'est pas placé : les projets existants ne s'imprimeraient plus.
- Mesures obligatoires : le RGIE demande un plan à l'échelle sans fixer d'échelle ; un croquis proportionné suffit pour commencer.

## Vérification

Le 11 novembre 2026, sous macOS :

- `cargo test --workspace` : tout passe, dont les tests du plan (`plan.rs`, `file.rs`, `rules.rs`, `dossier.rs`, `engine.rs`) ;
- `pnpm build:web` et `cargo build -p unifil-desktop` : les deux cibles compilent ; module WebAssembly 229 Ko compressé (budget 1,5 Mo) ;
- version web manipulée dans le navigateur : murs enchaînés, pièce fermée sur un coin, pose en série, déplacement, mesure corrigée, coin glissé, nom de pièce, rechargement de la page ;
- PDF produit par le cœur et rendu par `pdftoppm` : feuille « Plan de position », échelle, légende.

Non vérifié : la fenêtre desktop à l'écran, Windows, Linux, l'impression sur papier, un plan de plusieurs centaines de points (budget de fluidité de `docs/03-architecture.md`), l'usage au pavé tactile.

## Conséquences

- Tout projet qui a des points affiche l'avertissement « à placer » tant que son plan n'est pas fini, y compris les projets existants et ceux créés depuis un modèle.
- Une mesure corrigée ne déplace que les murs joints bout à bout : un mur qui s'arrête au milieu d'un autre, les symboles et les noms de pièces restent où ils sont.
- Rien n'empêche de poser un symbole sur un mur ou sur un autre symbole ; les repères se déplacent à la main depuis le 13 décembre 2026 ([ADR 0040](0040-plan-a-l-echelle-du-papier.md)).
- Reste ouvert (lots suivants) : plusieurs niveaux à l'écran (faits, [ADR 0014](0014-niveaux-du-plan.md)) ; portes et fenêtres (faites, [ADR 0013](0013-ouvertures-et-symboles-au-mur.md)) ; fond de plan importé (fait, [ADR 0018](0018-fond-de-plan.md), sans archive) ; sélection croisée avec l'unifilaire (faite le 13 novembre 2026, `docs/04-ux.md`, « Écran Plan ») ; ajout d'un point depuis le plan (fait le 13 novembre 2026 : `Command::AddPointOnPlan` crée le point au bout de son circuit et pose son symbole en une seule étape d'annulation) ; repères déplaçables ; le compteur et les boîtes de connexion du réseau sur le plan.
- À faire relire par l'agent `expert-rgie` : la sévérité de `points_to_place` et la présence du compteur sur le plan.
