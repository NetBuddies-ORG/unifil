# ADR 0044 — La salle de bain se déduit des baignoires et douches du plan, et la prise de terre commune entre dans le format 25

- Date : 15 décembre 2026.
- Statut : décidé.
- Remplace : rien.
- Complète : [ADR 0017](0017-meubles-escaliers-et-sens-des-portes.md) (meubles : la baignoire et la douche comptent désormais dans des règles), [ADR 0009](0009-plan-de-position.md) (plan de position), [ADR 0003](0003-fichier-unifil.md) (format 25), [ADR 0011](0011-cable-et-protection.md) (différentiels).

## Contexte

Le 15 décembre 2026, l'utilisateur a demandé d'implémenter les règles RGIE qui manquaient. L'agent `expert-rgie` a lu le même jour, dans la version 07 FR, le chapitre 7.1, la section 5.4 et la sous-section 5.3.3 (`docs/01-domaine-rgie.md`, « Lecture du 15 décembre 2026 »). Deux sujets demandaient une donnée absente du modèle.

**Le lieu contenant une baignoire ou une douche (7.1).**
- 4.2.4.3 b, point 3, et 7.1.4.3 exigent un différentiel de 30 mA au plus pour les circuits du lieu, placé **hors du lieu**.
- 7.1.5.2 fixe le matériel admis par volume. Socles et commandes sont interdits en volume 0, et admis en volume 1 seulement en TBTS. En volume 2, un socle BT demande un différentiel de 10 mA au plus, ou un transformateur de séparation individuel. Les boîtes sont interdites en volume 0, les tableaux dans les volumes 0 à 2.
- 7.1.1.1 définit le lieu par la distance : 4 m des arrivées d'eau fixes, limité par les parois fixes.
- Ce qui existait :
  - une pièce du plan n'est qu'un nom posé à un endroit (`Room`), et les murs ne ferment pas forcément une pièce ;
  - les meubles `bathtub` et `shower` existaient avec leur position, leur taille et leur angle (`Furniture`), mais ne comptaient dans aucune règle (ADR 0017).
- Le Livre 1 n'exige pas de dessiner les volumes. Il n'exige pas non plus de circuit dédié à la salle de bain.

**La prise de terre commune (5.4.2.1 c, p. 176-177).**
- Elle est obligatoire pour un immeuble à appartements construit à partir du 1er juin 2020.
- Sa résistance est de 30 Ω au plus.
- Le schéma unifilaire et le plan de position de chaque installation qui l'utilise mentionnent sa présence et la localisation du sectionneur de terre commun.
- Le modèle ne la connaissait pas.

Réponses de l'utilisateur du 15 décembre 2026 (`/grill-me`) :
- la salle de bain se déduit du plan, sans rien cocher : « si je place une douche ou une baignoire sur le plan de position, il faut considérer la pièce comme une pièce d'eau » ;
- un point est dans le lieu s'il est à moins de 4 m du meuble, sans mur entre les deux ;
- les volumes s'affichent à l'écran seulement, avec une case cochée par défaut ;
- la prise de terre commune maintenant, la refermeture automatique plus tard.

## Décision

**Salle de bain**
- **Rien n'est enregistré.** Le lieu et les volumes se calculent à chaque vérification, à partir des meubles `bathtub` et `shower`, des murs et des symboles posés sur le même niveau (règle 1 d'`AGENTS.md`). Le format ne change pas pour ce sujet.
- **Dans le lieu** : un symbole posé à moins de 400 cm du contour du meuble, sans mur dessiné qui coupe le segment entre le symbole et le meuble. Un mur arrête le lieu quelle que soit sa hauteur : le plan ne connaît pas les hauteurs.
- **Volumes, en vue de dessus** :
  - volume 0 et 1 : l'intérieur du contour de la baignoire, ou un disque de 120 cm autour du centre de la douche (le plan ne connaît pas les arrivées d'eau) ;
  - volume 2 : une bande de 60 cm autour du contour de la baignoire, pas de volume 2 pour une douche (7.1.3.2).
  
  Comme la hauteur n'est pas connue, un symbole au-dessus du meuble compte en volume 1. Unifil ne distingue pas le volume 0 du volume 1, sauf pour une boîte posée dans le contour d'une baignoire.
- **Un point non placé sur le plan n'est pas contrôlé** ici (`points_to_place` le signale déjà).
- **Règles** (toutes citent leur article, version 07) :

