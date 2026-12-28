# ADR 0046 — Le web garde autant de projets qu'on veut, et l'accueil les montre en cartes ou en liste

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local (version web construite, parcours `pnpm e2e` sous Chrome, essais à l'écran dans le navigateur de l'application, sous macOS). Le desktop n'a pas été essayé à l'écran : son accueil passe par le même composant, il n'a été que compilé (`pnpm check:ui`).
- Remplace : sur le web, « un projet à la fois » ([ADR 0021](0021-copie-de-secours.md), [ADR 0005](0005-accueil.md) du 15 décembre 2026 : « Reprendre » et le projet du navigateur sur la planche) ; pour la section Projets seulement, la règle « des listes, jamais des grilles » de l'[ADR 0023](0023-le-fil.md).
- Complète : [ADR 0034](0034-corbeille-des-projets.md) (corbeille), [ADR 0036](0036-projet-de-demonstration.md) (démonstration), [ADR 0018](0018-fond-de-plan.md) (images).

## Contexte

Demande de l'utilisateur, le 15 décembre 2026 : garder plusieurs projets sur le web, sans limite, et un accueil qui change dès qu'il y a un projet, avec des cartes et la possibilité de passer en liste.

Jusqu'ici le web n'avait qu'une place : la clé `current` du magasin `document`. « Nouveau projet », « Importer… », les modèles et la restauration depuis la corbeille restaient grisés tant que ce projet n'était ni téléchargé ni vide (`canNew`). Les images qu'aucun niveau du document ouvert ne montrait étaient effacées à chaque nouveau projet. Unifil est gratuit (ADR 0027) : rien ne justifie de limiter le nombre de projets.

## Décision

- **Un projet du web = un identifiant** (`newProjectId`, l'heure sur 16 chiffres et un peu de hasard pour deux onglets). Base `unifil-web`, version 4 : le document sous cet identifiant dans `document`, et son résumé dans le nouveau magasin `projects` (adresse, client, n°, version, circuits, erreurs, épingle, date, miniature, clés d'images, téléchargé ou non). Les deux sont écrits dans une seule transaction. L'accueil ne lit que les résumés, jamais les documents.
- **Rien ne remplace un projet gardé.** Nouveau projet, modèle, fichier `.unifil` ouvert ou glissé (`open`, et non plus `import`), import Trikker, duplication et restauration depuis la corbeille créent chacun un projet de la liste. Le projet ouvert est écrit avant que le moteur change (`SWITCH` dans `bridge.ts`). `canNew` et le message « un projet à la fois » sont retirés.
- Un projet vide n'est écrit, et n'apparaît, qu'à sa première modification.
- Le moteur ne tient toujours qu'un document : ouvrir une carte le recharge (`load`), l'historique d'annulation repart de zéro, comme sur desktop. Le cœur ne change pas. Télécharger, mettre à la corbeille ou dupliquer un projet qui n'est pas ouvert passe par un second moteur, libéré aussitôt.
- **Le dernier projet ouvert** (`unifil-web-last`) revient dans le moteur au démarrage : un rechargement dans un projet y revient.
- **Images** : leur clé naît de leur contenu, donc deux projets peuvent la partager. Une image ne quitte le navigateur qu'au démarrage, si aucun résumé ni le projet ouvert ne la montre ; si la liste ne se lit pas, rien ne part.
- **Reprise de l'ancien projet unique** : au démarrage, un document sous `current` (ou dans le repli `localStorage` sans identifiant) devient un projet de la liste. L'ancienne place n'est effacée qu'une fois le projet relu à l'identique ; un document illisible y reste.
- Repli `localStorage` (IndexedDB refusé) : une seule place, pour le projet ouvert, avec son identifiant et son résumé. Il ne prend jamais la place d'un autre projet qui y attend.
- **Accueil, sur les deux cibles** :
  - sans aucun projet, le salut « Bonjour… » et la planche de l'exemple, comme avant ;
  - dès le premier projet, la liste des projets, avec « Nouveau projet » en action pleine de l'en-tête, la recherche, et deux boutons à bascule « Cartes » / « Liste » ;
  - les cartes sont l'affichage par défaut ; le choix est retenu par l'appareil (`projects-view`, `prefs.ts`). L'ancienne clé `list-view` n'est plus lue, pour ne pas cacher les cartes ;
  - cartes et lignes sont groupées de la même façon (Épinglés, Aujourd'hui, Cette semaine, Plus anciens) ; une carte montre la miniature sur la planche à points, l'adresse, le client, l'état (un point et un texte) et la date.
- **Menu « ⋯ » du web** : Ouvrir, Télécharger le fichier, Dupliquer en nouvelle version, Dupliquer pour un autre client, Épingler, Mettre à la corbeille. Pas de Renommer ni d'Afficher le fichier (pas de nom de fichier sur le web), pas de Retirer de la liste (ce serait la corbeille). Une carte du web dit « Pas encore téléchargé » tant que le projet n'a pas été téléchargé depuis sa dernière modification.
- La visite guidée du web se fait sur la démonstration, comme celle du desktop sur un projet d'exemple : aucun projet de la liste ne change. Remplacé le 28 décembre 2026 : la visite est faite d'images et n'ouvre aucun projet ([ADR 0058](0058-visite-guidee-en-images.md)).

## Modification du 26 décembre 2026 : la liste par défaut

Maquette du lot 2, validée par l'utilisateur le 24 décembre 2026. Elle remplace les cartes par défaut, le menu « ⋯ » du web et le contenu des cartes décrits plus haut.

- **Liste par défaut** ; un choix « Cartes » déjà enregistré est respecté. Colonnes : adresse, client, dossier, circuits, état, modifié. Dans une page étroite ou avec un texte agrandi, le client et le dossier passent sous l'adresse.
- **Adresse** : la rue en titre, la localité dessous. L'adresse du résumé est coupée à l'affichage devant le code postal ; les données ne changent pas. « Pas encore téléchargé » reste à côté de la localité.
- **Tri** par date, adresse ou client, retenu par l'appareil. Hors tri par date, il n'y a plus de périodes, ni d'épinglés à part.
- **Choix multiple**, dans la liste seulement : télécharger (web), épingler, mettre à la corbeille. Un seul « Annuler » ramène tout le lot. Un projet que la recherche cache n'est jamais touché ; un projet introuvable ne se coche pas.
- **Menu « ⋯ »** : télécharger (web), dupliquer (les deux façons s'ouvrent au même endroit), épingler, mettre à la corbeille. Le desktop garde sous un trait enregistrer le PDF, renommer, afficher le fichier et retirer de la liste (choix de l'utilisateur, 26 décembre 2026). « Ouvrir » est retiré : la ligne entière ouvre le projet.
- **Cartes** : miniature, adresse et état ; le client et la date n'y sont plus.
- Pas vérifié : le desktop à l'écran, Firefox et Safari, le téléchargement réel de plusieurs fichiers (un navigateur peut demander l'accord).

