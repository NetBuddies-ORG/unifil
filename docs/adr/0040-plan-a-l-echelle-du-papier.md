# ADR 0040 — Le plan de position se montre tel qu'il sera imprimé, n'écrit que les repères, et ses repères se déplacent à la main

- Date : 13 décembre 2026 ; crans revus le 14 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md) (les repères se déplacent désormais), [ADR 0013](0013-ouvertures-et-symboles-au-mur.md), [ADR 0039](0039-taille-des-symboles-du-plan.md) (les trois crans gardent leurs noms, leur taille se fixe sur le papier).

## Contexte

Le 13 décembre 2026, l'utilisateur juge le plan de position du projet de démonstration « illisible » et demande d'abord de revoir l'échelle de la maison par rapport aux symboles. À l'écran, un symbole faisait au moins 60 cm. En plus, il ne descendait jamais sous 22 px : dézoomé, il couvrait environ un mètre de mur. Les textes avaient eux aussi un plancher en pixels. Sur la feuille, le même symbole était ramené entre 20 et 34 unités, soit environ 45 cm réels au 1/75. L'écran et le dossier n'avaient donc pas les mêmes proportions. L'écran recalculait aussi l'échelle d'impression (`estimatePrintScale`) et la place des notes. Les repères ne pouvaient pas bouger, et rien n'évitait les chevauchements.

Réponses de l'utilisateur, le même jour : l'écran montre le plan comme il sera imprimé ; un symbole « Normaux » mesure environ 7 mm sur le papier ; les repères sont déplaçables dès ce lot. Il avait d'abord demandé un réglage « Notes sur le plan : oui / non ». Après l'avoir vu, il a demandé, toujours le même jour, de retirer du plan tous les textes des circuits : « juste le symbole, lettre et numéro. C'est tout et beaucoup plus clair ».

Le 14 décembre 2026, l'utilisateur demande que l'ancien « Petits » (5 mm) devienne la taille normale et que les autres crans suivent. Ses réponses : 3 / 5 / 7 mm ; les projets déjà enregistrés prennent les nouvelles tailles ; les repères rétrécissent avec les symboles.

## Décision

