# Spécification fonctionnelle

Priorités : **V1** = indispensable à la première version vendable · **V1.x** = juste après · **Plus tard**.

## 1. Projet

| Fonction | Priorité |
|---|---|
| Créer un projet : adresse, type de raccordement (1N230 V, 3×230 V, 3N400 V), client, installateur | V1 |
| Profil installateur mémorisé (coordonnées, n° TVA, logo) et réutilisé dans chaque projet | V1 |
| Enregistrement automatique en continu, récupération après plantage | V1 |
| Projets récents, duplication d'un projet comme point de départ | V1 |
| Modèles (« maison 3 chambres », « appartement ») | V1.x |
| Versions du dossier (v1 avant contrôle, v2 après remarques) avec date | V1 |

## 2. Assistant de démarrage

Parcours en questions simples, sans vocabulaire technique :

1. Quel logement ? Combien de niveaux ?
2. Quelles pièces à chaque niveau ?
3. Dans chaque pièce : combien de prises, de points lumineux, quels appareils (cuisinière, lave-linge…) ?
4. Y a-t-il des panneaux solaires, une borne de recharge, une batterie ?

L'assistant propose ensuite une répartition en circuits, avec protections et sections, que l'utilisateur ajuste. Il applique les règles vérifiées de `docs/01-domaine-rgie.md` §7 : 8 socles au plus par circuit, circuits dédiés (lave-linge, lave-vaisselle, sèche-linge, cuisinière, taque, four, appareils de 2600 W et plus), deux circuits d'éclairage au moins, 8 circuits au plus par différentiel 30 mA, calibres du tableau 4.11. Il produit un unifilaire complet et un plan avec les points à placer. **V1.**

## 3. Schéma unifilaire

| Fonction | Priorité |
|---|---|
| Mise en page automatique : l'utilisateur ajoute des éléments, il ne trace pas de traits | V1 |
| Arborescence : arrivée → compteur → différentiel général → différentiels → disjoncteurs → circuits → points | V1 |
| Plusieurs tableaux, tableaux secondaires | V1 |
| Propriétés par élément : calibre, courbe, pôles, sensibilité et type de différentiel, type et section de câble | V1 |
| Repérage automatique conforme à 3.1.2.1 a : lettre majuscule par circuit, numéro d'ordre des points depuis la protection, un numéro par dérivation (`docs/adr/0043-un-numero-par-derivation.md`) ; un interrupteur porte le numéro de ce qu'il commande. Renumérotation en un clic | V1 |
| Mention « partie ancienne » sur les parties antérieures au 1/10/1981 | V1 |
| Mode de pose de chaque canalisation (exigé par 3.1.2.2 a) | V1 |
| Boîtes de connexion et de dérivation (exigées sur les deux documents) | V1 |
| Glisser un point d'un circuit à un autre, réordonner les circuits, dupliquer un circuit (fait le 11 novembre 2026 ; pas encore d'un tableau à l'autre) | V1 |
| Pagination automatique quand le schéma dépasse la page | V1 |
| Commandes : va-et-vient, télérupteurs, minuteries, contacteurs jour/nuit | V1 |
| PV, onduleur, batterie, borne de recharge | V1 |
| Domotique (modules, bus) | V1.x |
| Texte libre et annotations | V1 |

## 4. Plan de position

| Fonction | Priorité |
|---|---|
| Un plan par niveau | V1 |
| Fond de plan importé (image JPEG ou PNG, ou une page d'un PDF d'architecte) avec mise à l'échelle par deux points (`docs/adr/0018-fond-de-plan.md`) | V1 |
| Dessin simple de pièces : rectangles et murs aimantés, portes, fenêtres | V1 |
| Liste « à placer » : chaque point de l'unifilaire non encore posé ; glisser-déposer sur le plan | V1 |
| Ajouter un point directement sur le plan : il apparaît dans l'unifilaire, dans le circuit choisi | V1 |
| Repères affichés automatiquement, déplaçables pour la lisibilité (fait le 13 décembre 2026, `docs/adr/0040-plan-a-l-echelle-du-papier.md`) ; rangés d'eux-mêmes pour ne rien toucher (fait le 14 décembre 2026, `docs/adr/0042-rangement-des-reperes.md`) | V1 |
| Dossier : l'éclairage de chaque niveau sur une feuille à part, en option (fait le 14 décembre 2026, `docs/adr/0041-eclairage-a-part-sur-le-plan.md`) | V1 |
| Liaison visuelle interrupteur → points lumineux commandés | V1.x |
| Tracé des câbles | Plus tard |
| Import DXF / DWG | Plus tard |

## 5. Synchronisation des deux vues

