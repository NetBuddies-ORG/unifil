---
name: grill-me
description: Interroge l'utilisateur une question à la fois sur une demande ou un plan, jusqu'à pouvoir prédire ses réponses, puis fait confirmer une note d'intention. À utiliser quand l'utilisateur dit « grill me », « cuisine-moi », « challenge mon idée », « est-ce qu'on est sûrs ? », ou avant une décision lourde (format de fichier, contrat du cœur, modèle de données, offre gratuite / pro). Pour une demande ordinaire, l'agent `analyste` suffit.
argument-hint: "<demande ou plan à interroger>"
---

Sujet : $ARGUMENTS

Différence avec l'agent `analyste` (`CLAUDE.md`, « Analyser avant de développer ») : l'analyste rend toutes ses questions d'un coup, ici on les pose **une par une** et on va jusqu'aux choix de conception. Ne lance pas l'analyste en plus.

Ce skill demande un utilisateur présent. Dans une exécution sans interlocuteur (boucle, tâche planifiée), ne le lance pas : signale que la demande reste floue.

## 1. Chercher avant de demander

Lire ce qui répond déjà : `AGENTS.md`, `README.md`, `docs/02-specification-fonctionnelle.md`, `docs/05-roadmap.md`, les ADR de `docs/adr/` sur le sujet, `docs/04-ux.md` pour un écran, `docs/01-domaine-rgie.md` pour une règle, et le code concerné. Une réponse trouvée n'est pas une question : c'est un fait, cité avec son fichier. Une question réglementaire va à l'agent `expert-rgie`, pas à l'utilisateur. Un choix d'implémentation que l'utilisateur ne peut pas trancher se décide ici, dans les hypothèses.

## 2. Hypothèse de départ

En une phrase : ce que l'utilisateur veut, pour qui. Avec une confiance chiffrée et, sous 70 %, ce qui manque.

```
HYPOTHÈSE : …
CONFIANCE : ~40 % — manque : pour qui, ce qui est hors périmètre
```

## 3. L'arbre des décisions

Lister pour soi les décisions ouvertes et leurs dépendances. Poser d'abord celles dont les autres dépendent (pour qui et pourquoi, puis périmètre, puis modèle et données, puis écran, puis cas limites). Une décision dont la réponse ne change pas ce qu'on construit ne se pose pas. Quand une réponse ferme une branche, abandonner ses questions.

Deux temps :

- **L'intention** : pour qui, quel problème réel, à quoi on voit que c'est réussi, ce qui est hors périmètre.
- **Le plan**, une fois l'intention claire : où vit la donnée (un seul modèle, règle 1), quelle commande la modifie (règle 2), ce qui change sur l'unifilaire, le plan de position, le dossier PDF ; desktop et web pareils ou non ; offre gratuite ou pro ; fichier ancien, document vide, annulation. Dire tout de suite si la demande contredit une règle non négociable d'`AGENTS.md`.

## 4. Une question à la fois

```
Q : <une question, dans les mots d'un électricien, sans nom de fichier ni de type>
PROPOSITION : <réponse probable et pourquoi ; deux ou trois choix concrets si utile>
```

Attendre la réponse avant la suivante. Après chaque réponse, une ligne : ce qui a changé et la nouvelle confiance.

- Une réponse de principe (« propre », « moderne », « comme les autres logiciels ») se relance : « Si personne ne te demandait de te justifier, qu'est-ce que tu voudrais vraiment ? »
- « Comme tu veux » n'est pas une réponse : reposer avec deux choix.
- Proposer parfois une réponse qu'on pense fausse, pour vérifier que l'utilisateur ne fait pas qu'approuver.

## 5. Quand s'arrêter

On s'arrête quand on peut prédire ses réponses aux trois prochaines questions. Si après six ou sept questions la confiance ne monte pas, s'arrêter et le dire : il manque quelque chose de plus fondamental.

## 6. Note d'intention

Dans le format de l'analyste, en court :

- **Demande reformulée**, dans les mots de l'utilisateur.
- **Ce qui est déjà décidé**, avec les fichiers.
- **Réponses obtenues**, une ligne par question.
- **Hypothèses** retenues sans lui demander.
- **Périmètre** : dedans / **hors périmètre** (obligatoire) / plus tard.
- **Critères d'acceptation** : « quand …, alors … », côté cœur et côté écran.

Demander un « oui » explicite. « Ça me va », « vas-y » ou le silence ne suffisent pas : demander « quelque chose à corriger ? ». Corriger et redemander jusqu'au oui.

Après le oui : proposer la suite (développer, `/new-adr` si une décision durable a été prise), puis **s'arrêter** sans rien lancer. Ne rien écrire dans `docs/` sans accord.
