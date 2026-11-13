# Étude de marché : schéma unifilaire et plan de position (RGIE Livre 1), Belgique

Recherches web du 13 novembre 2026, faites par un sous-agent. Le nom du projet n'a pas été utilisé dans les recherches.

Légende : **[V]** vérifié sur la source citée · **[E]** estimé à partir de chiffres sourcés · **[S]** supposé.

**Revérifié à la main le 13 novembre 2026** sur les pages des éditeurs :
- prix de Trikker, Condui, Amperio et eendraadschema.app ;
- statistiques d'Atlas Contrôle.

Le reste porte le statut donné par le sous-agent. Rien de ceci ne doit servir dans une communication commerciale sans un nouveau relevé daté.

Ce document complète et remplace en partie le tableau « Concurrence » de `docs/00-vision.md` (relevé de novembre 2026, avant ces recherches).

## 1. Synthèse

1. **Il y a de la place, mais plus pour un outil de plus qui « lie l'unifilaire et le plan ».** En 2026, Trikker, Condui, Amperio, Schematicals et eendraadschema.app le font tous, et la plupart vérifient aussi des règles AREI.
2. **Le marché s'est rempli vite.** Au moins quatre outils dédiés sont apparus ou ont été relancés en 2026. Les prix annuels pro se resserrent entre **250 et 375 € HTVA**.
3. **Le créneau libre** : un outil desktop hors-ligne, sans compte ni activation en ligne, sur Windows, macOS et Linux, avec une licence non liée au PC et des versions acquises. Trikker et Schematicals sont liés à un seul PC, et Trikker vérifie sa licence en ligne. Les autres concurrents sont en ligne.
4. **Cible de départ : l'électricien indépendant, pas le particulier.** Les particuliers ont déjà des offres gratuites, ou des licences à vie à 25–29 € TVAC.
5. **Le néerlandais est nécessaire dès le lancement** : 59 % des employeurs du secteur sont en Flandre [V].
6. **Prix conseillé : 199 à 249 €/an HTVA**, avec un prix de lancement garanti tant que l'abonnement est renouvelé.
7. **Deux conditions :**
   - un dossier exemple accepté par écrit par au moins trois organismes agréés ;
   - un import des fichiers Trikker `.trik` (Condui le fait déjà), sous réserve d'un avis juridique sur l'interopérabilité.
8. **Risque à trancher avant de fixer les prix :** avec des versions acquises, une clé courte (mensuelle, ou « particulier ») vaut une licence perpétuelle (§ 5).
9. **Le marché est petit** : quelques milliers de clients payants possibles, soit 2 à 4 M€/an pour tout le segment [S].

## 2. Concurrents (prix relevés le 13 novembre 2026)

