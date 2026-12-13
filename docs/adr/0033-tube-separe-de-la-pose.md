# ADR 0033 — Le tube est une case à part, à côté de la pose du câble

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : la décision « "Dans un conduit" : déjà porté par le mode de pose (C4, C8) ; pas de champ séparé » de `docs/01-domaine-rgie.md`.
- Complète : [ADR 0011](0011-cable-et-protection.md), [ADR 0029](0029-export-trikker.md), [ADR 0030](0030-import-trikker.md).

## Contexte

Jusqu'au format 20, le tube était une sorte de pose : « Tube encastré » (C8) et « Dans un tube » (C4), à côté de « Encastré », « Apparent », « Aérien » et « Enterré ». On ne pouvait donc pas dire « apparent sous tube » ni « enterré sous tube ». L'utilisateur l'a demandé le 13 décembre 2026. Trikker sépare déjà les deux réglages (`Plaatsing` et `InBuis`) ; à l'import, un câble enterré sous tube perdait son tube.

## Décision

- Chaque câble porte `in_conduit` (format 21) : le câble d'un circuit, le tronçon vers un point, le câble compteur → tableau et le câble de la rue. Écrit dans le fichier seulement quand il est vrai.
- Les poses sont quatre : encastré (C6), apparent (C7), aérien (C3), enterré (C2). Un câble aérien n'est jamais dans un tube : choisir « Aérien » décoche le tube et retire son matériau, et la case est grisée.
- Commande `SetInConduit { circuit, on }` ; décocher retire le matériau (`SetConduit`), qui n'est accepté que sur un câble dans un tube. Tronçon, arrivée et rue passent par `SetSegment` et `SetSupply`, validés par `catalog::laying_ok`.
- Dessin (`catalog::laying_marks`) : encastré + tube garde C8 ; apparent ou enterré + tube : les marques de la pose et le cercle de C4, du côté des marques. Ces deux combinaisons ne sont pas dans le tableau 2.23 : elles passent en légende (3.1.2.1 a).
- Un fichier de format 20 s'ouvre sans perte (`migrate::to_21`) : « conduit_embedded » devient encastré + tube, « conduit » apparent + tube, le matériau reste. Un fichier qui se dit plus ancien et porte `in_conduit` est endommagé.
- La règle `wires_need_conduit` (fils VOB) lit `in_conduit`, quelle que soit la pose.
- Export Trikker : `Plaatsing` suit la pose, `InBuis="Ja"` suit le tube. Import : `InBuis` est repris sur toute pose.
- Retiré, ne pas réintroduire : les poses « conduit_embedded » et « conduit ».

## Alternatives écartées

- Ajouter des poses toutes faites (« Apparent sous tube », « Enterré sous tube ») : la liste grandit à chaque combinaison et l'import Trikker reste à traduire cas par cas.
- Dessiner seulement le cercle C4 pour toute pose sous tube : la pose exigée par 3.1.2.2 a ne se lirait plus.

## Vérification

`pnpm test` (234 tests, dont la reprise d'un fichier de format 20, l'aller-retour Trikker d'un câble enterré sous tube, le refus en aérien et la légende) ; `pnpm build:web` (vérification i18n FR / NL comprise) ; à l'écran sur la version web locale le 13 décembre 2026 (case, matériau, case grisée en aérien, marques sur l'unifilaire) ; `cargo build -p unifil-desktop` sur macOS. Windows et Linux non vérifiés.

## Conséquences

- `ui/src/lib/types.ts` : `in_conduit` sur `Circuit`, `Segment`, `Supply`, `StreetCable` ; `Laying.conduit` devient la marque de la pose dans un tube, ou `null`.
- La liste des circuits imprimée écrit « Encastré, dans un tube », « Apparent, dans un tube », « Enterré, dans un tube ».
- La vue « Liste des circuits » de l'étape Installation ne montre pas encore la case : elle se règle dans la fiche du circuit.
- Ouvert : le dessin des deux combinaisons est à relire par l'agent `expert-rgie`.
