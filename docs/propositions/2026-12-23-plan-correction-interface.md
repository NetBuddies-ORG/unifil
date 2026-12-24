# Plan de correction de l'interface

Proposition du 23 décembre 2026, après une revue des écrans. Corrigés le même jour, vérifiés sur le web : 1.1 à 1.4, 2.5, 3.1 et 3.4 à 3.8. Retiré : 2.3, contraire à un choix déjà fait. Le reste attend une décision.

- **Revue faite sur** : la version web (`main` à `c3edc3e`), en 1440 × 900 et en partie en 1024 × 768, avec le projet de démonstration et un projet neuf.
- **Pas testé** : l'application desktop, le néerlandais, le texte à 200 %, le glisser-déposer.
- **Références** : principes et règles de `docs/04-ux.md`.

## Vue d'ensemble

| Lot | Contenu | Décision à prendre avant |
| --- | --- | --- |
| 1 | Corriger ce qui trompe ou casse | Non, tout est fait |
| 2 | Aider le débutant | Oui, pour 2.1, 2.2 et 2.4 (2.5 est fait) |
| 3 | Finitions | Oui, pour 3.2 et 3.3 |

Un commit par point, dans l'ordre du tableau. Chaque lot peut s'arrêter là sans gêner le suivant.

## Lot 1 — Ce qui trompe ou casse

### 1.1 (fait) « Voir les points à corriger » n'ouvre pas la liste

- **Constat** : depuis le Dossier, le bouton mène au schéma, liste de vérification fermée.
- **Cause** : `onfix` ne fait que changer d'étape (`ui/src/App.svelte:2606`).
- **Correction** : changer d'étape, puis ouvrir la liste (`findingsOpen = true`). Vérifier que le changement d'étape ne la referme pas.
- **Terminé quand** : un clic sur le bouton montre la liste ouverte, et chaque ligne mène au bon endroit.

### 1.2 (fait) Le compteur rouge est sur la mauvaise étape

- **Constat** : avec un seul circuit, « Installation » affiche 4 erreurs. Les quatre se corrigent à l'étape Projet (adresse, nom, qualité, numéro du dossier).
- **Cause** : `ProjectHeader.svelte` met tout le compte sur `installation`.
- **Correction** : compter par étape. Les constats `missing_*` vont sur Projet, `points_to_place` et `bathroom_board_in_volume` sur Plan, le reste sur Installation. Ce tri existe déjà au clic sur un constat (`ui/src/App.svelte:2765`) : en faire une seule fonction, utilisée aux deux endroits.
- **Trouvé en corrigeant** : « conducteur de protection manquant » (`missing_protective_conductor`) était pris pour un champ du cadre, avec le mauvais conseil et la mauvaise étape. Corrigé et testé (`ui/e2e/findings.test.mjs`).
- **À garder** : aucun compte rouge tant qu'aucun circuit n'existe (décision du 13 novembre 2026).
- **Terminé quand** : la somme des compteurs est égale au total de la barre d'état, et chaque compteur est sur l'étape où l'on corrige.

### 1.3 (fait) Le même disjoncteur a deux libellés

- **Constat** : « 2P » sur le schéma et le dossier, « 1P+N » dans la vue Tableau.
- **Cause** : le schéma écrit toujours « 2P » pour un circuit monophasé (`crates/core-model/src/layout.rs:2049`). La vue Tableau écrit « 1P+N » quand le réseau a un neutre (`ui/src/lib/BoardView.svelte:83`), et le cœur compte alors un seul module (`breaker_modules`, `crates/core-model/src/board_view.rs`).
- **Ce que dit le RGIE** (4.4.4.2, p. 119, cité dans `docs/01-domaine-rgie.md`) : dans un circuit monophasé ou biphasé domestique, la surintensité est détectée sur les deux conducteurs actifs, sauf si un disjoncteur différentiel protège le circuit et coupe les deux.
- **Proposition** : « 2P » partout pour un disjoncteur ordinaire. Un « 1P+N » dont le neutre n'est pas protégé ne suffit que dans l'exception du disjoncteur différentiel.
- **Décision** : « 2P » partout, y compris pour un disjoncteur différentiel (utilisateur, 23 décembre 2026). Largeur retenue : 2 modules (`docs/adr/0035-vue-tableau.md`).
- **Correction** : un seul libellé, calculé par le cœur et repris par le schéma, le dossier et la vue Tableau. Si « 2P » l'emporte, revoir aussi la largeur en modules, donc la place libre annoncée.
- **Terminé quand** : un test du cœur vérifie le même libellé dans les vues, pour les trois réseaux.

