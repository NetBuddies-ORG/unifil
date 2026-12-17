# ADR 0050 — Le teaser sur le site vitrine, chargé seulement au clic

- Date : 16 décembre 2026.
- Statut : décidé et réalisé en local ; site **non publié**.
- Remplace : dans l'[ADR 0020](0020-site-vitrine.md), l'alternative écartée « une vidéo de démonstration ».
- Complète : [ADR 0020](0020-site-vitrine.md), [ADR 0036](0036-projet-de-demonstration.md), `docs/propositions/2026-12-16-teaser-v2.md`, `docs/propositions/2026-12-16-charte-video.md`.

## Contexte

L'ADR 0020 avait écarté la vidéo : aucun encodeur installé, et une lecture automatique de trop pour ce public. Depuis le 16 décembre 2026, `video/` produit un teaser de 46,5 s en 16:9 et en 9:16, tourné sur le projet de démonstration, prévu pour des publicités Instagram et TikTok visant les électriciens. Un visiteur qui arrive d'une publicité doit retrouver le film sur la page.

Le porteur a choisi, le 16 décembre 2026 : mettre à jour le site existant plutôt que le refaire ; montrer le teaser **au clic**, jamais en lecture automatique ; mentions légales avec son nom, sans adresse postale, hébergeur Cloudflare ; sur téléphone, un bouton « M'envoyer le lien ».

## Décision

- Le site montre le teaser dans une section « Le film », après l'en-tête. Deux lecteurs natifs `<video controls preload="none">` : le 16:9 au-dessus de 700 px, le 9:16 en dessous (`style.css`). **Rien du film n'est téléchargé avant que le visiteur appuie sur lecture** ; seules les images fixes (JPEG, environ 100 Ko et 70 Ko) le sont.
- Les fichiers servis sont des versions allégées, produites par `site/tools/film.mjs` (ffmpeg, H.264 1280 × 720 et 720 × 1280, AAC 128 kb/s, `faststart`) à partir de `video/out/`, dans `site/assets/film/`. ffmpeg n'est pas une dépendance de la construction : `build.mjs` copie seulement ces fichiers.
- La politique de contenu gagne `media-src 'self'` : le film vient du site lui-même, jamais d'un lecteur YouTube, Instagram ou TikTok intégré.
- Le film n'a pas de paroles : tout ce qu'il dit est écrit à l'écran, ce que la page indique sous le lecteur.
- Sur téléphone, « M'envoyer le lien » ouvre la messagerie du visiteur (`mailto:` sans destinataire) avec l'adresse de la version web déjà écrite. Le site ne reçoit rien.
- Une page `licence.html` reprend les licences d'Unifil (MIT ou Apache-2.0) et de la police Inter ; la musique et les sons du film sont synthétisés par `video/tools/audio.mjs`, sans banque de sons.

### Révision du 17 décembre 2026 : une page courte pour un outil libre

Sur retour du porteur (« moins verbeux, moins répéter, plus ciblé sur un outil open source gratuit pour tous »), et sa décision de rendre le dépôt `NetBuddies-ORG/unifil` public :

- La page passe d'environ 1 200 à 250 mots, en cinq blocs : en-tête (téléchargements, version web, film), un point sur deux dessins, trois engagements (gratuit, libre, chez vous), ce qu'il fait et ne fait pas, pied de page « Participer ». Les quatre étapes, les six fonctions, les questions fréquentes et le dernier appel sont retirés : le film et la liste en tiennent lieu.
- Trois boutons de téléchargement vers les installeurs de la release `v<version>` du dépôt (`site.repo`, `site.version` dans `fr.json`). Sans script, ils sont égaux ; avec, celui du système du visiteur passe en tête. Sur téléphone, ils laissent la place à « M'envoyer le lien ». Une aide repliée explique l'avertissement de Windows et de macOS, les installeurs n'étant pas signés.
- « Me prévenir de la sortie » disparaît : le site ne reçoit plus d'adresse pour une liste de diffusion ; on suit les versions sur le dépôt.

## Conséquences

- Sans clic, une visite ne s'alourdit que des deux images fixes. Les films pèsent 3,5 Mo et 2,7 Mo, chargés à la demande.
- Quand l'application change visiblement, le film se refait, puis `node site/tools/film.mjs`, comme les captures (`pnpm site:shots`).
- Le carton final du film dit « Windows · macOS · Linux · Web » : vrai dès que la release `v0.1.0` est publiée sur le dépôt public, pas avant.
- Les boutons de téléchargement donnent une erreur 404 tant que le dépôt est privé ou la release en brouillon : publier les deux avant le site.

## Alternatives écartées

- Lecture automatique sans le son : contraire à la règle « rien d'automatique » de l'ADR 0020, et des mégaoctets chargés d'office sur un téléphone.
- Lecteur d'une plateforme intégré : appel à un autre serveur et traceurs, contraire à l'ADR 0006 et à la politique de contenu.
- Un seul fichier pour tous les écrans : le 16:9 est illisible sur un téléphone tenu droit, le 9:16 trop haut sur un ordinateur.
