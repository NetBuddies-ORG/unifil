# ADR 0058 — La visite guidée se fait sur des images, sans ouvrir de projet

- Date : 28 décembre 2026.
- Statut : réalisé et vérifié en local (web, Chrome, Windows).
- Remplace : la visite en 4 étapes de l'[ADR 0005](0005-accueil.md) et la ligne « visite guidée » de l'[ADR 0046](0046-plusieurs-projets-sur-le-web.md).
- Complète : [ADR 0036](0036-projet-de-demonstration.md), [ADR 0051](0051-contraste-eleve-et-texte-a-200.md).

Le numéro 0057 est pris par une décision en cours sur une autre branche.

## Contexte

La visite éclairait l'écran Installation d'un vrai projet. Elle ne montrait ni le plan, ni la 3D, ni le dossier, et créait un projet d'exemple sur desktop à chaque passage. Montrer tous les écrans en vrai demanderait de charger la vue 3D pendant la visite. L'utilisateur a choisi des images (maquette du lot 5, retenue le 24 décembre 2026).

## Décision

- Huit arrêts en quatre chapitres, ceux des étapes : Projet, Installation, Plan, Dossier. Puis un écran de fin : « Créer mon projet », « Ouvrir l'exemple », « Revoir la visite », « Fermer ».
- La visite ne s'ouvre que si on la demande. Elle n'ouvre ni ne crée aucun projet.
- Sept images par langue (français, néerlandais), 1,0 Mo en tout, chargées à l'ouverture de la visite seulement.
- Les images sont les vrais écrans, pris par `pnpm tour:shots` (`tools/tour/shots.mjs`) sur la démonstration, avec un cadre fictif. La place de chaque arrêt est mesurée au même moment (`spots.gen.json`), jamais écrite à la main.
- L'arrêt « Les règles » montre trois disjoncteurs volontairement trop forts, seulement dans le fichier photographié : la démonstration reste sans constat.
- Pour les images néerlandaises, le script traduit les noms de pièces et de circuits. La démonstration livrée reste en français.
- L'état d'enregistrement et le bouton « Télécharger » sont cachés sur les images : ils diffèrent entre le web et le desktop.

## Alternatives écartées

- Visite sur le projet ouvert : elle crée un projet sur desktop, et attend le chargement de la 3D.
- Dessins refaits pour la visite : ils s'éloigneraient des vrais écrans.

## Vérification

- `ui/e2e/large-text.mjs`, à 100 % et 200 % : huit arrêts, image, texte et boutons dans la fenêtre, bouton « Suivant » immobile, focus gardé puis rendu, aucun projet ajouté, aucune image chargée avant l'ouverture.
- À l'écran : 1440 × 900, 1024 × 700 en contraste élevé, 700 × 800, et 200 % en néerlandais.
- Non vérifié : desktop à l'écran, Firefox, Safari, macOS, lecteur d'écran, relecture du néerlandais.

## Conséquences

- Un écran montré qui change rend son image périmée, et aucun test ne le voit : relancer `pnpm build:web` puis `pnpm tour:shots`, et relire les images.
- L'installeur desktop grossit d'environ 1,0 Mo (budget : 15 Mo).
