# ADR 0051 — Contraste élevé au choix de l'appareil, texte jusqu'à 200 % et colonnes qui se replient d'elles-mêmes

- Date : 15 décembre 2026.
- Statut : réalisé et vérifié en local (web, Chrome, macOS) ; desktop compilé et testé, non regardé à l'écran.
- Remplace : rien.
- Complète : [ADR 0005](0005-accueil.md) (réglage « Affichage »), [ADR 0023](0023-le-fil.md) (« Le fil »).

## Contexte

L'audit d'accessibilité du 15 décembre 2026 (`docs/accessibilite/audit-2026-12-15.md`, §5.1, §5.2, §6) relève trois écarts :

- le thème à contraste élevé promis par `docs/04-ux.md` et `docs/02-specification-fonctionnelle.md` n'existe pas ;
- la taille du texte s'arrête à 150 %, sous les 200 % de WCAG 1.4.4 (plafond dans `bridge.ts` pour le web et dans `set_zoom` pour le desktop) ;
- plusieurs contrastes du thème habituel sont sous les seuils AA : bordure des champs et boutons (`--line-strong` `#cdcdc8`, 1,6:1), texte d'exemple des champs (3,8:1), recherche sans bordure (1,1:1), boutons d'ajout au repos (1,9:1).

Questions posées à l'utilisateur le 15 décembre 2026 et ses réponses : corriger aussi le thème habituel (oui) ; renforcer les écrans et les dessins à l'écran, sans toucher au PDF (oui) ; tout doit tenir à 200 % sur un portable de 1366 × 768, les colonnes se repliant si besoin (oui) ; paliers 100, 125, 150, 175, 200 % (oui).

## Décision

**Contraste élevé.**

- Un réglage de l'appareil, dans Réglages › Affichage : « Comme l'ordinateur » (par défaut), « Activé », « Désactivé ». Gardé dans `localStorage` (`unifil-contrast`, `ui/src/lib/prefs.ts`), comme la taille du texte.
- `ui/src/lib/theme.ts` pose `data-contrast="more"` sur `<html>` avant le premier rendu (`main.ts`, pas de script en ligne : CSP), et suit `prefers-contrast: more` du système sans redémarrer.
- Le thème est une surcouche de variables dans `ui/src/app.css` (`:root[data-contrast="more"]`) : le même « Le fil », en plus net. Papier blanc, texte secondaire à 7:1 et plus, filets à 5,6:1, bordures des contrôles à l'encre, verre bordé d'encre, onglet ou choix ouvert entouré d'encre. Le volt fonce (`#0b5cd5`, 6:1 sur blanc) et ce qui s'écrit dessus passe en blanc (`--on-volt`).
- Les dessins à l'écran suivent : traits pâles du schéma, du plan, du tableau et des mini-cartes par des variables (`--faint`, `--ghost`, `--node`, `--mini`, `--mini-faint`), et quelques règles locales `:global([data-contrast="more"])` dans `Plan.svelte` et `BoardView.svelte`.
- Ne changent pas : les symboles (dessinés par le cœur, déjà à l'encre `#1b2330`), les murs (`#5d6878`, 5,6:1), le dossier imprimé et le PDF.
- Couleurs imposées du système (`forced-colors`, mode contraste de Windows) : seulement des bordures et un focus visibles, sans thème dédié.

**Thème habituel corrigé.** `--line-strong` passe à `#84898f` (3,1:1 sur le papier) ; le texte d'exemple prend `--muted` (5,5:1) ; les champs de recherche ont une bordure ; les cases de la liste des circuits ont un trait au repos ; les boutons d'ajout au repos et l'interrupteur oui / non de la fiche prennent `--node` (3,2:1) ; le « + » sur le volt est à l'encre ; l'anneau de la recherche est à l'encre, avec le halo volt.

**Règle pour la suite.** Une couleur pâle ne s'écrit plus en dur : elle passe par une variable de `app.css`, qui a sa valeur en contraste élevé.

**Texte jusqu'à 200 %.**

- Paliers 100, 125, 150, 175 et 200 % (`TEXT_SIZES`). Une ancienne valeur (115, 130 %) prend le palier le plus proche (`nearestTextSize`).
- Le mécanisme ne change pas : zoom natif de la webview sur desktop (`set_zoom`, plafond porté à 2,0, `text_zoom`), zoom CSS sur le web (`bridge.ts`, plafond 2).
- Le zoom CSS du web ne déclenche pas les `@media` sur la largeur : les points de rupture qui doivent suivre le texte agrandi sont des requêtes de conteneur. `#app` est le conteneur `app` (barre du projet, étape Projet, liste des circuits) ; `Plan.svelte` (`.work`), `Learn.svelte` et `Rgie.svelte` (`.page`) ont le leur.
- Sous 820 px de mise en page (200 % sur 1366 px : 683 px), la bibliothèque de l'étape Installation et la colonne « Éléments du plan » se replient d'elles-mêmes, sans changer la préférence gardée ; on les rouvre pour la fois (`libPeek`, `listPeek`).
- Ce qui manquait de place passe à la ligne plutôt que d'être coupé : barres d'état, barre du haut du Plan, état du fichier sous le nom du projet, aide de la liste des circuits, contenu d'un circuit, références de la page RGIE, colonne de l'accueil (qui défile).

## Alternatives écartées

- Un second fichier de style ou un thème sombre : deux systèmes à tenir pour un gain que l'utilisateur n'a pas demandé.
- Un contraste élevé qui suit seulement le système : la webview ne transmet peut-être pas `prefers-contrast` partout (WebView2, WebKitGTK, non vérifié) ; le réglage manuel reste le chemin sûr.
- Garder les paliers 115 et 130 % en plus : six boutons ne tenaient plus sur une ligne à 200 %.
- Réduire les colonnes au lieu de les replier : à 683 px, même réduites, elles ne laissaient presque rien au dessin.

## Vérification

- `node --test ui/e2e/prefs.test.mjs` : paliers, palier le plus proche, choix du contraste gardé et calcul avec la demande du système.
- `cargo test -p unifil-desktop` : `text_grows_up_to_twice_its_size` (plafond 2,0).
- À l'écran, web, Chrome, 1366 × 768, 15 décembre 2026 : à 200 % en contraste élevé, accueil (Projets, Modèles, Corbeille, Apprendre, RGIE, Réglages), Projet, Installation (schéma, liste, tableau, fiche), Plan et Dossier ; un relevé par script ne trouve aucun texte coupé, seulement des zones qui défilent (dessins, tableau). Contraste du texte mesuré par script sur Projet, Installation, Plan et Dossier : aucun texte sous 4,5:1 en contraste élevé ; en thème habituel, les petites icônes de la fiche (3,5:1 depuis).
- Non vérifié : desktop à l'écran (Windows, macOS, Linux) et `prefers-contrast` dans chaque webview ; `forced-colors` ; le néerlandais à 200 %.

## Conséquences

- `docs/04-ux.md` : taille d'interface de 100 à 200 %, contraste élevé réglable. ADR 0005 : réglage « Affichage » à trois rubriques. ADR 0023 : bordures plus marquées et règle des variables.
- Restent hors de ce lot (audit, lot 2 point 7) : textes sous 15 px, cibles sous 24 et 40 px, passage en `rem`, contrôle `axe-core` dans la CI.
- À 200 % sur un écran de 768 px de haut, il reste environ 200 px de hauteur au schéma et au plan : utilisable, mais serré.
