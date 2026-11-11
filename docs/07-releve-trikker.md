# Relevé de Trikker et écarts avec la maquette

Relevé fonctionnel fait en pilotant l'application à l'écran. On note des **fonctions et des comportements** ; ni l'interface, ni les textes, ni les dessins de Trikker ne sont repris.

## 0. Conditions du relevé

| | |
|---|---|
| Version observée | **Trikker v2.0.2 Bêta** (installée sous le nom « Trikker Beta », éditeur Bluebits) |
| Type de licence | **Version éducative** (valable jusqu'au 30/09/2027) |
| Date | 10 novembre 2026 |
| Durée | Environ 10 minutes d'exploration, sur un document d'essai vierge |
| Langue de l'interface | Français |

Conséquences de la licence éducative, vues à l'écran : les champs « Client » et « Adresse de l'installation » sont grisés, chaque page imprimée porte un filigrane et un tampon « non valable pour le contrôle », et la case adresse du cartouche est remplacée par une mention de l'éditeur. Le comportement d'une licence professionnelle sur ces points n'a donc **pas** été vu.

Méthode : un nouveau document a été ouvert dans une seconde fenêtre, deux circuits y ont été dessinés (2 prises ; 1 interrupteur + 1 point lumineux), un mur et trois symboles posés sur le plan, puis la fenêtre a été fermée **sans enregistrer**. Le document non enregistré qui était déjà ouvert dans une autre fenêtre n'a pas été touché. Aucun fichier n'a été écrit, aucun paramètre ni aucune licence modifié, aucun lien ouvert.

Second relevé, **11 novembre 2026** : un plan plus élaboré fourni par l'utilisateur (une maison en triphasé, plusieurs tableaux, un plan de position dessiné) a été étudié **par la structure de son fichier**, pas à l'écran : la prise de contrôle de l'ordinateur n'était pas disponible dans la session. Le fichier est du XML lisible ; seuls les noms d'éléments, d'attributs et les valeurs énumérées (calibres, types, modes de pose) ont été lus. Aucune donnée personnelle (client, adresses, téléphone, EAN) n'est reprise ici. Le fichier n'a été ni ouvert dans Trikker ni modifié. Détails au § 8.

Légende : **Vu** = observé à l'écran · **Fichier** = lu dans le fichier enregistré d'un plan réel · **Déduit** = déduit d'un libellé, d'une icône ou d'un nom d'élément, sans essai · **Non exploré**.

## 1. Organisation générale

- **Vu.** Six onglets fixes, sans notion d'étapes ni d'assistant : Document, Schéma unifilaire, Plan de position, Liste des matériaux, Imprimer, Extra. On passe librement de l'un à l'autre.
- **Vu.** Onglet Document : Nouveau, Ouvrir, Enregistrer, Enregistrer sous, Exporter, Quitter ; puis trois blocs de coordonnées : client (nom, n° d'entreprise, adresse, téléphone, GSM, e-mail, EAN, case « même adresse que le client » pour l'installation), installateur (le titulaire de la licence, ou « autre personne »), organisme de contrôle (avec une recherche dans une liste et un bouton pour vider).
- **Vu.** Un document = un fichier (extension `.trik` d'après la fenêtre d'export). Enregistrement manuel ; à la fermeture, question « enregistrer ? » (Oui / Non / Annuler). Pas d'enregistrement automatique visible.
- **Vu.** Plusieurs fenêtres de l'application peuvent être ouvertes en même temps, chacune avec son document.
- **Vu.** Annuler / rétablir en haut à droite, sur tous les onglets.
- **Vu.** Versions : dans l'onglet Imprimer, un champ « version manuelle » ou une « version automatique » horodatée (date et heure). Pas d'historique de versions ni de comparaison.
- **Non exploré.** Liste de projets récents, modèles de projets, fenêtre Ouvrir.

## 2. Schéma unifilaire

### Ajouter des éléments

- **Vu.** Un document neuf n'est pas vide : il contient déjà une prise de terre avec barrette, un câble d'arrivée, un différentiel général 300 mA type A et un jeu de barres.
- **Vu.** Deux modes exclusifs : **Dessiner** et **Sélectionner**.
- **Vu.** En mode Dessiner, on choisit un symbole dans la bibliothèque de gauche ; le schéma affiche alors des **points d'insertion** (petits cercles) uniquement aux endroits où ce symbole peut se brancher. Un clic sur un point insère le symbole. Les points changent selon le symbole choisi. C'est le même principe que les « + » de la maquette, mais piloté par le symbole choisi d'abord.
- **Vu.** La bibliothèque propose des **ensembles tout faits** : « disjoncteur + câble + prise », « disjoncteur + câble », « interrupteur + point lumineux », « double allumage », « différentiel + tableau », « compteur + câble d'arrivée + disjoncteur de tête ». Un clic crée un circuit complet.
- **Vu.** Beaucoup de lignes de la bibliothèque ont des **variantes prédéfinies** (panneau latéral) : disjoncteurs de 2 A à 63 A, différentiels 30 / 300 mA en 2P / 4P et 40 / 63 A, câbles 3G et 5G de 1,5 à 16 mm², compteur avec arrivée 4×10 / 4×16 / 4×25.
- **Vu.** Mise en page automatique : les circuits se rangent seuls le long du jeu de barres et le schéma se redispose à chaque ajout. Une case « Dessiner librement » existe (**non essayée**).
- **Vu** (dans le document déjà ouvert, sans y toucher) : un circuit peut porter plusieurs rangées de points numérotées, chacune avec plusieurs prises côte à côte.

### Ce qui est automatique

- **Vu.** Lettre de circuit (A, B…) attribuée à la création ; numéro des points dans le circuit ; l'interrupteur et le point lumineux qu'il commande portent le même numéro.
- **Vu.** Le câble et la protection viennent avec l'ensemble choisi (par exemple 20 A + 3G2,5 pour les prises, 16 A + 3G1,5 pour l'éclairage) ; ce sont des valeurs par défaut, pas un calcul.
- **Vu.** Option permanente « nom du circuit sur le schéma ».

