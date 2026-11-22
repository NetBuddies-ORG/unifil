#!/usr/bin/env bash
# Met en ligne le site vitrine et la version web, dans l'ordre décrit par deploy/README.md.
#
# À lancer VOUS-MÊME, depuis la racine du dépôt, une fois la CI verte. Rien ne part vers le serveur
# sans cette commande.
#
#   VPS=<adresse ou nom Tailscale du serveur> \
#   APP_URL=https://app.votre-domaine.be/ \
#   ./deploy/deploy.sh
#
# Variables :
#   VPS       adresse du serveur (obligatoire)
#   APP_URL   adresse définitive de la version web, pour le bouton « Essayer » (obligatoire)
#   SSH_USER  utilisateur SSH (par défaut : root, comme dans le guide)
#
# L'ancienne version reste sur le serveur dans app.old et site.old, pour revenir en arrière.
set -euo pipefail

: "${VPS:?Définir VPS, par ex. votre-serveur.tailnet.ts.net}"
: "${APP_URL:?Définir APP_URL, par ex. https://app.votre-domaine.be/}"
SSH_USER="${SSH_USER:-root}"
REMOTE="$SSH_USER@$VPS"

cd "$(dirname "$0")/.."

echo "== Construction de la version web"
pnpm build:web

echo "== Construction du site vitrine (contrôle strict : échoue s'il reste un emplacement à compléter)"
node site/build.mjs --strict --app "$APP_URL"

echo "== Envoi à côté des versions en ligne"
ssh "$REMOTE" 'rm -rf /srv/unifil/app.new /srv/unifil/site.new'
scp -r ui/dist "$REMOTE:/srv/unifil/app.new"
scp -r site/dist "$REMOTE:/srv/unifil/site.new"

echo "== Échange : le site n'est jamais servi à moitié copié"
ssh "$REMOTE" 'cd /srv/unifil && rm -rf app.old site.old && mv app app.old && mv app.new app && mv site site.old && mv site.new site'

echo "== Terminé. Vérifiez les adresses en https, la console du navigateur et le bouton « Essayer »."
echo "   Retour arrière : remettre app.old à la place de app, et site.old à la place de site, sur le serveur."
