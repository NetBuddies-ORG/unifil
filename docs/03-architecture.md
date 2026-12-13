# Architecture

Décision de stack détaillée dans `docs/adr/0001-stack-desktop.md`.

## Vue d'ensemble

```
┌──────────────────────────── Fenêtre Tauri 2 ────────────────────────────┐
│  Frontend (webview système)            Svelte 5 + TypeScript            │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌────────────────┐  │
│  │ Vue          │ │ Vue plan de  │ │ Panneaux     │ │ Aperçu avant   │  │
│  │ unifilaire   │ │ position     │ │ (propriétés, │ │ export         │  │
│  │ (SVG)        │ │ (SVG)        │ │  conformité) │ │                │  │
│  └──────┬───────┘ └──────┬───────┘ └──────┬───────┘ └───────┬────────┘  │
│         └────── commandes ─────── IPC ─────── patchs d'état ┘           │
├─────────────────────────────────────────────────────────────────────────┤
│  Coquille Tauri (Rust) : fenêtres, fichiers, impression, mises à jour   │
├─────────────────────────────────────────────────────────────────────────┤
│  Cœur (crates Rust sans dépendance à Tauri)                             │
│  model · commands (annuler/rétablir) · layout · rules · symbols         │
│  export-pdf · storage                                                   │
└─────────────────────────────────────────────────────────────────────────┘
```

Principe : le **cœur Rust est la source de vérité**. Le frontend affiche un état et envoie des commandes ; il ne garde que l'état d'interaction transitoire (survol, élément en cours de glissement). Un glissement n'envoie qu'une commande, au relâchement.

## Dépôt

```
crates/
  core-model/     types du document, invariants
  core-commands/  mutations, pile annuler/rétablir
  core-layout/    mise en page automatique de l'unifilaire, pagination
  core-rules/     moteur de règles RGIE, règles versionnées
  core-symbols/   bibliothèque de symboles (SVG source unique)
  core-export/    PDF vectoriel, cartouche, légende
  core-storage/   format de fichier, migrations, enregistrement automatique
src-tauri/        coquille, commandes IPC
ui/               Svelte 5, i18n
assets/symbols/   un fichier SVG par symbole + manifeste
docs/
```

Le cœur se teste sans interface et pourra être compilé en WebAssembly plus tard (version web, visionneuse) sans réécriture.

## Modèle de données

```
Project
├─ meta            numéro de document, version, dates, langue
├─ parties         client, installateur, organisme (cases du cartouche)
├─ supply          type de raccordement, tension, liaison à la terre, câble d'arrivée
├─ boards[]        tableaux
│   └─ nodes       arbre : protections (différentiel, disjoncteur, fusible…)
│       └─ circuits[]   lettre, désignation, câble (type, section, conducteurs)
│           └─ points[] numéro, type (prise, luminaire, interrupteur, appareil…), propriétés
├─ controls[]      liens de commande (interrupteur → points)
├─ floors[]        niveaux
│   ├─ background  image importée (JPEG, PNG), échelle, position, angle ; l'image est gardée à côté du document
│   ├─ rooms/walls géométrie simple
│   └─ placements[]  { point_id, x, y, rotation, position du repère }
└─ annotations[]   textes libres, par vue
```

Règles du modèle :

- Un `Point` existe une seule fois. L'unifilaire le montre dans son circuit ; le plan le montre via ses `Placement`. Un point a une **quantité** (un point lumineux « x5 » = cinq luminaires au même repère, voir figures 3.1 et 3.2 du RGIE) et donc jusqu'à autant de placements ; tant qu'il en manque, il est « à placer ».
- Réalisé le 11 novembre 2026 (`docs/adr/0010-tableaux.md`) : `Document.boards`, le tableau principal puis les sous-tableaux, chacun alimenté par un circuit sans point d'un autre tableau (`Board.feed`), sur trois niveaux au plus ; `Differential.board` ; un circuit est branché sur un différentiel ou directement sur l'arrivée d'un sous-tableau ; `Document.supply`, le câble du compteur au tableau principal. Les lettres se suivent dans toute l'installation, tableau après tableau en profondeur. Ce n'est pas encore l'arbre de nœuds générique décrit plus haut : protections et câbles restent portés par le circuit.
- Réalisé le 11 novembre 2026 (`docs/adr/0009-plan-de-position.md`) : `Document.floors`, chaque niveau avec ses murs, ses noms de pièces et ses placements, en centimètres entiers ; un placement désigne le tableau, un élément d'un point ou un interrupteur d'une lampe. Pas encore de rotation ni de repère déplaçable ; un seul niveau à l'écran.
- Un circuit qui n'alimente qu'un appareil n'a pas de numéro de point : son repère est la lettre seule.
- Identifiants stables (UUID) ; les repères affichés (`B3`) sont **calculés**, jamais stockés comme identité. Le repère d'un interrupteur est dérivé du lien de commande (`controls`) : lettre de son circuit et numéro de ce qu'il commande (RGIE 3.1.2.1 a).
- Chaque règle et chaque jeu de symboles porte la version du Livre 1 dont il provient (actuellement version 07 du 15.09.2026).
- La mise en page de l'unifilaire est calculée par `core-layout` ; seuls les ajustements manuels sont stockés.
- Toute mutation est une `Command` avec son inverse. Annuler/rétablir, enregistrement automatique et tests reposent tous là-dessus.

## Format de fichier

État réalisé et décisions : `docs/adr/0003-fichier-unifil.md`.

