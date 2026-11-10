# Maquette interactive

Maquette jetable de l'écran principal, pour valider le parcours avec de vrais utilisateurs avant d'écrire l'application. HTML, CSS et JavaScript sans dépendance ni étape de build.

## Lancer

```bash
python -m http.server 4173 --directory maquette
```

Puis ouvrir http://localhost:4173. Prévue pour un écran d'au moins 1280 px de large.

## Ce qu'elle montre

| Étape | Contenu |
|---|---|
| Projet | Mentions du cartouche, avec les champs obligatoires du RGIE ; signature du responsable tracée à la souris ou au doigt (image, pas une signature électronique qualifiée) ; version saisie ou automatique (date et heure de la dernière modification) |
| Installation | Unifilaire dessiné automatiquement : compteur, différentiels, circuits, points. Tout s'ajoute par la bibliothèque de gauche (90 entrées en 13 catégories, recherche, « utilisés récemment »), réglages à droite |
| Plan | Liste « à placer », pose au clic ou au glisser, déplacement des symboles |
| Vérification | Une douzaine de contrôles tirés de `docs/01-domaine-rgie.md` §7, chacun avec son article et un bouton « Voir » |
| Dossier | Pages A4 ou A3 paysage avec le cartouche officiel : unifilaire sur une ou plusieurs feuilles, liste des circuits (repère, nom, différentiel, disjoncteur, câble, pose, contenu), puis plan ; le bouton d'impression produit un PDF par le navigateur |

Principes déjà en place : un seul modèle pour les deux vues, repérage automatique (lettre seule pour un appareil seul, « x3 » pour plusieurs luminaires, interrupteur au repère de ce qu'il commande), annulation de toute action, enregistrement automatique dans le navigateur.

**Ajouter un élément**, deux gestes au choix :

- **Bouton +** : chaque endroit du schéma où l'on peut brancher quelque chose porte un « + » (bout de la ligne d'arrivée, bout de chaque barre de différentiel, bas de chaque circuit, élément sélectionné). Il ouvre une petite bibliothèque limitée à ce qui se branche à cet endroit.
- **Glisser-déposer** depuis la bibliothèque de gauche : les endroits qui acceptent le symbole s'entourent en pointillé pendant le glissement. Lâcher une prise sur une autre prise l'ajoute à son circuit.

| Ce qu'on ajoute | Où il se branche |
|---|---|
| Différentiel | Après le compteur (différentiel de tête) ou sous un différentiel de tête |
| Circuit | Sous un différentiel |
| Prise, luminaire, appareil | Dans un circuit |
| Interrupteur, télérupteur, minuterie… | Sur l'élément commandé |
| Parafoudre | En tête du tableau |

**Bibliothèque** : affichage en liste par défaut (une ligne par symbole, nom sur une ligne), bascule « Liste / Grille » mémorisée, une seule catégorie ouverte à la fois, recherche et titres de catégorie fixes, symboles sans cadre, tri du plus courant au plus rare (estimation à valider en test), panneau repliable par « « ».

**Circuits tout faits** : la catégorie du même nom pose en un geste un disjoncteur, son câble et son premier élément (prises, éclairage, lave-linge, sèche-linge, lave-vaisselle, four, cuisinière, boiler), sous un différentiel. « Borne + différentiel » crée aussi le différentiel 30 mA type B de tête. Ce sont des valeurs de départ usuelles, modifiables ensuite ; la cuisinière s'adapte au raccordement monophasé ou triphasé.

**Réglages rapides** : un clic droit sur un circuit, un différentiel, un élément ou le compteur ouvre une petite fenêtre où chaque valeur principale (calibre, section, sensibilité, nombre…) se change d'un clic sur ◀ ou ▶. Les mêmes réglages restent dans le panneau de droite.

Un clic sur un symbole de la bibliothèque l'ajoute aussi à l'endroit sélectionné, s'il s'y branche.

**Se déplacer dans le schéma et le plan** : molette pour défiler, Ctrl + molette (ou pincement) pour zoomer vers le pointeur, glisser le fond pour déplacer la vue, Ctrl ou Espace + glisser n'importe où, bouton du milieu, Maj + 1 pour tout voir. Les boutons de zoom sont en bas à droite.

