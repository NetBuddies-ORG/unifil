# AGENTS.md — Cœur Rust (`crates/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/03-architecture.md](../docs/03-architecture.md). Ce guide complète la racine pour ce dossier.

## Stack

- Rust édition 2021, vérifié avec Rust 1.90 ; cible supplémentaire `wasm32-unknown-unknown`.
- `serde` 1 et `serde_json` 1 : seules dépendances de `core-model`.
- `wasm-bindgen` 0.2 dans `core-wasm` ; module produit par `wasm-pack` 0.15.

## Frontières

- `core-model` : tout le métier. `model.rs` (document), `catalog.rs` (types de points, câbles, modes de pose), `command.rs` (mutations), `labels.rs` (repérage), `rules.rs` (règles RGIE), `layout.rs` (scène de mise en page), `listing.rs` (liste des circuits), `engine.rs` (porte d'entrée, annulation), `file.rs` (contenu du fichier `.unifil` et validation de tout document venu de l'extérieur), `symbols.rs` (dessins des symboles, source unique de l'écran et du PDF), `dossier.rs` (feuilles du dossier imprimé), `pdf.rs` (écriture du PDF), `metrics.rs` (largeurs des polices standard, généré par `docs/outils/gen_metrics.py`, jamais modifié à la main), `templates.rs` (modèles de départ intégrés, et liste des modèles personnels), `thumbnail.rs` (miniature du schéma, sans texte saisi), `plan.rs` (plan de position : ce qui reste à placer, scène d'un niveau, limites), `trikker.rs` (export du projet au format de Trikker, sens unique, `docs/adr/0029-export-trikker.md` ; une valeur du format ne s'y ajoute qu'après l'avoir vue dans un fichier de Trikker, table dans `docs/08-export-trikker.md`), `trikker_read.rs` (lecture d'un fichier Trikker en nouveau projet, `docs/adr/0030-import-trikker.md` : petit lecteur XML sans `DOCTYPE` ni entité déclarée, projet construit par les commandes puis validé par `file::validate`, écarts dans `Reply::report`).
- `core-wasm` : enveloppe web, aucune règle métier. Elle expose `new WasmEngine()` et `dispatch`.
- `core-model` ne connaît ni fichier, ni réseau, ni threads, ni horloge : il doit compiler en WebAssembly. La date vient de l'enveloppe.
- Compilation `release` (`docs/adr/0016-coeur-optimise-vitesse.md`) : `core-model`, `core-wasm`, `serde` et `serde_json` en `opt-level = 3`, tout le reste en `"z"`. Une brique du cœur sur le chemin d'un clic rejoint la liste ; une dépendance du desktop n'y entre pas sans mesure.

## Règles

