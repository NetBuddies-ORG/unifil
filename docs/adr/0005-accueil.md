# ADR 0005 — Un écran d'accueil d'application de bureau, qui montre le RGIE par l'état des projets

- Date : 11 novembre 2026.
- Système visuel et disposition remplacés le 13 novembre 2026 par l'[ADR 0023](0023-le-fil.md) ; le reste tient. Accueil du web avec un projet (« Reprendre » et la planche du projet du navigateur) remplacé le 15 décembre 2026 par la liste des projets, en cartes ou en liste ([ADR 0046](0046-plusieurs-projets-sur-le-web.md)).
- Statut : réalisé et vérifié en local (macOS, navigateur ; voir « Vérification »).
- Remplace : la liste simple de l'écran d'accueil décrite dans [ADR 0003](0003-fichier-unifil.md) (révision du 11 novembre 2026).
- Complète : [ADR 0003](0003-fichier-unifil.md), [ADR 0004](0004-pdf-vectoriel.md).

## Contexte

Le premier écran d'accueil (nouveau, ouvrir, liste des récents) faisait « gros bloc posé à l'arrache ». On s'inspire des écrans d'accueil des logiciels de bureau : barre latérale de JetBrains, gestionnaire de projets de DaVinci Resolve, accueil d'Adobe. Le but est de garder ce qui sert à un électricien : retrouver un chantier, savoir s'il est prêt pour le contrôle, démarrer vite. Contraintes : `docs/04-ux.md` (texte de 15 px au moins, cibles de 40 px, verbe et nom sur les boutons, aucune question « enregistrer ? »), hors ligne d'abord, aucune règle métier dans l'enveloppe.

## Décision

**Système visuel** (11 novembre 2026, `ui/src/app.css`). L'accueil doit avoir l'allure d'un logiciel professionnel, pas d'une maquette générée : peu d'effets, tout sur une grille.

- **Police :** Inter (variable), livrée avec l'application, sous-ensemble latin de 48 Ko, licence SIL OFL 1.1. Même rendu sur Windows, macOS, Linux et le web ; chiffres tabulaires pour les dates et les compteurs. Dépendance de développement `@fontsource-variable/inter` ; aucun appel réseau.
- **Échelle de texte :** 18 px pour un titre de page, 15 px pour le texte, 13 px pour les libellés et métadonnées (en-têtes de colonnes, dates, références). Écart assumé : `docs/04-ux.md` demande 15 px au minimum. À valider aux tests utilisateurs ; la taille du texte se règle jusqu'à 150 %. Depuis le 24 décembre 2026, ces libellés font 14 px (`docs/04-ux.md`).
- **Grille :** espacements multiples de 4 px ; marges de page de 24 px ; barres d'en-tête de 56 px, à la même hauteur dans la colonne et la page.
- **Formes :** filets de 1 px, rayon de 6 px, aucune ombre sauf sur le menu flottant. Pas de pastilles colorées ni de cartes empilées : un état est un point de couleur suivi d'un texte.
- **Couleur :** blanc, gris neutres, un seul bleu réservé à l'action principale, aux liens et aux points « non lu ». L'élément actif de la navigation est gris, pas bleu.

