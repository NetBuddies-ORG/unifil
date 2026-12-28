# ADR 0052 — L'essai de l'installation : un état passager hors du document, et la mise sous tension calculée par le cœur

- Date : 17 décembre 2026.
- Statut : lot 1 réalisé et vérifié en local sur la cible web (macOS, 17 décembre 2026). La fenêtre desktop n'a pas été vue à l'écran.
- Remplace : rien.
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md) (commandes et groupes), [ADR 0025](0025-telerupteur-et-boutons-poussoirs.md) (télérupteur), [ADR 0028](0028-minuterie-et-prise-commandee.md) (minuterie, prise commandée), [ADR 0035](0035-vue-tableau.md) (vue Tableau), [ADR 0045](0045-trois-niveaux-de-differentiels.md) (différentiels imbriqués), [ADR 0015](0015-vue-par-ecran.md) (vue par écran).

## Modification du 23 décembre 2026

À la demande de l'utilisateur, le bouton « Essayer l'installation » est caché pour le moment. Rien n'est retiré : le code et ses tests restent, et `TRIAL_SHOWN` dans `ui/src/App.svelte` le remet.

## Modification du 24 décembre 2026

La visite de l'intérieur en 3D se sert du même état pour allumer les lampes ([ADR 0053](0053-vue-3d.md)), sans le panneau d'essai ni ses interdits : on peut encore modifier le projet. `Part::Level` règle un variateur de 1 à 100 % et l'allume ; `Power.dimmers` et `Power.dimmed` disent le niveau de chaque variateur et de chaque lampe qu'il baisse. Éteindre un variateur garde son niveau.

## Modification du 28 décembre 2026

Premier temps de l'essai de la maquette du lot 3 (`docs/propositions/2026-12-24-lot3-tableau.html`), alors encore caché : à la demande de l'utilisateur, le bouton, qui s'appelle maintenant « Mettre sous tension », ne reviendra que quand tout sera fini (charges, phases, mesures, défauts et situations). Une construction faite avec `VITE_TRIAL=1` le montre, pour le contrôle ; `ui/e2e/trial.mjs` y joue le parcours, et rejoindra `journey.mjs` quand le bouton sera visible.

- **Sur le tableau**, un clic sur le levier l'actionne, un clic ailleurs sur l'appareil le montre dans le panneau. Au clavier, Espace actionne et Entrée montre. Un appareil de dérivation (télérupteur, minuterie, horloge…) n'a qu'une manœuvre : tout son devant l'actionne. Corrigé : avant, ces appareils ne répondaient pas depuis le tableau. Sur le schéma, rien ne change.
- **`Power.cut`** : chaque différentiel et chaque circuit sans tension derrière lui, avec la première protection qui le coupe en partant du compteur. Le panneau en tire « coupé plus haut, par… » et la liste « Ce qui est coupé ».
- **Le bouton test ne fait rien sans tension** : un différentiel coupé plus haut ne déclenche pas.
- **Le panneau** : une vue d'ensemble (ce qui est coupé, comment faire, « Recommencer l'essai ») ou l'élément choisi. « Essai simplifié, sans valeur de contrôle » reste toujours visible. Arrêter se fait par le bouton de la barre des vues, ou Échap.
- **Le dessin** : levier en bas et « 0 », étiquette « Coupé » ou « Déclenché » (rouge), appareils coupés plus haut voilés ; capot retiré, le chemin du courant devient gris et fixe quand il est coupé.

Deuxième temps, le même jour : les charges, les phases et la surcharge (`crates/core-model/src/load.rs`), après avis de l'agent `expert-rgie`. Rien de ceci n'est une règle du RGIE : rien n'est enregistré, imprimé, ni lu par `rules.rs`.

