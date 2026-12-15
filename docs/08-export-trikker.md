# Export vers Trikker et lecture d'un fichier Trikker : table de correspondance

Décisions : [ADR 0029](adr/0029-export-trikker.md) (export), [ADR 0030](adr/0030-import-trikker.md) (lecture, `crates/core-model/src/trikker_read.rs`, schéma unifilaire seulement au 13 décembre 2026 ; la même table sert dans les deux sens). Code : `crates/core-model/src/trikker.rs`.

Source : un fichier fait avec Trikker **2.0.2.0** (licence éducative), fourni par le porteur le 30 novembre 2026, lu par sa structure. Aucune donnée personnelle de ce fichier n'est reprise ici. Les noms entre guillemets sont ceux du format, pas des textes d'interface.

Statut de chaque ligne :
- **vu** : présent dans le fichier d'exemple, écrit de la même façon ;
- **déduit** : nom ou valeur supposé d'après le format, jamais vu ;
- **vérifié** : un fichier produit par Unifil a été ouvert dans Trikker et l'élément s'affiche correctement (à remplir par le porteur, avec la date et la version de Trikker).

Au 30 novembre 2026, **aucune ligne n'est vérifiée**.

## Fichier

| Unifil | Trikker | Statut |
|---|---|---|
| — | `<?xml version="1.0" encoding="utf-8"?>`, fins de ligne LF, retrait de 2 espaces, éléments vides `<X />` | vu |
| — | `Document` : `Version="2.0.2.0"`, `Datum` (date et heure ISO avec décalage), `VersieAutomatisch="V.AAAA-MM-JJ hh:mm:ss"`, `Taal` (fr, nl) | vu |
| Ordre | `Installateur`, `Controleorganisme`, `Klant`, `Gebruiker`, `Grondplan`, `EmbeddedFileContents` (vide), `RootNodes` | vu |
| Identifiants | GUID ; Unifil les dérive de ses `Id` (même projet, même fichier) | vu (forme) ; acceptation non vérifiée |
| Réseau (1 x 230 V…) | non écrit : absent de l'exemple | — (signalé) |

## En-tête

| Unifil | Trikker | Statut |
|---|---|---|
| Responsable | `Installateur/@Naam`, `Gebruiker/@Naam` | `Gebruiker/@Naam` vu ; `Installateur/@Naam` déduit |
| Légende de l'installateur | `Installateur/@Bijschrift` (« Schéma dessiné par : ») | vu |
| Adresse du responsable | `Installateur/Adres` | élément vu ; champs déduits |
| Organisme | `Controleorganisme/@Naam`, `Adres` | `Adres` vu ; `Naam` déduit |
| Client, son adresse | `Klant/@Naam`, `Klant/Adres` | `Adres` vu ; `Naam` déduit |
| Adresse de l'installation | `Klant/Werfadres`, légende `Klant/@PlaatsInstallatie` | vu |
| Champs d'une adresse | `Straat`, `Huisnummer`, `Postcode`, `Gemeente`, `Land` | `Land` vu ; les autres déduits |

## Schéma unifilaire

L'arbre : chaque nœud a ses enfants dans `Children` ; un enfant est câblé ou commandé après son parent.