**Disposition** (revue plusieurs fois le 11 novembre 2026 : barre latérale chargée d'encadrés, version sans barre, puis volet RGIE à droite, retiré à son tour).

- **Deux colonnes séparées par un filet :** navigation (224 px, fond gris clair) et page (blanche, fluide). Pas de volet à droite : les nouveautés du RGIE vivent sur la page « RGIE ».
- **Navigation :** logo, nom et version ; le travail (Projets, Modèles), un filet, la connaissance (Apprendre, RGIE avec un point tant qu'une nouveauté n'est pas lue) ; Réglages tout en bas.
- **Une seule action pleine par écran.** En-tête de page : le titre à gauche ; à droite, le choix liste ou grille, « Ouvrir… » en bouton discret et « Nouveau projet » en bouton plein. Boutons compacts (32 px de haut, 13 px). Le reste est du texte ou des liens : pas de boutons encadrés hors de l'en-tête.
- **Libellés courts :** « Nouveau projet », « Ouvrir… », « Voir un exemple », « Visite guidée ». Écart assumé avec `docs/04-ux.md` (« un verbe et un nom », cibles de 40 px), demandé pour la hiérarchie visuelle ; à valider aux tests utilisateurs.
- **Recherche** (dès 6 projets) : une ligne pleine largeur sous l'en-tête.
- **Tableau des projets :** en-têtes de colonnes (Projet, Client, État du contrôle, Modifié), lignes de 60 px séparées par des filets, sous-titres de groupe (Épinglés, Aujourd'hui, Cette semaine, Plus anciens) avec leur compte. Sous 1040 px de page, le client passe sous l'adresse. Menu « ⋯ » au survol.
- **Premier lancement :** deux phrases et deux liens de texte (« Voir un exemple », « Visite guidée »). Remplacé le 13 novembre 2026 par un accueil centré avec le bouton « Nouveau projet » ([ADR 0022](0022-barre-du-projet.md)). Remplacé le 15 décembre 2026, à la demande du porteur (maquette A de `docs/propositions/2026-12-15-accueil.html`), par « Bonjour, que voulez-vous faire ? » (variante 2 de `docs/propositions/2026-12-15-accueil-v3.html`) : une phrase, la liste des façons de commencer (« Nouveau projet », la seule en noir ; « Ouvrir l'exemple » ; « Visite guidée » ; puis, après un filet épais et en plus petit, « À partir d'un modèle » et « Importer d'un autre logiciel ») et, à côté, une planche à points comme à l'étape Installation, avec le vrai schéma de l'exemple et une barre de verre « Projet de démonstration · Ouvrir l'exemple » ; toute la planche ouvre l'exemple. Le schéma est la miniature du cœur (`thumbnail::svg`), sans son fond blanc et cadrée sur sa gauche (arrivée, compteur, barre, premiers circuits). Sur le web, c'est la démonstration, dessinée par un second moteur aussitôt libéré (`demoThumbnail`, `bridge.ts`) ; sur desktop, le modèle `example`. « Nouveau projet » quitte alors la barre du haut, qui y revient dès le premier projet.
- **Importer… :** le bouton de la barre du haut qui fait d'un fichier d'un autre logiciel un nouveau projet (`importFile` dans `HomeActions`). Il remplace « Ouvrir un fichier Trikker… » le 15 décembre 2026 : Trikker seulement pour l'instant ([ADR 0030](0030-import-trikker.md)), d'autres formats viendront derrière le même bouton.
- **Pages secondaires :** même barre d'en-tête, contenu aligné à gauche sur la marge de 24 px.
- **Écrans d'un projet**, sur le même système :
  - **Barre du projet (56 px) :** à gauche, « ‹ Mes projets », le nom du fichier et l'état d'enregistrement (un point et un texte) ; au centre, les étapes Projet, Installation, Dossier en onglets soulignés, avec le nombre de points à corriger ; à droite, Annuler et Rétablir en boutons discrets. Depuis le 13 novembre 2026 : deux flèches sans texte et un bouton « Enregistrer » ([ADR 0022](0022-barre-du-projet.md)).
  - **Installation :** trois colonnes séparées par des filets (bibliothèque 288 px, schéma, réglages 312 px). La vérification est une liste, un point de couleur par ligne, sans bloc coloré. Le menu d'ajout et le zoom gardent un cadre net ; seul le menu flottant porte une ombre.
  - **Projet :** une page blanche alignée à gauche, des sections séparées par des filets, sans carte. Depuis le 13 novembre 2026, le formulaire est au milieu de la page (`docs/04-ux.md`, « Retouches du 13 novembre 2026 »).
  - **Dossier :** une barre d'outils (état à gauche, format du papier et « Enregistrer le PDF » à droite), puis les feuilles bordées d'un filet.
  - Le schéma et l'aperçu du dossier gardent leur propre police (celle du PDF), pas Inter.

**Le RGIE se montre par ce qu'il apporte, pas comme un logo.**

- Chaque projet récent porte son état à la dernière sauvegarde : « Prêt pour le contrôle » ou « N points à corriger ». Il vient des règles du cœur.
- Une page « RGIE », revue le 28 décembre 2026 (maquette retenue du lot 5) : elle s'ouvre sur les règles, rangées en sept thèmes (`Rule::theme`, chaque règle dans un seul, classement relu par l'agent `expert-rgie`), avec une recherche ; « Nouveautés » montre une entrée à la fois, le règlement avant Unifil ; le texte officiel s'ouvre depuis l'en-tête. Elle s'ouvre sur « Nouveautés » tant que la dernière n'est pas lue. Contenu : le Livre 1 et sa version (07 du 15 septembre 2026), les nouveautés et les règles appliquées et vérifiées (`rules::REFERENCE`) ; la page des règles rappelle que seul l'organisme agréé décide de la conformité.
- La section Apprendre détaille chaque règle avec son article.

**Projets** (desktop) :
- **Présentation :** miniature du schéma, adresse, client, n° et version, fichier et dossier, date. Liste ou grille, tri par date, adresse ou client.
- **Regroupement :** épinglés, aujourd'hui, cette semaine, plus anciens (en grille : épinglés, puis le reste).
- **Recherche et clavier :** taper cherche, ↑ ↓ choisissent, Entrée ouvre.
- **Menu « ⋯ » d'un projet :**
  - ouvrir ;
  - enregistrer le PDF ;
  - dupliquer en nouvelle version, ou pour un autre client ;
  - renommer ;
  - afficher le fichier ;
  - épingler ;
  - retirer de la liste (le fichier reste) ;
  - mettre à la corbeille, avec « Annuler » ; la section « Corbeille » garde le projet 30 jours ([ADR 0034](0034-corbeille-des-projets.md), 13 décembre 2026) ;
  - retrouver un fichier déplacé.
- **Fermeture anormale :** un bandeau signale le projet ouvert lors d'un arrêt anormal (fichier `session.lock`, retiré à la fermeture normale) et propose de le rouvrir.

**Modèles.** `templates.rs` : maison, appartement, rénovation partielle, annexe ou garage, borne de recharge, photovoltaïque. Chacun est construit par les commandes du cœur, passe toutes les règles (test) et montre sa miniature. Contenu proposé par l'agent `expert-rgie` d'après la figure 3.1 et `docs/01-domaine-rgie.md` ; ce sont des exemples, pas des obligations. Le photovoltaïque est marqué « à vérifier ». L'offre web refuse un modèle qui dépasse sa limite de circuits. Les modèles personnels (« Mes modèles », enregistrés depuis un projet) sont décrits dans [ADR 0007](0007-modeles-personnels.md).

**Apprendre** (hors ligne) :
- « Préparer le contrôle » : 7 étapes, chacune avec son article, puis « Vérifier le tableau » ; les usages non exigés par le texte sont dits comme tels ;
- « Mots » : le glossaire (les règles appliquées sont sur la page « RGIE ») ;
- « Symboles », rangés par famille, avec leur numéro officiel ;
- depuis le 28 décembre 2026 (maquette retenue du lot 5), chaque étape et chaque mot se montre sur une vraie feuille du projet d'exemple, dans la langue de l'écran : la vue s'en approche et un cadre bleu entoure ce dont on parle. Le cœur compose les feuilles et calcule les cadres d'après la mise en page (`Request::Lesson`, `lesson.rs`) ; le projet ouvert n'est pas lu ;
- la visite guidée de l'écran Installation, en 4 étapes.

**Réglages.** Des onglets, comme Apprendre et RGIE (13 novembre 2026, demandé par l'utilisateur) : « Mes informations | Affichage | À propos ». L'onglet « Ma licence » a été retiré le 26 novembre 2026 ([ADR 0027](0027-gratuit-sans-licence.md)). Il n'y a plus de cartes encadrées : les rubriques d'un onglet sont séparées par un filet. Il y a une seule action pleine par onglet. Depuis le 13 décembre 2026 (demande de l'utilisateur : « pas très jolie »), chaque rubrique est une ligne en deux colonnes : son titre et son explication à gauche (240 px), ses réglages à droite ; elles s'empilent quand la page manque de place, texte agrandi compris. Le même jour, l'utilisateur trouvant la page trop vide, le contenu de chaque onglet est posé sur une feuille blanche bordée d'un filet, comme la liste des projets ; les rubriques y restent séparées par un filet. « Mes informations » a deux rubriques, « Vous » (nom, qualité, TVA) et « Votre adresse », et le bouton se pose sous les champs. Les choix de langue et de taille reprennent la bascule des onglets ([ADR 0023](0023-le-fil.md)) au lieu du segment noir. « À propos » est une liste de faits : version, édition, auteur, règlement appliqué. L'icône de la barre latérale est une roue dentée, au même trait que les autres : l'ancien soleil se lisait comme de l'éclairage, voire du photovoltaïque, pour un électricien.
- **Mes informations :** responsable, qualité, TVA, adresse, écrits dans le cadre de chaque nouveau projet, qui n'est donc pas « modifié » à sa création. Onglet ouvert d'office.
- **Affichage :** la langue, français et néerlandais (testversie) depuis le 13 novembre 2026 (`docs/04-ux.md`, « Langue »), puis la taille du texte, de 100 à 200 % depuis le 15 décembre 2026 (avant : 150 %), et le contraste élevé ([ADR 0051](0051-contraste-eleve-et-texte-a-200.md)), la taille par le zoom natif de la webview sur desktop et le zoom CSS sur le web. Ces deux réglages s'appliquent tout de suite.
- **À propos :** la version, la cible, la phase bêta (« Version bêta. », sans parler du prix depuis le 26 novembre 2026, [ADR 0027](0027-gratuit-sans-licence.md)), l'auteur et son site, et la version du RGIE appliquée. Le bas de la colonne de l'accueil le résume : version, « Bêta », « Conçu par Alexian Moins » (17 novembre 2026). Le site s'ouvre dans le navigateur du système (`open_author_site`, adresse fixée en Rust ; `ui/src/lib/about.ts`).

**Ouvrir depuis le système.**
- Glisser un `.unifil` sur la fenêtre : l'enveloppe reçoit le chemin ; le web lit le fichier glissé.
- Double-clic : association de l'extension dans le paquet d'installation, argument de lancement, et `RunEvent::Opened` sur macOS.
- Le chemin ne transite jamais par la webview. `open_recent`, `rename_recent` et les autres commandes de la liste n'acceptent qu'un chemin de la liste des récents.

**Web.** L'accueil montre le projet du navigateur, avec sa miniature. Un bandeau rappelle de télécharger quand du travail n'est gardé que par le navigateur depuis 15 minutes. Il est décidé à chaque modification, sans minuterie (processeur au repos).

**Cœur.**
- Requêtes : `new` avec `template` et `profile`, `duplicate`, `thumbnail` et `templates` (complétées par l'ADR 0007 : `template_file`, `save_template`, `rename_template`).
- `View.reference` porte le référentiel.
- Modules : `templates.rs` et `thumbnail.rs`. La miniature est un SVG autonome, sans aucun texte saisi, affiché comme image (`<img>`), jamais injecté comme HTML.

**Nouveautés (ajout du 11 novembre 2026).** Un journal daté (`rules::CHANGES`), livré avec l'application, sans réseau.

- **Contenu :** les modifications du RGIE (« Réglementation ») et les règles ajoutées ou changées dans Unifil (« Dans Unifil »), les plus récentes d'abord.
- **Chaque entrée :**
  - date de publication et date d'entrée en vigueur ;
  - article ou arrêté ;
  - source (nom, et lien « Lire le texte » vers le Moniteur belge ou le SPF Économie, voir « Liens vers le texte officiel ») ;
  - statut « vérifié » ou « à vérifier » ;
  - règle d'Unifil concernée.
- **Où elle apparaît :**
  - page « RGIE » (onglet « Nouveautés », en frise chronologique, à côté de « Règles appliquées ») ;
  - une pastille sur « RGIE » tant que la dernière n'a pas été lue (date vue gardée dans `prefs.ts`).
- **Règles récentes :** chaque règle porte sa date d'entrée dans Unifil (`since`) ; une règle de moins de 30 jours porte l'étiquette « Nouvelle ».
- **Origine du contenu :** les entrées réglementaires sont recherchées par l'agent `expert-rgie` ; un test impose une source pour chacune.
- **Contenu au 11 novembre 2026 :** sept modifications, de l'entrée en vigueur du Livre 1 (2020) à la fin du scellement des différentiels (arrêté royal du 13 août 2026, en vigueur le 1er novembre 2026).
  - Dates et objet lus dans les arrêtés (Moniteur belge) et dans l'« Aperçu des versions » du Livre 1 version 07.
  - Les résumés ne disent que ce qui a été lu. Ne sont pas affirmés à l'écran : la nouveauté de l'interdiction du TN-C en domestique, l'interdiction de brancher une borne sur une prise, et ce qu'il advient des scellés déjà posés.
  - Veille faite le 11 novembre 2026 : pas de version plus récente que la 07.

**Liens vers le texte officiel (ajout du 11 novembre 2026, à la demande de l'utilisateur).** Remplace la règle précédente « source affichée en texte, sans lien ».

- **Sur la page « RGIE » :**
  - en tête, le Livre 1 complet (installations à basse et très basse tension, PDF du SPF Économie, `rules::REFERENCE.url`) ;
  - sur chaque règle appliquée, « Lire, p. N », qui ouvre ce PDF à la page de l'article (`#page=` ; page du PDF = page imprimée + `pdf_page_offset`, 12 pour la version 07 FR) ;
  - sur chaque nouveauté réglementaire, « Lire le texte », vers l'arrêté au Moniteur belge.
- **Hors ligne d'abord :** rien ne se charge seul. Le navigateur s'ouvre seulement au clic, et sans connexion seul ce lien échoue : l'adresse s'affiche alors pour être copiée.
- **Desktop :**
  - la commande `open_source` (Rust) ouvre le navigateur par l'ouvreur du système (`open`, `rundll32 url.dll`, `xdg-open`), sur le modèle de `reveal_recent` ;
  - elle n'accepte qu'une adresse donnée par le cœur, comparée exactement : `rules::REFERENCE.url` (avec au plus `#page=N`) ou l'`url` d'une entrée de `rules::CHANGES`. Un test du cœur impose que ces adresses soient sur economie.fgov.be ou ejustice.just.fgov.be (`rules::SOURCE_SITES`) ;
  - ni plugin, ni dépendance, ni permission nouvelle dans `capabilities/`.
- **Web :** un lien ordinaire, ouvert dans un nouvel onglet (`noopener`, `noreferrer`).
- **Limite :** l'ouverture à la bonne page dépend du lecteur PDF du navigateur. Ceux de Chrome, Edge et Firefox suivent `#page=` ; sinon le PDF s'ouvre à la première page.

## Alternatives écartées

- **Garder la liste simple** : elle ne disait pas si un projet est prêt, et rien n'aidait à démarrer.
- **Fil d'actualités chargé en ligne** : il suppose le réseau (contraire à « hors ligne d'abord »). Le journal livré avec l'application le remplace ; il se met à jour avec elle.
- **Liste des récents gardée par l'interface (`localStorage`)** : l'origine change entre développement et production, et l'enveloppe doit de toute façon valider les chemins.
- **Récupération par journal des commandes** : reportée, puis écartée au profit d'une copie de secours ([ADR 0021](0021-copie-de-secours.md)). L'enregistrement automatique (400 ms) et l'écriture atomique limitent la perte à la dernière modification ; le bandeau dit ce qui s'est passé.

## Vérification

Vérifié en local le 11 novembre 2026 :

- `pnpm test` (48 tests) : modèles conformes aux règles, offre web et modèles, profil et modèle sans état « modifié », duplication (version et client), référentiel aligné sur `check`, miniature sans texte saisi.
- `cargo test -p unifil-desktop` (5 tests) : liste des récents (ordre, épinglage conservé).
- `pnpm build:web` (module de 459 Ko), `cargo build -p unifil-desktop`, typage.
- Dans le navigateur, version web :
  - accueil et projet du navigateur ;
  - modèles et leurs miniatures, avec le refus de l'offre web ;
  - Apprendre, ses quatre onglets ;
  - Mes informations écrites dans un nouveau projet ;
  - modèle « Annexe » ouvert ;
  - visite guidée.
- Dans le navigateur, interface desktop simulée (même cœur, faux appels Tauri) : liste groupée, états du contrôle, menu, grille, bandeau de fermeture anormale, premier lancement, réglages.

Non vérifié :
- dans la vraie fenêtre desktop : commandes de la liste (renommer, dupliquer, afficher, retrouver), glisser-déposer, zoom natif, `session.lock` ;
- l'association de fichier : elle ne s'active qu'avec un installeur, pas en développement ;
- Windows et Linux.

## Conséquences

- `src-tauri` : de nouvelles commandes (liste des récents, profil, zoom, démarrage, retour à l'accueil) et des fichiers de configuration (`recent.json`, `profile.json`, `session.lock`, `thumbs/`).
- Points relevés par l'agent `expert-rgie`, traités à part le 11 novembre 2026 (`docs/01-domaine-rgie.md` §7, « R8, R9, R12 dans Unifil ») :
  - la règle « deux circuits d'éclairage » devient un avertissement qui rappelle la condition « plus de deux locaux », que le modèle ne connaît pas ;
  - un appareil fixe compte pour un socle dans la limite de 8 (erreur) ; le décompte des points lumineux d'un circuit mixte reste « à vérifier » (avertissement) ;
  - le chauffage électrique a ses propres circuits (erreur) ; chauffe-eau, pompe à chaleur, moteur et appareil fixe général, dédiés seulement à partir de 2600 W, donnent un avertissement s'ils partagent leur circuit ;
  - l'arrêté royal du 13 août 2026 est vérifié et noté au §7 ;
  - les modèles ne déclenchent plus aucun constat, avertissements compris (test) : la porte de garage du modèle « annexe » a son propre circuit.
- Traductions : le néerlandais est fait le 13 novembre 2026 (`docs/04-ux.md`, « Langue ») ; l'allemand attend.
