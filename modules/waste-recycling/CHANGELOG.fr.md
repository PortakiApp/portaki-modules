# Changelog

## 1.13.3

Au départ, le module ne demande plus de sortir le bac.

* Quand la collecte tombe le jour du départ ou le lendemain, le message du livret et de l'e-mail donne seulement le jour.
* « Sortez les bacs » ne s'affiche plus si la collecte tombe après le départ, ou si « Rappel dans À venir » est activé.
* Une « Consigne de sortie » déjà écrite reste affichée, telle quelle : relisez-la si vous louez sur Airbnb.

## 1.13.2

L'écran s'ouvre même avec des lignes inachevées.

* Plusieurs bacs ou points de collecte laissés vides n'empêchent plus l'écran de s'ouvrir : vous pouvez les compléter ou les retirer.
* Rien à refaire de votre côté : vos réglages enregistrés ne changent pas.

## 1.13.1

La position de vos points de collecte s'enregistre.

* Une latitude ou une longitude saisie dans la fiche d'un point de collecte ne met plus le module en panne.
* Rien à refaire de votre côté : vos points de collecte déjà enregistrés ne changent pas.

## 1.13.0

Les champs masqués du livret restent privés.

* Un champ que le livret ne montre pas, comme votre numéro quand « Afficher mon numéro » est décoché, reste privé pour les outils qui lisent le livret.

## 1.12.9

Les messages du formulaire dans toutes les langues.

* Les erreurs sous les champs et les points à compléter avant publication s'affichent dans la langue de l'hôte, plus seulement en français ou en anglais.

## 1.12.7

La démo annonce la collecte du jour.

* L'aperçu public et la démo annoncent « Collecte aujourd'hui » au lieu d'un jour nommé, juste quel que soit le jour où on les ouvre.

## 1.12.1

Montée technique.

* Le module passe à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.12.0

Les réglages Tri & déchets redessinés.

* La page tient en cinq cartes : Collecte, Bacs, Local poubelles, Points d'apport, Composteur ; ce qui dépend d'un interrupteur se masque avec lui.
* Chaque bac choisit sa couleur parmi huit, nommées ; sans nom, il s'appelle « Bac jaune », et le livret écrit la couleur à côté de la pastille.
* Le code du local suit le calendrier de révélation d'Accès ; ses horaires se saisissent en plage, 07:00 – 21:00.
* Les points d'apport s'affichent sur une carte ; le composteur propose ses listes « À mettre » et « À ne pas mettre ».
* La tâche « Sortir les bacs » nomme les bacs ramassés le lendemain : « Bac jaune · collecte demain matin ».

## 1.11.1

Montée technique.

* Les identifiants et codes du module sont désormais tirés au hasard par la plateforme : ils ne peuvent plus se répéter ni se deviner.

## 1.11.0

Un rappel pour sortir les bacs, et le local poubelles sur la carte.

* Si vous sortez les bacs vous-même, une tâche « Sortir les bacs » apparaît dans À venir la veille de chaque collecte.
* Épinglez le local poubelles : il apparaît sur la carte du livret, et la publication avertit s'il est à plus de 500 m.
* Chaque bac peut porter une consigne, « Pas de verre » par exemple, affichée sous lui dans le livret.
* Textes trop longs et points d'apport à plus de 20 km avertissent à la publication, sans la bloquer.

## 1.10.0

Les jours de collecte par bac, et le code du local poubelles protégé.

* Cochez les jours de collecte de chaque bac : le livret les affiche sous le bac et annonce la prochaine collecte.
* Un bac sans jour de collecte déclenche un avertissement à la publication.
* Le code du local poubelles est chiffré et suit la révélation des codes d'accès : visible dès la veille de l'arrivée à 16 h.
* Le composteur et le tri sélectif s'ajoutent aux équipements de la page du logement, d'après vos jours de collecte et vos points d'apport, sans adresse.

## 1.9.0

Collecte, local et points d'apport.

* Indiquez s'il y a un ramassage devant le logement, et quand sortir les bacs.
* Le local poubelles a sa carte, avec son emplacement ; huit couleurs de bacs.
* Les points d'apport acceptent aussi le textile et les piles, et demandent leur position.
* Sans aucune information de tri, la publication avertit sans bloquer.

## 1.8.0

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.7.2

Trois bacs sur la carte, et le chemin vers le reste.

* La carte d'accueil montre trois bacs et renvoie vers la liste complète : elle les déroulait tous, jusqu'à huit rangées.
* Le bouton apparaît aussi quand il reste un local à poubelles ou des bacs masqués à voir.

## 1.7.1

Les bacs, comme la maquette les dessine.

* Chaque bac est une rangée : son nom en titre, ce qui y va en dessous. Les deux tenaient sur une seule ligne, du même poids.
* Les bacs sont groupés dans leur bloc « Les bacs », au lieu de flotter entre deux blocs encadrés.
* Le bandeau de collecte retrouve son bleu d'information : il sortait en gris.
* La carte renvoie à « Où déposer mes déchets ? » plutôt que de recopier les points d'apport sous les bacs.
* Sans bacs, elle garde les points et le composteur — un bouton seul n'aurait rien dit.

## 1.7.0

Le local poubelles, en entier.

* Deux nouveaux champs : le code de la porte du local et ses heures d'accès.
* Le voyageur les lit avant le chemin — un local fermé arrête le trajet avant qu'il commence.
* Le code se copie d'un geste, devant le digicode.
* Corrigé : un hôte qui n'avait renseigné que le local n'obtenait aucune carte.

## 1.6.1

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 1.6.0

Où sont les poubelles.

* « Dans le logement » dit où chaque bac se trouve — sous l'évier, dans le placard de l'entrée.
* « Le local poubelles » donne le chemin, numéroté.
* Les deux viennent avant les bacs : on cherche la poubelle avant d'apprendre ce qui va dedans.

## 1.5.0

Le formulaire dessine les bacs saisis.

* L'onglet de l'hôte n'affiche plus six emplacements vides : il dessine ce qui est saisi, et un bouton ajoute la ligne suivante.

## 1.4.0

Les points de collecte, le compost, et un seul bloc dans l'e-mail.

* Les points de collecte et le compost complètent le tri, avec leur emplacement.
* Le tri tient en un seul bloc dans l'e-mail du lendemain du départ.
* Tous les textes que lit le voyageur existent dans les dix langues du sélecteur du livret.

## 1.0.0 (2026-09-29)

Première version stable. Quel bac prend quoi, et quel matin le sortir — les deux questions que tous les voyageurs ratent.

* Le voyageur voit chaque bac avec sa couleur et ce qu'on y jette.
* Les jours de collecte sont indiqués, pour sortir les bacs le bon matin.
* L'hôte décrit jusqu'à six bacs et les jours de collecte depuis un onglet Tri.
