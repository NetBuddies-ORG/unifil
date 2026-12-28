# Plan d'action

Proposition du 24 décembre 2026. Les sujets sont choisis par le porteur ; l'ordre et les recommandations restent à valider. Fait le 24 décembre 2026 : A2 (le nom, gardé), A3 (la touche Espace) et B1 (les notices de licences).

## Vue d'ensemble

Taille : **S** une retouche, **M** un lot, **L** plusieurs lots.

| Étape | Sujet | Taille | Attend |
| --- | --- | --- | --- |
| **A. Débloquer** | A1. PR n° 1 | S | Une relecture approuvée |
| | A2. Nom du produit (fait) | S | Gardé, [ADR 0055](../adr/0055-nom-unifil.md) |
| | A3. Touche Espace (fait) | S | Rien |
| **B. Première distribution** | B1. Notices de licences (fait) | M | Rien |
| | B2. Cinq choix d'interface (fait) | M | Rien |
| | B3. Nouvelle release | M | A2, A3, B1, décision Q7 |
| | B4. Site vitrine | S | A2, B3, décision Q8 |
| **C. Dossier** | C1. Saut de page manuel | M | Rien |
| | C2. Version automatique | M | Décision Q9 |
| | C3. Signature | M | Décision Q10 |
| | C4. PDF/A | L | De préférence après C1 à C3 |
| **D. Confort et essai** | D1. Réglages rapides | M | Rien |
| | D2. Mode essai | S pour le montrer, L pour la suite | Décision Q11 |
| | D3. Plan au clavier | L | Décision Q12 |
| **E. Élargir** | E1. Allemand | L | Textes stables, un relecteur |
| | E2. Domotique | L | Décision Q13 |

**Pourquoi cet ordre :**

- **Le nom d'abord** (fait). Il est dans l'extension, les installeurs, le site et l'adresse web.
- **La release avant les grosses fonctions.** De vrais utilisateurs diront ce qui compte.
- **L'allemand vers la fin.** Chaque écran ajouté ensuite serait à traduire de nouveau.

## Décisions à prendre

Une par une, dans l'ordre. Q1 est tranchée ; A1 n'attend aucune décision.

| # | Question | Recommandation |
| --- | --- | --- |
| **Q1** | ~~Garder « Unifil » ou changer ?~~ | Tranché le 24 décembre 2026 : gardé ([ADR 0055](../adr/0055-nom-unifil.md)) |
| **Q2** | ~~Départ d'un nouveau projet~~ | Tranché et fait le 24 décembre 2026 : l'étape Projet reste, avec « Continuer » toujours visible en bas |
| **Q3** | ~~Points des étapes~~ | Tranché et fait le 24 décembre 2026 : retirés ; un point neutre, le même pour toutes, là où les noms sont cachés |
| **Q4** | ~~Zoom d'un grand schéma~~ | Tranché et fait le 24 décembre 2026 : ouverture à 75 %, près du compteur ; « Tout voir » montre tout |
| **Q5** | ~~Noms dans la bibliothèque~~ | Tranché et fait le 24 décembre 2026 : un nom court sous chaque icône |
| **Q6** | ~~Taille des textes~~ | Tranché et fait le 24 décembre 2026 : 14 px au moins, 12 px pour les petites étiquettes, rien d'imposé dans les dessins ; un test tient la règle |
| **Q7** | Signer les installeurs ? | Première bêta non signée, avec l'avertissement expliqué ; signature décidée ensuite dans un ADR |
| **Q8** | Adresse du site vitrine | À choisir par le porteur avant la mise en ligne |
| **Q9** | Que fait la version automatique ? | Date et heure de la dernière modification, comme dans la maquette ; en option, la saisie manuelle reste |
| **Q10** | Signature dessinée, image importée, ou les deux ? | Dessinée d'abord, pour le responsable des travaux seulement |
| **Q11** | Quand montrer le mode essai ? | Après les vérifications de la partie D2 ci-dessous |
| **Q12** | Plan au clavier : sur le dessin ou par la liste ? | Par la liste de gauche et la fiche, puis les flèches sur le dessin |
| **Q13** | Jusqu'où va la domotique ? | Dessiner les unités de commande du RGIE ; ni adresses de bus, ni programmation |

