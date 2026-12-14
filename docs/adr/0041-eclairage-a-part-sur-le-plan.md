# ADR 0041 — Le dossier peut imprimer l'éclairage de chaque niveau sur une feuille à part

- Date : 14 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0040](0040-plan-a-l-echelle-du-papier.md), [ADR 0009](0009-plan-de-position.md).

## Contexte

Le 14 décembre 2026, le plan de position du projet de démonstration reste chargé, même avec seulement les symboles et leurs repères (ADR 0040) : un niveau porte des dizaines de symboles, et les repères se touchent. L'utilisateur propose « une case pour séparer l'éclairage du reste sur le plan de position ».

Il a répondu aux questions de l'analyse le même jour :

- une case dans l'étape Dossier, gardée avec le projet ;
- deux feuilles par niveau, « Éclairage » puis « Prises et appareils » ;
- une commande qui pilote les deux familles va sur les deux feuilles ;
- le tableau va sur les deux feuilles.

Le RGIE (relu par l'agent `expert-rgie` le 14 décembre 2026, pages 61 à 65 du Livre 1) parle « des plans de position » au pluriel (3.1.2.1 a, 3.1.2.3 a, 6.4.6.4 b.6) ✅. Il fixe leur contenu pour l'ensemble des plans. Il ne prévoit ni n'interdit de répartir un niveau par famille ❓ : l'acceptation reste à l'appréciation de l'organisme agréé.

## Décision

- `Meta::dossier_split_lights` (format 24, commande annulable `SetDossierSplitLights`) : case « Éclairage à part » de l'étape Dossier, décochée par défaut. Un fichier de format 23 ne peut pas la porter.
- La règle qui décide de la feuille est dans le cœur, une seule fois : `plan::on_sheets`.
  - Un luminaire va sur la feuille éclairage ; tout ce qui n'est ni luminaire ni commande va sur l'autre.
  - Une commande va sur chaque feuille où se trouve quelque chose qu'elle commande, avec son unique repère. Un bouton-poussoir suit tout ce que sa branche commande.
  - Une commande qui ne commande encore rien va sur la feuille éclairage, comme le filtre de l'écran Plan.
  - Le tableau va sur les deux feuilles.
- Un niveau n'est coupé que si chaque feuille a quelque chose qui lui est propre ; sinon il garde une seule feuille, comme avant.
- Les deux feuilles d'un niveau sont un filtre de la même scène : même échelle, même cadrage, mêmes murs, pièces, images et zones.
- Chaque feuille a sa propre légende, limitée à ses symboles (`plan::legend_where`).
- Chaque feuille a son titre, qui dit qu'il y en a deux : « Plan de position · Rez · Éclairage (1/2) », puis « … · Prises et appareils (2/2) ». L'agent `expert-rgie` conseille ce marquage pour qu'une feuille seule ne soit jamais prise pour le plan complet. Le cartouche et « Page x / y » restent sur chaque page, et le total compte les feuilles ajoutées.
- Le texte d'interface ne dit jamais que cette présentation est « acceptée au contrôle ».
- La case n'est que dans l'étape Dossier. L'écran Plan garde son filtre par familles (« Tout | Éclairage | Prises | Appareils », `docs/04-ux.md`), qui n'imprime rien.

## Alternatives écartées

- Imprimer comme le filtre de l'écran Plan est réglé : le filtre est un choix d'écran, qui revient sur « Tout » à chaque ouverture (`docs/04-ux.md`).
- Trois feuilles (éclairage, prises, appareils) : deux suffisent à aérer le plan, et une feuille de plus pèse sur le dossier.
- La même case sur l'écran Plan, le filtre montrant alors les deux feuilles : essayée le 14 décembre 2026, puis retirée le même jour ; l'utilisateur préfère, sur le plan, la vue par familles d'avant.
- Dessiner une commande partagée sur une seule feuille avec un renvoi sur l'autre (variante de l'agent `expert-rgie`) : l'utilisateur a choisi de la montrer sur les deux, avec le même repère. C'est un seul élément du modèle, dessiné deux fois.

## Vérification

En local (macOS) :

- `dossier::tests::lighting_printed_apart_splits_each_level_in_two_sheets_that_cover_it`, sur le projet de démonstration :
  - chaque niveau donne deux feuilles, titrées (1/2) et (2/2), et « Page x / y » compte les feuilles ajoutées ;
  - chaque symbole posé est sur au moins une feuille ; un luminaire seulement sur la première, une prise seulement sur la seconde, le tableau sur les deux ; des commandes sont sur les deux ;
  - la case est écrite puis relue, et un fichier de format 23 qui la porte est refusé ;
  - décochée, le dossier est identique, feuille pour feuille.
- Vérifications à jour : voir le message de la session ou la CI.

## Conséquences

- Le filtre de l'écran Plan garde sa propre règle à trois familles (`familyOf` dans `ui/src/lib/Plan.svelte`) : il range un interrupteur avec l'éclairage, alors qu'une feuille imprimée le met aussi avec les prises s'il en commande une.
- Une commande partagée est dessinée deux fois : un contrôleur pourrait la compter deux fois. Son repère identique sur les deux feuilles le relie au même point du schéma.
- L'acceptation par les organismes agréés n'est pas vérifiée.