| Produit (éditeur) | Forme, systèmes | Langues | Lien unifilaire ↔ plan | Vérif. règles | Prix | Gratuit / essai | Public | Forces / faiblesses citées |
|---|---|---|---|---|---|---|---|---|
| **Trikker** (Bluebits, BE) | Desktop Windows ; macOS 2.0 bêta (Apple silicon) ; web annoncé | NL/FR/EN | Oui | Aucune, observée le 10/11/2026 (`docs/07-releve-trikker.md`) | **45 €/mois ou 360 €/an HTVA, 1 PC** [V, revérifié] ([pricing](https://www.trikker.be/pricing)) | Démo : 5 circuits, 1 page de plan, filigrane ; éducation gratuite (filigrane) | Électriciens | + Référence depuis plus de 15 ans, connu des organismes. − Plus de licence perpétuelle, « impayable pour un particulier » (forums), activation en ligne, licence par PC |
| **Condui** (BE) | Web installable (PWA) ; hors-ligne pour les projets locaux | EN/NL/FR/DE | Oui, plus une vue du tableau | Oui, en direct | **0 € ; 20 €/projet ; 30 €/mois ou 300 €/an ; équipe à 45 €/mois pour 2 utilisateurs, + 15 € par utilisateur en plus** [V, revérifié] ([condui.be](https://www.condui.be)) | Projets locaux illimités, PDF avec filigrane | Particuliers, électriciens, étudiants | + Importe les `.trik`, partage par QR. − Lancé en août 2026, bugs signalés sous Safari ([Bouwinfo](https://www.bouwinfo.be/bouwforum/threads/condui-be-gratis-eendraadschema-software.417247/)) |
| **Amperio** (BE) | Web (hors-ligne contradictoire selon les pages) | FR/NL/EN | Oui | Oui (différentiels, calibres, sections) | **Pro 39 €/mois HTVA au lancement (79 € ensuite) ; éditeur en plus 19 €/mois ; particulier 29 € par projet** [V, revérifié] ; 374,40 €/an selon le sous-agent ([tarifs](https://www.amperio.be/fr/tarifs)) | 1 projet pendant 7 jours ; étudiants gratuits | Électriciens, particuliers | + Saisie vocale ou par IA, gestion de chantier, dossier PDF complet. − En ligne, compte obligatoire |
| **Schematicals** (Automaticals, Ostende) | Desktop Windows | NL/FR/EN | Oui (l'unifilaire est généré depuis le plan) | Non mentionné | 45 € (1 mois), 140 € (6 mois), 250 € (12 mois), 800 € perpétuel, HTVA [V] ([automaticals.com](https://www.automaticals.com/)) | Essai : 3 circuits | Électriciens, particuliers | + Photovoltaïque, domotique, étiquettes. − « Cher » sur les forums, Windows seulement |
| **eendraadschema.app** / schemaunifilaire.app | Web | NL, FR | Les deux documents, même éditeur | « Contrôle automatique » | **Gratuit ; à vie 24,99 € TVAC ; Pro 29,99 €/mois ou 299,90 €/an TVAC** [V, revérifié] ([eendraadschema.app](https://eendraadschema.app)) | 1 schéma, 15 circuits, 1 étage, **PDF sans filigrane** | Particuliers, électriciens | + Prix, facturation Peppol incluse. − Compte requis pour enregistrer |
| **gratiselektrischeschemas.be** | Web, modèle 3D de la maison | NL | Les deux documents générés | Oui | « 100 % gratuit » [V] | Tout gratuit | Particuliers | Éditeur non nommé |
| **Eendraadschema Community** (GPL) | Web, libre | NL | Non vérifié | Non vérifié | Gratuit ([GitHub](https://github.com/igoethal/eendraadschema)) | Libre | Particuliers | Projet bénévole |
| **rgiemaker.be** | Web | FR | Unifilaire seulement | Partielle | Gratuit | Libre | Particuliers | Projet d'apprenti (mars 2026) ; une erreur de règle relevée sur Bricozone |
| **QElectroTech** | Desktop Windows/macOS/Linux, libre | FR et autres | Non (dessin libre) | Non | Gratuit | Libre | Bricoleurs | Outil de dessin générique ; bibliothèque RGIE difficile à trouver |
| **DCElektro** (JSOFT, Meulebeke) | CAO | NL | Unifilaire généré | Non trouvé | Non trouvé | Non trouvé | Électriciens | Formations payantes |
| **SEE Electrical Building** (IGE+XAO) | Desktop Windows | Non trouvé | Partiel | Non trouvé | Non trouvé | Version gratuite avec code (forum) | Bureaux d'études | Outil généraliste |
| **Hagercad** (Hager) / **eDesign** (Schneider) | Desktop Windows / web | FR/NL | Non : tableau et devis seulement | Normes du fabricant | Non trouvé | Formation gratuite (Hager) | Électriciens | Liés à une marque, pas de plan de position. ABB et Niko : aucun outil de ce type trouvé |
| **Services de dessin** | Électricien ou dessinateur | — | — | — | 150 à 300 € ([Bobex](https://www.bobex.be/nl-be/elektriciteitswerken/elektriciteitsschema/)) ; 350 € cité sur un forum | — | Particuliers | — |

## 3. Taille du marché

### Installateurs

- **5 825 employeurs** en commission paritaire 149.01 au 2ᵉ trimestre 2024 [V] ([Nelectra/Volta](https://www.nelectra.be/de-elektrotechnische-sector-in-een-oogopslag-jaarlijkse-update)) :
  - 59,4 % en Flandre, 31,7 % en Wallonie, 8,1 % à Bruxelles ;
  - 82 % ont de 1 à 10 salariés ;
  - les indépendants sans salarié ne sont pas comptés.
- **27 152 entreprises** sous le code NACE 4321, indépendants compris, dont 95 % de 1 à 4 personnes [V, base commerciale tierce] ([companydata](https://companydata.com/belgium/electricians/)).
- Comptage officiel Statbel ou BCE : non trouvé.
- Techlink : environ **2 500 membres** [V].
- Électriciens qui produisent des dossiers domestiques : **8 000 à 15 000** [S].

### Contrôles

- **37 organismes agréés** pour les installations domestiques [V] ([liste du SPF Économie, 27/07/2026](https://economie.fgov.be/sites/default/files/Files/Energy/Installations-electriques-liste-d-organismes-agrees-pour-le-controle-Elektrische-installaties-%20lijst-van-erkende-organismen-voor-het-uitvoeren-van-controles.pdf)).
- **Atlas Contrôle seul** : 19 128 contrôles domestiques du 1ᵉʳ mars au 30 septembre 2026 [V, revérifié] ([Atlas](https://www.atlascontrole.be/nl/veelvoorkomende-arei-tekortkomingen/)) :
  - 12 988 contrôles périodiques ;
  - 3 487 contrôles avant mise en service ;
  - 1 069 ventes d'installations antérieures à 1981.
- **Schéma unifilaire absent, incomplet ou non conforme** : 22,4 % de tous les contrôles, 21,0 % des contrôles périodiques et **74,2 % des ventes** [V, revérifié]. Le plan de position est dans le même cas (22,2 %, 20,7 % et 74,5 %).
  - C'est la demande la plus nette : refaire le dossier d'installations existantes, surtout à la vente.
- Total national de contrôles par an : non trouvé. On peut supposer plusieurs centaines de milliers, avec 37 organismes [S].
- Contexte :
  - 156 497 ventes de logements en 2025 [V] ;
  - 42 278 permis de bâtir en 2025, le plus bas niveau depuis 2002 [V] ;
  - en Flandre : 40 569 installations photovoltaïques de janvier à octobre 2025, et 19 292 batteries en 2024 [V].
- Part des particuliers qui font eux-mêmes leur dossier : non trouvé. Des sociétés d'accompagnement de l'autoconstruction remettent l'unifilaire à leurs clients.

### Valeur

- 8 000 à 15 000 clients × environ 250 €/an ≈ **2 à 3,75 M€/an** si tout le marché payait [S].
- 2 à 3 % de part en trois ans représenteraient 150 à 450 clients [S].
- Repères de prix :
  - un contrôle coûte 135 à 200 € TVAC [V] ;
  - un schéma dessiné par un tiers coûte 150 à 300 € [V].

  Une licence à 250 €/an est donc rentabilisée dès le premier dossier.

## 4. Éléments du marché

- **Réglementation**
  - Livre 1 restructuré depuis le 1ᵉʳ juin 2020, modifié au 1ᵉʳ juin 2023 [V].
  - Contrôle obligatoire à la vente depuis le 1ᵉʳ juillet 2008 [V].
  - **Depuis le 1ᵉʳ avril 2026, le courant continu entre dans le Livre 1** [V] ([résumé Volta](https://volta-org.be/media/zgec4uzc/resume_volta_arrete_royal_2026.pdf)) : nouveaux symboles et règles pour le photovoltaïque et les batteries. C'est une occasion pour un outil à jour, et une charge de suivi qui justifie un abonnement.
- **Primes régionales**
  - Flandre : Mijn VerbouwPremie, volet électricité. Elle exige le rapport d'un organisme agréé [V].
  - Wallonie : le régime temporaire a pris fin le 30/09/2026 ; nouveau régime non trouvé.
  - Bruxelles : pas de prime Rénolution décidée pour 2025-2026 (extrait).
  - Le RGIE étant fédéral, les règles techniques sont les mêmes partout.
- **Logiciels que paient déjà les électriciens** : Robaws Pro à 199 €/mois pour 2 utilisateurs (source tierce). La facturation Peppol est obligatoire depuis 2026, et eendraadschema.app l'a intégrée.

## 5. Analyse

### Manques que le produit comble vraiment

1. **Hors-ligne, sans compte ni activation en ligne, sur Windows, macOS et Linux.** Aucun concurrent ne coche les trois.
2. **Licence non liée à la machine, avec versions acquises.** C'est la réponse à la frustration née de la fin de la licence perpétuelle de Trikker.
3. **Règles citées avec leur article, en langage clair.** Aucun concurrent ne l'annonce (non vérifié : à tester).
4. **Légèreté sur un PC ancien** : non vérifié chez les concurrents.

### Ce qui n'est plus un avantage

- Une saisie pour deux documents.
- Une vérification « AREI ».
- Le guidage.
- L'allemand (Condui l'a).

### Risques

- **Trikker est bien installé** :
  - quinze ans de fichiers `.trik` ;
  - licence gratuite dans les écoles ;
  - macOS et web en préparation.
- **Concurrence en ligne et baisse des prix**.
  - Notre offre gratuite, avec la mention « Non valable pour le contrôle », est **moins généreuse** que celle d'eendraadschema.app (15 circuits sans filigrane).
- **Organismes agréés** :
  - aucun éditeur n'affiche leur accord ;
  - un schéma à la main reste admis ;
  - ce qui compte est la lisibilité du PDF.
- **Marché petit**, et en partie déjà engagé.
- **Faille du modèle de licence** [S].
  - Avec des versions acquises, une clé d'un mois ou une clé « particulier » bon marché donne un PDF pro pour toujours sur cette version.
  - Une formule mensuelle ou un « pass particulier » casserait donc l'abonnement annuel, sauf à restreindre la clé, par exemple à une adresse d'installation.
  - Cette restriction est une licence par dossier, écartée par l'ADR 0008 : elle demanderait une nouvelle décision.

## 6. Stratégie proposée

### Cible de départ

Électriciens indépendants de 1 à 4 personnes, francophones et néerlandophones, qui font :
- des relevés d'installations existantes (ventes, mises en conformité) ;
- des réceptions de petites rénovations ou de photovoltaïque.

En priorité : ceux que l'abonnement Trikker mécontente, ou qui travaillent sur Mac ou Linux.

### Prix

- **Pro : 199 à 249 €/an HTVA.**
  - En dessous de Trikker (360 €), Condui (300 €) et Amperio ;
  - au niveau de Schematicals (250 €) et d'eendraadschema.app (environ 248 € HTVA).
- **Lancement** : 149 à 179 €, garanti tant que l'abonnement est renouvelé.
- **Pas de formule mensuelle** (faille ci-dessus).
- Postes supplémentaires de la même entreprise : par exemple +50 % par poste [S, à tester].
- Ne pas descendre sous 150 €. Le prix pèse peu face aux 150 à 300 € facturés par dossier, et un prix trop bas paraît amateur [S].

### Offre gratuite

- La garder complète, avec la mention : elle sert aux écoles, aux essais et à la vérification avant contrôle.
- Pour les particuliers, deux choix :
  - les laisser aux outils web gratuits ;
  - ou créer, par un ADR, une clé liée à une adresse d'installation à 29–39 € TVAC.

### Trois premiers mois

1. Chronométrer la maison type (45 minutes) sur les essais de Condui, Amperio, eendraadschema.app et Schematicals, et sur notre produit.
2. Faire relire un dossier exemple par trois organismes (par exemple Atlas Contrôle, Certinergie, ACA ou Vinçotte), avec un retour écrit.
3. Interface néerlandaise complète, avec un vocabulaire validé par des électriciens flamands.
4. Bêta avec 10 installateurs, avec des clés envoyées à la main. Recrutement :
   - par Techlink, Nelectra et Volta ;
   - sur Bricozone et Bouwinfo, avec l'accord des modérateurs.
5. Étudier l'import `.trik` : faisabilité technique et avis juridique.
6. Une page FR/NL avec un comparatif honnête et daté.

### Douze mois

- Vente de l'offre pro.
- Kit enseignant gratuit : Syntra, VDAB, IFAPME, EFP, Bruxelles Formation, Formelec, écoles techniques.
- Présence à l'Install Day de Techlink.
- Article dans les publications de Techlink.
- Pilote avec un grossiste : CEBEO, Rexel ou Cheyns.
- Symboles du courant continu (avril 2026) avant les concurrents.
- Objectif : 150 à 300 clients payants [S].

### Partenariats possibles

- Sociétés d'accompagnement de l'autoconstruction : licences groupées.
- Volta.
- Organismes agréés : un lien « préparer son dossier », sans exclusivité.
- Fabricants : import d'une configuration de tableau (Hagercad, eDesign), à étudier.
- Logiciels de facturation Peppol : export de la liste des matériaux.

### À ne pas faire

- Se battre sur le prix pour les particuliers face aux outils gratuits.
- Écrire « accepté par les organismes » ou « conforme » sans preuve écrite.
- Lancer en français seulement, ou l'allemand avant le néerlandais.
- Une formule mensuelle avec des versions acquises.
- Lier la licence à un PC, ou rendre un compte obligatoire.
- Copier l'interface de Trikker.
- Dépenser en publicité avant l'avis des trois organismes.

## 7. Questions ouvertes pour le porteur du projet

- L'offre gratuite reste-t-elle « complète avec mention », alors qu'eendraadschema.app offre 15 circuits sans filigrane ? (ADR 0008)
- Faut-il une clé « particulier » liée à une adresse d'installation ? (nouvel ADR)
- Le prix pro, et le prix de lancement.
- L'import `.trik` : avis juridique à demander.
- La priorité du néerlandais dans la feuille de route : aujourd'hui en phase 3.

## 8. Sources (consultées le 13 novembre 2026)

- Éditeurs :
  - trikker.be (pricing, FAQ) ;
  - condui.be ;
  - amperio.be (tarifs) ;
  - automaticals.com ;
  - eendraadschema.app ;
  - schemaunifilaire.app ;
  - gratiselektrischeschemas.be ;
  - github.com/igoethal/eendraadschema ;
  - bsearch.be (JSOFT) ;
  - hager.com/fr-be/outils/hagercad ;
  - se.com (eDesign).
- Forums :
  - Bouwinfo (fil sur Condui) ;
  - Bricozone (fils 160265, 160836, 157022 et 145942, lus par extraits de recherche, car les pages ont refusé l'accès).
- Prix des services : bobex.be (schémas) ; callmepower.be (contrôle).
- Contrôles :
  - Atlas Contrôle, statistiques 2026 ;
  - SPF Économie, liste des organismes agréés (27/07/2026).
- Secteur :
  - Volta (résumé de l'AR 2026) ;
  - Nelectra/Volta (photo du secteur 2024) ;
  - companydata.com ;
  - Techlink (rapport d'activité 2025).
- Chiffres du logement : Forbes.be (ventes 2025, Statbel) ; BX1 (permis 2025, Statbel) ; Solar Magazine (chiffres VEKA).
- Primes : vlaanderen.be (Mijn VerbouwPremie) ; wallonie.be ; be.brussels.
- Autres : dewaele.com ; gamma.be ; saasworthy.com (Robaws).

**Non trouvé** :
- prix de DCElektro, SEE Electrical Building, Hagercad et eDesign ;
- nombre national de contrôles domestiques ;
- comptage Statbel du code 43.21 ;
- part des particuliers qui font eux-mêmes leur dossier ;
- nombre de membres de Nelectra ;
- nouveau régime de primes wallon.
