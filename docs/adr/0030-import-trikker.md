# ADR 0030 — Unifil ouvre un fichier de Trikker (`.trik`) comme un nouveau projet, en approchant et en signalant

- Date : 13 décembre 2026.
- Statut : lots 0, 1 et 2 réalisés et vérifiés en local, 13 décembre 2026 (cœur, version web compilée et essayée à l'écran, desktop compilé). Les fonds de plan et les images du fichier ne sont pas repris. L'ouverture sur desktop n'a pas été essayée à l'écran.
- Remplace : la règle « Sens unique » de l'[ADR 0029](0029-export-trikker.md), pour la lecture seulement.
- Complète : [ADR 0029](0029-export-trikker.md) (table de correspondance partagée), [ADR 0003](0003-fichier-unifil.md) (validation d'un document venu de l'extérieur), [ADR 0010](0010-tableaux.md), [ADR 0011](0011-cable-et-protection.md), [ADR 0024](0024-interrupteurs-sur-le-fil.md), [ADR 0025](0025-telerupteur-et-boutons-poussoirs.md), [ADR 0028](0028-minuterie-et-prise-commandee.md).

## Contexte

Le porteur veut reprendre dans Unifil des dossiers déjà faits avec Trikker au lieu de les redessiner. Le 13 décembre 2026, il a fourni un deuxième fichier (Trikker 2.0.2.0, 234 Ko) : un arbre électrique complet (compteur, différentiel, 5 sous-tableaux, 34 disjoncteurs, 32 câbles, 60 prises, 32 points lumineux) et un plan de deux niveaux (224 symboles posés, 9 images). Il montre une vingtaine de valeurs jamais vues jusque-là : radiateur (`Verwarmingstoestel`), `Boiler`, `Motor`, `Transformator`, permutateur (`Schakelaar Type="Kruis"`), `Dimmer`, `Trekschakelaar`, télérupteur (`Relais Type="Impulsschakelaar"`), interrupteur horaire (`Tijdschakelaar`), lampe de signalisation, luminaire semi-étanche, `MateriaalKarakteristiek="ICTA"`, section écrite tantôt « 2,5 », tantôt « 2.5 ».

L'accord du 30 novembre 2026 portait sur l'écriture du format. Un concurrent (Condui, `docs/00-vision.md`) lit déjà les fichiers de Trikker.

## Décision

Choix du porteur, 13 décembre 2026, qui a validé les cinq réponses proposées par l'analyse :

- **Risque juridique assumé aussi pour la lecture**, pour l'interopérabilité, comme pour l'export. Aucun avis juridique demandé. Unifil ne reprend ni le nom, ni l'interface, ni les dessins de Trikker ; le libellé du bouton nomme Trikker pour dire quel fichier il ouvre.
- **Approcher et signaler.** Un élément sans équivalent exact devient l'élément connu le plus proche, avec une note sur l'élément quand il le faut, et entre dans une liste « À vérifier » affichée après l'ouverture (clé `trikker_import.<code>` et repères concernés). Rien ne disparaît sans être signalé. Un fichier n'est refusé que s'il n'est pas un fichier de Trikker lisible.
- **Toujours un nouveau projet.** Le projet ouvert n'est jamais remplacé. Desktop : un nouveau fichier `.unifil`, comme « Commencer un nouveau projet ». Web : même condition que « Commencer un nouveau projet » (projet du navigateur téléchargé ou vide).
- **Par lots.**
  - Lot 0 : les valeurs vues dans ce fichier entrent dans l'export (`trikker.rs`) et dans `docs/08-export-trikker.md`, statut « vu ».
  - Lot 1 : l'en-tête (client, installateur, organisme, adresses), l'arrivée, le compteur, les différentiels, les tableaux et sous-tableaux, les disjoncteurs, les câbles, les dérivations, les commandes et les points. Tous les points arrivent « à placer » sur le plan.
  - Lot 2 : le plan de position (murs, ouvertures, escaliers, meubles, noms de pièces, fonds de plan, symboles placés).
- **Le cœur lit le fichier.** Une seule requête reçoit le texte du fichier et rend un document, qui passe par `file::validate` comme tout document venu de l'extérieur. L'interface ne fait que transmettre le texte.
- **Lecteur XML écrit à la main**, sans dépendance nouvelle (règle 7, poids du module WebAssembly) : balises, attributs, les cinq entités standard et les références numériques. Un fichier qui porte un `DOCTYPE` ou une déclaration d'entité est refusé. Profondeur et taille bornées (OWASP A05).
- Unifil recalcule ses propres repères ; la numérotation de Trikker n'est pas reprise. Les nombres acceptent la virgule comme le point. Ce qui dépasse les limites d'Unifil (8 éléments par dérivation, niveaux de différentiels) est réparti ou ramené, et signalé, sans refuser le fichier. Depuis le 15 décembre 2026, trois niveaux de différentiels sont gardés ; seul un quatrième est rangé à côté du troisième ([ADR 0045](0045-trois-niveaux-de-differentiels.md)).
- Ne sont pas lus : `Taal`, `SymbolenInMateriaallijst`, les versions de Trikker jamais vues (le fichier s'ouvre si sa forme est connue, et l'écart de version est signalé).

## Alternatives écartées

- Demander d'abord un avis juridique, ou garder l'import pour un usage personnel : écarté par le porteur.
- Laisser de côté ou refuser ce qui n'a pas d'équivalent : l'utilisateur perdrait des éléments sans le savoir, ou n'obtiendrait rien.
- Tout d'un coup, plan compris : le sens des rotations et des portes reste déduit (ADR 0029) ; le schéma est ce qui coûte le plus à redessiner.
- Remplacer le projet ouvert : un import approché ne doit jamais écraser un travail.
- Une bibliothèque XML (`quick-xml`, `roxmltree`) : possible si une mesure montre qu'elle coûte peu, après justification ; un sous-ensemble écrit à la main suffit au format vu et ferme les attaques par entités.

## Vérification

Fait le 13 décembre 2026 sous macOS :

- `pnpm test` : un `.trik` réécrit à la main sur le modèle de l'exemple (sans aucune donnée du fichier d'origine) donne un document qui passe `file::validate`, avec les nombres attendus de tableaux, circuits et points ; aller-retour export puis import ; refus d'un fichier qui n'est pas du XML de Trikker, avec `DOCTYPE`, tronqué ou trop grand, sans toucher au projet ouvert ; « 2,5 » et « 2.5 » donnent la même section ; chaque approximation a sa clé dans le rapport.
- `pnpm build:web`, `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`.
- `pnpm test` (`trikker_read::tests`, `engine::tests::a_trikker_file_opens_as_a_new_unsaved_project_with_its_report`) : 227 tests passent.
- Le fichier fourni par le porteur (hors dépôt) s'importe en 9 ms : 30 circuits, 155 éléments, 5 différentiels (le 10 mA du troisième niveau ramené sous la tête et signalé ; gardé sous le 30 mA depuis l'[ADR 0045](0045-trois-niveaux-de-differentiels.md)).
- `pnpm build:web` (module compressé 533 Ko pour un budget de 1,5 Mo), `cargo build -p unifil-desktop`, `cargo test -p unifil-desktop`.
- À l'écran, version web construite : « Ouvrir un fichier Trikker… » sur l'accueil, le fichier d'essai s'ouvre en nouveau projet gardé par le navigateur, la liste « À vérifier » s'affiche et se ferme. Textes en FR et NL (l'interface n'a pas encore d'allemand).
- Lot 2 : `trikker_read::tests::the_plan_of_a_trikker_file_is_read_into_levels`, `a_plan_written_for_trikker_reads_back` (aller-retour du plan, qui a montré que l'export n'écrivait qu'un symbole par luminaire de plusieurs lampes : corrigé), `a_plan_drawn_left_of_zero_is_moved_onto_the_plan`. Le fichier du porteur s'importe en 27 ms avec son plan : 2 niveaux, 35 murs, 28 ouvertures, 11 noms de pièces, 9 meubles, 11 zones, 181 symboles posés ; restent à placer les 12 points que Trikker ne posait pas non plus.
- **Non vérifié** : l'ouverture sur desktop à l'écran ; Windows et Linux ; le rendu de Trikker pour le sens des portes, des escaliers et des meubles.

## Conséquences

- `docs/08-export-trikker.md` sert aux deux sens : une correspondance lue doit avoir été vue dans un fichier de Trikker.
- Un fichier d'exemple d'utilisateur n'entre jamais tel quel dans le dépôt (données personnelles) : les tests utilisent un fichier réécrit à la main. Seule exception, le projet de démonstration du web, converti et au cadre fictif ([ADR 0036](0036-projet-de-demonstration.md)).
- Réalisation : `crates/core-model/src/trikker_read.rs` (lecteur XML et construction par les commandes), `Request::OpenTrikker`, `CoreError::NotATrikkerFile` ; desktop `open_trikker` (nouveau fichier `.unifil` dans le dossier par défaut, nommé comme le fichier Trikker) ; web `openTrikker` ; bouton de l'accueil et liste « À vérifier » (`trikkerImport.<code>`).
- Un sous-tableau n'a pas de nom dans le fichier : il s'appelle TD2, TD3… et c'est signalé.
- Plan (lot 2) : `crates/core-model/src/trikker_plan.rs`, règles de lecture dans `docs/08-export-trikker.md`. Les murs extérieurs sont devinés (Trikker n'écrit pas d'épaisseur) ; les images (`Figuur`) deviennent des meubles d'après le nom de leur fichier, jamais des images : un PNG ne s'imprime pas dans le dossier, et aucune image du fichier n'entre dans le projet.
- Questions ouvertes : boiler (G24) ou chauffe-eau (G23) ; `HalfWaterdicht` d'une prise ou d'un luminaire ; lampe de signalisation ; un luminaire alimenté derrière un autre ; boîte de dérivation `CompactSymbool` (à relire avec `expert-rgie`).
