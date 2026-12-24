# ADR 0055 — Le produit garde le nom « Unifil » et l'extension `.unifil`

- Date : 24 décembre 2026.
- Statut : décidé.
- Remplace : rien. Ferme la question 1 de `docs/05-roadmap.md` (nom du produit et extension de fichier).
- Complète : [ADR 0003](0003-fichier-unifil.md) (fichier), [ADR 0020](0020-site-vitrine.md) (site), [ADR 0027](0027-gratuit-sans-licence.md) (gratuité).

## Contexte

« Unifil » était un nom de code. Il est déjà dans l'extension des projets, les installeurs, le site et l'adresse de la version web. En changer coûte moins cher avant la première distribution des installeurs : il fallait trancher.

La recherche du 16 décembre 2026 (`docs/legals/nom-et-marque.md`) donne :

- aucune marque « Unifil » trouvée pour un logiciel de schémas électriques, au Benelux, dans l'UE ou en France ;
- un nom proche d'« unifilaire », donc faible comme marque ;
- un sigle partagé avec la mission de l'ONU au Liban, qui occupe les premiers résultats de recherche.

## Décision

Prise par le porteur le 24 décembre 2026.

- Le produit s'appelle **Unifil**. Ce n'est plus un nom provisoire.
- Les projets gardent l'extension **`.unifil`**.
- La faiblesse du nom comme marque et sa concurrence dans les recherches en ligne sont acceptées. Aucun dépôt de marque n'est décidé.

## Alternatives écartées

- Un nom plus distinctif : mieux protégeable et plus facile à trouver, mais il faudrait changer l'extension, les installeurs, le site et le film, et garder l'ouverture des anciens fichiers. Peu utile tant qu'Unifil est gratuit.

## Vérification

Décision de nom : aucun code ne change, donc aucun test nouveau. Les documents et le pied de page du site ne disent plus que le nom est provisoire. Le site n'est pas publié.

## Conséquences

- Desktop et web : rien à migrer, les projets existants s'ouvrent comme avant.
- L'adresse de la version web n'a pas à changer à cause du nom.
- À relire si Unifil devient une activité commerciale ou si une marque est déposée (`docs/legals/nom-et-marque.md`, sections 4 et 5).

Restent ouverts, hors de cette décision :

- **L'identifiant `be.unifil.app`** : Tauri déconseille un identifiant qui finit par `.app` sur macOS (`docs/performance/rapport-2026-11-12.md`). À trancher avant la première release publique.
- **L'icône et le logo**, toujours provisoires.
- **Le domaine du site**, et les titulaires de `unifil.be` et `unifil.fr`, à confirmer par le porteur.
