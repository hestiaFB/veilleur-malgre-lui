# Veilleur malgré lui — complément de Hestia Weather

[![release](https://img.shields.io/github/v/release/hestiaFB/veilleur-malgre-lui?include_prereleases&cacheSeconds=3600)](https://github.com/hestiaFB/veilleur-malgre-lui/releases)
[![Validate](https://github.com/hestiaFB/veilleur-malgre-lui/actions/workflows/validate.yml/badge.svg)](https://github.com/hestiaFB/veilleur-malgre-lui/actions/workflows/validate.yml)
[![HACS](https://img.shields.io/badge/HACS-Custom-orange)](https://hacs.xyz)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[![Sponsor](https://img.shields.io/badge/Sponsor-GitHub-ea4aaa?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/hestiaFB)
[![Buy me a coffee](https://img.shields.io/badge/Buy%20me%20a%20coffee-frankblemont-FFDD00?logo=buymeacoffee&logoColor=black)](https://www.buymeacoffee.com/frankblemont)
[![PayPal](https://img.shields.io/badge/PayPal-Donate-00457C?logo=paypal&logoColor=white)](https://paypal.me/frankblemont)

<img src="custom_components/hestia_keeper/brand/icon.png" alt="" width="96" align="right">

**Un gardien de phare ronchon n'a qu'une chose à faire : garder son phare allumé.** Tout s'acharne dessus. Au-dessus de son île, il fait le temps qu'il fait chez vous.

C'est un complément visuel de [Hestia Weather](https://github.com/hestiaFB/hestia-weather-integration) pour Home Assistant : une carte à regarder, rien de plus. *In English: The Reluctant Keeper.*

![L'île sous la pluie, le phare allumé et son gardien](docs/apercu.png)

## Ce que ça fait

- **Une carte** pour vos tableaux de bord : une petite histoire qui ne se répète pas, de jour comme de nuit, avec un bouton plein écran.
- **La vraie météo** : pluie, neige, vent, brouillard, orage et nuages suivent ceux de la maison. Le jour et la nuit aussi.
- **Une page** dans le panneau Hestia-FB, sous Météo, pour voir l'histoire en grand, savoir ce qui se joue et lancer la scène de votre choix.

Ce n'est pas une brique Hestia-FB de plus : il n'ajoute ni mesure, ni conseil, ni capteur. Il lit la météo et ne commande rien. Rien ne sort de chez vous.

Pas de Home Assistant ? Il existe aussi [en page web et en application](#sans-home-assistant).

## Un clin d'œil à Johnny Castaway

L'idée vient d'un souvenir d'enfance : **Johnny Castaway**, mon tout premier écran de veille, sorti en 1992. Un naufragé sur son île, et de petites histoires qu'on guettait pendant des heures. Le Veilleur lui rend hommage à sa façon : une autre île, un autre grincheux, et votre météo au-dessus. Son histoire, ses dessins et son code sont à lui.

*In English: this keeper is a tribute to Johnny Castaway, the 1992 screen saver I grew up with. Story, drawings and code are all original.*

## Ce qu'il faut

- Home Assistant **2026.7** ou plus récent.
- Un navigateur récent, avec WebGL.
- Pour la météo de l'île : **Hestia Weather** 4.2 ou plus récent, conseillé. Sans lui, une entité météo de Home Assistant.

## Installation

1. Ajoutez le dépôt avec ce bouton.

   [![Ouvrir dans HACS](https://my.home-assistant.io/badges/hacs_repository.svg)](https://my.home-assistant.io/redirect/hacs_repository/?owner=hestiaFB&repository=veilleur-malgre-lui&category=integration)
2. Installez-le : sur sa page, **Télécharger**.
3. Redémarrez Home Assistant.
4. **Paramètres → Appareils et services → Ajouter une intégration → Veilleur malgré lui.**
5. Sur un tableau de bord : **Ajouter une carte → Veilleur malgré lui**. La carte est fournie par l'intégration : rien d'autre à installer.

**Le bouton ne marche pas ?** Ajoutez le dépôt personnalisé `https://github.com/hestiaFB/veilleur-malgre-lui`, catégorie **Intégration**, puis reprenez à l'étape 2 :
- Home Assistant 2026.11 ou plus récent : dans le **Marketplace** (Paramètres → Marketplace). Il demande d'abord de relier un compte GitHub.
- Avant 2026.11 : dans HACS, ⋮ → **Dépôts personnalisés**.

## D'où vient la météo

| Vous avez | Le Veilleur lit |
|---|---|
| [Hestia Weather](https://github.com/hestiaFB/hestia-weather-integration) (4.2 ou plus récent) | le temps observé chez vous, votre pluviomètre, votre anémomètre, les éclairs proches et la vigilance. Depuis sa version 4.7, aussi les nuances : bruine, verglas, quelques flocons ou forte neige, brume, bancs de brouillard, ciel voilé |
| une autre météo | une entité météo de Home Assistant, au choix sur la page du Veilleur |
| rien | un ciel calme |

Avec plusieurs lieux dans Hestia Weather, chaque carte peut suivre le sien.

## La carte

| Réglage | Valeurs | Au départ |
|---|---|---|
| `place` | un lieu de Hestia Weather | celui de la page du Veilleur |
| `duration` | durée d'une scénette, de 1 à 5 minutes | 3 |
| `shape` | `screen` (remplit toute la place), `wide` (2:1), `photo` (4:3), `square` (carré) : ces trois-là gardent leur forme, centrée | `screen` |
| `quality` | `smooth` (60 images par seconde), `balanced` (30), `light` (20, pour une tablette modeste) | `balanced` |
| `infos` | `true` : l'heure, le bulletin du jour et le temps du moment, écrits en haut de la scène | `false` |
| `glass_effect` | `true` : verre dépoli dans le cadre « En ce moment ». Le flou demande beaucoup de ressources : à éviter sur un appareil lent | `false` |

Le bulletin vient de Hestia Weather. La mini et la maxi du jour demandent sa version 4.6. Dans une petite carte, seuls l'heure et le temps du moment s'affichent.

L'histoire se met en pause quand la carte n'est pas à l'écran.

Le petit cœur, en bas à gauche, ouvre la page de soutien au projet.

## Sans Home Assistant

| Sur | Comment |
|---|---|
| **Tout navigateur** | Ouvrez [hestiafb.github.io/veilleur-malgre-lui](https://hestiafb.github.io/veilleur-malgre-lui/). Le navigateur propose de l'installer ; il marche ensuite sans connexion. Ou en un seul fichier, à ouvrir d'un double-clic : [Veilleur-page-web.html](https://github.com/hestiaFB/veilleur-malgre-lui/releases/latest/download/Veilleur-page-web.html). |
| **iPhone, iPad** | La même page dans Safari : bouton **Partager → Sur l'écran d'accueil**. |
| **Mac** | La même page dans Safari : **Fichier → Ajouter au Dock**. |
| **Windows 10 et 11** | [Veilleur-windows-installateur.exe](https://github.com/hestiaFB/veilleur-malgre-lui/releases/latest/download/Veilleur-windows-installateur.exe). Il peut devenir votre écran de veille. Windows prévient que l'éditeur est inconnu : **Informations complémentaires → Exécuter quand même**. |
| **Linux** | [Veilleur-linux.tar.gz](https://github.com/hestiaFB/veilleur-malgre-lui/releases/latest/download/Veilleur-linux.tar.gz), puis `sh installer.sh`. En écran de veille après 10 minutes : `sh installer.sh --veille 10`. |
| **Android 7 ou plus récent** | [Veilleur-android.apk](https://github.com/hestiaFB/veilleur-malgre-lui/releases/latest/download/Veilleur-android.apk). Android demande d'autoriser l'installation. Écran de veille : **Paramètres → Affichage → Économiseur d'écran**. |

Au premier lancement, choisissez votre ville. L'option **Météo au-dessus de la scène**, dans les réglages, affiche l'heure, le bulletin du jour et le temps du moment, comme la carte. La météo vient d'[Open-Meteo.com](https://open-meteo.com/) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.fr)), demandée toutes les quinze minutes. Il ne reçoit que la ville cherchée et l'endroit choisi, arrondi à un kilomètre. Sans ville, rien n'est envoyé et le Veilleur invente son temps.

Il n'y a ni vigilance officielle ni station chez vous ici : pour ça, il faut Home Assistant et Hestia Weather.

## Comment se compose une scénette

1. **Son quotidien**, les trois quarts du temps : le registre, la pêche, les crêpes, une partie de dames avec la mouette…
2. **De petites pannes** : une ampoule qui claque, un canard géant qui s'appuie. Il s'énerve, il répare, il reprend.
3. **Une grosse catastrophe**, à la fin. Celle-là, il ne la répare pas. Mais une fois sur trois, le phare tient, et un feu d'artifice le fête.

Des événements s'y ajoutent au hasard : la même scène ne se passe pas toujours pareil. Et une histoire sur quinze cache une scène rare.

Certaines scénettes attendent leur temps, celui qu'il fait chez vous : la neige, la pluie, l'orage, le gel, un arc-en-ciel après l'averse… D'autres attendent leur jour : de la Chandeleur au Nouvel An, l'île se décore pour chaque fête. Et elle change avec les saisons. Entre deux ennuis, il se fabrique aussi une radio, pour appeler à l'aide. Ça ne marche jamais comme prévu.

En vigilance orange ou rouge, aucune ne plaisante avec le danger du moment.

## Développer

| Dossier | Rôle |
|---|---|
| `jeu/` | le jeu, en Rust. `sh jeu/web/construire.sh` le compile pour l'intégration |
| `custom_components/hestia_keeper/` | l'intégration |
| `card/`, `frontend/` | la carte et la page du panneau |
| `applications/` | Linux, Windows et Android, et leurs essais |

## Licence

[MIT](LICENSE). Les dessins, l'histoire et le code ont été faits pour ce projet. Les bibliothèques du jeu et leurs licences : [LICENCES-TIERS.md](jeu/LICENCES-TIERS.md).
