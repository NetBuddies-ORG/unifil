# ADR 0047 — Sur l'accueil sans projet, la planche de l'exemple joue une visite : trois tours, puis plus rien

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local sur la cible web (cœur testé, version web construite et pilotée dans Chrome sans écran, sous macOS). Desktop : ses tests passent, mais l'application n'a pas été lancée et la planche n'y a pas été vue. Le rythme n'a pas été jugé à l'œil sur un écran.
- Remplace : rien. La planche fixe de l'[ADR 0005](0005-accueil.md) (variante 2 de `docs/propositions/2026-12-15-accueil-v3.html`) reste la place de repos.
- Complète : [ADR 0005](0005-accueil.md) (accueil), [ADR 0036](0036-projet-de-demonstration.md) (démonstration), [ADR 0046](0046-plusieurs-projets-sur-le-web.md) (la planche n'existe que sans aucun projet), [ADR 0015](0015-vue-par-ecran.md) (le cœur ne prépare que ce qu'on lui demande).

## Contexte

Le 15 décembre 2026, l'utilisateur a demandé d'animer l'aperçu de l'exemple sur l'accueil : « on se déplace et on montre ce qu'il y a sur le plan », avec un doute : « peut-être trop de mouvement ». La maquette `docs/propositions/2026-12-15-accueil-apercu-anime.html` comparait cinq dosages. Deux bornes venaient du dépôt :

- **Budget « processeur au repos ≈ 0 % »** (`docs/03-architecture.md`) : une boucle sans fin le dépasse, et un budget dépassé bloque la fusion (`AGENTS.md`, règle 3).
- **Règles de mouvement** (`docs/04-ux.md`, « Mouvement ») : aucune animation à l'ouverture d'un écran ; 300 ms au plus ; au survol, rien ou un fondu de 150 ms ; jamais d'animation sur une action lancée au clavier ; seul un moment rare peut être plus marqué.

Réponses de l'utilisateur, le même jour :

- « un mix entre le une fois et la boucle. Disons une répétition de 3× » ;
- le schéma **et** le plan de position ;
- à chaque arrivée sur l'accueil sans projet, sans rien retenir sur l'appareil ;
- les cinq légendes proposées, telles quelles.

Le cœur ne savait dessiner qu'une miniature du schéma (`thumbnail::svg`). Il ne donnait ni miniature du plan, ni l'endroit où regarder.

## Décision

**Quand et combien**

- La visite ne se joue que sur la planche de l'exemple, donc seulement tant qu'aucun projet n'existe (ADR 0046). C'est le « moment rare » de `docs/04-ux.md`.
- À l'arrivée sur l'écran : 700 ms d'attente, puis **trois tours**, puis plus rien ne bouge ni ne tourne : aucune minuterie ne reste.
- Un tour : chaque arrêt dure 3,2 s (1,1 s de déplacement, 2,1 s de pause), puis retour à la place de repos. Avec cinq arrêts, les trois tours finissent environ 56 s après le chargement.
- Après les trois tours, survoler la planche ou la ligne « Ouvrir l'exemple » pendant 250 ms joue un tour ; il s'arrête dès que la souris s'en va.
- Rien ne se joue : si le système demande de limiter les animations (`prefers-reduced-motion`) ; sur un focus au clavier ; dans un onglet caché (la visite s'arrête et ne reprend pas seule) ; au toucher (seule la souris « survole »).

**Ce qu'on voit**

- Les arrêts, dans l'ordre, avec leur légende : `supply` « L'arrivée, le compteur, la terre », `breakers` « Un disjoncteur par circuit », `points` « Les appareils de chaque circuit », puis sur le plan `floor` « Le plan du rez-de-chaussée » et `labels` « Chaque point, avec son repère ». Un arrêt sans rien à montrer est omis ; sans plan, la visite a trois arrêts.
- La légende prend, le temps de l'arrêt, la place du sous-titre de la barre de verre (« 2/5 Un disjoncteur par circuit »), par un fondu de 150 ms. Rien ne s'ajoute à l'écran. Le lecteur d'écran garde le sous-titre : la visite est une décoration, cachée de lui.
- Seuls `transform` et `opacity` sont animés : chaque dessin est posé à la taille de son plus fort zoom (1,5 px par unité pour le schéma, 2,5 pour le plan), puis déplacé et réduit.

**Pouvoir l'arrêter (WCAG 2.2.2)**

- Tant que la visite joue d'elle-même, un bouton de pause est dans le coin de la planche : un disque de 28 px, zone cliquable de 40 px, nommé « Mettre l'aperçu en pause » puis « Reprendre l'aperçu ». La pause fige la vue sur l'arrêt en cours ; la reprise passe à l'arrêt suivant.
- Un tour lancé par le survol n'a pas de bouton : il est demandé par un geste et s'arrête avec lui.

**Contrat du cœur** (`crates/core-model/src/thumbnail.rs`, `engine.rs`)

- `Request::Preview { template }` répond `Reply.preview` et aucune vue. Elle ne change ni le document, ni l'historique, ni `dirty`. Avec `template`, elle dessine ce modèle sans l'ouvrir.
- `Preview { diagram, plan, stops }` : deux images SVG autonomes avec leur taille, et les arrêts `{ on, key, x, y, w, h }` dans les unités de leur image.
- Les arrêts se calculent depuis la mise en page (`Scene` de la première feuille, éléments du plan), jamais à la main pour un document.
- `thumbnail::plan` dessine le premier niveau qui porte quelque chose, par le même code que la feuille du dossier (`dossier::plan_drawing`), recadré sur le dessin.
- Une image ne contient aucun texte saisi (noms de pièces, nom du tableau, titre) : seulement les repères calculés. Elle s'affiche dans un `<img>`, jamais comme HTML (`AGENTS.md`, « Sécurité »).
- Passerelle : `examplePreview()` donne la démonstration sur le web (second moteur, aussitôt libéré) et le modèle `example` sur desktop. Avant ce changement, la planche du desktop restait sans dessin : elle cherchait sa miniature dans la liste des modèles, où l'exemple ne figure pas (lu dans le code et confirmé en interrogeant le cœur, pas vu à l'écran).