- Sélectionner un élément dans une vue le met en évidence dans l'autre (fait le 13 novembre 2026 pour les points et les tableaux, `docs/04-ux.md`, « Écran Plan »).
- Supprimer un point le retire des deux ; l'application demande confirmation en indiquant où il apparaît.
- Un indicateur permanent compte les points non placés sur le plan.

## 6. Aide à la conformité

- Panneau « Prêt pour le contrôle ? » : liste de points à corriger, en langage clair, chacun cliquable pour aller à l'élément.
- Trois gravités : à corriger, à vérifier, conseil.
- Chaque message cite la règle et propose une correction en un clic quand c'est possible.
- Mention permanente : l'outil aide, l'organisme agréé décide.
- Les règles viennent de `docs/01-domaine-rgie.md` et ne sont activées qu'une fois vérifiées. **V1 : cohérence des deux documents, mentions du cartouche, et les règles vérifiées à cette date.**

## 7. Export du dossier

### Contenu du PDF

1. Page de garde (optionnelle) : adresse, parties, sommaire, version.
2. Schéma(s) unifilaire(s), un tableau par page ou en continu.
3. Plan(s) de position, un niveau par page.
4. Légende des symboles utilisés (automatique, limitée aux symboles présents). Le RGIE ne l'exige que pour les symboles absents du tableau 2.23 ; elle est fournie pour tous par lisibilité.
5. Liste des circuits (tableau récapitulatif : repère, désignation, protection, câble, nombre de points). V1.x.
6. Images 3D de l'installation (option, décochée au départ) : chaque niveau, puis chaque pièce de jour et de nuit, à la fin du dossier (`docs/adr/0054-images-3d-dans-le-dossier.md`).

### Cartouche (sur chaque page, sauf celles des images 3D)

Trois cases distinctes, plus un bloc d'identification :

| Case | Champs |
|---|---|
| **Client** | Nom, adresse de l'installation, adresse de contact si différente, EAN (facultatif) |
| **Installateur** | Entreprise, responsable, adresse, téléphone, e-mail, n° TVA / BCE, logo, zone de signature |
| **Organisme de contrôle** | Nom de l'organisme, agent, date, n° de procès-verbal, zone de cachet et de signature. Laissée vide par défaut pour être complétée à la main ; pré-remplissable |
| **Identification** | Titre du document, tension et nature du courant, schéma de liaison à la terre, n° de document, version, date, page x / y |

Ce que le RGIE impose (Livre 1, 3.1.2 et 3.1.2.1 a, voir `docs/01-domaine-rgie.md` §2) et qui ne peut donc pas être masqué :

- nom, qualité et n° de TVA du responsable de l'exécution des travaux, sur les schémas et les plans ;
- adresse de l'installation ;
- numéro, version et date de version du document ;
- tension et nature du courant, sur l'unifilaire ;
- emplacements de **signature et de date pour le responsable des travaux et pour l'organisme agréé**, qui signent en cas de conformité.

Le nom du client, l'EAN, le logo, le n° de procès-verbal et la liaison à la terre sont facultatifs et masquables. L'export est bloqué, avec un message clair, tant qu'une mention obligatoire manque. La disposition exacte du cartouche est à valider sur des dossiers réels.

### Formats

| Fonction | Priorité |
|---|---|
| PDF vectoriel A4 et A3, portrait et paysage | V1 |
| Impression directe | V1 |
| Aperçu avant export identique au PDF | V1 |
| PNG / SVG par page | V1.x |
| Signature dessinée ou image importée | V1.x |
| DXF | Plus tard |

## 8. Transverse

| Fonction | Priorité |
|---|---|
| Annuler / rétablir illimité, sur toute action | V1 |
| Français, néerlandais | V1 |
| Allemand, anglais | V1.x |
| Thème clair, contraste élevé, taille d'interface réglable | V1 |
| Mise à jour automatique signée, avec mise à jour séparée des règles et symboles | V1 |
| Symboles personnalisés avec légende | V1.x |
| Export vers Trikker (`.trik`), dans un seul sens | Fait le 30 novembre 2026, ouverture dans Trikker à vérifier ([ADR 0029](adr/0029-export-trikker.md), `docs/08-export-trikker.md`) |
| Import de fichiers Trikker | Fait le 13 décembre 2026, schéma et plan de position : toujours un nouveau projet, ce qui diffère est approché et signalé ; fonds de plan et images non repris ([ADR 0030](adr/0030-import-trikker.md)) |
| Synchronisation cloud, travail à plusieurs | Plus tard |

## 9. Hors périmètre

Calculs de court-circuit et de sélectivité (sauf l'aide de longueur maximale protégée, à l'écran seulement, `docs/adr/0051-aide-longueur-maximale-protegee.md`), installations industrielles et haute tension, chiffrage et devis, gestion de chantier.
