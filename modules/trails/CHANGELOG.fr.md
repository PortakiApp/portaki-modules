# Changelog

## 0.10.2

Les mesures de vos itinéraires s'enregistrent.

* Une distance, un dénivelé, une durée ou une position saisis dans la fiche d'un itinéraire ne mettent plus le module en panne.
* Rien à refaire de votre côté : vos itinéraires déjà enregistrés ne changent pas.

## 0.10.1

Les longues traces GPX s'affichent.

* La fiche d'un itinéraire s'ouvre aussi quand sa trace GPX est longue, et votre page de réglage aussi avec beaucoup d'itinéraires.
* Une trace qui contient certaines lettres rares est lue comme les autres.
* Rien à refaire de votre côté : vos itinéraires et leurs mesures ne changent pas.

## 0.10.0

Les champs masqués du livret restent privés.

* Un champ que le livret ne montre pas, comme votre numéro quand « Afficher mon numéro » est décoché, reste privé pour les outils qui lisent le livret.

## 0.9.9

Les messages du formulaire dans toutes les langues.

* Les erreurs sous les champs et les points à compléter avant publication s'affichent dans la langue de l'hôte, plus seulement en français ou en anglais.

## 0.9.5

Des balades vraiment autour du logement de démonstration.

* L'aperçu public et la démo montrent trois balades du Cap d'Antibes et du vieil Antibes, au lieu d'un sommet à 23 km. Rien ne change pour l'hôte.

## 0.9.4

Un itinéraire tapé sur la carte ouvre sa fiche.

* Sur la carte du livret, toucher un départ de randonnée ouvre la fiche de cet itinéraire.
* L'aperçu public mesure les départs depuis le logement de démonstration, au Cap d'Antibes.

## 0.9.2

La trace GPX enfin lue.

* La trace GPX déposée est enfin lue : distance, dénivelé, départ et tracé s'affichent ; le module demande l'accès à vos fichiers déposés.

## 0.9.1

Montée technique.

* Le module passe à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 0.9.0

Vos itinéraires en tableau, et une trace qui remplit le reste.

* Vos itinéraires se rangent dans un tableau à glisser : les deux premiers vont sur la carte d'accueil, chacun s'ouvre dans un panneau.
* La trace GPX propose le nom, la distance, le dénivelé, la durée et le départ ; « Recalculer depuis la trace » les reprend.
* Durée en heures et minutes, saison en JJ/MM, dénivelé sans altitude ; cinq conseils « Avant de partir » ; mesures corrigées signalées.
* Les statistiques du logement comptent les itinéraires consultés par vos voyageurs sur la période.
* Les identifiants et codes du module sont désormais tirés au hasard par la plateforme : ils ne peuvent plus se répéter ni se deviner.

## 0.8.0

Les randonnées sur la page publique du logement.

* Nouvelle carte « Page publique » : 2 à 4 itinéraires avec photo, niveau et mesures ; jamais la trace GPX, le lien ni le départ.
* Un départ à moins de 300 m du logement s'y annonce « Départ du logement », sans adresse ni position.
* Une trace ne remplace plus le type choisi ; sans retour au départ, elle propose un aller-retour, et la tuile « Type » revient.
* Une trace GPX invalide ou de plus de 5 Mo bloque la publication, comme un départ placé à plus de 100 km du logement.
* Chaque itinéraire peut avoir une saison, avec un badge « Hors saison » ; un aller simple montre son arrivée et le retour à prévoir.

## 0.7.0

Aller simple et bornes des mesures.

* Un itinéraire peut être un aller simple.
* Jusqu'à 30 itinéraires ; durée, distance et dénivelé hors bornes sont signalés sous le champ.
* Un niveau manquant bloque la publication ; un départ sans position déclenche un avertissement.

## 0.6.0

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 0.5.3

Pas de filtre quand il n'y a qu'un niveau.

* La carte d'accueil posait une pastille de niveau même quand tous les itinéraires partagent le même : elle répétait ce que chaque rangée dit déjà.
* Le niveau reste en fin de rangée, là où il se lit.

## 0.5.2

Correction de la vitrine.

* L'exemple montré dans la vitrine du module nomme et situe correctement le logement ; rien ne change pour l'hôte ni pour le voyageur.

## 0.5.1

Montée technique.

* Le module est passé à la dernière base technique de Portaki ; rien ne change pour l'hôte ni pour le voyageur.

## 0.5.0

Les mesures viennent de la trace.

* « Lire les mesures de la trace » remplit la distance, le dénivelé et le type depuis le GPX déposé.
* Les valeurs restent modifiables : la trace propose, vous décidez.
* Une trace illisible ne change rien — vos mesures restent celles que vous avez saisies.
* Au-delà de huit itinéraires, la liste gagne un filtre par niveau.

## 0.4.0

Le tracé, et la photo.

* Le tracé du GPX que vous déposez se dessine sur le plan de la fiche.
* Le voyageur télécharge la trace pour l'ouvrir dans son application de randonnée.
* Chaque itinéraire peut porter une photo, en tête de sa fiche.

## 0.3.0

Trois mesures, trois repères.

* La distance porte une boussole et le dénivelé une flèche : les trois mesures se distinguent d'un coup d'œil.

## 0.1.0

Première version. Les randonnées que vous conseillez, classées par niveau — et les trois mesures
qui font qu'un voyageur en choisit une plutôt qu'une autre.

* Trois niveaux seulement, les mêmes partout : facile, moyen, sportif. Affichés en forme et en texte (▲, ▲▲, ▲▲▲), jamais en couleur — une difficulté n'est pas une alerte.
* La fiche donne la durée, la distance, le dénivelé et le type, le plan du départ, et le bouton qui ouvre la trace chez Visorando ou l'IGN.
* Quand le départ n'est pas devant le logement, un second bouton y emmène le voyageur.
* Les départs posent leurs repères sur la Carte du livret.