- Un seul fichier `.unifil` par projet. Aujourd'hui du JSON (`{ "app": "unifil", "format": 6, "document": … }`), lu et validé par `core-model/src/file.rs`. Les fonds de plan (format 13) restent dans ce JSON, en base64 à côté du document (`pictures`), et non dans une archive ZIP : `docs/adr/0018-fond-de-plan.md`.
- Champ `format` ; migrations ascendantes testées dans le cœur. Un fichier plus récent que l'application est aujourd'hui refusé avec un message clair ; à terme, il s'ouvrira en lecture seule.
- Enregistrement automatique (fait) : chaque projet desktop est un fichier, écrit peu après chaque modification, par écriture atomique (fichier temporaire puis renommage). Si l'écriture échoue, une copie de secours attend dans le dossier de configuration et l'accueil propose de la reprendre ; sur le web, le document est gardé dans IndexedDB (`docs/adr/0021-copie-de-secours.md`).
- Format documenté et ouvert : argument commercial face aux formats fermés.

## Rendu

- Les deux vues sont en **SVG** dans la webview : quelques centaines d'éléments au maximum pour une maison, zoom net, accessibilité, et même géométrie que le PDF.
- Un seul jeu de symboles (`core-model/src/symbols.rs`, fragments SVG), utilisé à l'écran et dans le PDF.
- Si les mesures montrent un plafond (plans très chargés, WebKitGTK sous Linux), bascule de la vue plan vers Canvas 2D derrière la même interface. À décider sur mesures, pas avant.

## Export PDF

Décision et état : `docs/adr/0004-pdf-vectoriel.md`.

- Généré par le cœur (`core-model/src/pdf.rs`), en vectoriel, à partir des feuilles composées par `dossier.rs` : ce n'est pas une impression de la webview. Le résultat est identique sur les trois systèmes.
- Texte sélectionnable, en polices standard du PDF (Helvetica, Symbol pour « Δ ») ; largeurs exactes tirées des métriques d'Adobe. Polices embarquées : à faire pour un PDF/A.
- L'aperçu à l'écran dessine les mêmes feuilles que le PDF, pas une approximation.
- Aucune bibliothèque PDF : un écrivain maison suffit (`krilla`, `printpdf`, `usvg` / `svg2pdf` écartés pour leur poids dans le module WebAssembly).

## Moteur de règles

- Chaque règle : identifiant, référence RGIE, gravité, date d'effet, fonction pure `(Project) -> Vec<Finding>`, message traduit, correction automatique facultative.
- Évaluation incrémentale après chaque commande, hors du fil d'interface.
- Jeu de règles versionné et livrable séparément de l'application.

## Budgets de performance

Machine de référence : portable de 2015, processeur double cœur, 4 Go de RAM, disque dur ou SSD d'entrée de gamme, Windows 10. Projet de référence : 3 tableaux, 40 circuits, 400 points, 4 niveaux avec fonds de plan.

| Mesure | Budget |
|---|---|
| Taille de l'installeur | ≤ 15 Mo |
| Démarrage à froid jusqu'à interface utilisable | ≤ 2 s |
| Mémoire au repos, projet de référence ouvert | ≤ 200 Mo, webview comprise |
| Réponse à une commande du cœur (entrée JSON → vue sérialisée) | ≤ 50 ms |
| Glisser, zoom, déplacement | 60 images/s, jamais sous 30 |
| Ouverture du projet de référence | ≤ 1 s |
| Export PDF du projet de référence | ≤ 3 s |
| Processeur au repos | ≈ 0 % (aucune animation ni minuterie permanente) |

Le test `perf/tests/budgets.rs` mesure en mode `release` la médiane de 11 essais après 3 essais de chauffe, sur le runner Linux partagé de la CI : ouverture du projet de référence (≤ 1 s), commande avec recalcul de la vue (≤ 50 ms) et export PDF (≤ 3 s). Ce contrôle ne mesure pas le démarrage desktop, la mémoire au repos ni la fluidité de l'interface ; ces lignes restent des objectifs à instrumenter et à vérifier sur les trois systèmes.

## Sécurité et confidentialité

- Liste blanche stricte des commandes IPC et des permissions Tauri ; pas d'accès réseau depuis la webview, ni depuis le cœur : politique de sécurité de contenu, navigation verrouillée, bibliothèques réseau interdites par des tests (`docs/adr/0006-sans-reseau.md`).
- Fonds de plan et fichiers ouverts traités comme données non fiables (taille, format, décompression bornée).
- Mises à jour signées. Données personnelles (clients) stockées uniquement en local.

## Distribution

| Système | Format | Point d'attention |
|---|---|---|
| Windows 10/11 | MSI ou NSIS signé | WebView2 présent sur Windows 11 ; installé au besoin sur Windows 10 |
| macOS | DMG universel, signé et notarisé | Compte développeur Apple requis |
| Linux | AppImage, .deb, éventuellement Flatpak | WebKitGTK : rendu et performances à tester tôt |

## Deux cibles : desktop et web (ADR 0002)

Le cœur Rust se compile en natif pour l'application desktop (Tauri) et en WebAssembly pour la version web. L'interface Svelte est la même ; elle appelle le cœur à travers une passerelle `CoreBridge` qui a deux implémentations. Les crates `core-*` ne font donc ni accès fichier, ni réseau, ni threads, ni lecture de l'horloge : ces services viennent de l'enveloppe. Une seule offre, gratuite : ni droits, ni licence, ni mention sur le PDF (`docs/adr/0027-gratuit-sans-licence.md`). Détails et budgets web : `docs/adr/0002-cible-web.md`.
