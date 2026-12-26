# ADR 0038 — L'utilisateur échange son schéma avec une IA de son choix par copier-coller, sans réseau

- Date : 13 décembre 2026.
- Statut : lots 1 et 2 réalisés et vérifiés en local (13 décembre 2026, macOS, version web).
- Remplace : rien.
- Complète : [ADR 0006](0006-sans-reseau.md) (aucun réseau), [ADR 0003](0003-fichier-unifil.md) (un texte venu de l'extérieur est une donnée non fiable), [ADR 0004](0004-pdf-vectoriel.md) (le cœur place les traductions que l'interface lui envoie).

## Contexte

Le porteur veut qu'un utilisateur puisse soumettre son schéma unifilaire et son plan de position à une IA, qui l'aide à cibler ou améliorer son installation, puis rapporter les changements proposés dans Unifil sans tout ressaisir. Un assistant intégré à l'application est l'étape d'après : il demande du réseau (interdit par l'ADR 0006) et pose la question de qui paie l'IA dans un logiciel gratuit (ADR 0027).

Le fichier `.unifil` ne convient pas tel quel : il porte le nom du client et les adresses, il est long (projet de démonstration : 5 671 lignes), plein d'identifiants et de valeurs codées, et une IA qui le réécrit peut l'abîmer, ce qui le ferait refuser en bloc.

Note d'intention validée par le porteur le 13 décembre 2026 (une question à la fois, `/grill-me`).

## Décision

**Deux gestes, par le presse-papiers.** Un bouton « Assistant IA », à côté de « Voir la vérification » dans la barre du bas, ouvre un panneau à droite, à la place de la fiche de l'élément choisi et de la même largeur, qui laisse le schéma visible (révision du 13 décembre 2026 : d'abord un tiroir dans la barre, trop petit pour relire une réponse et posé sur le schéma). Un clic hors du panneau le ferme, sauf, pendant une relecture, un clic sur le schéma ; la réponse collée et la relecture restent quand on le rouvre :

1. **« Copier pour l'IA »** (lot 1) : un texte prêt à coller dans n'importe quelle IA (ChatGPT, Claude…).
2. **« Coller la réponse de l'IA »** (lot 2) : Unifil lit les changements proposés, les montre un par un en clair, l'utilisateur coche ceux qu'il accepte, et « Appliquer » les fait en **une seule étape annulable**.

Pareil sur le web et sur desktop. Rien ne part sur le réseau : c'est l'utilisateur qui colle le texte chez l'IA.

**Pour qui.** Le particulier et l'électricien, avec un seul export. Les consignes demandent à l'IA d'expliquer simplement chaque proposition.

**Ce que l'export contient.** Le réseau, l'arrivée, les tableaux, les différentiels, les circuits (protection, câble, pose) et leurs points avec leurs repères (`labels.rs`), le plan résumé par niveau (pièces, points placés près de chaque nom de pièce, points encore à placer), les constats de la vérification avec leur article, puis les consignes et le format de réponse attendu.

**Ce qui ne sort jamais**, sans option pour l'inclure : le nom du client, les adresses (installation, client, responsable), le responsable, sa qualité, son numéro de TVA, l'organisme, le numéro de dossier, la date, le logo, les fonds de plan et les images. L'export le dit, et prévient que les noms de pièces, de circuits, de différentiels et les notes partent tels qu'ils sont écrits.

**Le cœur écrit l'export** (`ai.rs`, requête `for_ai`, texte dans `Reply::file`, ne change rien), avec les traductions que l'interface lui envoie déjà (`Request::Texts`), comme le dossier imprimé et l'export Trikker. Les phrases sont des clés `ai.*` de `ui/src/lib/i18n.ts`, en français et en néerlandais.

**Chaque élément porte un numéro stable** entre crochets (`[#142]`), son identifiant dans le document. Les repères (A1, B3…) changent quand on déplace un circuit ; le numéro, jamais.

**Le plan est approché.** Une pièce n'est qu'un nom posé sur le plan (`Room`), sans contour : un symbole est rattaché au nom de pièce le plus proche sur son niveau. L'export le dit (« près de »).

**Format de la réponse**, fixé dès le lot 1 puisque les consignes l'annoncent :

