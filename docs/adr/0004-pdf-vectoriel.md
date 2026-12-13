# ADR 0004 — Le cœur écrit le PDF lui-même, avec les polices standard du PDF

- Date : 11 novembre 2026.
- Statut : réalisé et vérifié en local (macOS ; voir « Vérification »).
- Remplace : rien. Tranche la question « Bibliothèques candidates » de la section « Export PDF » de `docs/03-architecture.md`.
- Complète : [ADR 0002](0002-cible-web.md), [ADR 0003](0003-fichier-unifil.md).

## Contexte

Le dossier ne s'exportait que par l'impression du navigateur : rendu dépendant de la webview, impression réelle jamais vérifiée, aucun PDF côté cœur. `docs/03-architecture.md` demande un PDF vectoriel produit par le cœur, identique sur les trois systèmes, à texte sélectionnable, dont l'aperçu montre exactement le contenu.

Deux obstacles :

- les dessins des symboles vivaient dans l'interface (`ui/src/lib/symbols.ts`), hors de portée du cœur ;
- la composition des feuilles (cadre, titre, légende, liste des circuits, cartouche) vivait dans `Dossier.svelte`.

Contraintes : module WebAssembly sous 1,5 Mo (ADR 0002 ; 332 Ko avant ce changement), dépendances justifiées (`AGENTS.md`, règle 7), cœur sans texte destiné à l'utilisateur.

## Décision

**Une seule source pour l'écran et le PDF.**

- `symbols.rs` : les dessins des symboles, portés tels quels de `symbols.ts` (mêmes fragments SVG). La vue les transmet (`View.symbols`) ; `ui/src/lib/symbols.svelte.ts` ne fait plus que les retrouver par nom.
- `dossier.rs` : les feuilles du dossier (`View.sheets`, envoyées seulement sur l'écran Dossier depuis l'[ADR 0015](0015-vue-par-ecran.md)) en primitives simples (rectangle, trait, texte, symbole) et l'emplacement du schéma. `Dossier.svelte` les dessine sans rien calculer ; le PDF dessine les mêmes.
- Les textes du dossier restent dans `ui/src/lib/i18n.ts`. L'interface envoie ses traductions au démarrage (`Request::Texts`) ; le cœur les place et les mesure pour couper ce qui dépasse, sans en écrire lui-même. Une clé absente s'affiche telle quelle, ce qui la rend visible. La langue du dossier pourra ainsi différer de celle de l'interface (`docs/04-ux.md`).

**Un écrivain PDF maison, sans dépendance** (`pdf.rs`, environ 700 lignes avec les tests).

- PDF 1.4, une page par feuille, A4 ou A3 paysage selon le document.
- Polices : les polices standard du PDF (Helvetica, Helvetica-Bold, Helvetica-Oblique pour les renvois, Symbol pour « Δ »), en codage WinAnsi. Les largeurs viennent des fichiers de métrique d'Adobe (`metrics.rs`, généré par `docs/outils/gen_metrics.py`) : centrage et coupure du texte exacts, à l'écran comme dans le PDF. Un caractère hors WinAnsi s'imprime « ? ».
- Le sous-ensemble SVG des symboles est interprété : `path` (M, L, H, V, Q, T, A, Z, absolus et relatifs ; arcs et courbes quadratiques convertis en courbes de Bézier cubiques), `circle`, `rect`, `text`, `g transform`.
- Flux non compressés et chaînes échappées : le fichier est de l'ASCII pur, qui voyage tel quel dans la réponse JSON (`Reply.file`) sur les deux cibles.
- ~~Filigrane de l'offre gratuite : transparence par un état graphique (`/ca 0.13`).~~ Retiré le 26 novembre 2026 ([ADR 0027](0027-gratuit-sans-licence.md)) : le PDF n'a plus aucune transparence.

**Enveloppes.** Desktop : commande Tauri `export_pdf`, fenêtre « Enregistrer » (filtre PDF, par défaut à côté du projet, nom du projet), écriture atomique. Web : téléchargement. Le bouton « Enregistrer le PDF » remplace « Imprimer » ; l'impression passe par le lecteur de PDF.

## Alternatives écartées

- **`krilla`** : polices embarquées et sous-ensembles, mais des dizaines de crates (lecture et découpe de polices) dans le module WebAssembly, et une police à embarquer (300 à 700 Ko par graisse) pour un dossier qui n'utilise que du texte latin.
- **`printpdf`** : même coût de dépendances, API qui change souvent d'une version à l'autre.
- **`usvg` + `svg2pdf`** : un moteur SVG complet pour une vingtaine de formes simples.
- **Imprimer la webview** : rendu différent selon WebView2, WKWebView et WebKitGTK ; c'est ce qu'on quitte.
- **Garder la composition des feuilles dans l'interface et la refaire en Rust** : deux mises en page à tenir d'accord, et un aperçu qui peut mentir.

## Vérification

Vérifié en local le 11 novembre 2026, sur macOS :

- `pnpm test` (42 tests) : largeurs Adobe, échappement ASCII, chemins relatifs, courbes et arcs, Δ pris dans la police Symbol, fichier bien formé (table des références croisées, longueur de chaque flux, `startxref`), traductions reçues de l'interface, coupure du texte, légende des symboles hors tableau officiel, filigrane.
- Un PDF produit par le cœur, rendu par l'aperçu de macOS (PDFKit) : schéma, symboles, renvois verticaux, légende, cartouche, liste des circuits et filigrane conformes à l'aperçu.
- Version web, dans le navigateur : aperçu dessiné à partir des feuilles du cœur, PDF téléchargé (`application/pdf`, deux pages, accents conservés).
- Mesures sur le projet de référence (40 circuits, 400 points), en natif : vue complète 2 ms, PDF de 714 Ko en 12 ms (budgets : 50 ms par action, 3 s par export). Module WebAssembly : 440 Ko, 173 Ko compressé (budget 1,5 Mo).
- `cargo build -p unifil-desktop` et `pnpm build:web` passent.

Non vérifié : la commande `export_pdf` dans la fenêtre desktop (fenêtre « Enregistrer » et fichier écrit), l'ouverture du PDF dans Acrobat, sous Windows et sous Linux, et une impression sur papier. Mesures WebAssembly non faites (seulement en natif).

## Conséquences

- Polices non embarquées : le lecteur de PDF utilise Helvetica ou un équivalent de mêmes largeurs (Arial, Liberation Sans, Nimbus Sans). La mise en page ne bouge pas ; le dessin des lettres peut varier légèrement. Un PDF/A (archivage) exigera des polices embarquées : à reprendre à ce moment-là, sans changer `dossier.rs`.
- Le texte néerlandais et allemand passe en WinAnsi. Une langue hors de ce codage demandera une police embarquée.
- `crates/AGENTS.md` : un symbole s'ajoute dans `symbols.rs` ; une primitive SVG nouvelle doit être lue par `pdf.rs` (sinon elle manque au PDF, sans erreur).
- `ui/AGENTS.md` : `{@html}` sert aux dessins venus du cœur ; la règle `@page` d'impression disparaît.
- `src-tauri/AGENTS.md` : `export_pdf` rejoint les commandes de fichier.
- Le plan de position (phase 2) s'ajoutera comme d'autres feuilles de `dossier.rs`, dessinées de la même façon.
