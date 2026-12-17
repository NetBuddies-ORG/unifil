# ADR 0020 — Un site vitrine statique dans `site/`, sans dépendance, qui annonce trois situations tarifaires sans montant

- Date : 12 novembre 2026.
- Statut : décidé ; lot 1 (une page en français) réalisé et vérifié en local (Windows 11, Edge sans fenêtre : voir « Vérification »), allégé et refait pour le téléphone le même jour sur retour du porteur ; **non publié** ; montants, preuve de fin d'études, adresse de contact et mentions de l'éditeur non fixés.
- Remplace : rien.
- Complété le 16 décembre 2026 par l'[ADR 0050](0050-teaser-sur-le-site.md) : le teaser au clic, le bouton « M'envoyer le lien », la page des licences ; captures refaites sur le projet de démonstration ; mentions légales remplies.
- Section « Ce que le site dit des offres » et règle de la mention sur les feuilles montrées remplacées le 26 novembre 2026 par l'[ADR 0027](0027-gratuit-sans-licence.md) : le site n'annonce plus d'offres, les feuilles montrées n'ont plus de mention.
- Complète : [ADR 0002](0002-cible-web.md) (la version web est ce que le site fait essayer), [ADR 0008](0008-licence.md) (offres, remplacée), [ADR 0005](0005-accueil.md) (système visuel), [ADR 0006](0006-sans-reseau.md) (aucun appel réseau).

## Contexte

Le site était prévu en phase 4 (`docs/05-roadmap.md`). Le porteur du projet l'a demandé le 12 novembre 2026 : un site vitrine fait de captures réelles de l'application, original, avec un peu de mouvement, qui annonce la gratuité pour les étudiants, une réduction l'année qui suit les études et un prix pour les indépendants.

État à cette date :

- Rien n'est distribuable : pas d'adresse publique de la version web, pas d'installeur, pas de clé de signature de production, pas de plateforme de vente (ADR 0008).
- Aucun prix n'est fixé. L'ADR 0008 ne connaît que deux offres, gratuite et pro, et range « toute vérification du statut étudiant » parmi ce qui est retiré.
- Le nom « Unifil » et le logo sont provisoires. L'application n'existe qu'en français.
- Chaque dépendance se justifie (`AGENTS.md`) ; `ui/` est l'application servie aux deux cibles et ne doit pas porter le site.

Réponses du porteur, le 12 novembre 2026 : les étudiants utilisent l'offre gratuite avec la mention, sans rien prouver ; aucun montant sur le site pour l'instant ; le bouton principal fait essayer la version web et un second ouvre un e-mail pour être prévenu de la sortie ; français seul.

Retour du porteur sur la première version, le même jour : le mouvement plaît ; la page est trop lourde ; la mise en page sur téléphone ne va pas. Mesuré alors à 375 px de large : 11 355 px de haut (14 écrans), des captures entières réduites au point d'être illisibles, et la première image sous le premier écran.

## Décision

### Où et avec quoi

- Le site vit dans `site/`. Il ne partage aucun code avec `ui/` et n'entre pas dans l'espace de travail pnpm : aucune dépendance, ni à l'exécution ni à la construction.
- `node site/build.mjs` écrit `site/dist/` (ignoré par git) : une page HTML déjà rendue, une feuille de style, deux scripts, les captures. `--strict` fait échouer la construction s'il reste un emplacement « à compléter ».
- Tous les textes sont dans `site/content/fr.json`. Le gabarit `site/src/page.mjs` n'en contient aucun. Le nom du produit, l'adresse de la version web, l'adresse de contact et les mentions de l'éditeur sont écrits une fois, sous `site`. Une langue de plus est un fichier de plus.
- La police Inter et le logo viennent de l'application (`ui/node_modules/@fontsource-variable/inter`, `src-tauri/icons/source/icon.svg`) : le site change avec eux.
- Aucun appel à un autre serveur : pas de police distante, pas de mesure d'audience, pas de cookie, pas de formulaire. La page porte une politique de sécurité de contenu `default-src 'none'` qui n'autorise que ses propres fichiers ; les styles en ligne sont refusés, y compris ceux des dessins du cœur, que `build.mjs` convertit en classes.

