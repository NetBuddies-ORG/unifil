# ADR 0043 — Un numéro par dérivation : une dérivation est un point du circuit

- Date : 14 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md), [ADR 0042](0042-rangement-des-reperes.md).

## Contexte

Jusqu'ici, chaque élément numéroté d'une dérivation recevait son propre numéro. Un interrupteur qui commande deux lampes portait donc « X6, X7 ». Un interrupteur, un transformateur et un ruban LED donnaient « X3, X4 ». Sur le projet de démonstration, plusieurs prises enchaînées sur une même ligne donnaient « 3, 4, 5, 6 » en tête de ligne.

Le 14 décembre 2026, l'utilisateur demande d'éviter ces doubles numéros. Pour lui, une dérivation est un seul point du circuit, avec tout ce qu'elle porte : son interrupteur et ses deux lampes, ou son interrupteur, son transformateur et son ruban LED. Un bloc de 2 ou 4 socles reste un seul point. Une prise avec son appareil branché (four, hotte, micro-ondes) aussi.

## Décision

- `labels::numbers` donne un numéro par dérivation qui porte au moins un élément numéroté (`Branch::loads`), de 1 à n, dans l'ordre du schéma. Tous les éléments numérotés de la dérivation portent ce numéro.
- Un circuit qui n'a qu'une telle dérivation est repéré par sa lettre seule (`labels::count`).
- Le repère d'une commande, et celui des boutons-poussoirs d'un télérupteur, est la liste de ce qu'elle commande, chaque repère une seule fois : « X6 », plus « X6, X7 ».
- Sur l'unifilaire, chaque ligne de dérivation porte un seul numéro à gauche du fil du circuit.
- Le projet de démonstration et les modèles intégrés ne mettent qu'un point par dérivation quand rien ne les commande : un bloc de prises, une prise et son appareil branché, un radiateur. Les modèles branchent le four, le lave-vaisselle, le lave-linge, le séchoir, la hotte, le frigo et le micro-ondes sur une prise simple (`templates::PLUGGED`), comme la démo.
- Rien ne change dans le format du fichier ni dans les règles : les règles comptent toujours les éléments (`Branch::counted`), pas les numéros.

## Alternatives écartées

- Éclater chaque socle en un point séparé : le RGIE compte un bloc multiple comme une seule prise sur les huit du circuit (5.3.5.2 b). Plusieurs circuits de la démo auraient dépassé la limite.
- Garder un numéro par élément et écrire des plages (« X3-4 ») : on garde deux numéros pour ce que l'utilisateur voit comme un seul point.

## Vérification

En local, sur macOS, le 14 décembre 2026 : `pnpm test` (280 tests, dont `templates_and_the_demonstration_chain_no_points_on_a_branch`), `cargo clippy --workspace --all-targets --locked -- -D warnings`, `pnpm perf:budget`. Le projet de démonstration passe toutes les règles et ses repères ne se chevauchent pas.

## Conséquences

- Écart à relire avec l'agent `expert-rgie` : 3.1.2.1 a donne un numéro à « chaque point lumineux, chaque socle de prise de courant et chaque unité de commande ». Une dérivation qui mêle des lampes et une prise après elles porte maintenant un seul numéro.
- Un projet existant garde son schéma, mais ses numéros changent dès son ouverture quand une dérivation portait plusieurs points.