### 1.4 (fait) Deux barres de défilement à l'étape Projet

- **Constat** : la page mesure 976 px pour une fenêtre de 900 px, en plus du défilement normal du formulaire.
- **Cause** : le champ de fichier caché du logo (`.hidden-file`, en `position: absolute`) sort de la zone de défilement.
- **Correction** : `position: relative` sur `.scroll` (`ui/src/lib/Project.svelte:211`). Essayé dans le navigateur : la page revient à 900 px.
- **Terminé quand** : une seule barre de défilement, en 1440 × 900 et en 1024 × 768.

## Lot 2 — Aider le débutant

### 2.1 (fait) Un nouveau projet commence par un long formulaire

- **Constat** : « Continuer vers l'installation » est tout en bas, hors de l'écran.
- **Proposition** : garder le bouton toujours visible, au pied de la page.
- **Autre choix, écarté** : ouvrir un nouveau projet directement sur l'étape Installation, et remplir le cadre plus tard.
- **Décision** : bouton toujours visible (porteur, 24 décembre 2026).

### 2.2 (fait) Les points des étapes indiquent la position, pas l'avancement

- **Constat** : sur l'écran Installation, un plan entièrement placé paraît « à faire ».
- **Cause** : `class:done={i < STEPS.indexOf(step)}` (`ui/src/lib/ProjectHeader.svelte:92`).
- **Proposition** : retirer les points et garder seulement les compteurs du point 1.2. C'est le plus simple, et cela ne promet rien de faux.
- **Autre choix, écarté** : un point plein seulement quand l'étape n'a plus rien à corriger.
- **Décision** (porteur, 24 décembre 2026) : pas de point sur écran large ; un point neutre, le même pour toutes, là où les noms sont cachés.

### 2.3 (retiré) « Dupliquer » et « Monter / Descendre » dans la fiche

Erreur de la revue : leur absence est voulue. La fiche retenue le 15 décembre 2026 (piste B, `docs/propositions/2026-12-15-volet-detail.html`) les laisse au glisser-déposer, aux raccourcis et au clic droit. `docs/04-ux.md` décrivait encore l'ancienne fiche : corrigé.

### 2.4 (fait) Un grand schéma s'ouvre illisible

- **Constat** : la démonstration (31 circuits) s'ouvre à 25 %, textes illisibles, et reste coupée à droite.
- **Proposition** : à la première ouverture, partir du compteur à un zoom lisible, la mini-carte montrant le reste. « Tout voir » doit, lui, montrer vraiment tout le schéma.
- **Décision** (porteur, 24 décembre 2026) : ouverture à 75 % sur le compteur ; « Tout voir » n'est plus arrêté à 25 % (`openCamera` et `fitCamera`, `ui/src/lib/camera.ts`).

### 2.5 (fait) « Enregistrer le PDF » se perd dans la barre du Dossier

- **Constat** : dans un projet avec des erreurs, le bouton passe à la 2ᵉ ligne en 1440 px et à la 3ᵉ en 1024 px.
- **Correction** : le fixer en haut à droite et mettre les options sur leur propre ligne (`.bar`, `ui/src/lib/Dossier.svelte:156`).
- **Terminé quand** : le bouton ne bouge pas, de 1024 à 1440 px, avec ou sans erreur.

