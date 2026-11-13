# ADR 0008 — Deux offres, et une licence pro signée, vérifiée sans réseau, dont les versions payées restent acquises

- Date : 11 novembre 2026.
- Statut : décidé ; lots 1 et 2 réalisés et vérifiés en local (macOS ; voir « Vérification » pour ce qui ne l'est pas), lots 3 et 4 à faire ; prix non fixé ; aucune clé de signature de production encore embarquée.
- Remplace : le tableau « Offres et limites » de l'[ADR 0002](0002-cible-web.md) (trois offres, limite de circuits, offre étudiante vérifiée) ; la limite de modèles personnels de l'offre gratuite de l'[ADR 0007](0007-modeles-personnels.md) (3 au plus), retirée le 11 novembre 2026.
- Complète : [ADR 0002](0002-cible-web.md), [ADR 0006](0006-sans-reseau.md), [ADR 0007](0007-modeles-personnels.md).

## Contexte

Pour vendre Unifil, il faut distinguer qui paie et faire appliquer cette différence par l'application. État au 11 novembre 2026 :

- Le cœur applique déjà des droits (`Entitlements { max_circuits, watermark }`, `crates/core-model/src/engine.rs`), fixés à la création du moteur. Il ne sait pas d'où ils viennent (ADR 0002).
- Les droits sont écrits en dur : le desktop est toujours en offre pro (`src-tauri/src/main.rs`), le web toujours en offre gratuite, 5 circuits et filigrane, valeurs provisoires (`ui/src/lib/bridge.ts`).
- Contraintes posées : aucun compte, aucun serveur (`AGENTS.md`, `docs/00-vision.md` « aucun compte obligatoire pour travailler ») ; l'application ne communique pas avec le réseau, et des tests le vérifient (ADR 0006) ; le cœur ne lit pas l'horloge (ADR 0002) ; « rien ne se perd » (`docs/04-ux.md`).
- Repère : Trikker coûte 45 €/mois ou 360 €/an ; sa licence est liée à l'ordinateur (`docs/00-vision.md`, `docs/07-releve-trikker.md`).
- Public : électriciens peu à l'aise avec l'informatique, souvent sur des PC de chantier qui changent.

Choix du porteur du projet, le 11 novembre 2026 : activation sans internet, licence non liée à la machine, offre gratuite sans licence, gratuité pour les écoles et les étudiants, abonnement annuel à versions acquises.

## Décision

### Deux offres

| Offre | Cibles | Droits | Comment l'obtenir |
|---|---|---|---|
| **Gratuite** | Web et desktop | Toutes les fonctions, aucune limite de circuits ; la mention « Non valable pour le contrôle » sur chaque feuille du PDF | Rien à faire : c'est l'état sans licence. Étudiants, écoles et découverte l'utilisent |
| **Pro** | Desktop (web : pas au lancement) | PDF sans mention ; le nom du titulaire de la licence en pied de page | Abonnement annuel, clé reçue par e-mail |

Ce que paie un professionnel, c'est un dossier remis tel quel au contrôle. La mention suffit à séparer les deux offres : aucun code d'école, aucune vérification du statut étudiant.

### Abonnement annuel à versions acquises

- La clé porte une **date de fin des mises à jour**.
- Chaque version d'Unifil porte sa **date de sortie**, une constante écrite à la publication (pas l'heure de compilation, pour que deux constructions de la même version soient identiques). L'enveloppe la fournit ; le cœur ne lit toujours pas l'horloge.
- Une version dont la date de sortie est antérieure ou égale à la date de fin donne l'offre pro, **pour toujours**. Une version plus récente donne l'offre gratuite, jusqu'à ce qu'une nouvelle clé soit collée.
- Renouveler = recevoir une nouvelle clé avec une date de fin plus lointaine.
- L'horloge de l'ordinateur n'intervient pas : la reculer ne change rien. Aucun délai de grâce n'est nécessaire, puisqu'un abonnement arrêté ne retire rien à la version installée.

### La clé

