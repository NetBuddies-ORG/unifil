# ADR 0013 — Le plan reçoit portes, fenêtres, portes de garage et escaliers, et un symbole mural se colle au mur, dos au mur

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous Windows). La fenêtre desktop et le fichier PDF n'ont pas été vérifiés à l'écran (voir « Vérification »).
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md) (plan de position, dont il lève le point ouvert « portes et fenêtres »), [ADR 0003](0003-fichier-unifil.md) (format 10 du fichier), [ADR 0004](0004-pdf-vectoriel.md) (feuille du dossier).

## Contexte

Le plan de position ne connaissait que des murs, des noms de pièces et des symboles posés droits sur une grille. Demande de l'utilisateur du 11 novembre 2026 : ajouter fenêtres, portes, portes de garage et escaliers, et que les prises se collent aux murs directement dans le bon sens.

Ces éléments décrivent le logement : ils aident à lire le plan. Aucun n'est une règle du RGIE, et aucune règle de validation n'est ajoutée.

La demande n'a pas été précédée d'une note de l'agent `analyste` : les choix marqués « hypothèse » ci-dessous ont été faits pendant le développement et restent à confirmer par l'utilisateur.

## Décision

**Une ouverture appartient à un mur.** `Floor.openings` : chaque `Opening` nomme son mur, son type (`door`, `window`, `garage`), la distance `at` du départ du mur à son bord le plus proche, sa largeur, et pour une porte son sens (`flip`, quatre valeurs : charnière d'un bord ou de l'autre, d'un côté du mur ou de l'autre). Elle n'a pas de coordonnées propres : elle suit son mur quand il bouge. Après chaque commande, `plan::tidy` la garde dans son mur (elle glisse, rétrécit, ou disparaît avec un mur supprimé ou devenu plus court que 30 cm), dans le même pas d'annulation.

**Un escalier est libre.** `Floor.stairs` : une volée droite, par son centre, sa largeur, sa longueur et son angle. La flèche montre le sens de la montée. Le nombre de marches dessiné vient de la longueur (une tous les 25 cm environ) : la hauteur et le nombre réel de marches ne sont pas demandés.

**Un symbole a un angle.** `Placement.angle`, en degrés, sens horaire, autour de son centre. Le cœur dit ce qui s'accroche à un mur et comment (`plan::mount` : quart de tour qui amène le côté mur en haut, distance du centre à l'axe du mur) : prise, prise réseau, applique murale, interrupteurs et tableau. Un point lumineux au plafond ou un appareil ne s'accroche pas. L'interface, qui tient déjà l'aimantation, colle le symbole au mur proche, du côté du pointeur, et envoie position et angle dans la commande ; Maj donne un placement libre. Loin d'un mur, un symbole garde l'angle qu'il avait.

**Le repère s'écarte du mur.** Le cœur donne la place du repère d'un symbole (`ItemView.label_at`, `label_anchor`) : en bas à droite pour un symbole libre, du côté opposé au mur pour un symbole mural, pour ne jamais l'écrire sur le mur.

**Un seul dessin.** Le cœur calcule les traits d'une ouverture et d'un escalier (`OpeningView.lines`, `StairView.lines`, en centimètres) ; l'écran et la feuille du dossier tracent les mêmes : le mur est effacé sur la largeur de l'ouverture, puis les traits sont dessinés en trait fin. Une porte : ses deux tableaux, le battant ouvert à angle droit et le quart de cercle qu'il balaie. Une fenêtre : les deux faces du mur et le vitrage. Une porte de garage : un trait interrompu.

**Commandes.** `add_opening`, `move_opening` (le long de son mur ou vers un autre), `set_opening_width`, `flip_opening`, `remove_opening`, `add_stair`, `move_stair`, `set_stair`, `remove_stair`. `place` et `move_placement` reçoivent `angle` (0 quand il manque).

**Fichier.** Format 10. Un fichier de format 4 à 9 s'ouvre tel quel : ni ouverture ni escalier, tous les symboles droits. `plan::valid` refuse ce qu'aucune commande ne produirait (ouverture sur un mur absent ou qui en dépasse, largeur ou angle hors limites). Un modèle personnel ne garde ni ouvertures ni escaliers (`file::blank_plan`).

## Hypothèses à confirmer

- Largeur d'une nouvelle ouverture : porte 0,80 m, fenêtre 1,20 m, porte de garage 2,40 m ; de 0,30 m à 6 m, jamais plus que le mur.
- Escalier nouveau : 0,90 m sur 3 m ; largeur de 0,50 à 3 m, longueur de 0,50 à 10 m ; volée droite seulement.
- Les interrupteurs et le tableau se collent aux murs comme les prises ; l'interrupteur reste à une taille de symbole du mur, pour se lire à côté d'une porte.
- Supprimer un mur supprime ses ouvertures.

## Alternatives écartées

- Ouverture à coordonnées propres : elle se détacherait du mur dès qu'une mesure est corrigée.
- Aimantation calculée par le cœur à chaque mouvement du pointeur : un aller-retour par mouvement ; l'aimantation reste dans l'interface, comme pour les murs (ADR 0009), et le cœur garde la règle (ce qui s'accroche, à quelle distance).
- Dessin de l'ouverture fait deux fois, à l'écran et dans le dossier : les deux finiraient par différer.

## Vérification

Le 11 novembre 2026, sous Windows :

- `cargo test --workspace --exclude unifil-desktop` : tout passe, dont les tests des ouvertures, du dessin d'une porte, des escaliers et de l'angle (`plan.rs`) ;
- `pnpm wasm`, `pnpm ui:build` et `cargo check -p unifil-desktop` réussissent ;
- version web manipulée dans le navigateur : pièce tracée, porte, fenêtre et porte de garage posées sur un mur, fenêtre glissée sur un autre mur, sens et largeur de la porte changés, escalier posé et tourné, prise, applique, interrupteur et tableau collés aux quatre murs, prise glissée d'un mur à l'autre, rechargement de la page, feuille « Plan de position » de l'aperçu du dossier.

Non vérifié : `cargo build` et `cargo test -p unifil-desktop` (le binaire était verrouillé par une application ouverte), la fenêtre desktop à l'écran, le fichier PDF ouvert dans un lecteur, un mur oblique à l'écran, macOS et Linux, les types TypeScript (le dépôt n'a pas de commande qui les vérifie).

## Conséquences

- Rien n'empêche deux ouvertures de se recouvrir sur un mur, ni un symbole d'être posé sur une ouverture.
- Un symbole collé à un mur ne suit pas le mur quand il est déplacé ou qu'une mesure est corrigée : il garde sa position et son angle.
- Les textes ajoutés n'existent qu'en français, comme le reste de l'interface à ce jour.
- Depuis le 12 novembre 2026, un mur est extérieur (30 cm) ou cloison (10 cm) ; les tableaux d'une ouverture suivent son mur et une distance de collage se compte depuis la face du mur ([ADR 0019](0019-murs-exterieurs-et-cloisons.md)).
- Reste ouvert : escaliers tournants (faits le 12 novembre 2026, avec les deux gestes d'une porte et la porte de garage redessinée : [ADR 0017](0017-meubles-escaliers-et-sens-des-portes.md)), portes coulissantes et doubles, largeur réglable à la souris, symboles qui suivent leur mur.
