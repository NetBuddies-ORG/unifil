# ADR 0029 — Unifil exporte un projet au format de Trikker (`.trik`), dans un seul sens

- Date : 30 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web compilée, desktop compilé), 30 novembre 2026. **Aucun fichier produit n'a encore été ouvert dans Trikker** : c'est la vérification qui reste à faire par le porteur.
- Remplace : rien.
- Complète : [ADR 0004](0004-pdf-vectoriel.md) (un fichier rendu par le cœur, sans changer le document), [ADR 0010](0010-tableaux.md) et [ADR 0011](0011-cable-et-protection.md) (le modèle d'Unifil n'est pas l'arbre de Trikker), [ADR 0024](0024-interrupteurs-sur-le-fil.md), [ADR 0025](0025-telerupteur-et-boutons-poussoirs.md), [ADR 0028](0028-minuterie-et-prise-commandee.md).

## Contexte

Le porteur veut pouvoir remettre un projet dessiné dans Unifil à quelqu'un qui travaille avec Trikker (école, installateur, organisme). Le format `.trik` n'est pas publié. Le 30 novembre 2026, il a fourni un fichier fait avec Trikker 2.0.2.0 (XML lisible, voir `docs/08-export-trikker.md`). L'étude de marché (`docs/recherche/2026-11-13-etude-de-marche.md`) demandait un avis juridique avant tout travail sur ce format ; `docs/02-specification-fonctionnelle.md` laissait l'import « à étudier ».

## Décision

- **Risque juridique assumé par le porteur.** Le 30 novembre 2026, à la question « qui décide si on a le droit d'écrire des fichiers Trikker ? », le porteur a répondu : « J'assume le risque ». Aucun avis juridique n'a été demandé. Unifil n'utilise ni le nom, ni l'interface, ni les dessins de Trikker (`AGENTS.md`) : il écrit des fichiers dans son format, pour l'interopérabilité ; le libellé du bouton nomme Trikker pour dire à quoi sert le fichier.
- **Sens unique.** Unifil écrit un `.trik`, il ne le lit pas. L'import reste un sujet à part. (Remplacé pour la lecture par [ADR 0030](0030-import-trikker.md), 13 décembre 2026.)
- **Tout est exporté** (choix du porteur) : en-tête (client, installateur, organisme, adresses), arrivée, compteur, différentiels, tableaux et sous-tableaux, disjoncteurs, câbles, dérivations, commandes, points, notes d'élément ; le plan de position (un niveau par page, murs, ouvertures, escaliers, meubles, noms de pièces, tableau, symboles placés) ; les fonds de plan, incorporés en base64.
- **Le cœur écrit le fichier** (`crates/core-model/src/trikker.rs`, `Request::Trikker { date, lang }`), sans dépendance nouvelle et sans changer le document : ni pas d'annulation, ni état « modifié ». La date et la langue viennent de l'interface (le cœur n'a pas d'horloge). Les identifiants sont dérivés de ceux d'Unifil : un même projet donne toujours le même fichier.
- **Ce qui diffère est approché et signalé** (choix du porteur) : l'élément connu le plus proche, une note texte sur l'élément quand il le faut, et une liste « À vérifier dans Trikker » après l'export (`Reply::report`, une clé `trikker.<code>` et les repères concernés). Une valeur jamais vue dans un fichier de Trikker n'est jamais inventée.
- Un luminaire « x3 » reste un nœud avec son nombre (`Aantal`), comme Trikker le fait, et n'a qu'un symbole sur le plan. Une prise ou un appareil « x3 » devient trois nœuds, chacun à sa place sur le plan.
- Les constats RGIE, les modèles, la signature et le format du papier ne sont pas exportés.
- Le bouton « Exporter pour Trikker » est sur l'étape Dossier, à côté de « Enregistrer le PDF », sur desktop (fenêtre d'enregistrement) comme sur le web (téléchargement).

## Alternatives écartées

- Attendre un avis juridique, ou développer en gardant la fonction cachée : écarté par le porteur, qui assume le risque.
- Unifilaire seul dans un premier temps : écarté par le porteur.
- Refuser l'export quand quelque chose n'a pas d'équivalent : l'utilisateur n'obtiendrait souvent rien ; approcher et signaler lui donne un fichier et la liste de ce qu'il doit relire.
- Écrire un luminaire « x3 » comme trois nœuds : le plan garderait ses trois symboles, mais l'unifilaire de Trikker numéroterait trois points au lieu d'un (3.1.2.1 a, convention « un point avec une quantité »).

## Vérification

- `pnpm test` : `trikker::tests` (fichier bien formé, échappement des textes saisis, même projet même fichier, ordre plan / fichiers joints / arbre, arbre qui suit le câblage, boutons de minuterie, prises en trois nœuds, sous-tableau sous le câble de son départ, chaque symbole du plan nomme un nœud, document inchangé par la requête).
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop` sous macOS, 30 novembre 2026.
- **Non vérifié** : l'ouverture dans Trikker. Les fichiers d'essai sont à ouvrir par le porteur ; le résultat se note dans `docs/08-export-trikker.md` (colonne « statut »). Windows et Linux non vérifiés à l'écran.

## Conséquences

- Chaque correspondance porte un statut dans `docs/08-export-trikker.md` : « vu dans l'exemple », « déduit », « vérifié dans Trikker ». Une nouvelle valeur ne s'ajoute à `trikker.rs` qu'après l'avoir vue dans un fichier de Trikker.
- Une mise à jour de Trikker peut changer son format : un fichier refusé se signale ici, avec la version de Trikker.
- Un fichier d'exemple venu d'un utilisateur ne s'ajoute jamais tel quel au dépôt (données personnelles) : on le réécrit à la main. Seule exception, le projet de démonstration du web, converti et au cadre fictif ([ADR 0036](0036-projet-de-demonstration.md)).
- Questions ouvertes : noms des champs d'adresse et du réseau dans le fichier ; valeurs du double allumage, du permutateur, du télérupteur, du gradateur, des options de prise ; sens de `Rotation` et des portes.