### Réglages par élément

- **Vu.** En mode Sélectionner, un clic sélectionne l'élément, un autre clic la branche entière. Actions : effacer, copier, déplacer, monter / descendre, mettre en favori.
- **Vu.** Panneau de propriétés à gauche, par groupes :
  - *Circuit* : repère (lecture seule), repère imposé, nom du circuit, phase, sous-circuit (automatique ou forcé), marquage du différentiel.
  - *Disjoncteur / différentiel* : courant nominal, courbe, nombre de pôles, pouvoir de coupure, sensibilité, type de différentiel, sélectif, déclencheur à maximum de courant, normalement fermé, adresse, fonction domotique.
  - *Câble* : type, section, nombre de conducteurs, conducteur de protection, neutre, couleurs des conducteurs, dans un conduit, mode de placement, classe de réaction au feu, façon d'indiquer le nombre de conducteurs, **longueur** (sur le schéma + supplément pour la liste des matériaux).
  - *Prise* : nombre, sécurité enfant, semi-étanche, interrupteur intégré, transformateur intégré, dans un tableau, texte libre, adresse.
  - *Mise en page* : démarrer sur une nouvelle page, orientation par rapport au câble, position de l'adresse et du repère.
  - *Liste des matériaux* : inclure ou non l'élément.
- **Vu.** Clic droit sur un élément : petit tableau des propriétés principales avec des flèches ◀ ▶ pour passer à la valeur précédente / suivante (calibre 20 → 25 → 32 en deux clics).

### Plusieurs tableaux

- **Déduit.** La bibliothèque contient un ensemble « différentiel + tableau électrique » et une propriété « dans un tableau électrique » ; le manuel n'a pas été ouvert et la création d'un second tableau n'a pas été essayée.
- **Fichier** (11 novembre 2026). Sous-tableaux imbriqués sur trois niveaux, chacun alimenté par un disjoncteur et un câble du tableau au-dessus ; réseau 3 × 230 V (§ 8).
- **Non exploré.** La façon de créer un sous-tableau à l'écran.

## 3. Bibliothèque de symboles

- **Vu.** Unifilaire : **13 onglets** à icône, sans titre texte. Contenu approximatif (lignes de premier niveau, hors variantes) :

