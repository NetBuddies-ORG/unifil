# ADR 0011 — Le circuit porte le détail de sa protection et de son câble, et un point peut avoir son propre câble

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : rien.
- Complète : [ADR 0010](0010-tableaux.md) (tableaux), [ADR 0003](0003-fichier-unifil.md) (format 8 du fichier).

## Contexte

Le septième écart relevé dans Trikker (`docs/07-releve-trikker.md`, § 10) porte sur trois manques :

- le câble par tronçon ;
- le détail du câble : conducteurs, conducteur de protection, classe feu, longueur ;
- le détail de la protection : courbe, pouvoir de coupure, disjoncteur différentiel.

Choix de l'utilisateur du 11 novembre 2026 : longueurs tapées à la main, un câble propre à un point, et le disjoncteur différentiel comme option du disjoncteur.

L'avis de l'agent `expert-rgie` du même jour figure dans `docs/01-domaine-rgie.md`, § 7, sous-section « Protection, câble et tronçons ».

## Décision

**Modèle (format 8).** Tous les nouveaux champs ont une valeur par défaut : un fichier de format 7 s'ouvre tel qu'il était dessiné.

- `Circuit.curve` : courbe B, C ou D ; C par défaut.
- `Circuit.breaking_ka_x10` : pouvoir de coupure, au choix 3 ; 4,5 ; 6 ou 10 kA ; 3 kA par défaut. Rien n'est proposé sous 3 kA, le minimum en logement (5.3.5.5 e). La règle « pouvoir de coupure trop faible » n'a donc pas lieu d'être : `file::validate` refuse ces valeurs.
- `Circuit.rcd` : fonction différentielle d'un disjoncteur différentiel, avec sa sensibilité (10, 30, 100 ou 300 mA) et son type (A, B ou F ; le type F est à vérifier). C'est un appareil pour un circuit : il est refusé sur le départ d'un sous-tableau.
- `Circuit.conductors` : nombre de conducteurs, conducteur de protection compris. Vide, il suit le réseau.
- `Circuit.protective` : présence du conducteur de protection ; oui par défaut.
- `Circuit.fire_class` : classe de réaction au feu (tableau 4.6), « non précisée » par défaut.
- `Circuit.length_m` : longueur tapée à la main.
- `Point.segment` : câble propre au tronçon qui mène à ce point (type, section, pose, longueur). Le nombre de conducteurs et le conducteur de protection restent ceux du circuit.

**Dessin.**

- La courbe précède le calibre : « C20 ».
- Un disjoncteur différentiel ajoute sa sensibilité et son type sous le calibre (« 0,03A A »). Il entre dans la légende, car il est absent tel quel du tableau 2.23.
- Le câble s'écrit « XVB 3G2,5 Cca » : « G » avec conducteur de protection, « X » sans, comme « 4X10 » dans la figure 3.1. La classe feu n'est écrite que si elle est précisée.
- Le câble propre à un point s'écrit après le symbole du point.
- La longueur ne s'imprime pas : le RGIE ne l'exige qu'hors logement (3.1.2.2 b).

**Règles.**

- `breaker_too_high` : le calibre se compare à la plus petite section du circuit, tronçons compris (4.4.1.4).
- `socket_section_too_small` : un circuit qui a une prise est en 2,5 mm² sur tout son parcours (tableau 5.1).
- `needs_30ma`, `too_many_circuits` et `charger_own_differential` : un disjoncteur différentiel de 30 mA au plus est le différentiel propre de son circuit. Le circuit ne compte plus parmi les 8 du différentiel placé plus haut.
- `missing_protective_conductor` : erreur, vérifiée (5.4.3.6).
- `fire_class_fca` : avertissement, sauf pour un câble enterré ou aérien (5.2.7.2).
- `conductors_inconsistent` : conseil de cohérence, sans article. Il signale moins de conducteurs que les conducteurs actifs du circuit, plus le conducteur de protection.
- La chute de tension, la longueur maximale et le court-circuit minimal ne sont pas codés comme règles : le Livre 1 renvoie aux règles de l'art. Depuis le 17 décembre 2026, la longueur maximale protégée est une aide affichée dans la fiche du circuit, jamais une règle ni une impression (`docs/adr/0051-aide-longueur-maximale-protegee.md`).