| Unifil | Trikker | Statut |
|---|---|---|
| Départ du schéma | `RootNodes/StartNode` | vu |
| Câble de la rue (`Supply.street`) | `Leiding` avant `Teller` | vu |
| Compteur | `Teller` | vu |
| Câble du compteur au tableau | `Leiding`, `Beschermingsgeleider="Nee"` | vu |
| Câble : type, classe, section, conducteurs | `GeleiderType`, `Brandklasse`, `GeleiderDoorsnede` (« 2,5 »), `AantalGeleiders` | vu |
| Câble sans conducteur de protection | `Beschermingsgeleider="Nee"` | vu |
| Pose encastrée / en saillie / enterrée | `Plaatsing` `InWand` / `OpWand` / `Ondergronds` | vu |
| Dans un tube (`in_conduit`, format 21), quelle que soit la pose ; à la lecture, `InBuis` est repris sur toute pose, enterrée comprise | `InBuis="Ja"`, à côté de `Plaatsing` | vu |
| Tube ICTA (format 20) | `MateriaalKarakteristiek="ICTA"` après `InBuis` | vu (fichier du 13 décembre 2026) |
| Tube rigide (format 20) | rien (signalé) | — |
| Pose aérienne | rien (signalé) | — |
| Différentiel | `AutomatischeSchakelaar` avec `VerliesStroomsterkte`, `VerliesstroomschakelaarType="Type A"`, `NominaleStroomsterkte` ; enfant `Verdeelbord` qui porte ce qui est en aval | vu |
| Nom d'un différentiel (format 20) | `NaamKring` en premier attribut | vu (fichier du 13 décembre 2026) |
| Disjoncteur de circuit | `AutomatischeSchakelaar` : `NaamKring`, `StartSubkring="Automatisch"`, `Kortsluitstroom` (A), `NominaleStroomsterkte`, `Uitschakelcurve` ; `<Width>14</Width>` | vu |
| Disjoncteur différentiel | le même, avec `VerliesStroomsterkte` et `VerliesstroomschakelaarType` | déduit (relevé du 11 novembre 2026) |
| Câble du circuit | `Leiding` enfant du disjoncteur ; ses enfants sont les dérivations | vu |
| Câble propre d'une dérivation | `Leiding` enfant du câble du circuit | déduit |
| Sous-tableau | `Verdeelbord` enfant du câble de son départ | vu (relevé du 11 novembre 2026) |
| Prise de terre | `Aardingsstrip` → `Aarding`, dans le premier tableau | vu |
| Interrupteur | `Schakelaar` → ce qu'il commande | vu |
| Interrupteur bipolaire | `Schakelaar AantalPolen="Dubbelpolig"` | vu |
| Va-et-vient | `Schakelaar Type="Wissel"` → `Schakelaar Type="Wissel"` → points | vu |
| Permutateur (E9) | `Schakelaar Type="Kruis"` entre les deux `Wissel` | vu (fichier du 13 décembre 2026) |
| Variateur, variateur bipolaire, tirette | `Schakelaar` avec `Dimmer="Ja"`, `AantalPolen="Dubbelpolig"`, `Trekschakelaar="Ja"`, et une note | vu (fichier du 13 décembre 2026) |
| Double allumage | `Schakelaar` sans type, avec une note | approché (signalé) |
| Détecteur de mouvement | `Bewegingsdetector` → points | vu |
| Minuterie et ses boutons | `Drukknop` (un par bouton, l'un dans l'autre) → `Relais Type="Minuterie"` → points | vu pour un bouton ; plusieurs boutons déduit (signalé) |
| Télérupteur, interrupteur horaire | `Relais Type="Impulsschakelaar"`, `Relais Type="Tijdschakelaar"` | vu (fichier du 13 décembre 2026) |
| Autres appareils de tableau | `Relais` sans type, avec une note | approché (signalé) |
| Prise commandée | enfant de l'interrupteur | vu |
| Prise | `Contactdoos`, un nœud par boîtier ; `Aantal` `Twee` / `Drie` / `Vier` pour les prises du boîtier ; `Width` 6, 9, 12, 15 | `Twee`, `Vier` vus ; `Drie` déduit |
| Prise étanche | `HalfWaterdicht="Ja"` | vu |
| Terre, sécurité enfant, interrupteur intégré | non écrits (signalé) | — |
| Appareil branché sur une prise | `Toestel` enfant de `Contactdoos` | vu |
| Point lumineux, nombre | `Lichtpunt`, `Aantal` (chiffres) ; sur le plan, un `GrondplanNode` par lampe, qui nomment tous le même nœud | vu (plan : fichier du 13 décembre 2026) |
| Applique | `Wandverlichting="Ja"` | vu |
| Spot, ruban LED, tube | `Type` `Spot` / `LEDStrip` / `TL` | vu |
| Lampe de balisage (format 20) | `Lichtpunt Type="Signalisatielamp"` | vu (fichier du 13 décembre 2026) |
| Luminaire étanche (format 20) | `Lichtpunt HalfWaterdicht="Ja"`, juste après `Id` | vu (fichier du 13 décembre 2026) |
| Autres luminaires | `Lichtpunt` avec une note | approché (signalé) |
| Lave-linge, sèche-linge, lave-vaisselle, four, cuisinière, frigo, micro-ondes | `Toestel Type` `Wasmachine`, `Droogkast`, `Vaatwasmachine`, `ElektrischeOven`, `Kookfornuis`, `Koelkast`, `Microgolfoven` | vu |
| Surgélateur, ventilateur | `Toestel Type` `Diepvriezer`, `Ventilator` | vu (fichier du 13 décembre 2026) |
| Radiateur, boiler (G24), moteur, transformateur | éléments propres : `Verwarmingstoestel`, `Boiler`, `Motor`, `Transformator` | vu (fichier du 13 décembre 2026) ; à la lecture, `Boiler` devient G24 et est signalé (G23 ou G24 ?) |
| Autres appareils (chauffe-eau, taque, bain à remous…) | `Toestel` sans type, avec une note ; un nœud par appareil | approché (signalé) |
| Alarme et parlophonie, dont les éléments ajoutés le 15 décembre 2026 (clavier, détecteurs, contact d'ouverture, vidéophone, platine de rue, caméra, bouton et transformateur de sonnerie) | `Toestel` sans type, avec une note, comme les autres appareils ; aucune valeur de Trikker vue pour eux | approché (signalé) |
| Prise posée par un raccourci (« Prise étanche »…) | une prise comme les autres : le raccourci n'est pas enregistré | comme une prise |
| Boîte de dérivation | `Aftakkast` | vu |
| Note d'un élément | `Nota` enfant : `Tekst`, `Width`, `Height="10"` | vu |

## Plan de position

| Unifil | Trikker | Statut |
|---|---|---|
| Niveau | `Grondplan/Pages/GrondplanPage` (un par niveau), puis `Muren` (vide), `GrondplanElementen`, `GrondplanNodes` | vu |
| Unités | millimètres ; tous les niveaux décalés ensemble, 1 m de marge ; page d'au moins 22 000 × 15 000 | vu (unités, page) |
| Mur (axe) | `Muur` `P1`, `P2` ; l'épaisseur n'est pas écrite (signalé) | vu |
| Fenêtre | `Raam` `P1`, `P2` | vu |
| Porte | `Deur Type="LinksDraaiend|RechtsDraaiend" Gespiegeld="Ja|Nee"` | vu ; correspondance avec le sens d'Unifil déduite (signalé) |
| Porte de garage | `Garagepoort Gespiegeld` | vu |
| Escalier droit | `Trap Breedte`, `P1` (pied), `P2` (tête) | vu ; sens déduit |
| Escalier quart tournant | deux `Trap` | vu (deux volées dans l'exemple) |
| Escalier à marches tournantes | deux `Trap`, comme un quart tournant | approché : Trikker n'a pas de forme connue pour les marches tournantes |
| Escalier hélicoïdal | une volée droite (signalé) | approché |
| Meuble | `Vlak` (rectangle) `Breedte`, `Hoogte`, `Hoek`, `Transparantie`, `Center`, `KleurAsInt` | vu (signalé : l'exemple utilise des images) |
| Fond de plan | `Figuur` `Breedte`, `Hoogte` (mm), `Hoek`, `FileName`, `ImageAsBase64`, `Center` | vu en PNG ; JPEG déduit (signalé) |
| Image du plan (format 20) | `Figuur`, comme le fond, `Gespiegeld="Ja"` après `Hoogte` quand elle est retournée | vu (9 images, toutes en PNG) ; JPEG déduit (signalé) |
| Zone colorée (format 20) | `Vlak` `Transparantie="50"`, `KleurAsInt` (couleur ARGB en entier signé) | vu (11 zones) ; nos couleurs déduites |
| Nom de pièce | `Nota TekstGrootte="4"` dans un second `StartNode`, posé par `GrondplanNode` | vu |
| Tableau | `VerdeelbordGrondplan` dans le second `StartNode`, posé par `GrondplanNode` | vu |
| Symbole posé | `GrondplanNode` : `NodeId`, `Position` (mm), `Rotation` (radians) | vu ; sens de la rotation déduit (signalé) |

À la lecture (`crates/core-model/src/trikker_plan.rs`, 13 décembre 2026), chaque page devient un niveau ; à partir de la deuxième, il s'appelle « +1 », « +2 »… (signalé). Ce qui diffère de l'écriture :

- Mur : extérieur s'il a, près de son milieu et à 40 cm de son axe, un côté d'où l'un des quatre rayons horizontaux ou verticaux ne rencontre aucun mur ; cloison sinon (signalé).
- Porte, fenêtre, porte de garage : sur le mur qui porte ses deux bouts (à 8 cm près), mesurée depuis le début du mur ; « RechtsDraaiend » met les gonds au bout éloigné quand `P1` est du côté du début du mur (signalé). Une ouverture sur aucun mur n'est pas reprise.
- `Trap` : un escalier droit, de `P1` (pied) à `P2` (tête), largeur et longueur ramenées entre les limites d'Unifil (signalé) ; deux `Trap` ne redeviennent pas un quart tournant.
- `Figuur` : un meuble d'Unifil d'après le nom du fichier image (`bad` → baignoire, `wc`, `lavabo` → lavabo, `spoelbak` → évier, `bed` → lit, simple sous 1,40 m de large…) ; l'image elle-même n'est pas reprise ; un autre nom est signalé et laissé de côté. Un fond de plan ou une image écrits par Unifil reviennent donc signalés.
- `Vlak` : une zone de couleur, de la couleur d'Unifil la plus proche. Un meuble écrit par Unifil (un `Vlak` gris) revient en zone grise.
- `GrondplanNode` : le symbole du point que son nœud est devenu dans le schéma (deux prises fusionnées gardent chacune leur symbole ; les deux bouts d'un va-et-vient, ses permutateurs, les boutons-poussoirs d'un télérupteur ont les leurs). Un nœud absent de l'arbre est ignoré : Trikker garde le symbole d'un élément supprimé. Un symbole au-delà de ce que compte le schéma n'est pas posé (signalé).