| Code | Gravité | Article | Condition |
|---|---|---|---|
| `bathroom_needs_30ma` | erreur | 4.2.4.3 b, 7.1.4.3 | un circuit a au moins un point dans le lieu, sans différentiel de 30 mA au plus en amont ni disjoncteur différentiel de 30 mA au plus |
| `bathroom_board_in_volume` | erreur | 7.1.5.2 a | un tableau posé dans les volumes 0, 1 ou 2 |
| `bathroom_socket_volume` | avertissement | 7.1.5.2 b, c | une prise en volume 0 ou 1, sauf derrière un transformateur (`Role::Behind`, lu comme TBTS 🟡) |
| `bathroom_socket_10ma` | avertissement | 7.1.5.2 d | une prise en volume 2, ni derrière un différentiel de 10 mA au plus, ni derrière un transformateur |
| `bathroom_control_volume` | avertissement | 7.1.5.2 b, c | une commande (interrupteur, variateur, détecteur) en volume 0 ou 1 |
| `bathroom_box_volume0` | avertissement | 7.1.5.2 a | une boîte de connexion dans le contour d'une baignoire, ou dans un disque de 120 cm autour du centre d'une douche |
| `bathroom_differential_inside` | avertissement | 7.1.4.3 | le tableau qui porte le différentiel d'un circuit du lieu est posé dans le lieu |

  Les règles de volume restent des avertissements tant que la hauteur, la TBTS et le transformateur de séparation ne sont pas des données sûres.
- **Affichage** : à l'écran Plan, les volumes 0-1 et 2 sont dessinés en zones discrètes, numérotées, autour de chaque baignoire et douche. Une case « Afficher les volumes » les montre ou les cache. C'est une préférence de l'appareil (`prefs.ts`), cochée par défaut, qui n'entre pas dans le document. Les volumes ne sont **jamais imprimés** : le RGIE ne les demande pas, et une zone calculée sans la hauteur passerait pour un relevé.

**Prise de terre commune**
- **Format 25** : deux champs de `Supply`.
  - `common_earth` (booléen, faux par défaut et pour tout fichier plus ancien) ;
  - `common_earth_switch` (texte : l'emplacement du sectionneur de terre commun, vide par défaut).
  
  Ils changent par une commande annulable. Un texte saisi est affiché comme texte.
- **Mention** : quand la case est cochée, la feuille de l'unifilaire et celle du plan écrivent « Prise de terre commune — sectionneur : <emplacement> », près de la prise de terre sur l'unifilaire et dans les notes du plan.
- **Règles** :
  - `common_earth_switch_missing` : erreur, 5.4.2.1 c.2 7° ; case cochée, emplacement vide ;
  - `common_earth_above_30_ohm` : erreur, 5.4.2.1 c.2 1° ; case cochée et résistance déclarée au-delà de 30 Ω.

**Hors de cette décision** : la refermeture automatique (5.3.3.5, plus tard), le degré IP d'un point, les volumes imprimés, les liaisons équipotentielles et les sections de terre, le parafoudre.

## Alternatives écartées

- **Une case « dans la salle de bain » sur chaque point**, retenue d'abord puis remplacée par la déduction du plan : à remplir à la main, et en double avec la baignoire déjà dessinée.
- **Une case sur le circuit** : ne permet pas les volumes, et un circuit peut servir aussi une autre pièce (7.1.5.2 a).
- **Le lieu par l'étiquette de la pièce la plus proche** : faux dès qu'une étiquette est mal placée.
- **Le lieu par les murs fermés** : ne marche plus dès que le plan est incomplet.
- **Volumes imprimés** : non exigés, et trompeurs sans la hauteur.
- **Volumes enregistrés dans le document** : contraire à la règle 1. Ils se calculent.

## Vérification

À faire au moment du code :
- tests du cœur pour chaque règle : un mur entre la douche et la prise, une prise à 4,10 m, un transformateur, un 10 mA ;
- migration 24 → 25 avec son test ;
- `every_template_builds_and_breaks_no_rule` et le test de la démo restent verts ;
- `pnpm check:ui`, `pnpm build:web` ;
- l'écran Plan vu dans le navigateur.

Rien n'est encore vérifié.

## Conséquences

- **Cœur.**
  - Un module de géométrie de la salle de bain dans `plan.rs`, lu par `rules.rs`.
  - `FORMAT_VERSION` passe à 25, avec sa migration et son test.
  - `file::validate` borne la longueur de l'emplacement du sectionneur.
- **Agents.** La règle « un meuble ne compte dans aucune règle » de `crates/AGENTS.md` admet une exception : la baignoire et la douche délimitent le lieu de 7.1, par calcul seulement.
- **Deux cibles.** Le comportement est le même sur desktop et web. La préférence d'affichage est propre à chaque appareil.
- **Ce qui reste ouvert.**
  - Les règles de volume dépendent d'une vue de dessus : à faire relire par un organisme agréé.
  - Le centre de la douche remplace l'arrivée d'eau.
  - La refermeture automatique et le degré IP par point viendront plus tard.
