#!/bin/sh
# The installed Linux application, with a town already chosen:  xvfb-run sh linux.sh folder-for-the-pictures
# It must draw its settings and bring back the weather; as a screen saver it must fill the screen.
set -eu
images="$1"; mkdir -p "$images"
config="${XDG_CONFIG_HOME:-$HOME/.config}/veilleur"; releve="${XDG_DATA_HOME:-$HOME/.local/share}/veilleur/releve.ron"
programme="$HOME/.local/opt/veilleur/veilleur"
mkdir -p "$config"; echo '(lieu: Some((nom: "Brest", lat: 48.39, lon: -4.49)), duree: 3, infos: true)' > "$config/reglages.ron"
# Share of the picture painted in one colour, in thousandths.
part() { convert "$1" -fill black +opaque "$2" -fill white -opaque "$2" -colorspace gray -format '%[fx:int(1000*mean)]' info:; }
rm -f "$releve"; "$programme" --reglages & p=$!
i=0; until [ -s "$releve" ] || [ $i -ge 60 ]; do i=$((i + 1)); sleep 1; done
echo "Relevé au bout de $i s : $(cat "$releve")"
sleep 3; import -window root "$images/linux-reglages.png"; kill $p; wait $p 2>/dev/null || true
grep -q "degres" "$releve"
papier=$(part "$images/linux-reglages.png" '#FFFCF6'); echo "Cadre des réglages : $papier millièmes de l'image"
[ "$papier" -gt 50 ]
"$programme" --veille & p=$!
sleep 10; import -window root "$images/linux-veille.png"
kill -0 $p; kill $p; wait $p 2>/dev/null || true
couleurs=$(convert "$images/linux-veille.png" -format %k info:); echo "Écran de veille : $couleurs couleurs"
[ "$couleurs" -gt 2000 ] && [ "$(part "$images/linux-veille.png" '#FFFCF6')" -lt 5 ]
echo "Tout est bon."
