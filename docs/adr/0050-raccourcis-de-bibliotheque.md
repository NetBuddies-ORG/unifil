# ADR 0050 — Un raccourci de bibliothèque pose une prise déjà réglée, jamais un genre de plus

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0023](0023-le-fil.md) (bibliothèque), [ADR 0003](0003-fichier-unifil.md) (fichier).

## Contexte

La maquette proposait « Prise double », « Prise triple », « Prise étanche » et « Prise avec interrupteur » dans la bibliothèque (`maquette/README.md`). Ces prises existent déjà : ce sont des options d'une prise (`Point::per_box`, `waterproof`, `switched` ; symboles F2, F3, F7). Sans raccourci, il faut poser une prise puis aller cocher l'option dans sa fiche : deux gestes pour un public peu à l'aise.

## Décision

- Un raccourci est une entrée de `catalog::PRESETS` : une clé (`socket_waterproof`…), le genre qu'il pose (`socket`) et les options qu'il règle. Sa clé n'est jamais celle d'un genre (testé).
- Toute commande qui prend un genre (`AddBranch`, `InsertBranch`, `AddItem`, `InsertItem`, `AddPointOnPlan`) accepte aussi une clé de raccourci : `command::tree::new_item` pose alors un élément du genre du raccourci, options réglées. Une seule commande, donc une seule étape annulable.
- Le raccourci n'est jamais enregistré : le fichier contient une prise ordinaire. Pas de changement de format, pas de migration ; l'export Trikker et la légende traitent la prise comme si l'option avait été cochée à la main.
- La vue envoie les raccourcis (`View.presets`), leur dessin sous leur clé (`symbols::preset_drawing`) et leur collage au mur (`PlanScene.kind_mounts`). L'interface les range dans la famille « Prises », juste après la prise, dans la bibliothèque, le menu « + » du schéma et la section « Ajouter un point » du plan ; leurs noms sont des clés `kind.*` comme les genres.
- Seules les prises ont des raccourcis à ce jour. Un nouveau raccourci s'ajoute à `PRESETS` avec ses textes FR et NL, sans autre code.

## Alternatives écartées

- Un genre par variante (`socket_waterproof` dans `KINDS`) : la même prise aurait deux écritures, les règles et l'export devraient connaître les deux, et l'option de la fiche changerait le genre.
- Deux commandes envoyées par l'interface (ajouter, puis régler l'option) : deux étapes à annuler, et la règle « une mutation = une commande » serait contournée.

## Vérification

- `pnpm test` : `catalog::tests::presets_are_options_of_a_kind_never_a_kind`, `engine::tests::a_shortcut_adds_a_socket_with_its_options_and_one_undo_takes_it_back` (schéma et plan, document valide), `symbols::tests::a_shortcut_is_drawn_like_the_socket_it_adds`.
- À l'écran, version web, macOS, 15 décembre 2026 : « Prise étanche » ajoutée depuis la bibliothèque donne une prise A2 avec l'option étanche cochée ; posée sur le plan ; « Prise étanche » apparaît aussi dans « Ajouter un point » du plan. Non vérifié : desktop, glisser du raccourci sur le schéma (le fantôme montre une prise simple, comme pour un élément déplacé).

## Conséquences

- Une ancienne version d'Unifil n'a rien à lire de nouveau : le fichier ne change pas.
- Le fantôme d'un raccourci glissé sur le schéma est celui de la prise neuve (`Scene.stands` par genre) : il ne montre ni le « h » ni les socles multiples.
- La recherche de la bibliothèque trouve les raccourcis par leur nom (« étanche »).
