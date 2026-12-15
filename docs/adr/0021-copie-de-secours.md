# ADR 0021 — Copie de secours sur desktop, document du web dans IndexedDB

- Date : 13 novembre 2026.
- Statut : décidé ; réalisé et vérifié en local (voir Vérification). Sur le web, le document unique (clé `current`) est remplacé le 15 décembre 2026 par un projet par identifiant ([ADR 0046](0046-plusieurs-projets-sur-le-web.md)).
- Remplace : la « récupération par journal des commandes » laissée à faire par l'ADR 0003 (Conséquences) et reportée par l'ADR 0005 (Alternatives écartées).
- Complète : [ADR 0003](0003-fichier-unifil.md) (fichier `.unifil`, enregistrement automatique), [ADR 0005](0005-accueil.md) (accueil, `session.lock`), [ADR 0018](0018-fond-de-plan.md) (images du web dans IndexedDB), [ADR 0002](0002-cible-web.md) (stockage du web).

## Contexte

La spécification met « récupération après plantage » en V1 (`docs/02-specification-fonctionnelle.md`). Ce qu'on perdait au 13 novembre 2026 :

- **Desktop.** Le projet est écrit 400 ms après chaque modification, par fichier temporaire puis renommage. Un arrêt brutal coûte au plus les modifications de ces 400 ms. Le vrai trou : un enregistrement qui **échoue** (clé USB retirée, dossier protégé, disque plein). L'interface affiche « Non enregistré », mais le travail ne vit plus qu'en mémoire, et un arrêt le perd en entier. `session.lock` signalait seulement l'arrêt anormal.
- **Web.** Le document était écrit dans `localStorage` (environ 5 Mo par site) à chaque modification ; un échec d'écriture était avalé sans rien dire. Les images des fonds de plan étaient déjà dans IndexedDB (base `unifil-web`, ADR 0018).

Un journal des commandes rejoué au lancement a été écarté avec l'utilisateur le 13 novembre 2026 (voir Alternatives).

## Décision

**Desktop : une copie de secours, seulement quand le fichier ne peut pas être écrit.**

- Quand l'écriture du projet échoue (`save_to` dans `src-tauri/src/main.rs` : enregistrement automatique, retour à l'accueil, changement de projet, fermeture de la fenêtre) et que le document a du travail hors fichier (`dirty`), le contenu `.unifil` est écrit dans le dossier de configuration d'Unifil :
  - `recovery.unifil` : le contenu, par `write_atomic` ;
  - `recovery.path` : le chemin du projet. Il est effacé avant d'écrire une nouvelle copie et écrit après elle : une copie n'est jamais attribuée à un autre projet.
- Une seule copie à la fois : un seul projet est ouvert.
- La copie n'est jamais à côté du `.unifil` : c'est ce dossier-là qui peut être devenu impossible à écrire.
- Elle disparaît :
  - quand le fichier de ce projet est écrit, si la copie a été faite par ce lancement ou reprise par l'utilisateur ;
  - quand l'utilisateur choisit « Ne pas les reprendre » ;
  - quand le cœur la refuse à la reprise.
  Une copie trouvée au lancement n'est jamais effacée sans le choix de l'utilisateur, même s'il ouvre le projet par la liste.
- Au lancement, `startup` donne le nom du projet (`recovery`). L'accueil montre un bandeau non bloquant : « Les dernières modifications de « X » n'avaient pas pu être enregistrées dans son fichier. Unifil les a gardées de côté. », avec « Reprendre mes modifications » et « Ne pas les reprendre ». Ce bandeau remplace celui de l'arrêt anormal. Aucune fenêtre modale, aucune question « enregistrer ? » (`docs/04-ux.md`).
- « Reprendre » (`resume_recovery`) :
  1. ouvre le fichier du projet tel qu'il est (`open`) ;
  2. applique la copie par `import`, une étape annulable : « Annuler » ramène la version du fichier ;
  3. l'interface écrit aussitôt le projet dans son fichier (`save_project`).
  Si le fichier a disparu, la copie est ouverte seule (`open`), sous le même chemin. Si l'écriture échoue encore, la copie reste et la barre affiche « Non enregistré » ; « Enregistrer une copie… » reste possible.
- La copie est une donnée non fiable :
  - taille bornée par `read_file` ;
  - contenu validé par le cœur (`file::validate`, par `open` et `import`) ;
  - `recovery.path` lu sur 4 Kio au plus, retenu seulement si c'est un chemin absolu en `.unifil`.
  L'interface ne donne aucun chemin à `resume_recovery` ni à `discard_recovery`.
- Le cœur ne change pas : ni fichier, ni horloge, ni nouvelle requête.

**Web : le document dans IndexedDB.**

- Base `unifil-web`, version 2 : magasin `pictures` (inchangé) et magasin `document`. Le document y est gardé comme texte JSON, sous la clé `current`.
- Une écriture ne compte qu'une fois sa transaction terminée (`oncomplete`).
- Les écritures passent l'une après l'autre. Seul le dernier état attend, donc une ancienne version ne passe jamais après une plus récente, et un clic n'attend pas l'écriture.
- Comme avant, on n'écrit qu'après une requête qui change le document (piège connu de `ui/AGENTS.md`).
- Si IndexedDB refuse l'écriture, le document va dans `localStorage` (`unifil-web-document`), comme avant.
- **Règle de reprise :** un document présent dans `localStorage` est toujours le plus récent. On n'y écrit que quand IndexedDB échoue, et on l'efface après chaque écriture réussie dans IndexedDB. Au démarrage :
  1. on prend donc `localStorage`, s'il existe et que le cœur l'accepte ;
  2. sinon, IndexedDB ;
  3. sinon, un document neuf, écrit seulement à la première modification.