- Un texte à coller, qui commence par `UNIFIL1-`. Il contient :
  - le numéro de format ;
  - l'identifiant de la clé de signature (pour pouvoir en changer) ;
  - un identifiant de licence ;
  - l'offre ;
  - le nom du titulaire, tel qu'il veut le voir sur ses PDF (80 caractères au plus) ;
  - la date d'émission et la date de fin des mises à jour.
- Rien d'autre : ni adresse, ni téléphone, ni e-mail, ni identifiant de machine.
- Signature **Ed25519**. L'application embarque les clés publiques ; elle vérifie la signature sur place, sans réseau.
- La clé n'est **pas liée à la machine**. Un titulaire l'utilise sur ses ordinateurs, sur l'honneur. Le nom en pied de page des PDF décourage le partage.

### Où vit la vérification

- Une brique séparée, sans accès fichier, sans réseau ni horloge, compilable en WebAssembly. Elle transforme (clé, date de sortie de la version) en droits. `core-model` continue d'ignorer d'où viennent les droits. Nom et découpage à préciser avec l'agent `architecte-coeur` (proposition : `crates/core-license`).
- Une seule dépendance de vérification de signature, justifiée et mesurée contre le budget WebAssembly de 1,5 Mo (retenue au lot 2 : `ed25519-compact`, sans dépendance ; module web de 229 Ko compressé le 11 novembre 2026, sans la brique de licence, qui n'y entre qu'au lot 3).
- Desktop : la clé est rangée dans le dossier de configuration de l'application, jamais dans un fichier `.unifil`.

### Règles de comportement

- **L'ouverture et l'enregistrement d'un projet ne sont jamais refusés pour une raison de licence.**
- Une clé illisible, falsifiée ou signée par une clé inconnue donne l'offre gratuite. Le message reste calme (« Cette clé n'est pas reconnue »), sans alarme.
- Coller une clé valide change l'offre **sans redémarrer** l'application.
- Un écran « Ma licence », dans Réglages, permet de coller la clé et de voir l'offre, le titulaire et la date de fin des mises à jour. Tous ses textes passent par i18n (FR, NL, DE).

### La clé privée de signature

- Elle ne vit **jamais** dans le dépôt, ni dans un journal, ni sur une machine partagée. Le fichier porte l'extension `.key`, que les garde-fous du dépôt refusent déjà de lire.
- L'outil qui fabrique les clés est hors de l'application. Il peut vivre dans le dépôt, puisqu'il ne contient aucun secret : il lit la clé privée depuis un chemin donné au lancement.
- Si elle fuit : nouvelle paire de clés, nouvel identifiant, la clé publique compromise est retirée de la version suivante, et les clés en cours sont réémises.
- Elle ne signe que des licences : chaque signature porte le contexte `unifil-licence-v1` avant le contenu, pour qu'aucune signature ne passe d'un format ou d'un usage à l'autre.
- `keygen` refuse un dossier dans une copie de travail git, dans un dossier synchronisé avec un nuage (iCloud, OneDrive, Dropbox, Google Drive) ou modifiable par tous, et avertit pour Documents et Bureau ; `issue` refuse une clé lisible par d'autres utilisateurs. Sous Windows, il rappelle de restreindre le fichier (`icacls`).

### La mention de l'offre gratuite (décidé le 11 novembre 2026)

Un PDF produit sur l'ordinateur de l'utilisateur peut toujours être retouché, à la main ou par une IA. Le but n'est pas de l'empêcher, mais d'en faire une corvée, et que la mention ne repose jamais sur l'interface.

- **Le texte vient du cœur** (`core-model/src/mark.rs`), dans la langue du dossier (`app.locale`), jamais de `Request::Texts` : une interface modifiée ne peut pas le vider. Exception documentée à « aucun texte dans le cœur ». Textes NL et DE à valider avec `docs/04-ux.md`.
- **Le cadre de l'organisme agréé porte la mention** à la place de la signature, avec « Version gratuite ». Effacer la mention laisse un cartouche sans place pour le contrôle.
- **Une mosaïque en traits** couvre chaque feuille : la mention répétée en diagonale, dessinée en lignes comme le schéma (`Item::Strokes`), sans objet texte ni calque de transparence à supprimer d'un clic.
- Écarté pour l'instant : le PDF gratuit en image (demande un moteur de rendu dans le cœur), le sceau d'authenticité sur les PDF pro (niveau 2 : clé de signature par licence, page de vérification, accord des organismes à obtenir).

