# ADR 0002 — Une version web à côté de l'application desktop

- **Statut :** proposé (à confirmer par le prototype de la phase 0)
- **Date :** 2026-11-10
- **Complète :** ADR 0001
- **Section « Offres et limites » remplacée par :** [ADR 0008](0008-licence.md) (11 novembre 2026), elle-même remplacée par [ADR 0027](0027-gratuit-sans-licence.md) (26 novembre 2026) : une seule offre, gratuite, sur les deux cibles

## Contexte

En plus de l'application desktop (Windows, macOS, Linux), on veut proposer une **version web** pour deux offres : une version **étudiante** et un **palier gratuit**. L'équipe reste petite : il n'est pas question de maintenir deux applications.

L'ADR 0001 gardait déjà cette porte ouverte (« le cœur indépendant de Tauri garde ouverte une version web »). Cette décision en fait une exigence, donc une contrainte à respecter dès le prototype.

## Décision

**Une seule base de code, deux enveloppes.**

| Couche | Desktop | Web |
|---|---|---|
| Cœur métier (modèle, commandes, règles, mise en page, PDF) | Rust compilé en natif, appelé par les commandes Tauri | **Le même Rust compilé en WebAssembly**, appelé directement par l'interface |
| Interface | Svelte 5 + TypeScript dans la webview | La même, servie comme site statique |
| Stockage | Fichier local `.unifil` | IndexedDB (enregistrement automatique) + import et export du même fichier `.unifil` |
| Impression | PDF écrit sur disque par le cœur | PDF produit par le cœur en mémoire, proposé au téléchargement |

L'interface ne parle jamais directement à Tauri ni au module WebAssembly : elle passe par une **passerelle** (`CoreBridge`) qui a deux implémentations, choisies à la compilation. C'est le seul endroit où les deux cibles diffèrent.

## Conséquences pour le code

1. **Les crates `core-*` compilent pour `wasm32-unknown-unknown`.** Donc : pas d'accès fichier, pas de réseau, pas de threads, pas d'horloge système dans le cœur. Ces services sont fournis par l'enveloppe (date, lecture et écriture de fichier, polices).
2. **Le PDF est généré en Rust pur**, polices embarquées, pour être identique sur le web et le desktop. Aucune dépendance à une bibliothèque système.
3. **L'intégration continue compile et teste les deux cibles.** Un changement du cœur qui casse la cible WebAssembly bloque la fusion, comme une régression de performance.
4. **Le format de fichier est le même** sur les deux cibles : un projet commencé sur le web s'ouvre dans l'application desktop.
5. **Hors-ligne d'abord reste vrai sur le web** : le site est une application installable (PWA) qui fonctionne sans réseau après le premier chargement. Aucun serveur n'est nécessaire pour dessiner ni pour exporter.

## Offres et limites

> **Remplacé le 11 novembre 2026 par l'[ADR 0008](0008-licence.md)** : deux offres seulement (gratuite sans limite de circuits avec la mention « Non valable pour le contrôle », et pro par licence signée), plus d'offre étudiante distincte. Le principe des droits transmis par l'enveloppe et la limite assumée ci-dessous restent valables. Le texte d'origine est gardé pour l'historique.

Les paliers sont décrits par des **droits** (`Entitlements`) transmis au cœur par l'enveloppe : nombre maximal de circuits, filigrane sur le PDF, mention « non valable pour le contrôle », fonctions réservées. Le cœur applique ces droits ; il ne sait pas d'où ils viennent.

| Offre | Cible | Droits envisagés (à décider) |
|---|---|---|
| Gratuite | Web | Nombre de circuits limité, filigrane sur le PDF |
| Étudiante | Web | Toutes les fonctions, mention « usage pédagogique, non valable pour le contrôle » sur chaque page |
| Professionnelle | Desktop (et web ?) | Tout, sans mention |

**Limite assumée :** sur le web, le cœur tourne chez l'utilisateur. Une limite appliquée côté client peut être contournée par quelqu'un de déterminé. On l'accepte pour le palier gratuit et étudiant : la protection sérieuse (PDF produit par un serveur) contredirait le hors-ligne et la confidentialité des dossiers. À réexaminer si le contournement devient un problème réel.

## Budgets supplémentaires (cible web)

| Mesure | Budget |
|---|---|
| Module WebAssembly du cœur, compressé | ≤ 1,5 Mo |
| JavaScript de l'interface, compressé | ≤ 300 Ko |
| Premier affichage utile sur une connexion moyenne | ≤ 3 s |

Ces chiffres sont des objectifs de départ, à mesurer sur le prototype.

## Risques et parades

| Risque | Parade |
|---|---|
| Une dépendance du cœur ne compile pas en WebAssembly | Compilation des deux cibles dès le premier commit ; choix des dépendances en conséquence (règle « chaque ajout se justifie ») |
| Polices et rendu du texte différents entre cibles | Polices embarquées dans le cœur, mesures de texte faites par le cœur |
| Perte du travail dans le navigateur (données effacées) | Enregistrement automatique + rappel régulier d'exporter le fichier ; export en un clic |
| Poids du module WebAssembly | Budget mesuré en intégration continue ; options de compilation orientées taille |

## Questions ouvertes

Tranchées le 11 novembre 2026 par l'[ADR 0008](0008-licence.md), sauf la dernière :

- ~~Limites exactes de chaque palier~~ : aucune limite de circuits ; la mention sur le PDF sépare les offres.
- ~~Faut-il un compte pour le palier gratuit ?~~ Non, ni pour le gratuit ni pour le pro.
- ~~Vérification du statut étudiant~~ : sans objet, étudiants et écoles utilisent l'offre gratuite.
- L'offre professionnelle existe-t-elle aussi sur le web ? Pas au lancement ; question toujours ouverte.
