# ADR 0026 — Le transformateur est un élément de la dérivation ; chaque élément peut porter une courte note

- Date : 22 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS), 22 novembre 2026. La fenêtre desktop n'a pas été vérifiée à l'écran.
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md) (dérivations), [ADR 0025](0025-telerupteur-et-boutons-poussoirs.md) (format 17), [ADR 0003](0003-fichier-unifil.md) (format 18 du fichier), [ADR 0009](0009-plan-de-position.md) (placements).

## Contexte

Un ruban LED, une sonnette ou une prise TV se branchent derrière un transformateur ou une alimentation (12 V, 24 V). Le catalogue n'a aujourd'hui ni transformateur ni alimentation : le ruban LED est dessiné comme une lampe, l'alimentation est sous-entendue. Le symbole H1 du Livre 1 (tableau 2.23 H, « Transformateur », avec « Uprim/Usec » et la puissance) existe, sans élément qui le porte. Le modèle ne connaît ni tension par circuit, ni texte libre par élément ; la spécification place le texte libre en V1 (`docs/02-specification-fonctionnelle.md`).

Séance de questions avec l'utilisateur, une à la fois (`/grill-me`), le 22 novembre 2026, note d'intention confirmée.

## Décision

- **Le transformateur est un élément de la dérivation**, genre « Transformateur / alimentation » (symbole H1, catégorie des sources), posé dans la suite comme un interrupteur ou une lampe : fil 230 V, transformateur, puis ce qu'il alimente.
- **Il porte trois valeurs** : tension d'entrée, tension de sortie, puissance, écrites sous le symbole (« 230/12 V », « 60 W »). Valeurs courantes proposées : 230/12 V, 230/24 V, 230/5 V.
- **Ce qui est derrière lui ne compte pas.** Tout ce qui suit un transformateur sur sa dérivation (ruban LED, sonnette, prise TV…) est dessiné et placé sur le plan, mais n'entre pas dans les 8 points du circuit ; le transformateur compte pour un point. Le rôle « derrière un transformateur » se calcule, rien n'est enregistré, comme ce qu'une commande commande (ADR 0024).
- **Aucune règle de très basse tension** : pas de contrôle TBTS, pas de conducteur de protection exigé ou exempté, pas de tension par circuit. Ce sont des règles du RGIE qui demandent l'avis de l'expert RGIE, pour plus tard.
- **Prise de rasoir (F9)** : une prise avec son transformateur de séparation, sans nouveau modèle.
- **Texte libre par élément** : une note par élément (`Point.note`), 40 caractères au plus, une seule ligne, affichée comme du texte, jamais comme du HTML, vide par défaut. Même donnée partout : à côté du symbole sur le schéma, sur le plan, dans la liste des circuits et sur le PDF.
- **Format 18.** Les fichiers de format 17 sont convertis à l'ouverture (copie de secours du navigateur comprise) : les notes sont vides et rien d'autre ne change. Un fichier de format 18 ne s'ouvre pas dans une version plus ancienne d'Unifil.
- Desktop et web identiques ; rien ne dépend de l'offre.

Hors de cette décision : règles et tension de très basse tension, un transformateur alimentant plusieurs dérivations, un courant continu, les favoris, les symboles importés, la domotique.

## Alternatives écartées

- Pas d'alimentation, seulement le ruban dessiné comme une lampe (l'état d'avant) : le schéma ne montre pas la chaîne, ce que demande l'utilisateur.
- Alimentation en simple note de texte : pas de valeurs saisies ni de symbole H1.
- Contrôles TBTS complets (conducteur de protection, contact de terre, tension par circuit) : beaucoup de règles à faire valider ; écarté pour ne pas inventer de règles.
- Note visible seulement sur le plan ou dans la liste : « un seul modèle » veut la même donnée partout.

## Vérification

À faire avant de passer le statut à « réalisé » :

- `pnpm test` : le transformateur et ses trois valeurs (bornes, annulation) ; ce qui le suit ne compte pas dans les 8 points ; la note (longueur, valeur vide, jamais de HTML) ; conversion d'un fichier de format 17 de référence, aussi par la copie de secours ; refus d'un fichier de format 18 falsifié ; tous les modèles intégrés passent les règles.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`, `cargo test -p unifil-perf`.
- À l'écran : poser « transformateur 230/12 V, 60 W » devant un ruban LED ; écrire « lave-linge » sur une prise ; voir le schéma, le plan, la liste, le dossier ; ouvrir un ancien projet.

## Ce qui a été réalisé (22 novembre 2026)

- Genre `transformer` (H1, catégorie énergie, `fixed`) : il compte pour un point, et pour un « socle » dans un circuit mixte comme tout appareil fixe (lecture prudente, à faire relire). Valeurs `volts_in`, `volts_out`, `power_w` (1 à 1000 V, 1 à 20 000 W ; défauts 230 / 12 / 60), écrites sous le symbole « 230/12 V · 60 W ».
- Rôle calculé `Role::Behind` : ce qui suit un transformateur sur sa dérivation est numéroté, dessiné, placé et listé dans « À placer », mais exclu des comptages des règles (`Branch::counted`). Il reste soumis aux règles existantes qui ne comptent pas (30 mA, conducteur de protection : aucune exemption de très basse tension). Un interrupteur avant le transformateur commande aussi ce qui est derrière.
- `Point.note` : 40 caractères au plus, une ligne, sans caractère de contrôle ; `SetNote` rogne les espaces de bord. La note s'écrit sous l'élément (schéma, PDF), au plan et dans la liste des circuits ; elle réserve sa largeur sur la dérivation (une note de 40 « W » élargit la colonne d'environ 460 unités au plus). La zone cliquable d'un élément couvre sa note ; celle de la dérivation suivante commence plus bas pour ne pas la chevaucher.
- Format 18 : `migrate::to_18` ne change rien (notes vides, valeurs à zéro) ; un fichier de format inférieur à 18 qui contiendrait une note, des valeurs de transformateur ou le genre `transformer` est refusé.
- Réserve : un élément « derrière » un transformateur n'est pas marqué dans la scène ; l'interface ne le distingue pas encore.

## Conséquences

- Contrat du cœur modifié (`Point`, catalogue, `Command`, `Labels`) : `ui/src/lib/types.ts` dans le même changement.
- Un fichier de format 18 ne s'ouvre pas dans une version plus ancienne.
- Le transformateur ne contrôle rien (pas de règle de tension) : à faire relire par un organisme agréé et l'expert RGIE avant d'ajouter des règles.