### Ce que le site montre

- Uniquement des captures réelles de la version web, prises par `site/tools/capture.mjs` (`pnpm site:shots`) sur le projet d'exemple du cœur, complété d'un rez-de-chaussée par les commandes du cœur, avec des données fictives. Jamais la maquette, jamais un autre logiciel.
- Sous 700 px de large, chaque capture d'écran est remplacée par un **gros plan** du même écran (fichiers `-m`, pris par le même outil) : le détail qui compte, à une taille où le texte de l'application se lit. Une capture entière réduite à la largeur d'un téléphone ne montre rien.
- Sept sections : en-tête, quatre étapes, une prise et deux dessins, fonctions (avec « À venir, sans date »), offres, questions, dernier appel. Ce que le produit ne fait pas se lit dans les questions ; une information dite une fois n'est pas répétée dans une autre section.
- Le schéma du dernier bloc est retracé en SVG à partir de la scène et des dessins de symboles du cœur (`site/assets/scene.json`) : mêmes traits que l'écran et le PDF.
- Les feuilles montrées portent la mention « Non valable pour le contrôle », puisque la version web est l'offre gratuite. Aucune feuille « sans mention » n'est fabriquée.
- Le cercle bleu qui entoure la même prise sur le schéma et sur le plan est une annotation du site, dite comme telle : la sélection liée entre les deux vues n'existe pas dans l'application.

### Ce que le site dit des offres

Trois situations, sous un même rail :

