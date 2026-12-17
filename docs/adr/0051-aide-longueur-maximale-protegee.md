# ADR 0051 — Une aide de calcul de la longueur maximale protégée, à l'écran seulement

- Date : 17 décembre 2026.
- Statut : décidé et réalisé (lot 1) ; vérifié à l'écran dans la version web le 17 décembre 2026.
- Remplace : dans l'[ADR 0011](0011-cable-et-protection.md), « la longueur maximale et le court-circuit minimal ne sont pas codés », pour la seule longueur maximale, et seulement comme aide.
- Complète : [ADR 0011](0011-cable-et-protection.md), `docs/01-domaine-rgie.md` (lecture du 17 décembre 2026 de 5.3.5.5 h, 5.2.5, 4.4.2 et 6.4), `docs/00-vision.md`.

## Contexte

Le site disait « Aucun calcul : ni chute de tension, ni court-circuit ». Le porteur a demandé, le 17 décembre 2026, si on pouvait l'inclure.

Ce que dit le Livre 1 (version 07, relu par l'agent `expert-rgie` le 17 décembre 2026) :

- La chute de tension doit être limitée « aux valeurs décrites dans les règles de l'art » (5.2.5, p. 138) : aucun pourcentage dans le texte.
- Le courant de court-circuit minimal au bout d'un circuit doit atteindre `Ia` ; il se calcule par une méthode des règles de l'art ou par la formule `I = 0,8·U / (ρ·L/S)` (5.3.5.5 h, p. 171-173). Le texte ne donne ni la valeur de `ρ` (seulement « 1,5 fois la résistance à 20 °C »), ni celle de `Ia`, et « longueur développée » ne dit pas si `L` compte l'aller seul ou l'aller et le retour (même ambiguïté en néerlandais).
- Le schéma d'une installation domestique ne porte ni longueur ni calcul (3.1.2.2 a, p. 64). Le contrôle se fait hors tension, avec deux mesures seulement (6.4.1, 6.4.5) ; le rapport ne cite ni chute de tension ni court-circuit.

Réponses du porteur, le 17 décembre 2026 : une aide de calcul plutôt qu'une règle de validation ; la longueur maximale protégée d'abord ; à l'écran seulement.

## Décision

- Le cœur calcule, pour chaque circuit dont le câble porte du courant, la longueur de câble au-delà de laquelle son disjoncteur ne déclencherait probablement plus assez vite sur un court-circuit au bout (`calc::protected_length`). La vue la porte (`View.protected`), recalculée à chaque fois, jamais enregistrée : le format du fichier ne change pas.
- Formule de 5.3.5.5 h, hypothèses fixes, **toutes affichées** sous « Comment c'est calculé » :
  - `U` = 230 V (entre phase et neutre, ou entre phases en 3 x 230 V) ;
  - `ρ` = 0,027 Ω·mm²/m, 1,5 fois le cuivre à 20 °C, comme le demande le texte (les guides utilisent souvent 0,0225, soit environ 20 % de longueur en plus) ;
  - `L` = aller et retour, soit deux fois la longueur du câble (choix prudent, le texte ne tranche pas) ;
  - `Ia` = haut de la plage de déclenchement instantané de la courbe (EN 60898-1) : 5, 10 ou 20 fois le calibre pour B, C ou D.
- La fiche du circuit montre la valeur estimée sous la longueur. Si une longueur est saisie et la dépasse, la fiche le dit (« probablement trop long »), avec un liseré d'avertissement, sans rouge ni coche verte.
- **Ce n'est pas une règle** : aucun `Finding`, rien dans la barre d'état ni dans la vérification, rien dans `rules::REFERENCE`. Rien n'est imprimé dans le dossier ni écrit dans le PDF.
- Les câbles de données (UTP, KNX, RF) n'ont pas d'aide. Le câble propre d'un point (`Segment`) n'est pas compté au lot 1, et la fiche le dit.

## Conséquences

- Le texte du site ne dit plus « aucun calcul » : il dit ce que fait l'aide, et qu'il n'y a ni chute de tension ni court-circuit à l'arrivée.
- Une valeur estimée peut se tromper dans les deux sens : la longueur est tapée à la main, et `Ia` dépend de l'appareil réellement posé. Le libellé « estimé » et le renvoi à l'organisme agréé sont obligatoires.
- Plus tard, s'ils sont demandés : la chute de tension au calibre (avec 3 % / 5 % présentés comme valeurs d'usage de l'IEC 60364-5-52, jamais comme limite du RGIE), le câble propre d'un point, le courant de court-circuit à l'arrivée (valeur à demander au gestionnaire de réseau).
- À vérifier auprès d'un organisme agréé ou de Volta : le sens de « longueur développée », la valeur de `ρ` attendue, la pratique sur 5.3.5.5 h.

## Alternatives écartées

- Une règle de validation (« à corriger ») : aucun seuil n'est fixé par le Livre 1 ; elle irait contre la règle « aucune règle RGIE sans référence » et laisserait croire à une vérification de conformité.
- Une note de calcul dans le dossier : non exigée en domestique, et une valeur fausse imprimée deviendrait un écart lors du contrôle « conformément aux schémas » (6.4.6.4 b.4).
- Le calcul dans l'interface : la vue porte les données dérivées, l'interface n'en calcule aucune (`crates/AGENTS.md`).
