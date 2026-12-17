# Cadre légal d'Unifil

Ce que l'application et le futur site vitrine doivent respecter en Belgique, et ce qui changerait si le projet devenait une activité commerciale.

- Rédigé le 16 décembre 2026, à la demande du porteur, à partir de recherches publiques (registres de marques, textes européens, pages du SPF Économie et de l'Autorité de protection des données, guides professionnels).
- **Ce n'est pas un avis juridique.** Chaque règle porte un statut : `vérifié` (lu dans le texte ou le registre officiel ce jour-là) ou `à vérifier` (lu dans une source secondaire, ou déduit). Avant un dépôt de marque, une première recette ou un premier don régulier, faire relire par un conseil (guichet d'entreprises, conseil en marques, avocat).
- Les dates sont celles de la rédaction. Les textes européens cités entrent en application en 2026 et 2027 : relire ce dossier au moins une fois par an.

| Document | Contenu |
| --- | --- |
| [application.md](application.md) | Version web et desktop : données personnelles, stockage local, responsabilité, licences, interopérabilité, sécurité |
| [site-vitrine.md](site-vitrine.md) | Mentions de l'éditeur, vie privée, liste d'attente, publicité, hébergement |
| [nom-et-marque.md](nom-et-marque.md) | Nom « Unifil », noms de domaine, dépôt de marque |

## État au 16 décembre 2026

- Unifil est gratuit pour tous, sans compte ni offre payante (`docs/adr/0027-gratuit-sans-licence.md`). Le code est sous `MIT OR Apache-2.0` (`docs/adr/0037-licence-code-source.md`).
- Le porteur est une personne physique. Il ne perçoit aucun revenu du projet. Aucune inscription à la Banque-Carrefour des Entreprises (BCE) n'est faite pour Unifil.
- La version web est en ligne sur Cloudflare Pages (`docs/adr/0032-mise-en-ligne-depuis-la-ci.md`). Le site vitrine est construit en local, non publié (`docs/adr/0020-site-vitrine.md`).
- L'application n'envoie rien sur le réseau (`docs/adr/0006-sans-reseau.md`). Les projets restent sur l'ordinateur, ou dans le navigateur pour la version web.

## Ce qui fait basculer le cadre

Presque toutes les obligations lourdes dépendent d'une seule question : **le projet est-il une activité commerciale ou professionnelle ?** Aujourd'hui, non. Chacun des gestes ci-dessous peut changer la réponse. Avant de le faire, relire ce dossier et demander conseil.

| Geste | Ce qu'il peut déclencher | Statut |
| --- | --- | --- |
| Vendre l'application, une licence, une version pro, de l'assistance ou des formations | Inscription à la BCE, statut d'indépendant (complémentaire ou principal), caisse d'assurances sociales, TVA ; responsabilité du fait des produits ; règlement sur la cyber-résilience | à vérifier |
| Recevoir des dons réguliers ou un parrainage (GitHub Sponsors, Open Collective…) | Peut être considéré comme des revenus réguliers ; le règlement sur la cyber-résilience ne semble pas viser le logiciel libre non monétisé, mais les dons ne sont pas clairement tranchés | à vérifier |
| Mettre de la publicité, de la mesure d'audience ou des liens affiliés | Activité économique ; bandeau de consentement pour tout traceur non nécessaire | à vérifier |
| Collecter des adresses e-mail sur un serveur (liste d'attente, lettre d'information) | Traitement de données au sens du RGPD : politique de confidentialité, consentement, droit à l'effacement | vérifié (principe) |
| Ajouter un compte, une synchronisation ou un envoi de données | Le porteur devient responsable du traitement des données des projets (adresses, clients) ; revue de sécurité | vérifié (principe) |
| Créer une société ou une ASBL pour porter le projet | Mentions de la société sur le site et l'application ; reprise du nom et du domaine par la société | à vérifier |

## Sources principales

- Code de droit économique (CDE), livres I, III, VI, XI et XII : [guide e-commerce du SPF Économie](https://economie.fgov.be/sites/default/files/Files/Entreprises/guidelines-obligations-information-dans-le-cadre-du-e-commerce.pdf).
- RGPD (règlement (UE) 2016/679) et règles sur les cookies (article 10/2 de la loi du 30 juillet 2018) : [checklist cookies de l'APD](https://www.AutoriteProtectionDonnees.be/publications/checklist-cookies.pdf), [décision 85/2022 de l'APD](https://www.autoriteprotectiondonnees.be/publications/decision-quant-au-fond-n-85-2022.pdf).
- Directive (UE) 2024/2853 sur la responsabilité du fait des produits défectueux : [EUR-Lex](https://eur-lex.europa.eu/eli/dir/2024/2853/oj/eng) ; transposition belge : [Linklaters, août 2026](https://www.linklaters.com/insights/blogs/productliabilitylinks/2026/belgium-moves-to-transpose-new-product-liability-directive).
- Règlement (UE) 2024/2847 sur la cyber-résilience : [Orrick, septembre 2026](https://www.orrick.com/en/Insights/2026/09/EU-Cyber-Resilience-Act-New-Guidance-Clarifies-Scope-Reporting).
- Marques : [TMview (EUIPO)](https://www.tmdn.org/tmview/), [Global Brand Database (OMPI)](https://branddb.wipo.int/), [BOIP](https://www.boip.int/fr).