| Situation | Ce que le site annonce | Ce qui existe |
|---|---|---|
| **Gratuit, pour tous** (étudiants et écoles compris) | Toutes les fonctions, rien à prouver, la mention sur chaque feuille | L'offre gratuite de l'ADR 0008, déjà en place |
| **L'année après les études** | Une réduction sur la licence, « conditions à venir » | Rien : ni montant, ni preuve demandée |
| **Licence indépendant** | L'offre pro de l'ADR 0008, « prix annoncé au lancement » | Le mécanisme de licence (lots 1 et 2 de l'ADR 0008) ; ni prix ni vente |

- Aucun montant, aucun pourcentage, aucune date n'apparaît tant que le porteur ne les a pas donnés.
- La réduction est seulement annoncée. Elle suppose de savoir qui sort des études, ce que l'ADR 0008 exclut : **avant toute vente, un ADR décide la preuve demandée** et les données personnelles que cela crée. La clé remise reste une clé pro ordinaire : l'application n'a rien à apprendre.

### Ce que le site ne dit jamais

- « Conforme », « garanti », « accepté par les organismes ». Il reprend la phrase de l'application : Unifil aide à préparer le dossier, seul l'organisme agréé décide.
- Une fonction qui n'existe pas au présent. Ce qui manque est listé sous « À venir, sans date ».
- Le nom d'un concurrent, un témoignage, un nombre d'utilisateurs.

### Mouvement et accessibilité

- « Le fil » : un trait bleu qui avance avec le défilement et dessert chaque section comme un circuit. C'est un décor (`aria-hidden`) : la page se lit sans lui. À partir de 900 px, il descend dans la marge, avec un point numéroté par section. En dessous, la marge revient au texte : le fil devient une barre de progression sous l'en-tête, et chaque section s'ouvre sur son point, d'où un trait se tire quand on y arrive.
- Sur téléphone, les mêmes motifs changent de sens plutôt que de disparaître : les quatre étapes sont quatre points reliés par un fil, bleu jusqu'à l'étape affichée ; les deux dessins se suivent et le fil descend d'un cercle à l'autre ; le rail des offres se dresse à gauche des trois cartes ; le schéma final se trace en entier, en miniature et sans ses textes.
- Chaque animation joue une fois et ne cache aucun texte. Rien ne défile ni ne bascule tout seul. Avec `prefers-reduced-motion`, tout est dans son état final ; sans script, la page affiche tout.
- Texte courant de 17 px, rien sous 15 px ; cibles de 44 px au moins ; un seul `h1` ; la page tient à 360 px de large ; clair et sombre selon le réglage du système, les captures restant claires.

## Alternatives écartées

- Un paquet Vite + Svelte dans l'espace de travail : pas de dépendance nouvelle, mais une page rendue dans le navigateur, mal lue par les moteurs de recherche, pour un contenu qui ne change pas.
- SvelteKit statique ou Astro : rendu à la construction et langues propres, mais des dépendances à justifier et à maintenir pour une seule page.
- Mettre le site dans `ui/` : il entrerait dans le budget de poids de l'application et sous sa politique de contenu (`form-action 'none'`, pas de lien sortant).
- Une vidéo de démonstration : aucun encodeur n'est installé et une vidéo en lecture automatique est de trop pour ce public. Les quatre étapes se parcourent au clic sur des captures nettes. Remplacé le 16 décembre 2026 par l'[ADR 0050](0050-teaser-sur-le-site.md) : le teaser est montré, chargé seulement au clic.
- Un formulaire de liste d'attente : il impose un serveur ou un tiers, une politique de confidentialité et une revue de sécurité. Un lien e-mail ne garde rien sur le site.
- Des montants d'exemple : un chiffre affiché, même provisoire, devient une promesse.

## Vérification

En local, le 12 novembre 2026, sur Windows 11 :

- `pnpm site:build` écrit `site/dist/`.
- `pnpm site:check` (le site servi sur `127.0.0.1:4175`) passe dans Edge sans fenêtre : aucune erreur de console, aucune requête vers un autre hôte, pas de défilement horizontal à 1280, 768 et 360 px, aucun texte sous 15 px, aucune cible sous 44 px, chaque image a son texte alternatif ; puis, avec le mouvement, à 1280 px et à 360 px : rien ne reste replié après le défilement, le fil entre les deux dessins est tracé, chaque bouton d'étape montre son écran.
- Rendu relu à l'écran en 1280 px, en 768 px, en 360 px et en sombre.
- Après l'allègement, mesuré dans Edge sans fenêtre, visite complète jusqu'en bas de page : 237 Ko sur un téléphone de 360 px (page de 8 025 px), environ 300 Ko sur un ordinateur de 1280 px et 480 Ko sur un écran à haute densité (page de 7 252 px ; deux mesures, 283 et 337 Ko, pour l'écran ordinaire). `site/dist` pèse 1 272 Ko, contre 1 862 Ko pour la première version.
- Les textes à portée réglementaire ont été relus par l'agent `expert-rgie` contre `docs/01-domaine-rgie.md` et `rules.rs`.
- Revue de l'agent `securite` : rien de bloquant ; cinq corrections appliquées. Le navigateur de capture choisit lui-même un port libre et se ferme sur toute erreur ; `scene.json` est relu comme une donnée (formes et attributs SVG attendus seulement) avant d'entrer dans la page ; `--strict` refuse une adresse de version web qui n'est pas publique et en https ; la vérification compare l'origine exacte des requêtes.

Non vérifié : Firefox et Safari ; un vrai téléphone ; un lecteur d'écran ; macOS et Linux pour les outils de capture ; l'usage de l'application elle-même sur téléphone (le site dit qu'elle se travaille sur un ordinateur). Rien n'est publié.

## Conséquences

- Nouvelle zone `site/`, avec son guide `site/AGENTS.md`. Une fonction ajoutée ou retirée dans l'application se reporte dans `site/content/fr.json`, et les captures se refont par `pnpm site:shots`.
- Avant toute mise en ligne, à fournir par le porteur : adresse de la version web, adresse de contact, éditeur, numéro d'entreprise, adresse, hébergeur ; nom définitif. `node site/build.mjs --strict` refuse de construire tant qu'il en manque.
- À la mise en ligne, l'hébergeur envoie la politique de contenu en en-tête, avec `frame-ancestors 'none'` : une politique en balise `meta` ne peut pas l'exprimer.
- Reste ouvert : les montants ; la preuve de fin d'études (nouvel ADR) ; le néerlandais puis l'allemand ; l'hébergement et le nom de domaine ; les conditions de vente et la politique de confidentialité d'un site qui vendra (phase 4).
- Écart relevé par `expert-rgie`, hors du site : `docs/02-specification-fonctionnelle.md` annonce une légende pour tous les symboles, le code n'imprime que ceux absents du tableau du RGIE. Le site suit le code.
