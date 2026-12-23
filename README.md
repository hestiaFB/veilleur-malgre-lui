# Veilleur malgré lui

*The Reluctant Keeper* · un complément visuel de [Hestia Weather](https://github.com/hestiaFB/hestia-weather-integration) pour Home Assistant

Un gardien de phare ronchon n'a qu'une chose à faire : garder son phare allumé. Tout s'acharne dessus. Au-dessus de son île, il fait le temps qu'il fait chez vous.

![L'île sous la pluie](docs/apercu.png)

> **En bêta.**

## Ce que ça fait

- **Une carte** pour vos tableaux de bord : une petite histoire qui ne se répète pas, de jour comme de nuit, avec un bouton plein écran.
- **La vraie météo** : pluie, neige, vent, brouillard, orage et nuages suivent ceux de la maison. Le jour et la nuit aussi.
- **Une page** dans le panneau Hestia-FB, sous Météo, pour voir l'histoire en grand et lancer la saynète de votre choix.

Ce n'est pas une brique Hestia-FB de plus : il n'ajoute ni mesure, ni conseil, ni capteur. Il lit la météo et ne commande rien. Rien ne sort de chez vous.

## Installer

1. Dans HACS, menu ⋮, « Dépôts personnalisés » : ajoutez `https://github.com/hestiaFB/veilleur-malgre-lui`, type « Intégration ».
2. Installez « Veilleur malgré lui », puis redémarrez Home Assistant.
3. Paramètres → Appareils et services → Ajouter une intégration → « Veilleur malgré lui ».
4. Sur un tableau de bord : Ajouter une carte → « Veilleur malgré lui ».

## D'où vient la météo

| Vous avez | Le Veilleur lit |
|---|---|
| [Hestia Weather](https://github.com/hestiaFB/hestia-weather-integration) (4.2 ou plus récent) | le temps observé chez vous, votre pluviomètre, votre anémomètre, les éclairs proches et la vigilance |
| une autre météo | une entité météo de Home Assistant, au choix sur la page du Veilleur |
| rien | un ciel calme |

Avec plusieurs lieux dans Hestia Weather, chaque carte peut suivre le sien.

## La carte

| Réglage | Valeurs | Au départ |
|---|---|---|
| `place` | un lieu de Hestia Weather | celui de la page du Veilleur |
| `duration` | durée d'une scénette, de 1 à 5 minutes | 3 |
| `shape` | `wide`, `screen`, `photo`, `square` | `screen` |
| `quality` | `smooth` (60 images par seconde), `balanced` (30), `light` (20, pour une tablette modeste) | `balanced` |

L'histoire se met en pause quand la carte n'est pas à l'écran. Il faut un navigateur récent, avec WebGL.

## Comment se compose une scénette

1. **Son quotidien**, les trois quarts du temps : le registre, la pêche, les crêpes, une partie de dames avec la mouette…
2. **De petites pannes** : une ampoule qui claque, un canard géant qui s'appuie. Il s'énerve, il répare, il reprend.
3. **Une seule grosse catastrophe**, à la fin. Celle-là, il ne la répare pas.

En vigilance orange ou rouge, le vent et la foudre ne servent plus de gag.

## Développer

| Dossier | Rôle |
|---|---|
| `jeu/` | le jeu, en Rust. `sh jeu/web/construire.sh` le compile pour l'intégration |
| `custom_components/hestia_keeper/` | l'intégration |
| `card/`, `frontend/` | la carte et la page du panneau |

## Licence

[MIT](LICENSE). Les dessins, l'histoire et le code ont été faits pour ce projet. Les bibliothèques du jeu et leurs licences : [LICENCES-TIERS.md](jeu/LICENCES-TIERS.md).
