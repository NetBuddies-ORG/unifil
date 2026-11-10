# AGENTS.md — Cœur Rust (`crates/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/03-architecture.md](../docs/03-architecture.md). Ce guide complète la racine pour ce dossier.

## Stack

- Rust édition 2021, vérifié avec Rust 1.90 ; cible supplémentaire `wasm32-unknown-unknown`.
- `serde` 1 et `serde_json` 1 : seules dépendances de `core-model`.
- `wasm-bindgen` 0.2 dans `core-wasm` ; module produit par `wasm-pack` 0.15.

## Frontières

- `core-model` : tout le métier. `model.rs` (document), `catalog.rs` (types de points, câbles, modes de pose), `command.rs` (mutations), `labels.rs` (repérage), `rules.rs` (règles RGIE), `layout.rs` (scène de mise en page), `listing.rs` (liste des circuits), `engine.rs` (porte d'entrée, annulation, offres).
- `core-wasm` : enveloppe web, aucune règle métier. Elle expose `WasmEngine::new(entitlements_json)` et `dispatch`.
- `core-model` ne connaît ni fichier, ni réseau, ni threads, ni horloge : il doit compiler en WebAssembly. La date vient de l'enveloppe.

## Règles

- Une seule porte : `Engine::dispatch(&str) -> String` (JSON dans les deux sens). Pas d'autre fonction publique appelée par les enveloppes.
- Toute mutation est une variante de `Command` appliquée par `apply` ; elle a un test et reste annulable.
- Le cœur renvoie des codes (`CoreError`, `Finding.code`, clés du catalogue), jamais de texte destiné à l'utilisateur : la traduction se fait dans `ui/src/lib/i18n.ts`.
- Chaque `Finding` de `rules.rs` cite son article (`reference`) et son statut (`verified`), aligné sur `docs/01-domaine-rgie.md`. Une règle de simple cohérence, sans article, le dit explicitement.
- Les limites d'offre (`Entitlements`) sont appliquées ici, pas dans l'interface.
- Changer le format du document : incrémenter `FORMAT_VERSION` dans `model.rs` et dire ce que deviennent les anciens documents.
- La mise en page (`layout.rs`) est calculée ici pour que l'écran et le futur PDF soient identiques ; l'interface ne recalcule aucune position.

## Commandes

```bash
pnpm test            # cargo test -p core-model
pnpm wasm            # reconstruit le module WebAssembly dans ui/src/lib/core-wasm
```

## Pièges connus

- **`wasm-opt` refuse le module** : garder `wasm-opt = ["-Oz", "--enable-bulk-memory", "--enable-nontrapping-float-to-int"]` dans `core-wasm/Cargo.toml`. Sinon `pnpm wasm` échoue à l'optimisation, car Rust émet des opérations mémoire groupées (vu le 10 novembre 2026).
- **`strip = true` casse `wasm-bindgen`** : garder `strip = "debuginfo"` dans le profil `release` du `Cargo.toml` racine. Sinon la section qui décrit les fonctions WebAssembly disparaît et la génération échoue (vu le 10 novembre 2026).
