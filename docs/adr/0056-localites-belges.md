# ADR 0056 — Les localités belges et les valeurs déjà connues se proposent à la frappe

- Date : 26 décembre 2026.
- Statut : réalisé et vérifié en local (web).
- Remplace : rien.
- Complète : [ADR 0006](0006-sans-reseau.md) (aucun accès réseau), [ADR 0046](0046-plusieurs-projets-sur-le-web.md) (projets), [ADR 0037](0037-licence-code-source.md) (licences).

## Contexte

À l'étape Projet, tout se tape à la main. Une localité mal écrite s'imprime sur chaque feuille. L'application n'appelle aucun serveur : la liste des localités doit être livrée avec elle, donc sa licence doit le permettre.

## Décision

- **Source** : le fichier `BE.zip` de GeoNames (<https://download.geonames.org/export/zip/>), du 26 décembre 2026, licence CC BY 4.0. Le téléchargement a été accepté par le porteur le même jour. GeoNames est cité dans les licences tierces, avec les changements faits.
- **Fichier livré** : `ui/src/lib/localities.gen.json`, 1 147 codes et 2 782 localités, 18 Ko compressés, chargé à l'ouverture de l'étape Projet. Il est produit à la main par `tools/localities/make.mjs`, jamais modifié directement ni téléchargé par l'application ou par la construction.
- **Noms** : une localité s'écrit dans la langue de sa région (« Ronse », pas « Renaix ») ; une commune de Bruxelles, dans la langue choisie. Les noms dans l'autre langue servent à chercher (« Anvers » trouve « 2000 Antwerpen »). Ces corrections et ces noms sont écrits dans `make.mjs`, qui s'arrête si l'un d'eux ne trouve plus son lieu.
- **Jamais d'office** : une suggestion se choisit (flèches, Entrée, clic). Entrée ne prend la première que pour une localité sans doute possible. Échap ou un autre texte garde ce qui est écrit : une adresse étrangère ou absente de la liste reste permise.
- **Valeurs connues** : les rues, les clients et le numéro suivant viennent de la liste des projets de l'accueil ; le responsable et la qualité, de « Mes informations ». Rien de plus n'est gardé : un projet supprimé ne propose plus rien.

## Alternatives écartées

- Liste de bpost (`zipcodes_alpha_fr_2025.xls`) : officielle, mais aucune condition de réutilisation trouvée sur la page.
- BeSt Address (BOSA), CC BY 4.0 : la page ne décrit pas le contenu du fichier postal, et l'ensemble pèse environ 290 Mo.
- Toutes les rues de Belgique : trop lourd pour une application qui marche hors ligne.
- Garder à part les valeurs tapées : des données de clients survivraient à la suppression de leur projet.

## Vérification

`node --test ui/e2e/suggest.test.mjs` (recherche en français et en néerlandais, adresse étrangère, rues, numéro) et le parcours `pnpm e2e` (clavier, souris, un seul « Annuler »). Pas vérifié : l'exactitude des 2 782 noms un par un, ni l'application desktop à l'écran.

## Conséquences

- La liste vieillit (fusions de communes) : relancer `make.mjs` avec un fichier récent, puis relire la différence.
- Seuls les noms les plus connus ont leur équivalent dans l'autre langue ; compléter `NAMES` au besoin.
- Les adresses des réglages (« Mes informations ») restent sans suggestion.
