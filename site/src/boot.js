// Chargé avant le premier affichage : dit aux styles que le script tourne. Sans script, la page montre tout d'emblée
// (les quatre étapes l'une sous l'autre, le fil tracé en entier) ; avec lui, site.js déplie et anime.
document.documentElement.classList.add('js');
