# ADR 0023 — « Le fil » : verre, encre noire et un seul accent ; un outil de bureau en panneaux

- Date : 13 novembre 2026.
- Statut : décidé ; premier lot réalisé et vérifié en local (web seulement).
- Remplace : le « Système visuel » de l'[ADR 0005](0005-accueil.md) (un seul bleu, aucune ombre, rayon de 6 px, colonne de navigation à l'accueil, bascule liste ou grille).
- Complète : [ADR 0022](0022-barre-du-projet.md) (barre du projet).

## Contexte

L'utilisateur a demandé, le 13 novembre 2026, une refonte complète de l'apparence et de l'agencement : garder le blanc et le verre, beaucoup d'espace, de la cohérence, peu de textes, du mouvement, et une direction assez tranchée pour qu'Unifil se reconnaisse d'un coup d'œil. Deux maquettes ont été faites (`docs/propositions/2026-11-13-refonte-interface.html`, puis `…-v2.html`). Ses retours sur la première : cela doit rester une application de bureau, un outil ; le logo de l'interrupteur reste ; des listes, pas des grilles. Il a validé la seconde avec l'accent « volt ».

## Décision

**L'idée.** Unifil veut dire « un seul fil ». Les étapes d'un projet sont des nœuds sur un conducteur : le trait noir va jusqu'à l'étape en cours, qui est seule « sous tension ».

**Couleur.**

- Blanc et papier clair ; l'**encre noire** pour agir (bouton plein, liens, cadres de sélection). La variable `--accent` garde son nom et vaut l'encre.
- Un seul accent, **volt** (`--volt`, `#d6ff3f`), qui dit « sous tension » : étape active, élément choisi, focus, ligne survolée. Jamais un texte ni un trait sur blanc, toujours un fond sous de l'encre ou un halo.
- Le rouge, le vert et l'ambre gardent leur sens (à corriger, prêt, à vérifier).

**Forme.**

- Un outil de bureau : barre en haut, bibliothèque à gauche, travail au centre, fiche à droite, barre d'état en bas. Chaque chose a sa place fixe.
- Les panneaux sont détachés du bord et les uns des autres de 8 px (`--gap`), arrondis à 14 px (`--radius-lg`) ; les commandes à 10 px (`--radius`).
- Le **verre** (`.glass`) pour ce qui flotte : barres, bibliothèque, fiche. Son fond reste presque opaque, pour rester lisible sans flou.
- Une ombre douce sous le verre est permise ; pas d'ombre ailleurs.
- **Des listes, jamais des grilles**, pour toute collection (projets ; modèles à suivre).
- Le logo est l'interrupteur de l'icône de l'application, à l'encre, son contact en volt.

**Mouvement.** Il explique : la pastille glisse d'une étape à l'autre, la fiche arrive depuis le bord, un bouton s'enfonce. Rien de tout cela si le système demande de limiter les animations.

Retiré, à ne pas réintroduire : le bleu d'interface, la colonne de navigation de l'accueil, la vue en grille des projets et sa bascule.

## Premier lot (réalisé)

- `ui/src/app.css` : couleurs, verre, rayons, boutons, focus, lumière d'ambiance.
- Accueil : une barre de verre (logo, Projets, Modèles, Apprendre, RGIE, Réglages) à la place de la colonne ; les projets en liste seule, sur une feuille blanche.
- Barre du projet : logo et « Mes projets », le fil des étapes avec sa pastille, les flèches et le bouton d'enregistrement.
- Espace de travail : bibliothèque en verre, travail sur une feuille, fiche en verre posée sur le schéma ; chaque étape sur sa feuille.
- Schéma : la sélection et le dépôt en volt, plus de bleu.

## Deuxième lot (réalisé le même jour)

