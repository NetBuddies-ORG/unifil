# ADR 0032 — Un push vert sur main met la version web en ligne sur Cloudflare Pages

- Date : 13 décembre 2026.
- Statut : décidé ; workflow écrit, jamais exécuté à cette date.
- Remplace : la règle « la CI ne publie ni ne déploie rien » (`AGENTS.md`, « Validation » ; `deploy/README.md`, « Ce qui reste hors de ce guide »), pour la version web seulement.
- Complète : [ADR 0002](0002-cible-web.md) (cible web), [ADR 0006](0006-sans-reseau.md) (sans réseau).

## Contexte

Le 13 décembre 2026, la version web a été mise en ligne pour la première fois sur Cloudflare Pages, à la main (`deploy/cloudflare.sh`). Le même jour, le porteur a demandé qu'un push sur `main` la mette en ligne tout seul.

## Décision

- **Après la vérification verte du cœur et de la cible web.** Le job `deploy-web` de `.github/workflows/ci.yml` dépend du job « Core and web target » (tests et format du cœur, contrat TypeScript, build web, contrôle de l'interface, budgets du cœur, parcours web). Il ne tourne que pour un push sur `main`, jamais pour une pull request. Depuis le 14 décembre 2026, à la demande du porteur, il n'attend plus les trois cibles desktop : elles ne changent rien à la version web, et un job macOS resté sans machine bloquait la mise en ligne. Le lint Clippy, qui tourne dans le job desktop Linux, ne la retient donc plus non plus ; un échec desktop reste visible en rouge sur le commit.
- **La version vérifiée est celle qui part.** Le job « Core and web target » garde `ui/dist` (avec `deploy/cloudflare/_headers`) comme artefact ; `deploy-web` l'envoie tel quel, sans reconstruire.
- **Secrets dans l'environnement GitHub `production`**, limité à la branche `main` : `CLOUDFLARE_API_TOKEN` (permission Cloudflare Pages → Edit, rien d'autre) et `CLOUDFLARE_ACCOUNT_ID`. Seul `deploy-web` les lit. Sans eux, le job prévient et n'envoie rien.
- **Wrangler à une version fixée** (`wrangler@4.86.0`), sans action tierce. Deux mises en ligne ne se croisent pas (`concurrency: deploy-web`).
- **Seule la version web** part ainsi. Le site vitrine, les installeurs desktop et toute release restent des gestes du porteur.
- **Pour les agents** : pousser sur `main` revient à publier. Un agent ne pousse que sur demande explicite de l'utilisateur, et ne lance jamais Wrangler lui-même (`CLAUDE.md`, « Ni déploiement ni publication »).

## Alternatives écartées

- Relier le dépôt à Cloudflare (intégration Git) : les machines de Cloudflare n'ont ni Rust ni `wasm-pack`, et la version en ligne ne serait plus celle vérifiée par la CI.
- Un workflow séparé déclenché par la fin de la CI (`workflow_run`) : plus difficile à suivre, pour le même résultat.
- L'action `cloudflare/wrangler-action` : une action tierce de plus, alors que `npx` à une version fixée suffit.

## Vérification

- YAML relu et analysé en local ; `cargo metadata --locked` à jour. Le workflow n'a pas encore tourné sur GitHub.
- À la première exécution : le job `deploy-web` vert, une nouvelle version dans Workers & Pages → `unifil` → Deployments, avec le commit indiqué.

## Conséquences

- Un push sur `main` est une mise en ligne : la règle « une branche par sujet » et les pull requests prennent plus d'importance.
- Revenir en arrière : Workers & Pages → `unifil` → Deployments → « Rollback », ou un commit correctif.
- Reste ouvert : la même chose pour le site vitrine, une fois ses mentions remplies.
