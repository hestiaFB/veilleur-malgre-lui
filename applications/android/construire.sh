#!/bin/sh
# Fabrique l'application Android, avec les seuls outils du SDK :  sh construire.sh 1.5.0
# D'abord la page web (sh jeu/web/construire.sh) : l'application l'embarque. Résultat : sortie/Veilleur-android.apk
#
# La signature : ANDROID_CLE (un fichier .p12 en base64) et ANDROID_CLE_MOT, les secrets du dépôt. Sans eux, une clé d'essai jetable :
# Android refuse alors de mettre à jour l'application, il faut l'enlever d'abord. Voir LISEZMOI.md.
set -eu
cd "$(dirname "$0")"
version="$1"
code=$(echo "$version" | awk -F '[.a-z]' '{ print $1 * 10000 + $2 * 100 + $3 }')
sdk="${ANDROID_HOME:?ANDROID_HOME : le dossier du SDK Android}"
outils=$(ls -d "$sdk"/build-tools/[0-9]* | grep -v -- - | sort -V | tail -1)
socle="$sdk/platforms/android-36/android.jar"
[ -f ../../jeu/web/site/index.html ] || { echo "La page web manque : sh jeu/web/construire.sh" >&2; exit 1; }
rm -rf sortie && mkdir -p sortie/page sortie/classes sortie/dex
cp ../../jeu/web/site/index.html ../../jeu/web/site/veilleur.wasm ../../jeu/web/site/*.png ../../jeu/web/site/LICENCES-TIERS.txt sortie/page/
"$outils/aapt2" compile --dir res -o sortie/res.zip
"$outils/aapt2" link -I "$socle" --manifest AndroidManifest.xml -A sortie/page --min-sdk-version 24 --target-sdk-version 36 \
  --version-code "$code" --version-name "$version" -o sortie/nu.apk sortie/res.zip
javac -Xlint:all,-options,-serial -Werror --release 11 -classpath "$socle" -d sortie/classes src/io/github/hestiafb/veilleur/*.java
"$outils/d8" --release --lib "$socle" --min-api 24 --output sortie/dex sortie/classes/io/github/hestiafb/veilleur/*.class
(cd sortie/dex && zip -q ../nu.apk classes.dex)
"$outils/zipalign" -f 4 sortie/nu.apk sortie/aligne.apk
cle=$(mktemp -d); trap 'rm -rf "$cle"' EXIT
if [ -n "${ANDROID_CLE:-}" ]; then
  printf %s "$ANDROID_CLE" | base64 -d > "$cle/cle.p12"; mot="$ANDROID_CLE_MOT"
else
  echo "Pas de clé ANDROID_CLE : signée avec une clé d'essai jetable."
  mot=essai-jetable
  keytool -genkeypair -keystore "$cle/cle.p12" -storetype PKCS12 -storepass "$mot" -alias veilleur -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Veilleur, essai"
fi
MOT="$mot" "$outils/apksigner" sign --ks "$cle/cle.p12" --ks-type PKCS12 --ks-pass env:MOT --out sortie/Veilleur-android.apk sortie/aligne.apk
"$outils/apksigner" verify --print-certs sortie/Veilleur-android.apk
ls -l sortie/Veilleur-android.apk
