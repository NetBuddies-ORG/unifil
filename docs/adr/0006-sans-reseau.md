# ADR 0006 — L'application ne peut pas communiquer avec le réseau

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local sur macOS (voir « Vérification »).
- Remplace : rien.
- Complète : [ADR 0002](0002-cible-web.md), [ADR 0003](0003-fichier-unifil.md), [ADR 0005](0005-accueil.md).

## Contexte

`AGENTS.md` pose « hors-ligne d'abord » et « pas de télémétrie sans consentement » ; `docs/03-architecture.md` demande « pas d'accès réseau depuis la webview ». Jusqu'ici c'était une discipline, pas un verrou : la politique de sécurité de contenu était vide (`"csp": null`), et rien n'empêchait une dépendance réseau d'entrer. Les données d'un dossier (adresses, clients) ne doivent jamais quitter la machine.

État constaté le 11 novembre 2026 : aucun appel réseau dans l'interface, police livrée avec l'application, permission `core:default` seule. `reqwest` et `hyper` figurent dans `Cargo.lock`, mais seulement pour des cibles mobiles de Tauri : ils ne sont compilés pour aucune cible desktop.

## Décision

**1. La fenêtre ne charge que ses propres fichiers** (politique de sécurité de contenu).

- Application empaquetée, `src-tauri/tauri.conf.json` : `default-src 'self'`, connexions limitées au canal interne de Tauri (`ipc:`, `http://ipc.localhost`), images `'self'` et `data:` (miniatures de schéma), pas de cadre, pas de formulaire, pas d'`eval`.
- `style-src 'unsafe-inline'` reste nécessaire : les dessins de symboles portent un attribut `style`. `dangerousDisableAssetCspModification: ["style-src"]` empêche Tauri d'y ajouter un jeton qui l'annulerait.
- Développement (`devCsp`) : la même politique, plus le serveur Vite (`localhost:5173`), et rien d'autre.
- Site construit (web et application empaquetée), `ui/vite.config.ts` : une balise `meta` avec la même politique, plus `'wasm-unsafe-eval'` pour le cœur en WebAssembly. Elle n'est pas injectée en développement.

**2. La fenêtre ne quitte pas l'application.** Un gestionnaire de navigation côté Rust (`stays_in_app` dans `main.rs`) refuse toute adresse autre que celle de l'application : ses pages empaquetées et, dans une construction de développement seulement, le serveur Vite.

**3. Aucune permission réseau.** Pas de plugin `http`, `shell`, `updater`, `websocket`, `upload` ni `localhost` ; aucune origine distante autorisée à appeler le cœur.

**4. Aucune bibliothèque réseau côté Rust** pour les quatre cibles desktop (macOS Apple Silicon et Intel, Windows, Linux) : clients HTTP, TLS, sockets.

**5. Des tests gardent ces verrous** (`src-tauri/tests/no_network.rs`, lancés par `cargo test -p unifil-desktop`) : arbre des dépendances de chaque cible, politiques desktop, développement et web sans source extérieure, permissions.

**Exceptions, à décider explicitement le moment venu :**

- **Liens vers le texte officiel du RGIE** (ADR 0005) : ils s'ouvrent dans le navigateur du système, par la commande d'ouverture du système ; l'application elle-même ne se connecte pas. Seules les adresses données par le cœur (`rules.rs`) s'ouvrent, comparées exactement ; aucun plugin ni permission n'a été ajouté.
- **Mises à jour automatiques** (phase 4) : seul usage réseau légitime de l'application. Un seul domaine, mises à jour signées, et une révision de cet ADR et de la liste des bibliothèques interdites.

## Alternatives écartées

- **S'en remettre à la relecture** : une dépendance transitive ou un fichier ouvert peut introduire un appel sans qu'on le voie.
- **Bac à sable du système seul** : macOS sait retirer le droit `network.client` à une application signée ; Windows et Linux n'ont pas d'équivalent simple. À ajouter pour macOS à la distribution, en plus des verrous ci-dessus.
- **`cargo deny`** : un outil de plus à installer ; un test Rust qui lit `cargo tree` fait le même contrôle avec les commandes de validation existantes.

## Vérification

Vérifié en local le 11 novembre 2026, sur macOS :

- `cargo test -p unifil-desktop` : aucune bibliothèque réseau pour les quatre cibles ; politiques sans source extérieure ; aucune permission réseau ; le contrôle détecte bien un hôte extérieur ; la navigation refuse toute adresse hors de l'application.
- Site construit (`pnpm ui:build`, servi par `vite preview`) dans le navigateur : l'application fonctionne (cœur WebAssembly, police, miniatures, schéma, PDF), sans violation de la politique ; `fetch`, image, WebSocket et script vers un hôte extérieur sont refusés.

- Application empaquetée (`tauri build --debug --no-bundle`) et construction de développement, lancées sur macOS : l'interface se charge et appelle le cœur sous la politique et le verrou de navigation (constaté par l'effet de la commande `startup`, pas à l'écran).

Non vérifié : le rendu à l'écran de l'application empaquetée (styles, miniatures) ; Windows et Linux ; le droit réseau retiré dans le bac à sable de macOS (à faire à la distribution).

## Conséquences

- Tout nouvel usage du réseau échoue aux tests : il faut modifier cet ADR et les listes de `no_network.rs` dans le même changement.
- Une ressource extérieure (police, image, script d'un CDN) ne se charge plus : tout est livré avec l'application.
- `src-tauri/AGENTS.md` et `ui/AGENTS.md` portent la règle.
