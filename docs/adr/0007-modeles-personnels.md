# ADR 0007 — Un projet s'enregistre comme modèle personnel, sans son cadre, relu par le cœur à chaque usage

- Date : 11 novembre 2026.
- Statut : réalisé ; vérifié en local sur la version web (macOS). La fenêtre desktop n'a pas été vérifiée à l'écran (voir « Vérification »).
- Remplace : rien.
- Complète : [ADR 0003](0003-fichier-unifil.md) (enveloppe du fichier), [ADR 0005](0005-accueil.md) (section « Modèles »), [ADR 0002](0002-cible-web.md) (limites de l'offre web).
- Offre : depuis le 26 novembre 2026, une seule offre, gratuite ([ADR 0027](0027-gratuit-sans-licence.md)).
- Précisé par : [ADR 0009](0009-plan-de-position.md) — un modèle ne garde pas non plus le plan de position (murs, noms de pièces, positions).

## Contexte

Les six modèles intégrés (`templates.rs`) couvrent des cas types. Un installateur refait pourtant souvent la même installation : même lotissement, même type d'appartement, ses habitudes de câblage. Il doit pouvoir repartir d'un projet à lui, sans le dupliquer à la main puis vider le cadre.

Contraintes :

- toute donnée venue de l'extérieur est validée par le cœur (`file::validate`) ; le cœur ne connaît ni disque ni horloge ;
- les modèles intégrés passent toutes les règles (`every_template_builds_and_breaks_no_rule`) ; un modèle personnel, lui, n'est relu par personne ;
- offre web gratuite : 5 circuits ; le navigateur garde tout dans `localStorage` (environ 5 Mo par origine) ;
- aucune permission nouvelle dans `src-tauri/capabilities/`.

## Décision

**Ce qu'un modèle garde.**

- L'installation : réseau, parafoudre, différentiels, circuits (nom, disjoncteur, section, câble, pose, triphasé) et points (type, quantité, commande, appareil du tableau), avec leurs identifiants.
- Le format du papier (A3 ou A4), une habitude plutôt qu'un fait.
- Rien du cadre : adresse, client, responsable, qualité, TVA, organisme, numéro et date sont vidés, la version revient à « 1 » (`file::blank_title_block`). Le nouveau projet reçoit « Mes informations » et la date du jour, comme avec un modèle intégré.
- Un projet sans circuit n'est pas un modèle : refusé (`empty_template`).
- Un nom de 1 à 60 caractères, sans caractère de contrôle (`file::template_name`).
- Les noms des circuits sont gardés : c'est du texte libre, qui peut contenir un nom de client (« Cuisine Dupont »). L'étape Projet le dit avant d'enregistrer ; Unifil ne les réécrit pas.
- 1 Mo au plus par modèle (`file::MAX_TEMPLATE_BYTES` ; `template_too_large` à l'enregistrement, illisible à la relecture) : un modèle est relu à chaque affichage de la liste.

**Format.** La même enveloppe que le fichier `.unifil`, avec deux champs de plus :

```json
{ "app": "unifil", "format": 4, "kind": "template", "name": "Maison 3 façades", "document": { … } }
```

- `file::write_template` l'écrit ; `file::read_template` le relit avec les mêmes contrôles qu'un projet (taille, application, format, invariants), puis vide le cadre une seconde fois, quoi que dise le fichier.
- Un projet et un modèle ne se confondent pas : `file::read` refuse un fichier qui porte un `kind`, `read_template` refuse un fichier sans `kind: "template"` (`not_a_project`).
- `FORMAT_VERSION` ne change pas : un projet existant n'a pas de `kind` et se lit comme avant.

**Requêtes du cœur.**

- `templates { personal: [{ id, file }] }` : les modèles intégrés, puis les modèles personnels dans l'ordre reçu. Pour chacun : nom, nombre de circuits et de points, miniature (`thumbnail::svg`), et le nombre d'erreurs et d'avertissements de `rules::check` (cadre mis à part). Un modèle illisible revient avec son `error` : il ne peut qu'être supprimé. Au plus 200 modèles relus par liste.
- `save_template { name }` : le contenu du modèle tiré du projet ouvert, dans `Reply::file`. Ne change pas le projet.
- `rename_template { file, name }` : le même modèle sous un autre nom, relu au passage.
- `new { template_file }` : un projet à partir d'un modèle personnel, relu et vérifié. Jamais en même temps que `template` (modèle intégré). Le projet n'est pas « modifié » et n'a pas d'historique, comme avec un modèle intégré.

**Stockage, tenu par l'enveloppe.**

- **Desktop :** un fichier par modèle dans `templates/` du dossier de configuration (à côté de `recent.json` et `profile.json`), nommé `<id>.json`.
  - L'identifiant est l'heure en millisecondes sur 16 chiffres, avec un suffixe `-002`… s'il est pris : les plus récents d'abord.
  - Commandes Tauri `list_templates`, `save_template`, `rename_template`, `delete_template` ; `new_project` reçoit `personal` (un identifiant).
  - `list_templates` lit au plus 20 Mo de modèles par liste (`TEMPLATES_BUDGET`) ; un fichier trop gros ou au-delà est listé comme illisible, et peut être supprimé.
  - L'interface ne donne qu'un identifiant, jamais un chemin : un identifiant hors `[0-9-]` (1 à 40 caractères) ou sans fichier est refusé (`is_template_id`, `template_path`). Écriture par `write_atomic`.
  - Aucune permission ajoutée : ce sont des commandes de l'application.
- **Web :** `localStorage`, clé `unifil-templates`, une liste `{ id, file }` (les plus récents d'abord), même forme d'identifiant. Une liste modifiée à la main garde chaque identifiant une fois ; chaque contenu est relu par le cœur avant usage.
- Supprimer un modèle ne touche pas les projets commencés à partir de lui : ils en ont leur propre copie.

> **Retiré le 11 novembre 2026 par l'[ADR 0008](0008-licence.md)** : l'offre gratuite n'a plus de limite de modèles personnels ni de circuits ; `max_templates`, `TemplateLimit`, `circuit_limit` et le champ `stored` n'existent plus. Le texte ci-dessous est gardé pour l'historique.

**Limites de l'offre.** `Entitlements.max_templates` (`None` : sans limite), appliqué par le cœur à `save_template` à partir du nombre déjà gardé (`stored`), donné par l'enveloppe.

- Web gratuit : 3 modèles personnels (valeur provisoire, comme les 5 circuits). Un modèle doit aussi tenir dans la limite de circuits pour servir : `new` refuse au-delà (`circuit_limit`).
- Desktop : sans limite.
- Côté web, la limite reste contournable (le compte vient du navigateur), comme les autres limites (ADR 0002).

**Un modèle personnel n'est pas « vérifié RGIE ».**

- Sa carte le dit : « Modèle personnel : pas relu par Unifil. »
- Elle montre son état comme un projet : « Aucun point à corriger », « N points à corriger » (erreurs) ou « N points à vérifier » (avertissements), un point de couleur et un texte.
- Les constats de `rules::check` restent affichés dans le projet créé : rien n'est masqué ni corrigé.

**Interface.**

- Étape « Projet » : une section « Modèle » (nom proposé : fichier, sinon adresse, sinon « Mon modèle ») et « Enregistrer comme modèle ». Le cadre non gardé est dit avant d'enregistrer.
- Accueil, « Modèles » : « Mes modèles » en tête dès qu'il y en a un (sinon en bas, avec la marche à suivre), puis « Modèles d'Unifil ». Sur le web, le compte « N sur 3 ».
- Chaque modèle personnel : la carte crée le projet ; « Renommer » (champ en place, Entrée ou Échap) et « Supprimer » (confirmation en place, qui rappelle que les projets déjà commencés ne changent pas).
- Le nom est un texte saisi : affiché comme texte, jamais comme HTML ; la miniature reste une image (`<img>`) sans aucun texte saisi.

> **Précisé le 26 décembre 2026** (maquette retenue du lot 2) : l'accueil montre un modèle avant de s'en servir. La requête `view_template { template | template_file }` rend sa scène, ses symboles, son plan et ses lignes de circuits (`templates::Content`) sans changer le projet ouvert ; sur desktop, la commande `view_template { id }` relit le modèle personnel par son identifiant, avec la même limite de taille. `templates` ne rend plus de miniature : la liste n'en montre plus.

## Alternatives écartées

- **Garder le cadre (client, adresse)** : un modèle sert à d'autres clients ; garder leurs données les ferait circuler d'un projet à l'autre (vie privée), et il faudrait de toute façon les effacer.
- **Garder « Mes informations » dans le modèle** : elles viennent déjà du profil à chaque nouveau projet ; les garder figerait une ancienne version.
- **Stocker le modèle comme un projet `.unifil` dans le dossier Documents** : il apparaîtrait dans « Ouvrir » et dans les récents, et l'utilisateur pourrait l'écraser en y travaillant.
- **Une liste unique `templates.json` sur le desktop** : un fichier abîmé ferait perdre tous les modèles ; un fichier par modèle limite la perte à un seul.
- **Enregistrer la suite des commandes plutôt que le document** : plus lourd, et un document validé par `file::validate` offre déjà la garantie « aucun document qu'une commande ne produirait ».
- **Refuser un modèle qui ne passe pas les règles** : un installateur peut vouloir garder un tableau en cours ; mieux vaut le dire sur la carte et dans le projet que l'empêcher.

## Vérification

Vérifié en local le 11 novembre 2026, sur macOS :

- `pnpm test` (`cargo test -p core-model`, 66 tests). Nouveaux :
  - modèle sans cadre, nom nettoyé ;
  - modèle refusé sans nom ou sans circuit ;
  - projet et modèle non confondus ;
  - modèle fabriqué à la main : invariants vérifiés et cadre retiré ;
  - liste avec miniature, constats et modèle illisible ;
  - nouveau projet à partir d'un modèle personnel (cadre vide, profil, pas « modifié ») ;
  - renommage ;
  - limites web (3 modèles, 5 circuits).
- Revue de sécurité (agent `securite`, OWASP Top 10:2025) : non bloquante. Ses deux constats sont traités : budget de lecture de la liste et taille d'un modèle (A06), noms de circuits gardés, dits à l'utilisateur (vie privée).
- `cargo test -p unifil-desktop` (12 tests), dont `a_template_id_never_names_another_file`.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `tsc --noEmit` dans `ui/` (fichiers `.ts` seulement : les composants Svelte ne sont pas vérifiés par `tsc`).
- Dans le navigateur, version web (serveur Vite de développement) :
  - « Mes modèles » vide ;
  - enregistrement depuis l'étape Projet, client absent du contenu gardé ;
  - carte avec miniature et état ;
  - projet créé, constat « disjoncteur trop fort » visible dans la vérification ;
  - renommage ;
  - refus du quatrième modèle ;
  - suppression avec confirmation ;
  - modèle illisible : message, suppression seule ;
  - aucune erreur dans la console.

Non vérifié :

- la fenêtre desktop à l'écran : le port 5173 de `tauri dev` était pris par une autre session de travail. Les commandes Tauri compilent et leurs gardes sont testées, mais l'enregistrement dans `templates/` n'a pas été vu en vrai ;
- Windows et Linux.

## Conséquences

- Cœur :
  - `Request::Templates` prend `personal` ;
  - nouvelles requêtes `save_template` et `rename_template`, `new` prend `template_file` ;
  - `CoreError::EmptyTemplate`, `TemplateTooLarge` et `TemplateLimit { max }` ;
  - `templates::Info.key` devient une chaîne, avec `personal` ;
  - `Entitlements.max_templates`, facultatif dans le JSON.
- `ui/src/lib/types.ts` suit ces types ; `bridge.ts` porte le stockage des deux cibles.
- Desktop : quatre commandes et le dossier `templates/` dans la configuration.
- Ouvert :
  - partager un modèle entre collègues (exporter ou importer un fichier modèle) ;
  - limites de chaque palier payant ;
  - traductions NL et DE.