- Une seule porte : `Engine::dispatch(&str) -> String` (JSON dans les deux sens). Pas d'autre fonction publique appelée par les enveloppes.
- La vue ne porte que ce que l'écran annoncé dessine (`Request::Show`, `docs/adr/0015-vue-par-ecran.md`) : `sheets` et `pages` sur l'écran Dossier, un seul plan sur l'écran Plan, des listes vides ailleurs. Une nouvelle partie coûteuse de la vue suit la même règle ; `Request::Pdf` ne dépend jamais de l'écran.
- Toute mutation est une variante de `Command` appliquée par `apply` ; elle a un test et reste annulable.
- Le cœur renvoie des codes (`CoreError`, `Finding.code`, clés du catalogue), jamais de texte destiné à l'utilisateur : la traduction se fait dans `ui/src/lib/i18n.ts`. Seule exception, le dossier imprimé : le cœur y place les traductions que l'interface lui envoie (`Request::Texts`), sans en écrire lui-même (`docs/adr/0004-pdf-vectoriel.md`).
- Une prise se dessine d'après ses options (`Point::socket_flags`, `symbols::on_diagram`). Une combinaison absente du tableau 2.23 passe en légende (`symbols::official_socket`) ; seules les variantes utilisées par le document sont envoyées à l'interface (`symbols::for_document`).
- Un symbole s'ajoute dans `symbols.rs`. Il n'utilise que ce que `pdf.rs` sait lire (`path` M L H V Q T A Z, `circle`, `rect`, `text`, `g transform`) : une autre forme manquerait au PDF sans erreur.
- Plan de position (`docs/adr/0009-plan-de-position.md`) : un `Placement` dit ce qu'il représente (`Placed`) et où, sans rien copier du point. Ce qui reste à placer est calculé (`plan::wanted`), jamais enregistré ; `apply` finit par `plan::prune`, qui retire les symboles devenus en trop dans la même commande. Une commande qui change ce qu'un point met sur le plan (quantité, commande, type) n'a rien d'autre à faire.
- Ouvertures, escaliers et symboles au mur (`docs/adr/0013-ouvertures-et-symboles-au-mur.md`) : une `Opening` appartient à un mur (`at` depuis son départ) et n'a pas de coordonnées ; `apply` finit par `plan::tidy`, qui la garde dans son mur. Le dessin d'une ouverture ou d'un escalier se calcule une fois (`plan::opening_views`, `plan::stair_views`) pour l'écran et le dossier. Ce qui s'accroche à un mur, et à quelle distance, se décide dans `plan::mount`.
- Murs (`docs/adr/0019-murs-exterieurs-et-cloisons.md`) : un mur est extérieur (30 cm) ou cloison (10 cm, défaut et anciens fichiers), sur son axe ; son épaisseur vient de `WallKind::thickness_cm`, jamais d'une constante. Une distance de collage (`plan::mount`) se compte depuis la face du mur ; ce qui dessine une ouverture prend l'épaisseur de son mur.
- Fond de plan (`docs/adr/0018-fond-de-plan.md`) : une image n'entre jamais dans le document ni dans la vue. Le niveau la nomme par sa clé (`Floor.background`), le moteur la garde à côté (`Engine.pictures`, ajout seulement tant que le projet est ouvert), le fichier l'écrit dans `pictures`. Toute image est vérifiée par `picture::check` (JPEG ou PNG, en-tête, tailles) ; `SetBackground` ne vient que du moteur. Le fond n'est jamais imprimé : le cadrage de la feuille (`plan::bounds_with`) l'ignore. Les images posées sur le plan (`Floor.images`, format 20, `docs/adr/0031-images-et-zones-du-plan.md`) suivent la même règle de garde, mais sont imprimées : JPEG seulement, écrit tel quel dans le PDF ; avec les zones de couleur (`Floor.zones`), elles comptent dans le cadrage et passent sous les murs et les symboles.
- Meubles du plan (`docs/adr/0017-meubles-escaliers-et-sens-des-portes.md`) : une liste fixe (`plan::FURNITURE`), dessinée par le cœur (`plan::furniture_lines`) pour l'écran, la liste et la feuille. Un meuble n'est jamais un appareil électrique : un appareil est un point du catalogue, placé comme symbole (un test le vérifie). Un meuble n'a ni repère ni légende, et ne compte dans aucune règle.
- Tableaux (`docs/adr/0010-tableaux.md`) : le tableau principal est `boards[0]`, sans `feed` ; un sous-tableau est alimenté par un circuit sans point d'un autre tableau. `Circuit.differential` désigne un différentiel ou un sous-tableau (`Document::holder`), jamais le tableau principal. Une règle qui cherche « le différentiel en amont » remonte les tableaux par `Document::upstream` ; un départ n'est pas un circuit terminal. Les lettres suivent `Document::ordered_circuits`, une seule suite pour toute l'installation.
- Câble et protection (`docs/adr/0011-cable-et-protection.md`) : une règle de section prend `Circuit::smallest_section` (tronçons compris) ; un disjoncteur différentiel de 30 mA au plus (`Circuit::own_30ma`) est le différentiel propre de son circuit et ne compte pas pour le 30 mA en amont. Aucun pouvoir de coupure sous 3 kA n'est proposé ni accepté.
- Dérivations et commandes (`docs/adr/0024-interrupteurs-sur-le-fil.md`, `docs/adr/0025-telerupteur-et-boutons-poussoirs.md`, format 17) : un circuit est une liste de `Branch` (1 à `MAX_ITEMS` = 8 éléments, câble propre et appareil de tableau sur la dérivation). Une commande est un `Point` dont le genre a `Kind.switch` ; ce qu'elle commande se calcule (`Branch::roles`, `Branch::groups`), rien n'est enregistré. Seuls les `Role::Load` sont numérotés et comptés par les règles ; le repère d'une commande est dans `Labels.points` ; le nombre de ses symboles sur le plan vient de `plan::wanted` (`Placed::Intermediate` pour les E9). Un télérupteur de dérivation porte ses boutons-poussoirs (`Branch.buttons`, 1 à 10 ; `Placed::Button` sur le plan, repère dans `Labels.branches`), une minuterie aussi (0 à 10, format 19, `docs/adr/0028-minuterie-et-prise-commandee.md`) : `Branch::buttons_ok` dit ce qui est permis ; le bouton-poussoir n'est plus un élément de la suite. Une prise marquée `controlled` entre dans le groupe des commandes qui la précèdent (`Branch::controllable`), jamais dans ce que pilote un appareil de tableau (`Branch::switchable`). Un fichier de format 15 ou 16 passe par `migrate.rs` (`to_16`, `to_17`) avant l'analyse typée, comme `Request::Load`.
- Un modèle de `templates.rs` est construit par les commandes et passe toutes les règles (`every_template_builds_and_breaks_no_rule`) ; son contenu se relit avec l'agent `expert-rgie`.
- Un modèle personnel (`docs/adr/0007-modeles-personnels.md`) s'écrit par `file::write_template` et se relit par `file::read_template` à chaque usage : mêmes contrôles qu'un fichier, cadre vidé. Il n'est pas tenu de passer les règles : ses constats restent visibles. `file::read` refuse un fichier qui porte un `kind`.
- `rules::REFERENCE` liste chaque règle de `check` avec son article et sa date d'entrée (`since`) : une règle ajoutée ou changée y entre, et une entrée « unifil » s'ajoute à `rules::CHANGES` (les plus récentes d'abord ; un test le vérifie).
- Une entrée « rgie » de `rules::CHANGES` cite sa source (adresse) et reste `verified: false` tant que le texte officiel n'a pas été lu ; son contenu se relit avec l'agent `expert-rgie`.
- Le PDF reste en ASCII (flux non compressés, chaînes échappées) : il voyage tel quel dans la réponse JSON.
- Chaque `Finding` de `rules.rs` cite son article (`reference`) et son statut (`verified`), aligné sur `docs/01-domaine-rgie.md`. Une règle de simple cohérence, sans article, le dit explicitement.
- Une seule offre, gratuite (`docs/adr/0027-gratuit-sans-licence.md`) : ni droits, ni licence, ni mention dans le cœur ; ne pas les réintroduire sans nouvel ADR.
- Changer le format du document : incrémenter `FORMAT_VERSION` dans `model.rs`, ajouter la migration dans `file::read` et son test, et dire ce que deviennent les anciens documents.
- Un nouvel invariant garanti par une commande est aussi vérifié par `file::validate` : un fichier ne doit pas pouvoir faire entrer un document qu'aucune commande ne produirait.
- La mise en page (`layout.rs`, `dossier.rs`) est calculée ici pour que l'écran et le PDF soient identiques ; l'interface ne recalcule aucune position.

## Commandes

```bash
pnpm test            # cargo test -p core-model
pnpm wasm            # reconstruit le module WebAssembly dans ui/src/lib/core-wasm
```

## Pièges connus

- **`wasm-opt` refuse le module** : garder `wasm-opt = ["-Oz", "--enable-bulk-memory", "--enable-nontrapping-float-to-int"]` dans `core-wasm/Cargo.toml`. Sinon `pnpm wasm` échoue à l'optimisation, car Rust émet des opérations mémoire groupées (vu le 10 novembre 2026).
- **`strip = true` casse `wasm-bindgen`** : garder `strip = "debuginfo"` dans le profil `release` du `Cargo.toml` racine. Sinon la section qui décrit les fonctions WebAssembly disparaît et la génération échoue (vu le 10 novembre 2026).