| Onglet | Contenu observé | Lignes |
|---|---|---|
| 1 | Dessin libre : trait, cadre pointillé, texte | 3 |
| 2 | Protection et arrivée : disjoncteurs, différentiels (avec ou sans tableau), jeu de barres, fusibles, câbles, sectionneur, terre, compteur | 13 |
| 3 | Prises : simple à quadruple, variantes, circuits prises tout faits, boîte | 12 |
| 4 | Éclairage : interrupteurs, points lumineux, tubes, circuits éclairage tout faits, ensembles interrupteur + lampe | 12 |
| 5 | Commande à distance : boutons-poussoirs, télérupteur, minuterie, transformateur | 10 |
| 6 | Appareils modulaires : relais, télérupteur, minuterie, thermostat, horloge, contacteurs | 11 |
| 7 | Électroménager : cuisinière, four, lave-linge, sèche-linge, frigo, congélateur, hotte… | 15 |
| 8 | Courant faible : sonnerie, transformateur, prise TV / données, haut-parleur… | 9 |
| 9 | Alarme, détection, parlophonie, centrale, câbles de signal | 13 |
| 10 | Domotique : circuits avec module, entrées / sorties, variateurs | 11 |
| 11 | Énergie : panneaux, **batterie**, **onduleur**, **borne de recharge**, pompe à chaleur, chauffage, chauffe-eau, moteur, pompe, vanne | 14 |
| 12 | Copies / presse-papiers (vide dans un document neuf) | 0 |
| 13 | **Favoris**, avec un bouton « importer un symbole » | 0 |

  Soit **environ 120 lignes**, et nettement plus en comptant les variantes (plusieurs centaines de combinaisons).
- **Vu.** Chaque ligne a une infobulle qui décrit l'élément en clair (« Disjoncteur – 3000 – 2P – C 20A + Câble – VOB 3G2,5 (dans un conduit) + Prise – sécurité enfant »).
- **Vu.** Pas de champ de recherche dans la bibliothèque. Le bouton « Rechercher » de la barre sert à retrouver un élément dans le schéma (**non essayé**).
- **Vu.** Favoris : bouton dédié sur l'élément sélectionné ; onglet Favoris.
- **Déduit.** Symboles personnalisés : bouton « importer un symbole » (format non vérifié).
- **Non exploré.** « Aperçu des symboles » de l'onglet Extra (planche complète).

## 4. Plan de position

- **Vu.** Surface de dessin quadrillée avec repères de format A4 et A3 ; options « afficher la grille », « coller à la grille », « coller aux murs ».
- **Vu.** **Plusieurs pages** de plan (ajouter, supprimer, précédente / suivante) et une fenêtre « Pages » pour les ordonner, les titrer et réduire le cadre. Il n'y a pas de notion d'étage : un étage = une page à laquelle on donne un titre.
- **Vu.** Outils d'architecture : mur (épaisseur réglable, 200 par défaut), mur courbe, fenêtre, porte, autres ouvertures, escalier droit et en colimaçon, rectangle, zone pleine, lignes, épaisseur et couleur de trait.
- **Vu.** **Import d'un dessin** comme fond (bouton dédié). Les formats acceptés n'ont pas été vérifiés (la fenêtre de choix de fichier n'a pas été ouverte).
- **Vu.** **Cotes** : six styles (mm, cm, m, avec ou sans unité).
- **Vu.** Bibliothèque de **mobilier et sanitaires** (baignoire, douches, WC, lavabos, évier, voiture, lits) et de **noms de pièces** prêts à poser (cave, rez-de-chaussée, étages, grenier, garage, salon, cuisine, chambre…), plus du texte libre en trois tailles.
- **Vu.** Symboles électriques généraux propres au plan : tableau, terre, barrette, boîte, centrale, haut-parleur…
- **Vu. Lien avec l'unifilaire :** un onglet par circuit (A, B…) liste les points du circuit. On clique un point puis l'endroit du plan ; le point posé devient grisé dans la liste. Sur le plan il porte son repère complet (« A1 », « B1 »). Cases « lettrer » et « numéroter » par page.
- **Vu.** Sur un symbole posé : angle, rotation de 90°, miroirs, position du repère et du texte ; bouton « rechercher sur le schéma unifilaire » qui renvoie à l'élément correspondant.
- **Vu.** Échelle : un réglage « Auto » en bas de la fenêtre et quatre indicateurs de mesure (**non explorés**).
- **Non vu.** Tracé des câbles sur le plan, liaison interrupteur → lampe, compteur de points restant à placer, ajout d'un point depuis le plan vers l'unifilaire.

## 5. Vérifications

- **Vu.** Aucun écran ni panneau de vérification. Essai : disjoncteur passé à 32 A sur un câble 3G2,5 → **aucun avertissement**, ni sur le schéma, ni dans l'onglet Imprimer, ni dans l'aperçu.
- **Vu.** L'aide à la conformité est indirecte : valeurs par défaut cohérentes dans les ensembles tout faits, et points d'insertion qui empêchent de brancher un symbole au mauvais endroit.
- **Vu.** Aides : infobulles ; dans Extra, « manuel de l'utilisateur », « aperçu des symboles », « aide à distance » (**non ouverts**).
- **Non exploré.** Un éventuel contrôle au moment de l'impression réelle ou de l'enregistrement.

## 6. Export et impression

- **Vu.** Onglet Imprimer avec aperçu en direct et fenêtre « aperçu avant impression » page par page.
- **Vu.** Formats de papier : **A4 et A3**. Pages en paysage dans l'aperçu ; pas de choix d'orientation visible.
- **Vu.** Contenu au choix, par cases à cocher : schéma unifilaire (pages coupées **automatiquement ou à la main**), plan de position, **liste des circuits** (ordre du schéma ou alphabétique), **liste des matériaux**.
- **Vu.** Avec le document d'essai : 3 pages (unifilaire, plan, liste des circuits), numérotées « p. x/y ».
- **Vu.** Cartouche en bas à droite de chaque page, trois cases : adresse de l'installation · installateur (nom, adresse, téléphone, e-mail, n° d'entreprise) · identification (page, titre de la page, tension). Options : date, tension (liste, par exemple « 2 × 230 V ~ 50 Hz »), schéma de mise à la terre, version, **infos supplémentaires** en texte libre.
- **Vu.** **Signatures** du propriétaire et de l'installateur, enregistrables dans le document (bouton « modifier », « pas de signature »).
- **Vu.** L'organisme de contrôle se saisit dans l'onglet Document ; sa présence dans le cartouche n'a pas été observée (champs laissés vides).
- **Vu.** Pas de page de garde, pas de légende des symboles sur les pages d'essai.
- **Vu.** Liste des matériaux : tableau description / nombre / longueur, regroupé par article identique, avec option d'afficher le symbole de chaque ligne et bouton d'export (**format non vérifié**).
- **Vu.** Export « vers un logiciel externe » : fichier de projet pour un logiciel de domotique partenaire, et image PNG du plan comme fond pour deux générations d'un système domotique. Pas d'export DXF / DWG visible.
- **Non exploré.** Export PDF proprement dit (passe par l'impression, aucun fichier n'a été écrit), étiquettes de tableau, devis. Aucune de ces deux dernières fonctions n'apparaît dans les onglets.

