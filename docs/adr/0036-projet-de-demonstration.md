# ADR 0036 — Le web propose un projet de démonstration, modifiable et jamais gardé

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0029](0029-export-trikker.md) et [ADR 0030](0030-import-trikker.md) (règle sur les fichiers d'utilisateur, exception ci-dessous), [ADR 0021](0021-copie-de-secours.md) (projet gardé par le navigateur), [ADR 0032](0032-mise-en-ligne-depuis-la-ci.md) (version web publique).

## Contexte

Le 13 décembre 2026, le porteur a demandé, pour ses utilisateurs tests, un projet d'exemple dans la liste des projets du web. Ce projet doit reprendre son dossier Trikker `examen_encastrement.trik`. Il doit être « éditable mais pas sauvegardable ».

Sur le web, le navigateur ne garde qu'un projet. Il le réécrit après chaque modification. Jusqu'ici, « Voir un exemple » remplaçait ce projet par la petite maison du modèle `example`.

Le cadre du fichier Trikker est presque vide : seul le nom de l'école y figure, et l'import le place dans « Responsable ». La version web est publique : tout fichier livré avec l'interface est visible par tous.

## Décision

Choix du porteur, le 13 décembre 2026 :
- publier le plan avec un cadre fictif ;
- tout modifier et imprimer le PDF, sans télécharger ;
- « Voir un exemple » ouvre la démonstration ;
- laisser les constats du contrôle tels quels (remplacé le même jour, voir « Exemple sans constat »).

Règles :

- **Contenu :** `ui/src/lib/demo/demo.unifil`. Le fichier Trikker a été converti une seule fois par l'import du cœur ([ADR 0030](0030-import-trikker.md)). Tous les champs du cadre ont été vidés, puis remplis de valeurs fictives : « Famille Démo », « Rue de la Démo 2, 1000 Bruxelles », n° « DEMO-001 ». Le responsable est le client fictif, qualité « Propriétaire ». Il n'y a ni nom d'école, ni organisme. Les noms des pièces et des circuits sont ceux du dessin, en français. Le fichier n'a pas d'image : l'import n'en reprend pas.
- **Exception à la règle des ADR 0029 et 0030** (« un fichier d'utilisateur n'entre jamais tel quel dans le dépôt ») : ce fichier y entre, converti et sans donnée qui nomme quelqu'un, avec l'accord du porteur. Le fichier `.trik` d'origine, lui, reste hors du dépôt. La règle vaut toujours pour tout autre fichier.
- **Ouverture :** `bridge.openDemo()`, web seulement. Le fichier est chargé à la demande, dans un morceau séparé du site (8 Ko compressés). Le cœur le relit comme tout fichier (`op: 'open'`). Avant cela, l'écriture en attente du projet du navigateur se termine.
- **Rien n'est gardé :** tant que la démonstration est ouverte, la passerelle n'écrit rien dans le navigateur : ni document, ni images, ni corbeille. Elle n'efface rien non plus. En revenant à l'accueil, `home()` relit le projet du navigateur, comme au démarrage. Un rechargement de la page fait de même.
- **Ce qui manque à l'écran :**
  - le bouton « Télécharger le projet » ;
  - Ctrl/Cmd + S, O et N ;
  - le rappel de téléchargement ;
  - « Enregistrer comme modèle » ;
  - « Exporter vers Trikker ».

  La barre dit « Exemple · rien n'est gardé ». L'étape Projet l'explique. Le PDF du dossier reste possible.
- **Accès :** la ligne « Projet de démonstration » est la première de la liste du web dès que le navigateur a un projet. Demande du porteur, 13 décembre 2026. Sans projet, depuis le 15 décembre 2026, ce sont la ligne « Ouvrir l'exemple » et la planche de son schéma, sur l'accueil, qui l'ouvrent ([ADR 0005](0005-accueil.md)), même si l'appareil l'a retirée de la liste. Elle s'ouvre même quand le projet du navigateur n'est pas téléchargé, puisqu'il n'est pas remplacé.
- **La retirer :** son menu « ⋯ » offre « Ouvrir » et « Retirer de la liste ». C'est une préférence de l'appareil (`demo-hidden`, `prefs.ts`), qui ne supprime rien : le fichier est livré avec l'application. Le lien « Afficher le projet de démonstration » la remet, et « Ouvrir l'exemple » aussi.
- **État au 15 décembre 2026, question ouverte :** dès qu'un projet existe sur le web, la section Projets ne montre plus ni la ligne « Projet de démonstration », ni « Ouvrir l'exemple ». La ligne, son menu et la préférence `demo-hidden` ont été retirés du code ce jour-là en préparant la visite de l'exemple ([ADR 0047](0047-visite-de-l-exemple.md)), puis la liste a été refaite sans elle ([ADR 0046](0046-plusieurs-projets-sur-le-web.md)). Les deux puces ci-dessus disent donc ce qui a été décidé, plus ce que le code fait. Avec un projet, la démonstration ne s'ouvre plus que par la visite guidée (section Apprendre). À décider : la remettre dans la liste à plusieurs projets, et sous quelle forme.
- Le desktop ne change pas : « Ouvrir l'exemple » (« Voir un exemple » avant le 15 décembre 2026) y crée toujours un projet depuis le modèle `example`, qui reste aussi dans la page Modèles des deux cibles.

## Exemple sans constat (13 décembre 2026)

Demande du porteur : « corriger l'exemple avec les règles RGIE ». Le fichier a été modifié par les commandes du cœur, jamais à la main, puis relu par l'agent `expert-rgie` (aucun organisme agréé) :

- radiateurs, chauffe-eau et bain à remous raccordés sans prise ;
- radiateur de la salle de bain sous le différentiel de la salle de bain (4.2.4.3 b, point 3) ;
- balises et prise extérieure en EXVB enterré (5.2.9.2 a), prises extérieures étanches ;
- détecteur devant les balises, taque dessinée comme taque ;
- cadre complet, arrivée 40 A / 6000 A, prise de terre de 18 Ω (valeurs fictives) ;
- noms des circuits et des différentiels, accents, tous les symboles placés sur le plan.

Le test refuse désormais tout constat. Le 15 décembre 2026, les circuits qui mêlent prises et éclairage sont passés de 20 A à 16 A par la commande `SetBreaker`, pour suivre le conseil Unifil `mixed_breaker_advice` (`docs/01-domaine-rgie.md` §7, ce n'est pas une règle du RGIE). Le 15 décembre 2026 aussi, les deux escaliers importés en morceaux qui se chevauchaient ont été refaits par les commandes du cœur : des marches tournantes au rez, une volée droite à l'étage ([ADR 0049](0049-marches-tournantes-et-escaliers-de-toute-taille.md), testé par `the_demonstration_stairs_stay_inside_their_walls`). Restent non vérifiés : les volumes de la salle de bain sur le plan (le contrôle ne les connaît pas) et le choix du câble EXVB.

Le 15 décembre 2026, à la demande du porteur (« mon projet démo […] c'est mon projet exemple »), il n'y a plus qu'un exemple : le modèle `example` du cœur (`templates::EXAMPLE`), qui construisait « Maison unifamiliale » avec un cadre fictif « Rue de l'Exemple », lit désormais ce fichier (`templates::DEMO`) et ne garde que la date du jour. La carte « Projet d'exemple » de l'accueil ouvre la démonstration sur le web, comme la planche, et en tire un nouveau projet sur desktop, comme la planche et la visite. Les textes `example.*` du cadre fictif sont retirés. Le cadre de la démonstration reste en français, quelle que soit la langue (testé par `the_example_is_the_demonstration_project_with_the_date_of_the_day`). Le même jour, chaque convecteur et le chauffe-eau ont reçu une boîte de raccordement devant eux, comme la taque, ajoutée et placée à côté de son appareil par les commandes du cœur (`InsertItem`, `Place`) ; c'est l'usage pour un appareil fixe, pas un article vérifié du RGIE.

Le 23 décembre 2026, à la demande du porteur (« plus propre et réel »), la maison a été redessinée par les commandes du cœur, sans toucher à l'installation : mêmes circuits, mêmes points, mêmes noms, mêmes identifiants de points et de symboles. Deux niveaux de 10,4 x 10,5 m, murs superposés, pièces à des dimensions courantes et toutes nommées, vrais meubles à la place des zones rouges, symboles contre les murs. Les deux salles à manger sont gardées, choix du porteur. Aucun constat, aucune alerte. Les captures et le film du site vitrine montrent encore l'ancienne maison.

Le même jour, le niveau « +1 » s'appelle « 1er étage » (commande `RenameFloor`). L'import Trikker, lui, garde « +1 ».

Le 24 décembre 2026, dans la buanderie, un spot descend près de la porte et le nom de la pièce se décale : il était barré. Places calculées par les commandes `MovePlacement` et `MoveRoom`, puis reportées seules dans le fichier, sans changer son format.

Le même jour, la hotte de la cuisine, importée comme un ventilateur (« Cuisine - Hotte »), devient une vraie hotte, à la même place sur la dérivation et sur le plan. Résultat calculé par les commandes `InsertItem`, `RemoveItem`, `SetNote` et `Place`, puis reporté seul dans le fichier.

## Alternatives écartées

- Lire le fichier `.trik` à l'ouverture : il aurait fallu livrer le fichier d'origine, avec le nom de l'école, et le rapport d'import se serait affiché au testeur.
- Garder le nom de l'école dans le cadre : le porteur ne l'a pas retenu.
- Garder un dessin qui montre le contrôle à l'œuvre : retenu d'abord, puis remplacé le 13 décembre 2026 à la demande du porteur, qui veut un exemple exemplaire.

## Vérification

Vérifié en local le 13 décembre 2026, sur macOS :
- `cargo test -p core-model` : `the_web_demonstration_project_opens_and_names_no_one` ouvre le fichier livré (2 niveaux, au moins 10 circuits et 150 symboles placés), contrôle le cadre fictif et cherche les mots « institut », « enseignement », « promotion sociale », « examen » et « communauté » ;
- `pnpm build:web` ;
- à l'écran, sur la version web construite :
  - un projet du navigateur non téléchargé, puis la démonstration ouverte et modifiée ;
  - le retour à l'accueil, puis un rechargement : le projet du navigateur est intact, la démonstration est revenue à son état d'origine ;
  - pas de bouton de téléchargement ni d'export Trikker ; le PDF est proposé ;
  - « Voir un exemple » sur un navigateur vide, puis l'écran de bienvenue au retour ;
  - aucune erreur dans la console.

## Conséquences

- Un changement de `FORMAT_VERSION` doit continuer d'ouvrir `demo.unifil` : le test ci-dessus le rappelle. Le refaire par un nouvel import du fichier Trikker demande de remettre le cadre fictif et les corrections ci-dessus.
- Ouvert : traduire les noms de pièces pour le néerlandais. La visite guidée n'ouvre plus la démonstration : ses images en sont tirées ([ADR 0058](0058-visite-guidee-en-images.md)).
