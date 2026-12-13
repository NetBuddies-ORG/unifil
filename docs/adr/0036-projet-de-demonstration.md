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
- **Accès :** la ligne « Projet de démonstration » est la première de la liste du web, même quand le navigateur n'a aucun projet (au-dessus de l'écran de bienvenue). Demande du porteur, 13 décembre 2026. Elle s'ouvre même quand le projet du navigateur n'est pas téléchargé, puisqu'il n'est pas remplacé.
- **La retirer :** son menu « ⋯ » offre « Ouvrir » et « Retirer de la liste ». C'est une préférence de l'appareil (`demo-hidden`, `prefs.ts`), qui ne supprime rien : le fichier est livré avec l'application. Le lien « Afficher le projet de démonstration » la remet, et « Voir un exemple » aussi.
- Le desktop ne change pas : « Voir un exemple » y crée toujours un projet depuis le modèle `example`, qui reste aussi dans la page Modèles des deux cibles.

## Exemple sans constat (13 décembre 2026)

Demande du porteur : « corriger l'exemple avec les règles RGIE ». Le fichier a été modifié par les commandes du cœur, jamais à la main, puis relu par l'agent `expert-rgie` (aucun organisme agréé) :

- radiateurs, chauffe-eau et bain à remous raccordés sans prise ;
- radiateur de la salle de bain sous le différentiel de la salle de bain (4.2.4.3 b, point 3) ;
- balises et prise extérieure en EXVB enterré (5.2.9.2 a), prises extérieures étanches ;
- détecteur devant les balises, taque dessinée comme taque ;
- cadre complet, arrivée 40 A / 6000 A, prise de terre de 18 Ω (valeurs fictives) ;
- noms des circuits et des différentiels, accents, tous les symboles placés sur le plan.

Le test refuse désormais tout constat. Restent non vérifiés : les volumes de la salle de bain sur le plan (le contrôle ne les connaît pas) et le choix du câble EXVB.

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
- Ouvert : traduire les noms de pièces pour le néerlandais, faire la visite guidée du web sur cette démonstration.
