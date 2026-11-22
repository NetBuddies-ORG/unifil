# ADR 0010 — Un sous-tableau est alimenté par un circuit d'un autre tableau, et les lettres se suivent dans toute l'installation

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web dans le navigateur sous macOS). La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : rien.
- Complète : [ADR 0003](0003-fichier-unifil.md) (format 7 du fichier), [ADR 0004](0004-pdf-vectoriel.md) (une feuille par tableau).

## Contexte

Le relevé de Trikker sur un plan réel (`docs/07-releve-trikker.md`, § 8) montre une maison en 3 × 230 V avec un tableau principal et quatre sous-tableaux sur trois niveaux. C'est le premier des dix écarts relevés. Jusqu'ici, Unifil n'avait qu'un seul tableau, implicite : des différentiels sur deux niveaux, des circuits à plat, et un compteur sans câble d'arrivée.

Avis de l'agent `expert-rgie` du 11 novembre 2026, détaillé dans `docs/01-domaine-rgie.md`, § 7 « Arrivée et sous-tableaux » :

- le départ d'un sous-tableau est un circuit élémentaire (2.6.1) : il prend une lettre ;
- une seule suite de lettres pour toute l'installation (3.1.2.1 a) ; c'est une déduction, à vérifier ;
- un sous-tableau est couvert par les différentiels en amont : il n'a pas besoin du sien (4.2.4.3 b) ;
- le câble du compteur au tableau principal est exigé (3.1.2.2 a) ; le compteur et son disjoncteur sont hors Livre 1 (1.2.2).

## Décision

**Modèle (format 7).**

- `Document.boards` : le tableau principal en premier, sans `feed`. Chaque sous-tableau a un `feed`, le circuit d'un autre tableau qui l'alimente. Ce circuit, le départ, n'a aucun point.
- `Differential.board` : le tableau où il se trouve. `parent == None` veut dire « en tête de son tableau ».
- `Circuit.differential` désigne ce sur quoi le circuit est branché : un différentiel, ou un sous-tableau quand le circuit est directement sur son arrivée. Jamais le tableau principal : rien ne passe avant le différentiel général.
- `Document.supply` : le câble du compteur au tableau principal (type, section, pose) et, facultatif, le calibre du disjoncteur du compteur.
- `Placed::Board { board }` : chaque tableau se place sur le plan (3.1.2.3 a, « des tableaux »).
- Limites : 10 tableaux, trois niveaux de sous-tableaux. Un nom de sous-tableau est obligatoire, unique sans tenir compte des majuscules, et fait 40 caractères au plus.

**Commandes.** `AddBoard` (un circuit vide devient un départ), `RenameBoard`, `RemoveBoard` (seulement un tableau vide ; son départ reste, vide), `SetSupply`. `AddDifferential` reçoit `board` pour la tête d'un sous-tableau. Un départ refuse les points, et on ne le supprime pas tant qu'il alimente un tableau.

**Repérage.** Les tableaux se lisent en profondeur : le principal, puis chaque sous-tableau juste après celui qui l'alimente, dans l'ordre de son départ (`Document::ordered_boards`). Les lettres suivent cet ordre et ne se répètent jamais d'un tableau à l'autre. L'arrivée ne prend pas de lettre.

**Règles.**

- On cherche « le plus proche en amont » en remontant les tableaux (`Document::upstream`).
- `needs_30ma` : il faut au moins un 30 mA en amont.
- `too_many_circuits` : 8 circuits terminaux au plus par 30 mA, en comptant ceux dont il est le 30 mA le plus proche.
- `too_many_circuits_downstream` est un avertissement à vérifier : il compte tous les circuits en aval, y compris ceux d'un sous-tableau qui a son propre 30 mA.
- `head_rating_too_low` ne vise que la tête du tableau principal.
- Le départ d'un sous-tableau est vérifié comme tout circuit par `breaker_too_high`. Le tableau 4.11 va maintenant jusqu'à 35 mm², soit 125 A.
- `breaker_above_feed` est un conseil de cohérence, sans article : il signale un disjoncteur plus fort que celui qui alimente son tableau.

**Dessin.**

