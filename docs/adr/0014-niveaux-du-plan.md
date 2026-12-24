# ADR 0014 — Le plan a plusieurs niveaux : une liste ordonnée du bas vers le haut, des onglets à l'écran

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (Windows ; version web à l'écran ; voir « Vérification »).
- Remplace : rien.
- Complète : [ADR 0009](0009-plan-de-position.md) (plan de position, dont il lève le point ouvert « plusieurs niveaux à l'écran »), [ADR 0013](0013-ouvertures-et-symboles-au-mur.md), [ADR 0003](0003-fichier-unifil.md).

## Contexte

`Document.floors` était déjà une liste et le dossier imprimait déjà une feuille par niveau, mais aucune commande n'ajoutait de niveau et l'étape « Plan » ne montrait que le premier. Une maison avec cave, rez-de-chaussée, étage et grenier ne pouvait se dessiner qu'en posant les niveaux côte à côte.

Réponses de l'utilisateur du 11 novembre 2026 : ajout par une courte liste de noms ou un nom libre ; à l'ajout, niveau vide ou reprise des murs du niveau affiché ; ordre modifiable ; pour changer un symbole de niveau, on le retire puis on le repose.

## Décision

**Modèle.** Rien ne s'ajoute au document. `Document.floors` va du bas de la maison vers le haut : c'est l'ordre des onglets et celui des feuilles du dossier. Un niveau jamais nommé (`name` vide, le cas de tous les projets existants) s'affiche « Rez-de-chaussée » (texte `floor.default`) ; ce nom n'est écrit dans le fichier que si l'utilisateur renomme le niveau.

**Commandes** (`crates/core-model/src/command.rs`), toutes annulables :

| Commande | Effet |
|---|---|
| `AddFloor { name, after, walls_from }` | Nouveau niveau juste au-dessus de `after` (en haut sans lui). Avec `walls_from`, il reprend les murs de ce niveau, avec de nouveaux identifiants, et rien d'autre : ni ouverture, ni nom de pièce, ni escalier, ni symbole. Refusé au-delà de `plan::MAX_FLOORS` (20) : `too_many_floors`. |
| `RenameFloor { floor, name }` | Nom de 60 caractères au plus, non vide. |
| `MoveFloor { floor, up }` | Une place vers le haut ou vers le bas ; refusé au bout de la liste. |
| `RemoveFloor { floor }` | Retire le niveau et ses murs ; ce qui y était posé redevient « à placer » (calculé, `plan::wanted`). Le dernier niveau reste : `last_floor`. |

Deux niveaux peuvent porter le même nom : le cœur ne l'interdit pas (un fichier existant ne doit pas devenir invalide) ; l'interface propose un nom libre (« Étage », puis « Étage 2 »).

**Liste « À placer ».** Commune à toute la maison, comme avant : un point existe une fois et ses symboles se répartissent entre les niveaux.

**Dossier.** Une feuille par niveau qui porte au moins un symbole, dans l'ordre des niveaux, titrée « Plan de position · nom ». Un niveau sans nom garde le titre « Plan de position » seul tant qu'il est le seul niveau, et prend « Rez-de-chaussée » dès qu'il y en a plusieurs.

**Écran** (`ui/src/lib/Plan.svelte`). Une barre de niveaux sous les outils (depuis le 12 novembre 2026, la seule barre du haut, les niveaux en bascule : `docs/04-ux.md`, « Écran Plan ») : un onglet par niveau, « Ajouter un niveau », puis pour le niveau affiché « Renommer », « Descendre », « Monter », « Supprimer ce niveau ». Le niveau affiché est un état de l'écran, pas du document : en changer n'est pas une commande. Ajout, renommage et suppression s'ouvrent dans la barre, jamais dans une fenêtre (`docs/04-ux.md`). La suppression d'un niveau qui porte des murs ou des symboles dit d'abord ce qui part ; un niveau vide part sans question.

**Liste à la place des onglets** (23 décembre 2026, demandé par l'utilisateur). Les onglets débordaient dès quatre ou cinq niveaux. Un bouton au nom du niveau affiché ouvre la liste des niveaux, du plus haut au plus bas ; elle porte aussi l'ajout et les actions du niveau (`docs/04-ux.md`, « Barres allégées »). L'ordre du document ne change pas : du bas vers le haut. Prix accepté : un clic de plus pour changer de niveau, compensé par Page préc. et Page suiv.

**Niveau ouvert à l'arrivée** (13 novembre 2026, sélection croisée, `docs/04-ux.md`, « Écran Plan »). Si un point ou un tableau est choisi en arrivant sur le plan, c'est le premier niveau qui porte un de ses symboles qui s'ouvre. Sinon, c'est le premier niveau, comme avant. `App.svelte` le décide avant de changer d'étape (`openStep`), pour qu'une seule requête `show` parte.

**Fichier.** Format inchangé (11) : la liste des niveaux et leurs noms existaient déjà, `file::validate` les contrôlait déjà (1 à 20 niveaux, nom de 60 caractères au plus). Un modèle personnel ne garde toujours qu'un niveau vide.

## Alternatives écartées

- **Déplacer un symbole vers un autre niveau en un geste** : une commande et un menu de plus ; retirer puis reposer suffit pour ce lot.
- **Copier aussi portes, fenêtres et noms de pièces** : ils diffèrent presque toujours d'un niveau à l'autre ; les effacer coûterait plus que les reposer.
- **Noms de niveau uniques imposés par le cœur** : rendrait invalides des fichiers que le cœur accepte aujourd'hui.
- **Fenêtre de confirmation à la suppression** : interdite par `docs/04-ux.md` ; la suppression s'annule.
- **Feuille pour un niveau sans symbole** : le plan de position montre des éléments électriques (3.1.2.3 a) ; ce que le RGIE attend d'un niveau sans équipement n'a pas été lu (question ouverte).

## Vérification

Vérifié en local le 11 novembre 2026, sur Windows :

- `pnpm test` : `levels_are_added_named_ordered_and_removed` (ajout avec et sans reprise des murs, ordre, renommage, refus aux limites, relecture du fichier, symbole en trop retiré, suppression qui rend les symboles, dernier niveau gardé, 21e niveau refusé) et `each_level_with_something_placed_gets_its_sheet_in_order_under_its_name`.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`.
- Version web à l'écran : ajout d'un niveau par un nom proposé, reprise des murs, « Descendre », suppression d'un niveau vide et d'un niveau avec murs.

Non vérifié : l'application desktop à l'écran ; le PDF d'un dossier à plusieurs niveaux ouvert dans un lecteur ; le coût de la vue sur le projet de référence avec plusieurs niveaux (chaque scène recalcule la liste « À placer ») ; macOS et Linux.

## Conséquences

- `ui/src/lib/types.ts` : quatre commandes ajoutées. `ui/src/lib/i18n.ts` : textes `floor.*`, `error.too_many_floors`, `error.last_floor`.
- Dans `Plan.svelte`, plus rien ne lit `view.plans[0]` : tout geste vise le niveau affiché.
- Reste ouvert : déplacer un symbole d'un niveau à l'autre en un geste ; niveau voisin en transparence (fait, menu « Affichage ») ; lien entre les escaliers de deux niveaux ; feuille d'un niveau sans équipement (à faire lire par `expert-rgie`) ; fond de plan importé par niveau (fait, [ADR 0018](0018-fond-de-plan.md)).