### Retiré, à ne pas réintroduire sans nouvel ADR

- La limite de circuits pour l'offre gratuite (les 5 circuits provisoires), avec `max_circuits` et `CoreError::CircuitLimit` s'ils ne servent plus à aucune offre.
- La limite de modèles personnels pour l'offre gratuite (3 au plus, ADR 0007), avec `max_templates` et `CoreError::TemplateLimit` s'ils ne servent plus à aucune offre.
- L'offre étudiante distincte, sa mention propre et toute vérification du statut étudiant.
- Le compte client, le serveur de licences, l'activation ou la vérification en ligne.
- La liaison de la licence à un ordinateur.

## Alternatives écartées

- **Achat unique sans fin** : un revenu ponctuel ne finance pas le suivi du RGIE, qui évolue.
- **Abonnement qui retire l'offre pro à la date de fin** : il dépend de l'horloge de l'ordinateur, qu'on recule facilement, et il bloque l'électricien qui oublie de renouveler.
- **Activation ou vérification en ligne, compte client** : contredit l'ADR 0006 et « aucun compte » ; ajoute un serveur, des données personnelles (RGPD) et un point de panne sur chantier.
- **Licence liée à l'ordinateur** : sans réseau, il faut échanger un « code de cette machine » avec le client à chaque changement de PC. Trop compliqué pour le public visé.
- **Offre étudiante par code de classe** : la mention protège déjà l'offre pro ; distribuer des codes aux écoles coûte sans rien protéger de plus.
- **Limite de circuits pour l'offre gratuite** : elle empêche un exercice complet en classe et ne protège pas ce que le professionnel paie.
- **Limite de modèles personnels pour l'offre gratuite** : même raison ; une seule règle (la mention sur le PDF) reste plus simple à expliquer.
- **PDF produit par un serveur** : déjà écarté par l'ADR 0002 (hors-ligne, confidentialité).
- **Licence par dossier** : un achat à chaque chantier, plus lourd à gérer pour l'utilisateur comme pour la vente.

## Limites assumées

- Une clé peut être partagée. Parade : le nom du titulaire sur les PDF.
- Sur le web, tout tourne chez l'utilisateur : la mention peut être retirée par quelqu'un de déterminé (ADR 0002). C'est une raison de ne pas proposer l'offre pro sur le web au lancement.
- Sur toutes les cibles, un PDF gratuit peut être retouché après coup (éditeur de PDF, IA qui efface une image). La mention en fait une corvée, pas une impossibilité. Seul un sceau vérifiable sur les PDF pro rendrait la retouche détectable (niveau 2, non décidé). Non vérifié : qu'un organisme de contrôle refuse un dossier portant la mention, ou exige un logiciel.
- Une licence ne peut pas être révoquée à distance. Une version suivante peut seulement refuser des identifiants de licence listés (clé remboursée ou volée).

## Vérification

**Lot 1, vérifié en local le 11 novembre 2026 (macOS) :**

- `cargo test -p core-model` : l'offre gratuite dessine 30 circuits et met la mention sur chaque feuille ; `Engine::set_entitlements` change l'offre sans toucher au projet ni à son historique ; le titulaire figure sous le cadre de chaque feuille et dans le PDF, sans mention ; un nom vide n'imprime rien ; la requête `entitlements` envoyée par l'interface est refusée (`bad_request`) ; `save_template` accepte encore l'ancien champ `stored`, ignoré.
- `cargo build -p unifil-desktop` et `cargo test -p unifil-desktop` (dont `no_network.rs`) passent ; le desktop reste en offre pro, sans titulaire.
- `pnpm build:web` : module WebAssembly de 193 Ko compressé. Dans le navigateur (version web en développement) : la page Modèles n'affiche plus de limite ; le module accepte 23 circuits, enregistre un modèle, met la mention sur les 5 feuilles, refuse la requête `entitlements` et retombe sur l'offre gratuite avec des droits illisibles. Aucune erreur dans la console.
- Non vérifié : le pied de page à l'écran (aucune offre ne donne encore de titulaire), la fenêtre desktop à l'écran, Windows et Linux.

