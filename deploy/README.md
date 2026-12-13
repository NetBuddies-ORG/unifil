# Mettre en ligne le site vitrine et la version web

État au 12 novembre 2026 : **proposition, jamais exécutée**. Ce guide et `Caddyfile` ont été écrits sans accès au serveur ; aucune commande ci-dessous n'a été vérifiée sur le VPS, et `Caddyfile` n'a pas été validé par Caddy.

Toutes les commandes sont lancées par le porteur du projet. Les agents ne se connectent pas au serveur et ne déploient rien (`CLAUDE.md`, « Ni déploiement ni publication »).

## Ce que le serveur fait

Il sert deux dossiers de fichiers statiques en https, rien de plus :

| Adresse | Dossier sur le serveur | Vient de |
| --- | --- | --- |
| `unifil.example` (site vitrine) | `/srv/unifil/site` | `site/dist` |
| `app.unifil.example` (version web) | `/srv/unifil/app` | `ui/dist` |

Aucun compte, aucune base de données, aucun code exécuté : le cœur tourne dans le navigateur (`docs/adr/0002-cible-web.md`).

## Hypothèses à confirmer

- Le VPS tourne sous Debian 12 ou Ubuntu 22.04 et plus récent.
- Il a une adresse IP publique, en plus de son adresse Tailscale.
- L'administration continue de passer par Tailscale uniquement ; le port SSH n'est pas ouvert sur Internet.

## À décider avant la mise en ligne

1. **Les noms de domaine.** Celui de la version web est définitif : les projets des utilisateurs sont gardés dans le stockage du navigateur (IndexedDB) de cette adresse exacte, et en changer leur fait perdre leur travail.
2. **Les mentions du site.** `node site/build.mjs --strict` refuse de construire tant qu'il manque l'adresse de la version web, l'adresse de contact, l'éditeur, le numéro d'entreprise, l'adresse et l'hébergeur (`docs/adr/0020-site-vitrine.md`).
3. **Le nom du produit**, encore provisoire (`docs/05-roadmap.md`, question 1).

## Préparer le serveur (une fois)

Sur le VPS, en `root` :

```bash
apt update && apt install -y caddy ufw unattended-upgrades
```

Pare-feu. L'ordre compte : autoriser Tailscale **avant** d'activer, sinon la session se coupe.

```bash
ufw allow in on tailscale0
ufw allow 80/tcp
ufw allow 443/tcp
ufw enable
```

Dossiers :

```bash
mkdir -p /srv/unifil/site /srv/unifil/app
```

Chez le registraire du domaine, créer les enregistrements `A` (et `AAAA` si le VPS a une IPv6) de `unifil.example`, `www.unifil.example` et `app.unifil.example` vers l'adresse **publique** du VPS. Caddy obtient les certificats https tout seul, une fois ces enregistrements en place et les ports 80 et 443 ouverts.

## Installer la configuration

Remplacer `unifil.example` et `app.unifil.example` dans `deploy/Caddyfile`, puis, depuis le poste de travail (`<vps>` : le nom ou l'adresse Tailscale du serveur) :

```bash
scp deploy/Caddyfile root@<vps>:/etc/caddy/Caddyfile
```

Sur le VPS :

```bash
caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy
```

## Mettre en ligne une version

Sur le poste de travail, depuis la racine du dépôt, une fois la CI verte :

```bash
pnpm build:web
```

```bash
node site/build.mjs --strict --app https://app.unifil.example/
```

Envoyer chaque dossier à côté de l'ancien, puis échanger : le site n'est jamais servi à moitié copié.

```bash
scp -r ui/dist root@<vps>:/srv/unifil/app.new
```

```bash
scp -r site/dist root@<vps>:/srv/unifil/site.new
```

Sur le VPS :

```bash
cd /srv/unifil && mv app app.old && mv app.new app && mv site site.old && mv site.new site && rm -rf app.old site.old
```

Revenir en arrière : garder `app.old` et `site.old` au lieu de les supprimer, et refaire l'échange dans l'autre sens.

## Cloudflare Pages (version web seule)

Choix du porteur, 13 décembre 2026 : une première version web sur Cloudflare Pages, sans serveur à entretenir. Le site vitrine reste à part. Proposition jamais exécutée à cette date.

Ce qui part : le dossier `ui/dist`, construit sur le poste de travail (Cloudflare n'a ni Rust ni `wasm-pack`), avec `deploy/cloudflare/_headers`, qui porte les mêmes en-têtes que le bloc `app-unifil.alexianmoins.be` du `Caddyfile`. Le dépôt GitHub n'est pas relié à Cloudflare : son emplacement ne change rien.

Une fois :

1. Un compte Cloudflare, avec la zone `alexianmoins.be`.
2. Lancer `./deploy/cloudflare.sh`. Wrangler ouvre le navigateur pour se connecter, puis propose de créer le projet `unifil`.
3. Dans le tableau de bord : Workers & Pages → `unifil` → Custom domains → `app-unifil.alexianmoins.be`. Cloudflare crée l'enregistrement DNS et le certificat. Ce nom ne doit pas pointer en même temps vers le VPS.
4. SSL/TLS → Edge Certificates → « Always Use HTTPS » activé, pour que `http://` redirige vers `https://`.

À chaque version, depuis la racine du dépôt, une fois la CI verte et les changements commités :

```bash
./deploy/cloudflare.sh
```

Revenir en arrière : Workers & Pages → `unifil` → Deployments → choisir une version précédente → « Rollback ».

À savoir :

- **L'adresse en `.pages.dev`** sert aussi l'application, mais les projets des utilisateurs restent dans le navigateur, pour l'adresse où ils ont été faits. Ne donner que `app-unifil.alexianmoins.be`. `_headers` demande aux moteurs de recherche de ne pas indexer l'adresse en `.pages.dev`.
- **Données de visite** : Cloudflare tient des statistiques de trafic. L'hébergeur et ces données sont à citer dans les mentions du site (`docs/adr/0020-site-vitrine.md`).

## Vérifier après la mise en ligne

- Les deux adresses s'ouvrent en https, et `http://` redirige vers `https://`.
- La console du navigateur ne signale aucun refus de la politique de contenu, sur le site et dans l'application (ouvrir un projet, exporter un PDF).
- `curl -sI https://app.unifil.example/` montre `content-security-policy`, `strict-transport-security` et `cache-control: no-cache`.
- Le bouton « Essayer » du site ouvre la version web.

## Ce qui reste hors de ce guide

- **Installeurs desktop** : construits par `.github/workflows/release.yml` et attachés à une release GitHub en brouillon. Le dépôt étant privé, ces fichiers ne sont pas téléchargeables par le public : où les servir reste à décider. Signature non faite.
- **Mise en ligne automatique depuis la CI** : elle demanderait une clé SSH en secret GitHub ; à décider dans un ADR.
- **Journaux d'accès** : Caddy n'en écrit pas avec cette configuration, donc aucune adresse IP de visiteur n'est gardée. En activer crée une donnée personnelle à mentionner sur le site.
- **Sauvegarde** : rien à sauvegarder sur le serveur, tout se reconstruit depuis le dépôt.