## 7. Divers

| Sujet | Constat |
|---|---|
| Langues | Interface en français. **Non exploré** : choix de langue (dans « Configuration », non ouverte) |
| Modèles de projets | Non vus. Le document neuf contient seulement l'arrivée et le différentiel général |
| Raccourcis | Échap ferme les menus. **Non explorés** pour le reste |
| Annulation | **Vu** : annuler / rétablir |
| Copier-coller | **Vu** : copier, déplacer, coller ; onglet presse-papiers dans la bibliothèque |
| Import / export de données | **Vu** : export domotique et image du plan, export de la liste des matériaux. Import : dessin de fond et symbole |
| Hors ligne | **Déduit** : application installée localement, fichiers locaux. Licence liée à l'ordinateur ; comportement sans réseau non testé |
| Photovoltaïque, batterie, borne | **Vu** : symboles panneaux, batterie, onduleur AC/DC, borne de recharge, pompe à chaleur. Pas d'assistant ni de règle associée observés |
| Domotique | **Vu** : onglet dédié, propriété « fonction domotique » et « adresse » sur presque tous les éléments |

## 8. Ce que montre un plan réel (fichier, 11 novembre 2026)

Plan d'une maison en **3 × 230 V**, avec un tableau principal et quatre sous-tableaux, une quarantaine d'éléments électriques et un plan de position dessiné. Tout ce qui suit est **Fichier** sauf mention contraire. Les noms d'éléments du format sont donnés entre parenthèses pour retrouver la source ; ce ne sont pas des textes d'interface.

### Un arbre, pas une liste de circuits

