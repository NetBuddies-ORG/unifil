# ADR 0012 — Une lampe peut partager l'interrupteur d'une autre lampe de son circuit, et un va-et-vient compte ses interrupteurs intermédiaires

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). La fenêtre desktop n'a pas été vérifiée à l'écran. Modèle et dessin remplacés par l'[ADR 0024](0024-interrupteurs-sur-le-fil.md) (17 novembre 2026) : la commande devient un élément de la dérivation, posé avant ses luminaires ; le repère « A2, A3 » et la chaîne E7, n × E9, E7 restent.
- Remplace : rien.
- Complète : [ADR 0003](0003-fichier-unifil.md) (format 9 du fichier), [ADR 0011](0011-cable-et-protection.md).

## Contexte

Quatrième écart relevé dans Trikker (`docs/07-releve-trikker.md`, § 10) : un interrupteur qui commande plusieurs points, et des chaînes va-et-vient et interrupteurs intermédiaires dessinées interrupteur par interrupteur. Jusqu'ici, chaque lampe avait sa propre commande, et une chaîne comptait toujours trois interrupteurs.

Choix de l'utilisateur du 11 novembre 2026 : dans le volet d'une lampe, « Commandée par l'interrupteur de … », et de 0 à 4 interrupteurs intermédiaires.

Avis de l'agent `expert-rgie` du même jour, dans `docs/01-domaine-rgie.md`, § 7 « Interrupteurs et chaînes de commande » :

- 3.1.2.1 a parle au singulier d'un interrupteur et du point qu'il commande : rien n'est prévu pour plusieurs points ;
- un E9 se place entre deux E7 (tableau 2.23 E) ;
- la figure 3.1 dessine deux interrupteurs sur une dérivation en va-et-vient ;
- un interrupteur et le point qu'il commande sont sur le même circuit.

## Décision

**Modèle (format 9).**

- `Point.switched_with` désigne une autre lampe du même circuit dont l'interrupteur commande aussi celle-ci. La lampe perd alors sa propre commande.
  - Pas de chaîne : une lampe qui en commande d'autres ne peut pas elle-même être commandée par une autre.
  - Le lien disparaît dans la même étape si l'autre lampe perd son interrupteur ou si la lampe en reçoit un (`tidy_switches`).
- `Point.intermediates` : de 1 à 4 interrupteurs intermédiaires quand la commande est `intermediate`. La commande `SetIntermediates` (de 0 à 4) passe d'un va-et-vient simple à une chaîne en une seule étape annulable.
- Un fichier de format 8 s'ouvre tel qu'il était : chaque lampe a sa commande, et une chaîne a un interrupteur intermédiaire.

**Repérage.** Un interrupteur qui commande plusieurs points porte tous leurs repères, dans l'ordre des numéros : « A2, A3 » (`Labels.controls`).

- Ce n'est pas « A2-3 », qui serait ambigu.
- Ce n'est pas le plus petit numéro seul, qui cacherait A3.
- C'est un choix de produit, à confirmer par un organisme agréé.
- Des luminaires allumés ensemble restent de préférence un seul point « x n », comme dans les figures officielles.

**Dessin et plan.**

- Sur l'unifilaire, chaque interrupteur est dessiné en série après la lampe : deux E7 pour un va-et-vient, puis E7, E9 × n, E7 pour une chaîne. Le repère commun s'écrit sous les interrupteurs.
- Sur le plan, il y a 2 + n symboles à placer, tous au même repère. Une lampe sans interrupteur à elle n'en a aucun.

**Règle.** `double_switch_one_point` est un conseil de cohérence, sans article : un double allumage (E6) commande deux points différents (tableau 2.23 E). Une chaîne mal formée et un va-et-vient isolé ne peuvent pas être dessinés : la commande l'interdit, aucune règle n'est donc nécessaire.

**Vocabulaire.** Le texte dit « interrupteur intermédiaire » ou « commutateur intermédiaire », jamais « permutateur ».

## Alternatives écartées

- **Un groupe d'allumage** (sélectionner plusieurs lampes et créer un interrupteur commun) : plus de gestes, pour le même résultat.
- **Un interrupteur sur un autre circuit que la lampe** : exclu, car le repère de 3.1.2.1 a combine la lettre du circuit de l'interrupteur et le numéro du point commandé.
- **Garder un seul symbole pour la chaîne** : ce n'est pas ce que montre la figure 3.1.

## Vérification

- `pnpm test` : 118 tests du cœur. Ils couvrent :
  - le repère « A2, A3 » sur le schéma et dans la liste « à placer » ;
  - une seule commande à placer pour deux lampes ;
  - le refus des chaînes de liens et des liens vers une lampe déjà commandée par une autre ;
  - le lien qui tombe avec l'interrupteur ;
  - l'aller-retour par le fichier ;
  - la chaîne E7, E9 × 3, E7 dessinée et ses 5 symboles à placer, ramenés à 2 en une étape ;
  - le double allumage.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop` : passent.
- À l'écran (version web, 11 novembre 2026) :
  - A1 commandée par l'interrupteur de A2, qui affiche « A1, A2 » ;
  - un va-et-vient avec deux interrupteurs intermédiaires dessinés un par un ;
  - essais annulés ensuite.

## Conséquences

- `ui/src/lib/types.ts` suit le contrat : `Point.intermediates`, `Point.switched_with`, `labels.controls`, `set_intermediates`, `set_switched_with`.
- Pas encore pris en charge :
  - le câble propre à l'un des luminaires d'un point « x 2 », que l'expert juge souhaitable ;
  - un bouton-poussoir qui commande un point d'un autre circuit par télérupteur, à reporter.
- Questions pour un organisme agréé (`docs/01-domaine-rgie.md`, § 9) :
  - le repère « A2, A3 » est-il accepté ?
  - une chaîne dessinée par un seul symbole est-elle acceptée ?
