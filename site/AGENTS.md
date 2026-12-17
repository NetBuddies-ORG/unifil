# AGENTS.md — Site vitrine (`site/`)

Lire [../AGENTS.md](../AGENTS.md) et [../docs/adr/0020-site-vitrine.md](../docs/adr/0020-site-vitrine.md). Ce guide complète la racine pour ce dossier.

## Stack

- HTML, CSS et JavaScript écrits à la main ; construction par un script Node 24, sans aucune dépendance. Le dossier n'est pas un paquet de l'espace de travail pnpm.
- Les outils de `tools/` pilotent un Edge ou un Chrome déjà installé, sans fenêtre, par le protocole DevTools (`fetch` et `WebSocket` de Node) ; `SITE_BROWSER` donne un autre chemin.

## Frontières

- `content/fr.json` : tous les textes, et sous `site` ce qui s'écrit une seule fois (nom du produit, adresse de la version web, adresse de contact, éditeur).
- `src/page.mjs` : le gabarit de la page ; aucun texte. `src/style.css`, `src/site.js` (mouvement et bascules), `src/boot.js` (annonce aux styles que le script tourne).
- `build.mjs` : écrit `dist/` (généré, ignoré par git). Il applique la typographie française, mesure les images, retrace le schéma d'exemple en SVG et signale les emplacements « à compléter ».
- `assets/shots/` : captures réelles de la version web (1x et 2x) et gros plans pour téléphone (`-m`, servis sous 700 px par `<picture>`), `assets/scene.json` (scène et dessins de symboles du cœur), `assets/marks.json` (où entourer la même prise sur les deux dessins). Tout est produit par `tools/capture.mjs` ; ne pas retoucher à la main.
- `tools/check.mjs` : la vérification du site dans un vrai navigateur.
- `tools/film.mjs` : les versions allégées du teaser et leurs images fixes, dans `assets/film/`, tirées de `video/out/` (ffmpeg requis, `docs/adr/0050-teaser-sur-le-site.md`). Ne pas retoucher à la main.

## Règles

- Rien au présent qui n'existe pas dans l'application ; rien qui promette la conformité ou l'acceptation par un organisme ; aucun montant que le porteur n'a pas donné ; aucun concurrent nommé (ADR 0020).
- Aucun texte dans le gabarit : passer par `t('clé')` ou `x(texte)`. Les espaces insécables sont posées par `build.mjs`.
- Uniquement des captures réelles, refaites par `pnpm site:shots` quand l'application change. Les feuilles montrées sont celles de l'application : sans mention, Unifil étant gratuit pour tous (`docs/adr/0027-gratuit-sans-licence.md`).
- Aucun appel à un autre serveur, aucun cookie, aucun formulaire. La politique de contenu refuse les styles en ligne : une position calculée s'écrit en règle de style dans `build.mjs`, ou par `element.style.setProperty` dans `site.js`.
- Le film ne se lance et ne se télécharge qu'au clic (`preload="none"`), jamais en lecture automatique (ADR 0050).
- Mouvement : une fois, jamais sur un texte, rien d'automatique ; état final d'emblée avec `prefers-reduced-motion` ; la page reste complète sans script.
- Texte courant de 17 px, rien sous 15 px, cibles de 44 px, un seul `h1`, lisible à 360 px, sans défilement de côté à aucune largeur, clair et sombre.
- Deux mises en page, à relire toutes les deux après un changement : à partir de 900 px, le fil descend dans la marge ; en dessous, il devient la barre sous l'en-tête et chaque section s'ouvre sur son point numéroté. Sous 700 px, les captures sont des gros plans et les étapes quatre points reliés.
- Une information se dit une fois : pas de section qui répète une autre (retour du porteur, 12 novembre 2026 : page trop lourde).
- Ne jamais publier ni déployer ce site (règle de la racine). `--strict` est la vérification d'avant mise en ligne, pas une mise en ligne.

## Commandes

Depuis la racine :

```bash
pnpm site:shots      # refait les captures ; la version web doit tourner (pnpm dev:web)
node site/tools/film.mjs   # refait le film allégé depuis video/out/
pnpm site:build      # écrit site/dist, bouton « Essayer » vers http://localhost:5173/
pnpm site:check      # vérifie site/dist servi sur http://127.0.0.1:4175/
```

Servir `site/dist` : entrée « site » de `.claude/launch.json`, ou `python3 -m http.server 4175 --bind 127.0.0.1 --directory site/dist`.

## Pièges connus

- **La capture reste bloquée sans rien écrire** : elle vide le stockage du navigateur avant chaque passe ; la suppression de la base attend que l'application la ferme, ce qui arrive au chargement suivant. Deux effacements de suite sans chargement entre eux ne se terminent jamais. `capture.mjs` recharge toujours la page entre deux (vu le 16 décembre 2026).
- **Un repère du plan contient sa bulle d'aide** (`<title>Glisser le repère pour le déplacer</title>` avant `Q1`) : comparer le seul texte propre de l'élément, pas `textContent` (vu le 16 décembre 2026).
- **Le navigateur montre l'ancienne page après `pnpm site:build`** : le serveur Python n'envoie pas d'en-tête de cache et le navigateur garde `style.css` et `site.js`. Recharger sans le cache (Ctrl+F5), ou ouvrir l'autre nom du même serveur (`127.0.0.1:4175` au lieu de `localhost:4175`). `pnpm site:check` part toujours d'un profil neuf (vu le 12 novembre 2026).
- **Les dessins du cœur portent parfois un `style="…"`** (le bout droit d'un trait de prise). La politique de contenu de la page le refuse et la console le signale : `build.mjs` remplace chaque style par une classe. Un nouveau dessin avec un style inattendu fait échouer la construction, exprès (vu à la première vérification, 12 novembre 2026).
- **Une capture ne retrouve pas un bouton** : les préférences de confort de l'application (bibliothèque repliée) restent dans le navigateur d'une passe à l'autre. `capture.mjs` les efface avant chaque passe ; un bouton sans texte se cherche par son `title` ou son `aria-label` (vu le 12 novembre 2026).
