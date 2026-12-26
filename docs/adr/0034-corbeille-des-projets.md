# ADR 0034 — Un projet supprimé va dans la corbeille d'Unifil, 30 jours

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local (voir Vérification).
- Remplace : rien.
- Complète : [ADR 0005](0005-accueil.md) (accueil, menu d'un projet), [ADR 0021](0021-copie-de-secours.md) (copie de secours), [ADR 0003](0003-fichier-unifil.md) (fichier `.unifil`).

## Contexte

Le 13 décembre 2026, le porteur a signalé : « je ne peux pas supprimer un projet en desktop ». C'est exact. Le menu « ⋯ » d'un projet n'offre que « Retirer de la liste », qui oublie le projet sans toucher à son fichier ([ADR 0005](0005-accueil.md)). Pour supprimer un fichier, il faut passer par le Finder ou l'Explorateur. Sur le web, le projet du navigateur ne peut qu'être remplacé par un nouveau. Le principe n° 4 de `docs/04-ux.md` demande que rien ne soit irréversible.

## Décision

Choix du porteur, le 13 décembre 2026 :
- une corbeille propre à Unifil, dans une section à part de l'accueil ;
- 30 jours de garde ;
- un projet restauré revient à son ancienne place ;
- après une suppression, un message « Annuler » et aucune question ;
- « Retirer de la liste » reste à côté ;
- le web a sa propre corbeille.

Règles :

- **Supprimer** (« Mettre à la corbeille ») sort le projet de la liste tout de suite et le range dans la corbeille d'Unifil. Le message « Projet mis à la corbeille » offre « Annuler », qui le restaure. Il n'y a pas de délai : le projet est déjà en sécurité dans la corbeille.
- **Desktop :** la corbeille est le dossier `trash/` du dossier de configuration. Chaque projet y laisse trois fichiers sous un identifiant fait de chiffres :
  - `<id>.unifil`, le fichier déplacé tel quel ;
  - `<id>.json`, son ancien chemin, sa date de suppression et sa ligne de la liste des récents ;
  - `<id>.svg`, sa miniature, s'il en avait une.

  Si la copie de secours appartenait à ce projet, elle part avec lui (`<id>.recovery.unifil`). La commande refuse :
  - un chemin absent de la liste des récents (`known`) ;
  - un fichier qui n'est pas un `.unifil` ;
  - le projet ouvert.

  L'interface ne donne jamais qu'un identifiant de corbeille, jamais un chemin.
- **Restaurer** remet le fichier dans son dossier d'origine, sous son nom, ou sous « nom (2) » si la place est prise. Si le dossier n'existe plus, le fichier va dans le dossier des projets d'Unifil. Le projet revient en tête de la liste, avec sa miniature. Sa copie de secours revient aussi, sauf si une autre copie attend déjà.
- **30 jours :** un projet plus ancien est effacé pour de bon à chaque lecture de la corbeille. « Supprimer définitivement » (un projet) et « Vider la corbeille » (tout) effacent tout de suite, après une confirmation dans la ligne : c'est la seule suppression sans retour.
- **Tableau et choix multiple (26 décembre 2026, maquette du lot 2 validée par le porteur) :** la corbeille est un tableau avec une case à cocher par projet. Une barre en bas restaure ou supprime définitivement les projets choisis. La confirmation se fait dans cette barre, et non plus dans la ligne ; elle nomme le projet, ou donne leur nombre. Les projets sont traités l'un après l'autre : au premier refus, on s'arrête et le reste demeure dans la corbeille.
- **Web :** la corbeille est un magasin d'IndexedDB (`trash`, base `unifil-web`, version 3). On peut toujours supprimer le projet du navigateur. La corbeille garde le fichier `.unifil` complet, images comprises, produit par le cœur. Le navigateur repart ensuite d'un projet vide. On ne peut restaurer que si le projet en cours est vide ou téléchargé, comme pour « Nouveau projet ». Le cœur relit le fichier restauré (`import`).
- Un projet introuvable (fichier déplacé) n'a que « Retirer de la liste » : il n'a pas de fichier à mettre à la corbeille.
- Aucune dépendance : la corbeille du système (Windows, macOS) n'est pas utilisée. Elle demanderait une bibliothèque par système, et le porteur a préféré une corbeille visible dans Unifil.

## Alternatives écartées

- La corbeille du système : elle est connue de l'utilisateur, mais il faudrait une dépendance (`trash`) avec du code propre à chaque système, et le projet supprimé ne se verrait plus dans Unifil. Le porteur ne l'a pas retenue.
- La suppression définitive après une confirmation : elle contredit le principe n° 4 de `docs/04-ux.md`.
- La corbeille au pied de la liste des projets : le porteur a préféré une section à part.

## Vérification

Vérifié en local sur macOS, le 13 décembre 2026 :
- `cargo test -p unifil-desktop` (12 tests, dont `a_project_goes_to_the_trash_and_comes_back_where_it_was` et `the_trash_forgets_after_thirty_days_and_takes_only_its_identifiers`) : aller-retour, place prise (« (2) »), dossier disparu, purge après 30 jours, identifiants refusés, copie de secours qui part et revient ;
- `cargo build -p unifil-desktop`, `pnpm test`, `pnpm build:web` ;
- à l'écran, version web construite : le menu « ⋯ », « Mettre à la corbeille », « Annuler », la section Corbeille, Restaurer, « Vider la corbeille » avec sa confirmation, et l'écran de bienvenue après un rechargement ; aucune erreur dans la console.

Non vérifié : la version desktop à l'écran, Windows et Linux, et le déplacement vers un autre disque (`move_file` copie puis efface).

## Conséquences

- L'accueil a une section « Corbeille ». Le menu « ⋯ » d'un projet trouvé ajoute « Mettre à la corbeille ». Sur le web, la ligne du projet du navigateur a le même menu « ⋯ », avec « Télécharger le fichier » et « Mettre à la corbeille » (demande du porteur, 13 décembre 2026). Mis à la corbeille, il n'est plus gardé par le navigateur : au prochain démarrage, c'est l'écran de bienvenue.
- Nouvelles commandes de l'enveloppe : `trash_recent`, `list_trash`, `restore_trash`, `purge_trash` (`src-tauri/AGENTS.md`). Aucune permission ajoutée dans `capabilities/`.
- Ouvert : un dossier de projets sur une clé USB débranchée au moment de la restauration. Le fichier va alors dans le dossier des projets d'Unifil.
