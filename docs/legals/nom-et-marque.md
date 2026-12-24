# Le nom, les domaines et la marque

Recherche faite le 16 décembre 2026 sur « Unifil », alors nom de code provisoire. **Le porteur a décidé de garder ce nom le 24 décembre 2026** ([ADR 0055](../adr/0055-nom-unifil.md)). Statuts et avertissement : [README.md](README.md).

## 1. Marques existantes

Recherche « contient unifil » dans TMview (EUIPO, offices nationaux et Benelux compris) et dans la Global Brand Database (OMPI). Statut : vérifié (registres consultés le 16 décembre 2026 ; ces outils n'ont pas de valeur légale, seul le registre de l'office compte).

- **Aucune marque « Unifil » enregistrée pour des logiciels de schémas électriques**, ni au Benelux, ni dans l'UE, ni en France.
- La plus proche : marque internationale **UNIFIL n° 806122**, Unifil AG Filtertechnik (Niederlenz, Suisse), en vigueur jusqu'au 17 avril 2033. Elle vise en classe 9 des appareils électroniques de contrôle pour filtres et salles blanches, et en classe 42 de l'ingénierie en climatisation. La protection d'une marque dépend des produits qu'elle vise : ce n'est pas le même secteur, le risque est faible. Les pays où elle est désignée n'ont pas été relevés.
- Au Benelux : UNIFIL n° 700339, GC Corporation, produits dentaires (classe 5). Pas de conflit.
- Beaucoup de noms voisins dans d'autres secteurs : UNIFILTER (classe 9, Benelux, filtres de laboratoire), UNIFILL, UNIFILE, UniFilm.

## 2. UNIFIL, mission de l'ONU

- La Force intérimaire des Nations unies au Liban s'appelle UNIFIL depuis 1978. Son mandat prend fin le 31 décembre 2026, suivi d'un retrait d'un an (résolution 2790 du Conseil de sécurité, 28 août 2025). Statut : vérifié.
- Les sigles des organisations internationales peuvent être protégés contre l'enregistrement comme marque (article 6ter de la Convention de Paris). **On ne sait pas encore** si « UNIFIL » figure dans la liste 6ter : la recherche du 16 décembre 2026 n'a pas abouti. Statut : à vérifier sur [6ter Express](https://www.wipo.int/article6ter/en/) avant tout dépôt.
- Personne ne confondra un logiciel électrique avec une mission de l'ONU. Le vrai problème, c'est la recherche en ligne : `unifil.org` et `unifil.unmissions.org` occupent les premiers résultats.

## 3. Noms de domaine (16 décembre 2026)

| Domaine | État | Statut |
| --- | --- | --- |
| `unifil.app` | Libre (registre Google : « not found ») | vérifié |
| `unifil.be` | Enregistré le 24 février 2026 chez TransIP (team.blue), serveurs Cloudflare ; ne sert pas de site | vérifié ; titulaire inconnu (le porteur ?) |
| `unifil.fr` | Enregistré le 15 décembre 2026 chez OVH, titulaire anonyme | vérifié ; titulaire inconnu |
| `unifil.com` | Enregistré depuis 1998 (Alibaba Cloud) | vérifié |
| `unifil.org` | Site d'information sur la mission UNIFIL | vérifié |
| `unifil.eu`, `.net`, `.io`, `.dev` | Enregistrés | vérifié |

La version web répond aujourd'hui sous `app-unifil.alexianmoins.be` (`deploy/README.md`).

## 4. Faiblesse du nom

- « Unifil » se lit comme une abréviation d'« unifilaire ». Un office peut refuser un nom qui décrit le produit visé. Accepté, ce serait une marque faible : difficile d'empêcher un « Unifilaire Pro ». Statut : à vérifier (appréciation, pas d'examen par un office).
- Le nom est déjà dans le code : l'extension `.unifil` (`docs/adr/0003-fichier-unifil.md`), l'identifiant `be.unifil.app` (`src-tauri/AGENTS.md`), les installeurs. **En changer coûte moins cher avant la première distribution des installeurs.**

## 5. Protéger le nom choisi

- En Belgique, un nom de produit ne se « déclare » pas. Une marque n'est protégée au Benelux que **si elle est enregistrée** au BOIP. Un nom non déposé ne donne aucun droit exclusif comme marque. Statut : à vérifier (règle de la Convention Benelux en matière de propriété intellectuelle).
- Le dépôt est facultatif. Il protège contre un tiers qui déposerait le même nom.
- Classes utiles : **9** (logiciels téléchargeables) et **42** (logiciel en ligne, conception de logiciels).
- Coût indicatif : Benelux (BOIP) autour de 250 € en ligne pour une classe, plus un supplément par classe, pour 10 ans. Union européenne (EUIPO) : 850 € pour une classe. Statut : à vérifier sur les grilles officielles de 2026.
- Avant de déposer : recherche d'antériorité sur TMview et au BOIP, consultation de 6ter Express, et réservation du nom de domaine le même jour.
- Le nom de domaine et la marque sont deux choses séparées : réserver un domaine ne protège pas le nom, et déposer une marque ne réserve pas le domaine.

## 6. Question ouverte

- ~~Garder « Unifil », ou choisir un nom distinctif avant les installeurs et le site.~~ Tranché le 24 décembre 2026 : nom gardé ([ADR 0055](../adr/0055-nom-unifil.md)).
- Les titulaires de `unifil.be` et `unifil.fr` sont à confirmer par le porteur.