## Modification du 26 décembre 2026 : la planche en grand

Maquette du lot 2, validée par l'utilisateur le 24 décembre 2026. Elle montrait un défilement sans fin ; il a choisi de garder les trois tours puis l'arrêt, avec le bouton de pause (26 décembre 2026).

- La planche prend toute la hauteur, à droite des trois façons de commencer. Sa barre porte « Visite guidée » à côté de « Ouvrir l'exemple ».
- La ligne « Ouvrir l'exemple » de la liste n'existe plus : le survol ne joue un tour que sur la planche.
- Pas vérifié : le desktop à l'écran, Firefox et Safari.

## Alternatives écartées

- **En boucle** : animation permanente, hors budget « processeur au repos ».
- **Une seule fois** : l'utilisateur a voulu plus ; qui regarde ailleurs pendant le premier tour, une vingtaine de secondes, ne voit rien.
- **Au survol seulement** (recommandée par la maquette, aucune règle à amender) : ne se voit qu'à la souris, et pas du tout si on ne survole pas. L'utilisateur a préféré trois tours.
- **Un bouton « Arrêter l'aperçu » en toutes lettres**, qui rendait la planche à sa place de repos : codé d'abord, puis remplacé le même jour par le bouton de pause, plus discret, et qui laisse reprendre.
- **Retenir sur l'appareil que la visite a été vue** : l'utilisateur a choisi « à chaque arrivée » ; la planche disparaît de toute façon au premier projet.
- **Des arrêts écrits dans l'interface** : ils ne vaudraient que pour un document ; l'exemple du web et celui du desktop ne sont pas le même.
- **La feuille du dossier comme image du plan** : elle porte les noms de pièces, donc du texte saisi.

## Vérification

En local, sous macOS, le 15 décembre 2026.

- **Cœur.** Sur l'état final, à 15 h 24 : `pnpm test`, 310 tests verts ; `ui/src/lib/core.gen.ts` en ressort identique à l'octet. À 14 h 45, sur le même cœur : Clippy sur tout l'espace de travail (desktop compris) et `pnpm perf:budget` verts. `cargo fmt --check` relève deux écarts dans `layout.rs`, modifié le même jour pour un autre sujet (ADR 0045) et que ce changement ne touche pas : le contrôle de format de la CI échouera tant qu'ils restent.
- **Dossier inchangé.** Feuilles et PDF identiques à l'octet avant et après la réutilisation de `plan_drawing`, pour la démonstration et pour l'exemple, avec et sans l'éclairage à part.
- **Interface, cible web.** Sources de 14 h 40, construites hors du dépôt, pilotées dans Chrome sans écran à 1280 px ; rejoué à 15 h 21 sur ces mêmes sources, 37 vérifications passent :
  - quinze légendes en trois tours identiques, fin environ 56 s après le chargement, puis en 5 s aucun script, aucun calcul de style, aucune mise en page ;
  - la pause (clic réel, y compris dans la marge de 40 px, et touche Entrée) fige la vue, la reprise repart, le clic n'ouvre pas l'exemple ; en pause, rien ne tourne en 8 s ;
  - un tour au survol, arrêté quand la souris sort ; rien avec « limiter les animations » ; rien au focus du clavier ; rien ne déborde à 760 px ;
  - aucune erreur de console, aucune requête hors de la page ;
  - le cadrage des cinq arrêts regardé sur capture, pour la démonstration : chacun montre ce que dit sa légende ;
  - dans l'accueil à plusieurs projets (ADR 0046) : le menu « ⋯ » d'un projet au clavier (Entrée, ↓, Début, Fin, Échap, focus rendu au bouton), et les flèches et les lettres prises seulement dans la liste et sa recherche.