- À l'écran, chaque tableau forme un bloc qui suit le précédent.
- Le départ se termine sur le symbole du tableau qu'il alimente.
- Un sous-tableau commence par son symbole, son nom et la lettre de son départ.
- À l'impression, chaque tableau commence une nouvelle feuille, dont le titre porte son nom. Des renvois relient le départ et le tableau : « Page n » sous le nom du tableau, au bout du départ, et « Alimenté par le circuit X, page n » sur la feuille du tableau. Sous le départ, le renvoi ne répète pas le nom du tableau, déjà écrit en gras juste au-dessus : la phrase entière (« Tableau « … » : page n ») débordait sur le départ voisin (13 novembre 2026, choix de l'utilisateur, plutôt qu'élargir les colonnes, ce qui ajoutait une page au projet de référence).
- La liste des circuits écrit « Alimente « … » » pour un départ.

## Alternatives écartées

- **Préfixer les lettres par le tableau (« TD1-A »)** : ce n'est plus « une lettre majuscule » (3.1.2.1 a), et le plan deviendrait ambigu.
- **Un arbre générique de nœuds (comme le format de Trikker)** : il aurait fallu réécrire tout le modèle, les règles, les modèles de départ et la migration d'un coup. Le tableau alimenté par un circuit couvre le plan réel étudié avec un changement ciblé.
- **Obliger un sous-tableau à avoir son différentiel** : le RGIE ne l'exige pas, et cela fausserait le comptage des 30 mA.
- **Dessiner le sous-tableau sous son départ, sur la même feuille** : les colonnes s'allongent sans limite et la feuille ne tient plus. Une feuille par tableau suit l'usage des dossiers papier.

## Vérification