````text
```unifil
{"unifil": 1, "changes": [
  {"why": "Une phrase pour l'utilisateur.",
   "before": {"amps": 16},
   "command": {"type": "set_breaker", "circuit": 12, "amps": 20}}
]}
```
````

- `command` est une commande du cœur (`Command`, sérialisation JSON telle quelle), prise dans une **liste fermée** qui ne touche que l'unifilaire : différentiels (ajouter, régler, renommer, retirer), circuits (ajouter, renommer, régler disjoncteur, courbe, pouvoir de coupure, section, câble, pose, tube, triphasé ; déplacer, retirer), dérivations et éléments (ajouter, déplacer, retirer, quantité, prises par boîte, options de prise, type de commande, intermédiaires, note, appareil de tableau, boutons-poussoirs). Aucune commande du plan, du cartouche ni de l'arrivée.
- `before` recopie la valeur actuelle de ce qui change, lue dans l'export.
- Une commande qui crée quelque chose peut porter `"ref": "n1"` ; une commande suivante de la même réponse désigne le nouvel élément par `"n1"` à la place d'un numéro.
- `why` est affiché comme du texte, jamais comme du HTML.

**Application (lot 2).** Un changement est écarté, avec sa raison, s'il vise un élément disparu, si sa valeur de départ n'est plus celle de `before`, si sa commande est hors liste ou illisible, s'il désigne par `ref` un élément qui n'a pas été créé, s'il ne changerait rien, ou si le cœur la refuse. Les autres s'appliquent. Un point ajouté arrive « à placer » sur le plan. La vérification se relance.

- Deux requêtes du cœur : `read_ai { text }` dit ce que ferait chaque changement, sans rien changer ; `apply_ai { text, accepted }` applique dans l'ordre ceux dont le numéro est coché, sur une copie, et la garde comme **une seule étape** d'annulation (aucune étape si rien n'a changé). Chacune rend dans `Reply::ai` la liste des changements (`ai::Proposal` : explication, phrase traduite « Circuit B « Four » : disjoncteur 20 A → 16 A », état, erreur du cœur).
- Le bloc se trouve après « ```unifil », sinon après « ```json », sinon entre la première et la dernière accolade : on peut coller toute la réponse de l'IA. Texte de 512 Kio et 200 changements au plus ; un texte sans bloc lisible est refusé en entier (`ai_answer_unreadable`), un format plus récent aussi (`ai_answer_too_new`).
- La valeur de départ se compare au champ de l'élément visé (`amps` au disjoncteur, `on` à l'option nommée…), en acceptant 16 comme « 16 » ; un champ qu'on ne sait pas lire (une position) n'est pas comparé.
- L'explication de l'IA est réduite à une ligne de 300 caractères sans caractère de contrôle, et affichée comme texte.
- **Effet sur la vérification** (demande du porteur du 13 décembre 2026) : chaque changement porte les problèmes qu'il crée et ceux qu'il corrige (`Proposal::effects`), mesurés après les changements qui le précèdent. Un problème est le même tant que sa règle et son circuit ou différentiel le sont. Un changement qui crée une **erreur** de la vérification n'est pas coché d'office, et le panneau le dit ; l'utilisateur peut le cocher quand même.
- **Trois étapes et un but** (demande du porteur du 13 décembre 2026) : le panneau numérote « Que voulez-vous savoir ? », « Demandez à votre IA », « Collez sa réponse ». Avant de copier, l'utilisateur choisit un but parmi une liste fermée (`ai::GOALS` : relecture générale par défaut, préparer le contrôle, simplifier, ajouter des points ou des circuits) et peut écrire sa propre question (1 000 caractères, caractères de contrôle retirés). `for_ai` porte `goal` et `question` ; un but inconnu vaut le premier. Le texte les place sous « Ce que j'attends de toi », avant les consignes et le format de réponse, qui restent la dernière chose que lit l'IA. La question part telle quelle : le panneau rappelle de n'y mettre ni nom ni adresse.
- **Relance** : quand la réponse collée n'a pas de bloc lisible (`ai_answer_unreadable`), ou n'a aucun changement, le panneau propose « Copier la relance », un court texte de l'interface (`ai.nudge`) qui redemande les changements dans le bloc attendu, à envoyer dans la même conversation.
- **Relecture rangée** (demande du porteur du 13 décembre 2026) : chaque changement porte le circuit qu'il touche, ou le différentiel ou tableau quand il ne touche aucun circuit (`Proposal::group`, en mots) ; le panneau les range sous ce titre, dans l'ordre de première apparition, et met à la fin « Autres changements » (ce qui ne désigne aucun élément connu, ou n'a pas pu être lu). L'ordre d'application reste celui de la réponse. « Tout cocher / Tout décocher » agit sur tous les changements prêts, y compris ceux qui créent une erreur : c'est alors le choix de l'utilisateur. Un changement écarté parce qu'il est illisible, non autorisé, refusé par le cœur ou sans son `ref` montre la commande écrite par l'IA (`Proposal::kind`, 40 caractères, affichée comme texte), pour la lui signaler.
- **Voir sur le schéma** : chaque changement porte l'élément qu'il touche, ou celui qu'il crée (`Proposal::target`) ; un clic sur sa phrase le choisit sur le schéma, qui le montre à gauche du panneau.

**Révision du 25 décembre 2026** (maquette du lot 1 retenue par le porteur) : l'assistant, masqué depuis le 15 décembre 2026, revient comme second onglet du panneau « Vérification ». Il passe à deux étapes, la question et la réponse. La liste de quatre buts disparaît de l'écran : la question proposée d'office correspond au but « préparer le contrôle », et une question écrite part avec la relecture générale. `ai::GOALS` garde ses quatre buts. « Demander à mon IA », sur un constat, remplit la question avec la lettre du circuit et le texte du constat, sans nom de circuit. Changer de projet efface la question et la réponse.

## Alternatives écartées

- **Envoyer le fichier `.unifil`** : données personnelles, long, codé, et une seule erreur de l'IA le fait refuser en bloc.
- **L'IA renvoie le projet entier modifié** : on ne voit pas ce qu'elle a changé, elle peut perdre des éléments sans le dire.
- **Conseils en texte seulement** : rien à rapporter dans Unifil, alors que le porteur veut « éditer facilement ».
- **L'IA modifie aussi le plan** : elle raisonne mal sur des coordonnées (prises au milieu d'une pièce, dans un mur). Le plan est lu, pas modifié ; à revoir si ses conseils sur le plan s'avèrent bons.
- **Refuser toute la réponse si le projet a changé depuis l'export** : une simple retouche ferait perdre la réponse. On compare la valeur de départ de chaque changement.
- **Repères (A1) comme références** : ils changent dès qu'un circuit bouge.
- **Export écrit par l'interface** : le cœur calcule déjà repères, constats et plan, et la lecture de la réponse (lot 2) vit dans le cœur ; les deux sens restent au même endroit et se testent ensemble.
- **Assistant intégré dès maintenant** : réseau et coût non décidés.

