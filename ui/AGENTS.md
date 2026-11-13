# AGENTS.md — Interface (`ui/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/04-ux.md](../docs/04-ux.md). Ce guide complète la racine pour ce dossier.

## Stack

- Svelte 5.57 (runes : `$state`, `$derived`, `$props`, `$effect`), TypeScript 7, Vite 8, `@sveltejs/vite-plugin-svelte` 7.
- `@tauri-apps/api` 2.12, utilisé uniquement dans `src/lib/bridge.ts`.
- Police Inter (`@fontsource-variable/inter`, sous-ensemble latin déclaré dans `src/app.css`), livrée avec l'application.
- Node 24, pnpm 11.

## Frontières

- `src/lib/bridge.ts` : seul endroit où desktop et web diffèrent, et seul fichier qui parle au cœur (`invoke` côté Tauri, module WebAssembly et stockage du navigateur côté web). Il porte aussi le fichier `.unifil` : démarrer, nouveau, ouvrir, enregistrer, enregistrer une copie ou télécharger (`docs/adr/0003-fichier-unifil.md`), et les modèles personnels (dossier de configuration sur desktop, `localStorage` `unifil-templates` sur le web ; `docs/adr/0007-modeles-personnels.md`).
- Enregistrement automatique (desktop) : `App.svelte` demande l'écriture 400 ms après chaque réponse `dirty` ; aucune question « enregistrer ? » (`docs/04-ux.md`). Une écriture qui échoue laisse une copie de secours, proposée par un bandeau de l'accueil (`resumeRecovery`, `discardRecovery`, `docs/adr/0021-copie-de-secours.md`).
- Document du web (`docs/adr/0021-copie-de-secours.md`) : dans IndexedDB (`unifil-web`, magasin `document`), écrit après chaque modification sans être attendu, les écritures à la file ; `localStorage` seulement si IndexedDB refuse, et un document trouvé là est le plus récent. Si le navigateur ne garde plus rien, `onKept` le dit et la barre du projet l'affiche.
- `src/lib/types.ts` : miroir des types du cœur (`Command`, `View`, `Scene`).
- `src/lib/i18n.ts` : tous les textes en français, qui fait foi ; `src/lib/i18n-nl.ts` : le néerlandais, mêmes clés et mêmes paramètres (`ui/scripts/check-i18n.mjs`, lancé par `pnpm build:web`). La langue choisie vient de `src/lib/locale.svelte.ts` (préférence de l'appareil, devinée au premier lancement) ; `t()` la lit, donc l'écran suit un changement de langue sans redémarrer. `dictionary()` (textes de la langue choisie) est envoyé au cœur au démarrage et à chaque changement de langue, pour le dossier imprimé.
- Tout texte ajouté en français s'ajoute aussi en néerlandais, avec le vocabulaire du glossaire (`docs/01-domaine-rgie.md`, §10) ; sinon la construction échoue.
- `src/lib/symbols.svelte.ts` : retrouve par nom les dessins des symboles reçus du cœur (`View.symbols`). Aucun dessin ici : un symbole se dessine dans `crates/core-model/src/symbols.rs`.
- `src/lib/Dossier.svelte` : dessine les feuilles composées par le cœur (`View.sheets`, envoyées seulement sur l'écran Dossier, `docs/adr/0015-vue-par-ecran.md`), sans rien calculer ; « Enregistrer le PDF » demande le PDF au cœur par la passerelle.
- `src/App.svelte` : écran d'accueil puis étapes Projet, Installation, Plan, Dossier ; glisser-déposer, visite guidée (`src/lib/Tour.svelte`), rappel de téléchargement (web). Composants dans `src/lib/*.svelte`.
- `src/lib/Home.svelte` : l'accueil, une barre latérale fine et la section choisie, dans `src/lib/home/` (`Projects`, `Templates`, `Learn`, `Rgie`, `Settings`) ; tout ce qui ouvre ou crée un projet passe par `HomeActions`, fourni par `App.svelte` (`docs/adr/0005-accueil.md`).
- `src/lib/Unifilaire.svelte` : dessine la `Scene` (écran et feuilles du dossier). `src/lib/AddSlots.svelte` : à l'écran seulement, les boutons d'ajout posés par-dessus aux points `Scene.plus`, à taille fixe ; leur position suit la vue (`cam`), jamais recalculée.
- `src/lib/CircuitTable.svelte` : la vue « Liste des circuits » de l'étape Installation. Elle affiche `View.rows` (les lignes de la liste imprimée, qui portent `circuit`, `board` et `holder`) et envoie une commande par case modifiée ; les valeurs proposées et les titres de groupe viennent de `App.svelte`, pour ne pas les écrire deux fois.
- `src/lib/Plan.svelte` : l'étape « Plan » (`docs/adr/0009-plan-de-position.md`). Elle dessine le niveau affiché, seul dans `View.plans` (onglets de niveaux, `docs/adr/0014-niveaux-du-plan.md` ; le niveau affiché est un état de l'écran, annoncé au cœur avec l'écran, `docs/adr/0015-vue-par-ecran.md` ; le plan se retrouve par `floor`, jamais `plans[0]` en dur) : murs avec leur mesure, noms de pièces, symboles, repères, liste « À placer », section « Ajouter un point » (un point neuf posé au bout du circuit choisi par `add_point_on_plan` ; son collage au mur vient de `PlanScene.kind_mounts`). Mise en page alignée sur l'étape Installation (`docs/04-ux.md`, « Écran Plan ») : colonne « Éléments du plan » à gauche, aux sections et lignes de la bibliothèque (À placer, Murs et pièces, Portes et fenêtres) ; « Sélectionner » est l'état par défaut, sans bouton ; les niveaux en bascule dans la seule barre du haut. Murs, ouvertures et escaliers en gris `#5d6878`, comme sur la feuille du dossier ; un mur se dessine à son `thickness_cm` et un symbole collé à `thickness_cm / 2 + offset_cm` de son axe (`docs/adr/0019-murs-exterieurs-et-cloisons.md`). Les dessins des outils sont écrits en SVG dans le composant, jamais par `{@html}` ; ceux des meubles viennent du cœur (`PlanScene.furniture_choices`, `furniture`, `docs/adr/0017-meubles-escaliers-et-sens-des-portes.md`). Elle ne garde que la vue, le niveau affiché et le geste en cours ; chaque geste terminé envoie une commande. Coordonnées en centimètres ; l'aimantation (coins, horizontale et verticale, grille de 10 cm ; symbole mural collé au mur proche, ouverture posée sur le mur proche, `docs/adr/0013-ouvertures-et-symboles-au-mur.md`) est le seul calcul fait ici. Les traits d'une porte, d'une fenêtre ou d'un escalier, et la place d'un repère, viennent du cœur.
- Sélection croisée (`docs/04-ux.md`, « Écran Plan ») : l'élément choisi (`selected`, un `Target`) est tenu par `App.svelte` pour les deux étapes. `Plan.svelte` le reçoit et le change par `onselect`. Elle garde à part le symbole choisi (`sel`), qui peut aussi être un mur, une pièce, etc. Choisir un symbole envoie son point ou son tableau, et choisir autre chose rend `null`. Les correspondances entre un symbole posé (`Placed`) et un `Target` sont dans `src/lib/cross.ts`, un interrupteur menant à sa lampe. Pour aller vers le plan, passer par `openStep` : il fixe le niveau à ouvrir avant le changement d'étape, pour qu'une seule requête `show` parte. Choisir n'est jamais une commande.
- Fond de plan (`docs/adr/0018-fond-de-plan.md`) : `src/lib/picture.ts` réduit l'image (2 500 px, JPEG) avant de l'envoyer au cœur (`op: 'background'`) ; `Plan.svelte` demande l'image une fois par sa clé (`op: 'picture'`) et l'affiche par l'attribut `href` d'un `<image>` SVG, jamais par `{@html}`. Sur le web, `bridge.ts` garde les images dans IndexedDB (`unifil-web`, magasin `pictures`), à côté du document.
- `src/lib/prefs.ts` : préférences de confort propres à l'appareil (taille du texte, vue de la liste, tri, bibliothèque repliée, symboles récents), dans `localStorage`. Le profil « Mes informations » passe par la passerelle.
- Modèles personnels : enregistrés depuis l'étape Projet (`Project.svelte`), listés, renommés et supprimés dans `home/Templates.svelte`. Leur nom est un texte saisi, affiché comme texte. Leur carte dit qu'ils ne sont pas relus par Unifil et montre les constats des règles.
- Licence (desktop, `docs/adr/0008-licence.md`) : « Ma licence », un onglet de `home/Settings.svelte` (onglets « Mes informations | Affichage | Ma licence | À propos », `docs/adr/0005-accueil.md`) ; `Home.svelte` l'ouvre directement quand l'accueil est appelé avec `start: 'licence'` (« Saisir ma licence » à l'étape Dossier). L'interface transmet la clé collée (`bridge.setLicence`) et affiche l'état renvoyé ; elle ne vérifie rien et ne choisit jamais l'offre, puis redemande la vue (`HomeActions.offerChanged`). L'offre affichée vient de `View.entitlements` ; le titulaire s'affiche comme texte.
- Miniatures de schéma : SVG venus du cœur, affichés en `<img src="data:…">`, jamais par `{@html}`.
- `src/lib/core-wasm/` : généré par `pnpm wasm`, ignoré par git, jamais modifié à la main.

## Règles

- L'interface ne modifie jamais le document : elle envoie une commande par la passerelle et affiche la vue renvoyée.
- La vue reçue du cœur se garde en `$state.raw` et se remplace en entier, jamais modifiée sur place. Un `$state` profond l'enveloppait de proxies à chaque réponse et doublait le temps d'un clic (`docs/performance/rapport-2026-11-12.md`, § 12). Une donnée dérivée de la vue se calcule par `$derived`, pas en la recopiant dans un `$state`.
- Toute réponse du cœur passe par `keep()` (`App.svelte`) avant d'entrer dans `view` : la scène et les pages reprennent les objets de la réponse précédente là où rien n'a changé (`src/lib/share.ts`), pour que Svelte ne réévalue que ce qui a changé (rapport de performance, § 13). Ne pas l'étendre au document : la comparaison coûterait plus qu'elle ne rapporte.
- Aucun texte en dur : passer par `t(clé, paramètres)`. Les codes du cœur se traduisent ici (`finding.*`, `kind.*`, `laying.*`).
- Aucune position recalculée : le schéma se dessine à partir de la `Scene` du cœur.
- `{@html …}` uniquement pour les dessins de symboles venus du cœur (`View.symbols`), choisis par une clé du catalogue ; jamais pour un texte saisi par l'utilisateur ou lu dans un document. Les textes des feuilles du dossier s'écrivent comme texte, jamais comme HTML.
- Aucun appel réseau (`fetch`, WebSocket, ressource d'un autre site) : la politique de sécurité de contenu les refuse (`vite.config.ts` pour le site construit, `src-tauri/tauri.conf.json` pour le desktop ; `docs/adr/0006-sans-reseau.md`). Toute ressource est livrée avec l'application ; pas de script en ligne dans `index.html`.
- Style sobre : blanc, texte noir, bleu pour l'information (`docs/04-ux.md`).
- Système visuel de toute l'application (`src/app.css`, `docs/adr/0005-accueil.md`) : variables `--font`, `--line`, `--radius`, `--bar` ; espacements multiples de 4 px ; filets de 1 px ; rayon de 6 px ; pas d'ombre décorative, pas de pastille colorée (un état = un point et un texte) ; classe `.topbar` pour l'en-tête d'une page.

## Commandes

Depuis la racine :

```bash
pnpm dev:web         # reconstruit le cœur en WebAssembly puis lance Vite sur http://localhost:5173
pnpm build:web       # site statique dans ui/dist
```

## Écran annoncé au cœur

- `App.svelte` annonce l'écran affiché au cœur (`op: 'show'`) depuis un seul `$effect` sur (`screen`, `step`), après `init`, par `bridge.send` (pas `send()`, ce n'est pas une modification). Ne pas ajouter d'autre envoi : un nouvel écran qui lit `sheets`, `pages` ou `plans` s'ajoute à `Screen` dans le cœur et à la variante `show` de `types.ts` (`docs/adr/0015-vue-par-ecran.md`).

## Pièges connus

- **Erreurs « reading 'hits' » ou « reading 'map' » dans la console** : relancer `pnpm wasm` après tout changement de `View` ou `Scene` dans le cœur. Sinon l'interface rechargée à chaud lit un module WebAssembly périmé (vu sur l'étape Installation, 10 novembre 2026).
- **Le projet du navigateur écrasé au démarrage (web)** : `bridge.ts` ne réécrit le document gardé (IndexedDB, ou `localStorage` en repli) qu'après une requête qui change le document (`apply`, `undo`, `redo`, `new`, `import`), et `App.svelte` appelle `init` avant toute autre requête. Sinon une requête du démarrage (les traductions) enregistrait le document vide avant la reprise et effaçait le travail gardé (vu à l'écran d'accueil, 11 novembre 2026).
- **Les repères clignotent au survol** : un bouton posé par-dessus le schéma (`AddSlots.svelte`) rend survolée sa propre branche (`data-branch`, `onhover`), un seul libellé « Ajouter » s'ouvre à la fois (`openSlot`), il passe au-dessus des boutons voisins, et celui d'une branche vide ne s'ouvre de lui-même que s'il ne couvre rien (`labelFits`). Sinon, passer de la branche au repère fait quitter la branche, le repère disparaît puis revient ; garder simplement l'ancienne branche laisse deux libellés ouverts ; et les libellés de branches vides voisines se recouvrent (vu sur l'étape Installation, 11 novembre 2026).
- **Une règle CSS l'emporte sur un attribut SVG** : pour déroger à `.sy { stroke-linecap: round }`, écrire `style="stroke-linecap:butt"` sur l'élément, pas l'attribut `stroke-linecap`. Sinon le trait garde ses bouts ronds (vu sur le dessin des prises, 10 novembre 2026).
