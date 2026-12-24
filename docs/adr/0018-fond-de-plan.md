# ADR 0018 — Une image sous chaque niveau pour décalquer, gardée à côté du document, jamais imprimée

- Date : 12 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). Non vérifié : l'application desktop à l'écran, dont le choix d'une image dans sa webview, Windows et Linux, et les budgets avec quatre fonds réels.
- Complété le 15 décembre 2026 : le PDF d'architecte comme fond (section « PDF d'architecte »).
- Remplace : la phrase de l'[ADR 0003](0003-fichier-unifil.md) et de `docs/03-architecture.md` qui prévoyait une archive ZIP pour les fonds de plan.
- Complète : [ADR 0009](0009-plan-de-position.md), [ADR 0014](0014-niveaux-du-plan.md) (un fond par niveau), [ADR 0002](0002-cible-web.md) (stockage web), [ADR 0006](0006-sans-reseau.md) (politique de sécurité de contenu inchangée).

## Contexte

Le 12 novembre 2026, l'utilisateur a demandé de pouvoir « importer un plan photo pour décalquer dessus ». La spécification la prévoyait en V1 (`docs/02-specification-fonctionnelle.md`) : un fond par niveau, mis à l'échelle par deux points.

Réponses de l'utilisateur du 12 novembre 2026 :
- le fond reste à l'écran et n'est jamais imprimé ;
- JPEG et PNG d'abord, le PDF d'architecte plus tard ;
- échelle, position et légère inclinaison ;
- affichage pâle, avec « Masquer le fond ».

Ce qui oblige à décider :
- **La copie du document.** Le cœur renvoie le document entier à chaque clic et en garde une copie par pas d'annulation (100 au plus). Le web le réécrit dans `localStorage` à chaque modification. Une photo de 1 Mo dans le document serait copiée à chacune de ces occasions, ce qui ferait dépasser le budget d'un clic (50 ms) et celui de la mémoire (200 Mo).
- **La place sur le web.** `localStorage` tient environ 5 Mo pour tout le site.
- **Le PDF.** Il est vectoriel et en ASCII ; il ne sait pas dessiner d'image.
- **La sécurité.** Une image est une donnée non fiable, et une photo de téléphone porte souvent la position GPS du logement.

## Décision

**Où vit l'image.** À côté du document, jamais dedans.
- Le niveau garde une référence, `Floor.background` : la clé de l'image, sa taille en pixels, son centre sur le plan (cm), son échelle (cm par pixel, de 0,01 à 50) et son angle (−180 à 180°).
- L'image est gardée par le moteur (`Engine.pictures`), sous une clé qui est l'empreinte de ses octets (FNV-1a 64 bits). La même image importée deux fois n'est gardée qu'une fois.
- Pendant qu'un projet est ouvert, le moteur ne fait qu'ajouter des images : une annulation retrouve toujours celle que nommait un niveau.
- La vue ne porte jamais l'image. `PlanScene.background` donne la clé et le placement ; l'interface demande l'image une fois (`Request::Picture`), en adresse `data:` dont le type est fixé par le cœur.

**Ce que le cœur accepte** (`picture.rs`) :
- JPEG ou PNG seulement, reconnu par ses premiers octets ;
- largeur et hauteur lues dans l'en-tête, de 16 à 4 000 px, 12 millions de pixels au plus (l'interface n'en produit jamais plus de 2 500 px de côté) ;
- 6 Mio de base64 par image, 30 Mio pour toutes les images d'un projet.

SVG, GIF, HEIC et tout le reste sont refusés : `picture_not_supported`, `picture_too_large`. Le cœur ne décode aucun pixel ; la webview dessine l'image.

