#!/bin/sh
# Installe « Veilleur malgré lui » pour vous seul, sans mot de passe.
#
#   sh installer.sh               installe ou met à jour
#   sh installer.sh --veille 10   et le lance quand l'ordinateur est inutilisé depuis 10 minutes
#   sh installer.sh --sans-veille ne le lance plus tout seul
#   sh installer.sh --enlever     enlève tout, sauf vos réglages (~/.config/veilleur et ~/.local/share/veilleur)
set -eu
ici=$(cd "$(dirname "$0")" && pwd)
donnees="${XDG_DATA_HOME:-$HOME/.local/share}"; config="${XDG_CONFIG_HOME:-$HOME/.config}"
dossier="$HOME/.local/opt/veilleur"
menu="$donnees/applications/veilleur.desktop"; icone="$donnees/icons/hicolor/512x512/apps/veilleur.png"
auto="$config/autostart/veilleur-veille.desktop"
arreter() {
  # La surveillance note son numéro : on n'arrête qu'elle.
  f="${XDG_RUNTIME_DIR:-/tmp}/veilleur-veille-$(id -u).pid"
  [ -f "$f" ] || return 0
  n=$(cat "$f")
  if tr '\0' ' ' < "/proc/$n/cmdline" 2>/dev/null | grep -q -e veille.sh -e swayidle; then kill "$n" 2>/dev/null || true; fi
  rm -f "$f"
}
case "${1:-}" in
  "" | --veille | --sans-veille) ;;
  --enlever) arreter; rm -f "$dossier/veilleur" "$dossier/veille.sh" "$dossier/LICENCES-TIERS.md" "$menu" "$icone" "$auto"; rmdir "$dossier" 2>/dev/null || true; echo "C'est enlevé."; exit 0 ;;
  *) sed -n '2,8s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac
minutes="${2:-10}"
if [ "${1:-}" = --veille ]; then case "$minutes" in *[!0-9]* | "" | 0) echo "Le nombre de minutes doit être un nombre entier." >&2; exit 2 ;; esac; fi

mkdir -p "$dossier" "$(dirname "$menu")" "$(dirname "$icone")"
# À côté puis renommé : une mise à jour marche même si le Veilleur est ouvert.
install -m 755 "$ici/veilleur" "$dossier/veilleur.nouveau" && mv -f "$dossier/veilleur.nouveau" "$dossier/veilleur"
install -m 755 "$ici/veille.sh" "$dossier/veille.sh"
install -m 644 "$ici/LICENCES-TIERS.md" "$dossier/LICENCES-TIERS.md"
install -m 644 "$ici/veilleur.png" "$icone"
# Un chemin avec un espace doit être entre guillemets dans un fichier .desktop.
sed "s|@@DOSSIER@@/veilleur|\"$dossier/veilleur\"|" "$ici/veilleur.desktop" > "$menu"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$(dirname "$menu")" 2>/dev/null || true
echo "Installé : « Veilleur malgré lui » est dans le menu des applications."

if [ "${1:-}" = --sans-veille ]; then arreter; rm -f "$auto"; echo "Il ne se lancera plus tout seul."; fi
if [ "${1:-}" = --veille ]; then
  "$dossier/veille.sh" --verifier || exit 1
  arreter; mkdir -p "$(dirname "$auto")"
  printf '[Desktop Entry]\nType=Application\nName=Veilleur malgré lui, écran de veille\nExec="%s/veille.sh" %s\nNoDisplay=true\n' "$dossier" "$minutes" > "$auto"
  nohup "$dossier/veille.sh" "$minutes" >/dev/null 2>&1 &
  echo "Il se lancera après $minutes minutes sans activité. Si votre écran s'éteint avant, réglez-le plus tard."
fi
