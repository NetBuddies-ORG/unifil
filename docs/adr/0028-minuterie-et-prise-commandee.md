# ADR 0028 — La minuterie porte des boutons-poussoirs, une prise peut être commandée ; 2 x 230 V, 10 mA, tirette, taque et bain à remous

- Date : 30 novembre 2026.
- Statut : réalisé et vérifié en local (cœur, version web compilée), 30 novembre 2026. La fenêtre desktop n'a pas été vérifiée à l'écran.
- Remplace : dans l'[ADR 0025](0025-telerupteur-et-boutons-poussoirs.md), « La minuterie (E16) n'a pas de boutons » ; dans `docs/01-domaine-rgie.md`, la règle « une prise ferme le groupe » (décision du 20 novembre 2026) pour une prise marquée « commandée ».
- Complète : [ADR 0024](0024-interrupteurs-sur-le-fil.md) (dérivations et commandes), [ADR 0025](0025-telerupteur-et-boutons-poussoirs.md) (boutons du télérupteur), [ADR 0003](0003-fichier-unifil.md) (format 19 du fichier).

## Contexte

En dessinant le dossier d'une maison d'élève installateur (« Rue de Frameries », 30 novembre 2026), sept demandes de l'énoncé ne se dessinaient pas : un réseau 2 x 230 V, un interrupteur différentiel de 10 mA et 16 A pour un bain à remous, un éclairage de WC « commandé par un bouton-poussoir et une minuterie », des lampes de chevet à interrupteur à tirette, une prise extérieure « commandée par un interrupteur simple allumage bipolaire », un double va-et-vient (« sch 6+6 »), et deux appareils sans genre propre (taque de cuisson, bain à remous). L'utilisateur a tranché le 30 novembre 2026 sur proposition de l'agent `analyste`.

## Décision

- **Réseau 2 x 230 V** (`Network::Bi230`, clé `bi230`) : un quatrième choix, qui se comporte comme le 1 x 230 V (deux pôles, aucun circuit triphasé, câble à trois conducteurs) et s'écrit « 2 x 230 V » au cartouche et près du compteur. Le 1 x 230 V ne change pas.
- **Interrupteur différentiel** : sensibilités 10, 30, 100 et 300 mA ; calibres 16, 25, 40 et 63 A. Aucune règle nouvelle : un 10 mA compte comme « 30 mA au plus » (4.2.4.3 b), et un différentiel de tête sous 40 A reste signalé (5.3.5.3 a).
- **Minuterie à boutons-poussoirs** : comme le télérupteur, la minuterie porte un nombre de boutons (`Branch.buttons`), de **0 à 10**, 1 quand on la pose ; dessinés en parallèle au-dessus de la dérivation et placés un à un sur le plan au repère de ce qu'elle commande. 0 reste permis pour qu'un projet de format 18 s'ouvre tel quel. Un télérupteur garde de 1 à 10 boutons ; l'un remplaçant l'autre garde le nombre de boutons quand il l'accepte.
- **Prise commandée** (`Point.controlled`, option de prise `controlled`) : décochée par défaut. Cochée, la prise entre dans le groupe des commandes qui la précèdent sur la dérivation : l'interrupteur porte son repère et `switch_controls_nothing` disparaît. L'option ne change pas le dessin de la prise (`socket_flags`). Un appareil de tableau (télérupteur, minuterie) ne commande toujours que ce qu'un interrupteur commanderait sans l'option : ni prise, ni source.
- **Interrupteur à tirette** (`control_pull`, E11) : une commande qui se comporte comme l'interrupteur simple, dessinée E1 avec une barbe et une petite flèche vers le bas.
- **Taque de cuisson** (`hob`) : symbole G26 partagé avec la cuisinière (« Cuisinière, taque de cuisson »), appareil dédié (5.2.1.2). Le genre `cooker` s'appelle désormais « Cuisinière ».
- **Bain à remous** (`whirlpool`) : symbole G25 (appareil fixe), son nom écrit à côté comme le mot « spot » (`catalog::mention`) ; appareil utilisant l'eau, donc derrière 30 mA au plus (4.2.4.3 b). Aucune règle « 10 mA » : aucun article lu ne l'impose ; c'est une exigence de l'énoncé ou du fabricant.
- **Double va-et-vient** : pas d'élément propre. Il se dessine avec deux va-et-vient, chacun sur sa dérivation vers sa lampe, posés côte à côte sur le plan (décision proposée de `docs/01-domaine-rgie.md`). Un élément unique se décidera plus tard, après une séance `/grill-me`.
- **Format 19.** Un fichier de format 18 ou plus ancien s'ouvre sans changement : minuterie sans bouton, prise non commandée. Ce que seul le format 19 écrit (réseau `bi230`, différentiel 10 mA ou 16 A, nouveaux genres, `controlled`, boutons d'une minuterie) est une avarie dans un fichier qui se dit plus ancien (`migrate::to_19`).

## Alternatives écartées

- Garder la minuterie sans boutons et dessiner le WC avec un télérupteur : écarté par l'utilisateur, une minuterie se commande par boutons-poussoirs et l'énoncé le demande.
- Toute prise après un interrupteur devient commandée : changerait les repères et les avertissements d'anciens projets sans geste de l'utilisateur.
- Garder la prise à interrupteur incorporé (F7) : ne correspond pas au montage demandé.
- Renommer le 1 x 230 V en 2 x 230 V : les anciens dossiers changeraient de texte sans prévenir.
- Minuterie de 1 à 10 boutons avec conversion des anciens projets : ajouterait des symboles à placer dans des projets existants.

## Vérification

- `pnpm test` : tests `the_2x230_network_behaves_as_single_phase_and_is_written_as_such`, `a_10ma_16a_residual_current_device_is_accepted_below_the_head_only`, `a_pull_cord_switch_switches_like_a_switch_and_a_hob_stays_alone`, `a_socket_is_switched_by_the_switch_before_it_only_when_marked`, `a_format_18_file_opens_as_it_was_and_cannot_hold_what_only_format_19_writes`, et les tests du télérupteur adaptés à la minuterie.
- `pnpm build:web` et `cargo build -p unifil-desktop` sous macOS, 30 novembre 2026.
- Non vérifié : Windows et Linux, la fenêtre desktop à l'écran, la traduction allemande (absente du dépôt).

## Conséquences

- `ui/src/lib/types.ts` : réseau `bi230`, option `controlled`, boutons de la minuterie.
- Textes FR et NL ajoutés ; le cœur reste sans texte.
- Questions ouvertes pour `expert-rgie` : existence commerciale d'un interrupteur différentiel 16 A ; règles éventuelles du bain à remous (volumes, différentiel propre) ; repère d'une prise commandée sur le plan.