Deux images différentes qui auraient la même clé (FNV n'est pas une preuve) sont refusées, jamais confondues, à l'import d'une image comme à l'import d'un fichier. Après un import, le moteur oublie les images que ni le document ni son historique ne montrent plus.

**Préparation par l'interface** (`ui/src/lib/picture.ts`), avant envoi au cœur :
- les dimensions annoncées par l'en-tête sont lues avant tout décodage : au-delà de 50 millions de pixels, l'image est refusée (une image piégée de quelques Mo peut annoncer plusieurs Go une fois décodée) ;
- l'image est réduite à 2 500 px sur son grand côté, tournée comme l'indique la photo, puis réencodée en JPEG (qualité 0,85) ;
- un plan pèse alors quelques centaines de ko ;
- les métadonnées de la photo (position GPS, appareil) disparaissent au passage ;
- aucune dépendance n'est ajoutée.

**Commandes**, toutes annulables :
- `Request::Background { floor, data }` vérifie et garde l'image, puis la pose sous le niveau (`SetBackground`, que seul le moteur envoie : une requête qui le contient est refusée). Elle prend la largeur du dessin déjà là, ou de la zone par défaut, et se place en son centre.
- `ScaleBackground { x1, y1, x2, y2, length_cm }` : les deux points donnés sur le fond sont à `length_cm` l'un de l'autre. Le premier point ne bouge pas.
- `PlaceBackground` : centre, échelle et angle.
- `RemoveBackground`.

**Fichier.** Format 13.
- Le fichier JSON garde son enveloppe et reçoit `pictures`, l'image en base64 par clé, seulement pour les images qu'un niveau montre.
- Chaque image est vérifiée de nouveau à l'ouverture, et sa clé doit être la sienne. Une image absente, échangée ou d'une autre taille rend le fichier abîmé (`file_damaged`).
- Un fichier de format 4 à 12 s'ouvre sans fond.
- `MAX_FILE_BYTES` passe de 10 à 40 Mio (30 Mio d'images et la marge d'avant), côté cœur, desktop et web. Le desktop lit le fichier de façon bornée, même si sa taille change entre la vérification et la lecture. Un enregistrement qui dépasserait la limite est refusé (`file_too_large`) plutôt que d'écrire un fichier que l'application ne rouvrirait pas.
- Un modèle personnel ne garde aucun fond (`file::blank_plan`), ni un niveau qui reprend les murs d'un autre. Une copie « nouvelle version » les garde ; une copie « pour un autre client » n'en garde aucun, puisqu'un plan scanné porte souvent le nom et l'adresse du client précédent.

**Web.**
- Le document reste dans `localStorage`. Les images vont dans IndexedDB (`unifil-web`, magasin `pictures`), une fois chacune, après chaque modification.
- Au rechargement, le cœur reçoit le document et ses images (`Request::Load { document, pictures }`). Une image perdue ne coûte que le fond de son niveau, jamais le reste du travail.
- Si une image ne peut pas être gardée, l'interface le dit (`picture_not_kept`) au lieu de la perdre en silence.
- Les images qu'aucun niveau ne montre quittent IndexedDB à chaque nouveau projet, à chaque fichier ouvert et à chaque rechargement (poste partagé).

**Desktop.**
- L'image se choisit par un `<input type=file>` dans la webview. Ni la permission Tauri ni la politique de sécurité de contenu ne changent : `img-src 'self' data:` suffisait déjà.
- Le fichier enregistré contient les images.

**Écran** (`docs/04-ux.md`, « Écran Plan » ; depuis le 23 décembre 2026, ces actions sont dans le menu « Affichage ») :
- une section « Fond de plan » : importer, « Mettre à l'échelle », « Ajuster le fond », « Masquer le fond », remplacer, retirer ;
- le fond est pâle (opacité 0,35), sous tout le reste, jamais cliquable ;
- seul « Ajuster le fond » le déplace, avec une fiche pour l'inclinaison et le quart de tour ;
- « Masquer » vaut pour la session ;
- après un import, « Mettre à l'échelle » est aussitôt pris : deux clics sur une longueur connue, puis sa longueur réelle.

**Dossier.** Le fond n'est jamais imprimé. Le cadrage de la feuille l'ignore (`plan::bounds_with`), celui de l'écran l'inclut (« Tout voir »).

## PDF d'architecte (15 décembre 2026)

Demande du 15 décembre 2026 : choisir le PDF de l'architecte comme fond, sans passer par une capture. Le code d'import était déjà là depuis le 13 décembre (commit 873eca4), sans décision écrite ni test. Réponses de l'utilisateur du 15 décembre 2026 :
- garder la bibliothèque `pdfjs-dist` ;
- choisir la page par son numéro (les vignettes plus tard) ;
- refuser un PDF protégé par mot de passe, avec un message clair ;
- 2 500 px sur le grand côté suffisent pour décalquer.

**Décision.** Le PDF n'est qu'une source d'image. L'interface rend la page choisie dans un canevas et la confie au cœur comme une photo : JPEG, 2 500 px au plus sur son grand côté, même requête `background`, même mise à l'échelle par deux points. Le cœur, le format de fichier et le stockage web ne changent pas ; un projet ne garde jamais le PDF, seulement l'image de sa page.

**Écran.**
- Le bouton « Fond de plan », l'écran vide et le glisser-déposer acceptent un PDF.
- Un PDF d'une page se pose aussitôt. Sinon une fiche demande « Page du PDF à importer (1 à N) », avec « Importer cette page » et « Annuler » ; un numéro hors limites est ramené entre 1 et N.
- Un PDF protégé est refusé (`pdf_protected`) ; un PDF abîmé reçoit le message des images refusées (`picture_not_supported`).

**Bibliothèque : `pdfjs-dist` 6.5 (Mozilla, Apache-2.0).**
- Seul moteur de rendu PDF en JavaScript maintenu, le même sur le web et dans les trois webviews desktop.
- Poids : environ 445 ko (134 ko compressés) pour la bibliothèque et 1,27 Mo pour son worker, chargés seulement au premier PDF ouvert ; le paquet de départ ne grossit pas.
- Les décodeurs d'images JBIG2 et JPEG 2000 (plans scannés), 470 ko en JavaScript, sont copiés dans `pdfjs/` par `ui/vite.config.ts` et chargés par le worker seulement pour une page qui en contient. Leurs licences (PDFium, OpenJPEG : BSD) sont jointes au paquet `pdfjs-dist`.
- Mises à jour de sécurité fréquentes : suivre la version 6.

**Politique de sécurité de contenu inchangée** (`ui/vite.config.ts`, `src-tauri/tauri.conf.json`, `deploy/cloudflare/_headers`) :
- le worker et les décodeurs sont des scripts du site (`script-src 'self'`) ;
- `useWasm: false` : aucune version WebAssembly, que la politique du desktop refuserait ;
- aucune requête : ni `standardFontDataUrl` ni `cMapUrl` ; une police standard non intégrée au PDF est prise parmi celles du système (`useSystemFonts`), au pire remplacée, ce qui suffit pour décalquer ;
- pdf.js 6 n'utilise plus `eval` ; les formulaires XFA sont coupés.

**Sécurité.** Le PDF est une donnée non fiable, lu dans le worker de pdf.js, jamais par le cœur. 40 Mio au plus (comme une image). L'image produite passe ensuite par les mêmes contrôles qu'une photo (`picture::check`).

**Alternatives écartées.**
- Capture de la page par l'utilisateur : ce que la demande veut éviter.
- Rendu du PDF par le cœur Rust (`pdfium`, `mupdf`) : bibliothèque native par plateforme ou plusieurs Mo de WebAssembly, et le cœur devrait décoder des pixels.
- Vignettes des pages : plus lentes sur un dossier de 30 pages et un écran de plus ; reportées.

**Vérification** (15 décembre 2026, sous macOS) :
- `pnpm e2e` : un PDF de deux pages écrit par le test (`twoPagePdf` dans `ui/e2e/journey.mjs`), la seconde en paysage et couverte d'une image JPEG 2000 (`ui/e2e/fixtures/red-square.jp2`). « Annuler » ne pose rien ; la page 2 devient le fond, deux fois plus large que haute, rouge au milieu, et « Mettre à l'échelle » est pris ; aucune violation de la politique de sécurité de contenu. Sans `dist/pdfjs/`, le test échoue (page blanche) : il vérifie bien le décodeur.
- Le test a trouvé un défaut, corrigé : la fiche de choix de page, en se fermant, lisait le numéro de page d'un PDF déjà oublié (`TypeError` dans la console).
- `pnpm test`, `pnpm check:ui`, `pnpm build:web`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Version web construite, dans le navigateur : le même PDF choisi, la page 2 tapée puis importée, mise à l'échelle par deux clics (10 m), page rechargée : le fond revient à la même échelle. Un PDF protégé par mot de passe (fait avec PDFKit) affiche « Ce PDF est protégé par un mot de passe… » et le fond déjà posé reste. Aucune erreur dans la console.

Non vérifié : un PDF dans l'application desktop (worker de pdf.js dans WKWebView, WebView2 et WebKitGTK ; Tauri sert bien `.mjs` comme JavaScript), un vrai plan A0 ou A1 (mémoire, temps de rendu), Windows et Linux.

## Alternatives écartées

- **Image dans le document, en base64** : recopiée à chaque clic, à chaque pas d'annulation et à chaque écriture web.
- **Archive ZIP pour le fichier** : un lecteur ZIP, ou une dépendance, et un transport binaire entre le cœur et les deux enveloppes, pour un gain d'environ 25 % sur la taille. Le JSON avec base64 suffit tant que les images sont réduites.
- **Image dans `localStorage`** : environ 5 Mo pour tout le site, plein dès un ou deux fonds.
- **Fond imprimé** : le PDF devrait apprendre les images, et le dossier montrerait une photo plutôt que le plan redessiné.
- **PDF d'architecte** rendu par le cœur ou par un moteur natif sur desktop : un moteur par cible, et le cœur devrait décoder des pixels. Écarté le 15 décembre 2026 au profit du rendu dans l'interface (section « PDF d'architecte »).
- **Correction de perspective (4 coins)** : une déformation d'image. Il suffit de conseiller de photographier bien en face.
- **Pâleur réglable** : un réglage de plus, que `docs/04-ux.md` déconseille.

## Vérification

Vérifié en local le 12 novembre 2026, sous macOS :

- **`pnpm test` (151 tests)**, dont :
  - `a_png_or_a_jpeg_is_recognised_by_its_bytes_and_sized_by_its_header` ;
  - `anything_else_is_refused` (SVG avec script, GIF, base64 abîmé, trop grand) ;
  - `a_picture_goes_under_a_level_beside_the_document_and_is_scaled_by_two_points` : la vue sans l'image, l'échelle par deux points, le PDF identique octet pour octet, le fichier relu, une image échangée refusée, l'annulation, un niveau copié sans fond ;
  - `the_browser_gives_back_the_pictures_and_a_missing_one_costs_only_the_picture` ;
  - `a_picture_put_near_the_edge_of_the_plan_still_gives_a_file_that_opens` et `a_copy_for_another_client_keeps_no_background_and_a_key_never_names_two_pictures`, ajoutés après la revue de sécurité du même jour.
- **Revue de sécurité** (agent `securite`, OWASP Top 10:2025) : aucun constat critique ni élevé ; le constat moyen (un fond posé au bord du plan donnait un fichier refusé à l'ouverture) et les constats faibles sont corrigés. Reste à la décision de l'utilisateur : la configuration de prévisualisation `unifil-dist` de `.claude/launch.json` écoute sur toutes les interfaces.
- **Builds et autres tests** : `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop -p unifil-perf -p core-license -p license-tool`, et `tsc --noEmit`.
- **Version web dans le navigateur** :
  - plan de 1 600 × 1 000 px importé, aussitôt réencodé en JPEG ;
  - mise à l'échelle par deux clics sur une cote de 12 m : 1 200 px valent 1 200 cm ;
  - inclinaison de −2,5° ;
  - fond glissé avec « Ajuster le fond » ;
  - fond masqué, puis affiché ;
  - page rechargée : le fond revient d'IndexedDB à sa place ;
  - PNG annonçant 30 000 × 30 000 px refusé avant décodage ;
  - aucune erreur dans la console.

Non vérifié :
- le choix d'une image dans la webview desktop (WKWebView, WebView2, WebKitGTK) ;
- une vraie photo de téléphone (orientation, HEIC refusé) ;
- la mémoire et l'ouverture avec quatre fonds réels sur le projet de référence ;
- Windows et Linux.

## Conséquences

- **Contrat du cœur.** `Request` gagne `background` et `picture`, et `load` reçoit `pictures`. `Command` gagne `place_background`, `scale_background` et `remove_background`. `PlanScene` gagne `background` et `Floor` gagne `background`. `CoreError` gagne `picture_not_supported` et `picture_too_large`. `ui/src/lib/types.ts` suit.
- **Agents.**
  - Une image n'entre jamais dans le document.
  - Elle s'affiche par l'attribut `href` d'un `<image>` SVG, jamais par `{@html}`, avec le type fixé par le cœur.
  - Règles reportées dans `crates/AGENTS.md` et `ui/AGENTS.md`.
- **Fichiers.** Un projet avec fonds peut peser quelques Mo. L'enregistrement automatique du desktop réécrit tout le fichier après chaque modification ; non mesuré avec des fonds.
- **Reste ouvert** :
  - vignettes des pages d'un PDF, mot de passe d'un PDF protégé, rendu plus net qu'à 2 500 px ;
  - plusieurs images par niveau ;
  - correction de perspective ;
  - glisser-déposer d'une image sur le plan ;
  - mesure des budgets avec fonds sur la machine de référence.
