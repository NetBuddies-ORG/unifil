# Vision

## Le problème

En Belgique, toute installation électrique domestique neuve, modifiée de façon importante ou étendue doit être contrôlée par un organisme agréé. Le contrôle exige un **schéma unifilaire** et un **plan de position** cohérents entre eux. Sans ces documents, ou s'ils se contredisent, le contrôle relève une infraction.

Ceux qui produisent ces documents sont des électriciens indépendants et des particuliers qui rénovent. Beaucoup sont peu à l'aise avec l'informatique. Les outils actuels sont soit chers, soit limités à Windows, soit génériques (dessin libre sans notion de circuit).

## Le produit

Une application desktop légère qui permet de décrire une installation une seule fois et d'en obtenir automatiquement les deux documents, puis un dossier PDF avec un cartouche pour le **client**, l'**installateur** et l'**organisme de contrôle**.

## Utilisateurs cibles

| Profil | Besoin principal | Contrainte |
|---|---|---|
| **Électricien indépendant** (cible n° 1) | Sortir un dossier propre en moins de 30 minutes, le réutiliser comme modèle | Peu de temps, PC de chantier ancien, souvent hors-ligne |
| **Particulier rénovateur** | Réussir son contrôle sans connaître la norme | Aucune connaissance du vocabulaire, usage unique |
| **Petite entreprise d'installation** | Logo, modèles, cohérence entre collègues | Plusieurs postes, Windows et Mac mélangés |

## Concurrence (relevé du 13 novembre 2026)

Étude complète, avec ses sources, la taille du marché et la stratégie proposée : `docs/recherche/2026-11-13-etude-de-marche.md`. Les prix de Trikker, Condui, Amperio et eendraadschema.app ont été revérifiés sur les sites des éditeurs le 13 novembre 2026. Le reste vient de recherches web et de forums.

| Produit | Forme | Prix relevé | Forces | Faiblesses exploitables |
|---|---|---|---|---|
| **Trikker** | Desktop Windows (macOS en bêta, Apple silicon seulement ; web annoncé) | 45 €/mois ou 360 €/an HTVA, un seul PC ; démo limitée à 5 circuits, 1 page de plan, filigrane ; gratuit pour l'enseignement | Référence du marché depuis plus de 15 ans, connu des organismes, formé dans les écoles | Activation en ligne, licence liée au PC, plus de licence perpétuelle ; aucune vérification de règles observée (`docs/07-releve-trikker.md`) |
| **Condui** (lancé en août 2026) | Web installable, hors-ligne pour les projets locaux | Gratuit (PDF avec filigrane), 20 € par projet, 30 €/mois ou 300 €/an | Lie les deux documents, vérifie les règles en direct, importe les fichiers Trikker, FR/NL/DE | Produit récent, en ligne |
| **Amperio** | Web, compte obligatoire | 39 €/mois au lancement (79 € ensuite), 29 € par projet pour un particulier | Lie les deux documents, vérifie les règles, dossier PDF complet, saisie vocale | En ligne, compte obligatoire |
| **eendraadschema.app** (schemaunifilaire.app) | Web | Gratuit pour 1 schéma de 15 circuits sans filigrane, 24,99 € à vie, 299,90 €/an TVAC | Prix, NL/FR, facturation Peppol | Compte requis pour enregistrer |
| **Schematicals** | Desktop Windows | 250 €/an ou 800 € à vie HTVA | Génère l'unifilaire depuis le plan | Windows seulement, licence par PC |
| **Outils web gratuits** (gratiselektrischeschemas.be, Eendraadschema Community, rgiemaker.be) | Web | Gratuits | Suffisent à un particulier | Projets bénévoles ou d'éditeur inconnu, fiabilité variable |
| **QElectroTech** | Desktop libre, multi-OS | Gratuit | Multi-OS | Outil de dessin générique : pas de modèle d'installation, pas de lien entre les deux documents |
| **Hagercad, eDesign** (fabricants) | Desktop / web | Non trouvé | Tableau et devis d'une marque | Pas de plan de position |

Une saisie pour deux documents, la vérification des règles et le guidage ne distinguent plus le produit : plusieurs concurrents les ont. Ce qui le distingue encore : desktop hors-ligne sans compte ni activation en ligne, sur Windows, macOS et Linux, gratuit pour tous, et des règles citées avec leur article (à confirmer en essayant les concurrents). Ces informations sont à revérifier avant toute communication commerciale.

## Positionnement

1. **Vraiment multi-plateforme** : Windows, macOS et Linux au même niveau dès la première version.
2. **Léger** : installeur d'environ 15 Mo, utilisable sur un portable de dix ans.
3. **Guidé** : un assistant pose des questions simples (pièces, appareils) et propose les circuits ; l'utilisateur n'a pas à savoir dessiner.
4. **Une saisie, deux documents** : on peut commencer par le plan ou par l'unifilaire, les deux restent synchronisés.
5. **Aide à la conformité** : avertissements en langage clair avant le contrôle (« ce circuit a 9 prises, le maximum est 8 »).
6. **Hors-ligne, fichiers locaux** : aucun compte obligatoire pour travailler.

## Ce que le produit n'est pas

- Pas un logiciel de calcul d'installations industrielles (pas de calcul de court-circuit, de sélectivité, de chute de tension avancée). Seule exception, une aide affichée à l'écran : la longueur maximale qu'un disjoncteur protège encore, estimée et jamais imprimée (`docs/adr/0051-aide-longueur-maximale-protegee.md`).
- Pas un outil de CAO généraliste.
- Pas une garantie de conformité : l'organisme agréé reste seul juge. L'application le dit clairement.

## Critères de réussite de la première version

- Un électricien qui découvre l'outil produit le dossier d'une maison type (2 tableaux, 20 circuits, 3 niveaux) en moins de 45 minutes, sans documentation.
- Un particulier termine l'assistant sans aide extérieure dans 8 tests utilisateurs sur 10.
- Le dossier exporté est accepté tel quel lors de contrôles réels par au moins trois organismes différents.

## Modèle économique

Décidé le 26 novembre 2026 (`docs/adr/0027-gratuit-sans-licence.md`) : Unifil est **gratuit pour tous**, sur le web et le desktop, avec toutes ses fonctions et un PDF complet, sans licence ni offre pro. Remplace les deux offres décidées le 11 novembre 2026 (`docs/adr/0008-licence.md`).
