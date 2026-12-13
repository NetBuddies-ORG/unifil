#!/usr/bin/env bash
# Met en ligne la version web sur Cloudflare Pages (deploy/README.md, « Cloudflare Pages »).
#
# À lancer VOUS-MÊME, depuis la racine du dépôt. Rien ne part chez Cloudflare sans cette commande.
#
#   ./deploy/cloudflare.sh
#
# Variables :
#   CF_PROJECT  nom du projet Cloudflare Pages (par défaut : unifil)
#
# La première fois, Wrangler ouvre le navigateur pour se connecter à Cloudflare et propose de créer le projet.
set -euo pipefail

CF_PROJECT="${CF_PROJECT:-unifil}"

cd "$(dirname "$0")/.."

echo "== Construction de la version web"
pnpm build:web

echo "== En-têtes de sécurité et de cache"
cp deploy/cloudflare/_headers ui/dist/_headers

echo "== Envoi à Cloudflare Pages (projet $CF_PROJECT, branche de production main)"
npx wrangler pages deploy ui/dist --project-name "$CF_PROJECT" --branch main

echo "== Terminé. Ouvrez l'adresse définitive, vérifiez la console du navigateur et créez un projet d'essai."
