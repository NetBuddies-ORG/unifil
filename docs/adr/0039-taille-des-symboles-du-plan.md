# ADR 0039 — La taille des symboles du plan se choisit en trois crans, pour tout le projet

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md), [ADR 0013](0013-ouvertures-et-symboles-au-mur.md).
- Complété par : [ADR 0040](0040-plan-a-l-echelle-du-papier.md), le même jour : les trois crans valent 5, 7 et 9 mm sur le papier, et l'écran montre le plan tel qu'il est imprimé. Les 45, 60 et 80 cm ne comptent plus que les distances au mur et le cadrage. Le 14 décembre 2026, les crans passent à 3, 5 et 7 mm et les repères suivent les symboles (ADR 0040).

## Contexte

Un symbole du plan mesurait toujours 60 cm (`plan::SYMBOL_CM`), au moins 22 px à l'écran et entre 20 et 34 unités sur la feuille. Sur un petit logement ou un niveau chargé, le plan devenait difficile à lire, et l'utilisateur ne pouvait rien y changer (demande du 13 décembre 2026).

## Décision

- `Meta::symbol_size` (format 23) : `small`, `normal` ou `large`, soit 45, 60 et 80 cm. Écrit seulement s'il n'est pas `normal`. Le réglage vaut pour tout le projet : un seul dossier, une seule légende.
- La commande `SetSymbolSize` le change en une étape. Les distances au mur des symboles accrochés (`plan::kind_mount`) sont réglées pour 60 cm et suivent la taille (`plan::sized`). La commande déplace chaque symbole accroché de l'écart, dans le sens opposé au mur, pour que la tige d'une prise finisse toujours sur la face du mur.
- La scène du plan porte la taille (`PlanScene.symbol_cm`) ; le cadrage (`plan::bounds_with`) et le dossier la suivent. Les bornes de taille sur la feuille (`PLAN_SYMBOL`) suivent le même rapport, sinon un cran ne changerait presque rien sur papier aux échelles courantes. Les repères grossissent de 15 % avec « Grands » ; ils ne rétrécissent pas avec « Petits », pour rester lisibles.
- Un fichier de format 22 s'ouvre en taille habituelle ; un fichier qui se dit plus ancien et porte une autre taille est endommagé. Un modèle garde la taille, comme le format du papier.
- L'export et l'import Trikker ne connaissent pas cette taille.

## Alternatives écartées

- Curseur libre : trop de réglages pour des utilisateurs peu à l'aise (`docs/04-ux.md`) ; trois crans suffisent.
- Taille par niveau ou par symbole : un dossier aurait des symboles de tailles différentes pour un même genre.
- Enregistrer la distance au mur dans chaque symbole posé : change le format de chaque symbole pour un seul réglage.

## Vérification

`plan::tests::the_symbol_size_follows_the_project_and_what_hangs_on_a_wall_keeps_touching_it` : la prise accrochée s'écarte de 6 cm en « Grands » et revient à sa place, le luminaire libre ne bouge pas, la scène et le cadrage suivent, le fichier relit la taille, et un fichier de format 22 qui en porte une autre est refusé. `pnpm test`, `pnpm perf:budget`, Clippy et `cargo build -p unifil-desktop` passent en local (macOS). Vu à l'écran sur le web : « Grands » puis Annuler. Non vérifié : le dossier imprimé à l'œil, le desktop.

## Conséquences

- Le budget du cœur n'est pas touché. La cible WebAssembly compile.
- Un symbole posé librement mais d'un genre qui s'accroche (une prise au milieu d'une pièce) bouge aussi de quelques centimètres quand la taille change. C'est accepté.
- La liste des commandes qu'une IA peut proposer (`ai.rs`) ne contient pas `SetSymbolSize`.
