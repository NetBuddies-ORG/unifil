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
  "format": 4,
  "document": { "…": "le Document du cœur, tel quel" }
}
```

- `app` distingue un projet de n'importe quel autre JSON (`not_a_project`).
- `format` vaut `FORMAT_VERSION` (`crates/core-model/src/model.rs`). Plus récent que l'application : refusé avec `file_too_new`. Les formats 1 à 3 n'ont existé que dans le navigateur pendant le prototype : refusés comme `file_damaged`. Les migrations futures se placent dans `file::read`, une étape par version.
- Taille maximale : 10 Mo (`file::MAX_FILE_BYTES`), contrôlée par l'enveloppe avant lecture puis par le cœur.

**Validation.** `file::validate` vérifie tout ce que les commandes garantissent : identifiants uniques et inférieurs à `next_id`, différentiels sur deux niveaux au plus, valeurs dans les listes (calibres, sections, câbles, poses, types de points, commandes, appareils), longueur des textes, bornes de taille (64 différentiels, 500 circuits, 5 000 points). Un fichier qui viole une règle RGIE s'ouvre : c'est le panneau de vérification qui le signale. La même validation s'applique au document repris du navigateur (`load`).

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
- Au lancement, le dernier projet ouvert ou enregistré est rouvert (`session.json` dans le dossier de configuration de l'application) ; s'il a disparu, un nouveau projet commence.
- Actions dans l'étape « Projet » : « Commencer un nouveau projet », « Ouvrir un projet… », « Enregistrer une copie… » (la copie devient le projet ouvert). Ctrl/Cmd + S et Ctrl/Cmd + O existent mais ne sont jamais nécessaires. Changer de projet ne pose aucune question : le projet en cours est déjà enregistré.
- Cinq commandes Tauri s'ajoutent à `dispatch` : `start`, `new_project`, `open_project`, `save_project`, `save_project_as`. Elles ne contiennent aucune règle métier : elles lisent ou écrivent le disque et passent le texte au cœur.
- Les fenêtres « Ouvrir » et « Enregistrer sous » viennent de `tauri-plugin-dialog`, appelé **depuis Rust uniquement**. `capabilities/default.json` ne change pas : la webview n'a aucun droit sur les fichiers ni sur les dialogues ; elle ne peut écrire que le projet ouvert, au chemin choisi par l'utilisateur.

**Web.** Le navigateur garde toujours le travail (`localStorage`). « Télécharger le fichier » produit le même `.unifil` ; « Ouvrir un projet… » l'importe comme une étape annulable.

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

Non vérifié : sur desktop, l'enregistrement automatique, les fenêtres « Ouvrir » et « Enregistrer sous », la réouverture au lancement, l'écriture à la fermeture. Windows et Linux non essayés.

## Conséquences

- `src-tauri/AGENTS.md` : la règle « une seule commande » devient « `dispatch` et les commandes de fichier de cet ADR ».
- Le journal des commandes pour la récupération après plantage (`docs/03-architecture.md`) reste à faire ; l'écriture atomique protège déjà le dernier état enregistré.
- Un fichier plus récent que l'application est refusé, pas ouvert en lecture seule comme le prévoit `docs/03-architecture.md` : à faire quand il existera une deuxième version du format.
- Web : IndexedDB et le rappel d'exporter (ADR 0002) restent à faire.
- Question ouverte n° 1 de `docs/05-roadmap.md` : l'extension `.unifil` suit le nom de code provisoire.