- `pnpm check:ui` : aucune erreur, aucun avertissement, à 14 h 43, sur les sources de 14 h 40.
- `pnpm build:web`, puis `pnpm e2e` : parcours vert à 15 h 23 ; il met la visite en pause, puis la reprend (`ui/e2e/journey.mjs`).
- **Desktop.** `cargo test -p unifil-desktop` : 16 tests verts à 15 h 20. L'application n'a pas été lancée.
- **Non vérifié.** La planche dans la fenêtre desktop : avec le modèle `example`, elle n'a été vue que par ses images rendues à part. Le rythme et la fluidité sur un vrai écran. La revue au ralenti demandée par `docs/04-ux.md`. Les légendes en néerlandais : mêmes clés qu'en français (contrôlé par la construction), mais ni relues par un locuteur, ni vues à l'écran.

## Conséquences

- **`docs/04-ux.md`.** La visite déroge à trois lignes du tableau « Mouvement » : « Chargement » (elle part à l'ouverture de l'écran), « Durée » (1,1 s par déplacement) et « Selon la fréquence » (un tour au survol). L'exception y est écrite, ligne « Planche de l'exemple ». Reste à ajuster : la ligne « Glisser-déposer », écrite le même jour pour un autre sujet, se dit encore « seule exception » à « Selon la fréquence ».
- **La démonstration ne s'ouvre plus dès qu'un projet existe (web).** En préparant ce changement, la ligne « Projet de démonstration » en tête de la liste du web, son menu « Retirer de la liste » et la préférence `demo-hidden` ont été retirés ; la liste à plusieurs projets (ADR 0046) a été faite ensuite, sans elle. « Ouvrir l'exemple » et la planche n'existent que sans aucun projet. C'est contraire à l'[ADR 0036](0036-projet-de-demonstration.md) (demande du porteur, 13 décembre 2026) et ce n'était pas voulu : question ouverte, notée dans l'ADR 0036. Le code retiré est dans le dernier commit (`ui/src/lib/home/Projects.svelte`, `ui/src/lib/prefs.ts`, clés `demo.sub`, `demo.badge`, `demo.hide`, `demo.show`).
- **Contrat.** `Preview`, `PreviewDrawing` et `PreviewStop` sont dans `ui/src/lib/core.gen.ts`. La passerelle perd `demoThumbnail` et `thumbnail`, remplacées par `examplePreview` et `preview`.
- **Touche Espace.** Le bouton de pause répond à la souris et à Entrée, pas à Espace : le raccourci « main » d'`App.svelte` (`if (e.code === 'Space') { spaceHeld = true; e.preventDefault(); }`) arrête la touche sur toute la fenêtre, pour tous les boutons (`docs/accessibilite/audit-2026-12-15.md`, 4.1). Non corrigé ici.
- **Réglage possible.** L'arrêt `points` est un rectangle large et bas : le dessin occupe la moitié haute de la planche. À juger à l'écran avant d'y toucher (`thumbnail::preview`).
- **Avec la visite, le même jour.** Survoler la ligne « Ouvrir l'exemple » encadre la planche, et inversement. Le bouton de la planche se nomme par son texte et se décrit par ceux de la barre de verre. Une ligne invite à remplir « Mes informations » tant qu'elles sont vides. Le menu « ⋯ » d'un projet se parcourt au clavier (`ui/src/lib/menu.ts`), et les flèches et les lettres ne sont prises que dans la liste et sa recherche.
- **Retiré.** « Le projet du navigateur sur la planche, avec Reprendre », retenu et codé en début d'après-midi, a été remplacé le même jour par l'ADR 0046. Il en reste `CoreBridge.preview()` (`ui/src/lib/bridge.ts`), les dessins du projet ouvert : plus rien ne l'appelle. À retirer, ou à garder si une carte de projet doit montrer plus que sa miniature.