## Alternatives écartées

- Un seul document gardé avec des « onglets » dans le moteur : le cœur aurait dû tenir plusieurs documents, et la cible WebAssembly grossir.
- Relire chaque document pour la liste : trop lent avec beaucoup de projets et de fonds de plan.
- Garder la liste par défaut et les cartes en option : l'utilisateur avait choisi les cartes par défaut ; il est revenu à la liste (modification du 26 décembre 2026).

## Vérification

- `pnpm check:ui` sans erreur ni avertissement.
- `pnpm build:web`, puis `pnpm e2e` : deux projets créés l'un après l'autre sont tous deux là après un rechargement, en cartes puis en liste, et le choix de la liste survit au rechargement (`ui/e2e/journey.mjs`).
- À l'écran (navigateur de l'application, 15 décembre 2026) : reprise d'un ancien document `current`, devenu un projet sous identifiant et effacé de son ancienne place ; image d'un projet qui n'est pas ouvert gardée au démarrage, image orpheline effacée ; épingler, mettre à la corbeille, annuler, dupliquer.
- Pas vérifié : le téléchargement depuis une carte (le navigateur de l'application ne garde pas les fichiers), l'accueil du desktop à l'écran, Firefox et Safari.

## Conséquences

- Plus de projets dans le navigateur, c'est plus à perdre si l'on ne télécharge pas : le rappel de 15 minutes reste, la note « Vos projets restent dans ce navigateur » est sous la liste, et chaque carte dit si le projet est téléchargé. Demander un stockage durable au navigateur (`navigator.storage.persist()`) reste à faire.
- Deux onglets ouverts sur le même projet : la dernière écriture l'emporte, comme avant (ADR 0021).
- Le quota du navigateur n'est pas mesuré avec beaucoup de projets et de fonds de plan (`qa-performance`).
- `ui/AGENTS.md` : la règle « des listes, jamais des grilles » excepte la section Projets ; le paragraphe sur le document du web décrit les magasins `document` et `projects`.
