# Changelog

## 1.12.1

Des pages qui s'ouvrent, même avec beaucoup d'événements.

* La page de réglage s'ouvre aussi quand vous avez beaucoup d'événements, ou quand plusieurs n'ont pas encore de lieu.
* Dans le livret, la liste s'affiche aussi avec beaucoup d'événements qui reviennent plusieurs fois par semaine.
* Rien à refaire de votre côté : vos événements et leurs textes ne changent pas.

## 1.12.0

Les champs masqués du livret restent privés.

* Un champ que le livret ne montre pas, comme votre numéro quand « Afficher mon numéro » est décoché, reste privé pour les outils qui lisent le livret.

## 1.11.4

Les messages du formulaire dans toutes les langues.

* Les erreurs sous les champs et les points à compléter avant publication s'affichent dans la langue de l'hôte, plus seulement en français ou en anglais.

## 1.11.2

Les rendez-vous de la démo, ce soir et demain.

* Les démos datent leurs rendez-vous en relatif (demain, ce soir, demain matin) : plus de nom de jour juste par hasard.
* Après le départ, la démo montre les rendez-vous de la veille.

## 1.11.0

Le jour de chaque événement, dit comme on le dit.

* Chaque événement dit son jour : « Demain à 20:30 », « Samedi à 10:00 », puis la date au-delà de la semaine.
* Le badge du jour dit « Ce soir » à partir de 18 h, « Aujourd'hui » avant : un concert à 11 h ne passe plus pour une soirée.
* Un événement qui revient chaque semaine montre sa prochaine date, plus celle du début du séjour, et la liste suit l'ordre des dates.
* L'aperçu public et la démo datent leurs trois rendez-vous ce soir, demain et samedi.

## 1.10.5

La voiture pour les événements éloignés.

* Au-delà de 45 minutes de marche, la fiche d'un événement donne le temps en voiture plutôt qu'à pied.
* L'aperçu public et la démo montrent trois rendez-vous réels d'Antibes, chacun avec sa fiche et sa place exacte sur la carte.

## 1.10.4

Un événement tapé sur la carte ouvre sa fiche.

* Sur la carte du livret, toucher un événement ouvre sa fiche plutôt que la liste de tous les événements.
* L'aperçu public place l'événement d'exemple près du logement de démonstration, au Cap d'Antibes.

## 1.10.1

Montée technique.

* Le module passe à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.10.0

Vos événements en tableau et en calendrier, et un lieu toujours sur la carte.

* Vos événements se rangent dans un tableau trié par date ; l'onglet « Calendrier des événements » les montre mois par mois, avec ceux d'OpenAgenda.
* « Quand » se saisit par un jour et des heures de début et de fin ; un événement doit être placé sur la carte, dans un rayon de 1 à 50 km.
* « Ajouter les événements publics » ajoute ou retire d'un geste ceux d'OpenAgenda ; le livret puise dans les 100 prochains, au lieu de 12.
* Un doublon (même nom à une heure près, même lieu) est signalé en tête du calendrier ; les statistiques comptent les événements consultés.
* Les identifiants et codes du module sont désormais tirés au hasard par la plateforme : ils ne peuvent plus se répéter ni se deviner.

## 1.9.0

Des jours au choix, et des dates choisies.

* Un événement hebdomadaire peut avoir lieu plusieurs jours : le livret écrit « Tous les mardis et jeudis » et montre le prochain.
* Nouvelle répétition « Dates choisies » : la date de début et une liste de dates, la prochaine s'affiche pendant le séjour.
* Les jours et les dates se comptent à l'heure du logement, changement d'heure compris.
* Un événement sans jour choisi garde le jour de sa date de début ; un avertissement invite à cocher les jours.
* Plus de cinq conseils sur un événement donnent un avertissement, sans bloquer la publication.

## 1.8.0

« Ce soir », un rayon resserré, et un état vide qui parle du séjour.

* Sur la Carte du livret, les événements se rangent toujours sous « Événements ».
* Rayon de 15 km par défaut, de 1 à 50 km ; un rayon déjà enregistré hors de ces bornes est signalé sous le champ, sans bloquer la publication.
* Badge « Ce soir » sur les événements du jour, à l'heure du logement.
* Sans événement pendant le séjour, le livret affiche « Rien de prévu pendant votre séjour ».
* Un conseil de plus de 120 caractères est signalé ; un lieu au-delà du rayon donne un avertissement.

## 1.7.0

Événements récurrents et annulés.

* Un événement peut se répéter chaque semaine ou chaque mois : le livret montre la prochaine date pendant le séjour.
* « Toute la journée » masque l'heure ; « Annulé » affiche un badge et retire le lien.
* Jusqu'à 50 événements ; une fin avant le début ou un lien sans https bloquent la publication.

## 1.6.0

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.5.2

Les événements du séjour, et rien d'autre.

* Les événements sont bornés au séjour, de la veille de l'arrivée au lendemain du départ : la liste proposait des dates où personne n'est là.
* Un voyageur qui prépare sa valise trois semaines avant ne lit plus l'agenda d'une semaine qui ne le concerne pas.

## 1.5.1

Correctif interne.

* La tuile avant l'arrivée a maintenant sa propre adresse : elle ne partage plus celle des autres modules.

## 1.5.0

L'accès, dit avant d'y aller.

* Nouveau champ par événement : l'accès et l'accessibilité du lieu.
* Le voyageur le lit sur sa propre carte, avant « Bon à savoir » — et pas au milieu des conseils.

## 1.4.1

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.4.0

Une fiche par événement.

* La fiche montre la photo, l'heure, le lieu, la durée, le prix, la marche, le plan et vos conseils.
* « Ajouter à mon agenda » et « Itinéraire » au bas de la fiche.
* Le prochain événement passe en vedette sur la carte d'accueil, les suivants sous « Ensuite ».
* Côté hôte : fin, prix, description, conseils, photo, et le lieu posé sur la carte.

## 1.3.0

Le formulaire dessine les événements saisis.

* L'onglet de l'hôte n'affiche plus six emplacements vides : il dessine ce qui est saisi, et un bouton ajoute la ligne suivante.

## 1.2.0

L'agenda local dans la langue du voyageur.

* Tous les textes que lit le voyageur existent dans les dix langues du sélecteur du livret.

## 1.0.0 (2026-09-29)

Première version stable. Ce qui se passe autour du logement cette semaine, trouvé automatiquement, sans que l'hôte tienne un agenda.

* Le voyageur voit les prochains concerts, sorties et rendez-vous locaux autour du logement, avec une carte quand le lieu est connu.
* Les événements sont trouvés automatiquement dans un rayon fixé par l'hôte, de 10 à 100 km.
* L'hôte peut ajouter jusqu'à six événements à la main, et une mention sous la liste.
* L'agenda des événements locaux vient de Portaki ; l'hôte n'a rien à connecter.
