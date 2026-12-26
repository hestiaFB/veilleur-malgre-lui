#!/bin/sh
# The installed Linux application, with a town already chosen:  xvfb-run sh linux.sh folder-for-the-pictures
# It must draw its settings and bring back the weather; as a screen saver it must fill the screen.
set -eu
images="$1"; mkdir -p "$images"
config="${XDG_CONFIG_HOME:-$HOME/.config}/veilleur"; releve="${XDG_DATA_HOME:-$HOME/.local/share}/veilleur/releve.ron"
programme="$HOME/.local/opt/veilleur/veilleur"
mkdir -p "$config"; echo '(lieu: Some((nom: "Brest", lat: 48.39, lon: -4.49)), duree: 3)' > "$config/reglages.ron"
# Share of the picture painted in one colour, in thousandths.
part() { convert "$1" -fill black +opaque "$2" -fill white -opaque "$2" -colorspace gray -format '%[fx:int(1000*mean)]' info:; }
cp "$programme" /tmp/avec; strip "$programme"
for n in 1 2 3 4 5 6 7 8; do
  rm -f "$releve"; "$programme" --reglages & p=$!
  i=0; until [ -s "$releve" ] || [ $i -ge 18 ]; do i=$((i + 1)); sleep 1; done; echo "ESSAI $n : $i"
  [ $i -ge 18 ] && break; kill $p; wait $p 2>/dev/null || true
done
i=18; until [ -s "$releve" ] || [ $i -ge 40 ]; do i=$((i + 1)); sleep 1; done
if [ ! -s "$releve" ]; then
  echo "Pas de relevé. Ce que fait le programme :"
  import -window root "$images/linux-panne.png"; echo "papier : $(part "$images/linux-panne.png" '#FFFCF6')"
  for t in /proc/$p/task/*; do echo "$(cat "$t/comm") $(cut -d' ' -f3 "$t/stat")"; done | sort | uniq -c
  ls -la "$config" "$(dirname "$releve")" || true
  ss -tnp || true; env | cut -d= -f1 | tr '\n' ' '
  sudo apt-get install -yq gdb tesseract-ocr > /dev/null 2>&1 || true
  tesseract "$images/linux-panne.png" - 2>/dev/null || true
  if command -v gdb > /dev/null; then sudo gdb -p $p -batch -ex "symbol-file /tmp/avec" -ex "thread apply all bt 12" 2>/dev/null | grep -E "^(Thread|#)" | grep -v gallium | cut -c1-180 | head -120; fi
  exit 1
fi
sleep 3; import -window root "$images/linux-reglages.png"; kill $p; wait $p 2>/dev/null || true
echo "Relevé au bout de $i s : $(cat "$releve")"
grep -q "degres" "$releve"
papier=$(part "$images/linux-reglages.png" '#FFFCF6'); echo "Cadre des réglages : $papier millièmes de l'image"
[ "$papier" -gt 50 ]
"$programme" --veille & p=$!
sleep 10; import -window root "$images/linux-veille.png"
kill -0 $p; kill $p; wait $p 2>/dev/null || true
couleurs=$(convert "$images/linux-veille.png" -format %k info:); echo "Écran de veille : $couleurs couleurs"
[ "$couleurs" -gt 2000 ] && [ "$(part "$images/linux-veille.png" '#FFFCF6')" -lt 5 ]
echo "Tout est bon."