**Pose du câble** : dans les réglages d'un circuit, six boutons illustrés reprennent les symboles officiels de la famille C (encastré, tube encastré, apparent, dans un tube, aérien, enterré). Les marques se dessinent le long du départ, avec le nombre de conducteurs et le nom du câble.

**Prises** : une prise a deux réglages distincts. « Prises sur le même socle » (simple, double, triple, quadruple) répète le symbole complet (barre de terre et arc), accolé au précédent, le long de la tige ; « Nombre de socles identiques » répète ce socle et s'écrit « x2 », « x3 »… à côté du symbole. Trois options à cocher complètent le symbole : sécurité enfant, étanche, interrupteur intégré. « Prise double », « triple », « étanche » et « avec interrupteur » de la bibliothèque ne sont que des raccourcis vers une prise déjà réglée. Tout élément peut aussi porter un court texte libre, écrit sous son symbole.

**Éléments identiques** : un élément peut représenter plusieurs prises ou luminaires identiques (1 à 8). On choisit alors de l'afficher comme un seul symbole avec « x4 » ou comme quatre symboles côte à côte sur la même ligne, sous un seul numéro (la colonne du circuit s'élargit) ; dans les deux cas ils partagent le même repère et chacun se place sur le plan.

**Compteur** : un clic dessus règle le raccordement (monophasé 230 V, triphasé 3 x 230 V sans neutre, triphasé 3 x 400 V + N) et son intensité. Le nombre de pôles affiché, le câble des circuits triphasés (4G ou 5G) et le cartouche suivent.

Le projet d'exemple contient volontairement une erreur (disjoncteur 25 A sur du 2,5 mm²) et un numéro de TVA manquant, pour montrer l'écran de vérification.

## Ce qu'elle ne fait pas

- Le plan du logement est fixe : pas de dessin de pièces, pas d'import de fond de plan, un seul niveau.
- Pas d'assistant de démarrage, un seul tableau.
- Pagination de l'unifilaire en largeur seulement : au-delà d'une douzaine de circuits, le schéma se répartit sur plusieurs feuilles (coupure entre différentiels, renvois « Suite page n », aperçu du saut de page en pointillé dans l'éditeur). Saut manuel possible : la case « Commencer une nouvelle feuille à ce circuit » dans les réglages d'un circuit. Un circuit de plus de 8 lignes ne se coupe pas : la feuille rétrécit. En A3, une feuille accepte environ 40 % de circuits en plus.
- 90 entrées de bibliothèque, dont 26 symboles absents du tableau 2.23 (alarme, parlophonie, domotique, modulaire : des cases à deux lettres expliquées en légende), redessinées à la main ; proportions non validées. La planche complète se consulte sur http://localhost:4173/symboles.html.
- Les interrupteurs ne sont pas des éléments autonomes : ils se rattachent au point lumineux qu'ils commandent.
- Appareils de tableau : télérupteur, minuterie, interrupteur horaire et contacteur se rattachent au point qu'ils commandent et se dessinent sur son départ ; le parafoudre se pose en tête du tableau. Ils n'apparaissent pas sur le plan. Pas encore de transformateur de sonnerie ni d'appareil commun à plusieurs points.
- Les symboles hors tableau officiel (batterie, hotte, pompe à chaleur, prise TV, contacteur, parafoudre…) sont expliqués dans une légende imprimée en bas de chaque page où ils apparaissent. Les symboles officiels n'y figurent pas, et le texte de la légende n'est pas modifiable.
- Français seulement. Pas testée au clavier seul ni avec un lecteur d'écran.
- Testée dans le navigateur intégré (Chromium) uniquement.
- Le code n'est pas celui de l'application : l'architecture cible est dans `docs/03-architecture.md`.

## Tâche à donner en test utilisateur

« Vous venez d'ajouter une prise dans le garage et un point lumineux dans la chambre. Mettez le dossier à jour et imprimez-le. » Noter : réussite sans aide, durée, endroits où la personne hésite.
