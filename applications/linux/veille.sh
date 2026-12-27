#!/bin/sh
# Lance le Veilleur en écran de veille quand l'ordinateur est inutilisé depuis N minutes :  veille.sh 10
# GNOME : demande à GNOME. Autres bureaux Wayland : swayidle. X11 : xprintidle. Rien ne tourne en plus de ce petit script.
set -u
ici=$(cd "$(dirname "$0")" && pwd)
mutter() { gdbus call --session --dest org.gnome.Mutter.IdleMonitor --object-path /org/gnome/Mutter/IdleMonitor/Core --method org.gnome.Mutter.IdleMonitor.GetIdletime 2>/dev/null | sed -n 's/^(uint64 \([0-9]*\),)$/\1/p'; }
# Une vidéo, une présentation ou un appel demandent à l'écran de rester là : on ne les dérange pas.
occupe() { gdbus call --session --dest org.gnome.SessionManager --object-path /org/gnome/SessionManager --method org.gnome.SessionManager.IsInhibited 8 2>/dev/null | grep -q true; }
if [ -n "$(mutter)" ]; then moyen=mutter
elif [ -n "${WAYLAND_DISPLAY:-}" ] && command -v swayidle >/dev/null 2>&1; then moyen=swayidle
elif [ -z "${WAYLAND_DISPLAY:-}" ] && command -v xprintidle >/dev/null 2>&1; then moyen=xprintidle
else
  if [ -n "${WAYLAND_DISPLAY:-}" ]; then manque=swayidle; else manque=xprintidle; fi
  echo "Pour lancer le Veilleur tout seul, installez d'abord « $manque » avec votre gestionnaire de logiciels, puis recommencez." >&2; exit 1
fi
[ "${1:-}" = --verifier ] && exit 0
limite=$((${1:-10} * 60))
note="${XDG_RUNTIME_DIR:-/tmp}/veilleur-veille-$(id -u).pid"
echo $$ > "$note"
if [ $moyen = swayidle ]; then exec swayidle timeout "$limite" "'$ici/veilleur' --veille"; fi
while sleep 10; do
  repos=$($moyen) || continue
  [ "${repos:-0}" -ge $((limite * 1000)) ] || continue
  occupe && continue
  # Il se ferme au premier mouvement. S'il ne peut pas s'ouvrir, on attend avant de recommencer.
  "$ici/veilleur" --veille || sleep 300
done