**Mention de l'offre gratuite et revue de sécurité, vérifiées en local le 11 novembre 2026 (macOS) :**

- `cargo test -p core-model` : chaque feuille gratuite porte la mention dans le cadre de l'organisme et au moins quatre mosaïques, même quand l'interface envoie `block.watermark` vide ; aucun texte semi-transparent ; mention en NL avec `app.locale` `nl-BE` ; toutes les lettres des trois langues sont dessinées ; le PDF gratuit n'a plus de `/GS1`, le PDF pro n'a ni mention ni mosaïque.
- Revue de sécurité (agent `securite`) : aucun constat critique ni élevé. Corrigés : SEC-1 (texte de la mention venu de l'interface), SEC-2 (contexte signé `unifil-licence-v1`), SEC-3 (dossier de la clé de signature : git, nuage, droits ; clé lisible par d'autres refusée), SEC-4 (caractères invisibles ou de sens d'écriture refusés dans le titulaire), SEC-5 (aucune clé de graine uniforme 1 à 255 en production). Reste SEC-6 : `RELEASE_DATE` à mettre à jour à chaque publication (`src-tauri/AGENTS.md`).
- Dans le navigateur (version web, développement) : la mosaïque couvre la feuille, le schéma reste lisible, le cadre de l'organisme porte « NON VALABLE POUR LE CONTRÔLE » et « Version gratuite » ; aucune erreur dans la console ; PDF de la maison type : 85 Ko pour 3 feuilles.

**Lot 2, vérifié en local le 11 novembre 2026 (macOS) :**

- `cargo test -p core-license` : une clé valide donne l'offre pro avec son titulaire ; une version sortie après la date de fin donne l'offre gratuite, une version sortie avant l'offre pro ; chaque caractère modifié, une clé signée par une autre clé ou par une clé inconnue, une offre inconnue, des dates ou un titulaire invalides sont refusés sans panique ; espaces et retours à la ligne d'un e-mail sont acceptés ; aucune clé de test n'est dans `PRODUCTION_KEYS`.
- `cargo test -p license-tool` : une clé émise se relit avec sa seule clé publique ; une demande invalide n'émet rien ; la clé de signature est refusée dans le dépôt. Lancé à la main avec une paire jetable hors du dépôt (supprimée ensuite) : refus dans le dépôt, fichier en `-rw-------`, licence de 185 caractères, pas d'écrasement d'une clé existante.
- `cargo test -p unifil-desktop` : sans licence ou avec un fichier illisible, offre gratuite ; une licence couvre cette version ou est « trop ancienne » ; `RELEASE_DATE` est une date ; `no_network.rs` passe (la dépendance `ed25519-compact` n'ajoute aucune bibliothèque réseau).
- `core-license` compile pour `wasm32-unknown-unknown` ; l'interface se construit (`pnpm ui:build`, `tsc`).
- **Non vérifié :** l'écran « Ma licence », la ligne de l'étape Dossier et le passage en offre pro à l'écran — la fenêtre desktop n'a pas été ouverte, et aucune clé de production n'existe encore (`PRODUCTION_KEYS` vide : toute clé collée est « non reconnue »). Windows et Linux. Textes NL et DE : les dictionnaires n'existent pas encore.

**Lots suivants, tests prévus :**

- `pnpm build:web` : le module WebAssembly reste sous 1,5 Mo compressé avec la dépendance de signature (lot 3).
- À l'écran, desktop, dès la première clé de production : coller une clé change l'offre sans redémarrer, le PDF porte « Licence : … » sans la mention ; retirer la licence ramène la mention ; une clé non reconnue laisse la licence en place.

## Conséquences

Pour le code, par lots :

1. **Droits par offre dans le cœur** (fait le 11 novembre 2026) : `Entitlements { watermark, holder }` ; `max_circuits`, `max_templates`, `CircuitLimit`, `TemplateLimit` et le champ `stored` de `save_template` retirés ; `Engine::set_entitlements` change l'offre sans recréer le moteur, et n'est pas une `Request` (l'interface ne choisit pas son offre) ; texte `block.licensed` (« Licence : {holder} ») sous le cadre de chaque feuille (`dossier.rs`). Le desktop reste en offre pro tant que le lot 2 n'est pas fait.
2. **Licence sur le desktop** (fait le 11 novembre 2026) :
   - `crates/core-license` : `read(texte, clés)` et `entitlements(licence, date de sortie)`. Clé = `UNIFIL1-` + base64url sans remplissage (écrit à la main, une seule écriture par contenu) de `contenu || signature` ; contenu = `id_clé|id_licence|offre|émission|fin|titulaire`, titulaire en dernier. Les clés publiques reconnues sont passées en paramètre ; celles de production sont dans `PRODUCTION_KEYS`, vide tant que la première paire n'est pas créée. Dépendance `ed25519-compact` 2.6 sans options (MIT, aucune dépendance), préférée à `ed25519-dalek`.
   - `crates/license-tool`, binaire `unifil-license`, jamais livré : `keygen <dossier hors du dépôt> [--id N]` écrit `unifil-signing-N.key` (lisible par son propriétaire seul, jamais écrasé) et affiche la ligne à ajouter à `PRODUCTION_KEYS` ; `issue --key … --holder … --until AAAA-MM-JJ` affiche la licence, relue avant d'être donnée.
   - Desktop : `RELEASE_DATE` dans `src-tauri/src/main.rs`, mise à jour à la main avec le numéro de version à chaque publication ; licence rangée dans `licence.txt` du dossier de configuration ; commandes `licence`, `set_licence` (refuse une clé non reconnue, garde une clé « trop ancienne »), `remove_licence` ; offre appliquée au lancement (`setup`) puis à chaque changement. Sans licence : offre gratuite.
   - Interface : « Ma licence », un onglet de Réglages (desktop), sa saisie repliée derrière « Changer de licence » quand une licence est enregistrée (`docs/adr/0005-accueil.md`, « Réglages », 13 novembre 2026) ; sur l'étape Dossier, en offre gratuite, « Offre gratuite : vos PDF porteront la mention… » et « Saisir ma licence » ; « Application desktop · offre gratuite / pro » dans À propos.
3. **Web** : offre gratuite sans limite ; rien à stocker tant que l'offre pro n'y existe pas.
4. **Commerce** (phase 4, `docs/05-roadmap.md`) : vente, envoi des clés, conditions générales, TVA européenne, RGPD. Pour la bêta à dix installateurs, clés envoyées à la main.

Pour les agents : règles reportées dans `AGENTS.md` (clé privée) et `crates/AGENTS.md` (vérification hors de `core-model`, aucune ouverture refusée).

Agents à consulter : `architecte-coeur` (brique et dépendance), `securite` (schéma de signature, garde de la clé privée ; A04 défaillances cryptographiques), `concepteur-ux` (écran « Ma licence »), `rendu-export` (pied de page), `qa-performance` (poids WebAssembly).

Questions ouvertes :

- Prix de l'abonnement ; formule mensuelle en plus de l'annuelle ?
- Une licence par personne ou par entreprise (plusieurs électriciens dans une même société) ?
- Plateforme de vente pour la TVA européenne et l'envoi automatique des clés.
- Un organisme de contrôle refuse-t-il bien un dossier portant la mention « Non valable pour le contrôle » ? Non vérifié ; à voir avec l'agent `expert-rgie` et les organismes.
- Offre pro sur le web, et à quelle condition.
- Rappel de renouvellement : sans réseau, l'application ne sait pas qu'une version plus récente existe. À revoir avec la mise à jour automatique (phase 4, révision de l'ADR 0006).
