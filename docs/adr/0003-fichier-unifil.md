# ADR 0003 — Le fichier `.unifil` est du JSON, enregistré automatiquement à chaque modification

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (macOS pour le démarrage du desktop et pour la version web ; voir « Vérification »).
- Remplace : rien. Précise la section « Format de fichier » de `docs/03-architecture.md`.
- Complète : [ADR 0001](0001-stack-desktop.md), [ADR 0002](0002-cible-web.md).

## Contexte

Jusqu'ici, rien n'était enregistré côté desktop : tout ce qu'on dessinait se perdait à la fermeture. Le web gardait le document dans `localStorage`, sans moyen d'en sortir.

Trois contraintes s'appliquent :

- `docs/04-ux.md` : « Rien ne se perd. Enregistrement automatique permanent […], aucune question « voulez-vous enregistrer ? » », et pas de fenêtre modale hors assistant et export.
- ADR 0002 : même format sur les deux cibles ; le cœur ne touche ni au disque ni à l'horloge.
- `AGENTS.md` : un document chargé est une donnée non fiable, validée par le cœur.

`docs/03-architecture.md` prévoyait une archive ZIP (`project.json` + fonds de plan). Aucun fond de plan n'existe encore (plan de position non porté).

## Décision

**Format.** Un fichier `.unifil` est du texte JSON UTF-8, indenté :

```json
{
  "app": "unifil",
  "format": 6,
  "document": { "…": "le Document du cœur, tel quel" }
}
```

- `app` distingue un projet de n'importe quel autre JSON (`not_a_project`).
- `format` vaut `FORMAT_VERSION` (`crates/core-model/src/model.rs`). Plus récent que l'application : refusé avec `file_too_new`. Les formats 1 à 3 n'ont existé que dans le navigateur pendant le prototype : refusés comme `file_damaged`. Les migrations futures se placent dans `file::read`, une étape par version. Format 5 (11 novembre 2026) : options de prise sur un point ; un fichier de format 4 s'ouvre tel qu'il était dessiné (terre et sécurité enfant par défaut), y compris le projet gardé par le navigateur (`file::upgrade`). Format 6 (11 novembre 2026) : plan de position (`floors`, `docs/adr/0009-plan-de-position.md`) ; un fichier de format 4 ou 5 s'ouvre tel quel, avec un niveau vide où tout est à placer. Format 7 (11 novembre 2026) : tableaux et arrivée (`boards`, `Differential.board`, `supply`, `Placed::Board` nomme son tableau, `docs/adr/0010-tableaux.md`) ; un fichier de format 4 à 6 s'ouvre avec un seul tableau principal qui contient tout, et le câble d'arrivée par défaut (XVB 10 mm²). Format 8 (11 novembre 2026) : détail de la protection et du câble d'un circuit, câble propre à un point (`docs/adr/0011-cable-et-protection.md`) ; un fichier de format 4 à 7 s'ouvre avec la courbe C, 3 kA, un conducteur de protection, les conducteurs selon le réseau et la classe feu non précisée. Format 9 (11 novembre 2026) : lampe commandée par l'interrupteur d'une autre lampe et nombre d'interrupteurs intermédiaires (`docs/adr/0012-interrupteurs.md`) ; un fichier de format 4 à 8 s'ouvre avec un interrupteur par lampe et un intermédiaire par chaîne. Format 10 (11 novembre 2026) : portes, fenêtres, portes de garage et escaliers du plan, angle d'un symbole (`Floor.openings`, `Floor.stairs`, `Placement.angle`, `docs/adr/0013-ouvertures-et-symboles-au-mur.md`) ; un fichier de format 4 à 9 s'ouvre sans ouverture ni escalier, tous les symboles droits. Format 11 (11 novembre 2026) : l'adresse de l'installation en cases séparées (`Meta.street`, `house`, `postcode`, `city`, `country`) à la place de la ligne libre `Meta.address` ; un fichier de format 4 à 10, comme le projet gardé par le navigateur, s'ouvre avec son adresse répartie quand elle se lit « rue numéro, code postal localité[, pays] » (code postal belge à quatre chiffres, précédé d'une rue et suivi d'une localité), et entière dans « Rue » sinon : aucun mot n'est perdu, l'utilisateur répartit le reste (`Meta::split_address`, appelé par `file::upgrade`). `Meta.address` n'est plus jamais écrit ; un document de format 11 qui le porte est refusé (`file_damaged`). La ligne unique qui nomme un projet (nom de fichier proposé, titre du PDF, projets récents) est calculée (`Meta::address_line`, `View.address`), jamais enregistrée. Le format 11 porte aussi, dans les mêmes cinq cases, l'adresse du client (`Meta.client_street`…) et celle du responsable des travaux (`Meta.responsible_street`…, reprise de « Mes informations ») : facultatives, sans constat, imprimées chacune sur une ligne du cartouche ; celle du client, vide tant qu'il habite à l'adresse de l'installation, n'est pas imprimée si elle lui est identique. Un fichier qui ne les contient pas s'ouvre avec ces cases vides ; un modèle personnel ne les garde pas. Format 12 (12 novembre 2026) : escaliers en angle et en colimaçon (`Stair.shape`, `length2_cm`, `mirror`) et meubles du plan (`Floor.furniture`, `docs/adr/0017-meubles-escaliers-et-sens-des-portes.md`) ; un fichier de format 4 à 11 s'ouvre avec des escaliers droits et sans meuble, et une ouverture perd le bit de sens qu'elle ne dessinait pas (aucun pour une fenêtre, le côté seul pour une porte de garage). Format 13 (12 novembre 2026) : fond de plan sous un niveau (`Floor.background`) et, dans l'enveloppe, les images en base64 par clé (`pictures`), seulement celles qu'un niveau montre ; un fichier de format 4 à 12 s'ouvre sans fond. Les images restent dans ce même JSON : l'archive ZIP envisagée n'est pas retenue, et la taille maximale passe à 40 Mio (`docs/adr/0018-fond-de-plan.md`). Format 14 (12 novembre 2026) : type d'un mur (`Wall.kind` : `exterior` 30 cm, `partition` 10 cm, `docs/adr/0019-murs-exterieurs-et-cloisons.md`) ; un fichier de format 4 à 13 s'ouvre avec des cloisons, un type inconnu est refusé. Format 15 (13 novembre 2026) : arrivée complète (`Supply.street`, `meter_breaking_ka_x10`, `conductors`, `fire_class`, `earth_ohm_x10`, `docs/adr/0010-tableaux.md`, « Arrivée complète ») ; un fichier de format 4 à 14 s'ouvre sans rien de cela, le compteur dessiné seul comme avant ; une valeur hors liste est refusée.
- Taille maximale : 10 Mo (`file::MAX_FILE_BYTES`), contrôlée par l'enveloppe avant lecture puis par le cœur.

