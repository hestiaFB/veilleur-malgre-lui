#!/bin/sh
# Construit le jeu pour le navigateur :
#   custom_components/hestia_keeper/frontend/    veilleur.html et veilleur.wasm, que la carte affiche
#   jeu/web/site/                                la page web : vraie météo, installable, marche sans connexion. L'application Android l'embarque
#   jeu/web/index.html                           la même en une seule page, sans autre fichier
#   jeu/web/apercu.html                          la même, avec des boutons pour essayer chaque temps et chaque heure
# Une fois pour toutes : rustup target add wasm32-unknown-unknown   (ou : sudo pacman -S rust-wasm)
set -e
cd "$(dirname "$0")/.."
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --locked --target wasm32-unknown-unknown
python3 - "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/veilleur.wasm" ../custom_components/hestia_keeper/frontend <<'P'
import base64, gzip, hashlib, os, shutil, sys
programme, brique = sys.argv[1:]
lire = lambda f: open(f, encoding="utf-8").read()
def ecrire(f, contenu):
    with open(f, "wb") as s: s.write(contenu if isinstance(contenu, bytes) else contenu.encode())
    print(f"{f} : {os.path.getsize(f) / 1e3:.0f} ko")
wasm = open(programme, "rb").read()
page = lire("web/modele.html")
page = page.replace("@@CARTE@@", lire("web/carte.js")).replace("@@GL@@", lire("web/gl.js").replace("</script", "<\\/script")).replace("@@VEILLEUR@@", lire("web/veilleur.js"))
# La vraie météo et les réglages : partout, sauf dans la page que la carte Home Assistant affiche.
dehors, page = page.replace("@@DEHORS@@", lire("web/dehors.html").replace("@@LETTRES@@", base64.b64encode(open(f"{brique}/manrope-variable.woff2", "rb").read()).decode()).replace("@@ANNONCE@@", lire("web/annonce.js").replace("@@TEMPS@@", lire("assets/temps.json").strip())).replace("@@DEHORS@@", lire("web/dehors.js"))), page.replace("@@DEHORS@@", "")
seule = dehors.replace("@@FICHIER@@", "").replace("@@PROGRAMME@@", base64.b64encode(wasm).decode())
ecrire("web/index.html", seule)
ecrire("web/apercu.html", page.replace("@@FICHIER@@", "").replace("@@PROGRAMME@@", base64.b64encode(wasm).decode()).replace("</title>", ", aperçu</title>", 1).replace("</body>", lire("web/apercu-reglages.html") + "</body>"))
ecrire(f"{brique}/veilleur.html", page.replace("@@FICHIER@@", ' data-fichier="veilleur.wasm"').replace("@@PROGRAMME@@", ""))
ecrire(f"{brique}/veilleur.wasm", wasm)
# Home Assistant sert la copie .gz aux navigateurs qui l'acceptent. mtime=0 : le même programme donne le même fichier.
ecrire(f"{brique}/veilleur.wasm.gz", gzip.compress(wasm, 9, mtime=0))
shutil.copyfile("LICENCES-TIERS.md", f"{brique}/LICENCES-TIERS.md")
# La page web. L'empreinte change à chaque version : un appareil qui garde l'île prend alors tout le nouveau d'un coup.
site, tete = "web/site", """<link rel="manifest" href="manifest.webmanifest">
<link rel="icon" href="icone-192.png">
<link rel="apple-touch-icon" href="icone-pleine-512.png">
<meta name="theme-color" content="#383b62">
<meta name="mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-title" content="Veilleur">
<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
"""
shutil.rmtree(site, ignore_errors=True); os.makedirs(site)
dehors = dehors.replace("initial-scale=1", "initial-scale=1,viewport-fit=cover", 1).replace("<style>", tete + "<style>", 1)
empreinte = hashlib.sha256(wasm + dehors.encode()).hexdigest()[:12]
ecrire(f"{site}/index.html", dehors.replace("@@FICHIER@@", f' data-fichier="veilleur.wasm?v={empreinte}"').replace("@@PROGRAMME@@", ""))
ecrire(f"{site}/veilleur.wasm", wasm)
ecrire(f"{site}/sw.js", lire("web/modeles/sw.js").replace("@@EMPREINTE@@", empreinte))
for f in ("manifest.webmanifest", "icone-192.png", "icone-512.png", "icone-pleine-512.png"): shutil.copyfile(f"web/modeles/{f}", f"{site}/{f}")
shutil.copyfile("LICENCES-TIERS.md", f"{site}/LICENCES-TIERS.txt")
P
