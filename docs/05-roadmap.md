# Feuille de route

Les phases sont ordonnées par risque : ce qui peut invalider le projet passe d'abord. Aucune durée n'est donnée tant que la taille de l'équipe n'est pas connue.

## Phase 0 — Lever les risques

| Livrable | Agent principal | Terminé quand |
|---|---|---|
| Sources officielles obtenues et lues ; `01-domaine-rgie.md` avec références exactes | `expert-rgie` | **Fait le 10/11/2026** pour le texte (version 07). Reste : formes des symboles et figures, version NL, relecture par un professionnel (§9 du document) |
| Entretien avec un électricien et un agent de contrôle ; 3 dossiers réels collectés | porteur du projet | Notes versées dans `docs/recherche/` |
| Essai de Trikker (démo) et de deux concurrents | `concepteur-ux` | Liste des irritants et des points forts |
| Prototype technique : 400 points en SVG, glisser et zoom, un PDF avec cartouche, sur les trois systèmes | `architecte-coeur`, `rendu-export`, `qa-performance` | Critères de l'ADR 0001 mesurés ; ADR accepté ou révisé |
| Maquettes cliquables de l'assistant et de l'écran principal, testées avec 5 personnes | `concepteur-ux` | Tâche étalon réussie par 4 personnes sur 5 |

## Phase 1 — Cœur et unifilaire

Modèle, commandes, annuler/rétablir, format de fichier, enregistrement automatique. Vue unifilaire avec mise en page automatique, repérage, propriétés. Vingt symboles les plus courants. Export PDF de l'unifilaire avec cartouche à trois cases.

**Terminé quand** on peut produire l'unifilaire complet d'une maison réelle et l'imprimer.

## Phase 2 — Plan de position et synchronisation

Niveaux, fond de plan importé, pièces simples, liste « à placer », ajout depuis le plan, sélection croisée, légende automatique. Dossier PDF complet.

État au 13 novembre 2026 :

- Réalisé : murs tracés, noms de pièces, liste « à placer », feuille du dossier avec légende (`docs/adr/0009-plan-de-position.md`) ; portes, fenêtres, portes de garage et escaliers, symboles collés au mur (`docs/adr/0013-ouvertures-et-symboles-au-mur.md`) ; plusieurs niveaux (`docs/adr/0014-niveaux-du-plan.md`) ; meubles, escaliers droits, quart tournant et hélicoïdaux, sens des portes (`docs/adr/0017-meubles-escaliers-et-sens-des-portes.md`) ; fond de plan JPEG, PNG ou page d'un PDF d'architecte, mis à l'échelle par deux points, non imprimé (`docs/adr/0018-fond-de-plan.md`) ; murs extérieurs et cloisons (`docs/adr/0019-murs-exterieurs-et-cloisons.md`) ; sélection croisée avec l'unifilaire (`docs/04-ux.md`, « Écran Plan ») ; ajout d'un point depuis le plan, dans un circuit existant (`docs/04-ux.md`, « Écran Plan »).
- Restent : rien de la liste ; le PDF d'architecte en fond est fait le 15 décembre 2026 (vérifié sur le web, pas sur desktop).

**Terminé quand** un dossier complet est soumis à un contrôle réel.

## Phase 3 — Assistant et aide à la conformité

Assistant de démarrage, proposition de circuits, panneau « Prêt pour le contrôle ? » avec les règles vérifiées. Néerlandais. Bibliothèque de symboles complète.

**Terminé quand** un particulier produit un dossier sans aide.

## Phase 4 — Mise sur le marché

Installeurs signés pour les trois systèmes, mise à jour automatique, site, bêta avec dix installateurs, corrections.

Le site vitrine a été commencé en avance, le 12 novembre 2026 : une page en français, construite et vérifiée en local, non publiée, sans montant (`docs/adr/0020-site-vitrine.md`). Restent pour cette phase : les mentions de l'éditeur, l'hébergement, le néerlandais et l'allemand.

## Ensuite

Modèles, liste des circuits, allemand et anglais, symboles personnalisés, domotique, version web de consultation, import d'autres formats.

## Questions ouvertes

Décisions qui reviennent au porteur du projet :

| # | Question | Pourquoi elle compte |
|---|---|---|
| 1 | ~~Nom du produit et extension de fichier~~ Tranché le 24 décembre 2026 : le produit garde le nom « Unifil » et l'extension `.unifil` (`docs/adr/0055-nom-unifil.md`). | Présents dans le code, les installeurs, le format |
| 2 | ~~Modèle économique~~ Tranché le 26 novembre 2026 : gratuit pour tous, sans licence (`docs/adr/0027-gratuit-sans-licence.md`), après deux offres décidées le 11 novembre (`docs/adr/0008-licence.md`, remplacée). Reste ouvert : le financement du projet | Détermine le système de licence et le positionnement face à l'abonnement de Trikker |
| 3 | ~~Code source ouvert ou fermé~~ Tranché le 13 décembre 2026 : code original sous double licence MIT ou Apache-2.0 (`docs/adr/0037-licence-code-source.md`). Les dépendances et la police gardent leurs propres licences ; les figures officielles de référence ne sont pas incluses. | Le dépôt publie le code sans rendre les ressources tierces disponibles sous cette licence |
| 4 | Cible prioritaire : électriciens ou particuliers | Arbitre entre rapidité pour l'expert et guidage pour le novice |
| 5 | Périmètre géographique : Belgique seule, ou Pays-Bas / France / Luxembourg ensuite | Le moteur de règles et les symboles doivent alors être conçus par pays dès le départ |
| 6 | Non-domestique (petits commerces, communs d'immeubles) | Règles et documents différents |
| 7 | Accès à un expert RGIE humain pour valider les règles | Sans lui, l'aide à la conformité ne peut pas être livrée en confiance |
| 8 | Taille de l'équipe et compétences Rust | Conditionne le calendrier et, en dernier recours, le choix de stack |

## Risques principaux

| Risque | Gravité | Parade |
|---|---|---|
| Règle RGIE mal comprise, dossier refusé au contrôle | Élevée | Règles référencées et vérifiées, relecture par un professionnel, mention claire de non-garantie |
| Évolution réglementaire (courant continu, batteries) | Moyenne | Règles et symboles livrés séparément de l'application |
| Rendu ou performances insuffisants sous Linux | Moyenne | Prototype en phase 0, Canvas 2D en repli |
| Outil encore trop compliqué pour le public | Élevée | Tests utilisateurs à chaque phase, assistant |
| Méfiance des organismes face à un format inconnu | Moyenne | S'aligner visuellement sur les dossiers acceptés ; faire valider un exemple par plusieurs organismes |

## Ajout du 10/11/2026 : version web

Une version web (palier gratuit et offre étudiante) s'ajoute à l'application desktop, sur la même base de code (`docs/adr/0002-cible-web.md`). Conséquence pour la phase 0 : le prototype doit compiler le cœur pour les deux cibles dès le départ. Questions ouvertes ajoutées : limites de chaque palier, compte ou non pour le gratuit, vérification du statut étudiant, offre professionnelle sur le web. Le 11 novembre 2026, l'ADR 0008 (`docs/adr/0008-licence.md`) les tranche, sauf l'offre pro sur le web : plus d'offre étudiante distincte, étudiants et écoles utilisent l'offre gratuite. Le 26 novembre 2026, l'ADR 0027 retire l'offre pro : Unifil est gratuit pour tous.
