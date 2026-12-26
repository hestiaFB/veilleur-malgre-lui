# L'application Android

La page web du Veilleur dans une application, avec un écran de veille Android. Deux petits fichiers Java suffisent, sans Gradle ni bibliothèque : `sh construire.sh <version>` se sert des outils du SDK.

- **Droit demandé** : internet, pour la météo. Rien d'autre.
- **Android 7 ou plus récent**, avec un WebView à jour.
- **Écran de veille** : Paramètres → Affichage → Économiseur d'écran → Veilleur malgré lui.

## La clé de signature

Android n'accepte une mise à jour que si elle est signée avec la même clé. La clé vit dans deux secrets du dépôt, jamais dans le code. À faire une seule fois, sur votre ordinateur :

```
keytool -genkeypair -keystore veilleur.p12 -storetype PKCS12 -alias veilleur -keyalg RSA -keysize 4096 -validity 20000 -dname "CN=hestiaFB"
base64 -w0 veilleur.p12
```

La première commande demande un mot de passe à choisir. Puis, sur GitHub, **Settings → Secrets and variables → Actions → New repository secret** :

| Secret | Valeur |
|---|---|
| `ANDROID_CLE` | la longue ligne affichée par la seconde commande |
| `ANDROID_CLE_MOT` | le mot de passe choisi |

Gardez `veilleur.p12` et son mot de passe en lieu sûr : sans eux, plus aucune mise à jour n'est possible. Sans ces secrets, l'application est signée avec une clé d'essai, différente à chaque fois : il faut alors l'enlever avant d'installer la suivante.