**Interface.** Les nouveaux réglages d'un circuit sont repliés sous « Protection et câble : plus de réglages », pour que le volet reste simple (`docs/04-ux.md`). Le câble propre à un point se règle dans le volet du point.

**22 novembre 2026 — la fiche d'un circuit n'a plus de repli.** À la demande de l'utilisateur (« pas de sous-menu à ouvrir, que tout soit visible au premier coup d'œil »), le repli « Protection et câble : plus de réglages » est retiré : tous les réglages de câble et de protection sont visibles, dans l'ordre du schéma, en deux blocs titrés. « Protection » : « Protégé par » (liste déroulante sur toute la largeur, libellé au-dessus, nom jamais coupé : une liste de tous les choix devenait trop longue avec plusieurs différentiels, choix de l'utilisateur du même jour), courbe et calibre côte à côte, lus comme « C20 », avec le sens de la courbe dessous ; pouvoir de coupure ; triphasé ; disjoncteur différentiel, avec sensibilité et type montrés une fois la case cochée. « Câble » : type ; conducteurs et section côte à côte, lus comme « 3G2,5 » ; pose avec son dessin ; conducteur de protection ; classe de réaction au feu ; longueur. Le sous-tableau vient en dernier. La fiche défile si elle dépasse la hauteur ; « Supprimer » est au pied, toujours visible ; les autres gestes sont une rangée fine sous le titre. En 1440 × 900 à 100 %, la fiche d'un circuit triphasé défile (corps de 969 px pour 659 px visibles). Voir `docs/04-ux.md`, « Fiche de réglages en blocs titrés ». Le câble propre se règle désormais sur la dérivation (`docs/adr/0024-interrupteurs-sur-le-fil.md`).

## Alternatives écartées

- **Le tronçon comme objet à part entière**, comme le nœud « Leiding » du fichier Trikker : il aurait fallu un arbre de câbles dans le circuit. Un câble propre à un point couvre le cas observé, un câble plus long ou plus fin vers un point éloigné.
- **Le disjoncteur différentiel comme un différentiel avec un seul circuit** : il aurait fallu deux objets et deux symboles pour un seul appareil, et les règles de tête de tableau l'auraient visé à tort.
- **Calculer la longueur sur le plan** : le tracé des câbles est prévu plus tard (`docs/02-specification-fonctionnelle.md`).

## Vérification

- `pnpm test` : 115 tests du cœur. Ils couvrent :
  - le calibre comparé au tronçon le plus fin ;
  - la section des prises sur tout le parcours ;
  - le disjoncteur différentiel (borne, 8 circuits, schéma, légende, liste, refus sur un départ) ;
  - le conducteur de protection et la notation G / X ;
  - la courbe, le pouvoir de coupure, la classe feu, la longueur et le nombre de conducteurs ;
  - l'aller-retour par le fichier ;
  - l'ouverture d'un fichier de format 7.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop` : passent.
- À l'écran (version web, 11 novembre 2026) :
  - on coche la fonction différentielle d'un circuit, et le schéma affiche « 0,03A A » ;
  - on donne un câble propre au point d'un moteur, et le schéma l'écrit à côté du point ;
  - les deux essais ont été annulés ;
  - la console ne montre aucune erreur.

## Conséquences

- `ui/src/lib/types.ts` suit le contrat : `Curve`, `Rcd`, `Segment`, `DifferentialType` avec F, les nouvelles commandes, `Row.curve` et `Row.rcbo`.
- La liste des matériaux, qui additionnera les longueurs, reste à faire (lot 8b).
- Questions pour un organisme agréé (`docs/01-domaine-rgie.md`, § 9) :
  - un disjoncteur différentiel en tête de tableau doit-il faire 40 A ?
  - le type F convient-il ?
  - une borne derrière un type A est-elle admise si elle détecte elle-même le courant continu ?