## A. Débloquer

### A1. PR n° 1

[NetBuddies-ORG/unifil#1](https://github.com/NetBuddies-ORG/unifil/pull/1) ajoute la politique de sécurité, le guide de contribution, les modèles d'issue et Dependabot.

- **État vérifié** : contrôles verts, pas de conflit. GitHub bloque la fusion tant qu'une relecture n'est pas approuvée. Le signalement privé de failles, cité par `SECURITY.md`, est déjà activé.
- **À faire** : relire, faire approuver, fusionner (porteur).
- **À savoir** : la fusion pousse sur `main`, donc remet la version web en ligne. Dependabot ouvrira ensuite des PR chaque lundi ; celles qui changent une dépendance livrée échoueront tant que `pnpm notices` n'a pas été relancé sur leur branche (B1).
- **Terminé quand** : la PR est fusionnée et la CI de `main` est verte.

### A2. Nom du produit (fait)

- **Décision** : le nom « Unifil » et l'extension `.unifil` sont gardés ([ADR 0055](../adr/0055-nom-unifil.md)). La question 1 de la [feuille de route](../05-roadmap.md) est fermée.
- **Reste au porteur** : confirmer à qui sont `unifil.be` et `unifil.fr`.
- **À ne pas oublier** : sur le web, les projets sont liés à l'adresse exacte du site. Garder `app-unifil.alexianmoins.be`, ou prévoir un passage pour les récupérer.

### A3. Touche Espace (fait)

- **Corrigé** : un bouton atteint au clavier garde Espace et Entrée, partout dans l'application. Au plan, il garde aussi Suppr, R et les flèches. « Passer la visite » répond à Entrée.
- **Inchangé** : après un clic à la souris sur un bouton, Espace déplace toujours la vue.
- **Vérifié** : parcours web (deux contrôles ajoutés) avec Edge sous Windows ; la visite à l'écran. **Non vérifié** : la fenêtre desktop, Firefox et Safari.

## B. Première distribution

### B1. Notices de licences (fait)

- **Livré** : la liste complète, avec les textes, s'ouvre depuis « À propos » sur les deux cibles ; `licences.txt` accompagne la version construite. « À propos » dit aussi la limite de responsabilité et la vie privée, en français et en néerlandais.
- **Contrôle** : `pnpm build:web`, donc la CI, échoue si la liste est périmée ou si une licence n'est pas admise. Le workflow n'a pas changé. Après un changement de dépendance : `pnpm notices`.
- **Vérifié** : parcours web avec Edge, écran à 1024 × 768 et à 200 % en contraste élevé. **Non vérifié** : la fenêtre desktop ; le contrôle sous Linux et macOS.
- **Reste avant B3** : les bibliothèques système qu'un AppImage peut embarquer ([application.md](../legals/application.md), section 5).

### B2. Cinq choix d'interface (fait le 24 décembre 2026)

Constats et pistes dans le [plan de correction](2026-12-23-plan-correction-interface.md) : 2.1, 2.2, 2.4, 3.2 et 3.3.

- **Ordre** : Q2 et Q3, puis Q4, puis Q5, puis Q6. La taille des textes touche presque tous les écrans.
- **Un commit par choix**, avec `docs/04-ux.md` à jour.
- **Terminé quand** : chaque choix est vérifié en 1440 × 900 et 1024 × 768, en néerlandais et à 200 %.
- **Vu en vérifiant, non corrigé** : à 200 % sur 1024 px, défauts déjà présents avant ces choix ([plan de correction](2026-12-23-plan-correction-interface.md), 3.7).

### B3. Nouvelle release

- **État vérifié** : le tag `v0.1.0` existe, sa release est un brouillon du 15 décembre 2026, en retard de 15 commits. Les installeurs Windows, macOS et Linux se construisent, sans signature.
- **À trancher avant** : l'identifiant `be.unifil.app`. Tauri déconseille la fin en `.app` sur macOS, et en changer après la distribution déplacerait les réglages des utilisateurs.
- **Numéro proposé** : `0.2.0`, sans réutiliser le tag `v0.1.0`.

1. Aligner le numéro dans `src-tauri/tauri.conf.json`, `package.json`, `ui/package.json` et `Cargo.toml`.
2. Écrire les notes de version, avec l'avertissement sur les installeurs non signés.
3. Lancer le workflow à la main : il construit sans publier.
4. Essayer les installeurs sur Windows, macOS et un vrai PC Linux : installer, créer, enregistrer, rouvrir, exporter le PDF, l'imprimer.
5. Pousser le tag, relire le brouillon, puis publier (porteur).
6. Supprimer l'ancien brouillon `0.1.0` (porteur).

- **Signature (Q7)** : Windows demande un certificat, macOS un compte développeur Apple. Coûts et conditions à vérifier avant de décider.
- **Terminé quand** : la release est publique et l'essai de l'étape 4 est noté, système par système.

### B4. Site vitrine

- **État** : construit en local ; la doc le dit non publié. Éditeur, hébergeur, contact et adresse de la version web sont remplis. [deploy/README.md](../../deploy/README.md) décrit un serveur (VPS), alors que la version web est sur Cloudflare Pages : choisir une seule voie.
- **À faire** : refaire les captures, adapter les liens de téléchargement à la nouvelle release, relire les [mentions légales](../legals/site-vitrine.md).
- **Contrôles** : `node site/build.mjs --strict`, puis `pnpm site:check`. Y ajouter Firefox, Safari et un vrai téléphone, jamais essayés.
- **Terminé quand** : le porteur a mis le site en ligne et les liens de téléchargement marchent.

## C. Dossier

Tout passe par des commandes du cœur, annulables et testées. C1 à C3 ajoutent des données au fichier : si possible, un seul changement de format pour les trois. Un ancien projet doit s'ouvrir et donner le même PDF.

### C1. Saut de page manuel

- **Comportement proposé**, repris de la maquette : un circuit marqué « nouvelle feuille » commence toujours une feuille. La coupure se voit sur le schéma.
- **Limite** : un saut manuel s'ajoute aux coupures automatiques. Il ne force jamais un contenu trop large sur une feuille.
- **Terminé quand** : l'aperçu et le PDF coupent au même endroit, en A4 et en A3.

### C2. Version automatique

- **État vérifié** : le cadre a déjà un numéro de version et une date, saisis à la main. Le RGIE impose les deux.
- **À préciser dans Q9** : la version ne change que si le projet change. Ouvrir ou réexporter ne doit rien modifier.
- **Terminé quand** : deux exports sans modification portent la même version.

### C3. Signature

- **Règle** (3.1.2.1 a, p. 61) : signent le responsable des travaux et l'organisme agréé. Pas le propriétaire.
- **Proposition** : signature du responsable à la souris ou au doigt, imprimée avec sa date. La case de l'organisme reste vide.
- **À prévoir** : une signature est une donnée personnelle. Elle ne passe ni dans un modèle, ni dans l'échange avec une IA, ni dans une copie pour un autre client.
- **À décider** : si le projet change après signature, la retirer ou avertir. Recommandation : avertir et demander de signer à nouveau.
- **À dire à l'écran** : c'est l'image d'une signature, pas une signature électronique qualifiée.
- **Revues** : `expert-rgie` pour l'usage, `securite` pour les données.

### C4. PDF/A

- **État vérifié** : le PDF 1.4 est écrit par le cœur avec des polices standard non embarquées ([ADR 0004](../adr/0004-pdf-vectoriel.md)).
- **À faire** : embarquer les polices, ajouter les métadonnées et le profil de couleur demandés, puis choisir le niveau (PDF/A-2b proposé, à confirmer).
- **Police** : en prendre une aux mêmes largeurs qu'Helvetica, comme Liberation Sans, pour ne pas décaler la mise en page.
- **Risque** : le poids du PDF et du module web (budget de 1,5 Mo). N'embarquer que les lettres utilisées.
- **Terminé quand** : un validateur comme veraPDF accepte un dossier complet, images 3D comprises.

## D. Confort et essai

### D1. Réglages rapides

- **Comportement proposé**, repris de la maquette : clic droit sur un élément, puis valeur précédente ou suivante, par exemple le calibre.
- **À respecter** : le clic droit ouvre déjà un menu. Les réglages s'y ajoutent, sans second menu, et restent accessibles au clavier.
- **Premier lot** : calibre, section du câble, sensibilité du différentiel, nombre de prises.
- **Terminé quand** : chaque changement s'annule en une fois et les constats RGIE se mettent à jour.

### D2. Mode essai

- **État vérifié** : lot 1 codé et testé ([ADR 0052](../adr/0052-essai-de-l-installation.md)). Fait le 28 décembre 2026 : charges, mesures, défauts et situations ajoutés, bouton montré.
- **Avant de le montrer** : essayer sur desktop, à 200 %, en contraste élevé et avec des sous-tableaux ; mesurer le temps d'un clic sur le projet de référence.
- **Ensuite** : remettre le bouton. Le plan et les exercices guidés (lot 2), puis les pannes simulées (lot 3), se décident à part.
- **Terminé quand** : le bouton est visible et l'ADR à jour.

### D3. Plan au clavier

- **Constat de l'audit** (4.2) : aucun élément du plan ne se choisit ni ne se pose sans souris.
- **Lot 1** : choisir un élément depuis la liste, le déplacer aux flèches, le tourner, le supprimer.
- **Lot 2** : poser un élément et régler sa place par des nombres dans la fiche.
- **Lot 3** : murs, ouvertures et pièces.
- **Aussi** : remplacer `role="img"` sur le schéma et le plan, qui peut cacher leur contenu aux lecteurs d'écran.
- **Terminé quand** : un petit plan se fait entièrement au clavier et se relit avec NVDA.

## E. Élargir

### E1. Allemand

- **État vérifié** : seuls le français et le néerlandais existent. Chaque fichier de textes fait environ 1 950 lignes.
- **Étapes** : glossaire allemand validé, traduction, dossier PDF, contrôle des débordements.
- **À vérifier** : l'existence d'un texte officiel allemand du Livre 1. Sans lui, les termes restent « à vérifier ».
- **Terminé quand** : la CI contrôle les trois langues et un électricien germanophone a relu. Avant cela, l'allemand est marqué version de test, comme le néerlandais.

### E2. Domotique

- **Règle** : section J du tableau 2.23. Une unité de **commande**, en deux parties, avec cinq pictogrammes ([06-symboles-rgie.md](../06-symboles-rgie.md)).
- **Le point difficile** : dans le modèle, un interrupteur appartient au circuit du point qu'il commande. Une unité domotique peut en commander plusieurs.
- **Étapes** : avis d'`expert-rgie`, ADR sur le modèle, symboles, puis commandes, règles et légende. Vérifier aussi l'échange avec Trikker.
- **Méthode** : passer par `/grill-me`, car le modèle de données change.
- **Terminé quand** : un circuit mixte comme celui de la figure officielle se dessine et s'imprime.

## Méthode pour chaque sujet

1. Lancer l'agent `analyste` avant de coder une nouvelle fonction (`CLAUDE.md`).
2. Un sujet à la fois, avec ses tests et sa documentation.
3. Vérifier : `pnpm test`, `pnpm check:ui`, `pnpm build:web`, `pnpm e2e`, puis à l'écran.
4. Écrire ce qui n'a pas pu être vérifié.
5. Commits et push sur demande du porteur. Fusion, tag, release et mise en ligne : par le porteur.

## Hors de ce plan

Ces points restent ouverts mais n'ont pas été retenus dans cette liste : relecture des règles R1 à R16 par un organisme agréé, relecture du néerlandais, ouverture d'un export dans Trikker, tests avec des utilisateurs. **La relecture RGIE reste le principal risque** : une règle mal comprise peut faire refuser un dossier.
