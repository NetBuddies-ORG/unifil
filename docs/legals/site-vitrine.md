# Le site vitrine

Ce que le site vitrine (`site/`, `docs/adr/0020-site-vitrine.md`) doit respecter avant d'être publié, état au 16 décembre 2026. Statuts et avertissement : [README.md](README.md).

## 1. Ce que le site fait aujourd'hui

- Une page en français, sans cookie, sans mesure d'audience, sans police distante, sans formulaire (`site/AGENTS.md`). La politique de contenu `default-src 'none'` bloque tout appel à un autre serveur.
- « Me prévenir de la sortie » ouvre la messagerie du visiteur (`mailto:`) : le site ne garde rien.
- `site/content/fr.json` prévoit déjà un pied de page « Mentions légales » avec éditeur, société, adresse, hébergeur, et une phrase sur la vie privée. Les champs `publisher`, `company`, `address`, `host` et `appUrl` sont vides. `node site/build.mjs --strict` refuse de construire tant qu'il en manque.

## 2. Identification de l'éditeur

- **Activité commerciale** (vente, publicité, revenus réguliers) : l'article XII.6 du CDE impose des informations accessibles « facilement, directement et en permanence » : nom, adresse géographique, adresse e-mail, numéro d'entreprise (BCE), numéro de TVA s'il y en a un, et, le cas échéant, l'autorisation et le code de conduite. Statut : à vérifier (lu dans le guide e-commerce du SPF Économie et chez Securex ; article non relu ce jour).
- **Projet gratuit sans revenus** (cas actuel) : l'obligation du CDE vise les services « normalement fournis contre rémunération ». Le site n'y est sans doute pas soumis. **Donner quand même** le nom de l'éditeur et une adresse de contact : c'est ce qu'attend un visiteur, et cela prépare le passage éventuel à une activité. Statut : à vérifier.
- **L'adresse postale** d'une personne physique est sa résidence. Tant qu'aucune activité n'est déclarée, rien n'oblige à la publier. Une fois inscrit à la BCE, l'adresse de l'entreprise doit figurer sur le site. Statut : à vérifier.
- **Hébergeur** : son nom et son adresse, par exemple Cloudflare si le site va sur Cloudflare Pages. Ce n'est pas exigé par le CDE belge, mais c'est l'usage, et le pied de page le prévoit déjà. Statut : proposition.

## 3. Vie privée

- **Sans cookie ni mesure d'audience** : pas de bandeau à afficher. La phrase de `fr.json` (« Ce site ne dépose aucun cookie et ne mesure pas vos visites… ») est exacte. La garder vraie. Statut : vérifié (règle de l'APD : seuls les traceurs non nécessaires demandent un consentement).
- **Hébergeur** : il voit l'adresse IP des visiteurs. Le dire en une phrase dans la note sur la vie privée. Statut : à vérifier (rôle exact de Cloudflare : sous-traitant ou responsable de ses propres journaux).
- **E-mails reçus** par « Me prévenir de la sortie » : ce sont des données personnelles. Il faut dire à quoi elles servent (répondre, prévenir de la sortie), combien de temps on les garde (par exemple jusqu'à la sortie, puis on les efface), et comment demander leur suppression. Le texte actuel couvre la finalité ; ajouter la durée et la suppression. Statut : vérifié (article 13 du RGPD).
- **Si une vraie liste d'attente ou une lettre d'information** arrive (formulaire, service d'envoi) : consentement préalable pour les envois par e-mail (article XII.13 du CDE), lien de désinscription dans chaque envoi, politique de confidentialité complète, contrat de sous-traitance avec le service d'envoi, et revue de sécurité (`docs/adr/0020-site-vitrine.md`, alternatives écartées). Statut : à vérifier (article XII.13 non relu ce jour).
- **Mesure d'audience** : même anonyme, elle demande un consentement préalable selon l'APD, et donc un bandeau. La décision actuelle est de ne pas en avoir. Statut : vérifié (checklist cookies de l'APD).

## 4. Ce que le site affirme

- **Pas de promesse de conformité** : ne pas écrire que le dossier est « conforme », « validé » ou « accepté par les organismes agréés ». Écrire ce qu'il fait : « un dossier PDF pour préparer le contrôle ». Le texte actuel du site respecte déjà cette règle. Statut : proposition (prudence ; le livre VI du CDE sur les pratiques trompeuses s'applique dès qu'il y a entreprise).
- **Gratuité** : « gratuit » doit rester vrai sans condition cachée (`docs/adr/0027-gratuit-sans-licence.md`). Statut : vérifié (dans le dépôt).
- **Concurrents** : ne pas nommer Trikker ou un autre logiciel pour se comparer de façon dénigrante. Une comparaison n'est permise que si elle est objective, vérifiable et non trompeuse (livre VI du CDE, publicité comparative). Statut : à vérifier.
- **Captures d'écran** : seulement le projet de démonstration (`docs/adr/0036-projet-de-demonstration.md`), jamais le projet d'une personne réelle. Statut : proposition.

## 5. Images, police, vidéo

- Police Inter : licence OFL, avis à livrer avec le site comme avec l'application. Statut : vérifié (dans le dépôt).
- Teasers vidéo (`video/`, `docs/propositions/2026-12-16-*`) : une musique, un son ou une image tirés d'une banque doivent avoir une licence qui permet l'usage sur le site et les réseaux. Garder une trace de la licence de chaque élément. Statut : proposition.

## 6. Liste à cocher avant publication

État au 16 décembre 2026 : points 2 à 5 faits dans `site/` (éditeur Alexian Moins, sans adresse postale, hébergeur Cloudflare, `appUrl` vers `app-unifil.alexianmoins.be`, note sur la vie privée complétée, page `licence.html`) ; `node site/build.mjs --strict` passe. Restent le point 1 (nom définitif) et l'adresse de Cloudflare, à vérifier.

1. Nom définitif choisi ([nom-et-marque.md](nom-et-marque.md)).
2. Champs `publisher`, `address` (si exigé), `host` et `appUrl` de `site/content/fr.json` remplis ; `node site/build.mjs --strict` passe.
3. Note sur la vie privée : aucun cookie, hébergeur et adresse IP, durée de conservation et suppression des e-mails reçus.
4. Aucune promesse de conformité ni d'agrément.
5. Liens vers la licence d'Unifil et les notices tierces.
6. Si une activité commerciale a commencé : numéro BCE (et TVA) sur le site, relecture de l'article XII.6 du CDE.
