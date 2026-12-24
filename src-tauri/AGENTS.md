# AGENTS.md — Enveloppe desktop (`src-tauri/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/adr/0001-stack-desktop.md](../docs/adr/0001-stack-desktop.md). Ce guide complète la racine pour ce dossier.

## Stack

- Tauri 2 (`tauri` et `tauri-build` 2, `@tauri-apps/cli` 2.12), paquet Rust `unifil-desktop`.
- Windows : WebView2 et MSVC Build Tools. macOS et Linux : compilation et tests passés dans la CI le 12 novembre 2026 (`.github/workflows/ci.yml`) ; jamais lancés ni relus à l'écran.

## Frontières

- `src/main.rs` : fenêtre, commande `dispatch(state, request: String)` qui transmet la requête au cœur, et commandes de l'accueil `startup`, `home`, `recent_projects`, `open_recent`, `forget_recent`, `pin_recent`, `rename_recent`, `duplicate_recent`, `reveal_recent`, `locate_recent`, `trash_recent`, `list_trash`, `restore_trash`, `purge_trash` (corbeille, `docs/adr/0034-corbeille-des-projets.md`), `get_profile`, `set_profile`, `set_zoom`, `list_templates`, `save_template`, `rename_template`, `delete_template` (modèles personnels, `docs/adr/0007-modeles-personnels.md`), `open_source` (texte officiel du RGIE dans le navigateur, seulement une adresse donnée par `rules.rs`), `open_author_site` (le site de l'auteur, adresse `AUTHOR_SITE` fixée en Rust, sans argument) (`docs/adr/0005-accueil.md`), commandes de fichier `new_project`, `open_project`, `save_project`, `save_project_as` (`docs/adr/0003-fichier-unifil.md`), `resume_recovery` et `discard_recovery` (copie de secours, `docs/adr/0021-copie-de-secours.md`), et `export_pdf` qui enregistre le PDF écrit par le cœur (`docs/adr/0004-pdf-vectoriel.md`).
- Aucune règle métier ici : tout ce qui décide vit dans `crates/core-model`.
- `tauri.conf.json` : `devUrl` `http://localhost:5173`, `frontendDist` `../ui/dist`, identifiant provisoire `be.unifil.app`.
- `gen/` et `target/` sont générés, jamais modifiés à la main.

## Règles

- Commandes Tauri exposées à l'interface : `dispatch`, les commandes de fichier de l'ADR 0003, `export_pdf` (ADR 0004), `save_image` (image PNG de la vue 3D, contrôlée par le cœur, ADR 0053), celles de l'accueil (ADR 0005), des modèles personnels (ADR 0007) et de la copie de secours (ADR 0021). Toute nouvelle commande se justifie (accès fichier, impression) et ne contient pas de métier : le contenu du fichier est produit et validé par le cœur.
- Le disque et les fenêtres « Ouvrir » / « Enregistrer sous » (`tauri-plugin-dialog`) ne sont utilisés que depuis Rust. La webview ne reçoit aucune permission de fichier ni de dialogue.
- La liste des projets récents (`recent.json`, miniatures dans `thumbs/`), le profil (`profile.json`), `session.lock` (projet ouvert, pour signaler une fermeture anormale) et la copie de secours (`recovery.unifil` et `recovery.path`, écrits quand le fichier du projet ne peut pas l'être, `docs/adr/0021-copie-de-secours.md`) sont tenus ici, dans le dossier de configuration de l'application. Toute commande qui reçoit un chemin de l'interface refuse un chemin absent de la liste des récents (`known`).
- La corbeille est le dossier `trash/` du dossier de configuration : `<id>.unifil` (le fichier déplacé), `<id>.json` (ancien chemin, date, ligne des récents), `<id>.svg` (miniature), `<id>.recovery.unifil` (copie de secours partie avec lui). L'interface ne donne qu'un identifiant fait de chiffres (`is_trash_id`), jamais un chemin ; mettre à la corbeille passe par `known` et refuse ce qui n'est pas un `.unifil` ou le projet ouvert. Plus de 30 jours (`TRASH_DAYS`) : effacé à la lecture de la corbeille (ADR 0034).
- Les modèles personnels sont un fichier chacun dans `templates/` du dossier de configuration (`<id>.json`), écrit et relu par le cœur. L'interface ne donne qu'un identifiant, jamais un chemin : `is_template_id` (chiffres et tirets) et `template_path` refusent le reste (ADR 0007).
- Un projet ouvert depuis le système (glisser-déposer, double-clic, argument de lancement, `RunEvent::Opened`) est ouvert par Rust puis annoncé par l'événement `external-open` : son chemin ne vient jamais de la webview.
- Écrire un projet passe par `save_to` puis `write_atomic` (fichier temporaire puis renommage) ; un nouveau projet n'écrase jamais un fichier existant (`free_path`). Si l'écriture échoue, `save_to` garde le travail dans la copie de secours ; elle n'est effacée sans l'utilisateur qu'après l'écriture du même projet, et seulement si ce lancement l'a faite ou reprise (`recovery_mine`). Son chemin vient d'un fichier : seul un chemin absolu en `.unifil` est retenu (`recovery_of`), jamais un chemin donné par l'interface.
- **Aucun accès réseau** (`docs/adr/0006-sans-reseau.md`) : politique de sécurité de contenu stricte dans `tauri.conf.json` (`csp`, `devCsp`), navigation limitée à l'application (`stays_in_app`), aucun plugin ni bibliothèque réseau. `tests/no_network.rs` fait échouer `cargo test -p unifil-desktop` sinon ; un usage du réseau se décide d'abord dans l'ADR.
- `capabilities/default.json` reste au minimum : chaque permission ajoutée est demandée à l'utilisateur et justifiée.
- `BETA` (`ui/src/lib/about.ts`) : `true` pendant la bêta (« Bêta gratuite » dans la colonne de l'accueil et « À propos ») ; à passer à `false` au lancement.
- L'icône de `icons/` est provisoire, comme l'identifiant (le nom, lui, est décidé : `docs/adr/0055-nom-unifil.md`). Ses fichiers sont générés par `pnpm icons` depuis les dessins de `icons/source/` (pleine surface, traits épaissis pour 24 px et moins, grille d'Apple pour `icon.icns`), avec le favicon `ui/public/favicon.ico` ; ne pas les retoucher à la main. Le logo de l'accueil (`ui/src/lib/Home.svelte`) reprend `icon.svg` et change avec lui.

## Commandes

Depuis la racine :

```bash
pnpm dev:desktop                 # reconstruit le cœur en WebAssembly puis lance tauri dev
cargo build -p unifil-desktop    # vérifie que l'enveloppe compile
```

## Pièges connus

Aucun relevé à ce jour.