**Validation.** `file::validate` vérifie tout ce que les commandes garantissent : identifiants uniques et inférieurs à `next_id`, différentiels sur deux niveaux au plus (trois depuis le format 28, [ADR 0045](0045-trois-niveaux-de-differentiels.md)), valeurs dans les listes (calibres, sections, câbles, poses, types de points, commandes, appareils), longueur des textes, bornes de taille (64 différentiels, 500 circuits, 5 000 points). Un fichier qui viole une règle RGIE s'ouvre : c'est le panneau de vérification qui le signale. La même validation s'applique au document repris du navigateur (`load`).

**Cœur.** Nouvelles requêtes de `dispatch`, sans accès disque :

| Requête | Effet |
|---|---|
| `new { date }` | Projet vide ; historique vidé |
| `open { file }` | Change de projet ; historique vidé, pour qu'« Annuler » ne ramène jamais le contenu d'un autre fichier dans celui-ci |
| `import { file }` | Remplace le contenu par une étape annulable (web : un seul projet à la fois) |
| `save` | Renvoie le contenu du fichier dans `Reply.file` ; ne change rien |
| `saved` | L'enveloppe a écrit le fichier : `View.dirty` repasse à faux |

**Desktop.** Chaque projet est un fichier, dès sa création :

- Un nouveau projet réserve `Documents/Unifil/Projet AAAA-MM-JJ.unifil` (suffixe ` (2)`… si le nom est pris ; un fichier existant n'est jamais écrasé). Le fichier apparaît à la première modification.
- L'interface demande l'écriture 400 ms après chaque modification ; la fermeture de la fenêtre écrit ce qui reste. Écriture atomique : fichier temporaire caché dans le même dossier, `sync_all`, puis renommage.
- Au lancement, l'écran d'accueil (révision du 11 novembre 2026, voir plus bas) : « Commencer un nouveau projet », « Ouvrir un projet… » et la liste des projets récents (`recent.json` dans le dossier de configuration de l'application, 12 au plus, avec l'adresse et le client pour les reconnaître). Un fichier disparu reste dans la liste, signalé, et peut en être retiré. « Mes projets » ramène à l'accueil depuis un projet, après l'avoir enregistré.
- Dans l'étape « Projet » : où le projet est enregistré, et « Enregistrer une copie… » (la copie devient le projet ouvert). Ctrl/Cmd + S et Ctrl/Cmd + O existent mais ne sont jamais nécessaires. Changer de projet ne pose aucune question : le projet en cours est déjà enregistré.
- Commandes Tauri ajoutées à `dispatch` (complétées par l'ADR 0005) : `recent_projects`, `open_recent`, `forget_recent`, `new_project`, `open_project`, `save_project`, `save_project_as`. Elles ne contiennent aucune règle métier : elles lisent ou écrivent le disque et passent le texte au cœur. `open_recent` n'accepte qu'un chemin de la liste des récents : l'interface ne peut pas faire lire un autre fichier.
- Les fenêtres « Ouvrir » et « Enregistrer sous » viennent de `tauri-plugin-dialog`, appelé **depuis Rust uniquement**. `capabilities/default.json` ne change pas : la webview n'a aucun droit sur les fichiers ni sur les dialogues ; elle ne peut écrire que le projet ouvert, au chemin choisi par l'utilisateur.

**Web.** Le navigateur garde toujours le travail (`localStorage`), repris au lancement sans historique (`load`) et compté comme non enregistré tant qu'il n'est pas téléchargé. L'accueil montre ce projet. « Télécharger le fichier » produit le même `.unifil` ; « Ouvrir un projet… » l'importe comme une étape annulable. « Commencer un nouveau projet » n'est possible que si le projet du navigateur est téléchargé ou vide, puisque le navigateur n'en garde qu'un.

**Révision du 11 novembre 2026 : écran d'accueil.** La première version rouvrait le dernier projet au lancement. Elle laissait l'utilisateur dans un projet sans lui montrer les autres ni où ils sont. Le lancement passe par un écran d'accueil, comme dans les logiciels de bureau habituels.

## Alternatives écartées

- **Archive ZIP dès maintenant** : une dépendance de plus dans le module WebAssembly (budget de l'ADR 0002) pour un contenu qui n'a encore qu'un fichier. Quand les fonds de plan arriveront, le fichier deviendra une archive ZIP contenant ce même JSON ; le lecteur reconnaîtra l'ancien format à son premier octet (`{` contre `PK`), donc les fichiers JSON resteront lisibles.
- **Question « Enregistrer les modifications ? » à la fermeture ou au changement de projet** : interdite par `docs/04-ux.md`.
- **Projet sans nom gardé dans un brouillon caché** : on peut perdre ce brouillon en ouvrant un autre projet, et l'utilisateur ne sait pas où est son travail. Un vrai fichier dans Documents se retrouve, se copie et s'envoie.
- **Plugin `fs` exposé à la webview** : il faudrait des permissions de fichiers dans `capabilities/`. Les commandes Rust gardent l'accès disque hors de la webview.
- **Enregistrement automatique dans la commande `dispatch` elle-même** : il faudrait calculer la vue deux fois à chaque frappe ; le délai côté interface regroupe les modifications rapprochées.

## Vérification

Vérifié en local le 11 novembre 2026, sur macOS :

- `pnpm test` : aller-retour fichier identique, refus de `not_a_project`, `file_too_new`, `file_too_large`, `file_damaged` (11 cas d'invariants cassés), fichier non conforme au RGIE qui s'ouvre quand même, historique vidé à l'ouverture, import annulable, `dirty` après sauvegarde et après annulation.
- `cargo test -p unifil-desktop` : noms de fichiers nettoyés, extension ajoutée, jamais d'écrasement d'un fichier existant, écriture atomique sans fichier temporaire restant.
- `pnpm build:web`, `cargo build -p unifil-desktop` : les deux cibles compilent.
- Web, dans le navigateur : téléchargement, réouverture, « Annuler » après ouverture, refus d'un fichier étranger et d'un fichier abîmé sans toucher au projet, reprise après rechargement.
- Desktop : démarrage (titre de fenêtre « Projet 2026-11-11 — Unifil », aucun fichier écrit avant la première modification).

- Accueil, version web dans le navigateur : projet du navigateur repris après rechargement, nouveau projet bloqué tant qu'il n'est pas téléchargé puis possible, retour par « Mes projets ». `cargo test -p unifil-desktop` : liste des récents (le dernier en tête, sans doublon, 12 au plus).

Non vérifié : sur desktop, l'écran d'accueil et la liste des récents à l'écran, l'enregistrement automatique, les fenêtres « Ouvrir » et « Enregistrer sous », l'écriture à la fermeture. Windows et Linux non essayés.

## Conséquences

- `src-tauri/AGENTS.md` : la règle « une seule commande » devient « `dispatch` et les commandes de fichier de cet ADR ».
- Le journal des commandes pour la récupération après plantage (`docs/03-architecture.md`) reste à faire ; l'écriture atomique protège déjà le dernier état enregistré. Remplacé par la copie de secours de l'[ADR 0021](0021-copie-de-secours.md).
- Un fichier plus récent que l'application est refusé, pas ouvert en lecture seule comme le prévoit `docs/03-architecture.md` : à faire quand il existera une deuxième version du format.
- Web : IndexedDB et le rappel d'exporter (ADR 0002) restent à faire. Faits : rappel d'exporter (ADR 0005), document dans IndexedDB (ADR 0021).
- Question ouverte n° 1 de `docs/05-roadmap.md` : l'extension `.unifil` suit le nom de code provisoire. Tranchée le 24 décembre 2026 : nom et extension gardés ([ADR 0055](0055-nom-unifil.md)).
