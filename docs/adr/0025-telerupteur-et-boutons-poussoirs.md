# ADR 0025 — Le télérupteur porte ses boutons-poussoirs, dessinés en parallèle ; le bouton-poussoir n'est plus un élément de la suite

- Date : 22 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS), 22 novembre 2026. La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplacé en partie par : [ADR 0028](0028-minuterie-et-prise-commandee.md) (boutons de la minuterie), 30 novembre 2026.
- Remplace : pour le bouton-poussoir, l'élément `control_pushbutton` de l'[ADR 0024](0024-interrupteurs-sur-le-fil.md) (posé dans la suite, en série avec les lampes).
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md) (dérivations, télérupteur de dérivation), [ADR 0003](0003-fichier-unifil.md) (format 17 du fichier), [ADR 0009](0009-plan-de-position.md) (placements).

## Contexte

La spécification place les télérupteurs en V1 (`docs/02-specification-fonctionnelle.md`). Depuis l'ADR 0024, le télérupteur (E18) est un appareil de tableau posé sur une dérivation, et le bouton-poussoir (E13) un élément de la suite, avec un nombre de boutons de 1 à 6. Deux défauts :

- le bouton-poussoir est dessiné **en série** avec la lampe, alors que les boutons sont en parallèle et commandent la bobine du télérupteur, pas la lampe (avis de l'expert RGIE du 17 novembre 2026, `docs/01-domaine-rgie.md`, § 7, statut « à vérifier », aucune figure du Livre 1) ;
- sur le plan, un bouton-poussoir de trois boutons ne demande qu'**un** symbole, alors qu'il y a trois boutons à placer (3.1.2.3 a).

Séance de questions avec l'utilisateur, une à la fois (`/grill-me`), le 20 novembre 2026, note d'intention confirmée.

## Décision

- **Le télérupteur reste au tableau**, comme réglage de la dérivation (`Branch.device`). Il commande tout ce qu'un interrupteur pourrait commander sur sa dérivation (luminaires et appareils ; ni prise, ni source). Plusieurs points sur un même télérupteur : sur la même dérivation.
- **Ses boutons-poussoirs sont un nombre réglé sur lui**, de 1 à 10, 2 par défaut (couloir à deux accès). La dérivation ne contient que ce qu'il commande.
- **Dessin** (écran et PDF) : le symbole E18 en tête de la dérivation, et les n boutons E13 dessinés en parallèle sur une petite branche reliée à lui.
- **Plan de position** : n symboles E13 à placer, chacun au repère des points commandés (« A1, A2 »).
- ~~**La minuterie (E16) n'a pas de boutons**~~ — remplacé le 30 novembre 2026 par l'[ADR 0028](0028-minuterie-et-prise-commandee.md) : la minuterie porte de 0 à 10 boutons. Texte d'origine : dans Unifil, un simple appareil de tableau. Le conseil « se commande par des boutons-poussoirs » ne vaut plus que pour le télérupteur.
- **L'élément « bouton-poussoir » de la suite disparaît** de la bibliothèque et des menus d'ajout.
- **Format 17.** Un fichier de format 16 (et la copie de secours du navigateur) est converti à l'ouverture : un bouton-poussoir de la suite devient le nombre de boutons du télérupteur de sa dérivation, et ses symboles déjà placés gardent leur place et leur identifiant ; une dérivation qui n'avait pas de télérupteur en reçoit un ; l'élément quitte la suite, et les repères ne changent pas (un bouton-poussoir n'avait pas de numéro).
- Un interrupteur dans la suite d'une dérivation à télérupteur reste permis, sans conseil.
- Desktop et web identiques ; rien ne dépend de l'offre.

Hors de cette décision : boutons de types différents (E14 à lampe témoin, E15 à accès protégé), télérupteur commandant plusieurs dérivations ou un autre circuit, boutons de minuterie, domotique, ramifications d'une dérivation.

Retiré, à ne pas réintroduire : le bouton-poussoir comme élément de la suite (`control_pushbutton`).

## Alternatives écartées

- Télérupteur posé dans la suite, avant les lampes (avis initial de l'expert) : l'utilisateur le monte au tableau ; c'est déjà le modèle.
- Chaque bouton-poussoir posé comme un élément : plus de gestes pour un gain rare (types mêlés), écarté par l'utilisateur.
- Garder l'élément bouton-poussoir et seulement changer son dessin : il resterait un élément de la suite sans sens électrique.
- Boutons aussi sur la minuterie : écarté par l'utilisateur.

## Vérification

À faire avant de passer le statut à « réalisé » :

- `pnpm test` : nombre de boutons réglé, borné et annulable ; plan (n symboles E13, ajustés quand n change) ; dessin (E18 et n E13 en parallèle, même chose sur papier) ; conseil limité au télérupteur ; conversion d'un fichier de format 16 de référence (avec et sans télérupteur, symboles placés conservés), aussi par la copie de secours ; refus d'un fichier de format 17 falsifié ; tous les modèles intégrés passent les règles.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`, `cargo test -p unifil-perf`.
- À l'écran : régler « Télérupteur, 3 boutons » sur une dérivation de deux lampes ; voir le schéma, le plan, le dossier ; ouvrir un ancien projet.

## Ce que fait la conversion (format 16 → 17)

Écrite le 22 novembre 2026 (`migrate::to_17`, sur le JSON avant l'analyse typée ; aussi pour la copie de secours ; un fichier de format 15 passe par `to_16` puis `to_17`) :

- Chaque élément « bouton-poussoir » quitte sa dérivation ; ses boutons s'additionnent sur le télérupteur de la dérivation (10 au plus).
- Une dérivation qui avait un bouton-poussoir sans télérupteur en reçoit un, qui remplace l'appareil qu'elle portait (minuterie, contacteur…) : la minuterie n'ayant plus de boutons, c'est le montage que décrivait ce fichier.
- Une dérivation faite seulement de boutons-poussoirs disparaît (elle ne commandait rien, et une dérivation vide n'est pas permise), avec les symboles de ses boutons : ce sont les seuls symboles placés qui se perdent.
- Les symboles de boutons-poussoirs déjà placés deviennent des boutons de leur dérivation (même identifiant, position, angle) ; s'il y en a plus que de boutons, le nombre augmente pour les garder (10 au plus).
- Un télérupteur qui n'avait aucun bouton-poussoir reçoit 2 boutons, à placer sur le plan.
- Les repères ne changent pas ; aucun identifiant n'est créé.

## Conséquences

- Contrat du cœur modifié (`Branch`, `Placed`, `Command`, catalogue) : `ui/src/lib/types.ts` dans le même changement.
- Un fichier de format 17 ne s'ouvre pas dans une version plus ancienne d'Unifil.
- Le dessin E18 et E13 en parallèle reste « à vérifier » : aucune figure du Livre 1 ; à poser à un organisme agréé.
