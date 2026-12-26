"""Écrit la fin de LICENCES-TIERS.md : chaque bibliothèque du programme (page web, Linux, Windows), et le texte de sa licence.

À relancer quand Cargo.lock change :  python3 jeu/licences.py
"""
import json, re, subprocess
from pathlib import Path

ici = Path(__file__).parent
CIBLES = ("wasm32-unknown-unknown", "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc")
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1", *(x for c in CIBLES for x in ("--filter-platform", c))], cwd=ici))
noeuds = {n["id"]: n for n in meta["resolve"]["nodes"]}
vus, reste = set(), [meta["resolve"]["root"]]
while reste:
    i = reste.pop()
    if i not in vus:
        vus.add(i)
        # Ce qui ne sert qu'aux essais ou à la fabrication n'est pas dans le programme.
        reste += [d["pkg"] for d in noeuds[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
paquets = sorted((p for p in meta["packages"] if p["id"] in vus and p["source"]), key=lambda p: (p["name"], p["version"]))

textes, sans = {}, []
for p in paquets:
    dossier = Path(p["manifest_path"]).parent
    fichiers = sorted(f for f in dossier.iterdir() if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|copyright|notice|unlicense)", f.name))
    # Un choix de licences : on prend MIT quand elle est proposée, le texte le plus court.
    choisis = [f for f in fichiers if "mit" in f.name.lower()] or fichiers
    if "Unicode" in (p["license"] or ""):
        choisis += [f for f in fichiers if "unicode" in f.name.lower() and f not in choisis]
    if not choisis:
        sans.append(p)
    for f in choisis:
        textes.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(f'{p["name"]} {p["version"]}')

lignes = ["## Bibliothèques du programme", "", "| Bibliothèque | Version | Licence |", "|---|---|---|"]
lignes += [f'| [{p["name"]}](https://crates.io/crates/{p["name"]}) | {p["version"]} | {p["license"]} |' for p in paquets]
if sans:
    lignes += ["", "Publiées sans fichier de licence, sous celle indiquée ci-dessus : " + ", ".join(f'{p["name"]} ({", ".join(p["authors"]) or "auteurs du projet"})' for p in sans) + "."]
lignes += ["", "## Textes des licences"]
for texte, noms in textes.items():
    lignes += ["", f"### {', '.join(dict.fromkeys(noms))}", "", "```text", texte, "```"]
fichier = ici / "LICENCES-TIERS.md"
debut = re.split(r"^## Bibliothèques", fichier.read_text(encoding="utf-8"), maxsplit=1, flags=re.M)[0].rstrip()
fichier.write_text(debut + "\n\n" + "\n".join(lignes) + "\n", encoding="utf-8")
print(len(paquets), "bibliothèques,", len(textes), "textes, sans fichier :", [p["name"] for p in sans])