## Vérification

Lot 1, vérifié en local le 13 décembre 2026 sous macOS :

- `pnpm test` (`ai::tests`, 264 tests au total) : le projet de démonstration, cartouche rempli de valeurs repérables, n'en laisse passer aucune ; chaque circuit, différentiel et point apparaît avec son repère et son numéro ; les traductions remplissent le texte et chaque constat cite son article ; chaque commande de la liste fermée existe dans le cœur ; la requête rend deux fois le même texte et ne change rien au document.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all -- --check`, `pnpm check:ui`, `cargo build -p unifil-desktop`.
- `pnpm build:web` : module WebAssembly de 594 Ko compressé, pour un budget de 1,5 Mo.
- À l'écran, version web construite, projet de démonstration : le bouton « Assistant IA » s'ouvre à côté de la vérification ; le texte fait 25,7 Ko (environ 7 000 mots-unités pour une IA), niveaux, pièces et options lisibles, sans erreur dans la console. Le navigateur intégré à l'outil de développement refuse le presse-papiers : le texte de secours, sélectionné, s'affiche comme prévu.

Lot 2, vérifié en local le 13 décembre 2026 sous macOS :

- `pnpm test` (`ai::tests`, 269 tests au total) : une réponse lue ne change rien, puis appliquée en une étape qu'un seul « Annuler » défait exactement ; une valeur changée depuis et un élément disparu sont écartés et les autres s'appliquent ; commande hors liste, valeur refusée par le cœur (17 A), champ manquant, changement sans effet ; renvois `n1` et `n2` en chaîne, et écartés quand leur création n'est pas cochée ; points ajoutés à placer ; texte sans bloc, JSON abîmé, format 2 refusés ; JSON collé sans balises lu.
- `cargo clippy`, `cargo fmt`, `pnpm check:ui`, `pnpm build:web` (module de 609 Ko compressé), `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`, `pnpm e2e`.
- À l'écran, version web construite, projet de démonstration : réponse collée avec quatre changements, deux cochés d'office, la valeur changée et la commande hors liste grisées avec leur raison, le HTML de l'explication affiché comme texte ; « Appliquer 2 changement(s) », puis un « Annuler » ramène « Aucun problème détecté ».