- `pnpm test` : 110 tests du cœur. Ils couvrent :
  - les commandes et refus des départs et sous-tableaux ;
  - les trois niveaux au plus ;
  - la suite unique de lettres ;
  - la structure du plan réel (quatre sous-tableaux, trois niveaux, cinq feuilles) ;
  - les cas de test de l'expert pour les 30 mA, les 8 circuits, la borne, le calibre du départ et le conseil de cohérence ;
  - les renvois entre feuilles ;
  - le câble d'arrivée ;
  - les fichiers abîmés ;
  - la migration des formats 5 et 6.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop` : passent. Module WebAssembly : 666 Ko, pour un budget de 1,5 Mo.
- À l'écran (version web, 11 novembre 2026) :
  - un projet de format 6 gardé par le navigateur s'ouvre ;
  - on transforme un circuit vide en sous-tableau, puis on y ajoute un circuit, qui prend la lettre E ;
  - le volet du compteur règle l'arrivée ;
  - l'aperçu du dossier montre la feuille du sous-tableau et ses renvois.

## Conséquences

- `ui/src/lib/types.ts` suit le contrat : `Board`, `Supply`, `Placed` avec `board`, les nouvelles commandes, `Scene.board`, `Row.feeds`.
- Le comptage des 30 mA en aval, la lettre des départs et la convention au-delà de 26 lettres sont à confirmer par un organisme agréé (`docs/01-domaine-rgie.md`, § 9).
- On ne déplace pas encore un circuit d'un tableau à l'autre : il faut le refaire.
- On ne choisit pas l'endroit de la tête d'un sous-tableau : un différentiel s'ajoute après les circuits branchés directement.
- Un modèle personnel garde ses tableaux : ils font partie de l'installation. Les modèles intégrés n'en ont pas encore.

## Tête d'installation dessinée en ligne (13 novembre 2026)

Demandé par l'utilisateur le 13 novembre 2026, avec un schéma de dossier réel pour exemple. Mise en page seulement : le document et le format de fichier ne changent pas, les anciens fichiers s'ouvrent tels quels.

- **Un seul différentiel en tête du tableau principal** (cas courant) : il se dessine sur la ligne d'arrivée, aligné sur le compteur. On lit de gauche à droite le compteur, le câble d'arrivée, le différentiel général (contact couché, textes dessous), puis la ligne descend vers la barre principale. Le contact couché est un symbole du cœur (`contact`, `symbols.rs`), qui sert à l'écran, au PDF et à la miniature. Le contrat de la scène ne change pas.
- **Plusieurs différentiels en tête** (une borne de recharge à côté du général, comme la figure 3.1) : ils pendent de la ligne d'arrivée, comme avant.
- **La terre est reliée.** Avec un seul différentiel en tête, la barre principale se prolonge à gauche jusqu'au fil de terre. Ce fil descend par le sectionneur de terre (B6, tableau 2.23, forme ⚠ dans `docs/06-symboles-rgie.md`) jusqu'à la prise de terre. Avec plusieurs différentiels en tête, le fil part de la ligne d'arrivée, comme sur la figure 3.1. Le parafoudre rejoint ce fil de terre. Le sectionneur est un symbole officiel : il ne passe pas en légende.
- **Le mode de pose du câble d'arrivée est dessiné** (marques de la famille C, exigées par 3.1.2.2 a). Le texte du câble passe de l'autre côté de la ligne.
- La place réservée devant les colonnes du tableau principal s'élargit au besoin (`layout::supply_geo`), selon la longueur du texte du câble et la présence du parafoudre. La largeur utile d'une feuille en tient compte (`layout::sheets`).
- Hors de ce lot, fait le même jour dans le lot « arrivée complète » (section suivante) : le câble réseau côté rue, le disjoncteur de branchement (pouvoir de coupure, pôles), le cadre du gestionnaire de réseau, la classe feu du câble d'arrivée et la valeur de la résistance de terre.
- Vérification : tests du cœur dans `layout.rs` (différentiel en ligne, plusieurs têtes, terre reliée, parafoudre, marques de pose). Vu à l'écran et dans l'aperçu du dossier sur le web le 13 novembre 2026, avec et sans parafoudre, avec une ou deux têtes.
- Vérifié sur desktop le 13 novembre 2026 (macOS 27, Apple M4 Pro). `pnpm dev:desktop` démarre (sur le port 5183, le 5173 étant pris), mais il rouvrait le dernier projet de l'utilisateur. Les essais ont donc été faits avec `Unifil.app`, construit en local par `pnpm tauri build --bundles app` et lancé avec un dossier de configuration à part. Projet : une copie du projet de référence (un seul différentiel en tête, 63/0,3 A), avec le parafoudre coché. « Enregistrer le PDF » écrit un PDF de 12 pages. Il a été ouvert et rendu en image (PDFKit). La feuille 1 montre la même tête qu'à l'écran et que l'aperçu du dossier :
  - le compteur, puis le câble EXVB 4X16 avec sa marque de pose (enterré) au-dessus de la ligne et son texte dessous ;
  - le différentiel général couché sur la ligne, ses textes dessous, puis la descente vers la barre principale ;
  - la barre prolongée à gauche jusqu'au fil de terre, puis le sectionneur de terre et la prise de terre ;
  - le parafoudre, relié au fil de terre entre la barre et le sectionneur.
- Cœur natif, mesuré avant et après ce changement (projet de référence, `perf/`, 200 mesures). Médianes : `layout::unifilaire` 0,078 → 0,079 ms, `layout::printed` 0,086 → 0,092 ms, `show` dans le bruit. La réponse grossit de 10 Ko (+2,2 %). Pas d'effet mesurable.
- `cargo test -p unifil-desktop` : 15 tests passent.
- Constats, non corrigés :
  - La descente du différentiel général rejoint la barre à l'aplomb du premier départ (A, qui alimente le tableau garage) : on peut lire que le général n'alimente que A.
  - Sous les départs voisins A et B, les renvois « Tableau « … » : page n » se chevauchaient, à l'écran comme dans le PDF. Corrigé le même jour : le renvoi devient « Page n » (voir « Décision » plus haut).
- Non vérifié sur desktop : plusieurs différentiels en tête, une tête sans parafoudre. Non vérifié sur Windows et Linux.

## Arrivée complète (13 novembre 2026)

Demandé par l'utilisateur le 13 novembre 2026, d'après le même dossier réel. Réponses de l'utilisateur aux questions de l'agent `analyste` et de l'agent `expert-rgie` le même jour. Rien de ceci n'est exigé par le RGIE (hors Livre 1, 1.2.2), sauf le câble compteur → tableau (3.1.2.2 a) ; détail et références dans `docs/01-domaine-rgie.md`, « Arrivée et sous-tableaux », point 5.

- **Modèle (format 15).** `Supply` gagne `street` (câble de la rue au compteur : type, section, conducteurs, pose ; absent = non indiqué), `meter_breaking_ka_x10` (pouvoir de coupure du disjoncteur de branchement : 6000 ou 10000 A, 5.3.5.5 e), `conductors` et `fire_class` du câble compteur → tableau, et `earth_ohm_x10` (résistance de terre déclarée, au dixième d'ohm, 0,1 à 999,9). Le calibre du disjoncteur de branchement reste `meter_a` ; ses pôles suivent le réseau (2P, 3P, 4P). Un fichier de format 14 s'ouvre sans rien de neuf. Un modèle personnel garde l'arrivée sauf la résistance de terre, mesure d'une maison ; un duplicata pour un autre client la perd aussi.
- **Une commande.** `SetSupply { supply }` remplace toute l'arrivée d'un coup, une étape à annuler. `command::supply_ok` contrôle chaque valeur, pour la commande et pour `file::validate`. Un message de l'ancienne forme est refusé au lieu d'effacer les nouveaux champs.
- **Dessin.** Tant que ni le câble de la rue ni le pouvoir de coupure n'est indiqué, le compteur se dessine seul, comme avant (« In=40A » dessous). Dès que l'un l'est, on lit de gauche à droite, dans un cadre en tirets : le câble de la rue avec ses marques de pose et son texte (« EXVB 4X10 »), le disjoncteur de branchement (le contact couché, forme simple de D3, tableau 2.23 D, avec « 10000 » et « 2P-40A » dessous) et le compteur ; puis, hors du cadre, le câble d'arrivée (« XVB 4X10 Cca »). Le câble de la rue est dans le cadre à la demande de l'utilisateur (13 novembre 2026) : il appartient au gestionnaire de réseau, comme le disjoncteur et le compteur. La ligne entre dans le cadre par la gauche. Le cadre est fait de courts traits (`layout::dashed_rect`) : l'écran, le PDF et la miniature les dessinent sans rien de neuf. Il n'est pas dans le tableau 2.23 : il passait en légende, « Partie du gestionnaire de réseau » (3.1.2.1 a, symbole `operator`). **Retiré le 22 novembre 2026** à la demande de l'utilisateur (« pas très joli ») : la partie du gestionnaire garde sa place et son ordre (câble de la rue, disjoncteur de branchement, compteur, puis câble d'arrivée), sans cadre ni ligne de légende.
- **Câbles.** Le nombre de conducteurs de chaque câble d'arrivée se choisit, « Selon le réseau » par défaut (2, 3 ou 4 conducteurs actifs), comme le montre le dossier réel (« 4X10 » en monophasé). « X » : sans conducteur de protection. La classe feu s'écrit en fin de texte, comme la figure 3.1. Aucune règle ne lit encore la classe du câble d'arrivée (R19 non étendue, lacune assumée) ni le câble de la rue (1.2.2).
- **Terre.** La résistance s'écrit « R = 30,4 Ω » à gauche de la prise de terre, la même chose dans toutes les langues. Le PDF prend « Ω » dans la police Symbol, comme « Δ ». Aucune règle ne la lit encore (R5, lot à part avec `expert-rgie`).
- **Volet Compteur.** Trois parties : « Arrivée » (câble, section, conducteurs, pose, classe feu), « Gestionnaire de réseau » (calibre, pouvoir de coupure, câble de la rue puis sa section, ses conducteurs et sa pose), « Terre » (résistance, avec l'aide « l'organisme agréé la mesure à nouveau »).
- La place devant les colonnes du tableau principal s'élargit de la partie du gestionnaire (`layout::supply_geo`, `operator_geo`) ; la largeur utile des feuilles suit.
- Vérification : tests du cœur (`command.rs`, `file.rs`, `layout.rs`, `pdf.rs`). Vu sur le web le 13 novembre 2026 : un projet gardé par le navigateur au format 14 s'ouvre, les réglages du volet, le schéma et l'aperçu du dossier. Un PDF produit par le cœur (pas par le bouton « Enregistrer le PDF ») a été ouvert en image : cadre, textes, « Ω » et légende imprimés. À vérifier : la fenêtre desktop.
