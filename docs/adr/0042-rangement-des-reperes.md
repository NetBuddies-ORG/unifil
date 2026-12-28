# ADR 0042 — Les repères du plan de position se rangent d'eux-mêmes

- Date : 14 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0040](0040-plan-a-l-echelle-du-papier.md), [ADR 0041](0041-eclairage-a-part-sur-le-plan.md).

## Contexte

Après l'ADR 0040, le plan de démonstration reste difficile à lire : au rez, beaucoup de repères (« AD5 », « P3 ») se chevauchent ou mordent sur un symbole, un mur ou un nom de pièce. L'ADR 0040 avait gardé ce rangement pour plus tard. Le 14 décembre 2026, l'utilisateur demande de l'attaquer.

Il a répondu le même jour aux questions de l'analyse :

- les repères se rangent tout seuls ;
- un repère déplacé à la main reste toujours où il a été posé ;
- un repère sans place libre est signalé à l'écran ;
- les repères sont au même endroit à l'écran et sur toutes les feuilles, « Éclairage à part » compris.

## Décision

- Le rangement est calculé par le cœur à chaque scène d'un niveau (`plan::arrange_labels`, appelé par `plan::scene`). Rien n'est enregistré et le format ne change pas : les anciens projets, dont la démo, sont rangés dès leur ouverture.
- L'écran et la feuille du dossier lisent la même place (`ItemView.label_at`, `label_anchor`). Les deux feuilles d'« Éclairage à part » reprennent les places de la scène entière.
- Un repère ne touche ni un autre repère, ni un autre symbole, ni un mur (à son épaisseur), ni un nom de pièce. Les meubles, zones, images, portes et escaliers ne comptent pas.
- La largeur d'un repère se compte avec les largeurs des polices du PDF (`pdf::text_width`, gras), à la taille du papier (`PlanSizes`).
- Ordre :
  1. Les repères déplacés à la main (`Placement::label`) sont posés d'abord et ne bougent jamais ; les autres les évitent.
  2. Les autres sont rangés dans l'ordre des symboles posés. Chacun garde sa place habituelle quand elle est libre (`label_place` : à l'opposé du mur, ou en bas à droite). Bouger un symbole ne déplace donc que les repères autour de lui.
  3. Sinon, le repère prend la première place libre parmi huit autour du symbole, centrées sur lui : droite, gauche, dessous, dessus, puis les coins. S'il n'en trouve pas, il essaie huit places un peu plus loin (0,6 fois la taille du symbole).
  4. Sans place libre, il garde sa place habituelle et porte `ItemView.label_crowded`. L'écran le montre en couleur d'avertissement, avec une infobulle qui invite à le glisser ; la feuille, jamais.
- Dans le menu, « Remettre le repère à sa place » devient « Ranger le repère automatiquement » : le repère déplacé à la main revient au rangement.

### Noms de pièces (24 décembre 2026)

Demandé par l'utilisateur : un nom de pièce ne doit plus être barré par un symbole.

- Le cœur range d'abord les noms (`plan::arrange_rooms`), puis les repères, qui les évitent toujours. Rien n'est enregistré : `Room.x/y` et le format ne changent pas. `RoomView.at` donne le décalage, en centimètres entiers, lu par l'écran et par la feuille.
- Un nom évite les symboles, les murs, les autres noms et les repères déplacés à la main. Sa place est gardée quand elle est libre.
- Sinon, il prend la place libre la plus proche, à quatre fois sa hauteur au plus, sans mur entre elle et son point : il reste dans sa pièce.
- Sans place libre, il prend celle où il est le moins couvert.
- Un nom glissé à la main part de l'endroit où il est écrit. Lâché sur un symbole, il s'écarte aussi : le fichier ne dit pas s'il a été posé à la main.
- La 3D garde le point enregistré.
- Les meubles, portes, escaliers, zones et images ne comptent pas, comme pour les repères.

Tests : `room_names_step_aside_from_the_symbols_and_stay_in_their_room`, `the_demonstration_room_names_are_clear`.

### L'écran range aussi (28 décembre 2026)

À l'écran, symboles et repères n'ont plus la taille de la feuille ([ADR 0040](0040-plan-a-l-echelle-du-papier.md), « Zones serrées »). `ui/src/lib/plan-marks.ts` part de la place du cœur, la garde si elle est libre et du bon côté du mur, sinon cherche autour, puis un peu plus loin avec un trait fin. Un repère n'est donc plus toujours au même endroit à l'écran et sur la feuille. La feuille garde le rangement du cœur, et la couleur d'avertissement (`label_crowded`) parle toujours d'elle. Un repère déplacé à la main reste où il est, des deux côtés.

Le calcul se refait quand la vue s'arrête ou que le plan change, pas à chaque image. Tests : `ui/e2e/plan-marks.test.mjs`.

## Alternatives écartées

- Un bouton « Ranger les repères » qui enregistre les places : les repères ne suivraient plus les changements, et le fichier porterait des centaines de décalages.
- Un rangement global, qui optimise tous les repères ensemble : plus long à calculer, et tout le plan pourrait bouger au moindre geste.
- Éloigner un repère sans place libre et le relier par un trait de rappel : un nouvel élément sur la feuille. À revoir si les repères signalés restent nombreux.
- Un rangement propre à chaque feuille « Éclairage à part » : la feuille ne ressemblerait plus à l'écran.

## Vérification

En local (macOS) :

- `plan::tests::labels_arrange_themselves_around_what_they_would_touch` :
  - seul, un repère garde sa place ;
  - de deux symboles côte à côte, le premier repère se déplace et ne touche plus l'autre ;
  - un mur et un nom de pièce sont évités ;
  - un repère déplacé à la main reste, et l'autre l'évite ;
  - un symbole cerné garde sa place et le signale ;
  - les mêmes données donnent les mêmes places.
- `plan::tests::the_demonstration_plan_has_no_labels_on_one_another` :
  - sur la démo, aucun repère n'en touche un autre, sur les deux niveaux ;
  - moins d'un sur dix est sans place libre (0 sur 95 au rez, 3 sur 79 au +1) ;
  - la scène calculée deux fois est la même ;
  - pousser un symbole du milieu de la liste laisse en place presque tous les repères.
- Mesure (`bench_core` sur la démo, natif, release) : `plan::scenes` des deux niveaux en 0,25 ms ; une commande sur le plan en 0,46 ms, pour un budget de 50 ms. Pas encore mesuré en WebAssembly.

## Conséquences

- Les symboles empilés depuis l'import Trikker se chevauchent eux-mêmes : le rangement des repères ne les corrige pas.
- Un repère rangé loin de son symbole (deuxième couronne) peut être moins évident à rattacher. La limite reste courte : un symbole et demi environ.
- La police de l'écran (Inter) est un peu plus étroite que celle du PDF (Helvetica) : à l'écran, il reste un léger jeu entre les repères.
