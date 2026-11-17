# ADR 0022 — Barre du projet : flèches seules et bouton « Enregistrer » ; accueil centré sans projet

- Date : 13 novembre 2026.
- Statut : réalisé et vérifié en local (web ; desktop non vu à l'écran).
- Remplace : rien.
- Complète : [ADR 0005](0005-accueil.md) (système visuel, barre du projet, premier lancement), [ADR 0003](0003-fichier-unifil.md) (enregistrement), [ADR 0021](0021-copie-de-secours.md).

## Contexte

Revue demandée par l'utilisateur le 13 novembre 2026 : l'accueil est propre, sauf quand il n'y a encore aucun projet ; la barre en haut d'un projet manque d'espace, n'a pas de bouton pour enregistrer, et « Annuler » / « Rétablir » y prennent trop de texte. Il veut une interface « premium et intuitive », dans le style actuel.

Deux de ces demandes touchent des règles de `docs/04-ux.md` : « enregistrement automatique permanent » (principe 3) et « jamais une icône seule » (règles concrètes). L'utilisateur a tranché le même jour, question par question.

Relevé avant le changement (web, 1440 × 900) : barre de 56 px, marges de 8 et 12 px, « Annuler » et « Rétablir » de 96 px chacun, tous deux en texte de 13 px. Sans projet récent (desktop) : un titre, une phrase et deux liens de texte en haut à gauche d'une page blanche, les deux boutons dans le coin opposé.

## Décision

**Barre du projet.**

- **Annuler et Rétablir sont deux flèches sans texte**, sur une cible de 40 × 40 px. Leur nom et leur raccourci sont dans l'infobulle (« Annuler (Ctrl + Z) ») et dans le nom accessible. C'est une exception écrite à « jamais une icône seule », limitée à ces deux boutons ; le mot « Annuler » reste écrit là où il compte, dans le message qui suit une suppression ou un déplacement.
- **Un bouton « Enregistrer » qui rassure.** Sur desktop, il écrit le fichier tout de suite, même si rien n'attend. Sur le web, il s'appelle « Télécharger le projet » et télécharge le `.unifil`. Une coche verte le confirme pendant deux secondes, et le lecteur d'écran l'annonce. Ctrl/Cmd + S fait la même chose.
- **L'enregistrement automatique ne change pas** : il reste permanent, le bouton n'est jamais nécessaire, aucune question « voulez-vous enregistrer ? » n'apparaît, et quitter un projet sans cliquer ne perd rien.
- **Le bouton n'est pas plein** : un filet, pas de fond bleu. La règle « une seule action pleine par écran » tient.
- **Plus d'air** : marges de 12 et 16 px, 24 px entre les trois groupes, un filet vertical entre les flèches et le bouton. La hauteur reste 56 px.

**Accueil sans projet.**

- Quand rien n'a été commencé, la page Projets montre, au milieu : un dessin sobre, « Bienvenue dans Unifil », une phrase, le bouton plein « Nouveau projet », puis trois liens de texte : « Voir un exemple », « À partir d'un modèle », « Visite guidée ».
- « Rien n'a été commencé » : sur desktop, aucun projet récent ; sur le web, le projet du navigateur est tel qu'à sa création (ni adresse, ni client, ni circuit, rien de modifié).
- Dans ce cas, le « Nouveau projet » de l'en-tête perd son fond bleu : l'action pleine est celle du milieu.
- Dès qu'un projet existe, rien ne change.

Retiré, à ne pas réintroduire : le texte sur les boutons Annuler et Rétablir de la barre ; l'état vide en haut à gauche (« Aucun projet récent »).

## Alternatives écartées

- Pas de bouton, seulement un état « Enregistré » plus visible : ne répond pas à l'habitude de chercher ce bouton.
- « Enregistrer une copie… » dans la barre : c'est une autre action, qui reste à l'étape Projet.
- « Annuler » en toutes lettres et « Rétablir » en flèche : deux boutons voisins de formes différentes.
- Aperçu des modèles sur l'accueil vide : refait la page Modèles.
- Un nouveau style (couleurs, ombres, cartes) : le manque relevé est un manque d'espace, pas de décor.

## Vérification

Vérifié en local le 13 novembre 2026, sous Windows 11, sur le web (`pnpm ui:dev`, navigateur intégré) :

- accueil sans projet à 1440 × 900 : bloc centré, un seul bouton plein, aucune erreur dans la console ;
- barre du projet à 1440 et à 1024 px de large, en français : rien ne se chevauche, le nom du projet est lu en entier, l'état se réduit à son point à 1024 px comme avant ;
- `pnpm ui:build` passe, traductions complètes (918 clés, français et néerlandais).

Non vérifié :

- le desktop à l'écran (la fenêtre tournait, elle n'a pas été regardée) : l'écriture immédiate par le bouton, la coche, l'accueil sans projet récent ;
- le clic sur « Télécharger le projet » sur le web ;
- le néerlandais, la taille de texte à 150 %, 1180 et 1920 px de large, un nom de projet long ;
- la visite guidée et les captures du site vitrine, qui montrent peut-être l'ancienne barre ;
- la compréhension des deux flèches par le public de référence : à valider aux tests utilisateurs.

Pas de test automatique : aucun comportement du cœur ne change, et il n'y a pas de banc de test pour l'interface.

## Conséquences

- Code : `ui/src/App.svelte` (barre, `saveNow`), `ui/src/lib/home/Projects.svelte` (accueil sans projet), `ui/src/lib/Home.svelte`, textes français et néerlandais. Ni le cœur, ni le format de fichier, ni `types.ts` ne changent.
- `docs/04-ux.md` : principe 3 et règle « Boutons » amendés.
- Les deux cibles ont la même barre ; seul le libellé du bouton diffère.
- Reste ouvert : sur desktop, un projet vide quitté sans modification reste inscrit dans les projets récents (`docs/04-ux.md`, « Projet vide ») ; l'accueil centré ne revient donc pas après un premier « Nouveau projet » abandonné.
