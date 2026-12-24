# L'application (web et desktop)

Ce qu'Unifil doit respecter, état au 16 décembre 2026, pour un projet gratuit porté par une personne physique sans revenus. Statuts et avertissement : [README.md](README.md).

## 1. Données personnelles (RGPD)

Un projet contient des données personnelles : nom et adresse du client, adresse de l'installation, nom, qualité, adresse et numéro de TVA du responsable des travaux.

- **Le porteur ne traite pas ces données.** Elles restent sur l'ordinateur (desktop) ou dans le navigateur (web, IndexedDB), et l'application ne peut rien envoyer (`docs/adr/0006-sans-reseau.md`). Celui qui saisit le projet en est responsable : un particulier pour lui-même, ou l'électricien pour ses clients. Statut : à vérifier (raisonnement sur les articles 2 et 4 du RGPD, sans avis de l'APD sur ce cas précis).
- **À garder tant que c'est vrai :** pas de télémétrie, pas de rapport de plantage, pas de vérification de mise à jour, pas de compte. Ajouter l'un d'eux fait du porteur un responsable de traitement : consentement explicite (`AGENTS.md`, règle 5), information des utilisateurs, revue de sécurité. Statut : vérifié (principe du RGPD).
- **Export pour l'IA** (`docs/adr/0038-echange-avec-une-ia.md`) : c'est l'utilisateur qui colle le texte chez une IA tierce. Le nom du client et les adresses ne sortent jamais, et l'export prévient que les noms de pièces et les notes partent tels qu'ils sont écrits. Garder cet avertissement. Statut : vérifié (dans le dépôt).
- **Version web sur Cloudflare Pages** : Cloudflare voit l'adresse IP de chaque visiteur pour servir les fichiers. Le dire dans la note sur la vie privée (section 7). Statut : à vérifier (conditions de traitement de Cloudflare pour les comptes gratuits).

## 2. Stockage dans le navigateur

