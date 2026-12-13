# ADR 0037 — Licence du code source original

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : ADR 0027 (gratuité sans offre commerciale).

## Contexte

Le dépôt se déclarait `UNLICENSED` alors que le projet est gratuit. Cette valeur n'accordait aucun droit de réutilisation et ne répondait pas à la question ouverte n° 3 de `docs/05-roadmap.md`. La gratuité décidée par l'ADR 0027 concerne le modèle économique, pas la licence du code.

Un inventaire des licences de Cargo et pnpm a confirmé que les dépendances gardent leurs propres licences : `ts-rs` est MIT, Inter est sous SIL OFL 1.1, et des outils/transitives portent notamment MPL-2.0 ou plusieurs options de licence. Cet inventaire n'est pas un avis juridique ni un audit exhaustif de chaque binaire distribué.

Les images de figures et de symboles officiels conservées dans `docs/reference/rgie-livre1-v07/` sont des documents de référence du SPF Économie ; leur présence dans le dépôt ne les place pas sous la licence du code.

## Décision

- Le code source original d'Unifil est offert au choix sous MIT ou Apache-2.0 (`MIT OR Apache-2.0`). `LICENSE-MIT` et `LICENSE-APACHE` en donnent le texte ; les manifestes Cargo et npm déclarent le même identifiant SPDX.
- Cette licence ne relicencie ni les dépendances, ni la police Inter, ni les documents officiels de `docs/reference/`. Le build qui embarque Inter fournit aussi son avis OFL dans `ui/public/Inter-OFL.txt`, copié dans `ui/dist`.
- La mention « gratuit » ne signifie pas « sans licence » et ne crée aucune offre commerciale ou licence payante.
- Avant d'intégrer des contributions externes, leur auteur doit accepter explicitement la double licence ; aucune politique de contribution ni CLA n'est encore définie.

## Alternatives écartées

- Code laissé `UNLICENSED` : rend la réutilisation et la distribution juridiquement incertaines.
- MIT seule : ne fournit pas l'octroi explicite de brevet d'Apache-2.0.
- Apache-2.0 seule : la double licence offre le même cadre de brevets tout en restant simple à consommer depuis Rust et JavaScript.
- Appliquer la licence du code à tout le dépôt, y compris les ressources officielles et les dépendances : Unifil ne détient pas leurs droits.

## Vérification

- `cargo metadata --format-version 1 --locked` et l'inventaire `pnpm licenses list` ont été consultés localement pour les licences déclarées ; ils ne remplacent pas une revue juridique ni la vérification des avis de chaque installeur publié.
- `ui/public/Inter-OFL.txt` reprend l'avis et le texte de la licence fournis avec `@fontsource-variable/inter` 5.3.0 ; `pnpm build:web` doit confirmer sa copie dans `ui/dist`.
- État local uniquement : aucun commit, tag ou binaire n'est publié par cette décision.

## Conséquences

- Les manifestes de la racine Cargo, du paquet npm et de `ui` restent alignés sur `MIT OR Apache-2.0`.
- Les agents distinguent la licence commerciale inexistante de la licence ouverte du code et ne modifient pas la licence des figures officielles (`AGENTS.md`, `crates/AGENTS.md`).
- Les dépendances et la police doivent conserver leurs notices propres dans les distributions ; toute nouvelle dépendance doit justifier sa licence, son poids et sa maintenance.
- Le périmètre exact des autres contenus du dépôt et la procédure d'acceptation des contributions externes restent à préciser avant une contribution tierce.