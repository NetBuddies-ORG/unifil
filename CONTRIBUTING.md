# Contribuer à Unifil

Merci de votre intérêt. Unifil est gratuit pour tous et sous double licence MIT ou Apache-2.0 : en proposant une contribution, vous acceptez qu'elle soit publiée sous ces deux licences.

## Avant de commencer

- Lisez [AGENTS.md](AGENTS.md) : les règles du dépôt, les commandes et le guide de chaque zone. Il vaut pour les personnes comme pour les assistants.
- Pour un changement plus gros qu'une correction, ouvrez d'abord une issue : on se met d'accord sur le besoin avant le code.
- Une faille de sécurité ne passe jamais par une issue publique : voir [SECURITY.md](SECURITY.md).

## Signaler un problème ou proposer une règle

Utilisez les modèles d'issue :

- **Problème** : ce que vous avez fait, ce qui s'est passé, ce que vous attendiez, votre système et la version.
- **Règle RGIE** : l'article du Livre 1, ce qu'il dit, et ce qu'Unifil devrait signaler.

Joignez un fichier `.unifil` fait à partir du projet de démonstration. **N'envoyez jamais le projet d'un vrai client** : il contient des adresses et des noms.

## Règles qui ne se discutent pas

Elles sont détaillées dans [AGENTS.md](AGENTS.md) ; en bref :

1. Un point existe une seule fois : le schéma et le plan n'en sont que deux vues.
2. Toute modification du document passe par une commande du cœur Rust (annulable, testée).
3. Aucune règle RGIE sans son article et son statut `vérifié` ou `à vérifier` dans `docs/01-domaine-rgie.md`. Une règle proposée sans l'avoir relue dans le texte officiel entre en `à vérifier`.
4. Hors ligne d'abord : aucune fonction ne dépend du réseau, aucune mesure d'audience.
5. Aucun texte d'interface en dur : tout passe par l'i18n (FR, NL, DE).
6. Chaque dépendance ajoutée se justifie : poids, licence, maintenance.
7. Les deux cibles, desktop et web, compilent.

On s'inspire des fonctions des autres logiciels, jamais de leur forme : ne copiez ni leur interface ni leurs dessins.

## Proposer un changement

1. Créez une branche depuis `main`.
2. Faites le changement le plus petit possible, avec un test, ou écrivez pourquoi il n'y en a pas.
3. Vérifiez depuis la racine :

   ```bash
   pnpm test
   pnpm check:ui
   cargo fmt --all -- --check
   cargo clippy -p core-model --all-targets -- -D warnings
   ```

   Pour un changement visible, vérifiez-le aussi à l'écran (`pnpm dev:web`).
4. Ouvrez une pull request vers `main`. La CI doit être verte. Ce qui n'a pas pu être vérifié, par exemple un autre système, s'écrit dans la description.

Langue : la documentation et l'interface en français ; le code, les identifiants et les messages de commit en anglais, à l'impératif (« Add circuit listing to the dossier »).

## Ce qui n'est pas accepté

- Un formulaire, un compte, une synchronisation ou un envoi de données sans décision préalable (ADR dans `docs/adr/`).
- Une promesse de conformité : Unifil aide à préparer le dossier, seul l'organisme agréé juge l'installation.
- Une modification des garde-fous (`.claude/`, `.github/workflows/`) sans accord explicite d'un mainteneur.