- **Puissances** : des valeurs d'exercice fixes par type (`load::watts`, ordres de grandeur donnés de mémoire, sans source), dites comme telles à l'écran. Un appareil s'allume dans le panneau ; les lampes suivent leur commande, le frigo et le congélateur tournent, ainsi qu'un appareil piloté quand sa commande est fermée. Un circuit avec une prise libre reçoit un « appareil branché » de 2 000 W. Un transformateur compte pour ce qui est derrière lui. La production (panneaux, onduleur, batterie) n'est pas simulée, et le panneau le dit.
- **Phases** : le projet ne dit pas sur quelle phase est un circuit. Les circuits monophasés les prennent à tour de rôle, dans l'ordre des lettres ; derrière un départ monophasé, tout reste sur la sienne. L'écran écrit « répartition supposée ».
- **Courants** : charges résistives, tensions égales. En 3 × 230 V, un circuit monophasé est entre deux phases et les courants d'une phase se composent à 60° (10 A et 10 A font 17,3 A). La maquette divisait toujours par 230 V et additionnait.
- **Disjoncteur** : à partir de 1,45 fois son calibre, il s'ouvre après `OVERLOAD_S` = 5 s (tenues par l'interface, « le temps est accéléré ») ; le cœur vérifie que la surcharge dure encore. Entre 1,13 et 1,45, « il peut déclencher ou non ». Ces deux seuils viennent d'une fiche de fabricant (Schneider, FA369327), pas de la norme EN 60898-1, payante et non lue.
- **Différentiel et compteur** : seulement signalés au-dessus de leur calibre, jamais déclenchés. Un différentiel ne coupe pas une surcharge ; la courbe du disjoncteur du gestionnaire de réseau n'est pas connue. La maquette leur appliquait les seuils des disjoncteurs. Sans calibre de compteur dans le projet, l'écran montre le courant seul.
- **Mots évités** : « tout tient », « conforme », « sûr », « chauffe », et tout conseil d'un calibre plus gros.

Troisième temps, le même jour : les mesures et les défauts (`crates/core-model/src/fault.rs`), sur un second avis de l'agent `expert-rgie`.

