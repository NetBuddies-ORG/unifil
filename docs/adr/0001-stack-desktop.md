# ADR 0001 — Stack de l'application desktop

- **Statut :** proposé (à confirmer par le prototype de la phase 0)
- **Date :** 2026-11-10

## Contexte

Il faut une application Windows / macOS / Linux, très légère (machines anciennes), très simple d'usage, avec un éditeur graphique, un export PDF fidèle et un fonctionnement hors-ligne. L'équipe est petite : une seule base de code.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **Tauri 2 + cœur Rust + Svelte 5** | Installeur de quelques Mo ; mémoire nettement inférieure à Electron ; interface riche et accessible avec les technologies web ; cœur Rust rapide et testable ; mises à jour et signature intégrées | Webview différente selon le système (WebView2, WKWebView, WebKitGTK) : écarts de rendu possibles, Linux le plus fragile ; deux langages |
| Electron | Rendu identique partout, écosystème immense | Installeur d'environ 85 Mo et plus, mémoire de plusieurs centaines de Mo : contraire à l'objectif principal |
| Rust natif (Slint, egui, iced) | Le plus léger, aucun moteur web | Composants d'interface, accessibilité, saisie de texte et internationalisation moins mûrs ; interface soignée plus coûteuse ; licence de Slint à examiner pour un produit commercial |
| Qt (C++ ou QML) | Mûr, performant, excellent pour le dessin | Licence commerciale coûteuse ou contraintes LGPL ; C++ ; installeur plus lourd |
| Flutter desktop | Rendu identique partout, bon outillage | Dart, export PDF vectoriel et impression moins directs, poids intermédiaire |
| .NET (Avalonia) | Productif, proche de l'existant du marché | Runtime à embarquer, mémoire supérieure |

Ordres de grandeur relevés dans des comparatifs publics (non mesurés sur notre cas, et souvent publiés par des parties intéressées) : installeur Tauri de 2 à 10 Mo contre environ 85 Mo et plus pour Electron ; mémoire au repos de 30 à 50 Mo contre 150 Mo et plus. Aucun de ces comparatifs ne mesure un éditeur graphique.

## Décision

**Tauri 2, cœur métier en Rust, interface en Svelte 5 + TypeScript, rendu des vues en SVG, PDF généré par le cœur.**

Raisons :

1. C'est l'option qui tient le budget de poids et de mémoire tout en gardant une interface facile à soigner, ce qui compte autant que la performance pour le public visé.
2. Le PDF étant produit par le cœur Rust, les différences entre webviews ne touchent pas le livrable.
3. Svelte compile vers peu de JavaScript et n'embarque pas de runtime lourd ; SolidJS serait un choix équivalent.
4. Le cœur indépendant de Tauri garde ouvertes une version web (WebAssembly) et une sortie de Tauri si nécessaire.

## Risques et parades

| Risque | Parade |
|---|---|
| Performances ou défauts de rendu SVG sous WebKitGTK | Prototype en phase 0 sur une machine Linux modeste ; bascule vers Canvas 2D possible pour la vue plan |
| WebView2 absent sur d'anciens Windows 10 | Installeur avec amorce WebView2 ; test sur machine vierge |
| Latence IPC pendant les glissements | État transitoire côté interface, une commande au relâchement ; patchs d'état plutôt qu'état complet |
| Écarts entre écran et PDF | Un seul jeu de symboles et une seule mise en page, calculée par le cœur ; tests de non-régression visuelle |

## Critères de validation du prototype (phase 0)

Sur la machine de référence et sur un Linux modeste : 400 points affichés, glisser et zoom fluides, démarrage et mémoire dans les budgets de `docs/03-architecture.md`, un PDF A4 vectoriel avec cartouche identique sur les trois systèmes. En cas d'échec sous Linux uniquement : Canvas 2D. En cas d'échec général : réexaminer Slint ou Qt.