Effet sur la vérification et panneau à droite, vérifiés en local le 13 décembre 2026 sous macOS : `pnpm test` (270 tests, dont `each_change_says_what_it_brings_to_the_verification_and_what_it_acts_on` : 32 A sur 2,5 mm² crée une erreur citée avec son article, le retour à 20 A la corrige, le circuit visé et le circuit créé sont nommés, la lecture ne change rien) ; `cargo clippy`, `cargo fmt`, `pnpm check:ui`, `pnpm build:web`, `cargo build -p unifil-desktop`, `pnpm e2e`. À l'écran, version web construite, projet de démonstration : panneau à droite ; le changement qui met 32 A sur le chauffe-eau montre l'erreur et l'article, n'est pas coché, « Appliquer 1 changement(s) » ; un clic sur sa phrase choisit le circuit C et le recadre ; un clic sur le schéma pendant la relecture choisit l'élément sans fermer le panneau ; un clic ailleurs le ferme.

But, question et relance, vérifiés en local le 13 décembre 2026 sous macOS : `pnpm test` (271 tests, dont `the_goal_and_the_question_go_after_the_instructions_heading` : but par défaut, but inconnu ignoré, question nettoyée et tronquée, placée avant le format de réponse) ; `cargo clippy`, `cargo fmt`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`. À l'écran, version web construite avant la dernière retouche du panneau : le but « Préparer le contrôle » et la question tapée se retrouvent dans le texte ; une réponse sans bloc affiche la relance, et son texte s'affiche sélectionné quand le presse-papiers refuse. Après la dernière retouche (le message d'erreur masqué quand la relance s'affiche) : `pnpm check:ui` et `pnpm build:web` passent, une fois renommé en `ShowFamily` le type du filtre par famille de `Plan.svelte`, qui portait le même nom que les familles du rail ; à l'écran, une réponse sans bloc montre la relance seule. `pnpm e2e` passe, une fois le parcours adapté au cadre de feuille du plan affiché par défaut (il vérifie le cadre, le masque par le bouton d'échelle puis le remontre).

Relecture rangée, vérifiée en local le 13 décembre 2026 sous macOS : `pnpm test` (274 tests, dont `each_change_is_grouped_under_its_circuit`) ; `cargo clippy`, `cargo fmt`, `pnpm check:ui`, `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`, `pnpm e2e`. À l'écran, projet de démonstration, une réponse de cinq changements : trois groupes (circuit B, circuit C, différentiel « RDC ») puis « Autres changements » avec « set_section » (illisible) et « delete_everything » (non autorisé) nommés ; « Tout cocher » coche les trois changements prêts, y compris celui qui crée une erreur, et devient « Tout décocher ».

Non vérifié : la copie dans le presse-papiers dans un navigateur ordinaire et dans l'application desktop (WebView de macOS, Windows, Linux) ; la qualité des réponses d'une IA réelle à ce texte, et qu'elle respecte le format ; le néerlandais à l'écran ; le lot 2 sur desktop à l'écran.

## Conséquences

- Le cœur écrit un deuxième texte à partir des traductions de l'interface, après le dossier imprimé : `crates/AGENTS.md` le mentionne.
- Une commande ajoutée à la liste fermée devient proposable par une IA : elle doit refuser seule toute valeur invalide, comme toute commande.
- Le format de réponse est un contrat avec des textes produits hors d'Unifil : il porte un numéro (`"unifil": 1`), et un changement de forme l'incrémente.
- Ouvert : l'assistant intégré (clé de l'utilisateur, modèle local ou connecteur MCP), qui reprendrait ces deux briques ; l'allemand, quand l'interface l'aura.