## Lot 3 — Finitions

| # | Constat | Correction proposée |
| --- | --- | --- |
| 3.1 (fait) | « Calque » est affiché sur le plan, mot exclu par `docs/04-ux.md` | « Voir l'autre niveau », en français et en néerlandais (`plan.ghostFloor.*`) |
| 3.2 (fait) | Les familles de la bibliothèque n'ont que des icônes | Nom court sous l'icône. Touche au rail de `docs/adr/0023-le-fil.md` : décidé et fait le 24 décembre 2026 |
| 3.3 (textes : fait ; boutons : à faire) | Boutons de 30 à 36 px et textes de 13 à 14 px, pour des minimums de 40 et 15 | Agrandir la zone cliquable sans grossir le dessin. Pour les textes : règle changée et appliquée le 24 décembre 2026, 14 px au moins, 12 px pour les petites étiquettes |
| 3.4 (fait) | « Sous-tableau » passe avant « Prise » dans le menu d'un circuit vide | Le mettre en fin de menu |
| 3.5 (fait) | Le menu d'ajout recouvre la fiche et la laisse voir au travers | Pour un circuit, le placer à gauche de son bouton ; fond opaque partout. Pour une dérivation, il reste à droite, pour ne pas cacher la ligne qu'on prolonge |
| 3.6 (fait) | Double point vert dans la barre d'état | En garder un |
| 3.7 | À 200 % sur 1024 px, vu le 24 décembre 2026 : sur le plan, la colonne ouverte laisse si peu de place que la fiche et les boutons de zoom sont coupés ; dans Projets, le titre de la page est coupé | Replier la colonne du plan à cette largeur, comme la bibliothèque du schéma ; laisser passer les boutons de Projets à la ligne |
| 3.7 (fait) | « Chauffe-eau » déborde de son étiquette dans la vue Tableau | Couper aussi au trait d'union (`wrap`, `ui/src/lib/BoardView.svelte:153`) |
| 3.8 (fait) | « 0.1.0· Bêta » : espace manquante sur l'accueil | Ajouter l'espace |
| 3.9 (fait) | « Plus de détails » replie des réglages, alors que `docs/04-ux.md` disait « plus aucun repli » | Choix du 15 décembre 2026 : document mis à jour, écran inchangé |
| 3.10 (fait) | Le rappel « Votre travail n'est gardé que dans ce navigateur » reste affiché en ouvrant la démonstration après un projet, et couvre la barre du haut (vu le 23 décembre 2026) | Retiré à l'ouverture de la démonstration (fait). Au Plan et au Dossier, il se pose en bas, au-dessus du message « Annuler » (fait) |

## Vérification

Après chaque lot :

1. `pnpm check:ui` et `pnpm build:web`, puis `pnpm e2e`.
2. `pnpm test` si le cœur change (point 1.3, au moins).
3. À l'écran, sur le web : démonstration et projet neuf, en 1440 × 900 et 1024 × 768.
4. Une fois en néerlandais et une fois à 200 %, non couverts par cette revue.
5. Sur desktop si possible ; sinon, l'écrire comme non vérifié.

Mettre à jour `docs/04-ux.md` dans le même commit quand un comportement décrit change.

## Décisions attendues

1. ~~**1.3**~~ : « 2P » partout, décidé le 23 décembre 2026.
2. **2.1** : tranché le 24 décembre 2026, bouton toujours visible.
3. **2.2** : tranché le 24 décembre 2026, points retirés, neutres sur écran étroit.
4. **2.4** : tranché le 24 décembre 2026, ouverture à 75 % sur le compteur.
5. **3.2** : tranché le 24 décembre 2026, un nom court sous chaque icône.
6. **3.3** : tranché le 24 décembre 2026 pour les textes, 14 px au moins et 12 px pour les petites étiquettes.
