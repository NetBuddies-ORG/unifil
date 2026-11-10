# Unifil (nom de code provisoire)

Application desktop (Windows / macOS / Linux) pour dessiner le **schéma unifilaire** et le **plan de position** d'une installation électrique belge (RGIE / AREI, Livre 1) et exporter un **dossier PDF** prêt pour le contrôle.

## À lire avant de travailler

| Sujet | Document |
|---|---|
| Pourquoi, pour qui, concurrence | `docs/00-vision.md` |
| Règles métier RGIE (avec statut de vérification) | `docs/01-domaine-rgie.md` |
| Périmètre fonctionnel, export, cartouche | `docs/02-specification-fonctionnelle.md` |
| Stack, modèle de données, budgets de performance | `docs/03-architecture.md` |
| Principes UX pour utilisateurs peu à l'aise | `docs/04-ux.md` |
| Phases et questions ouvertes | `docs/05-roadmap.md` |
| Relevé des symboles et figures officiels | `docs/06-symboles-rgie.md`, images dans `docs/reference/rgie-livre1-v07/` |
| Décisions d'architecture | `docs/adr/` |

## Règles non négociables

1. **Un seul modèle.** Un point (prise, luminaire, appareil…) existe une fois ; l'unifilaire et le plan de position n'en sont que deux vues. Aucune donnée dupliquée entre les deux.
2. **Toute mutation passe par une commande** du cœur Rust (annulable, testable). Le frontend ne modifie jamais le document directement.
3. **Budgets de performance** (`docs/03-architecture.md`) : une régression au-delà du budget bloque la fusion.
4. **Aucune règle RGIE sans référence.** Chaque règle de validation cite son article et porte un statut `vérifié` / `à vérifier` dans `docs/01-domaine-rgie.md`.
5. **Hors-ligne d'abord.** Aucune fonction du cœur ne dépend du réseau. Pas de télémétrie sans consentement explicite.
6. **Textes d'interface** : jamais en dur, toujours via i18n (FR, NL, DE), vocabulaire validé par `docs/04-ux.md`.
7. **Dépendances** : chaque ajout se justifie (poids, licence, maintenance). Préférer la bibliothèque standard.

## Sous-agents (`.claude/agents/`)

- `expert-rgie` — toute question réglementaire, symboles, règles de validation.
- `architecte-coeur` — cœur Rust, modèle de données, commandes, format de fichier.
- `concepteur-ux` — parcours, libellés, accessibilité, simplicité.
- `rendu-export` — bibliothèque de symboles, rendu des deux vues, export PDF et cartouche.
- `qa-performance` — tests, budgets de performance, vérification multi-OS.

## Langue

Documentation et interface en français d'abord. Code, identifiants et messages de commit en anglais.

## Code du prototype

Deux cibles, une base de code (`docs/adr/0002-cible-web.md`) : application desktop (Tauri) et version web (WebAssembly).

| Dossier | Rôle |
|---|---|
| `crates/core-model` | Cœur métier Rust. Ni fichier, ni réseau, ni threads, ni horloge : il doit compiler en WebAssembly |
| `crates/core-wasm` | Enveloppe web du cœur |
| `src-tauri` | Enveloppe desktop |
| `ui` | Interface Svelte 5 + TypeScript, commune aux deux cibles ; elle ne parle au cœur que par `ui/src/lib/bridge.ts` |
| `maquette` | Maquette HTML qui a validé le parcours ; référence pour ce qui reste à porter |

Commandes : `pnpm test` (cœur), `pnpm dev:web`, `pnpm dev:desktop`. Détails dans `README.md`.

Règle non négociable supplémentaire : **8. Les deux cibles compilent.** Un changement du cœur qui casse la cible WebAssembly bloque la fusion.
