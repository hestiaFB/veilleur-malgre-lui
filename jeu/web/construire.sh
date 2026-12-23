#!/bin/sh
# Construit le jeu pour le navigateur :
#   custom_components/hestia_keeper/frontend/    veilleur.html et veilleur.wasm, que la carte affiche
#   jeu/web/index.html                           une seule page, sans autre fichier (le jeu seul)
#   jeu/web/apercu.html                          la même, avec des boutons pour essayer chaque temps et chaque heure
# Une fois pour toutes : rustup target add wasm32-unknown-unknown   (ou : sudo pacman -S rust-wasm)
set -e
cd "$(dirname "$0")/.."
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --locked --target wasm32-unknown-unknown
python3 - "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/veilleur.wasm" ../custom_components/hestia_keeper/frontend <<'P'
import base64, gzip, os, shutil, sys
programme, brique = sys.argv[1:]
lire = lambda f: open(f, encoding="utf-8").read()
def ecrire(f, contenu):
    with open(f, "wb") as s: s.write(contenu if isinstance(contenu, bytes) else contenu.encode())
    print(f"{f} : {os.path.getsize(f) / 1e3:.0f} ko")
wasm = open(programme, "rb").read()
page = lire("web/modele.html")
page = page.replace("@@CARTE@@", lire("web/carte.js")).replace("@@GL@@", lire("web/gl.js").replace("</script", "<\\/script")).replace("@@VEILLEUR@@", lire("web/veilleur.js"))
seule = page.replace("@@FICHIER@@", "").replace("@@PROGRAMME@@", base64.b64encode(wasm).decode())
ecrire("web/index.html", seule)
ecrire("web/apercu.html", seule.replace("</title>", ", aperçu</title>", 1).replace("</body>", lire("web/apercu-reglages.html") + "</body>"))
ecrire(f"{brique}/veilleur.html", page.replace("@@FICHIER@@", ' data-fichier="veilleur.wasm"').replace("@@PROGRAMME@@", ""))
ecrire(f"{brique}/veilleur.wasm", wasm)
# Home Assistant sert la copie .gz aux navigateurs qui l'acceptent. mtime=0 : le même programme donne le même fichier.
ecrire(f"{brique}/veilleur.wasm.gz", gzip.compress(wasm, 9, mtime=0))
shutil.copyfile("LICENCES-TIERS.md", f"{brique}/LICENCES-TIERS.md")
P