- Le schéma est enregistré comme **un arbre de nœuds** : chaque élément (câble, disjoncteur, tableau, prise, interrupteur, point lumineux, appareil, relais, détecteur, terre, note) a des enfants. Le circuit n'est pas un objet à part : c'est la branche qui part d'un disjoncteur.
- **Arrivée complète** : câble d'arrivée → disjoncteur de branchement (pouvoir de coupure 10 kA) → compteur → câble → différentiel général → tableau.
- **Sous-tableaux imbriqués** (`Verdeelbord`) : un tableau est l'enfant d'un disjoncteur d'un autre tableau, sur **trois niveaux** dans ce plan (tableau principal → sous-tableau → sous-sous-tableau). Le câble d'alimentation d'un sous-tableau est un câble comme un autre (type, section, nombre de conducteurs, pose).
- **Câble par tronçon** (`Leiding`) : un câble peut suivre un autre câble (dérivation) ou partir d'un interrupteur. Dans un même circuit d'éclairage, un interrupteur alimente deux tronçons qui vont chacun à un point lumineux : **un interrupteur commande plusieurs points**, et le câble de chaque tronçon a ses propres réglages.
- **Chaînes de commande réelles** : va-et-vient → va-et-vient → point ; va-et-vient → permutateur → va-et-vient → point ; double va-et-vient ; double allumage. Chaque interrupteur est un nœud, pas un attribut du point.
- **Détecteur → relais minuterie → point lumineux** : la commande passe par un appareil modulaire dessiné dans la branche.
- **Appareil branché sur une prise** (`Toestel` enfant de `Contactdoos`) : par exemple une machine raccordée sur sa prise dédiée.

### Réglages enregistrés