- Un symbole a une taille fixe **sur le papier** : 3, 5 ou 7 mm (`SymbolSize::paper_mm`, 5, 7 ou 9 mm jusqu'au 14 décembre 2026). Sa taille sur le plan, en cm, vaut donc ces millimètres multipliés par l'échelle du niveau : 37,5 cm au 1/75 pour « Normaux ». Un projet enregistré avant prend les nouveaux crans à l'ouverture, sans conversion : son fichier ne dit rien de plus qu'avant.
- Les repères suivent les symboles, en proportion : 9,5 unités de feuille (environ 2,5 mm) pour un symbole de 7 mm, donc environ 1,8 mm en « Normaux » et 1,1 mm en « Petits ». Le grossissement de 15 % propre à « Grands » (ADR 0039) disparaît. `SymbolSize::cm` (45, 60, 80) reste la mesure qui compte les distances au mur (`plan::mount`) et le cadrage de la feuille (`plan::bounds_with`). L'échelle ne dépend donc pas de la taille qu'elle fixe, et les fichiers existants ne bougent pas.
- Le cœur calcule pour chaque niveau comment il s'imprime (`dossier::plan_print`) : échelle, papier, unités de feuille par cm (`k`), et la partie du plan que montre la feuille. Il calcule aussi la taille, en cm du plan, de tout ce qui garde une taille fixe sur le papier : symbole, repère, note, mention, nom de pièce. Les deux arrivent dans `PlanScene.print` et `PlanScene.sizes`, et le dossier dessine à partir des mêmes valeurs. L'écran dessine à ces tailles, quel que soit le zoom ; seule la zone où cliquer garde au moins 28 px. La légende prend de la place sur la feuille, donc la scène reçoit les traductions (`plan::scene(…, texts)`).
- Un symbole accroché au mur, dessiné plus petit que la taille de son collage, se rapproche du mur pour que sa tige touche toujours la face du mur (`ItemView.at`, même rotation que `Command::SetSymbolSize`). Sa place enregistrée ne change pas.
- Le plan n'écrit, à côté d'un symbole, que son repère : la lettre et le numéro de son circuit. La note libre du point et la mention d'un symbole emprunté (« spot », « balise », « bain à remous ») n'y sont plus, ni à l'écran ni sur la feuille ; `ItemView` ne les porte plus. Elles restent sur le schéma unifilaire, dans la liste des circuits et dans la liste « À placer ». Les noms de pièces restent.
- La place du repère vient du cœur, en cm depuis le symbole (`label_at`) ; l'écran ne la recalcule pas.
- Un repère se déplace à la main (`Command::MoveLabel`, `Placement::label`, format 24) : un décalage en cm depuis le centre du symbole, au plus `plan::LABEL_REACH_CM` (300 cm) sur chaque axe. Le texte est centré à cet endroit. `at: None` remet le repère à sa place habituelle (menu « Remettre le repère à sa place »). Le repère suit le symbole quand celui-ci bouge.
- Un fichier de format 23 s'ouvre tel quel. S'il porte déjà un repère déplacé, il est endommagé. Un fichier dont un repère dépasse la portée est refusé (`plan::valid`).
- Retirés : le plancher de 22 px des symboles et ceux des textes, les bornes `PLAN_SYMBOL` de la feuille, l'estimation de l'échelle côté interface (`estimatePrintScale`), les notes et mentions écrites sur le plan, et le réglage « Notes » essayé le même jour (jamais publié, il n'entre pas dans le format 24).

### Zones serrées, à l'écran seulement (28 décembre 2026)

Maquette du lot 4, validée par le porteur. Sa réponse : l'écran change, le dossier non. L'écran ne montre donc plus exactement la feuille ; le cadre, l'échelle et les proportions des murs restent.

- **Taille** : en approchant, symboles, repères et noms de pièces grandissent moins vite que le plan (`scales`, `ui/src/lib/plan-marks.ts`). À « Tout voir », un symbole fait 86 % de sa taille imprimée. Un symbole au mur le touche toujours.
- **Repères regroupés**, sous 190 % : au moins trois symboles semblables et voisins n'en ont qu'un (« P3 ×4 »). Deux symboles qui se touchent et portent le même repère, comme un appareil et sa prise, n'en ont qu'un aussi, sans nombre. Jamais à travers un mur, jamais à plus de 100 pixels, jamais un repère déplacé à la main.
- **Clic sur un repère regroupé** : la vue s'approche jusqu'à ce que chaque symbole ait le sien. On ne déplace pas un repère regroupé.
- **Clic sur un nom de pièce** : la vue s'approche et la fiche s'ouvre ; un second clic, sans avoir bougé, montre tout le niveau. Glisser le nom le déplace, comme avant.
- **Escaliers** en gris clair à l'écran, comme les meubles.
- Rien n'est enregistré ; ni le cœur, ni le fichier, ni le PDF ne changent.

## Alternatives écartées

- Symboles à leur taille en cm, sans lien avec la feuille : de loin, ils deviennent minuscules, et l'écran diffère toujours du dossier.
- Changer les valeurs de `SymbolSize::cm` pour qu'elles valent 7 mm à l'échelle courante : il aurait fallu déplacer les symboles collés de tous les fichiers, et cela ne vaut que pour une échelle.
- Taille du symbole calculée sur le cadrage, qui dépend lui-même de cette taille : calcul circulaire. Le cadrage garde la taille du collage.
- Rangement automatique des repères qui se touchent : gardé pour après avoir vu ce que l'échelle et le déplacement à la main règlent seuls ; fait le 14 décembre 2026, [ADR 0042](0042-rangement-des-reperes.md).
- Un réglage pour garder les notes sur le plan : essayé, puis retiré à la demande de l'utilisateur ; un plan sans texte de circuit est plus clair.

## Vérification

En local (macOS) :

- `plan::tests::symbols_keep_one_size_on_paper_and_the_screen_draws_them_as_printed` : une maison de 10 × 10 m s'imprime au 1/75 sur A4 ; un symbole fait 5 mm sur le papier (3 et 7 mm pour les autres crans), soit 37,5 cm du plan, et son repère suit la même proportion. La prise collée touche la face du mur à sa taille dessinée, et la feuille dessine le symbole à la même taille que l'écran.
- `plan::tests::a_label_moves_by_hand_and_the_plan_writes_nothing_else_by_a_symbol` : le repère déplacé est centré là où on l'a posé. Un repère trop loin est refusé, par la commande comme par le fichier. Le décalage est écrit puis relu, et un fichier de format 23 qui le porte est refusé. « Remettre à sa place » revient au repère d'origine. La note reste sur le point, mais la feuille du plan ne l'écrit pas.
- `dossier::tests::a_note_is_written_on_the_diagram_and_the_list_never_on_the_plan` : la feuille du plan porte le repère A1, sans aucune note ; `plan::tests` vérifie qu'un symbole de la scène ne porte ni note ni mention.
- `pnpm test`, `pnpm perf:budget`, `cargo fmt --check`, Clippy sur tout l'espace de travail, `pnpm check:ui`, `pnpm build:web`, `pnpm e2e` et `cargo test -p unifil-desktop` passent.
- Vu à l'écran sur le web (projet de démonstration) : échelle 1/75 A4, symboles plus petits par rapport à la maison, repère glissé à la souris puis remis à sa place par le menu, et feuille du dossier aux mêmes proportions ; sans notes ni mentions, il ne reste que les symboles, leurs repères et les noms de pièces.

Non vérifié : le desktop à l'écran, le PDF imprimé et relu sur papier, le déplacement d'un repère au clavier.

## Conséquences

- `ui/src/lib/Plan.svelte` ne calcule que le dessin pendant un geste (`drawnAt`, quand un symbole change de mur) ; tout le reste vient de `PlanScene`.
- Dézoomé, les textes deviennent petits, comme sur la feuille : c'est voulu.
- Le plan du projet de démonstration reste chargé le long des murs extérieurs, où les symboles sont empilés depuis l'import Trikker. Le rangement automatique des repères est fait par l'[ADR 0042](0042-rangement-des-reperes.md).
- Un spot ordinaire se dessine comme un point lumineux (G1) : sur le plan, sans le mot « spot », seul son repère le relie au schéma, qui le nomme. Les spots et lampes de balisage étanches de la démo restent distincts par la légende (« Spot : étanche », « Lampe de balisage : étanche »), vue sur la feuille.
- L'export et l'import Trikker ignorent le décalage des repères.