- La règle belge sur les cookies (article 10/2 de la loi du 30 juillet 2018, qui transpose la directive ePrivacy) vise **tout stockage sur l'appareil**, IndexedDB et `localStorage` compris, pas seulement les cookies.
- Un stockage **strictement nécessaire au service demandé** n'a pas besoin de consentement. Les projets et les réglages de l'utilisateur sont dans ce cas : aucun bandeau de cookies n'est nécessaire. Statut : à vérifier (exception rappelée par l'APD ; texte exact de l'article non relu).
- Toute mesure d'audience, même anonyme, sort de l'exception d'après l'APD (décision 85/2022, checklist cookies). Elle exigerait un consentement préalable. Statut : vérifié (checklist de l'APD).

## 3. Responsabilité

Unifil aide à préparer un dossier pour le contrôle d'une installation électrique. Une erreur du logiciel peut coûter un contrôle refusé, voire une installation non conforme.

- **Les licences MIT et Apache-2.0 excluent toute garantie.** Elles protègent le porteur pour l'usage du code, mais un utilisateur peu technique ne les lit pas. Statut : vérifié (texte des licences).
- **Dans l'application** : fait le 24 décembre 2026 dans « À propos » (`about.liability`) : « Unifil aide à préparer le dossier. Il ne remplace ni la vérification par le responsable des travaux, ni le contrôle par un organisme agréé. Il est fourni sans garantie. » Reste possible : la même phrase à l'étape Dossier. Statut : proposition, texte non relu par un juriste.
- **Ne jamais écrire** « conforme au RGIE », « certifié » ou « agréé » à propos d'Unifil ou d'un dossier. La vérification affiche des constats avec leur article ; elle ne garantit pas la conformité. Statut : proposition (prudence ; les pratiques trompeuses du livre VI du CDE ne visent que les entreprises).
- **Nouvelle directive sur la responsabilité du fait des produits** (UE 2024/2853, pour les produits mis sur le marché après le 8 ou le 9 décembre 2026 selon les sources) : elle couvre les logiciels, mais **exclut le logiciel libre développé ou fourni en dehors d'une activité commerciale**. Unifil est dans l'exclusion tant qu'il est gratuit, sans prix et sans données personnelles collectées. La Belgique avait un avant-projet de loi de transposition en juillet 2026 ; son adoption n'est pas confirmée. Statut : à vérifier (exclusion lue dans la directive ; transposition belge non suivie).

## 4. Cyber-résilience

- Le règlement (UE) 2024/2847 impose des obligations de sécurité aux fabricants de produits numériques : signalement des failles exploitées depuis le 11 septembre 2026, et l'essentiel des obligations à partir du 11 décembre 2027.
- Le logiciel libre **non monétisé** est hors du champ. Vendre Unifil, ou peut-être recevoir des dons réguliers, ferait du porteur un fabricant soumis au règlement. Statut : à vérifier (sources secondaires ; le guide de la Commission de juillet 2026 n'a pas été lu).
- Bonne pratique dès maintenant, peu coûteuse : une adresse pour signaler une faille de sécurité (`SECURITY.md` à la racine du dépôt). Statut : proposition.

## 5. Licences et notices

- Le code original est sous `MIT OR Apache-2.0`. Les contributions extérieures demandent l'accord explicite de leur auteur sur la double licence (`docs/adr/0037-licence-code-source.md`). Statut : vérifié (dans le dépôt).
- **Les dépendances doivent garder leurs notices** dans ce qui est distribué : installeurs desktop et fichiers de la version web. La police Inter a son avis (`ui/public/Inter-OFL.txt`). Le reste est fait le 24 décembre 2026 : `tools/notices/notices.mjs` écrit `ui/src/lib/notices.gen.txt` à partir des crates et des paquets npm réellement embarqués. L'application l'affiche (« À propos », « Voir toutes les licences ») et la version construite le contient sous `licences.txt`. `pnpm build:web`, donc la CI, échoue s'il est périmé ou si une licence n'est pas admise.
- **Paquets sans texte de licence** : le script y met le texte type de la licence déclarée, avec les auteurs déclarés ou, à défaut, « The … contributors ». Statut : à vérifier pour ces paquets.
- **AppImage (Linux)** : ce format peut embarquer des bibliothèques du système (WebKitGTK, GTK, sous LGPL). Elles ne sont pas dans la liste. Statut : à vérifier avant de publier un AppImage.
- **Documents de référence du RGIE** (`docs/reference/`) : le RGIE est un arrêté royal. En droit belge, les actes officiels de l'autorité ne sont pas protégés par le droit d'auteur (article XI.172, § 2, du CDE). Statut : à vérifier (article non relu ce jour ; la mise en page d'un éditeur privé, elle, pourrait être protégée).

## 6. Interopérabilité avec Trikker

- Unifil lit et écrit le format `.trik` (`docs/adr/0029-export-trikker.md`, `docs/adr/0030-import-trikker.md`). **Le porteur a assumé ce risque le 30 novembre 2026, sans avis juridique.**
- Garder les règles du dépôt : ne copier ni l'interface, ni les dessins, ni les textes de Trikker (`AGENTS.md`). Nommer Trikker seulement pour dire à quoi sert le fichier (« Exporter pour Trikker »), sans logo et sans laisser croire à un partenariat. Le droit des marques permet de citer une marque pour indiquer la destination d'un produit, s'il n'y a pas de confusion. Statut : à vérifier (règle générale du droit des marques Benelux et de l'UE ; pas d'avis sur ce cas précis).

## 7. Textes à prévoir dans l'application

À écrire dans `ui/src/lib/i18n.ts` (FR, NL, DE), visibles dans Réglages → À propos :

| Texte | Contenu | Statut |
| --- | --- | --- |
| Éditeur | Le nom du porteur et une adresse de contact (déjà en partie : `about.author`) | proposition |
| Limite de responsabilité | Voir section 3 | fait le 24 décembre 2026 (FR, NL) |
| Vie privée | Où restent les projets, selon la cible ; pour la version web, l'hébergeur (Cloudflare) et ce qu'il voit (adresse IP) | fait le 24 décembre 2026 (FR, NL) |
| Licences | La licence d'Unifil et les notices tierces (section 5) | fait le 24 décembre 2026 (FR, NL) |
| Signaler une faille | L'adresse de `SECURITY.md` (section 4) | proposition |

## 8. Ce qui ne s'applique pas aujourd'hui

- **Inscription à la BCE, statut d'indépendant, TVA** : obligatoires pour une activité professionnelle, avec des revenus réguliers. Un logiciel gratuit sans revenus n'est a priori pas concerné. Statut : à vérifier auprès d'un guichet d'entreprises avant le premier revenu, même faible.
- **Acte européen sur l'accessibilité** (directive (UE) 2019/882, appliquée depuis le 28 juin 2025) : il vise certains produits et services commerciaux (commerce en ligne, banque, transport…), et les micro-entreprises de services en sont dispensées. Unifil n'est pas concerné. Le dépôt suit quand même ses propres règles d'accessibilité (`docs/04-ux.md`, `docs/accessibilite/`). Statut : à vérifier.
- **Conditions générales d'utilisation** : rien ne les impose pour un logiciel gratuit sous licence libre. La licence et la limite de responsabilité suffisent. Statut : à vérifier.
- **Signature des installeurs** : un installeur non signé n'est pas une obligation légale, c'est une question de confiance et d'avertissements du système. Statut : vérifié.