| Élément | Réglages présents dans le fichier |
|---|---|
| Document | réseau (« 3 × 230 V ~ 50 Hz »), langue, **version automatique horodatée**, date, utilisateur |
| Client | adresse du client et **adresse du chantier distincte** |
| Installateur, organisme de contrôle | nom, adresse ; légende libre pour l'installateur |
| Disjoncteur | calibre (16, 20, 32, 40 A), **courbe** (C), **pouvoir de coupure** (3 kA, 10 kA), **repère imposé**, nom du circuit, sous-circuit automatique ou forcé |
| Différentiel | même élément que le disjoncteur avec une sensibilité (300, 30 et **10 mA**) et un type (A) : un disjoncteur peut porter la fonction différentielle |
| Câble | type (XVB, EXVB, et des combinaisons conduit + fil : « ICTA - VOB », « ICTA - XVB »), section (2,5 à 10 mm²), **nombre de conducteurs** (3, 4), **conducteur de protection oui / non**, **classe de réaction au feu** (Cca), **dans un conduit**, pose (encastré, en saillie, **enterré**) |
| Prise | nombre par boîtier (2, 4), sécurité enfant, nom du circuit, repère imposé, largeur de dessin |
| Point lumineux | nombre (3, 4, 5), **spot**, applique murale |
| Interrupteur | simple, va-et-vient, permutateur, double va-et-vient, double allumage |
| Appareil | cuisinière, four, lave-vaisselle, lave-linge, séchoir |
| Relais | minuterie |
| Note | **texte libre** avec largeur, hauteur et taille de texte ; neuf notes posées librement sur le schéma, et une note attachée à chacune des huit prises d'un circuit (repère de pièce ou d'usage) |
| Repère de renvoi (`Mark`) | paires de repères liées entre elles (l'un marqué « principal »), sur le compteur et un disjoncteur. **Déduit** : renvoi d'un endroit du schéma à un autre, par exemple une coupure manuelle entre deux pages |

- Aucune coordonnée n'est enregistrée pour les éléments du schéma : seule une largeur par élément. **Déduit** : la mise en page de l'unifilaire est toujours calculée, même sur un plan élaboré ; « dessiner librement » n'a pas servi ici.
- Ni la liste des circuits, ni la liste des matériaux, ni les signatures ne sont dans le fichier (zone de fichiers joints vide). **Déduit** : les listes sont calculées à l'impression.

### Plan de position

- Une seule page de **22 m × 15 m** (unités en millimètres). **Fichier** : le plan entier tient sur une page ; pas de niveaux dans ce plan.
- Éléments d'architecture, chacun avec deux points (début, fin) : **murs** (13), **portes** (9, ouverture à gauche ou à droite, miroir), **fenêtres** (7), **porte de garage**, **escaliers** (2, avec largeur), **rectangle** (avec remplissage).
- **Images importées** (`Figuur`) : deux images PNG **incorporées dans le fichier** (en base64), avec largeur, hauteur et angle. **Déduit** : fond de plan ou dessin importé, gardé dans le projet pour qu'il s'ouvre ailleurs.
- **Points posés** : 17 symboles placés, chacun relié à un nœud de l'unifilaire par son identifiant, avec une position et une **rotation libre** (0°, 90°, 180°, 270°). Le plan ne contient donc pas de copie des points : il ne stocke que leur position. C'est le même principe que la règle « un seul modèle » d'Unifil.

## 9. Tableau comparatif (maquette, 10 novembre 2026)

Comparaison faite avec la maquette, avant le prototype. La comparaison avec le prototype est au § 10.

| Fonction | Trikker | Maquette | Écart |
|---|---|---|---|
| Unifilaire à mise en page automatique | Oui | Oui | Aucun |
| Ajout aux seuls endroits valides | Oui (symbole d'abord, puis point d'insertion) | Oui (« + » d'abord, ou glisser-déposer) | Équivalent ; la maquette offre deux gestes |
| Ensembles tout faits (protection + câble + point) | Oui, nombreux | Non : circuit puis points | **Trikker en avance** |
| Variantes prédéfinies (calibres, sections) | Oui | Réglages à droite seulement | Trikker plus rapide à la pose |
| Changement rapide d'une valeur (clic droit, ◀ ▶) | Oui | Non | **Trikker en avance** |
| Repérage automatique lettre + numéro | Oui | Oui (« x3 », lettre seule…) | Équivalent ; maquette plus fine |
| Nom de circuit, phase, sous-circuit | Oui | Non | **Manque** |
| Compteur mono / triphasé | Oui (variantes d'arrivée, 2P / 4P) | Oui, avec câbles et cartouche qui suivent | Maquette plus cohérente |
| Mode de pose du câble | Oui (liste + « dans un conduit ») | Oui (six boutons illustrés) | Équivalent |
| Longueur de câble | Oui | Non | **Manque** |
| Couleurs des conducteurs, classe de réaction au feu | Oui | Non | Manque (secondaire) |
| Plusieurs tableaux | Probable (non essayé) | Non, un seul | **Manque** |
| Texte libre, traits, cadres sur l'unifilaire | Oui | Non | **Manque** |
| Taille de la bibliothèque | ≈ 120 lignes + variantes, 11 familles utiles | 59 symboles, 9 catégories | **Manque** (alarme, parlophonie, domotique, modulaire) |
| Recherche dans la bibliothèque | Non | Oui | **Maquette en avance** |
| Utilisés récemment | Non | Oui | **Maquette en avance** |
| Favoris | Oui | Non | Manque |
| Symboles personnalisés | Import de symbole | Non | Manque (prévu V1.x) |
| Dessin des murs, portes, fenêtres, escaliers | Oui | Non, plan fixe | **Manque majeur** |
| Import d'un fond de plan | Oui (formats non vérifiés) | Non | **Manque majeur** |
| Plusieurs niveaux / pages de plan | Oui | Non, un niveau | **Manque majeur** |
| Cotes, mobilier, noms de pièces | Oui | Non | **Manque** |
| Liste « à placer » liée à l'unifilaire | Oui, par circuit, point grisé une fois posé | Oui, liste unique | Équivalent |
| Retrouver un point du plan dans l'unifilaire | Oui (bouton) | Sélection liée prévue, pas dans la maquette | Manque |
| Rotation, miroir des symboles du plan | Oui | Déplacement seulement | Manque |
| Vérifications RGIE | **Aucune vue** | Une douzaine, avec article et bouton « Voir » | **Maquette nettement en avance** |
| Blocage si mention obligatoire manquante | Non vu | Oui (n° de TVA manquant signalé) | **Maquette en avance** |
| Aperçu paginé | Oui | Oui | Équivalent |
| Formats de papier | A4 et A3 | A4 paysage | **Manque** |
| Coupure des pages de l'unifilaire | Automatique ou manuelle, « nouvelle page » par élément | Automatique en largeur, renvois « suite page n » | Manque le contrôle manuel |
| Cartouche | 3 cases : adresse, installateur, identification | Cartouche officiel, champs obligatoires | À comparer sur un dossier réel (licence pro) |
| Signatures enregistrées | Oui (propriétaire, installateur) | Non | **Manque** |
| Version du document | Manuelle ou horodatée | Champ du cartouche | Manque l'horodatage automatique |
| Légende des symboles hors tableau officiel | Non vue | Oui, automatique | **Maquette en avance** |
| Liste des circuits imprimable | Oui | Non | **Manque** (prévue V1.x) |
| Liste des matériaux | Oui, avec export | Non | **Manque** (hors périmètre actuel) |
| Enregistrement | Manuel, fichier | Automatique (navigateur) | Maquette en avance sur le principe |
| Annuler / rétablir | Oui | Oui | Aucun |
| Assistant de démarrage | Non | Non (prévu) | Occasion de se distinguer |
| Export vers la domotique | Oui | Non | Hors périmètre |
| Langues | FR vu, autres non vérifiées | FR | Non comparable |

## 10. Ce qu'Unifil doit ajouter pour égaler Trikker

État d'Unifil au 11 novembre 2026, d'après `README.md` et `crates/core-model` : différentiels sur deux niveaux, circuits à plat avec un câble par circuit, points avec commande et appareil de tableau, réseau mono ou triphasé, règles RGIE, dossier PDF A4 / A3 avec légende et liste des circuits, fichier `.unifil`, accueil et modèles. Le plan de position est en cours (`crates/core-model/src/plan.rs`, pas encore relié au modèle).

Priorité : **P1** = sans cela, un plan réel comme celui du § 8 ne peut pas être refait dans Unifil ; **P2** = Trikker est nettement plus rapide ou plus complet ; **P3** = confort ou cas plus rares.

### Unifilaire

| Prio. | À ajouter | Constat |
|---|---|---|
| P1 | **Sous-tableaux** alimentés par un disjoncteur, sur plusieurs niveaux, avec leur câble d'alimentation | § 8 : quatre sous-tableaux, trois niveaux. Unifil : un seul tableau, différentiels sur deux niveaux |
| P1 | **Un interrupteur qui commande plusieurs points**, et les chaînes réelles (va-et-vient + permutateurs dessinés un par un) | § 8. Unifil : une commande par point lumineux |
| P1 | **Arrivée complète** : câble d'arrivée, disjoncteur de branchement, compteur, câble vers le tableau, chacun avec ses réglages | § 8 et § 2 |
| P2 | **Câble par tronçon** et dérivations dans un circuit (câble différent vers un point éloigné, boîte de dérivation) | § 8. Unifil : un câble par circuit |
| P2 | Réglages de protection : **courbe**, **pouvoir de coupure**, **disjoncteur différentiel** (un appareil, avec sensibilité 10 / 30 / 300 mA) | § 2 et § 8 |
| P2 | Réglages de câble : **nombre de conducteurs**, **conducteur de protection**, **classe de réaction au feu**, **dans un conduit**, combinaisons conduit + fil | § 8. Unifil : type, section, pose |
| P2 | **Repère imposé** et **nom de circuit** au niveau d'une prise ou d'un sous-circuit ; sous-circuit forcé | § 2 et § 8 |
| P2 | **Notes libres** sur le schéma et **note attachée à un point** (pièce, usage) | § 8 : 17 notes dans un seul plan |
| P2 | **Ensembles tout faits** et **changement rapide d'une valeur** (calibre suivant / précédent) | § 2 ; déjà dans la liste « reste à porter » du README |
| P3 | **Appareil branché sur une prise**, détecteur → relais → point dans la branche | § 8 |
| P3 | Point lumineux **spot**, nombre de points sur un même symbole | § 8 |
| P3 | **Renvois** entre deux endroits du schéma et **saut de page manuel** | § 6 et § 8 (déduit) |

### Plan de position

| Prio. | À ajouter | Constat |
|---|---|---|
| P1 | **Murs**, **portes** (sens d'ouverture, miroir), **fenêtres**, **porte de garage**, **escaliers** | § 4 et § 8. Unifil : murs et pièces en cours dans `plan.rs` ; portes, fenêtres, escaliers absents |
| P1 | **Image importée incorporée au projet** (fond de plan), avec taille et rotation | § 8 : deux images dans le fichier. Unifil : absent |
| P1 | **Poser chaque point de l'unifilaire** sur le plan, avec **rotation** libre et miroir, et retrouver le point dans l'unifilaire | § 4 et § 8. Unifil : placements en cours, sans rotation |
| P2 | **Plusieurs pages** de plan (une par niveau), titrées et ordonnées | § 4. Unifil : niveaux prévus dans `plan.rs` |
| P2 | **Cotes**, **noms de pièces**, **mobilier et sanitaires**, rectangles et zones remplies, texte libre | § 4 et § 8 |
| P3 | Grille, aimantation à la grille et aux murs, murs courbes | § 4 |

### Dossier et export

| Prio. | À ajouter | Constat |
|---|---|---|
| P2 | **Signatures** du propriétaire et de l'installateur | § 6. Déjà au README |
| P2 | **Version automatique horodatée** | § 1 et § 8 |
| P2 | **Adresse du chantier** distincte de celle du client ; adresse de l'organisme de contrôle | § 8. Unifil : une adresse |
| P2 | **Liste des matériaux** (nombre, longueur par article), exportable | § 6. Suppose la **longueur des câbles** |
| P3 | Saut de page manuel de l'unifilaire, pages coupées à la main | § 6 |
| P3 | Export vers un logiciel de domotique, image du plan | § 6. Hors périmètre actuel |

### Bibliothèque

| Prio. | À ajouter | Constat |
|---|---|---|
| P2 | **Alarme et détection**, **parlophonie**, **appareils modulaires** (relais, minuterie, horloge, thermostat, contacteurs) dessinés dans la branche, **courant faible** (sonnerie, TV, données, haut-parleur) | § 3. Unifil : 24 sortes de points, 8 commandes, 7 appareils de tableau |
| P2 | **Favoris** | § 3 |
| P3 | **Batterie** et **domotique** (entrées / sorties, variateurs, adresse) | § 3 |
| P3 | **Importer un symbole** | § 3. Prévu V1.x |

### Divers

| Prio. | À ajouter | Constat |
|---|---|---|
| P2 | **Copier / coller** un élément ou une branche entière (circuit avec ses points) | § 2 et § 7 |
| P3 | **Rechercher** un élément dans le schéma | § 3, non essayé |
| P3 | Plusieurs projets ouverts à la fois | § 1 |

### Les dix écarts les plus importants

1. **Sous-tableaux** imbriqués avec leur câble d'alimentation.
2. **Plan de position dessiné** : murs, portes, fenêtres, escaliers, porte de garage.
3. **Fond de plan importé** et incorporé au projet.
4. **Un interrupteur pour plusieurs points**, et les chaînes va-et-vient / permutateur dessinées.
5. **Poser les points sur le plan** avec rotation, et passer du plan à l'unifilaire.
6. **Arrivée complète** : disjoncteur de branchement, compteur, câbles d'arrivée.
7. **Câble par tronçon** et réglages complets du câble et de la protection (conducteurs, classe feu, courbe, pouvoir de coupure, disjoncteur différentiel).
8. **Notes libres** sur le schéma et notes attachées aux points.
9. **Ensembles tout faits**, changement rapide d'une valeur, copier / coller d'une branche.
10. **Signatures, version horodatée, adresse du chantier** et **liste des matériaux** dans le dossier.

### Ce qu'Unifil fait déjà mieux

- **Vérifications RGIE** avec article cité et statut vérifié : quatorze règles. Trikker n'a montré aucun contrôle (§ 5), et le fichier ne contient aucune trace de contrôle.
- **Blocage des mentions obligatoires** du cartouche.
- **Légende automatique** des symboles hors tableau officiel.
- **Recherche** dans la bibliothèque, symboles récents.
- **Enregistrement automatique**, écran d'accueil avec projets récents, état du contrôle et **modèles de départ**.
- **Version web** gratuite, sans installation.
- **Options de prise** qui changent le symbole (terre, étanche, interrupteur intégré) et signalent une prise sans terre.

## 11. Ce qui n'a pas été vu, et pourquoi

| Point | Raison |
|---|---|
| Le plan élaboré **à l'écran** (aperçu, liste des matériaux, liste des circuits, « Rechercher », coupure des pages, lien plan → unifilaire) | La prise de contrôle de l'ordinateur n'était pas disponible dans la session du 11 novembre 2026 ; seul le fichier a été lu |
| Rôle exact des repères de renvoi liés par paire | Déduit du fichier, non vu |
| Usage des deux images incorporées (fond de plan ou simple image) | Déduit du fichier, non vu |
| Niveaux sur plusieurs pages | Le plan étudié n'a qu'une page |
| Cartouche réel, champs client, absence de filigrane | Licence éducative : champs grisés et mentions imposées |
| PDF final | Consigne : ne rien écrire sur le disque sans accord. L'aperçu avant impression a servi de substitut le 10 novembre |
| Formats acceptés pour le fond de plan | Fichier : PNG. Les autres formats (PDF, DWG) ne sont pas vérifiés |
| Format d'export de la liste des matériaux | Fenêtre d'enregistrement non ouverte |
| Configuration (langues, réglages par défaut, profil installateur) | Consigne : ne pas toucher aux paramètres |
| Gestion de la licence, mises à jour | Consigne |
| Manuel, aperçu des symboles, aide à distance | Ouvrent probablement une autre application ou un lien web |
| « Dessiner librement » | Absent du plan étudié (aucune coordonnée sur le schéma) ; non essayé |
| Raccourcis clavier | Non documentés à l'écran ; le manuel n'a pas été ouvert |
| Comportement hors ligne | Non testé (aurait demandé de couper le réseau) |

Deux points de méthode : le nombre de symboles est un comptage visuel des lignes de la bibliothèque, à ±10 % ; et une version Bêta peut différer de la version publique. Le relevé par le fichier montre ce que Trikker **enregistre**, pas comment on le saisit.
