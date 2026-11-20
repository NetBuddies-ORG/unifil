# ADR 0024 — Un circuit est fait de dérivations, et chaque dérivation enchaîne ses éléments : commandes, luminaires, prises, appareils

- Date : 17 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS), sur `main` depuis le 18 novembre 2026 ; deuxième lot le 20 novembre 2026. La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : le modèle et le dessin de l'[ADR 0012](0012-interrupteurs.md) (commande portée par la lampe, `control` et `switched_with`, interrupteur dessiné après la lampe).
- Complète : [ADR 0003](0003-fichier-unifil.md) (format 16 du fichier), [ADR 0009](0009-plan-de-position.md) (placements), [ADR 0011](0011-cable-et-protection.md) (câble propre).

## Contexte

L'utilisateur, électricien, compose un circuit comme il le câble. Sur chaque dérivation qui part du circuit, il enchaîne plusieurs éléments : « interrupteur ─ détecteur de mouvement ─ lampe », « prise ─ four », « interrupteur bipolaire ─ spot ». Dans Trikker, il pose ces éléments les uns à la suite des autres. Dans Unifil, un circuit est une liste de points ; l'interrupteur est un réglage de la lampe, choisi dans quatre listes déroulantes de la fiche (« Commandée par l'interrupteur de… », « Commande », « Interrupteurs intermédiaires », « Boutons ») et dessiné en petit après elle ; un appareil branché sur une prise ne peut pas être montré.

L'expert RGIE a relu la figure 3.1 du Livre 1 v07 (p. 62) le 17 novembre 2026 : chaque point commandé a sa propre dérivation, et l'interrupteur y est entre le fil du circuit et le luminaire, donc avant lui ; aucun interrupteur n'est sur le fil commun du circuit. C'est un exemple, pas une prescription (`docs/01-domaine-rgie.md`, § 7, convention de lecture « à vérifier »).

## Décision

Choix de l'utilisateur du 17 novembre 2026 :

- **Dérivations.** Un circuit est une liste ordonnée de dérivations. Chaque dérivation part du fil du circuit et enchaîne de 1 à 8 éléments, dessinés à la suite sur sa ligne, dans l'ordre de pose. Elle porte son câble propre et l'appareil de tableau éventuel (télérupteur, minuterie…). Elle s'ajoute par le « + » du circuit ; un élément s'ajoute par le « + » au bout d'une dérivation, ou s'insère entre deux éléments ; les deux se glissent aussi depuis la bibliothèque.
- **Commandes.** Interrupteur simple (E1), bipolaire (E4), double allumage (E6), va-et-vient (E7), variateur (E10), bouton-poussoir (E13), détecteur (E21) sont des éléments comme les autres. Les listes déroulantes de la fiche d'une lampe sont retirées ; la fiche d'une commande porte ses réglages.
- **Ce qu'une commande commande se calcule, rien n'est enregistré.** Une suite de commandes contiguës commande la suite de luminaires contigus qui la suit sur la même dérivation (« interrupteur ─ détecteur ─ lampe » : les deux commandent la lampe). Une prise, un appareil ou une nouvelle commande ferme le groupe. Une lampe sans commande devant elle n'est pas commandée : un conseil le signale.
- **Appareil fixe** : jamais commandé dans ce lot, même posé derrière un interrupteur ; il ferme le groupe.
- **Appareil branché.** Un appareil posé juste après une prise sur la même dérivation (« prise ─ four ») est l'appareil branché sur cette prise : dessiné sur le schéma, placé sur le plan avec le repère de sa prise, sans numéro propre, et il ne compte pas comme point de plus. Ses règles s'appliquent (un four exige son circuit, un lave-linge un 30 mA). Interprétation de produit, sans article.
- **Va-et-vient : un seul élément**, avec de 0 à 4 interrupteurs intermédiaires, dessiné E7, n × E9, E7, et placé sur le plan en 2 + n symboles. Une chaîne ne peut pas être incomplète.
- **Double allumage (E6)** : deux sorties. Par défaut, le premier luminaire qui suit est sur la sortie 1, les suivants du groupe sur la sortie 2 ; la séparation se règle.
- **Repères.** Seules les charges sont numérotées (luminaires, prises, appareils non branchés), dans l'ordre dérivation puis rang ; plusieurs charges sur une dérivation gardent chacune leur numéro, écrits « 1, 2 » à gauche. Une commande ne prend pas de numéro (3.1.2.1 a) ; sur le plan, chacun de ses symboles porte le repère des points qu'elle commande (« A1, A2 », jamais un intervalle) ; sur l'unifilaire, ce repère s'écrit sous elle seulement si elle commande au moins deux points. La lettre seule d'un circuit vaut quand il n'a qu'une charge.
- **Règles.** La limite RGIE de 8 points compte les charges : une lampe avec son interrupteur compte pour un point ; les commandes et les appareils branchés ne comptent pas (R5, R7, R9, R11, R12, circuits d'éclairage). Les symboles à placer comptent tout, commandes comprises. Conseils sans article : « Cet interrupteur ne commande aucune lampe », « Cette lampe n'a pas d'interrupteur ».
- **Ajout depuis le plan.** Une lampe ajoutée depuis le plan de position crée une nouvelle dérivation « interrupteur simple ─ lampe ».
- **Spot.** Un nouvel élément « Spot », dessiné avec le symbole G1 (point lumineux) suivi de la mention « spot », et « x n » quand plusieurs spots s'allument ensemble. G5 à G7 désignent des projecteurs et ne servent pas pour un spot encastré (tableau 2.23 G, p. 54).
- **Format 16.** Un fichier de format 15, et la copie de secours du navigateur, sont convertis à l'ouverture : chaque point devient une dérivation, avec sa commande devant lui ; une lampe « commandée par l'interrupteur de » une autre rejoint la dérivation de celle-ci ; les symboles d'interrupteur déjà posés sur le plan gardent leur place et leur identifiant.

Hors de ce lot : bouton-poussoir et télérupteur en parallèle (les boutons commandent la bobine, pas la lampe), ramification d'une dérivation. Ces deux points changent le format du fichier : chacun passera d'abord par une séance de questions (`/grill-me`).

### Deuxième lot (20 novembre 2026)

Choix de l'utilisateur, avis de l'expert RGIE du même jour (`docs/01-domaine-rgie.md`, § 7) :

- **Appareil commandé.** Une commande commande aussi les appareils qui suivent ses luminaires sur la dérivation, « comme une lampe » (« interrupteur ─ lampe ─ hotte »), toujours par le calcul (`Branch::groups`). Une prise, une commande ou une **source** (panneaux, onduleur : `Kind.source`, leur coupure relève du sectionnement, 5.3.3.1 a.2) ferme le groupe ; un appareil branché sur une prise n'est jamais commandé. Les appareils dédiés et la borne restent commandables (5.3.3.2 d n'exclut rien ; « interrupteur bipolaire ─ chauffe-eau » est un montage admis). Le repère de la commande comprend celui de l'appareil. Les comptages des règles ne changent pas.
- **Glisser une commande emporte ce qu'elle commande** (`MoveGroup`, `DetachGroup`), les deux sorties d'un double allumage comprises. Les boutons « Avant / Après » et Alt + flèches restent des pas de la commande seule.
- **Aperçu.** Avant de lâcher un interrupteur sur un repère d'insertion, ou au survol d'un interrupteur dans le menu ouvert depuis un repère, les éléments qu'il commandera s'éclairent (`ItemInsert.would_control`, calculé par le cœur sans changer le document).
- **Interrupteur seul depuis le plan.** La liste « Ajouter un point » du plan propose les interrupteurs ; l'interrupteur ouvre une nouvelle dérivation, et ses lampes s'ajoutent ensuite.
- **Télérupteur ou minuterie de dérivation** (choix de l'utilisateur, sur l'avis de l'expert : le tableau 2.23 E ne les réserve pas aux lampes). Ils se posent sur une dérivation qui a quelque chose à commander (`Branch::has_switchable`), et restent quand ce quelque chose disparaît : la saisie n'est jamais effacée, le conseil `device_controls_nothing` le signale, et un tel fichier est valide. Les tests aléatoires avaient montré qu'une dérivation sans lampe gardant son télérupteur était refusée par la validation.

Retiré, à ne pas réintroduire : la commande portée par la lampe (`Point.control`, `Point.switched_with`), les commandes `SetControl` et `SetSwitchedWith`, le catalogue `CONTROLS`, le placement `Placed::Control`, la liste à plat `Circuit.points`.

## Alternatives écartées

- Garder la commande comme réglage de la lampe et ne changer que la façon de l'ajouter : deux sources de vérité à réconcilier, pas d'appareil branché, et l'interrupteur ne peut pas se poser avant ses lampes.
- Une seule suite d'éléments par circuit (première version de cette décision, le même jour) : ne permet pas « prise ─ four » à côté de « interrupteur ─ lampe » ; l'utilisateur veut des sous-éléments par dérivation.
- Liste à plate avec un marqueur de nouvelle dérivation : chaque commande devrait recalculer les limites, et une erreur de marqueur créerait des dérivations fantômes.
- Commande « jusqu'au prochain interrupteur », même après une prise : le conducteur commandé devrait enjamber la prise. Écartée par l'utilisateur.
- Va-et-vient posé interrupteur par interrupteur : plus de gestes et des chaînes incomplètes possibles. Écartée par l'utilisateur.
- Interrupteur en série sur le fil commun du circuit : un contrôleur lirait qu'il coupe aussi les prises qui suivent (figure 3.1).
- Appareil branché numéroté comme un point : il compterait deux fois dans la limite de 8 points. Écartée par l'utilisateur.
- Câble propre par élément : plus de réglages pour un gain rare. Le câble se règle sur la dérivation.
- Spot dessiné avec G5 à G7 : ce sont des projecteurs.

## Vérification

À faire avant de passer le statut à « réalisé » :

- `pnpm test` : chaque commande, réussie et refusée (dérivation pleine, dérivation vidée qui disparaît, déplacement vers un départ de sous-tableau) ; groupes commandés (interrupteur ─ détecteur ─ lampe, interrupteur ─ lampe ─ lampe, prise ─ four, prise ─ lampe, E6) ; repères ; règles (8 points avec commandes et appareils branchés) ; mise en page (largeur d'une dérivation de 8 éléments paginable) ; plan (2 + n symboles, E7 et E9 justes) ; conversion d'un fichier de format 15 de référence, aussi par la copie de secours ; refus des fichiers de format 16 falsifiés ; tous les modèles intégrés passent les règles.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`.
- À l'écran : composer « interrupteur ─ détecteur ─ lampe » et « prise ─ four » par les « + », l'insertion et le glisser ; ouvrir un ancien projet ; le dossier PDF montre le même dessin.
- Budgets de performance : mesurer la mise en page et l'échelle du PDF sur le plus gros projet de mesure.

## Conséquences

- Contrat du cœur modifié (`Circuit`, `Branch`, `Point`, `Placed`, `Command`, `Labels`, `Scene`, `Request::Load`) : `ui/src/lib/types.ts` dans le même changement, et l'interface adaptée dans le même lot, sinon la cible web ne compile plus.
- Les schémas existants gagnent une colonne de largeur par interrupteur, et les dérivations longues élargissent les colonnes : l'échelle du dossier PDF peut baisser.
- Conversion : les repères changent quand une lampe « commandée par l'interrupteur de » une autre n'était pas sa voisine ; si les deux avaient un câble ou un appareil de tableau différents, ceux de la lampe qui porte l'interrupteur sont gardés.
- Questions ouvertes pour un organisme agréé (`docs/01-domaine-rgie.md`, § 9) : lecture d'un interrupteur sur le fil commun ; comptage R9 d'un ensemble commandé par un même interrupteur ; appareil branché sur une prise.