- **Défauts** : par circuit, une fuite de 15 ou de 35 mA vers la terre, ou un court-circuit entre deux fils. Un défaut n'agit que sur un circuit sous tension.
- **Fuite** : la protection la plus proche dont la sensibilité est atteinte s'ouvre (`Part::Fault`, puis `State::settle`), le différentiel propre du circuit d'abord. Entre la moitié de la sensibilité et la sensibilité, un vrai différentiel peut déclencher ou non : ici il reste enclenché et l'écran le dit. Les fuites s'additionnent comme si elles étaient sur la même phase, cas le plus défavorable, dit à l'écran. Le modèle ne connaît pas le type S : l'écran dit que la protection plus haut peut s'ouvrir aussi. Seuils tirés de sources secondaires, la norme n'a pas été lue.
- **Court-circuit** : le disjoncteur du circuit s'ouvre seul ; aucun différentiel ne le voit.
- **Réarmer avec le défaut présent** redéclenche aussitôt, et le panneau dit de chercher la cause.
- **Mesures**, jamais « multimètre » : un multimètre ne mesure pas un isolement. Tension (230 V, ou 400 V entre phases d'un circuit triphasé en 3 × 400 V + N), courant, isolement. L'isolement ne se lit que disjoncteur du circuit coupé, comme une valeur arrondie : la tension vers la terre divisée par la fuite, avec 230 V, ou 133 V sans neutre.
- **Aucun verdict** : 6.4.5.1 (p. 201) demande 500 kΩ au moins et confie la mesure à l'organisme agréé. L'essai ne compare rien à cette valeur, et l'écran dit de ne rien mesurer ni provoquer dans un vrai tableau.
- **Contrat** : `Power.tripped` (la protection et ce qui l'a ouverte) remplace `tested` et `overloaded`.

Quatrième temps, le même jour : quatre situations toutes prêtes (`crates/core-model/src/situation.rs`), sur tout projet qui les permet ; les autres ne sont pas proposées (`Power.situations`).

- **Soirée d'hiver** : chauffage, eau chaude et cuisson allumés ensemble (au moins deux appareils).
- **Circuit de prises bien chargé** : le circuit à prise libre le plus chargé pour son calibre, tout allumé.
- **Fuite sur un appareil** : 35 mA, sur un circuit d'appareil à eau s'il y en a un, derrière un différentiel assez sensible.
- **Panne à trouver** : une fuite cachée derrière le différentiel qui a le plus de circuits (trois au moins). Le cœur ne nomme pas le circuit (`Power.hunt`, `faults` se tait) ; c'est trouvé quand tous les autres circuits de ce différentiel sont de nouveau sous tension. L'interface tire le circuit au sort, le cœur n'ayant pas de hasard. La mesure d'isolement peut aussi le révéler, comme en vrai.
- **Panneau** : les listes vides (« ce qui surcharge », « ce qui est coupé ») ne s'affichent plus. Pendant l'essai, le choix de la largeur des rangées disparaît de la barre. Sous 360 px de haut (texte agrandi), le panneau se tasse.

Vérifié sur le web (Chrome) : projet d'exemple en 1440 × 900, 1024 × 768 en contraste élevé et texte à 200 % en néerlandais ; projet de référence à plusieurs tableaux en contraste élevé, où un clic sur un levier prend 33 ms jusqu'à l'image, sur la machine de développement. Le calcul du cœur a son budget (50 ms, `perf/tests/budgets.rs`).

**Le bouton est montré à tous** le 28 décembre 2026, sur demande de l'utilisateur, après le lancement de l'application desktop (Windows) avec le bouton. `TRIAL_SHOWN` et `VITE_TRIAL` sont retirés, et `ui/e2e/journey.mjs` joue l'essai. Non vérifiés : Firefox, Safari, écran tactile, relecture du néerlandais.

## Contexte

Demande de l'utilisateur du 17 décembre 2026 : « tester le tableau ». Il veut pouvoir armer le différentiel, voir comment les circuits sont alimentés, voir si les lampes s'allument et si les interrupteurs et le va-et-vient fonctionnent. Le côté « jeu » doit rester léger et facultatif : l'outil reste un outil pro, mais il doit offrir une marche d'entrée aux électriciens débutants.

L'agent `analyste` a préparé les questions. Le même jour, l'utilisateur a retenu les quatre réponses proposées :

1. Lot 1 : le fonctionnement normal et le bouton « test » du différentiel. Pas de panne simulée.
2. On joue sur le schéma unifilaire et sur la vue Tableau. Le plan de position vient au lot 2.
3. Essai libre, sans but ni score. Les exercices guidés viennent au lot 2.
4. On entre par un bouton visible à l'étape Installation. On en sort par un bouton ou avec Échap.

Ce que le cœur sait déjà, sans rien enregistrer de plus :

- la chaîne d'alimentation : tableau, sous-tableau alimenté par un circuit (`Board.feed`), différentiels sur trois niveaux, disjoncteur, disjoncteur différentiel propre (`Circuit.rcd`) ;
- ce que commande chaque interrupteur (`Branch::groups`) : commandes en série, double allumage à deux sorties, va-et-vient avec 0 à 4 intermédiaires dans un seul élément ;
- ce que pilote un appareil de dérivation (`Branch::driven`) : télérupteur et ses boutons-poussoirs, minuterie, contacteur, etc.

## Décision

**L'état de l'essai n'est pas le document.**

- La position des interrupteurs et l'état des différentiels et disjoncteurs pendant l'essai vivent dans le moteur (`Engine.trial`), à côté du document. On ne les enregistre pas et on ne les imprime pas. Ils ne passent ni par une `Command`, ni par l'annulation, et ne rendent pas le projet `dirty`. La règle 2 de `AGENTS.md` porte sur les mutations du document : un clic d'essai n'en est pas une.
- Chaque essai part de « tout armé, tout ouvert » : différentiels et disjoncteurs enclenchés, interrupteurs ouverts, appareils de dérivation au repos. Le délesteur est au repos fermé, tous les autres appareils sont au repos ouverts.
- Ouvrir un autre projet arrête l'essai. Un identifiant qui n'existe plus dans le document est ignoré.

**Le cœur calcule ce qui est sous tension.**

- `trial::power(document, état)` est une fonction pure. `View.trial` en porte le résultat tant qu'un essai est en cours, et `null` sinon.
- Requêtes : `trial_start`, `trial_end`, `trial_flip { part }`. `part` vaut :
  - `protection` : armer ou couper un différentiel, ou le disjoncteur d'un circuit ;
  - `test` : le bouton « test » d'un différentiel ou d'un disjoncteur différentiel, qui le fait déclencher ;
  - `way` : le contact `way` d'une commande ;
  - `device` : l'appareil de tableau d'une dérivation, ou l'un de ses boutons-poussoirs.
- Règles de la mise sous tension :
  - Le tableau principal est sous tension. Un sous-tableau l'est quand son circuit de départ l'est.
  - Un circuit est sous tension quand son tableau l'est, que tous les différentiels au-dessus de lui dans ce tableau sont armés et que son propre disjoncteur est armé.
  - Un élément d'une dérivation est alimenté quand son circuit l'est, et que :
    - si un appareil de tableau le pilote (`Branch::driven`), cet appareil est fermé ;
    - s'il est dans un groupe de commandes (`Branch::groups`), toutes les commandes du groupe le laissent passer (elles sont en série) ;
    - s'il est derrière un transformateur (`Role::Behind`), ce transformateur est alimenté ;
    - s'il est branché sur une prise (`Role::Plugged`), cette prise est alimentée.
  - Les contacts d'une commande :
    - un interrupteur simple, bipolaire, à tirette, un variateur ou un détecteur ont un contact ;
    - un double allumage en a deux : le premier pour la sortie 1, le second pour la sortie 2 ;
    - un va-et-vient en a 2 + n (ses deux bouts et ses n intermédiaires). La lampe est allumée quand un nombre impair de contacts a été basculé, comme un vrai va-et-vient. Basculer n'importe lequel change donc l'état de la lampe.
  - Le télérupteur change d'état à chaque appui sur un bouton. La minuterie s'allume à l'appui ; l'interface l'éteint après un délai, car le cœur n'a pas d'horloge.
- Pour chaque élément éteint, le cœur dit la première cause en partant de l'arrivée (`Off.cause`) : un différentiel coupé ou déclenché par son bouton test, un disjoncteur coupé, un appareil de tableau ouvert, une commande ouverte, un transformateur ou une prise sans tension. L'interface en fait une phrase.

**Ce que l'essai n'est pas.**

- L'essai suit le dessin, pas le câblage réel. Il ne vérifie aucune règle du RGIE et ne dit pas qu'une installation est conforme. Une phrase le dit en permanence pendant l'essai.
- Pas de phase, de charge, de sélectivité ni de défaut simulé dans ce lot. Le modèle ne connaît pas la phase de chaque circuit (ADR 0035).

**Interface.**

- Un bouton « Essayer l'installation » à l'étape Installation, sur les vues Schéma et Tableau. Tant qu'on n'a pas appuyé, rien ne change à l'écran.
- Pendant l'essai, le dessin ne se modifie pas : pas d'ajout, de glisser, de suppression ni d'annulation. La bibliothèque et les boutons d'ajout s'effacent.
- Un clic sur un élément qui n'a qu'un seul contact le bascule directement. Un clic sur un élément qui en a plusieurs (va-et-vient, double allumage), ou sur un différentiel (armer ou tester), ouvre le panneau d'essai à droite, qui montre aussi la cause d'une lampe éteinte.
- Un état ne repose jamais sur la seule couleur (`docs/04-ux.md`) : une lampe allumée a des rayons, un appareil porte « I » ou « 0 ».

## Alternatives écartées

- **Enregistrer l'état de l'essai dans le document** : un clic d'essai remplirait l'annulation et modifierait le fichier sans que le dessin change. Contraire au sens de la règle 2.
- **Calculer la mise sous tension dans l'interface** : la chaîne et les groupes sont déjà dans le cœur. Les recopier en TypeScript ferait deux vérités qui peuvent diverger, et ne serait testé par aucun test du cœur.
- **Un écran « essai » à part** : on perdrait le lien direct avec le schéma qu'on vient de dessiner, qui est tout l'intérêt pour apprendre.

## Vérification

Vérifié en local le 17 décembre 2026, sous macOS.

- `pnpm test` : 337 tests du cœur passent. 13 sont dans `trial.rs` et couvrent :
  - l'état de départ : prises et appareils non commandés alimentés, lampes éteintes avec leur interrupteur pour cause ;
  - la coupure d'un différentiel, la cause la plus en amont d'abord, puis le réarmement ;
  - un disjoncteur coupé, qui ne coupe que son circuit ;
  - le bouton test d'un différentiel et d'un disjoncteur différentiel, le refus sur un disjoncteur simple ;
  - un sous-tableau qui suit son départ et le différentiel au-dessus ;
  - le va-et-vient avec 0 à 4 intermédiaires, chaque contact changeant l'état de la lampe ;
  - les deux sorties du double allumage, les commandes en série, la prise commandée ;
  - le télérupteur, le délesteur fermé au repos, ce qui suit un transformateur ;
  - le refus de ce que le document n'a pas, sans rien changer à l'état.

  Un test du moteur (`a_trial_changes_neither_the_document_nor_the_history_and_ends_with_another_project`) vérifie que le document, l'annulation et `dirty` ne changent pas, et qu'un autre projet arrête l'essai.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` et `cargo test -p unifil-desktop` passent.
- `pnpm perf:budget` passe.
- `pnpm build:web` passe : module WebAssembly de 688,6 Ko compressé, pour un budget de 1,5 Mo. `pnpm check:ui` ne signale rien, et les traductions FR et NL sont complètes.
- `pnpm e2e` : le parcours passe.
- À l'écran, version web construite (1440 × 900), projet d'exemple :
  - le bouton ouvre l'essai, la bibliothèque s'efface et le panneau d'essai s'ouvre ;
  - Entrée sur un variateur le bascule, et sa lampe s'allume avec halo et rayons ;
  - le bouton « T » du différentiel 2 dans la vue Tableau le fait déclencher : levier en bas, « 0 », 8 circuits voilés ;
  - chaque cause d'élément éteint donne sa phrase ;
  - les trois contacts du va-et-vient V5 changent chacun l'état de sa lampe ;
  - la minuterie s'éteint seule après 5 s, et un nouvel appui relance le délai ;
  - « Annuler » reste désactivé pendant l'essai ;
  - Échap retire d'abord le choix, puis arrête l'essai ;
  - la console ne montre aucune erreur venue de l'essai.
- Non vérifié :
  - la fenêtre desktop, Windows et Linux ;
  - le temps d'un clic d'essai mesuré sur le projet de référence : chaque clic recalcule la vue entière, comme `get` ;
  - un projet à sous-tableaux à l'écran (couvert par un test du cœur) ;
  - un lecteur d'écran réel ;
  - le texte à 200 % et le contraste élevé ;
  - la relecture du néerlandais.
- Pas d'allemand : l'interface n'a que le français et le néerlandais à cette date. L'allemand reste une tâche à part (`README.md`).

## Conséquences

- `crates/core-model/src/trial.rs` : l'état, le calcul et ses tests. `engine.rs` : `Engine.trial`, les trois requêtes, `View.trial`.
- `ui/src/lib/types.ts` suit le contrat généré. L'interface dessine l'état sur `Unifilaire.svelte` et `BoardView.svelte`, et tient le délai de la minuterie.
- Lot 2 : le plan de position et les exercices guidés sur l'exemple. Lot 3 : les pannes simulées, avec l'agent `expert-rgie`.