- **Migration :** un document repris de `localStorage` est écrit tel quel dans IndexedDB, puis relu. La clé `localStorage` n'est effacée que si la relecture est identique ; sinon elle reste, et la migration recommence au démarrage suivant.
- Si IndexedDB et `localStorage` refusent tous les deux, la barre du projet affiche en rouge « Non gardé : téléchargez le fichier » (le point rouge et le texte, comme « Non enregistré » sur desktop). Le message reste tant que dure le problème (`CoreBridge.onKept`).
- Pas de reprise après plantage propre au web : l'écriture suit chaque modification et le projet est repris au rechargement.
- Le rappel de télécharger (15 minutes, « Plus tard », ADR 0005) ne change pas.
- Le profil, les modèles personnels et les préférences restent dans `localStorage`.

## Alternatives écartées

- **Journal des commandes, rejoué au lancement** :
  - une écriture disque par clic ;
  - un fond de plan voyage dans la requête (plusieurs Mo) ;
  - une commande qui a fait planter l'application la refait planter au rejeu, à chaque lancement ;
  - il fallait une requête de rejeu dans le cœur.
  Pour gagner au mieux les 400 ms qui précèdent un arrêt.
- **Copie à chaque modification** : la perte est la même que ci-dessus, mais tout le document, fonds compris, est réécrit à chaque clic.
- **Reprise automatique au lancement** : elle écraserait sans rien dire un fichier modifié ailleurs entre-temps (dossier synchronisé, autre ordinateur).
- **Fenêtre de reprise bloquante** : interdite par `docs/04-ux.md`.
- **Copie à côté du `.unifil`** : c'est le dossier qui vient de refuser l'écriture.
- **Web : garder `localStorage` à côté d'IndexedDB à chaque modification** : deux copies à départager, et la limite de 5 Mo demeure.
- **Web : attendre l'écriture IndexedDB avant de rendre la main** : quelques millisecondes ajoutées à chaque clic (budgets de `docs/03-architecture.md`), sans rien gagner sur un onglet qui reste ouvert.

## Vérification

Vérifié en local le 13 novembre 2026, sur macOS :

- `cargo test -p unifil-desktop` :
  - une copie nomme son projet ;
  - la copie d'un autre projet la remplace en entier ;
  - elle disparaît une fois effacée ;
  - une copie sans nom, un nom relatif, un autre fichier que `.unifil`, ou un nom sans copie sont ignorés ;
  - le test d'absence de réseau passe.
- `cargo build -p unifil-desktop`, `pnpm test`, `pnpm build:web`.
- `tsc --noEmit` dans `ui/` (fichiers TypeScript, pas les composants Svelte).
- Version web construite, dans le navigateur intégré de l'application Claude (Chromium) :
  - une modification écrit le document dans IndexedDB (magasin `document`) ;
  - migration : une base en version 1 (images seules) et un document dans `localStorage`. Au chargement, la base passe en version 2, le document y est identique au texte de `localStorage`, la clé `localStorage` est effacée, et l'accueil montre le projet (client, circuit). Un rechargement rend le même projet ;
  - IndexedDB et `localStorage` refusés (écriture forcée en échec dans la page) : la barre du projet affiche en rouge « Non gardé : téléchargez le fichier », et le projet gardé n'est pas écrasé (le rechargement rend la version d'avant).

Non vérifié :

- sur desktop, à l'écran : l'échec d'écriture, l'arrêt brutal, le bandeau, « Reprendre », « Annuler » après reprise ;
- Windows et Linux ;
- sur le web : le retour du message à « Gardé dans ce navigateur » quand le stockage remarche ; Firefox et Safari ;
- l'effacement de Safari après 7 jours sans visite, et la navigation privée de Firefox.

Il n'y a pas d'outil de test côté interface (`package.json`) : la logique web se vérifie dans le navigateur, sans ajouter de dépendance.

## Conséquences

- `src-tauri/AGENTS.md` : nouvelles commandes `resume_recovery` et `discard_recovery`, et fichiers `recovery.unifil` et `recovery.path` du dossier de configuration.
- `ui/AGENTS.md` : le document du web est dans IndexedDB ; la règle « écrire seulement après une requête qui change le document » vaut pour lui.
- **Limite assumée (web) :** un onglet fermé dans les millisecondes qui suivent une modification peut perdre cette modification, puisque l'écriture n'est pas attendue.
- Deux onglets ouverts se disputent toujours le projet du navigateur.
- **Limite assumée (desktop) :**
  - un arrêt brutal dans les 400 ms qui suivent une modification la perd, comme avant ;
  - si une copie trouvée au lancement attend encore la décision de l'utilisateur, et que l'écriture d'un autre projet échoue, la nouvelle copie remplace l'ancienne.
- Une panique du cœur empoisonne le verrou du projet : l'écriture et la copie échouent alors toutes les deux. Rien n'a été changé ici ; c'est à reprendre si un tel cas est observé.
- **Plus tard :** demander au navigateur un stockage durable (`navigator.storage.persist()`, Firefox affiche alors une autorisation).
