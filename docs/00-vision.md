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

## Concurrence (relevé de novembre 2026, à revérifier)

| Produit | Forme | Prix relevé | Forces | Faiblesses exploitables |
|---|---|---|---|---|
| **Trikker** | Desktop Windows (macOS en bêta) | 45 €/mois ou 360 €/an HTVA ; démo limitée à 5 circuits, 1 page de plan, filigrane | Référence du marché, lie unifilaire et position, connu des organismes | Abonnement jugé cher par les particuliers, Windows surtout, pas de contrôle de règles selon des comparatifs tiers |
| **Schematicals** | Desktop | Jugé cher sur les forums | Génère l'unifilaire depuis le plan | Prix |
| **Condui** | Web | Gratuit | Accessible | Dépend d'une connexion |
| **eendraadschema.app** | Web | Gratuit jusqu'à 15 circuits, puis payant | Simple | Web, limites |
| **QElectroTech** | Desktop open source | Gratuit | Multi-OS, bibliothèque RGIE communautaire | Outil de dessin générique : pas de modèle d'installation, pas de lien entre les deux documents, courbe d'apprentissage |

Ces informations viennent des sites des éditeurs, de comparatifs publiés par des concurrents et de forums (Bricozone, Bouwinfo). Elles sont à confirmer en testant chaque produit avant toute communication commerciale.

## Positionnement

1. **Vraiment multi-plateforme** : Windows, macOS et Linux au même niveau dès la première version.
2. **Léger** : installeur d'environ 15 Mo, utilisable sur un portable de dix ans.
3. **Guidé** : un assistant pose des questions simples (pièces, appareils) et propose les circuits ; l'utilisateur n'a pas à savoir dessiner.
4. **Une saisie, deux documents** : on peut commencer par le plan ou par l'unifilaire, les deux restent synchronisés.
5. **Aide à la conformité** : avertissements en langage clair avant le contrôle (« ce circuit a 9 prises, le maximum est 8 »).
6. **Hors-ligne, fichiers locaux** : aucun compte obligatoire pour travailler.

## Ce que le produit n'est pas

- Pas un logiciel de calcul d'installations industrielles (pas de calcul de court-circuit, de sélectivité, de chute de tension avancée).
- Pas un outil de CAO généraliste.
- Pas une garantie de conformité : l'organisme agréé reste seul juge. L'application le dit clairement.

## Critères de réussite de la première version

- Un électricien qui découvre l'outil produit le dossier d'une maison type (2 tableaux, 20 circuits, 3 niveaux) en moins de 45 minutes, sans documentation.
- Un particulier termine l'assistant sans aide extérieure dans 8 tests utilisateurs sur 10.
- Le dossier exporté est accepté tel quel lors de contrôles réels par au moins trois organismes différents.

## Modèle économique

Décidé le 11 novembre 2026 (`docs/adr/0008-licence.md`), prix non fixé :

- **Offre gratuite**, sur le web et le desktop : toutes les fonctions, mention « Non valable pour le contrôle » sur le PDF. Étudiants et écoles l'utilisent.
- **Offre pro** : abonnement annuel, clé reçue par e-mail et vérifiée sans réseau, non liée à l'ordinateur. Les versions sorties pendant l'abonnement restent acquises.
