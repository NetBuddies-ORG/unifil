# ADR 0016 — Le cœur est compilé pour la vitesse, le reste pour la taille

- Date : 12 novembre 2026.
- Statut : réalisé et vérifié en local (macOS, cœur natif, cœur WebAssembly dans Node et dans Chrome, installeur macOS arm64). Non mesuré sous Windows ni sous Linux.
- Remplace : rien.
- Complète : [ADR 0002](0002-cible-web.md) (budget du module WebAssembly), [ADR 0015](0015-vue-par-ecran.md).

## Contexte

Le profil `release` du `Cargo.toml` racine compilait tout en `opt-level = "z"`, c'est-à-dire en optimisant la taille. Mesures du 12 novembre 2026 sur le projet de référence, après l'ADR 0015 (`docs/performance/rapport-2026-11-12.md`, § 13).

**Le cœur était le premier poste d'un clic.** À ×6 (processeur émulé 6 fois plus lent dans Chrome), un clic durait environ 60 ms, dont environ 24 ms dans le cœur WebAssembly, pour un budget de 50 ms. En natif, la conversion de la vue en JSON (`serde_json`) faisait 60 % d'un clic.

**Essai de cinq réglages du cœur WebAssembly**, mesurés dans Node 20 sur 40 répétitions, en médiane :

| Réglage | Module (gzip) | Clic, `dispatch` seul | Clic + `JSON.parse` | PDF |
|---|---|---|---|---|
| `"z"` (avant) | 267 Kio | 5,60 ms | 6,81 ms | 47,8 ms |
| `"s"` | 274 Kio | 3,04 ms | 4,27 ms | 32,2 ms |
| `2` | 319 Kio | 1,90 ms | 3,17 ms | 27,8 ms |
| `3` | 325 Kio | 1,86 ms | 3,18 ms | 27,7 ms |
| `3` sans `wasm-opt` | 343 Kio | 1,94 ms | 3,09 ms | 30,1 ms |
| `3` pour le cœur et `serde` seulement (retenu) | 322 Kio | 2,11 ms | 3,48 ms | 27,8 ms |

## Décision

- Dans le `Cargo.toml` racine, `core-model`, `core-wasm`, `serde` et `serde_json` sont compilés en `opt-level = 3` (`[profile.release.package.*]`). Le reste du profil `release` reste en `"z"` : Tauri, la webview et les autres dépendances du desktop.
- `wasm-opt -Oz` reste dans `crates/core-wasm/Cargo.toml` : il réduit le module sans ralentir le cœur de façon mesurable.
- Une nouvelle brique du cœur dont le coût compte pour un clic (mise en page, règles, sérialisation) rejoint cette liste. Une dépendance ajoutée au desktop n'y entre pas sans mesure.

## Alternatives écartées

- **`opt-level = 3` pour tout le profil** : l'application desktop grossirait sans gain mesuré, puisque Tauri n'est pas sur le chemin d'un clic.
- **`"s"`** : près de deux fois moins rapide que `3`, pour seulement 48 Kio de moins compressés.
- **Garder `"z"`** : 24 ms de cœur à ×6, de loin la plus grosse part d'un clic.
- **Supprimer `wasm-opt`** : un module plus gros et un PDF plus lent.

## Vérification

Vérifié en local le 12 novembre 2026 sous macOS (Mac M4 Pro).

- Cœur natif (`bench_core`, écran Installation, 30 répétitions) : un clic `apply SetBreaker` passe de 1,93 à 1,06 ms, `open_path` de 8,84 à 5,74 ms, `export_pdf` de 25,6 à 20,1 ms.
- Cœur WebAssembly (`bench-wasm.mjs`, Node 20, écran Installation) : clic + `JSON.parse` de 6,48 à 3,48 ms, PDF + `JSON.parse` de 48,3 à 30,7 ms.
- `pnpm build:web` : le module fait 1 007,70 Ko, soit 331,83 Ko compressé par Vite, pour un budget de 1,5 Mo.
- `CI=true pnpm build:desktop` : le DMG arm64 passe de 2 904 748 à 3 039 405 octets, pour un budget de 15 Mo. Le binaire fait 6 578 928 octets.
- `pnpm test`, `cargo test -p unifil-desktop` et `cargo test -p core-license -p license-tool` passent.
- Non mesuré : Windows, Linux, et la machine de référence de 2015.

## Conséquences

- **Les deux cibles** profitent du même gain, puisque le même code est compilé pour le natif et pour WebAssembly.
- **Le module web** grossit d'environ 55 Kio compressés. Le premier affichage sur une connexion moyenne n'a pas été remesuré.
- **La compilation `release` du cœur** est un peu plus longue ; le build desktop a pris 73 s, contre 74 s avant.
- **Agents** : la règle est reportée dans `crates/AGENTS.md`. Une régression de taille au-delà du budget bloque la fusion (règle 3 de `AGENTS.md`).
