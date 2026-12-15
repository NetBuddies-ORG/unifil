# ADR 0045 — Un tableau porte trois niveaux de différentiels, et l'import Trikker les garde

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web construite, desktop compilé et testé, sous macOS). L'interface n'a pas été essayée à l'écran.
- Remplace : la limite « deux niveaux au plus » de l'[ADR 0003](0003-fichier-unifil.md) (validation) et de l'[ADR 0030](0030-import-trikker.md) (le troisième niveau ramené sous la tête).
- Complète : [ADR 0010](0010-tableaux.md) (tableaux, dessin), [ADR 0030](0030-import-trikker.md).

## Contexte

Le 15 décembre 2026, le porteur a importé un fichier de Trikker avec trois différentiels l'un sous l'autre : un 300 mA en tête, un 30 mA dessous, et un 10 mA sous le 30 mA pour les points de la salle de bain. Unifil n'acceptait que deux niveaux par tableau (`CoreError::DifferentialTooDeep`, `file::validate`). L'import rattachait donc le 10 mA directement au 300 mA, à côté du 30 mA, avec une note « À vérifier ». Le schéma ne montrait plus que la salle de bain est aussi derrière le 30 mA.

Le porteur a demandé deux choses : que l'import garde ce niveau de plus, et que l'application l'affiche.

## Décision

- **Trois niveaux au plus par tableau** (`command::MAX_DIFFERENTIAL_DEPTH` = 3) : une tête, un différentiel dessous, un autre encore dessous. C'est une limite de l'application, choisie pour la lisibilité du dessin. Ce n'est pas une règle du RGIE : aucune règle de validation n'est ajoutée.
- **Commandes.** `AddDifferential` et `InsertDifferential` refusent un parent du troisième niveau. `MoveDifferential` accepte de placer un différentiel sous n'importe quel différentiel de son tableau, si le total reste à trois niveaux en comptant ce qu'il porte. Il refuse de le placer sous lui-même ou sous ce qu'il porte. Une tête qui porte un différentiel peut donc passer sous une autre tête.
- **Fichier (format 28).** `file::validate` accepte trois niveaux et refuse un quatrième et une boucle. Un fichier de format 27 ou plus ancien s'ouvre tel quel (il a deux niveaux au plus). S'il en déclare trois, il est abîmé.
- **Modèle.** `Document::differential_depth`, `is_under` et `levels_below`, bornés contre une boucle. `Document::board_holders` descend tous les niveaux. Les lettres suivent donc le dessin : les circuits d'un différentiel, puis ceux de chaque différentiel dessous, en profondeur.
- **Dessin** (`layout.rs`). La barre du troisième niveau est à `Y_BUS_GRAND`, un niveau (`LEVEL_H` = 55 unités) sous celle du deuxième. Quand un tableau affiché sur la scène ou la feuille a un troisième niveau, tout ce qui est sous les barres descend de `LEVEL_H` : disjoncteurs, câbles, points. Les schémas sans troisième niveau ne changent pas. Une feuille coupe un différentiel trop large entre ses circuits, puis entre les différentiels dessous, niveau par niveau. Les repères d'insertion d'un différentiel existent sur les barres des deux premiers niveaux.
- **Import Trikker.** Un différentiel écrit sous un différentiel du deuxième niveau garde sa place. Un quatrième niveau se range à côté du troisième, sous le même parent, et reste signalé (`trikker_import.differential_depth`, texte revu en FR et NL). L'export écrit déjà l'arbre entier.
- **Interface.** Un différentiel des deux premiers niveaux propose « Différentiel » dans son menu d'ajout. Le glisser-déposer suit les règles de `MoveDifferential`. Les repères avant un différentiel apparaissent aussi sous un différentiel du deuxième niveau. La vue du tableau dessine un troisième peigne : l'écart entre les peignes passe de 11 à 9 pour rester au-dessus des appareils. Le texte pour une IA indente les trois niveaux.

## Alternatives écartées

- **Seulement changer l'import pour créer un sous-tableau** : le sous-tableau n'existe pas dans l'installation réelle. Il prend une lettre, une feuille du dossier et un symbole sur le plan.
- **Niveaux sans limite** : chaque niveau allonge le dessin de 55 unités, et Trikker est le seul cas vu (trois niveaux). Monter la limite reste possible : les parcours sont récursifs, et seules la hauteur des barres et la vue du tableau sont à revoir.
- **Toujours réserver la place du troisième niveau** : tous les schémas auraient grandi pour un cas rare.

## Vérification

Fait le 15 décembre 2026 sous macOS :

- `pnpm test` : 310 tests du cœur passent. Nouveaux tests ou tests changés :
  - `command::tests::a_differential_is_inserted_between_two_others` (troisième niveau accepté, quatrième refusé) ;
  - `a_differential_moves_with_its_circuits_within_its_board` (boucle refusée, une tête qui porte un niveau passe sous une autre tête, quatrième niveau refusé) ;
  - `file::tests::format_28_third_level_differentials_are_written_read_and_refused_beyond` ;
  - `layout::tests::a_third_level_hangs_on_its_own_bus_and_takes_the_circuits_one_level_lower` (barre, décalage, lettres, repères, feuille imprimée) ;
  - `trikker_read::tests::a_trikker_file_becomes_a_project` (le 10 mA reste sous le 30 mA, sans note) ;
  - `a_fourth_level_of_differentials_goes_beside_the_third_and_is_reported`.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`, `pnpm perf:budget`, `pnpm build:web`, `pnpm e2e` (parcours habituel, sans troisième niveau), `cargo test -p unifil-desktop` (16 tests) : passent.
- `pnpm check:ui` : aucune erreur dans les fichiers changés ici. Les 40 erreurs signalées sont toutes dans `ui/src/lib/home/Projects.svelte`, en cours de modification à côté de ce changement.
- Le PDF de l'exemple Trikker importé a été ouvert en image. On y voit le 300 mA en ligne, le 30 mA sous la tête, le 10 mA sous la barre du 30 mA avec sa barre et son circuit, puis tous les disjoncteurs un niveau plus bas.
- **Non vérifié** : l'interface à l'écran (menu d'ajout, glisser-déposer, vue du tableau), sur web et sur desktop. Windows et Linux. Le fichier Trikker du porteur.

## Conséquences

- Ce qui parcourt les différentiels le fait sur tous les niveaux (`board_holders`, `layout::columns`, `ai::differential_tree`, l'export Trikker). Ce qui suppose « une tête et ses enfants » est à corriger.
- Une version d'Unifil antérieure au format 28 refuse un fichier qui a trois niveaux (« fichier trop récent »).
- Constat non corrigé, antérieur à ce changement : le nom d'un différentiel dessiné sur sa barre s'écrit à la verticale et chevauche la barre du dessus (vu sur « RDC » dans le PDF de l'exemple). Dans `layout::build` (`span_bus`), l'appel qui écrit le nom passe `true, false` à `text`, dont l'ordre est `vertical, bold` : le commentaire voulait sans doute un nom en gras et couché.
