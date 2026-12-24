# ADR 0054 — Images 3D dans le dossier : dessinées à la demande, jamais enregistrées

- Date : 24 décembre 2026.
- Statut : réalisé et vérifié en local (web, Chrome sous Windows). Rien n'est publié.
- Remplace : rien.
- Complète : [ADR 0053](0053-vue-3d.md) (vue 3D), [ADR 0004](0004-pdf-vectoriel.md) (PDF), [ADR 0015](0015-vue-par-ecran.md) (vue par écran), [ADR 0003](0003-fichier-unifil.md) (fichier).

## Contexte

Demande du porteur : une annexe au dossier électrique, « de jour et de nuit et des pièces », un bonus pour le client qui distingue l'application. Le cœur écrit le PDF mais ne sait pas dessiner en 3D ; l'interface sait dessiner, mais seulement un niveau affiché à l'écran.

## Décision

- **Une case « Images 3D »** à l'étape Dossier, décochée au départ (`Meta.dossier_pictures`, format 33, commande `SetDossierPictures`, annulable). Un fichier plus ancien s'ouvre sans.
- **Contenu, à la fin du dossier** : une vue d'ensemble de jour par niveau qui a des murs, puis une page par pièce, le jour en haut, la nuit en bas avec toutes les lampes allumées. Sans lampe, le jour seul. Une pièce sans fenêtre, ni dans les pièces ouvertes sur elle, n'a qu'une grande image, lampes allumées, et sa légende le dit : le jour et la nuit s'y ressemblent (décision du porteur, 24 décembre 2026). Une pièce sans sol fermé n'a pas de page.
- **Abords** (24 décembre 2026, décision du porteur) : le jardin d'illustration du rez-de-chaussée paraît aussi sur ces images ([ADR 0053](0053-vue-3d.md), « Abords du logement »).
- **Hors du contrôle** : ni cartouche ni signature sur ces pages, et la mention « Images d'illustration, pas une étude d'éclairage ». Elles comptent dans la numérotation. Aucun repère, aucune alerte.
- **Les images ne sont jamais enregistrées** : ni dans le fichier, ni dans l'annulation, ni dans le navigateur. Le moteur les tient à côté du document (`album.rs`) et les écarte dès que niveaux, circuits ou tableaux changent. Annuler ce changement les rend bonnes à nouveau.
- **Échange** : `AlbumPlans` donne à l'interface tous les niveaux à dessiner ; `SetAlbum` rend les images, toutes ou aucune. Elles sont contrôlées comme une donnée non fiable : JPEG, taille bornée, niveau et pièce connus, 400 images et 30 Mio au plus.
- **Le PDF attend ses images.** Si l'appareil ne sait pas les dessiner (pas de WebGL 2) ou si le dessin échoue, il sort sans elles, l'écran le dit et les numéros restent justes.
- **Un toast, pas une fenêtre** (24 décembre 2026, demande du porteur : l'un ou l'autre, « ne pas empêcher de continuer à se balader »). Les images commencent à l'étape Dossier et continuent sur les autres étapes, visite 3D comprise ; `AlbumToast.svelte` montre l'avancement partout, puis annonce la fin ou l'échec. Une modification de l'installation, la case décochée ou le retour à l'accueil arrêtent le travail ; il reprend de zéro à la prochaine visite du Dossier.
- **L'écran ne se fige pas** : le travail est coupé en morceaux courts (`album()`, `photoSteps`), les programmes de la carte graphique se préparent en parallèle (`compileAsync`), et un morceau lourd attend un répit de la souris et du clavier, une seconde au plus. Un PDF demandé entre-temps passe à pleine vitesse. Mesuré avec une RTX 3070 : pire blocage de 2,3 s avant ; ensuite 39 ms pendant une visite, et 0,25 s une fois, à l'ouverture du second niveau. En échange, la préparation en arrière-plan passe de 11 à 18 s environ.
- **Prise de vue** (`photo.ts`) : la place, l'objectif et le cadrage qui montrent le plus de meubles, de fenêtres et d'appareils ; l'œil reste à l'horizontale, l'image glisse, donc les murs sont droits. La nuit, la pose se règle sur les parties claires.

## Alternatives écartées

- Images gardées dans le fichier `.unifil` : plusieurs Mo par projet, et des images fausses après une modification.
- Un second PDF à part : deux fichiers à envoyer, et l'effet de bonus perdu.
- Toutes les pages couchées : deux images de large y tiennent mal ; une page de pièce est debout.

## Vérification

- Cœur : tests de `album.rs` (case décochée, dossier et PDF identiques à avant ; ordre, numéros, sens des pages ; images périmées ; annulation ; fichier sans image ; images refusées ; fichier de format 32).
- Interface : `ui/e2e/house.test.mjs` (place de chaque photo), `pnpm e2e` (case, avancement, pages, case décochée).
- Mesuré sur la maison de démonstration, avec une RTX 3070 : 18 pages d'annexe, 32 images, 7 à 10 s, PDF de 5 Mo. Rendu par le processeur seul : environ 25 s, mesuré sur la version d'essai.
- **Pas essayé** : l'application Windows à l'écran, macOS, Linux, un PC modeste réel, l'impression sur papier.

## Conséquences

- Le PDF accepte des pages debout et couchées dans un même dossier.
- Reste ouvert : choisir les pièces, l'angle ou les lampes allumées ; un PDF plus léger (les images y sont écrites en hexadécimal, soit le double de leur poids, car le PDF reste en ASCII).