- Bibliothèque en deux niveaux : un rail de familles, chacune dessinée par son premier symbole (le nom au survol et pour le lecteur d'écran), puis la liste de la famille choisie. La recherche porte sur toutes les familles. Le texte d'aide « Glissez un symbole… » est retiré : le geste se découvre à l'usage.
- Modèles en liste, comme les projets : miniature, nom, description, nombre de circuits et de points, état.
- Apprendre, RGIE et Réglages : la marge de l'en-tête (32 px) et des onglets en bascule.
- Animations corrigées : seul le bouton plein s'enfonce ; plus de ressort au survol d'une ligne ni à l'arrivée de la fiche ; la pastille des étapes ne glisse plus à l'ouverture d'un projet ; plus de trait entre les étapes (retiré à la demande de l'utilisateur).

Décidé par l'utilisateur le 13 novembre 2026 : la fiche ne s'ouvre que pour un élément choisi, posée sur le schéma, comme avant ; elle n'est pas toujours présente. Toujours ouverte avec la bibliothèque, elle ne laissait qu'environ 430 px de schéma sur son écran vertical (1077 px de large).

Écart assumé : le rail de familles est en icônes seules, une exception de plus à « jamais une icône seule » (`docs/04-ux.md`), à valider aux tests utilisateurs.

## Troisième lot (réalisé le même jour)

- À l'étape Installation, la bibliothèque flotte sur le schéma, en verre, et le schéma passe dessous. Tout ce qui cadre la vue tient compte de sa largeur (`libInset` dans `App.svelte`) : « Tout voir », le zoom au bouton, la mise à la vue d'un élément choisi, le défilement près des bords pendant un glisser, les messages centrés. Ouvrir ou replier la bibliothèque recadre. Rien n'est visé quand on glisse au-dessus d'elle.
- La barre d'état court sur toute la largeur, sous la bibliothèque.
- Menus et bulles en verre : menu d'ajout, menu du clic droit, liste des constats, aide, menu d'un projet.

## Reste à faire

- L'étape Plan garde sa colonne « Éléments du plan » à côté du plan, pas dessus.
- Étape Projet réduite aux champs essentiels, le reste du cadre à l'étape Dossier (change un parcours : à analyser d'abord).
- Mouvement sur le schéma (le fil qui se trace à l'ajout) : dépend de ce que le cœur envoie.
- Densité « outil » (texte à 14 px, commandes de 32 px) : non appliquée, voir Alternatives.

## Alternatives écartées

- Accents cobalt ou minium : le premier ressemble aux logiciels du secteur, le second se confond avec le rouge d'erreur.
- Des îles flottantes et un grand titre (première maquette) : pas assez « outil ».
- Passer tout de suite le texte à 14 px et les commandes à 32 px : contraire à `docs/04-ux.md` (15 px, cibles de 40 px, public peu à l'aise) ; reporté tant que l'utilisateur ne le demande pas expressément. La barre du projet a des boutons de 36 px, comme l'en-tête de l'accueil en avait de 32.

## Vérification

Vérifié en local le 13 novembre 2026, sous Windows 11, sur le web (`pnpm ui:dev`, navigateur intégré, 1440 × 900) : accueil, étapes Installation (projet vide, puis un circuit choisi avec sa fiche et le menu d'ajout), Plan et Dossier ; aucune erreur dans la console. `pnpm ui:build` passe.

Non vérifié :

- le desktop à l'écran ;
- l'étape Projet, les pages Modèles, Apprendre, RGIE et Réglages, la liste des circuits, la visite guidée ;
- 1024 px de large, le texte à 150 %, le néerlandais ;
- le contraste mesuré (volt sous encre, texte discret sur papier), le thème à contraste élevé ;
- le coût du flou (`backdrop-filter`), notamment sous Linux (WebKitGTK) : aucun budget de performance n'a été remesuré ;
- les captures du site vitrine, qui montrent l'ancienne interface.

Pas de test automatique : aucun comportement du cœur ne change, et il n'y a pas de banc de test pour l'interface.

## Conséquences

- `ui/AGENTS.md` : la règle de style renvoie à cet ADR.
- La préférence d'appareil `list-view` (liste ou grille) n'est plus lue ; `prefs.ts` la garde, sans effet.
- Les deux cibles partagent le même style.
- Un budget de performance dépassé à cause du flou se règle en rendant le verre opaque, pas en renonçant aux panneaux.
