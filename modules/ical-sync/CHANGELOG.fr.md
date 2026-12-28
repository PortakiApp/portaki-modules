# Changelog

## 1.9.0

Un seul rappel par conflit de dates.

* Quand plusieurs séjours se chevauchent, À venir montre un seul rappel par période, au lieu d'un pour chaque paire de séjours.
* À partir de trois séjours, le rappel donne leur nombre et jusqu'à trois noms de voyageurs. Pour deux séjours, il ne change pas.
* Les statistiques comptent les conflits de la même façon : leur nombre peut baisser sans qu'aucun séjour ait changé.
* Rien à régler. Comme avant, le rappel disparaît quand les séjours ne se chevauchent plus.

## 1.8.9

Les messages du formulaire dans toutes les langues.

* Les erreurs sous les champs et les points à compléter avant publication s'affichent dans la langue de l'hôte, plus seulement en français ou en anglais.

## 1.8.2

Montée technique.

* Le module passe à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.8.1

Les liens de vos calendriers restent réservés à la synchro.

* Les liens de vos calendriers ne sont remis qu'à la synchro de Portaki, jamais à un voyageur.

## 1.8.0

Vos calendriers en tableau, leurs liens gardés secrets.

* Vos calendriers dans un tableau, dix au plus : nom, lien masqué, état du flux et plateforme ; chacun s'ouvre dans une fenêtre.
* Le lien d'un calendrier est chiffré et ne s'affiche plus jamais en entier ; la plateforme est détectée depuis le lien.
* Séjours sans e-mail : créez-les et soyez prévenu, ou ne les créez pas tant que le flux ne porte pas l'e-mail.
* La carte Import donne la fréquence de votre plan, la dernière synchro et le nombre de séjours importés.
* Les identifiants et codes du module sont désormais tirés au hasard par la plateforme : ils ne peuvent plus se répéter ni se deviner.

## 1.7.0

Calendriers vérifiés, séjours et tâches.

* Sans calendrier, la publication est bloquée : « Ajoutez au moins un calendrier. »
* Un lien illisible trois synchros de suite est signalé : « Ce lien ne renvoie pas un calendrier .ics valide. »
* La fiche du séjour dit d'où il vient, quand il a été mis à jour, et s'il manque l'e-mail du voyageur.
* À venir montre les conflits de dates et les calendriers injoignables depuis 2 jours.

## 1.6.0

Suspendre un calendrier.

* Un calendrier peut être suspendu sans perdre son lien : il n'est plus relevé.
* Jusqu'à 10 calendriers ; un lien sans https est signalé sous le champ.

## 1.5.0

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.4.1

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.4.0

Mise à jour technique.

* Aucun changement visible : le module suit la version du socle commun aux modules.

## 1.3.0

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.2.0

L'import de calendrier dans la langue de l'hôte et du voyageur.

* Tous les textes que lit le voyageur existent dans les dix langues du sélecteur du livret.

## 1.0.0 (2026-09-29)

Première version stable. Les réservations arrivent seules dans Portaki, importées des calendriers que l'hôte tient déjà.

* Les séjours sont créés puis mis à jour automatiquement depuis les calendriers des plateformes de l'hôte.
* L'hôte colle les liens d'export .ics d'Airbnb, Booking.com, Abritel/Vrbo, Google Agenda ou de tout autre calendrier.
* Une carte montre l'historique des synchronisations, et un e-mail signale un calendrier injoignable ou de nouveaux séjours.
* Rien n'apparaît dans le livret ; la fréquence de synchronisation dépend de votre plan Portaki.
