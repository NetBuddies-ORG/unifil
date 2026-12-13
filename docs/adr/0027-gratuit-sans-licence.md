# ADR 0027 — Unifil est gratuit pour tous : ni licence, ni offre pro, ni mention sur le PDF

- Date : 26 novembre 2026.
- Statut : réalisé et vérifié en local (macOS ; voir « Vérification »).
- Remplace : [ADR 0008](0008-licence.md) en entier (deux offres, licence signée, versions acquises).
- Complète : [ADR 0002](0002-cible-web.md) (la version web n'est plus « l'offre gratuite »), [ADR 0004](0004-pdf-vectoriel.md) (plus de transparence dans le PDF), [ADR 0005](0005-accueil.md) (Réglages à trois onglets), [ADR 0020](0020-site-vitrine.md) (le site n'annonce plus d'offres).

## Contexte

L'ADR 0008 séparait une offre gratuite, dont chaque feuille du PDF portait « Non valable pour le contrôle », et une offre pro, payée par une clé signée vérifiée sans réseau. État au 26 novembre 2026 :

- Lots 1 et 2 de l'ADR 0008 réalisés : briques `crates/core-license` (vérification, dépendance `ed25519-compact`) et `crates/license-tool` (émission des clés), onglet « Ma licence » sur desktop, mention écrite par le cœur (`mark.rs`), nom du titulaire en pied de page, date de sortie `RELEASE_DATE` dans `src-tauri`.
- Aucune clé de production n'a été créée (`PRODUCTION_KEYS` vide), aucune licence vendue : personne ne perd rien.
- L'offre n'a jamais figuré dans le fichier `.unifil` (ADR 0008, « jamais dans un fichier »).
- Le site vitrine annonçait trois situations tarifaires sans montant (ADR 0020).

Décision du porteur, le 26 novembre 2026 : « je veux que ce soit gratuit ». Réponses aux questions de l'analyse, le même jour : la gratuité est définitive, le PDF sort sans aucune mention, le site retire sa section « Offres », l'application ne parle plus du prix.

## Décision

- **Une seule offre, gratuite, pour tous, sur les deux cibles.** Toutes les fonctions, aucun compte, aucune clé.
- **Le PDF est complet pour tout le monde.** La case de l'organisme agréé porte son nom et l'emplacement de sa signature, sur chaque feuille ; ni mention, ni mosaïque, ni pied de page « Licence : … ». Le PDF n'utilise plus d'état graphique de transparence (`/ExtGState`).
- **Retirés, ne pas réintroduire sans nouvel ADR :**
  - `crates/core-license` et `crates/license-tool` (et la dépendance `ed25519-compact`) ;
  - `Entitlements`, `View.entitlements`, `Engine::set_entitlements` ; `Engine::new()` et `new WasmEngine()` ne prennent plus d'argument ;
  - `crates/core-model/src/mark.rs` et le champ `alpha` de `Item::Text` ;
  - côté desktop : `licence.txt`, `RELEASE_DATE`, les commandes `licence`, `set_licence`, `remove_licence` ;
  - côté interface : l'onglet « Ma licence », « Saisir ma licence » à l'étape Dossier, les textes `offer.*`, `licence.*`, `dossier.free`, `block.licensed`, « Bêta gratuite ».
- **L'application ne parle pas du prix** : « Bêta », « Version bêta », « Version web ». Rien qui laisse entendre une offre payante à venir.
- **Gratuit ne veut pas dire code source ouvert.** La licence du code reste `UNLICENSED` (`Cargo.toml`) ; l'ouverture du code est une question séparée (`docs/05-roadmap.md`).
- **Fichiers déjà enregistrés** : rien ne change, le format `.unifil` n'a jamais porté l'offre. Un `licence.txt` éventuel dans le dossier de configuration d'un desktop n'est plus lu ni effacé.

## Alternatives écartées

- Garder le mécanisme de licence en sommeil, la mention éteinte : du code, des tests et une dépendance cryptographique à entretenir pour rien. Le travail reste dans l'historique git si un jour il faut revenir à une offre payante.
- Garder la mention « Non valable pour le contrôle » sur un PDF gratuit : « gratuit » voudrait alors dire « inutilisable pour le contrôle », ce qui est l'ancienne offre gratuite.
- Annoncer « Unifil est gratuit » dans À propos : plus simple de ne rien promettre sur le prix.

## Vérification

Vérifié en local le 26 novembre 2026, sur macOS :

- `pnpm test` (cœur) : le test `every_sheet_leaves_the_approved_body_its_name_and_a_place_to_sign` vérifie sur chaque feuille le nom de l'organisme, deux emplacements de signature et l'absence de toute mention ; `the_file_is_a_well_formed_ascii_pdf` vérifie qu'aucun PDF ne contient la mention ni d'`ExtGState`.
- `cargo test -p unifil-desktop`, `pnpm build:web` : les deux cibles compilent.
- `Cargo.lock` ne contient plus `ed25519-compact`.

Non vérifié : Windows et Linux (la CI le fera au prochain push) ; l'écran desktop n'a pas été ouvert.

## Conséquences

- Le contrat du cœur change (`View` sans `entitlements`, `Item::Text` sans `alpha`) : `ui/src/lib/types.ts`, `bridge.ts` et `perf/web/bench-wasm.mjs` suivent dans le même changement.
- `AGENTS.md`, `crates/AGENTS.md`, `src-tauri/AGENTS.md` et la documentation ne parlent plus d'offres. La ligne « Licence » de la validation et de la CI disparaît.
- Les installeurs 0.1.0, s'ils ont circulé, gardent l'écran « Ma licence » ; la version suivante le retire.
- Reste ouvert : l'ouverture du code source, le financement du projet.
