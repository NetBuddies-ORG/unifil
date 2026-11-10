# AGENTS.md — Enveloppe desktop (`src-tauri/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/adr/0001-stack-desktop.md](../docs/adr/0001-stack-desktop.md). Ce guide complète la racine pour ce dossier.

## Stack

- Tauri 2 (`tauri` et `tauri-build` 2, `@tauri-apps/cli` 2.12), paquet Rust `unifil-desktop`.
- Windows : WebView2 et MSVC Build Tools. macOS et Linux : non vérifiés à ce jour.

## Frontières

- `src/main.rs` : fenêtre et commande `dispatch(state, request: String)`, qui transmet la requête au cœur. Plus tard : fichiers et impression.
- Aucune règle métier ici : tout ce qui décide vit dans `crates/core-model`.
- `tauri.conf.json` : `devUrl` `http://localhost:5173`, `frontendDist` `../ui/dist`, identifiant provisoire `be.unifil.app`.
- `gen/` et `target/` sont générés, jamais modifiés à la main.

## Règles

- Une seule commande Tauri exposée à l'interface : `dispatch`. Toute nouvelle commande se justifie (accès fichier, impression) et ne contient pas de métier.
- `capabilities/default.json` reste au minimum : chaque permission ajoutée est demandée à l'utilisateur et justifiée.
- La version desktop n'a ni limite de circuits ni filigrane (`Entitlements` sans limite dans `main.rs`).
- L'icône de `icons/` est provisoire, comme le nom et l'identifiant.

## Commandes

Depuis la racine :

```bash
pnpm dev:desktop                 # reconstruit le cœur en WebAssembly puis lance tauri dev
cargo build -p unifil-desktop    # vérifie que l'enveloppe compile
```

## Pièges connus

Aucun relevé à ce jour.
