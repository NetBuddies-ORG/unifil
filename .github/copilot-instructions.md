# Instructions Copilot — Unifil

Lire le `AGENTS.md` de la racine avant toute modification. Si un `AGENTS.md` existe dans le dossier modifié (`crates/`, `ui/`, `src-tauri/`), il fait foi pour ce dossier. Ce fichier ne rappelle que l'essentiel ; en cas d'écart, `AGENTS.md` l'emporte.

## Rappels

- Toute mutation du document passe par une commande du cœur Rust ; l'interface ne modifie jamais le document.
- Aucun texte d'interface en dur : `ui/src/lib/i18n.ts`.
- Aucune règle RGIE sans article de référence (`docs/01-domaine-rgie.md`).
- Le cœur doit compiler en WebAssembly : ni fichier, ni réseau, ni threads, ni horloge dans `crates/core-model`.
- Interdit dans le code ajouté : tests désactivés, assertions retirées, `catch` vide, secrets.

## Validation

Depuis la racine :

| Zone | Commandes |
| --- | --- |
| Cœur | `pnpm test` (= `cargo test -p core-model`) |
| Cible web (cœur en WebAssembly + interface) | `pnpm build:web` |
| Cible desktop | `cargo build -p unifil-desktop` |

## Commits et titres de PR

- En anglais, à l'impératif, sujet court (« Add circuit listing to the dossier »).
- Pas de commit, de push, de tag ni de publication sans demande explicite.
